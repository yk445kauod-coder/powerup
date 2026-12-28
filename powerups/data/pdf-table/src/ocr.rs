//! A small, embedded OCR engine for scanned table pages.
//!
//! The engine has no model/runtime dependency: it binarizes the scan, finds
//! glyphs with connected-component analysis, groups them into lines and words,
//! and classifies each glyph against compact DejaVu templates. That keeps
//! scanned PDFs working inside the same sandboxed Wasm guest as the text parser.

use std::sync::OnceLock;

use crate::image::GrayImage;

const CELL: usize = 24;
const CELL_PIXELS: usize = CELL * CELL;
const MAX_COMPONENTS: usize = 250_000;
const TEMPLATE_BYTES: &[u8] = include_bytes!("ocr_templates.bin");

static TEMPLATES: OnceLock<Result<Vec<Font>, String>> = OnceLock::new();

#[derive(Clone, Debug)]
pub struct Word {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
    pub baseline: usize,
    pub text: String,
    pub confidence: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct LineRule {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug)]
pub struct OcrResult {
    pub width: usize,
    pub height: usize,
    pub words: Vec<Word>,
    pub rules: Vec<LineRule>,
}

struct Font {
    ascent: u16,
    descent: u16,
    glyphs: Vec<Glyph>,
}

struct Glyph {
    ch: char,
    width: u16,
    height: u16,
    bottom: i16,
    bitmap: [u8; CELL_PIXELS],
}

impl Glyph {
    fn aspect(&self) -> f32 {
        f32::from(self.width.max(1)) / f32::from(self.height.max(1))
    }
}

#[derive(Clone, Copy)]
struct Component {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    area: usize,
}

impl Component {
    fn width(&self) -> usize {
        self.x1.saturating_sub(self.x0).max(1)
    }

    fn height(&self) -> usize {
        self.y1.saturating_sub(self.y0).max(1)
    }
}

struct Line {
    top: usize,
    bottom: usize,
    components: Vec<Component>,
}

#[derive(Clone, Copy)]
struct Normalized {
    bitmap: [u8; CELL_PIXELS],
    aspect: f32,
    height: usize,
    bottom: usize,
}

pub fn recognize(image: &GrayImage) -> Result<OcrResult, String> {
    let templates = templates()?;
    let (image, _) = image.downsampled(8_000_000);
    let (width, height) = (image.width, image.height);
    let mut mask = binarize(&image);
    let angle = estimate_skew(&mask, width, height);
    if angle.abs() >= 0.35 {
        mask = rotate_mask(&mask, width, height, angle);
    }
    let components = connected_components(&mask, width, height);
    let mut lines = group_lines(&components, width, height);
    lines.sort_by_key(|line| line.top);

    let mut words = Vec::new();
    for line in &lines {
        let glyphs = merge_glyphs(&line.components);
        if glyphs.is_empty() {
            continue;
        }
        let normalized: Vec<Normalized> = glyphs
            .iter()
            .map(|component| normalize(&mask, width, height, *component))
            .collect();
        let font = select_font(templates, &normalized, &glyphs);
        let baseline = median(glyphs.iter().map(|glyph| glyph.y1).collect());
        let median_width = median(glyphs.iter().map(Component::width).collect());
        let scale = fit_scale(templates, font, &normalized);
        let height = glyphs.iter().map(Component::height).max().unwrap_or(1);
        let mut current = Vec::new();
        let mut previous: Option<Component> = None;
        for (index, glyph) in glyphs.iter().enumerate() {
            if let Some(previous) = previous {
                let gap = glyph.x0.saturating_sub(previous.x1);
                let threshold = (median_width * 3 / 5).max(2);
                if gap > threshold && !current.is_empty() {
                    push_word(&mut words, &mut current, font, baseline, scale, height);
                }
            }
            current.push((*glyph, normalized[index]));
            previous = Some(*glyph);
        }
        if !current.is_empty() {
            push_word(&mut words, &mut current, font, baseline, scale, height);
        }
    }

    Ok(OcrResult {
        width,
        height,
        words,
        rules: detect_rules(&mask, width, height),
    })
}

