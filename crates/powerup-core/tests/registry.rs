#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use powerup_core::__private::{arg, to_value};
use powerup_core::RegistryError;
use powerup_core::registry;
use serde_json::{Value, json};

#[tokio::test]
async fn unknown_rust_powerups_are_reported() {
    assert!(registry::find("does-not-exist").is_none());
    let error = registry::call("does-not-exist", serde_json::Map::new())
        .await
        .unwrap_err();
    match error {
        RegistryError::NotFound { name } => assert_eq!(name, "does-not-exist"),
        other => panic!("expected NotFound, got {other}"),
    }
}

#[test]
fn missing_arguments_deserialize_as_null() {
    let args = serde_json::Map::new();
    let missing: Option<String> = arg(&args, "who").unwrap();
    assert!(missing.is_none());

    let required: Result<String, String> = arg(&args, "who");
    let error = required.unwrap_err();
    assert!(error.contains("argument `who`"), "{error}");
}

#[test]
fn arguments_deserialize_with_types() {
    let mut args = serde_json::Map::new();
    args.insert("who".to_owned(), json!("world"));
    args.insert("count".to_owned(), json!(3));

    let who: String = arg(&args, "who").unwrap();
    let count: i64 = arg(&args, "count").unwrap();
    assert_eq!(who, "world");
    assert_eq!(count, 3);
}

#[test]
fn values_serialize_to_json() {
    let value = to_value(vec![1, 2, 3]).unwrap();
    assert_eq!(value, json!([1, 2, 3]));
    assert_eq!(to_value(()).unwrap(), Value::Null);
    assert_eq!(to_value("hi").unwrap(), json!("hi"));
}
