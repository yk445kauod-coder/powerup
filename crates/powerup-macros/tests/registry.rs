#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use powerup_core::RegistryError;
use powerup_core::registry;
use powerup_macros::powerup;
use serde_json::{Map, Value, json};

/// Adds two numbers.
#[powerup]
fn add(a: i64, b: i64) -> i64 {
    a + b
}

/// Greets someone by name.
#[powerup]
async fn greet(name: String, loud: bool) -> Result<String, String> {
    if name.is_empty() {
        return Err("name is empty".to_owned());
    }
    if loud {
        Ok(format!("HELLO {name}"))
    } else {
        Ok(format!("Hello {name}"))
    }
}

/// Does nothing at all.
#[powerup]
fn noop() {}

/// Searches documents.
///
/// The query is measured in bytes.
#[powerup]
fn search_docs(query: String) -> usize {
    query.len()
}

/// Greets an optional visitor.
#[powerup]
fn optional_who(who: Option<String>) -> String {
    who.unwrap_or_else(|| "nobody".to_owned())
}

/// Returns a small list.
#[powerup]
fn small_list() -> Vec<i64> {
    vec![1, 2, 3]
}

/// Always fails.
#[powerup]
fn always_fails() -> Result<(), String> {
    Err("boom".to_owned())
}

#[powerup(name = "custom-powerup", description = "A custom description")]
fn custom() -> &'static str {
    "custom result"
}

fn arguments(pairs: &[(&str, Value)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.clone()))
        .collect()
}

#[test]
fn derives_name_description_and_parameters() {
    let add = registry::find("add").unwrap();
    assert_eq!(add.name, "add");
    assert_eq!(add.description, "Adds two numbers.");
    assert_eq!(add.parameters, &["a", "b"]);

    let greet = registry::find("greet").unwrap();
    assert_eq!(greet.parameters, &["name", "loud"]);

    let search = registry::find("search-docs").unwrap();
    assert_eq!(
        search.description,
        "Searches documents. The query is measured in bytes."
    );
    assert_eq!(search.parameters, &["query"]);
}

#[test]
fn supports_name_and_description_overrides() {
    let registered = registry::find("custom-powerup").unwrap();
    assert_eq!(registered.description, "A custom description");
    assert_eq!(registered.parameters, &[] as &[&str]);
    assert_eq!(custom(), "custom result");
}

#[test]
fn registry_is_sorted_and_contains_rust_powerups() {
    let all = registry::all();
    let names = all.iter().map(|powerup| powerup.name).collect::<Vec<_>>();
    assert!(names.contains(&"add"));
    assert!(names.contains(&"custom-powerup"));
    assert!(names.windows(2).all(|pair| pair[0] <= pair[1]));
}

#[tokio::test]
async fn calls_a_sync_powerup_with_typed_arguments() {
    let result = registry::call("add", arguments(&[("a", json!(2)), ("b", json!(3))]))
        .await
        .unwrap();
    assert_eq!(result, json!(5));
    assert_eq!(add(2, 3), 5);
}

#[tokio::test]
async fn calls_an_async_powerup() {
    let result = registry::call(
        "greet",
        arguments(&[("name", json!("Rust")), ("loud", json!(false))]),
    )
    .await
    .unwrap();
    assert_eq!(result, json!("Hello Rust"));

    let loud = registry::call(
        "greet",
        arguments(&[("name", json!("Rust")), ("loud", json!(true))]),
    )
    .await
    .unwrap();
    assert_eq!(loud, json!("HELLO Rust"));
}

#[tokio::test]
async fn surfaces_errors_from_powerups() {
    let error = registry::call(
        "greet",
        arguments(&[("name", json!("")), ("loud", json!(false))]),
    )
    .await
    .unwrap_err();
    match error {
        RegistryError::Failed { name, message } => {
            assert_eq!(name, "greet");
            assert_eq!(message, "name is empty");
        }
        other => panic!("expected failure, got {other}"),
    }

    let error = registry::call("always-fails", Map::new())
        .await
        .unwrap_err();
    assert!(error.to_string().contains("boom"), "{error}");
}

#[tokio::test]
async fn reports_missing_and_mistyped_arguments() {
    let error = registry::call("add", arguments(&[("a", json!(1))]))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("argument `b`"), "{error}");

    let error = registry::call("add", arguments(&[("a", json!("nope")), ("b", json!(1))]))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("argument `a`"), "{error}");
}

#[tokio::test]
async fn handles_unit_optional_and_serialized_returns() {
    assert_eq!(
        registry::call("noop", Map::new()).await.unwrap(),
        Value::Null
    );
    assert_eq!(
        registry::call("optional-who", Map::new()).await.unwrap(),
        json!("nobody")
    );
    assert_eq!(
        registry::call("optional-who", arguments(&[("who", json!("Ada"))]))
            .await
            .unwrap(),
        json!("Ada")
    );
    assert_eq!(
        registry::call("small-list", Map::new()).await.unwrap(),
        json!([1, 2, 3])
    );
    assert_eq!(
        registry::call("custom-powerup", Map::new()).await.unwrap(),
        json!("custom result")
    );
}