fn push_word(
    words: &mut Vec<Word>,
    current: &mut Vec<(Component, Normalized)>,
    font: usize,
    baseline: usize,
    scale: f32,
    line_height: usize,
) {
    let Some(first) = current.first() else {
        return;
    };
    let x0 = first.0.x0;
    let y0 = current
        .iter()
        .map(|(component, _)| component.y0)
        .min()
        .unwrap_or(first.0.y0);
    let x1 = current
        .iter()
        .map(|(component, _)| component.x1)
        .max()
        .unwrap_or(first.0.x1);
    let y1 = current
        .iter()
        .map(|(component, _)| component.y1)
        .max()
        .unwrap_or(first.0.y1);
    let mut text = String::with_capacity(current.len());
    let mut score_total = 0.0f32;
    for (_, normalized) in current.iter() {
        let (character, score) = classify(normalized, font, baseline, scale, line_height);
        text.push(character);
        score_total += score;
    }
    let confidence = 1.0 - (score_total / current.len() as f32).clamp(0.0, 1.0);
    if !text.is_empty() {
        words.push(Word {
            x0,
            y0,
            x1,
            y1,
            baseline,
            text,
            confidence,
        });
    }
    current.clear();
}

fn templates() -> Result<&'static [Font], String> {
    match TEMPLATES.get_or_init(parse_templates) {
        Ok(fonts) => Ok(fonts),
        Err(error) => Err(error.clone()),
    }
}

fn parse_templates() -> Result<Vec<Font>, String> {
    let mut cursor = Cursor::new(TEMPLATE_BYTES);
    if cursor.take(7)? != b"TRKOCR\x01" {
        return Err("embedded OCR templates have an invalid header".to_owned());
    }
    let font_count = usize::from(cursor.u16()?);
    let mut fonts = Vec::with_capacity(font_count);
    for _ in 0..font_count {
        let name_length = usize::from(cursor.u8()?);
        let _name = String::from_utf8_lossy(cursor.take(name_length)?).into_owned();
        let ascent = cursor.u16()?;
        let descent = cursor.u16()?;
        let glyph_count = usize::from(cursor.u16()?);
        let mut glyphs = Vec::with_capacity(glyph_count);
        for _ in 0..glyph_count {
            let codepoint = cursor.u32()?;
            let width = cursor.u16()?;
            let height = cursor.u16()?;
            let _top = cursor.i16()?;
            let bottom = cursor.i16()?;
            let raw = cursor.take(CELL_PIXELS)?;
            let mut bitmap = [0u8; CELL_PIXELS];
            for (destination, source) in bitmap.iter_mut().zip(raw) {
                *destination = if *source < 128 { 255 } else { 0 };
            }
            if let Some(ch) = char::from_u32(codepoint) {
                glyphs.push(Glyph {
                    ch,
                    width,
                    height,
                    bottom,
                    bitmap,
                });
            }
        }
        fonts.push(Font {
            ascent,
            descent,
            glyphs,
        });
    }
    Ok(fonts)
}

struct Cursor<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        let end = self
            .position
            .checked_add(count)
            .ok_or_else(|| "embedded OCR templates are too large".to_owned())?;
        let slice = self
            .bytes
            .get(self.position..end)
            .ok_or_else(|| "embedded OCR templates are truncated".to_owned())?;
        self.position = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        let bytes = self.take(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn u32(&mut self) -> Result<u32, String> {
        let bytes = self.take(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn i16(&mut self) -> Result<i16, String> {
        Ok(self.u16()? as i16)
    }
}

fn estimate_skew(mask: &[bool], width: usize, height: usize) -> f64 {
    if width < 16 || height < 16 {
        return 0.0;
    }
    let mut best_angle = 0.0;
    let mut best_score = 0.0f64;
    let mut angle = -5.0f64;
    while angle <= 5.0 {
        let score = projection_score(mask, width, height, angle);
        if score > best_score {
            best_score = score;
            best_angle = angle;
        }
        angle += 0.5;
    }
    best_angle
}

fn projection_score(mask: &[bool], width: usize, height: usize, angle: f64) -> f64 {
    if angle.abs() < 0.01 {
        let mut rows = vec![0usize; height];
        for (y, row) in rows.iter_mut().enumerate() {
            *row = mask[y * width..(y + 1) * width]
                .iter()
                .filter(|value| **value)
                .count();
        }
        return rows.iter().map(|count| (*count as f64).powi(2)).sum();
    }
    let radians = angle.to_radians();
    let (sin, cos) = radians.sin_cos();
    let cx = width as f64 / 2.0;
    let cy = height as f64 / 2.0;
    let mut rows = vec![0usize; height];
    for (y, row) in rows.iter_mut().enumerate() {
        for x in 0..width {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let sx = (cos * dx - sin * dy + cx).round() as i64;
            let sy = (sin * dx + cos * dy + cy).round() as i64;
            if sx >= 0 && sy >= 0 && sx < width as i64 && sy < height as i64 {
                let index = sy as usize * width + sx as usize;
                if mask[index] {
                    *row += 1;
                }
            }
        }
    }
    rows.iter().map(|count| (*count as f64).powi(2)).sum()
}

fn rotate_mask(mask: &[bool], width: usize, height: usize, angle: f64) -> Vec<bool> {
    let radians = angle.to_radians();
    let (sin, cos) = radians.sin_cos();
    let cx = width as f64 / 2.0;
    let cy = height as f64 / 2.0;
    let mut output = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let sx = (cos * dx - sin * dy + cx).round() as i64;
            let sy = (sin * dx + cos * dy + cy).round() as i64;
            if sx >= 0 && sy >= 0 && sx < width as i64 && sy < height as i64 {
                output[y * width + x] = mask[sy as usize * width + sx as usize];
            }
        }
    }
    output
}

