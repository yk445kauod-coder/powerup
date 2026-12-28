//! Decode image XObjects that PDF scanners put on page content.

use crate::pdf::{Dict, Stream, Value, decode_filter, decode_stream};

#[derive(Clone, Debug)]
pub struct GrayImage {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl GrayImage {
    pub fn new(width: usize, height: usize, pixels: Vec<u8>) -> Result<Self, String> {
        if width == 0 || height == 0 {
            return Err("PDF image has no pixels".to_owned());
        }
        if width.saturating_mul(height) > 25_000_000 {
            return Err(format!(
                "PDF image is too large to decode ({width}x{height})"
            ));
        }
        if pixels.len() != width.saturating_mul(height) {
            return Err("PDF image has an invalid pixel buffer".to_owned());
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn pixel(&self, x: usize, y: usize) -> u8 {
        self.pixels[y * self.width + x]
    }

    /// Downsample a very large scan before OCR. The returned scale is the
    /// source-pixels-per-destination-pixel ratio.
    pub fn downsampled(&self, max_pixels: usize) -> (Self, f64) {
        let pixels = self.width.saturating_mul(self.height);
        if pixels <= max_pixels || pixels == 0 {
            return (self.clone(), 1.0);
        }
        let scale = (pixels as f64 / max_pixels as f64).sqrt();
        let width = ((self.width as f64 / scale).round() as usize).max(1);
        let height = ((self.height as f64 / scale).round() as usize).max(1);
        let mut output = vec![255u8; width * height];
        for y in 0..height {
            let sy = (y as f64 * self.height as f64 / height as f64) as usize;
            for x in 0..width {
                let sx = (x as f64 * self.width as f64 / width as f64) as usize;
                output[y * width + x] = self.pixel(sx.min(self.width - 1), sy.min(self.height - 1));
            }
        }
        (
            Self {
                width,
                height,
                pixels: output,
            },
            self.width as f64 / width as f64,
        )
    }
}

#[derive(Clone, Debug)]
pub struct PlacedImage {
    pub gray: GrayImage,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub fn decode<F>(stream: &Stream, resolve: F) -> Result<GrayImage, String>
where
    F: Fn(&Value) -> Value,
{
    let mut filters = Vec::new();
    if let Some(filter) = stream.dict.get("Filter") {
        match resolve(filter) {
            Value::Name(name) => filters.push(name),
            Value::Array(values) => {
                for value in values {
                    if let Value::Name(name) = resolve(&value) {
                        filters.push(name);
                    }
                }
            }
            Value::Null => {}
            _ => {}
        }
    }
    let mut parameters = Vec::new();
    if let Some(value) = stream.dict.get("DecodeParms") {
        match resolve(value) {
            Value::Array(values) => {
                parameters = values.into_iter().map(|value| resolve(&value)).collect();
            }
            Value::Dict(_) | Value::Null => parameters.push(resolve(value)),
            _ => {}
        }
    }

    let mut data = stream.data.clone();
    for (index, filter) in filters.iter().enumerate() {
        let parameter = parameters.get(index);
        match filter.as_str() {
            "FlateDecode" | "Fl" | "ASCII85Decode" | "A85" | "ASCIIHexDecode" | "AHx"
            | "RunLengthDecode" | "RL" => {
                data =
                    decode_filter(&data, filter, parameter).map_err(|error| error.to_string())?;
            }
            "LZWDecode" | "LZW" => {
                data = decode_lzw(&data, parameter)?;
            }
            "DCTDecode" | "DCT" => return decode_jpeg(&data),
            "CCITTFaxDecode" | "CCF" => {
                return decode_ccitt(&data, &stream.dict, parameter, &resolve);
            }
            "JPXDecode" => return Err("JPX (JPEG 2000) scans are not supported".to_owned()),
            "JBIG2Decode" => return Err("JBIG2 scans are not supported".to_owned()),
            other => return Err(format!("unsupported PDF image filter `{other}`")),
        }
    }
    decode_raw(&data, &stream.dict, &resolve)
}

fn decode_lzw(data: &[u8], parameter: Option<&Value>) -> Result<Vec<u8>, String> {
    let early_change = parameter
        .and_then(Value::as_dict)
        .and_then(|dict| dict.get("EarlyChange"))
        .and_then(Value::as_int)
        .unwrap_or(1)
        != 0;
    let mut output = Vec::new();
    let mut dictionary: Vec<Vec<u8>> = (0u16..=255).map(|value| vec![value as u8]).collect();
    dictionary.push(Vec::new());
    dictionary.push(Vec::new());
    let mut bit_position = 0usize;
    let mut code_size = 9usize;
    let mut previous: Option<Vec<u8>> = None;
    loop {
        let code = read_lzw_code(data, bit_position, code_size)?;
        bit_position += code_size;
        if code == 256 {
            dictionary.truncate(258);
            code_size = 9;
            previous = None;
            continue;
        }
        if code == 257 {
            break;
        }
        let entry = if let Some(entry) = dictionary.get(usize::from(code)) {
            entry.clone()
        } else if code as usize == dictionary.len() {
            let mut entry = previous.clone().unwrap_or_default();
            if let Some(first) = entry.first().copied() {
                entry.push(first);
            }
            entry
        } else {
            return Err("invalid LZW code in PDF image".to_owned());
        };
        output.extend_from_slice(&entry);
        if output.len() > 100_000_000 {
            return Err("LZW stream expands beyond the image limit".to_owned());
        }
        if let Some(previous_entry) = previous
            && dictionary.len() < 4096
        {
            let mut new_entry = previous_entry;
            if let Some(first) = entry.first().copied() {
                new_entry.push(first);
            }
            dictionary.push(new_entry);
        }
        previous = Some(entry);
        let next = dictionary.len() + usize::from(!early_change);
        code_size = if next >= 2048 {
            12
        } else if next >= 1024 {
            11
        } else if next >= 512 {
            10
        } else {
            9
        };
        if bit_position > data.len().saturating_mul(8) {
            return Err("truncated LZW stream in PDF image".to_owned());
        }
    }
    Ok(output)
}

fn read_lzw_code(data: &[u8], bit_position: usize, bits: usize) -> Result<u16, String> {
    let mut value = 0u16;
    for offset in 0..bits {
        let index = bit_position + offset;
        let byte = data
            .get(index / 8)
            .copied()
            .ok_or_else(|| "truncated LZW stream in PDF image".to_owned())?;
        value = (value << 1) | u16::from((byte >> (7 - (index % 8))) & 1);
    }
    Ok(value)
}

fn decode_jpeg(data: &[u8]) -> Result<GrayImage, String> {
    let mut decoder = jpeg_decoder::Decoder::new(data);
    decoder.set_max_decoding_buffer_size(100_000_000);
    let pixels = decoder
        .decode()
        .map_err(|error| format!("cannot decode JPEG scan: {error}"))?;
    let info = decoder
        .info()
        .ok_or_else(|| "JPEG scan has no image information".to_owned())?;
    let width = usize::from(info.width);
    let height = usize::from(info.height);
    if width.saturating_mul(height) > 25_000_000 {
        return Err(format!(
            "JPEG image is too large to decode ({width}x{height})"
        ));
    }
    let mut output = Vec::with_capacity(width.saturating_mul(height));
    match info.pixel_format {
        jpeg_decoder::PixelFormat::L8 => output.extend_from_slice(&pixels),
        jpeg_decoder::PixelFormat::L16 => {
            let (pairs, _) = pixels.as_chunks::<2>();
            for pair in pairs {
                output.push(pair[0]);
            }
        }
        jpeg_decoder::PixelFormat::RGB24 => {
            let (pixels, _) = pixels.as_chunks::<3>();
            for pixel in pixels {
                output.push(rgb_to_luma(pixel[0], pixel[1], pixel[2]));
            }
        }
        jpeg_decoder::PixelFormat::CMYK32 => {
            let (pixels, _) = pixels.as_chunks::<4>();
            for pixel in pixels {
                output.push(cmyk_to_luma(pixel[0], pixel[1], pixel[2], pixel[3]));
            }
        }
    }
    if output.len() < width.saturating_mul(height) {
        return Err("JPEG scan is truncated".to_owned());
    }
    output.truncate(width.saturating_mul(height));
    GrayImage::new(width, height, output)
}

fn decode_ccitt<F>(
    data: &[u8],
    dict: &Dict,
    parameter: Option<&Value>,
    resolve: &F,
) -> Result<GrayImage, String>
where
    F: Fn(&Value) -> Value,
{
    let params = parameter
        .and_then(Value::as_dict)
        .cloned()
        .unwrap_or_default();
    let width = int_from(&params, "Columns", resolve)
        .unwrap_or_else(|| int_from(dict, "Width", resolve).unwrap_or(1728))
        .max(1) as usize;
    let height = int_from(&params, "Rows", resolve)
        .unwrap_or_else(|| int_from(dict, "Height", resolve).unwrap_or(0))
        .max(0) as usize;
    if height == 0 {
        return Err("CCITT scan has no row count".to_owned());
    }
    if width.saturating_mul(height) > 25_000_000 {
        return Err(format!(
            "CCITT image is too large to decode ({width}x{height})"
        ));
    }
    let black_is_one = bool_from(&params, "BlackIs1", resolve).unwrap_or(false);
    let k = int_from(&params, "K", resolve).unwrap_or(-1);
    let mut pixels = vec![255u8; width.saturating_mul(height)];
    let mut line = 0usize;
    let mut put_line = |transitions: &[u32]| {
        if line >= height {
            return;
        }
        for (x, color) in fax::decoder::pels(transitions, width as u32).enumerate() {
            if x >= width {
                break;
            }
            let dark = color == fax::Color::Black;
            pixels[line * width + x] = if dark != black_is_one { 0 } else { 255 };
        }
        line += 1;
    };
    let decoded = if k < 0 {
        fax::decoder::decode_g4(
            data.iter().copied(),
            width as u32,
            Some(height as u32),
            &mut put_line,
        )
    } else {
        fax::decoder::decode_g3(data.iter().copied(), &mut put_line)
    };
    if decoded.is_none() {
        return Err("cannot decode CCITT scan".to_owned());
    }
    // G3 images may omit trailing whitespace; keep the remaining rows white.
    GrayImage::new(width, height, pixels)
}

fn decode_raw<F>(data: &[u8], dict: &Dict, resolve: &F) -> Result<GrayImage, String>
where
    F: Fn(&Value) -> Value,
{
    let width = int_from(dict, "Width", resolve).unwrap_or(0).max(0) as usize;
    let height = int_from(dict, "Height", resolve).unwrap_or(0).max(0) as usize;
    if width == 0 || height == 0 {
        return Err("PDF image has no width or height".to_owned());
    }
    let image_mask = bool_from(dict, "ImageMask", resolve).unwrap_or(false);
    let bpc = if image_mask {
        1
    } else {
        int_from(dict, "BitsPerComponent", resolve)
            .unwrap_or(8)
            .clamp(1, 16) as usize
    };
    let (mut channels, palette) = color_space(dict, resolve);
    if image_mask {
        channels = 1;
    }
    let decode = decode_array(dict, resolve);
    let row_bits = width
        .checked_mul(channels)
        .and_then(|value| value.checked_mul(bpc))
        .ok_or_else(|| "PDF image dimensions are too large".to_owned())?;
    let row_bytes = row_bits.div_ceil(8);
    if row_bytes == 0 || data.len() < row_bytes.saturating_mul(height) {
        return Err("PDF image data is truncated".to_owned());
    }
    let pixel_count = width
        .checked_mul(height)
        .ok_or_else(|| "PDF image dimensions are too large".to_owned())?;
    if pixel_count > 25_000_000 {
        return Err(format!(
            "PDF image is too large to decode ({width}x{height})"
        ));
    }
    let mut output = vec![255u8; pixel_count];
    for y in 0..height {
        let row = &data[y * row_bytes..(y + 1) * row_bytes];
        for x in 0..width {
            let mut samples = Vec::with_capacity(channels);
            for channel in 0..channels {
                let index = (x * channels + channel) * bpc;
                let raw = read_bits(row, index, bpc);
                let normalized = normalize_sample(
                    raw,
                    bpc,
                    decode.get(channel * 2).copied().flatten(),
                    decode.get(channel * 2 + 1).copied().flatten(),
                );
                samples.push(normalized);
            }
            let luma = if image_mask {
                // An image mask paints where the sample is zero.
                if samples[0] < 128 { 0 } else { 255 }
            } else if let Some(ref palette) = palette {
                let index = samples[0] as usize * palette.channels;
                if index + 3 <= palette.bytes.len() {
                    rgb_to_luma(
                        palette.bytes[index],
                        palette.bytes[index + 1],
                        palette.bytes[index + 2],
                    )
                } else {
                    255
                }
            } else {
                match channels {
                    1 => samples[0],
                    3 => rgb_to_luma(samples[0], samples[1], samples[2]),
                    4 => cmyk_to_luma(samples[0], samples[1], samples[2], samples[3]),
                    _ => samples[0],
                }
            };
            output[y * width + x] = luma;
        }
    }
    GrayImage::new(width, height, output)
}

struct Palette {
    channels: usize,
    bytes: Vec<u8>,
}

fn color_space<F>(dict: &Dict, resolve: &F) -> (usize, Option<Palette>)
where
    F: Fn(&Value) -> Value,
{
    let Some(value) = dict.get("ColorSpace").map(resolve) else {
        return (1, None);
    };
    if let Value::Name(name) = value {
        return match name.as_str() {
            "DeviceRGB" | "CalRGB" | "Lab" => (3, None),
            "DeviceCMYK" => (4, None),
            "DeviceGray" | "CalGray" => (1, None),
            _ => (1, None),
        };
    }
    let Some(items) = value.as_array() else {
        return (1, None);
    };
    let mut items = items.to_vec();
    for item in &mut items {
        *item = resolve(item);
    }
    if items.first().and_then(Value::as_name) == Some("Indexed") && items.len() >= 4 {
        let base = items
            .get(1)
            .cloned()
            .unwrap_or(Value::Name("DeviceRGB".to_owned()));
        let (base_channels, _) = (
            match base {
                Value::Name(name) => match name.as_str() {
                    "DeviceRGB" | "CalRGB" => 3,
                    "DeviceCMYK" => 4,
                    _ => 1,
                },
                _ => 3,
            },
            (),
        );
        let lookup = match items.get(3) {
            Some(Value::Str(bytes)) => bytes.clone(),
            Some(Value::Stream(stream)) => decode_stream(stream).unwrap_or_default(),
            Some(Value::Name(name)) if name == "Identity" => {
                let high = items.get(2).and_then(Value::as_int).unwrap_or(255).max(0) as usize;
                (0..=high).map(|index| (index & 0xff) as u8).collect()
            }
            _ => Vec::new(),
        };
        return (
            base_channels,
            Some(Palette {
                channels: base_channels,
                bytes: lookup,
            }),
        );
    }
    let name = items
        .first()
        .and_then(Value::as_name)
        .unwrap_or("DeviceGray");
    let channels = match name {
        "DeviceRGB" | "CalRGB" | "Lab" => 3,
        "DeviceCMYK" => 4,
        "ICCBased" => items
            .get(1)
            .and_then(Value::as_stream)
            .and_then(|stream| int_from(&stream.dict, "N", resolve))
            .unwrap_or(3) as usize,
        _ => 1,
    };
    (channels, None)
}

fn decode_array<F>(dict: &Dict, resolve: &F) -> Vec<Option<f64>>
where
    F: Fn(&Value) -> Value,
{
    let Some(value) = dict.get("Decode").map(resolve) else {
        return Vec::new();
    };
    value
        .as_array()
        .map(|values| {
            values
                .iter()
                .map(|value| resolve(value).as_number())
                .collect()
        })
        .unwrap_or_default()
}

fn normalize_sample(raw: u16, bpc: usize, decode_min: Option<f64>, decode_max: Option<f64>) -> u8 {
    let max = ((1u32 << bpc.min(16)) - 1) as f64;
    let value = f64::from(raw) / max;
    let low = decode_min.unwrap_or(0.0);
    let high = decode_max.unwrap_or(1.0);
    let value = (low + value * (high - low)).clamp(0.0, 1.0);
    (value * 255.0).round() as u8
}

fn read_bits(data: &[u8], bit: usize, bits: usize) -> u16 {
    let mut value = 0u16;
    for offset in 0..bits.min(16) {
        let index = bit + offset;
        let byte = data.get(index / 8).copied().unwrap_or(0);
        let bit_value = (byte >> (7 - (index % 8))) & 1;
        value = (value << 1) | u16::from(bit_value);
    }
    value
}

fn int_from<F>(dict: &Dict, key: &str, resolve: &F) -> Option<i64>
where
    F: Fn(&Value) -> Value,
{
    dict.get(key).map(resolve).and_then(|value| value.as_int())
}

fn bool_from<F>(dict: &Dict, key: &str, resolve: &F) -> Option<bool>
where
    F: Fn(&Value) -> Value,
{
    match dict.get(key).map(resolve) {
        Some(Value::Bool(value)) => Some(value),
        _ => None,
    }
}

fn rgb_to_luma(red: u8, green: u8, blue: u8) -> u8 {
    ((u32::from(red) * 77 + u32::from(green) * 150 + u32::from(blue) * 29) >> 8) as u8
}

fn cmyk_to_luma(cyan: u8, magenta: u8, yellow: u8, black: u8) -> u8 {
    let cyan = u32::from(255 - cyan);
    let magenta = u32::from(255 - magenta);
    let yellow = u32::from(255 - yellow);
    let black = u32::from(255 - black);
    let red = (cyan * black) / 255;
    let green = (magenta * black) / 255;
    let blue = (yellow * black) / 255;
    rgb_to_luma(red as u8, green as u8, blue as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(dict: Dict, data: Vec<u8>) -> Stream {
        Stream { dict, data }
    }

    #[test]
    fn decodes_rgb_samples() {
        let mut dict = Dict::new();
        dict.insert("Width".to_owned(), Value::Int(2));
        dict.insert("Height".to_owned(), Value::Int(1));
        dict.insert("BitsPerComponent".to_owned(), Value::Int(8));
        dict.insert("ColorSpace".to_owned(), Value::Name("DeviceRGB".to_owned()));
        let image = decode(&stream(dict, vec![255, 255, 255, 0, 0, 0]), |value| {
            value.clone()
        })
        .unwrap();
        assert_eq!(image.width, 2);
        assert_eq!(image.pixel(0, 0), 255);
        assert_eq!(image.pixel(1, 0), 0);
    }

    #[test]
    fn decodes_one_bit_masks() {
        let mut dict = Dict::new();
        dict.insert("Width".to_owned(), Value::Int(8));
        dict.insert("Height".to_owned(), Value::Int(1));
        dict.insert("BitsPerComponent".to_owned(), Value::Int(1));
        dict.insert("ImageMask".to_owned(), Value::Bool(true));
        let image = decode(&stream(dict, vec![0b1010_0000]), |value| value.clone()).unwrap();
        assert_eq!(image.pixel(0, 0), 255);
        assert_eq!(image.pixel(1, 0), 0);
        assert_eq!(image.pixel(2, 0), 255);
    }

    #[test]
    fn decodes_lzw_image_data() {
        let encoded = [
            0x80, 0x15, 0x09, 0xe4, 0x22, 0x29, 0x3c, 0xa4, 0x4e, 0x27, 0x95, 0x20, 0x50, 0x48,
            0x34, 0x2e, 0x0b, 0x07, 0x84, 0xc0, 0x40,
        ];
        let decoded = decode_lzw(&encoded, None).unwrap();
        assert_eq!(decoded, b"TOBEORNOTTOBEORTOBEORNOT");
    }

    #[test]
    fn decodes_a_jpeg_scan() {
        let mut dict = Dict::new();
        dict.insert("Filter".to_owned(), Value::Name("DCTDecode".to_owned()));
        let image = decode(
            &stream(dict, include_bytes!("test_scan.jpg").to_vec()),
            |value| value.clone(),
        )
        .unwrap();
        assert_eq!((image.width, image.height), (900, 300));
        assert!(image.pixels.iter().any(|pixel| *pixel < 128));
    }

    #[test]
    fn downsample_preserves_at_least_one_pixel() {
        let image = GrayImage::new(100, 100, vec![0; 10_000]).unwrap();
        let (small, scale) = image.downsampled(100);
        assert_eq!((small.width, small.height), (10, 10));
        assert!((scale - 10.0).abs() < f64::EPSILON);
    }
}
