#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::net::TcpListener;
use std::path::Path;

use powerup_core::{InputValues, LoadedPowerup, RunOptions, run_powerup};
use tempfile::tempdir;

fn powerup(root: &Path, command: &str, permissions: &str) {
    fs::create_dir_all(root).unwrap();
    let command = format!("'{}'", command.replace('\'', "''"));
    fs::write(
        root.join("powerup.yaml"),
        format!(
            "name: sandbox-demo\nversion: 0.1.0\ndescription: Sandbox demo\nauthor: ''\ntags: []\ninputs: []\nsandbox: true\n{permissions}\nrun:\n  command: {command}\n"
        ),
    )
    .unwrap();
    fs::write(root.join("POWERUP.md"), "# sandbox-demo\n\nSandbox demo.\n").unwrap();
}

async fn run(root: &Path) -> powerup_core::RunOutcome {
    let powerup = LoadedPowerup::load(root).unwrap();
    let mut options = RunOptions::captured(InputValues::new());
    options.cwd = Some(root.to_path_buf());
    run_powerup(&powerup, options).await.unwrap()
}

#[tokio::test]
async fn allows_writes_only_inside_granted_paths() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("powerup");
    powerup(
        &root,
        "/usr/bin/sh -c 'printf ok > allowed.txt'",
        "permissions:\n  commands:\n    - /usr/bin/sh\n  files:\n    write:\n      - .\n",
    );
    let outcome = run(&root).await;
    assert!(outcome.success(), "{:?}", outcome.stderr);
    assert_eq!(fs::read_to_string(root.join("allowed.txt")).unwrap(), "ok");

    let outside = dir.path().join("outside.txt");
    let command = format!("sh -c 'printf no > {}'", outside.display());
    powerup(
        &root,
        &command,
        "permissions:\n  commands:\n    - /usr/bin/sh\n  files:\n    write:\n      - .\n",
    );
    let outcome = run(&root).await;
    assert!(!outcome.success());
    assert!(!outside.exists());
}

#[tokio::test]
async fn blocks_network_unless_granted() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let dir = tempdir().unwrap();
    let root = dir.path().join("powerup");
    powerup(
        &root,
        &format!("bash -c 'exec 3<>/dev/tcp/127.0.0.1/{port}'"),
        "permissions:\n  commands:\n    - bash\n",
    );
    let outcome = run(&root).await;
    assert!(!outcome.success(), "network should be denied");
}

#[tokio::test]
async fn defaults_to_no_writes_and_the_declared_command() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("powerup");
    powerup(&root, "/usr/bin/sh -c 'printf ok'", "");
    let outcome = run(&root).await;
    assert!(outcome.success(), "{:?}", outcome.stderr);
    assert_eq!(outcome.stdout.unwrap(), "ok");
}

#[tokio::test]
async fn allows_network_when_the_manifest_grants_it() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let dir = tempdir().unwrap();
    let root = dir.path().join("powerup");
    powerup(
        &root,
        &format!("bash -c 'exec 3<>/dev/tcp/127.0.0.1/{port}; printf ok'"),
        "permissions:\n  network: true\n  commands:\n    - bash\n",
    );
    let outcome = run(&root).await;
    assert!(outcome.success(), "{:?}", outcome.stderr);
}

#[tokio::test]
async fn grants_the_existing_parent_of_a_missing_write_path() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("powerup");
    powerup(
        &root,
        "/usr/bin/sh -c 'mkdir newdir && printf ok > newdir/file'",
        "permissions:\n  commands:\n    - /usr/bin/sh\n    - mkdir\n  files:\n    write:\n      - ./newdir\n",
    );
    let outcome = run(&root).await;
    assert!(outcome.success(), "{:?}", outcome.stderr);
    assert_eq!(fs::read_to_string(root.join("newdir/file")).unwrap(), "ok");
}
