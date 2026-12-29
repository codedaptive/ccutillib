#![cfg(feature = "config-file")]

use ccutillib::config_file::{ConfigFile, Error};
use serde::{Deserialize, Serialize, Serializer};
use std::fs;
use tempfile::TempDir;

#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct Settings {
    title: String,
    count: u32,
}

struct Unserializable;

impl Serialize for Unserializable {
    fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("deliberate serialization failure"))
    }
}

fn fixture() -> TempDir {
    tempfile::Builder::new()
        .prefix("config-file-test-")
        .tempdir_in(env!("CARGO_MANIFEST_DIR"))
        .unwrap()
}

#[test]
fn missing_exists_does_not_create_directory() {
    let dir = fixture();
    let config = ConfigFile::new(dir.path(), "findings").unwrap();

    assert!(!config.exists().unwrap());
    assert!(!dir.path().join(".code-chi").exists());
}

#[test]
fn missing_read_does_not_create_directory() {
    let dir = fixture();
    let config = ConfigFile::new(dir.path(), "findings").unwrap();

    assert_eq!(config.read::<Settings>().unwrap(), None);
    assert!(!dir.path().join(".code-chi").exists());
}

#[test]
fn write_creates_directory_round_trips_and_replaces_entire_value() {
    let dir = fixture();
    let config = ConfigFile::new(dir.path(), "findings").unwrap();
    let first = Settings {
        title: "a much longer original title".into(),
        count: 42,
    };
    let replacement = Settings {
        title: "new".into(),
        count: 1,
    };

    config.write(&first).unwrap();
    assert!(config.exists().unwrap());
    assert_eq!(config.read::<Settings>().unwrap(), Some(first));
    config.write(&replacement).unwrap();
    assert_eq!(config.read::<Settings>().unwrap(), Some(replacement));
    let bytes = fs::read_to_string(dir.path().join(".code-chi/findings.toml")).unwrap();
    assert!(!bytes.contains("original title"));
}

macro_rules! decode_case {
    ($name:ident, $content:expr) => {
        #[test]
        fn $name() {
            let dir = fixture();
            fs::create_dir(dir.path().join(".code-chi")).unwrap();
            let path = dir.path().join(".code-chi/findings.toml");
            fs::write(&path, $content).unwrap();
            let config = ConfigFile::new(dir.path(), "findings").unwrap();

            assert!(matches!(config.read::<Settings>(), Err(Error::Decode(_))));
            assert_eq!(fs::read(&path).unwrap(), $content.as_bytes());
        }
    };
}

decode_case!(read_malformed_toml_returns_decode, "title = [\n");
decode_case!(read_wrong_type_returns_decode, "title = 'ok'\ncount = 'not a number'\n");

#[test]
fn failed_encoding_preserves_existing_file() {
    let dir = fixture();
    fs::create_dir(dir.path().join(".code-chi")).unwrap();
    let path = dir.path().join(".code-chi/findings.toml");
    let original = b"# preserve exactly\ntitle = 'existing'\ncount = 7\n";
    fs::write(&path, original).unwrap();
    let config = ConfigFile::new(dir.path(), "findings").unwrap();

    assert!(matches!(config.write(&Unserializable), Err(Error::Encode(_))));
    assert_eq!(fs::read(&path).unwrap(), original);
}

#[test]
fn exists_propagates_path_not_directory_error_kind() {
    let dir = fixture();
    fs::write(dir.path().join(".code-chi"), b"not a directory").unwrap();
    let path = dir.path().join(".code-chi/findings.toml");
    let expected = fs::metadata(&path).unwrap_err().kind();
    let config = ConfigFile::new(dir.path(), "findings").unwrap();

    match config.exists() {
        Err(Error::Io(error)) => assert_eq!(error.kind(), expected),
        other => panic!("expected I/O error, got {other:?}"),
    }
}

#[test]
fn read_propagates_directory_error_kind() {
    let dir = fixture();
    let path = dir.path().join(".code-chi/findings.toml");
    fs::create_dir_all(&path).unwrap();
    let expected = fs::read(&path).unwrap_err().kind();
    let config = ConfigFile::new(dir.path(), "findings").unwrap();

    match config.read::<Settings>() {
        Err(Error::Io(error)) => assert_eq!(error.kind(), expected),
        other => panic!("expected I/O error, got {other:?}"),
    }
}

#[test]
fn relocate_moves_exact_bytes_and_removes_source() {
    let dir = fixture();
    let source = dir.path().join("previous.toml");
    let original = b"# retained comment\r\ntitle = 'original'  # formatting\r\ncount = 7\r\n";
    fs::write(&source, original).unwrap();
    let config = ConfigFile::new(dir.path(), "findings").unwrap();

    config.relocate_from(&source).unwrap();
    assert_eq!(fs::read(dir.path().join(".code-chi/findings.toml")).unwrap(), original);
    assert!(!source.exists());
}

#[test]
fn relocate_collision_preserves_source_and_destination() {
    let dir = fixture();
    let source = dir.path().join("previous.toml");
    let destination = dir.path().join(".code-chi/findings.toml");
    let source_bytes = b"# source\ntitle = 'source'\n";
    let destination_bytes = b"# destination\ntitle = 'destination'\n";
    fs::create_dir(destination.parent().unwrap()).unwrap();
    fs::write(&source, source_bytes).unwrap();
    fs::write(&destination, destination_bytes).unwrap();
    let config = ConfigFile::new(dir.path(), "findings").unwrap();

    assert!(matches!(config.relocate_from(&source), Err(Error::Conflict)));
    assert_eq!(fs::read(&source).unwrap(), source_bytes);
    assert_eq!(fs::read(&destination).unwrap(), destination_bytes);
}
