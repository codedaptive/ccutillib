#![cfg(feature = "config-file")]

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

fn fixture() -> TempDir {
    let root = fs::canonicalize(env!("CARGO_TARGET_TMPDIR")).unwrap();
    if let Some(home) = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .and_then(|home| fs::canonicalize(home).ok())
    {
        assert_ne!(root, home);
    }
    tempfile::Builder::new().prefix("config-adapter-").tempdir_in(root).unwrap()
}

fn run(dir: &Path, args: &[OsString], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cc-config"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn args(verb: &str, dir: &Path, product: &str) -> Vec<OsString> {
    vec![verb.into(), dir.as_os_str().to_owned(), product.into()]
}

fn success(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

fn failure(output: &Output, status: i32, dir: &Path) {
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let diagnostic = std::str::from_utf8(&output.stderr).unwrap();
    assert!(!diagnostic.trim().is_empty());
    assert!(diagnostic.len() <= 128, "{diagnostic:?}");
    assert_eq!(diagnostic.lines().count(), 1, "{diagnostic:?}");
    assert!(!diagnostic.contains(dir.to_str().unwrap()), "{diagnostic:?}");
    assert!(!diagnostic.contains("PRIVATE_SENTINEL"), "{diagnostic:?}");
    assert!(!diagnostic.contains("TOML parse error"), "{diagnostic:?}");
}

#[test]
fn path_prints_exact_utf8_path_without_creating_it() {
    let dir = fixture();
    let output = run(dir.path(), &args("path", dir.path(), "café"), b"");
    success(&output);
    let expected = dir.path().join(".code-chi").join("café.toml");
    assert_eq!(output.stdout, format!("{}\n", expected.to_str().unwrap()).as_bytes());
    assert!(!dir.path().join(".code-chi").exists());
}

macro_rules! round_trip {
    ($name:ident, $input:expr, $expected:expr) => {
        #[test]
        fn $name() {
            let dir = fixture();
            let output = run(dir.path(), &args("write", dir.path(), "sample"), $input);
            success(&output);
            assert!(output.stdout.is_empty());
            assert!(dir.path().join(".code-chi/sample.toml").is_file());
            let output = run(dir.path(), &args("read", dir.path(), "sample"), b"");
            success(&output);
            let table: toml::Table = toml::from_str(std::str::from_utf8(&output.stdout).unwrap()).unwrap();
            let expected: toml::Table = toml::from_str($expected).unwrap();
            assert_eq!(table, expected);
        }
    };
}

round_trip!(write_read_empty_document, b"", "");
round_trip!(write_read_nested_utf8_document, b"title = 'caf\xc3\xa9'\n[nested]\ncount = 42\n", "title = 'café'\n[nested]\ncount = 42\n");

#[test]
fn read_missing_returns_three_without_creating_directory() {
    let dir = fixture();
    let output = run(dir.path(), &args("read", dir.path(), "sample"), b"");
    failure(&output, 3, dir.path());
    assert!(!dir.path().join(".code-chi").exists());
}

macro_rules! invalid_read {
    ($name:ident, $bytes:expr) => {
        #[test]
        fn $name() {
            let dir = fixture();
            let folder = dir.path().join(".code-chi");
            fs::create_dir(&folder).unwrap();
            let path = folder.join("sample.toml");
            fs::write(&path, $bytes).unwrap();
            let output = run(dir.path(), &args("read", dir.path(), "sample"), b"");
            failure(&output, 6, dir.path());
            assert_eq!(fs::read(path).unwrap(), $bytes);
        }
    };
}

invalid_read!(read_malformed_toml_preserves_bytes, b"PRIVATE_SENTINEL = [\n");
invalid_read!(read_invalid_utf8_preserves_bytes, b"PRIVATE_SENTINEL = '\xff'\n");

macro_rules! invalid_write {
    ($name:ident, $input:expr) => {
        #[test]
        fn $name() {
            let dir = fixture();
            let folder = dir.path().join(".code-chi");
            fs::create_dir(&folder).unwrap();
            let path = folder.join("sample.toml");
            let original = b"# PRIVATE_SENTINEL retained\nvalue = 7\n";
            fs::write(&path, original).unwrap();
            let output = run(dir.path(), &args("write", dir.path(), "sample"), $input);
            failure(&output, 6, dir.path());
            assert_eq!(fs::read(path).unwrap(), original);
        }
    };
}

invalid_write!(write_malformed_toml_preserves_bytes, b"PRIVATE_SENTINEL = [\n");
invalid_write!(write_invalid_utf8_preserves_bytes, b"PRIVATE_SENTINEL = '\xff'\n");

macro_rules! invalid_args {
    ($name:ident, $build:expr) => {
        #[test]
        fn $name() {
            let dir = fixture();
            let arguments: Vec<OsString> = ($build)(dir.path());
            let output = run(dir.path(), &arguments, b"");
            failure(&output, 2, dir.path());
            assert!(!dir.path().join(".code-chi").exists());
        }
    };
}

invalid_args!(reject_missing_verb, |_: &Path| vec![]);
invalid_args!(reject_unknown_verb, |dir: &Path| args("PRIVATE_SENTINEL", dir, "sample"));
invalid_args!(reject_missing_product, |dir: &Path| vec!["read".into(), dir.as_os_str().to_owned()]);
invalid_args!(reject_extra_argument, |dir: &Path| { let mut a = args("path", dir, "sample"); a.push("extra".into()); a });
invalid_args!(reject_relocate_missing_source, |dir: &Path| args("relocate", dir, "sample"));
invalid_args!(reject_relocate_extra_argument, |dir: &Path| { let mut a = args("relocate", dir, "sample"); a.extend([dir.join("old").into_os_string(), "extra".into()]); a });

macro_rules! invalid_stem {
    ($name:ident, $stem:expr) => {
        invalid_args!($name, |dir: &Path| args("path", dir, $stem));
    };
}

invalid_stem!(reject_empty_stem, "");
invalid_stem!(reject_dot_stem, ".");
invalid_stem!(reject_parent_stem, "..");
invalid_stem!(reject_slash_stem, "PRIVATE_SENTINEL/name");
invalid_stem!(reject_backslash_stem, "PRIVATE_SENTINEL\\name");
invalid_stem!(reject_drive_prefix_stem, "C:PRIVATE_SENTINEL");
invalid_stem!(reject_toml_suffix_stem, "PRIVATE_SENTINEL.ToMl");
invalid_stem!(reject_device_stem, "CON.txt");
invalid_stem!(reject_trailing_space_stem, "PRIVATE_SENTINEL ");
invalid_stem!(reject_reserved_character_stem, "PRIVATE_SENTINEL?");

#[cfg(unix)]
fn invalid_os_string() -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(vec![0xff])
}

