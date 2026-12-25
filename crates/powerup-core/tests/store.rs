#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use powerup_core::{Error, Paths, Scope, Store};
use tempfile::tempdir;

use common::{HELLO_DOC, HELLO_YAML, write_files, write_powerup};

fn store(base: &Path, project: &Path) -> Store {
    Store::new(Paths::new(base, project))
}

fn install_local(project: &Path, name: &str) -> PathBuf {
    let local = project.join("powerups").join(name);
    write_powerup(&local, name)
}

#[test]
fn discovers_local_and_installed_powerups() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    install_local(&project, "alpha");
    write_powerup(&base.join("powerups").join("beta"), "beta");

    let discovery = store(&base, &project).discover().unwrap();
    assert_eq!(discovery.len(), 2);
    assert!(discovery.problems.is_empty());
    assert_eq!(discovery.powerups[0].name(), "alpha");
    assert_eq!(discovery.powerups[0].scope, Scope::Local);
    assert_eq!(discovery.powerups[1].name(), "beta");
    assert_eq!(discovery.powerups[1].scope, Scope::User);
}

#[test]
fn sorts_powerups_by_name_and_prefers_local_for_ties() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    install_local(&project, "same");
    write_powerup(&base.join("powerups").join("same"), "same");
    write_powerup(&base.join("powerups").join("zzz"), "zzz");

    let discovery = store(&base, &project).discover().unwrap();
    assert_eq!(discovery.powerups[0].name(), "same");
    assert_eq!(discovery.powerups[0].scope, Scope::Local);
    assert_eq!(discovery.powerups[1].name(), "same");
    assert_eq!(discovery.powerups[1].scope, Scope::User);
    assert_eq!(discovery.powerups[2].name(), "zzz");
}

#[test]
fn missing_scan_directories_are_not_an_error() {
    let dir = tempdir().unwrap();
    let discovery = store(&dir.path().join("home"), &dir.path().join("project"))
        .discover()
        .unwrap();
    assert!(discovery.is_empty());
}

#[test]
fn reports_invalid_powerups_without_hiding_valid_ones() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    install_local(&project, "good");
    let broken = base.join("powerups").join("broken");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("powerup.yaml"), "name: [bad\n").unwrap();
    fs::write(broken.join("POWERUP.md"), "# broken\n").unwrap();

    let discovery = store(&base, &project).discover().unwrap();
    assert_eq!(discovery.len(), 1);
    assert_eq!(discovery.problems.len(), 1);
    assert_eq!(discovery.problems[0].path, broken);
    assert_eq!(discovery.problems[0].scope, Scope::User);
    assert!(discovery.problems[0].error.to_string().contains("invalid"));
}

#[test]
fn ignores_files_and_folders_without_manifests() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let local = project.join("powerups");
    fs::create_dir_all(local.join("not-a-powerup")).unwrap();
    fs::write(local.join("stray.txt"), "hi").unwrap();
    write_powerup(&local.join("real"), "real");

    let discovery = store(&base, &project).discover().unwrap();
    assert_eq!(discovery.len(), 1);
    assert_eq!(discovery.powerups[0].name(), "real");
}

#[test]
fn resolves_local_before_installed() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let local = install_local(&project, "hello-powerup");
    let installed = write_powerup(
        &base.join("powerups").join("hello-powerup"),
        "hello-powerup",
    );

    let resolved = store(&base, &project).resolve("hello-powerup").unwrap();
    assert_eq!(resolved.root(), local);
    assert_ne!(resolved.root(), installed);
}

#[test]
fn resolves_installed_when_no_local_copy_exists() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let installed = write_powerup(
        &base.join("powerups").join("hello-powerup"),
        "hello-powerup",
    );

    let resolved = store(&base, &project).resolve("hello-powerup").unwrap();
    assert_eq!(resolved.root(), installed);
}

#[test]
fn resolves_an_absolute_path() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let target = write_powerup(&dir.path().join("elsewhere"), "hello-powerup");

    let resolved = store(&base, &project)
        .resolve(target.to_str().unwrap())
        .unwrap();
    assert_eq!(resolved.root(), target);
}

#[test]
fn resolves_a_relative_path() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let target = write_powerup(&project.join("scratch"), "hello-powerup");

    let resolved = store(&base, &project).resolve("./scratch").unwrap();
    assert_eq!(resolved.root(), target);
}

#[test]
fn resolves_nested_catalog_entries_by_name_and_category_path() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let nested = write_powerup(
        &project.join("powerups").join("security").join("nested"),
        "nested",
    );

    let store = store(&base, &project);
    assert_eq!(store.resolve("nested").unwrap().root(), nested);
    assert_eq!(store.resolve("security/nested").unwrap().root(), nested);
    assert_eq!(
        store.resolve("nested").unwrap().category(),
        "security",
        "recursive resolution should carry the inferred category"
    );
}

#[test]
fn reports_a_missing_powerup_with_every_searched_path() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let error = store(&base, &project).resolve("hello-powerup").unwrap_err();

    match error {
        Error::PowerupNotFound { name, searched } => {
            assert_eq!(name, "hello-powerup");
            assert!(searched.contains("home"));
            assert!(searched.contains("project"));
        }
        other => panic!("expected PowerupNotFound, got {other}"),
    }
}

