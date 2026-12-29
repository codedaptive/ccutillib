use ccutillib_interfaces::{ConfigFilesystem, InstallOutcome};
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use tempfile::NamedTempFile;

pub(super) struct LocalFilesystem;

fn entry_type(path: &Path) -> io::Result<Option<fs::FileType>> {
    match fs::symlink_metadata(path) {
        Ok(entry) => Ok(Some(entry.file_type())),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let Some(parent) = path.parent() else {
                return Ok(None);
            };
            match fs::symlink_metadata(parent) {
                Ok(dir) if dir.is_dir() || (dir.is_symlink() && fs::metadata(parent)?.is_dir()) => {
                    Ok(None)
                }
                Ok(_) => Err(error),
                Err(missing) if missing.kind() == ErrorKind::NotFound => Ok(None),
                Err(other) => Err(other),
            }
        }
        Err(error) => Err(error),
    }
}

fn target_type(path: &Path) -> io::Result<Option<fs::FileType>> {
    let target = match entry_type(path)? {
        Some(entry) if entry.is_symlink() => fs::metadata(path)?.file_type(),
        Some(entry) => entry,
        None => return Ok(None),
    };
    if !target.is_file() && !target.is_dir() {
        return Err(ErrorKind::InvalidInput.into());
    }
    Ok(Some(target))
}

impl ConfigFilesystem for LocalFilesystem {
    fn exists(&self, path: &Path) -> io::Result<bool> {
        match target_type(path)? {
            Some(target) if target.is_dir() => Err(ErrorKind::IsADirectory.into()),
            target => Ok(target.is_some()),
        }
    }

    fn entry_exists(&self, path: &Path) -> io::Result<bool> {
        Ok(entry_type(path)?.is_some())
    }

    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        match target_type(path)? {
            Some(_) => fs::read(path).map(Some),
            None => Ok(None),
        }
    }

    fn install(&self, path: &Path, bytes: &[u8], replace: bool) -> io::Result<InstallOutcome> {
        let parent = path.parent().ok_or(ErrorKind::InvalidInput)?;
        fs::create_dir_all(parent)?;
        let mut staged = NamedTempFile::new_in(parent)?;
        staged.write_all(bytes)?;
        staged.as_file().sync_all()?;
        if replace {
            staged.persist(path)?;
            return Ok(InstallOutcome::Installed);
        }
        let Err(failure) = staged.persist_noclobber(path) else {
            return Ok(InstallOutcome::Installed);
        };
        let kind = failure.error.kind();
        if matches!(
            kind,
            ErrorKind::AlreadyExists | ErrorKind::IsADirectory | ErrorKind::DirectoryNotEmpty
        ) || (cfg!(windows)
            && kind == ErrorKind::PermissionDenied
            && matches!(self.entry_exists(path), Ok(true)))
        {
            return Ok(InstallOutcome::Occupied);
        }
        Err(failure.error)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }
}