fn binarize(image: &GrayImage) -> Vec<bool> {
    let mut histogram = [0usize; 256];
    for &pixel in &image.pixels {
        histogram[usize::from(pixel)] += 1;
    }
    let total = image.pixels.len();
    let sum: usize = histogram
        .iter()
        .enumerate()
        .map(|(value, count)| value * count)
        .sum();
    let mut background_count = 0usize;
    let mut background_sum = 0usize;
    let mut best_threshold = 127u8;
    let mut best_variance = 0.0f64;
    for (threshold, &count) in histogram.iter().enumerate() {
        background_count += count;
        if background_count == 0 {
            continue;
        }
        let foreground_count = total.saturating_sub(background_count);
        if foreground_count == 0 {
            break;
        }
        background_sum += threshold * count;
        let background_mean = background_sum as f64 / background_count as f64;
        let foreground_mean = (sum.saturating_sub(background_sum)) as f64 / foreground_count as f64;
        let variance = background_count as f64
            * foreground_count as f64
            * (background_mean - foreground_mean).powi(2);
        if variance > best_variance {
            best_variance = variance;
            best_threshold = threshold as u8;
        }
    }
    let mut dark = 0usize;
    for &pixel in &image.pixels {
        if pixel < best_threshold {
            dark += 1;
        }
    }
    let invert = dark * 2 > total;
    image
        .pixels
        .iter()
        .map(|&pixel| (pixel < best_threshold) != invert)
        .collect()
}

fn connected_components(mask: &[bool], width: usize, height: usize) -> Vec<Component> {
    let mut seen = vec![false; mask.len()];
    let mut components = Vec::new();
    for start in 0..mask.len() {
        if !mask[start] || seen[start] {
            continue;
        }
        let mut stack = vec![start];
        seen[start] = true;
        let mut area = 0usize;
        let mut x0 = width;
        let mut y0 = height;
        let mut x1 = 0usize;
        let mut y1 = 0usize;
        while let Some(index) = stack.pop() {
            let x = index % width;
            let y = index / width;
            area += 1;
            x0 = x0.min(x);
            x1 = x1.max(x + 1);
            y0 = y0.min(y);
            y1 = y1.max(y + 1);
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i64 + i64::from(dx);
                    let ny = y as i64 + i64::from(dy);
                    if nx < 0 || ny < 0 || nx >= width as i64 || ny >= height as i64 {
                        continue;
                    }
                    let neighbor = ny as usize * width + nx as usize;
                    if mask[neighbor] && !seen[neighbor] {
                        seen[neighbor] = true;
                        stack.push(neighbor);
                    }
                }
            }
        }
        if area >= 3 {
            components.push(Component {
                x0,
                y0,
                x1,
                y1,
                area,
            });
            if components.len() >= MAX_COMPONENTS {
                break;
            }
        }
    }
    components
}

fn group_lines(components: &[Component], width: usize, height: usize) -> Vec<Line> {
    let mut ordered = components.to_vec();
    ordered.sort_by_key(|component| (component.y0, component.x0));
    let mut lines: Vec<Line> = Vec::new();
    for component in ordered {
        if component.width() * 10 > width * 9 && component.height() * 10 > height * 9 {
            continue;
        }
        let mut target = None;
        for (index, line) in lines.iter().enumerate() {
            let overlap = line
                .bottom
                .min(component.y1)
                .saturating_sub(line.top.max(component.y0));
            let smallest = line.bottom.saturating_sub(line.top).min(component.height());
            if overlap * 2 >= smallest.max(1) {
                target = Some(index);
                break;
            }
        }
        if let Some(index) = target {
            let line = &mut lines[index];
            line.top = line.top.min(component.y0);
            line.bottom = line.bottom.max(component.y1);
            line.components.push(component);
        } else {
            lines.push(Line {
                top: component.y0,
                bottom: component.y1,
                components: vec![component],
            });
        }
    }
    lines
}

