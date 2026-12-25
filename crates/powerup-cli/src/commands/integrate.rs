use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};

use crate::style::Printer;
use crate::util;

const CONFIG_FILE: &str = ".mcp.json";
const SERVER_NAME: &str = "powerup";

pub fn run(path: Option<&Path>, force: bool, printer: Printer, json_output: bool) -> Result<u8> {
    let root = match path {
        Some(path) => path.to_path_buf(),
        None => std::env::current_dir().context("could not determine the current directory")?,
    };
    if !root.is_dir() {
        bail!("project directory does not exist: `{}`", root.display());
    }
    let root = std::path::absolute(&root).unwrap_or(root);

    let powerups = root.join("powerups");
    fs::create_dir_all(&powerups)
        .with_context(|| format!("could not create `{}`", powerups.display()))?;

    let config_path = root.join(CONFIG_FILE);
    let mut config = read_config(&config_path)?;
    let servers = config
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(servers) = servers.as_object_mut() else {
        bail!(
            "`{}` has a non-object `mcpServers` value; fix it or choose another directory",
            config_path.display()
        );
    };

    let updated = servers.contains_key(SERVER_NAME);
    if updated && !force {
        bail!(
            "`{}` already configures the `{SERVER_NAME}` server; use --force to replace it",
            config_path.display()
        );
    }
    servers.insert(SERVER_NAME.to_owned(), server_entry());

    let mut rendered = serde_json::to_string_pretty(&config)
        .context("could not serialize the MCP configuration")?;
    rendered.push('\n');
    fs::write(&config_path, rendered)
        .with_context(|| format!("could not write `{}`", config_path.display()))?;

    if json_output {
        util::print_json(&json!({
            "path": root.display().to_string(),
            "configPath": config_path.display().to_string(),
            "powerupsDir": powerups.display().to_string(),
            "server": SERVER_NAME,
            "updated": updated,
        }))?;
        return Ok(0);
    }

    outln!(
        "{} integrated Powerup into {}",
        printer.sparkle(),
        printer.accent_bold(root.display().to_string())
    );
    outln!(
        "  {} {}",
        printer.bold("config:"),
        printer.accent(config_path.display().to_string())
    );
    outln!(
        "  {} {}",
        printer.bold("catalog:"),
        printer.accent(powerups.display().to_string())
    );
    outln!(
        "  {} {}",
        printer.bold("next:"),
        printer.accent("powerup new my-powerup")
    );
    Ok(0)
}

fn read_config(path: &Path) -> Result<Map<String, Value>> {
    if !path.exists() {
        return Ok(Map::new());
    }
    let raw =
        fs::read_to_string(path).with_context(|| format!("could not read `{}`", path.display()))?;
    if raw.trim().is_empty() {
        return Ok(Map::new());
    }
    let value: Value = serde_json::from_str(&raw)
        .with_context(|| format!("`{}` is not valid JSON", path.display()))?;
    match value {
        Value::Object(map) => Ok(map),
        _ => bail!("`{}` must contain a JSON object", path.display()),
    }
}

fn server_entry() -> Value {
    json!({
        "command": "powerup",
        "args": ["mcp"],
    })
}
