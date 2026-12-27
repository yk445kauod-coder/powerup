//! WebAssembly execution for powerups whose implementation is Rust.
//!
//! A guest exports `powerup_alloc`, `powerup_run`, `powerup_output_ptr` and
//! `powerup_output_len`. The host passes a JSON request and reads a JSON
//! response from guest memory, so no WASI filesystem or network access is
//! granted implicitly.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use wasmi::{Config, Engine, Linker, Module, Store};

use crate::error::{Error, Result};
use crate::model::{InputKind, WasmSpec};
use crate::runner::{InputValues, RunOptions, RunOutcome, absolute_path};
use crate::validate::LoadedPowerup;

#[derive(Serialize)]
struct GuestRequest {
    name: String,
    inputs: InputValues,
    files: BTreeMap<String, String>,
    file_errors: BTreeMap<String, String>,
    cwd: String,
}

#[derive(Deserialize, Default)]
struct GuestResponse {
    #[serde(default)]
    stdout: String,
    #[serde(default)]
    stderr: String,
    #[serde(default)]
    exit_code: i32,
}

/// Runs a Wasm powerup, resolving path inputs into base64 file payloads.
pub async fn run(
    powerup: &LoadedPowerup,
    spec: &WasmSpec,
    values: &InputValues,
    options: &RunOptions,
) -> Result<RunOutcome> {
    let artifact = spec.artifact.trim();
    if artifact.is_empty() {
        return Err(Error::Wasm {
            path: powerup.root().to_path_buf(),
            message: "wasm.artifact is empty".to_owned(),
        });
    }
    let wasm_path = powerup.root().join(artifact);
    let wasm = fs::read(&wasm_path).map_err(|source| Error::Read {
        path: wasm_path.clone(),
        source,
    })?;
    let request = build_request(powerup, values, options)?;
    let name = powerup.name().to_owned();
    let request_text = serde_json::to_string(&request).map_err(|error| Error::WasmRun {
        name: name.clone(),
        message: format!("cannot encode the guest request: {error}"),
    })?;
    let captured = options.capture;
    let guest_name = name.clone();
    let task =
        tokio::task::spawn_blocking(move || execute_guest(&wasm, &request_text, &guest_name));
    let outcome = match spec.timeout_seconds {
        Some(seconds) => tokio::time::timeout(Duration::from_secs(seconds), task)
            .await
            .map_err(|_| Error::WasmRun {
                name: name.clone(),
                message: format!("guest exceeded the {seconds}s timeout"),
            })?
            .map_err(|error| Error::WasmRun {
                name: name.clone(),
                message: format!("guest task failed: {error}"),
            })?,
        None => task.await.map_err(|error| Error::WasmRun {
            name: name.clone(),
            message: format!("guest task failed: {error}"),
        })?,
    }?;
    if !captured {
        let mut stdout = std::io::stdout();
        stdout
            .write_all(outcome.stdout.as_bytes())
            .map_err(|source| Error::Write {
                path: PathBuf::from("<stdout>"),
                source,
            })?;
        let mut stderr = std::io::stderr();
        stderr
            .write_all(outcome.stderr.as_bytes())
            .map_err(|source| Error::Write {
                path: PathBuf::from("<stderr>"),
                source,
            })?;
    }
    Ok(RunOutcome::wasm(
        vec!["wasm".to_owned(), artifact.to_owned()],
        outcome.exit_code,
        captured.then_some(outcome.stdout),
        captured.then_some(outcome.stderr),
    ))
}

fn build_request(
    powerup: &LoadedPowerup,
    values: &InputValues,
    options: &RunOptions,
) -> Result<GuestRequest> {
    let mut files = BTreeMap::new();
    let mut file_errors = BTreeMap::new();
    for input in &powerup.manifest().inputs {
        if input.kind != InputKind::Path {
            continue;
        }
        let Some(value) = values.get(&input.name) else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        let path = Path::new(value);
        match fs::read(path) {
            Ok(bytes) => {
                files.insert(
                    input.name.clone(),
                    base64::engine::general_purpose::STANDARD.encode(bytes),
                );
            }
            Err(error) => {
                file_errors.insert(input.name.clone(), error.to_string());
            }
        }
    }
    let cwd = options
        .cwd
        .as_deref()
        .map(absolute_path)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default();
    Ok(GuestRequest {
        name: powerup.name().to_owned(),
        inputs: values.clone(),
        files,
        file_errors,
        cwd: cwd.display().to_string(),
    })
}

struct GuestOutcome {
    exit_code: i32,
    stdout: String,
    stderr: String,
}

fn execute_guest(wasm: &[u8], request: &str, name: &str) -> Result<GuestOutcome> {
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, &mut &wasm[..]).map_err(|error| Error::WasmRun {
        name: name.to_owned(),
        message: format!("invalid module: {error}"),
    })?;
    let mut store = Store::new(&engine, ());
    store
        .add_fuel(10_000_000_000)
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("cannot set guest fuel: {error}"),
        })?;
    let linker = Linker::new(&engine);
    let instance = linker
        .instantiate(&mut store, &module)
        .and_then(|instance| instance.start(&mut store))
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("cannot instantiate module: {error}"),
        })?;
    let alloc = instance
        .get_typed_func::<u32, u32>(&store, "powerup_alloc")
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("missing powerup_alloc: {error}"),
        })?;
    let pointer = alloc
        .call(&mut store, request.len() as u32)
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("powerup_alloc trapped: {error}"),
        })?;
    if pointer == 0 && !request.is_empty() {
        return Err(Error::WasmRun {
            name: name.to_owned(),
            message: "powerup_alloc returned a null pointer".to_owned(),
        });
    }
    let memory = instance
        .get_memory(&store, "memory")
        .ok_or_else(|| Error::WasmRun {
            name: name.to_owned(),
            message: "module does not export memory".to_owned(),
        })?;
    memory
        .write(&mut store, pointer as usize, request.as_bytes())
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("cannot write guest memory: {error:?}"),
        })?;
    let run = instance
        .get_typed_func::<(u32, u32), i32>(&store, "powerup_run")
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("missing powerup_run: {error}"),
        })?;
    run.call(&mut store, (pointer, request.len() as u32))
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("powerup_run trapped: {error}"),
        })?;
    let output_ptr = instance
        .get_typed_func::<(), u32>(&store, "powerup_output_ptr")
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("missing powerup_output_ptr: {error}"),
        })?
        .call(&mut store, ())
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("powerup_output_ptr trapped: {error}"),
        })?;
    let output_len = instance
        .get_typed_func::<(), u32>(&store, "powerup_output_len")
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("missing powerup_output_len: {error}"),
        })?
        .call(&mut store, ())
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("powerup_output_len trapped: {error}"),
        })?;
    let mut output = vec![0u8; output_len as usize];
    memory
        .read(&store, output_ptr as usize, &mut output)
        .map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("cannot read guest memory: {error:?}"),
        })?;
    let response: GuestResponse =
        serde_json::from_slice(&output).map_err(|error| Error::WasmRun {
            name: name.to_owned(),
            message: format!("invalid JSON response: {error}"),
        })?;
    Ok(GuestOutcome {
        exit_code: response.exit_code,
        stdout: response.stdout,
        stderr: response.stderr,
    })
}