fn merge_glyphs(components: &[Component]) -> Vec<Component> {
    let mut ordered = components.to_vec();
    ordered.sort_by_key(|component| component.x0);
    let mut merged: Vec<Component> = Vec::new();
    for component in ordered {
        let Some(previous) = merged.last_mut() else {
            merged.push(component);
            continue;
        };
        let x_overlap = previous
            .x1
            .min(component.x1)
            .saturating_sub(previous.x0.max(component.x0));
        let previous_width = previous.width();
        let previous_height = previous.height();
        let separated_vertically = component.y0 >= previous.y1 || previous.y0 >= component.y1;
        let dot_like = component.area * 4 < previous.area.max(1)
            && component.height() * 3 < previous_height.max(1);
        let close = component.x0.saturating_sub(previous.x1) < (previous_width / 8).max(1);
        if (separated_vertically && x_overlap * 2 >= previous_width.min(component.width()).max(1))
            || (dot_like && close)
        {
            previous.x0 = previous.x0.min(component.x0);
            previous.y0 = previous.y0.min(component.y0);
            previous.x1 = previous.x1.max(component.x1);
            previous.y1 = previous.y1.max(component.y1);
            previous.area += component.area;
        } else {
            merged.push(component);
        }
    }
    merged
}

fn median(mut values: Vec<usize>) -> usize {
    if values.is_empty() {
        return 1;
    }
    values.sort_unstable();
    values[values.len() / 2].max(1)
}

fn normalize(mask: &[bool], width: usize, height: usize, component: Component) -> Normalized {
    let source_width = component.width();
    let source_height = component.height();
    let mut bitmap = [0u8; CELL_PIXELS];
    for y in 0..CELL {
        let source_y = (y as f64 + 0.5) * source_height as f64 / CELL as f64;
        for x in 0..CELL {
            let source_x = (x as f64 + 0.5) * source_width as f64 / CELL as f64;
            bitmap[y * CELL + x] = sample(
                mask,
                width,
                height,
                component.x0 as f64 + source_x,
                component.y0 as f64 + source_y,
            );
        }
    }
    Normalized {
        bitmap,
        aspect: source_width as f32 / source_height as f32,
        height: source_height,
        bottom: component.y1,
    }
}

