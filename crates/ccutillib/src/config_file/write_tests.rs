use super::{
    write::{encode, write_with},
    Error,
};
use ccutillib_interfaces::{ConfigFilesystem, InstallOutcome};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::Path;

#[test]
fn unsupported_table_key_is_an_encode_error() {
    assert!(matches!(
        encode(&BTreeMap::from([((1, 2), "value")])),
        Err(Error::Encode(_))
    ));
}

const TARGET: &str = ".code-chi/findings.toml";
const ORIGINAL: &[u8] = b"# original\r\nlimit = 7\r\n";

struct FailedWrite {
    contents: Cell<Option<&'static [u8]>>,
    attempted: Cell<bool>,
}

impl ConfigFilesystem for FailedWrite {
    fn exists(&self, _: &Path) -> io::Result<bool> {
        unreachable!()
    }

    fn entry_exists(&self, _: &Path) -> io::Result<bool> {
        unreachable!()
    }

    fn read(&self, _: &Path) -> io::Result<Option<Vec<u8>>> {
        unreachable!()
    }

    fn install(&self, path: &Path, bytes: &[u8], replace: bool) -> io::Result<InstallOutcome> {
        assert_eq!(path, Path::new(TARGET));
        assert!(replace);
        assert!(!self.attempted.replace(true));
        assert_eq!(self.contents.get(), Some(ORIGINAL));
        assert_eq!(
            toml::from_slice::<BTreeMap<String, u8>>(bytes).unwrap(),
            BTreeMap::from([("limit".to_owned(), 9)])
        );
        Err(ErrorKind::WriteZero.into())
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        assert_eq!(path, Path::new(TARGET));
        self.contents.set(None);
        Ok(())
    }
}

#[test]
fn failed_replacement_preserves_existing_file_and_io_kind() {
    let files = FailedWrite {
        contents: Cell::new(Some(ORIGINAL)),
        attempted: Cell::new(false),
    };
    assert!(matches!(
        write_with(&files, Path::new(TARGET), &BTreeMap::from([("limit", 9)])),
        Err(Error::Io(error)) if error.kind() == ErrorKind::WriteZero
    ));
    assert!(files.attempted.get());
    assert_eq!(files.contents.get(), Some(ORIGINAL));
}
