#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::Path;

use powerup_core::remote::{RegistryIndex, download_pack};
use tempfile::tempdir;

fn file_url(path: &Path) -> String {
    #[cfg(windows)]
    {
        format!("file:///{}", path.display().to_string().replace('\\', "/"))
    }
    #[cfg(not(windows))]
    {
        format!("file://{}", path.display())
    }
}

const INDEX: &str = r#"{
  "schemaVersion": 1,
  "name": "Team powerups",
  "powerups": [
    {
      "name": "pricing-page",
      "version": "1.2.0",
      "description": "Build a responsive pricing page",
      "tags": ["ui", "design"],
      "download": "https://example.com/pricing.powerup.tar.gz",
      "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
      "publicKey": "ed25519:abc"
    },
    {
      "name": "release-notes",
      "version": "0.3.0",
      "description": "Draft release notes from git",
      "tags": ["docs"],
      "download": "release-notes.powerup.tar.gz",
      "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    }
  ]
}"#;

#[test]
fn parses_and_searches_a_registry() {
    let index = RegistryIndex::from_json(INDEX).unwrap();
    assert_eq!(index.name, "Team powerups");
    assert_eq!(index.search("pricing").len(), 1);
    assert_eq!(index.search("PRICING")[0].name, "pricing-page");
    assert_eq!(index.search("docs")[0].name, "release-notes");
    assert_eq!(index.search("missing").len(), 0);
    assert_eq!(index.search("").len(), 2);
}

#[test]
fn rejects_an_unknown_schema() {
    let error = RegistryIndex::from_json(r#"{"schemaVersion": 99, "powerups": []}"#).unwrap_err();
    assert!(error.to_string().contains("schemaVersion"));
}

#[test]
fn rejects_malformed_json() {
    let error = RegistryIndex::from_json("{not json").unwrap_err();
    assert!(error.to_string().contains("could not parse"));
}

#[tokio::test]
async fn downloads_a_local_file_and_checks_its_sidecar() {
    let dir = tempdir().unwrap();
    let archive = dir.path().join("demo.powerup.tar.gz");
    fs::write(&archive, b"archive bytes").unwrap();
    let digest = powerup_core::pack::sha256_file(&archive).unwrap();
    fs::write(
        dir.path().join("demo.powerup.tar.gz.sha256"),
        format!("{digest}  demo.powerup.tar.gz\n"),
    )
    .unwrap();

    let url = file_url(&archive);
    let download = download_pack(&url, None).await.unwrap();
    assert_eq!(download.sha256, digest);
    assert_eq!(fs::read(&download.path).unwrap(), b"archive bytes");

    let error = download_pack(&url, Some(&"0".repeat(64)))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("checksum mismatch"));
}

#[tokio::test]
async fn remote_downloads_require_a_checksum() {
    let dir = tempdir().unwrap();
    let archive = dir.path().join("demo.powerup.tar.gz");
    fs::write(&archive, b"archive bytes").unwrap();
    let error = download_pack(&file_url(&archive), None).await.unwrap_err();
    assert!(error.to_string().contains("checksum file"));
}

fn serve(routes: Vec<(String, Vec<u8>)>) -> (String, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let total = routes.len();
    let handle = std::thread::spawn(move || {
        for _ in 0..total {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0_u8; 4096];
            let read = stream.read(&mut buffer).unwrap();
            let request = String::from_utf8_lossy(&buffer[..read]);
            let path = request
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("/")
                .to_owned();
            let body = routes
                .iter()
                .find(|(route, _)| route == &path)
                .map(|(_, body)| body.clone())
                .unwrap_or_default();
            let status = if routes.iter().any(|(route, _)| route == &path) {
                "200 OK"
            } else {
                "404 Not Found"
            };
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    (format!("http://{address}"), handle)
}

#[tokio::test]
async fn fetches_and_downloads_over_http() {
    let dir = tempdir().unwrap();
    let archive = dir.path().join("demo.powerup.tar.gz");
    fs::write(&archive, b"http archive").unwrap();
    let digest = powerup_core::pack::sha256_file(&archive).unwrap();
    let index = INDEX.replace(
        "https://example.com/pricing.powerup.tar.gz",
        "/pricing.powerup.tar.gz",
    );
    let (base, server) = serve(vec![
        ("/index.json".to_owned(), index.into_bytes()),
        (
            "/pack.powerup.tar.gz".to_owned(),
            fs::read(&archive).unwrap(),
        ),
        (
            "/pack.powerup.tar.gz.sha256".to_owned(),
            format!("{digest}  pack.powerup.tar.gz\n").into_bytes(),
        ),
    ]);

    let fetched = powerup_core::remote::fetch_index(&format!("{base}/index.json"))
        .await
        .unwrap();
    assert_eq!(fetched.search("pricing").len(), 1);
    let download = download_pack(&format!("{base}/pack.powerup.tar.gz"), None)
        .await
        .unwrap();
    assert_eq!(download.sha256, digest);
    server.join().unwrap();
}

#[test]
fn finds_the_newest_semantic_version() {
    let index = RegistryIndex::from_json(
        r#"{
          "schemaVersion": 1,
          "powerups": [
            {"name":"demo","version":"1.9.0","download":"a","sha256":"a"},
            {"name":"demo","version":"1.10.0","download":"b","sha256":"b"}
          ]
        }"#,
    )
    .unwrap();
    assert_eq!(index.find("demo", None).unwrap().version, "1.10.0");
    assert_eq!(index.find("demo", Some("1.9.0")).unwrap().download, "a");
    assert!(index.find("missing", None).is_none());
}
