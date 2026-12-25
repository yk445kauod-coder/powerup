use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use powerup_core::paths::user_base_dir;
use powerup_core::{Paths, Scope, Store};
use serde_json::json;

use crate::style::Printer;
use crate::util;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone)]
struct Check {
    label: &'static str,
    status: Status,
    detail: String,
    hint: Option<String>,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warning",
            Self::Fail => "failure",
        }
    }
}

impl Check {
    fn ok(label: &'static str, detail: impl Into<String>) -> Self {
        Self {
            label,
            status: Status::Ok,
            detail: detail.into(),
            hint: None,
        }
    }

    fn warn(label: &'static str, detail: impl Into<String>) -> Self {
        Self {
            label,
            status: Status::Warn,
            detail: detail.into(),
            hint: None,
        }
    }

    fn fail(label: &'static str, detail: impl Into<String>) -> Self {
        Self {
            label,
            status: Status::Fail,
            detail: detail.into(),
            hint: None,
        }
    }

    fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

struct Section {
    title: &'static str,
    checks: Vec<Check>,
}

pub fn run(printer: Printer, json_output: bool) -> Result<u8> {
    let sections = [
        Section {
            title: "Environment",
            checks: environment_checks(),
        },
        Section {
            title: "Storage",
            checks: storage_checks(),
        },
        Section {
            title: "Settings",
            checks: settings_checks(),
        },
    ];

    let mut warnings = 0;
    let mut failures = 0;
    for section in &sections {
        for check in &section.checks {
            match check.status {
                Status::Warn => warnings += 1,
                Status::Fail => failures += 1,
                Status::Ok => {}
            }
        }
    }

    if json_output {
        let sections = sections
            .iter()
            .map(|section| {
                json!({
                    "title": section.title,
                    "checks": section.checks.iter().map(|check| json!({
                        "label": check.label,
                        "status": check.status.as_str(),
                        "detail": check.detail,
                        "hint": check.hint,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect::<Vec<_>>();
        util::print_json(&json!({
            "ok": failures == 0,
            "failures": failures,
            "warnings": warnings,
            "sections": sections,
        }))?;
        return Ok(if failures == 0 { 0 } else { 1 });
    }

    outln!(
        "{} {}",
        printer.sparkle(),
        printer.accent_bold("powerup doctor")
    );
    outln!();

    for section in &sections {
        outln!("{}", printer.accent_bold(section.title));
        for check in &section.checks {
            let symbol = match check.status {
                Status::Ok => printer.green("✓"),
                Status::Warn => printer.yellow("!"),
                Status::Fail => printer.red("✗"),
            };
            outln!("  {symbol} {:<20} {}", check.label, check.detail);
            if let Some(hint) = &check.hint {
                outln!("      {} {}", printer.dim("hint:"), printer.dim(hint));
            }
        }
        outln!();
    }

    if failures == 0 && warnings == 0 {
        outln!("{} all checks passed", printer.green("✓"));
    } else if failures == 0 {
        outln!(
            "{} {} warning(s), no failures",
            printer.yellow("!"),
            warnings
        );
    } else {
        outln!(
            "{} {} failure(s), {} warning(s)",
            printer.red("✗"),
            failures,
            warnings
        );
    }

    Ok(if failures == 0 { 0 } else { 1 })
}

fn environment_checks() -> Vec<Check> {
    let mut checks = Vec::new();

    checks.push(Check::ok(
        "os",
        format!("{} ({})", env::consts::OS, env::consts::ARCH),
    ));
    checks.push(Check::ok("powerup version", env!("CARGO_PKG_VERSION")));

    match dirs::home_dir() {
        Some(home) => checks.push(Check::ok("home directory", home.display().to_string())),
        None if env::var_os("POWERUP_HOME").is_some_and(|value| !value.is_empty()) => checks.push(
            Check::ok("home directory", "not needed (POWERUP_HOME is set)"),
        ),
        None => checks.push(
            Check::fail("home directory", "could not be determined")
                .hint("set HOME, or set POWERUP_HOME to choose a storage directory"),
        ),
    }

    match env::current_dir() {
        Ok(cwd) => checks.push(Check::ok("current directory", cwd.display().to_string())),
        Err(error) => checks.push(Check::fail("current directory", error.to_string())),
    }

    match env::var_os("PATH") {
        Some(path) if !path.is_empty() => {
            let count = env::split_paths(&path).count();
            checks.push(Check::ok("PATH", format!("{count} entries")));
        }
        _ => checks.push(
            Check::fail("PATH", "is not set or is empty")
                .hint("commands are looked up through PATH when they are not absolute"),
        ),
    }

    let shell = if cfg!(windows) { "cmd" } else { "sh" };
    match find_in_path(shell) {
        Some(path) => checks.push(Check::ok("shell", path.display().to_string())),
        None => checks.push(
            Check::warn("shell", format!("`{shell}` was not found in PATH")).hint(
                "direct commands still work; install a shell if a powerup relies on shell built-ins",
            ),
        ),
    }

    checks
}

fn storage_checks() -> Vec<Check> {
    let mut checks = Vec::new();

    let base = match user_base_dir() {
        Ok(base) => base,
        Err(error) => {
            checks.push(Check::fail("storage base", error.to_string()));
            return checks;
        }
    };

    match fs::metadata(&base) {
        Ok(metadata) if metadata.is_dir() => {
            checks.push(Check::ok("storage base", base.display().to_string()));
            checks.push(write_check(&base));
        }
        Ok(_) => checks.push(Check::fail(
            "storage base",
            format!("{} is not a directory", base.display()),
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => checks.push(
            Check::warn(
                "storage base",
                format!("{} does not exist yet", base.display()),
            )
            .hint("it is created automatically by `powerup install`"),
        ),
        Err(error) => checks.push(Check::fail(
            "storage base",
            format!("{}: {error}", base.display()),
        )),
    }

    let user_powerups = base.join("powerups");
    match fs::metadata(&user_powerups) {
        Ok(metadata) if metadata.is_dir() => checks.push(Check::ok(
            "installed powerups",
            user_powerups.display().to_string(),
        )),
        Ok(_) => checks.push(Check::fail(
            "installed powerups",
            format!("{} is not a directory", user_powerups.display()),
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => checks.push(
            Check::warn(
                "installed powerups",
                format!("{} does not exist yet", user_powerups.display()),
            )
            .hint("run `powerup install <path>` to create it"),
        ),
        Err(error) => checks.push(Check::fail(
            "installed powerups",
            format!("{}: {error}", user_powerups.display()),
        )),
    }

    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let local_powerups = cwd.join("powerups");
    match fs::metadata(&local_powerups) {
        Ok(metadata) if metadata.is_dir() => checks.push(Check::ok(
            "local powerups",
            local_powerups.display().to_string(),
        )),
        Ok(_) => checks.push(Check::fail(
            "local powerups",
            format!("{} is not a directory", local_powerups.display()),
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => checks.push(Check::ok(
            "local powerups",
            "not present (optional)".to_owned(),
        )),
        Err(error) => checks.push(Check::fail(
            "local powerups",
            format!("{}: {error}", local_powerups.display()),
        )),
    }

    let store = Store::new(Paths::new(base, cwd));
    match store.discover() {
        Ok(discovery) => {
            let invalid = discovery.problems.len();
            let valid = discovery.len();
            if invalid == 0 {
                checks.push(Check::ok(
                    "catalog",
                    format!("{valid} valid powerup(s), 0 invalid"),
                ));
            } else {
                let paths = discovery
                    .problems
                    .iter()
                    .map(|problem| problem.path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                checks.push(
                    Check::warn(
                        "catalog",
                        format!("{valid} valid powerup(s), {invalid} invalid"),
                    )
                    .hint(format!("fix or remove: {paths}")),
                );
            }

            let mut scopes: BTreeMap<&str, Vec<Scope>> = BTreeMap::new();
            for powerup in &discovery.powerups {
                scopes
                    .entry(powerup.name())
                    .or_default()
                    .push(powerup.scope);
            }
            let shadowed = scopes
                .iter()
                .filter(|(_, scopes)| {
                    scopes.contains(&Scope::Local) && scopes.contains(&Scope::User)
                })
                .map(|(name, _)| (*name).to_owned())
                .collect::<Vec<_>>();
            if !shadowed.is_empty() {
                checks.push(
                    Check::warn(
                        "shadowing",
                        format!("local copy wins for: {}", shadowed.join(", ")),
                    )
                    .hint("this is normal when you are developing an installed powerup"),
                );
            }
        }
        Err(error) => checks.push(Check::fail("catalog", error.to_string())),
    }

    checks
}

fn settings_checks() -> Vec<Check> {
    let mut checks = Vec::new();

    match env::var_os("POWERUP_HOME") {
        Some(value) if value.is_empty() => {
            checks.push(Check::fail("POWERUP_HOME", "is set but empty"))
        }
        Some(value) => checks.push(Check::ok(
            "POWERUP_HOME",
            PathBuf::from(value).display().to_string(),
        )),
        None => checks.push(Check::ok(
            "POWERUP_HOME",
            "not set (using your home directory)",
        )),
    }

    if env::var_os("NO_COLOR").is_some() {
        checks.push(Check::ok("NO_COLOR", "set (colors disabled)"));
    } else {
        checks.push(Check::ok("NO_COLOR", "not set"));
    }

    match env::var("RUST_LOG") {
        Ok(value) if !value.is_empty() => checks.push(Check::ok("RUST_LOG", value)),
        _ => checks.push(Check::ok("RUST_LOG", "not set")),
    }

    checks.push(Check::ok("MCP transport", "stdio (`powerup mcp`)"));

    let sandbox = powerup_core::sandbox_backend();
    if sandbox == "unsupported" {
        checks.push(
            Check::warn("sandbox", "no backend in this build")
                .hint("sandboxed powerups need Linux 6.7+; run them without sandbox elsewhere"),
        );
    } else {
        checks.push(Check::ok("sandbox", sandbox));
    }

    match env::var("POWERUP_REGISTRY") {
        Ok(value) if !value.is_empty() => checks.push(Check::ok("POWERUP_REGISTRY", value)),
        _ => checks.push(Check::ok(
            "POWERUP_REGISTRY",
            "not set (use --registry for search and install)",
        )),
    }

    checks
}

fn write_check(base: &Path) -> Check {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let probe = base.join(format!(".doctor-{}-{nanos}", std::process::id()));

    let result = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .and_then(|mut file| file.write_all(b"powerups"));
    let _ = fs::remove_file(&probe);

    match result {
        Ok(()) => Check::ok("storage writable", "yes"),
        Err(error) => Check::fail("storage writable", error.to_string()),
    }
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    let file = format!("{binary}{}", env::consts::EXE_SUFFIX);
    env::split_paths(&path)
        .map(|directory| directory.join(&file))
        .find(|candidate| candidate.is_file())
}
