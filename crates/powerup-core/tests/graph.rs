#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

use powerup_core::build_graph;
use tempfile::TempDir;

fn write_powerup(root: &Path, category: &str, name: &str, manifest: &str) -> PathBuf {
    let dir = root.join(category).join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("powerup.yaml"), manifest).unwrap();
    fs::write(
        dir.join("POWERUP.md"),
        format!("# {name}\n\nTest powerup.\n"),
    )
    .unwrap();
    dir
}

#[test]
fn resolves_child_powerups_by_name_and_relative_path() {
    let root = TempDir::new().unwrap();
    write_powerup(
        root.path(),
        "demo",
        "child",
        "name: child\nversion: 0.1.0\ndescription: Child\nrun:\n  command: \"echo child\"\n",
    );
    write_powerup(
        root.path(),
        "demo",
        "parent",
        "name: parent\nversion: 0.1.0\ndescription: Parent\nkind: flow\nflow:\n  steps:\n    - id: by-name\n      powerup: child\n    - id: by-path\n      powerup: ../child\n",
    );

    let graph = build_graph(root.path()).unwrap();

    assert_eq!(graph.nodes.len(), 2);
    assert_eq!(graph.edges.len(), 2);
    assert!(graph.edges.iter().all(|edge| edge.resolved));
    assert!(
        graph
            .edges
            .iter()
            .all(|edge| edge.to.as_deref() == Some("child"))
    );
    assert!(graph.cycles.is_empty());
    assert!(graph.missing.is_empty());
    assert!(graph.problems.is_empty());
    assert!(!graph.has_errors());
    assert!(graph.to_dot().contains("\"parent\" -> \"child\""));
}

#[test]
fn reports_cycles_with_a_stable_rotation() {
    let root = TempDir::new().unwrap();
    write_powerup(
        root.path(),
        "demo",
        "a",
        "name: a\nversion: 0.1.0\ndescription: A\nkind: flow\nflow:\n  steps:\n    - id: to-b\n      powerup: b\n",
    );
    write_powerup(
        root.path(),
        "demo",
        "b",
        "name: b\nversion: 0.1.0\ndescription: B\nkind: flow\nflow:\n  steps:\n    - id: to-a\n      powerup: a\n",
    );

    let graph = build_graph(root.path()).unwrap();

    assert_eq!(graph.cycles, vec![vec!["a".to_owned(), "b".to_owned()]]);
    assert!(graph.has_errors());
}

#[test]
fn reports_missing_children_and_marks_them_in_dot() {
    let root = TempDir::new().unwrap();
    write_powerup(
        root.path(),
        "demo",
        "parent",
        "name: parent\nversion: 0.1.0\ndescription: Parent\nkind: flow\nflow:\n  steps:\n    - id: lost\n      powerup: nowhere\n",
    );

    let graph = build_graph(root.path()).unwrap();

    assert_eq!(graph.missing.len(), 1);
    assert_eq!(graph.missing[0].from, "parent");
    assert_eq!(graph.missing[0].step, "lost");
    assert_eq!(graph.missing[0].target, "nowhere");
    assert!(graph.edges[0].to.is_none());
    assert!(graph.has_errors());
    assert!(graph.to_dot().contains("lost (missing)"));
}

#[test]
fn surfaces_invalid_catalog_entries_as_problems() {
    let root = TempDir::new().unwrap();
    write_powerup(
        root.path(),
        "demo",
        "broken",
        "name: broken\nversion: not-semver\ndescription: Broken\nkind: skill\n",
    );

    let graph = build_graph(root.path()).unwrap();

    assert!(graph.nodes.is_empty());
    assert_eq!(graph.problems.len(), 1);
    assert!(graph.has_errors());
}

#[test]
fn resolves_a_child_directory_nested_inside_the_parent() {
    let root = TempDir::new().unwrap();
    let parent = write_powerup(
        root.path(),
        "demo",
        "parent",
        "name: parent\nversion: 0.1.0\ndescription: Parent\nkind: flow\nflow:\n  steps:\n    - id: greet\n      powerup: nested/hello\n",
    );
    let child = parent.join("nested").join("hello");
    fs::create_dir_all(&child).unwrap();
    fs::write(
        child.join("powerup.yaml"),
        "name: hello\nversion: 0.1.0\ndescription: Nested child\nrun:\n  command: \"echo hello\"\n",
    )
    .unwrap();
    fs::write(child.join("POWERUP.md"), "# hello\n\nNested child.\n").unwrap();

    let graph = build_graph(root.path()).unwrap();

    assert_eq!(graph.nodes.len(), 2);
    assert!(graph.nodes.iter().any(|node| node.name == "hello"));
    assert_eq!(graph.edges[0].to.as_deref(), Some("hello"));
    assert!(graph.edges[0].resolved);
    assert!(!graph.has_errors());
}
