//! Positioned-row/column reconstruction for PDF text fragments.

use std::collections::BTreeMap;

use crate::pdf::{Fragment, Rule};

pub struct Row {
    pub y: f64,
    pub fragments: Vec<Fragment>,
}

pub fn group_rows(mut fragments: Vec<Fragment>) -> Vec<Row> {
    fragments.retain(|fragment| !fragment.text.trim().is_empty());
    fragments.sort_by(|left, right| {
        right
            .y
            .total_cmp(&left.y)
            .then_with(|| left.x.total_cmp(&right.x))
    });
    let mut rows: Vec<Row> = Vec::new();
    for fragment in fragments {
        if let Some(last) = rows.last_mut()
            && (last.y - fragment.y).abs() <= 3.0
        {
            last.fragments.push(fragment);
        } else {
            rows.push(Row {
                y: fragment.y,
                fragments: vec![fragment],
            });
        }
    }
    for row in &mut rows {
        row.fragments
            .sort_by(|left, right| left.x.total_cmp(&right.x));
    }
    rows
}

pub fn table_rows(rows: Vec<Row>, rules: &[Rule]) -> Vec<Vec<String>> {
    let rows = filter_by_size(rows);
    if let Some(table) = table_rows_from_rules(&rows, rules) {
        return table;
    }
    let mut anchor_values = anchors(&rows);
    if anchor_values.len() < 2 {
        return Vec::new();
    }
    let candidates: Vec<Row> = rows
        .into_iter()
        .filter(|row| row_columns(row, &anchor_values).len() >= 2)
        .collect();
    if candidates.is_empty() {
        return Vec::new();
    }
    let mut cluster = vertical_cluster(candidates);
    let refined = anchors(&cluster);
    if refined.len() >= 2 {
        anchor_values = refined;
        cluster.retain(|row| row_columns(row, &anchor_values).len() >= 2);
    }
    if cluster.is_empty() {
        return Vec::new();
    }
    let mut output: Vec<Vec<String>> = Vec::new();
    for row in &cluster {
        let mut cells: Vec<Vec<String>> = vec![Vec::new(); anchor_values.len()];
        for (index, fragment) in row_columns(row, &anchor_values) {
            cells[index].push(fragment.text.trim().to_owned());
        }
        let values: Vec<String> = cells
            .into_iter()
            .map(|parts| parts.join(" ").trim().to_owned())
            .collect();
        if values.iter().any(|value| !value.is_empty()) {
            output.push(values);
        }
    }
    while output.first().is_some_and(|values| {
        values.iter().filter(|value| !value.is_empty()).count() < anchor_values.len()
    }) {
        output.remove(0);
    }
    let Some(header) = output.first().cloned() else {
        return Vec::new();
    };
    let mut cleaned = vec![header.clone()];
    for values in output.into_iter().skip(1) {
        if values == header || is_summary(&values) {
            continue;
        }
        cleaned.push(values);
    }
    cleaned
}

fn table_rows_from_rules(rows: &[Row], rules: &[Rule]) -> Option<Vec<Vec<String>>> {
    let mut vertical: Vec<f64> = rules
        .iter()
        .filter(|rule| (rule.x1 - rule.x2).abs() <= 1.0 && (rule.y1 - rule.y2).abs() >= 8.0)
        .map(|rule| (rule.x1 + rule.x2) / 2.0)
        .collect();
    vertical.sort_by(f64::total_cmp);
    let mut boundaries: Vec<f64> = Vec::new();
    for x in vertical {
        if boundaries.last().is_none_or(|last| x - last > 2.0) {
            boundaries.push(x);
        }
    }
    if boundaries.len() < 3 {
        return None;
    }
    let columns = boundaries.len() - 1;
    let lowest = rules
        .iter()
        .filter(|rule| (rule.x1 - rule.x2).abs() <= 1.0)
        .map(|rule| rule.y1.min(rule.y2))
        .reduce(f64::min)
        .unwrap_or(f64::NEG_INFINITY);
    let highest = rules
        .iter()
        .filter(|rule| (rule.x1 - rule.x2).abs() <= 1.0)
        .map(|rule| rule.y1.max(rule.y2))
        .reduce(f64::max)
        .unwrap_or(f64::INFINITY);
    let mut output: Vec<Vec<String>> = Vec::new();
    for row in rows {
        if row.y < lowest - 2.0 || row.y > highest + 2.0 {
            continue;
        }
        let mut cells: Vec<Vec<String>> = vec![Vec::new(); columns];
        for fragment in &row.fragments {
            if fragment.text.trim().is_empty() || fragment.x < boundaries[0] - 2.0 {
                continue;
            }
            let mut column = 0;
            for index in 1..boundaries.len() {
                if fragment.x + 2.0 >= boundaries[index] {
                    column = index - 1;
                }
            }
            cells[column].push(fragment.text.trim().to_owned());
        }
        let values: Vec<String> = cells
            .into_iter()
            .map(|parts| parts.join(" ").trim().to_owned())
            .collect();
        if values.iter().filter(|value| !value.is_empty()).count() >= 2 {
            output.push(values);
        }
    }
    clean_rows(output, columns)
}