#[test]
fn rejects_an_invalid_name() {
    let dir = tempdir().unwrap();
    let error = store(&dir.path().join("home"), &dir.path().join("project"))
        .resolve("Not_Valid")
        .unwrap_err();
    assert!(matches!(error, Error::InvalidName { .. }), "{error}");
}

#[test]
fn missing_path_like_targets_report_a_path_error() {
    let dir = tempdir().unwrap();
    let error = store(&dir.path().join("home"), &dir.path().join("project"))
        .resolve("./nope")
        .unwrap_err();
    assert!(matches!(error, Error::PathNotFound { .. }), "{error}");
}

#[test]
fn installs_a_powerup_into_the_user_directory() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let source = install_local(&project, "hello-powerup");
    fs::create_dir_all(source.join("assets")).unwrap();
    fs::write(source.join("assets/note.txt"), "hello").unwrap();

    let store = store(&base, &project);
    let outcome = store.install(&source, false).unwrap();
    let target = base.join("powerups").join("hello-powerup");

    assert_eq!(outcome.name, "hello-powerup");
    assert_eq!(outcome.target, target);
    assert!(!outcome.replaced);
    assert_eq!(
        fs::read_to_string(target.join("assets/note.txt")).unwrap(),
        "hello"
    );
    assert!(target.join("powerup.yaml").is_file());
    fs::remove_dir_all(&source).unwrap();
    assert_eq!(
        store.resolve("hello-powerup").unwrap().root(),
        target,
        "installed copy should be found"
    );
}

#[test]
fn refuses_to_overwrite_without_force() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let source = install_local(&project, "hello-powerup");

    let store = store(&base, &project);
    store.install(&source, false).unwrap();
    let error = store.install(&source, false).unwrap_err();
    assert!(matches!(error, Error::InstallExists { .. }), "{error}");
    assert!(error.to_string().contains("--force"));
}

#[test]
fn force_replaces_an_existing_install() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let source = project.join("powerups").join("hello-powerup");
    write_files(
        &source,
        &HELLO_YAML.replace("Says hello", "First version"),
        HELLO_DOC,
    );

    let store = store(&base, &project);
    store.install(&source, false).unwrap();
    fs::write(
        source.join("powerup.yaml"),
        HELLO_YAML.replace("Says hello", "Second version"),
    )
    .unwrap();

    let outcome = store.install(&source, true).unwrap();
    assert!(outcome.replaced);
    let installed = store.resolve("hello-powerup").unwrap();
    assert_eq!(installed.description(), "Second version");
    assert_eq!(
        fs::read_dir(base.join("powerups")).unwrap().count(),
        1,
        "no staging or backup directories should remain"
    );
}

#[test]
fn install_rejects_an_invalid_source() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let source = write_files(
        &project.join("powerups").join("broken"),
        "name: [bad\n",
        "# broken\n",
    );

    let error = store(&base, &project).install(&source, false).unwrap_err();
    assert!(matches!(error, Error::Invalid { .. }), "{error}");
}

#[cfg(unix)]
#[test]
fn install_rejects_symbolic_links() {
    use std::os::unix::fs::symlink;

    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let source = install_local(&project, "hello-powerup");
    symlink(source.join("powerup.yaml"), source.join("linked.yaml")).unwrap();

    let error = store(&base, &project).install(&source, false).unwrap_err();
    assert!(matches!(error, Error::UnsupportedSymlink { .. }), "{error}");
}

#[test]
fn installs_a_packed_archive() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let source = write_powerup(&dir.path().join("source"), "packed");
    let archive = dir.path().join("packed.powerup.tar.gz");
    powerup_core::pack::pack(&source, &archive, false).unwrap();

    let outcome = store(&base, &project)
        .install_archive(&archive, false)
        .unwrap();
    assert_eq!(outcome.name, "packed");
    assert_eq!(
        outcome.target,
        base.join("powerups").join("packed").to_path_buf()
    );
    assert!(outcome.target.join("powerup.yaml").is_file());
    assert!(outcome.target.join("POWERUP.md").is_file());
    assert_eq!(outcome.checksum.as_deref().map(str::len), Some(64));
}

#[test]
fn archive_install_requires_force_to_replace() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let source = write_powerup(&dir.path().join("source"), "packed");
    let archive = dir.path().join("packed.powerup.tar.gz");
    powerup_core::pack::pack(&source, &archive, false).unwrap();
    let store = store(&base, &project);
    store.install_archive(&archive, false).unwrap();

    let error = store.install_archive(&archive, false).unwrap_err();
    assert!(matches!(error, Error::InstallExists { .. }), "{error}");
    let outcome = store.install_archive(&archive, true).unwrap();
    assert!(outcome.replaced);
}

#[test]
fn refuses_to_install_a_tampered_archive() {
    let dir = tempdir().unwrap();
    let base = dir.path().join("home");
    let project = dir.path().join("project");
    let source = write_powerup(&dir.path().join("source"), "packed");
    let archive = dir.path().join("packed.powerup.tar.gz");
    powerup_core::pack::pack(&source, &archive, false).unwrap();

    let mut bytes = std::fs::read(&archive).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 0xff;
    std::fs::write(&archive, bytes).unwrap();

    let error = store(&base, &project)
        .install_archive(&archive, false)
        .unwrap_err();
    assert!(matches!(error, Error::ChecksumMismatch { .. }), "{error}");
}
