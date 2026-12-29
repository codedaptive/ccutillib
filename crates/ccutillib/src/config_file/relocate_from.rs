use super::{local_filesystem::LocalFilesystem, ConfigFile, Error};
use ccutillib_interfaces::ConfigFilesystem;
use std::io::ErrorKind;
use std::path::Path;

impl ConfigFile {
    pub fn relocate_from(&self, old: &Path) -> Result<(), Error> {
        relocate(&LocalFilesystem, old, &self.path)
    }
}

pub(super) fn relocate(
    files: &impl ConfigFilesystem,
    old: &Path,
    destination: &Path,
) -> Result<(), Error> {
    if files.entry_exists(destination).map_err(Error::Io)? {
        return Err(Error::Conflict);
    }
    let bytes = files
        .read(old)
        .map_err(Error::Io)?
        .ok_or_else(|| Error::Io(ErrorKind::NotFound.into()))?;
    files
        .install(destination, &bytes, false)
        .map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => Error::Conflict,
            _ => Error::Io(error),
        })?;
    files.remove(old).map_err(Error::SourceRetained)
}
