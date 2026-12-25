#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;

use powerup_core::signing::{
    SIGNATURE_SUFFIX, generate_key, parse_public_key, read_key, sign_file, signature_path,
    verify_file,
};
use tempfile::tempdir;

fn pack(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("demo.powerup.tar.gz");
    fs::write(&path, b"portable pack bytes").unwrap();
    path
}

#[test]
fn signs_and_verifies_a_pack_with_a_trusted_key() {
    let dir = tempdir().unwrap();
    let archive = pack(dir.path());
    let key_path = dir.path().join("keys/demo.key");
    let public = generate_key(&key_path, false).unwrap();

    let sidecar = sign_file(&archive, &key_path, None, false).unwrap();
    assert_eq!(sidecar.algorithm, "ed25519");
    assert_eq!(sidecar.public_key, public);
    assert!(signature_path(&archive).exists());
    assert!(
        signature_path(&archive)
            .to_string_lossy()
            .ends_with(SIGNATURE_SUFFIX)
    );

    let verified = verify_file(&archive, &signature_path(&archive), Some(&public)).unwrap();
    assert_eq!(verified.public_key, public);
    assert_eq!(
        parse_public_key(&public).unwrap().as_bytes(),
        parse_public_key(&format!("ed25519:{public}"))
            .unwrap()
            .as_bytes()
    );
}

#[test]
fn rejects_tampering_and_the_wrong_signer() {
    let dir = tempdir().unwrap();
    let archive = pack(dir.path());
    let key_path = dir.path().join("demo.key");
    let public = generate_key(&key_path, false).unwrap();
    sign_file(&archive, &key_path, None, false).unwrap();

    fs::write(&archive, b"tampered").unwrap();
    let error = verify_file(&archive, &signature_path(&archive), Some(&public)).unwrap_err();
    assert!(error.to_string().contains("does not match"));

    let other_key = dir.path().join("other.key");
    let other_public = generate_key(&other_key, false).unwrap();
    let error = verify_file(&archive, &signature_path(&archive), Some(&other_public)).unwrap_err();
    assert!(error.to_string().contains("not the trusted key"));
}

#[test]
fn refuses_to_overwrite_keys_and_signatures_without_force() {
    let dir = tempdir().unwrap();
    let archive = pack(dir.path());
    let key_path = dir.path().join("demo.key");
    generate_key(&key_path, false).unwrap();
    let error = generate_key(&key_path, false).unwrap_err();
    assert!(error.to_string().contains("--force"));

    sign_file(&archive, &key_path, None, false).unwrap();
    let error = sign_file(&archive, &key_path, None, false).unwrap_err();
    assert!(error.to_string().contains("--force"));

    sign_file(&archive, &key_path, None, true).unwrap();
    generate_key(&key_path, true).unwrap();
}

#[test]
fn reports_bad_keys_and_hex_clearly() {
    let dir = tempdir().unwrap();
    let archive = pack(dir.path());
    let bad_key = dir.path().join("bad.key");
    fs::write(&bad_key, "not hex").unwrap();
    let error = read_key(&bad_key).unwrap_err();
    assert!(error.to_string().contains("valid hex"));

    let key_path = dir.path().join("demo.key");
    generate_key(&key_path, false).unwrap();
    let error = sign_file(&archive, &bad_key, None, false).unwrap_err();
    assert!(error.to_string().contains("valid hex"));

    let sig = dir.path().join("bad.sig");
    fs::write(
        &sig,
        r#"{"algorithm":"rsa","publicKey":"00","signature":"00"}"#,
    )
    .unwrap();
    let error = verify_file(&archive, &sig, None).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("unsupported signature algorithm")
    );
}

#[cfg(unix)]
#[test]
fn private_keys_are_not_world_readable() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempdir().unwrap();
    let key_path = dir.path().join("demo.key");
    generate_key(&key_path, false).unwrap();
    assert_eq!(
        fs::metadata(&key_path).unwrap().permissions().mode() & 0o777,
        0o600
    );
}
