//! WebAssembly ABI for the `pdf-table` powerup.
//!
//! The host writes a JSON request into guest memory, calls `powerup_run`, and
//! reads a JSON response. All PDF parsing happens in this crate; no Python,
//! WASI filesystem, network, or external PDF package is involved.

mod image;
mod ocr;
mod pdf;
mod security;
mod table;

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use base64::Engine as _;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Request {
    inputs: BTreeMap<String, String>,
    #[serde(default)]
    files: BTreeMap<String, String>,
    #[serde(default)]
    file_errors: BTreeMap<String, String>,
}

#[derive(Serialize)]
struct Response {
    stdout: String,
    stderr: String,
    exit_code: i32,
}

impl Response {
    fn error(message: impl Into<String>) -> Self {
        Self {
            stdout: String::new(),
            stderr: format!("error: {}\n", message.into()),
            exit_code: 2,
        }
    }
}

thread_local! {
    static OUTPUT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn powerup_alloc(len: u32) -> u32 {
    let mut bytes = Vec::<u8>::with_capacity(len as usize);
    let pointer = bytes.as_mut_ptr();
    std::mem::forget(bytes);
    pointer as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn powerup_run(pointer: u32, len: u32) -> i32 {
    let input = unsafe { std::slice::from_raw_parts(pointer as *const u8, len as usize) };
    let response = catch_unwind(AssertUnwindSafe(|| handle(input)))
        .unwrap_or_else(|_| Response::error("internal parser error; the PDF was not modified"));
    let encoded = serde_json::to_vec(&response).unwrap_or_else(|_| {
        br#"{"stdout":"","stderr":"error: cannot encode response\n","exit_code":2}"#.to_vec()
    });
    OUTPUT.with(|output| *output.borrow_mut() = encoded);
    response.exit_code
}

#[unsafe(no_mangle)]
pub extern "C" fn powerup_output_ptr() -> u32 {
    OUTPUT.with(|output| output.borrow().as_ptr() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn powerup_output_len() -> u32 {
    OUTPUT.with(|output| output.borrow().len() as u32)
}

fn handle(input: &[u8]) -> Response {
    let request: Request = match serde_json::from_slice(input) {
        Ok(request) => request,
        Err(error) => return Response::error(format!("invalid guest request: {error}")),
    };
    match run(&request) {
        Ok(stdout) => Response {
            stdout,
            stderr: String::new(),
            exit_code: 0,
        },
        Err(error) => Response::error(error),
    }
}

fn run(request: &Request) -> Result<String, String> {
    let pdf_path = request
        .inputs
        .get("pdf")
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "input `pdf` is required".to_owned())?;
    let encoded = request.files.get("pdf").ok_or_else(|| {
        request.file_errors.get("pdf").map_or_else(
            || format!("cannot read `{pdf_path}`"),
            |error| format!("cannot read `{pdf_path}`: {error}"),
        )
    })?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|error| format!("cannot decode `{pdf_path}`: {error}"))?;
    let format = request.inputs.get("format").map_or("csv", String::as_str);
    if !matches!(format, "csv" | "json") {
        return Err(format!("`{format}` is not a format; use csv or json"));
    }
    let page: i64 = request
        .inputs
        .get("page")
        .map_or(Ok(1), |value| value.trim().parse())
        .map_err(|_| "page must be a whole number".to_owned())?;
    let password = request.inputs.get("password").map_or("", String::as_str);
    let ocr_mode = request
        .inputs
        .get("ocr")
        .map_or("auto", String::as_str)
        .trim();
    if !matches!(ocr_mode, "auto" | "always" | "off") {
        return Err(format!(
            "`{ocr_mode}` is not an OCR mode; use auto, always, or off"
        ));
    }
    if page < 0 {
        return Err("page must be 0 or greater".to_owned());
    }
    let all_pages = page == 0;
    let pages =
        pdf::parse_pdf(&bytes, page as usize, password).map_err(|error| error.to_string())?;
    let mut stdout = String::new();
    let mut seen_headers: Vec<Vec<String>> = Vec::new();
    let mut emitted = false;
    for page in pages {
        let mut fragments = page.fragments;
        let mut rules = page.rules;
        let mut ocr_used = false;
        let should_ocr = !page.images.is_empty()
            && (ocr_mode == "always" || (ocr_mode == "auto" && fragments.is_empty()));
        if should_ocr {
            for placed in &page.images {
                let ocr = ocr::recognize(&placed.gray)?;
                ocr_used = true;
                for word in &ocr.words {
                    if word.confidence < 0.2 || word.x1 <= word.x0 {
                        continue;
                    }
                    let x = placed.x + word.x0 as f64 / ocr.width as f64 * placed.width;
                    let y = placed.y
                        + (ocr.height.saturating_sub(word.baseline)) as f64 / ocr.height as f64
                            * placed.height;
                    let size =
                        word.y1.saturating_sub(word.y0) as f64 / ocr.height as f64 * placed.height;
                    fragments.push(pdf::Fragment {
                        x,
                        y,
                        text: word.text.clone(),
                        size,
                    });
                }
                for rule in &ocr.rules {
                    let x1 = placed.x + rule.x1 / ocr.width as f64 * placed.width;
                    let x2 = placed.x + rule.x2 / ocr.width as f64 * placed.width;
                    let y1 = placed.y
                        + (ocr.height as f64 - rule.y1) / ocr.height as f64 * placed.height;
                    let y2 = placed.y
                        + (ocr.height as f64 - rule.y2) / ocr.height as f64 * placed.height;
                    rules.push(pdf::Rule { x1, y1, x2, y2 });
                }
            }
        }
        let rows = table::table_rows(table::group_rows(fragments), &rules);
        if rows.is_empty() {
            if all_pages {
                continue;
            }
            if page.image_count > 0 {
                if ocr_used {
                    return Err(format!(
                        "page {} is an image-only scan, but the embedded OCR engine could not read any text",
                        page.number
                    ));
                }
                if let Some(error) = page.image_errors.first() {
                    return Err(format!(
                        "page {} is an image-only scan whose image cannot be decoded: {error}",
                        page.number
                    ));
                }
                return Err(format!(
                    "page {} is an image-only scan without an OCR text layer",
                    page.number
                ));
            }
            return Err(format!("page {} has no positioned table text", page.number));
        }
        let header = rows[0].clone();
        let data_rows = &rows[1..];
        let mut emit_header = true;
        if all_pages {
            if seen_headers.contains(&header) {
                emit_header = false;
            } else {
                seen_headers.push(header.clone());
            }
            if data_rows.is_empty() && !emit_header {
                continue;
            }
        }
        emitted = true;
        if format == "json" {
            stdout.push_str(&json_table(page.number, &header, data_rows));
            stdout.push('\n');
        } else {
            if emit_header {
                write_csv_row(&mut stdout, &header);
            }
            for row in data_rows {
                write_csv_row(&mut stdout, row);
            }
        }
    }
    if !emitted {
        return Err(
            "no positioned table text was found; check that the scan contains a readable table"
                .to_owned(),
        );
    }
    Ok(stdout)
}

fn json_table(page: usize, header: &[String], rows: &[Vec<String>]) -> String {
    let header_json = header
        .iter()
        .map(|value| serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned()))
        .collect::<Vec<_>>()
        .join(", ");
    let records = rows
        .iter()
        .map(|row| {
            let fields = header
                .iter()
                .zip(row.iter())
                .map(|(key, value)| {
                    format!(
                        "{}: {}",
                        serde_json::to_string(key).unwrap_or_else(|_| "\"\"".to_owned()),
                        serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("{{{fields}}}")
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("{{\"page\": {page}, \"header\": [{header_json}], \"rows\": [{records}]}}")
}

fn write_csv_row(output: &mut String, row: &[String]) {
    let mut line = String::new();
    for (index, cell) in row.iter().enumerate() {
        if index > 0 {
            line.push(',');
        }
        let quote = cell.contains([',', '"', '\n', '\r']);
        if quote {
            line.push('"');
        }
        line.push_str(&cell.replace('"', "\"\""));
        if quote {
            line.push('"');
        }
    }
    line.push('\n');
    output.push_str(&line);
}
