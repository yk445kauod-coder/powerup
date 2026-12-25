use std::collections::BTreeMap;

use thiserror::Error;

/// Marker characters used while substituting values without letting values
/// influence command tokenization.
const MARKER_START: char = '\u{E000}';
const MARKER_END: char = '\u{E001}';

/// Errors raised while reading or rendering a command template.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TemplateError {
    #[error("unterminated placeholder: found `{{{{` without a closing `}}}}`")]
    UnterminatedPlaceholder,

    #[error("empty placeholder `{{{{}}}}`; use `{{{{name}}}}`")]
    EmptyPlaceholder,

    #[error("unknown placeholder `{{{{{name}}}}}`; declared inputs: {declared}")]
    UnknownPlaceholder { name: String, declared: String },

    #[error("the command contains U+E000 or U+E001, which Powerup reserves for substitution")]
    ReservedCharacter,

    #[error("unterminated {quote} quote")]
    UnterminatedQuote { quote: &'static str },

    #[error("the command ends with a dangling backslash")]
    DanglingEscape,

    #[error("the powerup command is empty")]
    EmptyCommand,
}

/// Returns every placeholder used by a command, in order of appearance.
///
/// `{{ name }}` and `{{name}}` are equivalent.
pub fn extract_placeholders(template: &str) -> Result<Vec<String>, TemplateError> {
    let mut names = Vec::new();
    let mut rest = template;

    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            return Err(TemplateError::UnterminatedPlaceholder);
        };
        let name = after[..end].trim();
        if name.is_empty() {
            return Err(TemplateError::EmptyPlaceholder);
        }
        names.push(name.to_owned());
        rest = &after[end + 2..];
    }

    Ok(names)
}

/// Splits a command into arguments using shell-like quoting rules.
///
/// Quotes group text and are removed. Backslash escapes the next character
/// outside single quotes and inside double quotes.
pub fn split_command(input: &str) -> Result<Vec<String>, TemplateError> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Quote {
        None,
        Single,
        Double,
    }

    let mut args = Vec::new();
    let mut current = String::new();
    let mut has_token = false;
    let mut quote = Quote::None;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match quote {
            Quote::None => match ch {
                '\'' => {
                    quote = Quote::Single;
                    has_token = true;
                }
                '"' => {
                    quote = Quote::Double;
                    has_token = true;
                }
                '\\' => {
                    let escaped = chars.next().ok_or(TemplateError::DanglingEscape)?;
                    current.push(escaped);
                    has_token = true;
                }
                ch if ch.is_whitespace() => {
                    if has_token {
                        args.push(std::mem::take(&mut current));
                        has_token = false;
                    }
                }
                ch => {
                    current.push(ch);
                    has_token = true;
                }
            },
            Quote::Single => {
                if ch == '\'' {
                    quote = Quote::None;
                } else {
                    current.push(ch);
                }
            }
            Quote::Double => {
                if ch == '"' {
                    quote = Quote::None;
                } else if ch == '\\' {
                    let escaped = chars.next().ok_or(TemplateError::DanglingEscape)?;
                    current.push(escaped);
                } else {
                    current.push(ch);
                }
            }
        }
    }

    match quote {
        Quote::Single => return Err(TemplateError::UnterminatedQuote { quote: "single" }),
        Quote::Double => return Err(TemplateError::UnterminatedQuote { quote: "double" }),
        Quote::None => {}
    }

    if has_token {
        args.push(current);
    }

    Ok(args)
}

/// Renders a command template into concrete arguments.
///
/// Values are inserted into their token after tokenization, so spaces and
/// quotes inside a value can never create extra arguments.
pub fn render(
    template: &str,
    values: &BTreeMap<String, String>,
) -> Result<Vec<String>, TemplateError> {
    let (marked, replacements) = mark_template(template, values)?;
    let mut args = split_command(&marked)?;
    for arg in &mut args {
        *arg = substitute_markers(arg, &replacements);
    }
    if args.is_empty() {
        return Err(TemplateError::EmptyCommand);
    }
    Ok(args)
}

/// Renders a template into one string, without command tokenization.
pub fn render_value(
    template: &str,
    values: &BTreeMap<String, String>,
) -> Result<String, TemplateError> {
    let (marked, replacements) = mark_template(template, values)?;
    Ok(substitute_markers(&marked, &replacements))
}

fn mark_template(
    template: &str,
    values: &BTreeMap<String, String>,
) -> Result<(String, Vec<(String, String)>), TemplateError> {
    if template.contains(MARKER_START) || template.contains(MARKER_END) {
        return Err(TemplateError::ReservedCharacter);
    }

    let mut marked = String::with_capacity(template.len());
    let mut replacements: Vec<(String, String)> = Vec::new();
    let mut rest = template;

    while let Some(start) = rest.find("{{") {
        marked.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            return Err(TemplateError::UnterminatedPlaceholder);
        };
        let name = after[..end].trim();
        if name.is_empty() {
            return Err(TemplateError::EmptyPlaceholder);
        }
        let Some(value) = values.get(name) else {
            let declared = if values.is_empty() {
                "none".to_owned()
            } else {
                values.keys().cloned().collect::<Vec<_>>().join(", ")
            };
            return Err(TemplateError::UnknownPlaceholder {
                name: name.to_owned(),
                declared,
            });
        };
        let marker = format!("{MARKER_START}{}{MARKER_END}", replacements.len());
        marked.push_str(&marker);
        replacements.push((marker, value.clone()));
        rest = &after[end + 2..];
    }
    marked.push_str(rest);
    Ok((marked, replacements))
}

fn substitute_markers(arg: &str, replacements: &[(String, String)]) -> String {
    let mut output = String::with_capacity(arg.len());
    let mut rest = arg;

    while let Some(start) = rest.find(MARKER_START) {
        output.push_str(&rest[..start]);
        let after = &rest[start + MARKER_START.len_utf8()..];
        let Some(end) = after.find(MARKER_END) else {
            output.push_str(&rest[start..]);
            return output;
        };
        let index = after[..end].parse::<usize>();
        if let Ok(index) = index
            && let Some((_, value)) = replacements.get(index)
        {
            output.push_str(value);
        } else {
            output.push_str(
                &rest[start..start + MARKER_START.len_utf8() + end + MARKER_END.len_utf8()],
            );
        }
        rest = &after[end + MARKER_END.len_utf8()..];
    }

    output.push_str(rest);
    output
}

/// Renders a command and joins it back into one string, used for error messages.
pub fn preview(template: &str, values: &BTreeMap<String, String>) -> String {
    match render(template, values) {
        Ok(args) => args.join(" "),
        Err(_) => template.to_owned(),
    }
}
