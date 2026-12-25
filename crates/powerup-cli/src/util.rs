use anyhow::{Context, Result, bail};
use powerup_core::InputValues;
use serde_json::Value;

/// Parses repeated `KEY=VALUE` flags. Values may contain `=`, keys may not.
pub fn parse_inputs(raw: &[String]) -> Result<InputValues> {
    let mut values = InputValues::new();
    for entry in raw {
        let Some((key, value)) = entry.split_once('=') else {
            bail!("--input expects KEY=VALUE, got `{entry}`; for example --input who=world");
        };
        let key = key.trim();
        if key.is_empty() {
            bail!("--input needs a key before `=`; got `{entry}`");
        }
        if key.chars().any(char::is_whitespace) {
            bail!("input names cannot contain whitespace: `{key}`");
        }
        if values.insert(key.to_owned(), value.to_owned()).is_some() {
            bail!("input `{key}` was provided more than once");
        }
    }
    Ok(values)
}

/// Maps an OS process exit code onto an `ExitCode`-friendly byte.
pub fn exit_code(code: i32) -> u8 {
    u8::try_from(code).unwrap_or(1)
}

/// Writes pretty JSON to stdout for agent and shell integrations.
pub fn print_json(value: &Value) -> Result<()> {
    let text = serde_json::to_string_pretty(value).context("could not serialize JSON output")?;
    outln!("{text}");
    Ok(())
}