#[cfg(windows)]
fn invalid_os_string() -> OsString {
    use std::os::windows::ffi::OsStringExt;
    OsString::from_wide(&[0xd800])
}

#[cfg(any(unix, windows))]
invalid_args!(reject_non_utf8_product, |dir: &Path| { let mut a = args("path", dir, "sample"); a[2] = invalid_os_string(); a });
#[cfg(any(unix, windows))]
invalid_args!(reject_non_utf8_verb, |dir: &Path| { let mut a = args("path", dir, "sample"); a[0] = invalid_os_string(); a });
#[cfg(any(unix, windows))]
invalid_args!(reject_non_utf8_directory, |dir: &Path| { let mut a = args("path", dir, "sample"); a[1] = invalid_os_string(); a });
#[cfg(any(unix, windows))]
invalid_args!(reject_non_utf8_relocation_source, |dir: &Path| { let mut a = args("relocate", dir, "sample"); a.push(invalid_os_string()); a });

macro_rules! relocation {
    ($name:ident, $source:expr, $destination:expr, $status:expr) => {
        #[test]
        fn $name() {
            let dir = fixture();
            let old = dir.path().join("explicit-old.toml");
            let destination = dir.path().join(".code-chi/sample.toml");
            let source: Option<&[u8]> = $source;
            let existing: Option<&[u8]> = $destination;
            if let Some(bytes) = source { fs::write(&old, bytes).unwrap(); }
            if let Some(bytes) = existing {
                fs::create_dir_all(destination.parent().unwrap()).unwrap();
                fs::write(&destination, bytes).unwrap();
            }
            let mut arguments = args("relocate", dir.path(), "sample");
            arguments.push(old.clone().into_os_string());
            let output = run(dir.path(), &arguments, b"");
            if $status == 0 {
                success(&output);
                assert!(output.stdout.is_empty());
                assert!(!old.exists());
                assert_eq!(fs::read(&destination).unwrap(), source.unwrap());
            } else {
                failure(&output, $status, dir.path());
                assert_eq!(fs::read(&old).ok().as_deref(), source);
                assert_eq!(fs::read(&destination).ok().as_deref(), existing);
            }
        }
    };
}

relocation!(relocate_preserves_exact_bytes_and_removes_source, Some(b"# comment\r\ninvalid = '\xff'\r\n"), None, 0);
relocation!(relocate_missing_source_returns_three, None, None, 3);
relocation!(relocate_collision_preserves_both, Some(b"# source\nvalue = 1\n"), Some(b"# destination\nvalue = 2\n"), 4);
relocation!(relocate_missing_source_with_occupied_destination_returns_four, None, Some(b"# destination\nvalue = 2\n"), 4);
