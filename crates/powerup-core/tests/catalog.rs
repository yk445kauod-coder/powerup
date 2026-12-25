#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use powerup_core::Catalog;

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crate lives under crates/")
        .to_path_buf()
}

#[test]
fn repository_catalog_is_large_valid_and_unique() {
    let catalog = Catalog::scan(&repository_root().join("powerups")).unwrap();
    assert!(catalog.problems.is_empty(), "{:?}", catalog.problems);
    assert!(
        catalog.len() >= 70,
        "expected at least 70 powerups, found {}",
        catalog.len()
    );
    assert!(
        catalog.categories().len() >= 15,
        "expected at least 15 categories"
    );

    let mut names = BTreeSet::new();
    for entry in &catalog.entries {
        assert!(names.insert(entry.name().to_owned()), "duplicate name");
        assert!(!entry.category.is_empty());
        assert!(!entry.description().trim().is_empty());
        assert_eq!(
            entry.powerup.category(),
            entry.category,
            "inferred category should reach the loaded powerup"
        );
        let relative = entry.path().strip_prefix(&catalog.root).unwrap();
        let folder = relative.components().next().unwrap().as_os_str();
        assert_eq!(folder, entry.category.as_str());
        assert!(entry.path().join("powerup.yaml").is_file());
        assert!(entry.doc_path().is_file());
    }

    let markdown = catalog.to_markdown();
    assert!(markdown.contains(&format!(
        "{} powerups across {} categories",
        catalog.len(),
        catalog.categories().len()
    )));
    assert!(markdown.contains("](engineering/code-review/POWERUP.md)"));
}

#[test]
fn collections_only_reference_catalog_powerups() {
    let root = repository_root().join("powerups");
    let catalog = Catalog::scan(&root).unwrap();
    let names: BTreeSet<_> = catalog.entries.iter().map(|entry| entry.name()).collect();

    let collections = root.join("collections");
    for entry in fs::read_dir(&collections).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|value| value.to_str()) != Some("yaml") {
            continue;
        }
        let value: serde_yaml::Value =
            serde_yaml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let listed = value["powerups"]
            .as_sequence()
            .unwrap_or_else(|| panic!("{} has no powerups list", path.display()));
        assert!(!listed.is_empty());
        for name in listed {
            let name = name.as_str().unwrap();
            assert!(
                names.contains(name),
                "{} references missing powerup `{name}`",
                path.display()
            );
        }
    }
}

#[test]
fn detects_duplicate_names_in_a_catalog() {
    let tmp = tempfile::tempdir().unwrap();
    for category in ["one", "two"] {
        let root = tmp.path().join(category).join("same-name");
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("powerup.yaml"),
            "name: same-name\nversion: 0.1.0\ndescription: Duplicate fixture.\nauthor: Test\ncategory: ''\ntags: []\nkind: skill\n",
        )
        .unwrap();
        fs::write(root.join("POWERUP.md"), "# same-name\n\nA fixture.\n").unwrap();
    }

    let catalog = Catalog::scan(tmp.path()).unwrap();
    assert_eq!(catalog.entries.len(), 1);
    assert_eq!(catalog.problems.len(), 1);
    assert!(
        catalog.problems[0]
            .error
            .to_string()
            .contains("more than once")
    );
}

#[test]
fn infers_category_from_the_first_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("security").join("threat-model");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        "name: threat-model\nversion: 0.1.0\ndescription: Model threats.\nauthor: Test\ntags: []\nkind: skill\n",
    )
    .unwrap();
    fs::write(
        root.join("POWERUP.md"),
        "# threat-model\n\nModel threats.\n",
    )
    .unwrap();

    let catalog = Catalog::scan(tmp.path()).unwrap();
    assert_eq!(catalog.entries[0].category, "security");
    assert_eq!(catalog.entries[0].powerup.category(), "security");
}