fn sample(mask: &[bool], width: usize, height: usize, x: f64, y: f64) -> u8 {
    let x = x.clamp(0.0, width.saturating_sub(1) as f64);
    let y = y.clamp(0.0, height.saturating_sub(1) as f64);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(width.saturating_sub(1));
    let y1 = (y0 + 1).min(height.saturating_sub(1));
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;
    let top = lerp(
        if mask[y0 * width + x0] { 255.0 } else { 0.0 },
        if mask[y0 * width + x1] { 255.0 } else { 0.0 },
        fx,
    );
    let bottom = lerp(
        if mask[y1 * width + x0] { 255.0 } else { 0.0 },
        if mask[y1 * width + x1] { 255.0 } else { 0.0 },
        fx,
    );
    lerp(top, bottom, fy).round() as u8
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn select_font(fonts: &[Font], glyphs: &[Normalized], components: &[Component]) -> usize {
    let mut best = (f32::INFINITY, 0usize);
    for (index, font) in fonts.iter().enumerate() {
        if font.glyphs.is_empty() {
            continue;
        }
        let mut total = 0.0f32;
        let mut count = 0usize;
        for glyph in glyphs.iter().take(40) {
            total += best_score(font, glyph, 0, components[count].y1, 1.0).0;
            count += 1;
        }
        if count > 0 {
            let score = total / count as f32;
            if score < best.0 {
                best = (score, index);
            }
        }
    }
    best.1
}

fn best_score(
    font: &Font,
    glyph: &Normalized,
    baseline: usize,
    bottom: usize,
    scale: f32,
) -> (f32, char) {
    let mut best = (f32::INFINITY, '?');
    let em = f32::from(font.ascent + font.descent).max(1.0);
    let scale = scale.max(0.01);
    for candidate in &font.glyphs {
        let difference = glyph
            .bitmap
            .iter()
            .zip(candidate.bitmap.iter())
            .map(|(left, right)| u32::from(left.abs_diff(*right)))
            .sum::<u32>() as f32
            / (CELL_PIXELS as f32 * 255.0);
        let expected_height = f32::from(candidate.height) * scale;
        let height_penalty =
            ((glyph.height as f32 - expected_height).abs() / (em * scale)).min(1.0);
        let expected_bottom = baseline as f32 + f32::from(candidate.bottom) * scale;
        let bottom_penalty = ((bottom as f32 - expected_bottom).abs() / (em * scale)).min(1.0);
        let score = difference
            + 0.18 * (glyph.aspect - candidate.aspect()).abs()
            + 0.22 * height_penalty
            + 0.12 * bottom_penalty;
        if score < best.0 {
            best = (score, candidate.ch);
        }
    }
    best
}

fn fit_scale(fonts: &[Font], font_index: usize, glyphs: &[Normalized]) -> f32 {
    let Some(font) = fonts.get(font_index) else {
        return 1.0;
    };
    let mut ratios = Vec::new();
    for glyph in glyphs.iter().take(40) {
        let (_, character) = best_score(font, glyph, 0, 0, 1.0);
        let Some(candidate) = font
            .glyphs
            .iter()
            .find(|candidate| candidate.ch == character)
        else {
            continue;
        };
        if candidate.height > 0 {
            ratios.push(glyph.height as f32 / f32::from(candidate.height));
        }
    }
    if ratios.is_empty() {
        return 1.0;
    }
    ratios.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    ratios[ratios.len() / 2].max(0.05)
}

fn classify(
    glyph: &Normalized,
    font_index: usize,
    baseline: usize,
    scale: f32,
    line_height: usize,
) -> (char, f32) {
    let fonts = templates().unwrap_or(&[]);
    let Some(font) = fonts.get(font_index) else {
        return ('?', 1.0);
    };
    let (score, character) = best_score(font, glyph, baseline, glyph.bottom, scale);
    let expected = (line_height as f32 * 0.2).max(1.0);
    let bottom_gap = glyph.bottom.saturating_sub(baseline) as f32;
    let _ = bottom_gap;
    let _ = expected;
    if score > 0.9 || character == '?' {
        ('?', 1.0)
    } else {
        (character, score)
    }
}

fn detect_rules(mask: &[bool], width: usize, height: usize) -> Vec<LineRule> {
    let min_vertical = (height / 10).max(8);
    let min_horizontal = (width / 10).max(8);
    let mut rules = Vec::new();
    for x in 0..width {
        let mut start = None;
        for y in 0..height {
            let dark = mask[y * width + x];
            match (dark, start) {
                (true, None) => start = Some(y),
                (false, Some(begin)) => {
                    if y.saturating_sub(begin) >= min_vertical {
                        rules.push(LineRule {
                            x1: x as f64,
                            y1: begin as f64,
                            x2: x as f64,
                            y2: y as f64,
                        });
                    }
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(begin) = start
            && height.saturating_sub(begin) >= min_vertical
        {
            rules.push(LineRule {
                x1: x as f64,
                y1: begin as f64,
                x2: x as f64,
                y2: height as f64,
            });
        }
    }
    for y in 0..height {
        let mut start = None;
        for x in 0..width {
            let dark = mask[y * width + x];
            match (dark, start) {
                (true, None) => start = Some(x),
                (false, Some(begin)) => {
                    if x.saturating_sub(begin) >= min_horizontal {
                        rules.push(LineRule {
                            x1: begin as f64,
                            y1: y as f64,
                            x2: x as f64,
                            y2: y as f64,
                        });
                    }
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(begin) = start
            && width.saturating_sub(begin) >= min_horizontal
        {
            rules.push(LineRule {
                x1: begin as f64,
                y1: y as f64,
                x2: width as f64,
                y2: y as f64,
            });
        }
    }
    rules
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(bytes: &[u8], width: usize, height: usize) -> GrayImage {
        GrayImage {
            width,
            height,
            pixels: bytes.to_vec(),
        }
    }

    #[test]
    fn reads_a_scanned_table() {
        let result = recognize(&image(include_bytes!("test_scan.gray"), 900, 300)).unwrap();
        let text = result
            .words
            .iter()
            .map(|word| word.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("Name Role Team"), "{text}");
        assert!(text.contains("Ada Engineer Core"), "{text}");
        assert!(text.contains("Grace Admiral Compiler"), "{text}");
    }

    #[test]
    fn deskews_a_rotated_scan() {
        let result = recognize(&image(include_bytes!("test_scan_rotated.gray"), 910, 332)).unwrap();
        let text = result
            .words
            .iter()
            .map(|word| word.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("Name"), "{text}");
        assert!(text.contains("Ada"), "{text}");
        assert!(text.contains("Engineer") || text.contains("Eng"), "{text}");
    }

    #[test]
    fn blank_input_is_not_a_panic() {
        let result = recognize(&image(&[255; 400], 20, 20)).unwrap();
        assert!(result.words.is_empty());
    }

    #[test]
    fn all_black_input_is_not_a_panic() {
        let result = recognize(&image(&[0; 400], 20, 20)).unwrap();
        assert!(result.words.is_empty());
    }
}
