#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use powerup_core::template::{TemplateError, extract_placeholders, preview, render_value};
use powerup_core::{render, split_command};

fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn splits_plain_commands() {
    assert_eq!(
        split_command("echo hello world").unwrap(),
        vec!["echo", "hello", "world"]
    );
    assert_eq!(split_command("   ").unwrap(), Vec::<String>::new());
    assert_eq!(split_command("").unwrap(), Vec::<String>::new());
}

#[test]
fn splits_quoted_arguments() {
    assert_eq!(
        split_command(r#"sh -c "echo hi there""#).unwrap(),
        vec!["sh", "-c", "echo hi there"]
    );
    assert_eq!(
        split_command("sh -c 'echo hi there'").unwrap(),
        vec!["sh", "-c", "echo hi there"]
    );
    assert_eq!(
        split_command(r#"echo "a \"quoted\" word""#).unwrap(),
        vec!["echo", "a \"quoted\" word"]
    );
}

#[test]
fn keeps_empty_quoted_arguments() {
    assert_eq!(
        split_command(r#"echo "" ''"#).unwrap(),
        vec!["echo", "", ""]
    );
}

#[test]
fn splits_escaped_whitespace() {
    assert_eq!(
        split_command(r"echo hello\ world").unwrap(),
        vec!["echo", "hello world"]
    );
}

#[test]
fn rejects_unterminated_quotes() {
    assert_eq!(
        split_command("echo 'hi").unwrap_err(),
        TemplateError::UnterminatedQuote { quote: "single" }
    );
    assert_eq!(
        split_command("echo \"hi").unwrap_err(),
        TemplateError::UnterminatedQuote { quote: "double" }
    );
}

#[test]
fn rejects_a_dangling_escape() {
    assert_eq!(
        split_command("echo hi\\").unwrap_err(),
        TemplateError::DanglingEscape
    );
}

#[test]
fn extracts_placeholders() {
    assert_eq!(
        extract_placeholders("echo Hello, {{who}}!").unwrap(),
        vec!["who"]
    );
    assert_eq!(
        extract_placeholders("{{ a }}{{b}}").unwrap(),
        vec!["a", "b"]
    );
    assert_eq!(extract_placeholders("{{x}} {{x}}").unwrap(), vec!["x", "x"]);
    assert_eq!(
        extract_placeholders("no placeholders").unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn placeholder_errors_are_clear() {
    assert_eq!(
        extract_placeholders("echo {{").unwrap_err(),
        TemplateError::UnterminatedPlaceholder
    );
    assert_eq!(
        extract_placeholders("echo {{}}").unwrap_err(),
        TemplateError::EmptyPlaceholder
    );
    let message = TemplateError::UnknownPlaceholder {
        name: "who".to_owned(),
        declared: "one, two".to_owned(),
    }
    .to_string();
    assert!(message.contains("unknown placeholder `{{who}}`"));
    assert!(message.contains("one, two"));
}

#[test]
fn renders_values_into_arguments() {
    let args = render("echo Hello, {{who}}!", &values(&[("who", "world")])).unwrap();
    assert_eq!(args, vec!["echo", "Hello,", "world!"]);
}

#[test]
fn values_with_spaces_stay_one_argument() {
    let args = render("say {{msg}}", &values(&[("msg", "hello there")])).unwrap();
    assert_eq!(args, vec!["say", "hello there"]);
}

#[test]
fn values_with_quotes_are_literal() {
    let args = render("say {{msg}}", &values(&[("msg", "\"hi\"")])).unwrap();
    assert_eq!(args, vec!["say", "\"hi\""]);
}

#[test]
fn supports_spaces_inside_placeholders() {
    let args = render("echo {{ who }}", &values(&[("who", "world")])).unwrap();
    assert_eq!(args, vec!["echo", "world"]);
}

#[test]
fn supports_multiple_placeholders_in_one_argument() {
    let args = render(
        "echo {{first}}-{{second}}",
        &values(&[("first", "left"), ("second", "right")]),
    )
    .unwrap();
    assert_eq!(args, vec!["echo", "left-right"]);
}

#[test]
fn values_are_not_rescanned_for_placeholders() {
    let args = render("echo {{outer}}", &values(&[("outer", "{{inner}}")])).unwrap();
    assert_eq!(args, vec!["echo", "{{inner}}"]);
}

#[test]
fn unknown_placeholders_fail_with_the_declared_list() {
    let error = render("echo {{missing}}", &values(&[("who", "world")])).unwrap_err();
    match error {
        TemplateError::UnknownPlaceholder { name, declared } => {
            assert_eq!(name, "missing");
            assert_eq!(declared, "who");
        }
        other => panic!("expected unknown placeholder, got {other}"),
    }
}

#[test]
fn empty_command_is_rejected() {
    assert_eq!(
        render("   ", &BTreeMap::new()).unwrap_err(),
        TemplateError::EmptyCommand
    );
}

#[test]
fn reserved_marker_characters_are_rejected() {
    assert_eq!(
        render("echo \u{E000}", &BTreeMap::new()).unwrap_err(),
        TemplateError::ReservedCharacter
    );
}

#[test]
fn preview_falls_back_to_the_raw_template() {
    assert_eq!(
        preview("echo {{missing}}", &BTreeMap::new()),
        "echo {{missing}}"
    );
    assert_eq!(
        preview("echo {{who}}", &values(&[("who", "world")])),
        "echo world"
    );
}

#[test]
fn render_value_keeps_spaces_and_quotes_literal() {
    let values = BTreeMap::from([("who".to_owned(), "big world".to_owned())]);
    let rendered = render_value("Hello, {{who}}!", &values).unwrap();
    assert_eq!(rendered, "Hello, big world!");
}
