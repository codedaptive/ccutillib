use super::{relocate_from::relocate, Error};
use ccutillib_interfaces::{ConfigFilesystem, InstallOutcome};
use std::cell::{Cell, RefCell};
use std::io::{self, ErrorKind};
use std::path::Path;

const OLD: &str = "previous.toml";
const NEW: &str = ".code-chi/findings.toml";
const ORIGINAL: &[u8] = b"# preserve \xff\r\nlimit = 7\r\n";
const OTHER: &[u8] = b"limit = 9\n";

#[derive(Default)]
struct Files {
    source: Cell<Option<&'static [u8]>>,
    destination: RefCell<Option<Vec<u8>>>,
    read_error: Option<ErrorKind>,
    entry_error: Option<ErrorKind>,
    install_error: Option<ErrorKind>,
    racing_entry: Option<&'static [u8]>,
    remove_error: Cell<Option<ErrorKind>>,
}

impl ConfigFilesystem for Files {
    fn exists(&self, _: &Path) -> io::Result<bool> {
        unreachable!()
    }

    fn entry_exists(&self, path: &Path) -> io::Result<bool> {
        assert_eq!(path, Path::new(NEW));
        if let Some(kind) = self.entry_error {
            return Err(kind.into());
        }
        Ok(self.destination.borrow().is_some())
    }

    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        assert_eq!(path, Path::new(OLD));
        if let Some(kind) = self.read_error {
            return Err(kind.into());
        }
        Ok(self.source.get().map(Vec::from))
    }

    fn install(&self, path: &Path, bytes: &[u8], replace: bool) -> io::Result<InstallOutcome> {
        assert_eq!(path, Path::new(NEW));
        assert!(!replace);
        if let Some(kind) = self.install_error {
            return Err(kind.into());
        }
        let mut destination = self.destination.borrow_mut();
        if let Some(entry) = self.racing_entry {
            destination.get_or_insert_with(|| entry.to_vec());
        }
        if destination.is_some() {
            return Ok(InstallOutcome::Occupied);
        }
        *destination = Some(bytes.to_vec());
        Ok(InstallOutcome::Installed)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        assert_eq!(path, Path::new(OLD));
        assert_eq!(self.destination.borrow().as_deref(), Some(ORIGINAL));
        if let Some(kind) = self.remove_error.take() {
            return Err(kind.into());
        }
        self.source.set(None);
        Ok(())
    }
}

#[test]
fn occupied_entry_takes_precedence_over_missing_source() {
    let files = Files::default();
    files.destination.replace(Some(OTHER.to_vec()));
    assert!(matches!(
        relocate(&files, Path::new(OLD), Path::new(NEW)),
        Err(Error::Conflict)
    ));
    assert_eq!(files.destination.borrow().as_deref(), Some(OTHER));
}

#[test]
fn missing_source_is_not_found_and_publishes_nothing() {
    let files = Files::default();
    assert!(matches!(
        relocate(&files, Path::new(OLD), Path::new(NEW)),
        Err(Error::Io(error)) if error.kind() == ErrorKind::NotFound
    ));
    assert!(files.destination.borrow().is_none());
}

#[test]
fn unreadable_source_preserves_io_error_unless_destination_is_occupied() {
    let files = Files {
        source: Cell::new(Some(ORIGINAL)),
        read_error: Some(ErrorKind::PermissionDenied),
        ..Files::default()
    };
    assert!(matches!(
        relocate(&files, Path::new(OLD), Path::new(NEW)),
        Err(Error::Io(error)) if error.kind() == ErrorKind::PermissionDenied
    ));
    assert!(files.destination.borrow().is_none());
    files.destination.replace(Some(OTHER.to_vec()));
    assert!(matches!(
        relocate(&files, Path::new(OLD), Path::new(NEW)),
        Err(Error::Conflict)
    ));
    assert_eq!(files.source.get(), Some(ORIGINAL));
    assert_eq!(files.destination.borrow().as_deref(), Some(OTHER));
}

#[test]
fn readable_source_reports_collision_even_when_destination_lookup_is_denied() {
    let files = Files {
        source: Cell::new(Some(ORIGINAL)),
        destination: RefCell::new(Some(OTHER.to_vec())),
        entry_error: Some(ErrorKind::PermissionDenied),
        ..Files::default()
    };
    assert!(matches!(
        relocate(&files, Path::new(OLD), Path::new(NEW)),
        Err(Error::Conflict)
    ));
    assert_eq!(files.source.get(), Some(ORIGINAL));
    assert_eq!(files.destination.borrow().as_deref(), Some(OTHER));
}

#[test]
fn failed_publication_preserves_source_and_any_racing_entry() {
    for (install_error, racing_entry) in [(None, Some(OTHER)), (Some(ErrorKind::WriteZero), None)] {
        let files = Files {
            source: Cell::new(Some(ORIGINAL)),
            install_error,
            racing_entry,
            ..Files::default()
        };
        match (install_error, relocate(&files, Path::new(OLD), Path::new(NEW))) {
            (None, Err(Error::Conflict)) => (),
            (Some(kind), Err(Error::Io(error))) => assert_eq!(error.kind(), kind),
            other => panic!("unexpected publication result: {other:?}"),
        }
        assert_eq!(files.source.get(), Some(ORIGINAL));
        assert_eq!(files.destination.borrow().as_deref(), racing_entry);
    }
}

#[test]
fn already_exists_during_preparation_is_io_and_preserves_source() {
    let files = Files {
        source: Cell::new(Some(ORIGINAL)),
        install_error: Some(ErrorKind::AlreadyExists),
        ..Files::default()
    };
    assert!(matches!(
        relocate(&files, Path::new(OLD), Path::new(NEW)),
        Err(Error::Io(error)) if error.kind() == ErrorKind::AlreadyExists
    ));
    assert_eq!(files.source.get(), Some(ORIGINAL));
    assert!(files.destination.borrow().is_none());
}

#[test]
fn removal_failure_after_complete_publication_retains_both_copies() {
    let files = Files {
        source: Cell::new(Some(ORIGINAL)),
        remove_error: Cell::new(Some(ErrorKind::PermissionDenied)),
        ..Files::default()
    };
    assert!(matches!(
        relocate(&files, Path::new(OLD), Path::new(NEW)),
        Err(Error::SourceRetained(error)) if error.kind() == ErrorKind::PermissionDenied
    ));
    assert!(files.remove_error.get().is_none());
    assert_eq!(files.source.get(), Some(ORIGINAL));
    assert_eq!(files.destination.borrow().as_deref(), Some(ORIGINAL));
}
