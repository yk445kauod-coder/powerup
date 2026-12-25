//! Tiny, predictable conditions for flow steps.
//!
//! Conditions are not a programming language. They support a rendered value,
//! `==`, `!=`, `contains`, `starts_with` and `ends_with`, which covers the
//! common "run this step when the format is csv" cases without inventing a
//! second template language.

use crate::error::{Error, Result};
use crate::runner::InputValues;
use crate::template::render_value;

/// Evaluates one flow condition against the current state.
pub fn evaluate(condition: &str, values: &InputValues) -> Result<bool> {
    let condition = condition.trim();
    if condition.is_empty() {
        return Err(flow_error("a `when` condition must not be empty"));
    }

    for (operator, kind) in [
        (" contains ", Operator::Contains),
        (" starts_with ", Operator::StartsWith),
        (" ends_with ", Operator::EndsWith),
        (" == ", Operator::Equal),
        (" != ", Operator::NotEqual),
    ] {
        if let Some((left, right)) = condition.split_once(operator) {
            let left = render_value(left.trim(), values).map_err(template_error)?;
            let right = render_value(right.trim(), values).map_err(template_error)?;
            return Ok(match kind {
                Operator::Contains => left.contains(&right),
                Operator::StartsWith => left.starts_with(&right),
                Operator::EndsWith => left.ends_with(&right),
                Operator::Equal => left == right,
                Operator::NotEqual => left != right,
            });
        }
    }

    let value = render_value(condition, values).map_err(template_error)?;
    Ok(is_truthy(&value))
}

/// Returns true for the conventional positive literals.
pub fn is_truthy(value: &str) -> bool {
    !matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "" | "0" | "false" | "no" | "off"
    )
}

#[derive(Clone, Copy)]
enum Operator {
    Contains,
    StartsWith,
    EndsWith,
    Equal,
    NotEqual,
}

fn template_error(error: crate::template::TemplateError) -> Error {
    flow_error(error.to_string())
}

fn flow_error(message: impl Into<String>) -> Error {
    Error::Flow {
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn values() -> InputValues {
        InputValues::from([
            ("format".to_owned(), "csv".to_owned()),
            ("empty".to_owned(), String::new()),
            ("enabled".to_owned(), "true".to_owned()),
        ])
    }

    #[test]
    fn compares_rendered_values() {
        let values = values();
        assert!(evaluate("{{format}} == csv", &values).unwrap());
        assert!(!evaluate("{{format}} != csv", &values).unwrap());
        assert!(evaluate("{{format}} contains sv", &values).unwrap());
        assert!(evaluate("{{format}} starts_with cs", &values).unwrap());
        assert!(evaluate("{{format}} ends_with sv", &values).unwrap());
    }

    #[test]
    fn truthiness_is_conservative() {
        let values = values();
        assert!(evaluate("{{enabled}}", &values).unwrap());
        assert!(!evaluate("{{empty}}", &values).unwrap());
        assert!(!evaluate("false", &values).unwrap());
        assert!(evaluate("yes", &values).unwrap());
    }

    #[test]
    fn empty_condition_is_an_error() {
        assert!(evaluate("   ", &values()).is_err());
    }
}
