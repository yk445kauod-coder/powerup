use std::future::Future;
use std::pin::Pin;

use serde_json::{Map, Value};
use thiserror::Error;

/// The future returned by a Rust powerup handler.
pub type HandlerFuture = Pin<Box<dyn Future<Output = std::result::Result<Value, String>> + Send>>;

/// The callable part of a registered Rust powerup.
pub type Handler = fn(Map<String, Value>) -> HandlerFuture;

/// Metadata collected from a `#[powerup]` function.
#[derive(Clone, Copy, Debug)]
pub struct RegisteredPowerup {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: &'static [&'static str],
    pub invoke: Handler,
}

inventory::collect!(RegisteredPowerup);

/// Every Rust powerup linked into the current binary, sorted by name.
pub fn all() -> Vec<&'static RegisteredPowerup> {
    let mut powerups: Vec<_> = inventory::iter::<RegisteredPowerup>().collect();
    powerups.sort_by_key(|powerup| powerup.name);
    powerups
}

pub fn find(name: &str) -> Option<&'static RegisteredPowerup> {
    inventory::iter::<RegisteredPowerup>
        .into_iter()
        .find(|powerup| powerup.name == name)
}

/// Errors returned when calling a Rust powerup through the registry.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RegistryError {
    #[error("no Rust powerup named `{name}` is registered")]
    NotFound { name: String },

    #[error("powerup `{name}` failed: {message}")]
    Failed { name: String, message: String },
}

/// Invokes a registered Rust powerup with JSON arguments.
pub async fn call(
    name: &str,
    args: Map<String, Value>,
) -> std::result::Result<Value, RegistryError> {
    let powerup = find(name).ok_or_else(|| RegistryError::NotFound {
        name: name.to_owned(),
    })?;
    (powerup.invoke)(args)
        .await
        .map_err(|message| RegistryError::Failed {
            name: name.to_owned(),
            message,
        })
}

/// Implementation details used by the `#[powerup]` macro. Not a stable API.
pub mod private {
    use serde::Serialize;
    use serde::de::DeserializeOwned;

    pub use inventory;
    pub use serde_json::{Map, Value};

    /// The argument map passed to a generated handler.
    pub type Args = Map<String, Value>;
    /// The JSON value returned by a generated handler.
    pub type Json = Value;

    pub use crate::registry::RegisteredPowerup;

    /// Deserializes one named argument. Missing arguments become JSON null so
    /// `Option<T>` parameters work naturally.
    pub fn arg<T: DeserializeOwned>(
        args: &Map<String, Value>,
        name: &str,
    ) -> std::result::Result<T, String> {
        let value = args.get(name).cloned().unwrap_or(Value::Null);
        serde_json::from_value(value).map_err(|error| format!("argument `{name}`: {error}"))
    }

    pub fn to_value<T: Serialize>(value: T) -> std::result::Result<Value, String> {
        serde_json::to_value(value).map_err(|error| error.to_string())
    }
}
