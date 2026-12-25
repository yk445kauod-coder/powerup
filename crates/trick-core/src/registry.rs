use std::future::Future;
use std::pin::Pin;

use serde_json::{Map, Value};
use thiserror::Error;

/// The future returned by a Rust trick handler.
pub type HandlerFuture = Pin<Box<dyn Future<Output = std::result::Result<Value, String>> + Send>>;

/// The callable part of a registered Rust trick.
pub type Handler = fn(Map<String, Value>) -> HandlerFuture;

/// Metadata collected from a `#[trick]` function.
#[derive(Clone, Copy, Debug)]
pub struct RegisteredTrick {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: &'static [&'static str],
    pub invoke: Handler,
}

inventory::collect!(RegisteredTrick);

/// Every Rust trick linked into the current binary, sorted by name.
pub fn all() -> Vec<&'static RegisteredTrick> {
    let mut tricks: Vec<_> = inventory::iter::<RegisteredTrick>().collect();
    tricks.sort_by_key(|trick| trick.name);
    tricks
}

pub fn find(name: &str) -> Option<&'static RegisteredTrick> {
    inventory::iter::<RegisteredTrick>
        .into_iter()
        .find(|trick| trick.name == name)
}

/// Errors returned when calling a Rust trick through the registry.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RegistryError {
    #[error("no Rust trick named `{name}` is registered")]
    NotFound { name: String },

    #[error("trick `{name}` failed: {message}")]
    Failed { name: String, message: String },
}

/// Invokes a registered Rust trick with JSON arguments.
pub async fn call(
    name: &str,
    args: Map<String, Value>,
) -> std::result::Result<Value, RegistryError> {
    let trick = find(name).ok_or_else(|| RegistryError::NotFound {
        name: name.to_owned(),
    })?;
    (trick.invoke)(args)
        .await
        .map_err(|message| RegistryError::Failed {
            name: name.to_owned(),
            message,
        })
}

/// Implementation details used by the `#[trick]` macro. Not a stable API.
pub mod private {
    use serde::Serialize;
    use serde::de::DeserializeOwned;

    pub use inventory;
    pub use serde_json::{Map, Value};

    /// The argument map passed to a generated handler.
    pub type Args = Map<String, Value>;
    /// The JSON value returned by a generated handler.
    pub type Json = Value;

    pub use crate::registry::RegisteredTrick;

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