fn clean_rows(mut output: Vec<Vec<String>>, columns: usize) -> Option<Vec<Vec<String>>> {
    while output
        .first()
        .is_some_and(|values| values.iter().filter(|value| !value.is_empty()).count() < columns)
    {
        output.remove(0);
    }
    let Some(header) = output.first().cloned() else {
        return None;
    };
    let mut cleaned = vec![header.clone()];
    for values in output.into_iter().skip(1) {
        if values == header || is_summary(&values) {
            continue;
        }
        cleaned.push(values);
    }
    Some(cleaned)
}

fn anchors(rows: &[Row]) -> Vec<f64> {
    let mut positions = Vec::new();
    for row in rows {
        let nonempty = row
            .fragments
            .iter()
            .filter(|fragment| !fragment.text.trim().is_empty())
            .count();
        if nonempty >= 2 {
            for fragment in &row.fragments {
                if !fragment.text.trim().is_empty() {
                    positions.push(fragment.x);
                }
            }
        }
    }
    positions.sort_by(f64::total_cmp);
    let mut clusters: Vec<Vec<f64>> = Vec::new();
    for position in positions {
        if clusters
            .last()
            .and_then(|cluster| cluster.last())
            .is_none_or(|last| position - last > 9.0)
        {
            clusters.push(vec![position]);
        } else if let Some(last) = clusters.last_mut() {
            last.push(position);
        }
    }
    let mut supported = Vec::new();
    for cluster in clusters {
        let candidate = median(&cluster);
        let count = rows
            .iter()
            .filter(|row| {
                row.fragments.iter().any(|fragment| {
                    !fragment.text.trim().is_empty() && (fragment.x - candidate).abs() <= 9.0
                })
            })
            .count();
        if count >= rows.len().min(2) {
            supported.push(candidate);
        }
    }
    supported
}

fn row_columns<'a>(row: &'a Row, anchors: &[f64]) -> Vec<(usize, &'a Fragment)> {
    let mut result = Vec::new();
    for fragment in &row.fragments {
        if fragment.text.trim().is_empty() {
            continue;
        }
        let mut best = 0;
        let mut distance = f64::INFINITY;
        for (index, anchor) in anchors.iter().enumerate() {
            let current = (anchor - fragment.x).abs();
            if current < distance {
                distance = current;
                best = index;
            }
        }
        if distance <= 12.0 {
            result.push((best, fragment));
        }
    }
    result
}

fn vertical_cluster(rows: Vec<Row>) -> Vec<Row> {
    if rows.len() < 2 {
        return rows;
    }
    let mut ordered = rows;
    ordered.sort_by(|left, right| right.y.total_cmp(&left.y));
    let gaps: Vec<f64> = ordered
        .windows(2)
        .map(|pair| (pair[0].y - pair[1].y).abs())
        .collect();
    let typical = median(&gaps);
    let threshold = (typical * 1.8).clamp(16.0, 60.0);
    let mut clusters: Vec<Vec<Row>> = Vec::new();
    for row in ordered {
        if let Some(last) = clusters.last()
            && last
                .last()
                .is_some_and(|previous| previous.y - row.y <= threshold)
        {
            if let Some(cluster) = clusters.last_mut() {
                cluster.push(row);
            }
        } else {
            clusters.push(vec![row]);
        }
    }
    clusters
        .into_iter()
        .max_by_key(Vec::len)
        .unwrap_or_default()
}

fn filter_by_size(rows: Vec<Row>) -> Vec<Row> {
    let sizes: Vec<String> = rows
        .iter()
        .flat_map(|row| row.fragments.iter())
        .filter(|fragment| !fragment.text.trim().is_empty() && fragment.size > 0.0)
        .map(|fragment| format!("{:.1}", fragment.size))
        .collect();
    if sizes.is_empty() {
        return rows;
    }
    let mut counts = BTreeMap::new();
    for size in sizes {
        *counts.entry(size).or_insert(0usize) += 1;
    }
    let body = counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .and_then(|(size, _)| size.parse::<f64>().ok())
        .unwrap_or(0.0);
    let limit = body * 1.5;
    rows.into_iter()
        .filter_map(|row| {
            let fragments: Vec<Fragment> = row
                .fragments
                .into_iter()
                .filter(|fragment| fragment.size <= 0.0 || fragment.size <= limit)
                .collect();
            if fragments.is_empty() {
                None
            } else {
                Some(Row {
                    y: row.y,
                    fragments,
                })
            }
        })
        .collect()
}

fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut ordered = values.to_vec();
    ordered.sort_by(f64::total_cmp);
    let middle = ordered.len() / 2;
    if ordered.len() % 2 == 0 {
        (ordered[middle - 1] + ordered[middle]) / 2.0
    } else {
        ordered[middle]
    }
}

fn is_summary(values: &[String]) -> bool {
    let filled: Vec<String> = values
        .iter()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .collect();
    filled.iter().take(2).any(|value| {
        let lower = value.to_ascii_lowercase();
        lower
            .split(|character: char| !character.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .any(|word| {
                matches!(
                    word,
                    "total"
                        | "subtotal"
                        | "tax"
                        | "vat"
                        | "shipping"
                        | "discount"
                        | "balance"
                        | "due"
                )
            })
    })
}
