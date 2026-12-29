use super::{local_filesystem::LocalFilesystem, ConfigFile, Error};
use ccutillib_interfaces::{ConfigFilesystem, InstallOutcome};
use serde::Serialize;
use std::io::ErrorKind;
use std::path::Path;

impl ConfigFile {
    pub fn write<T: Serialize>(&self, value: &T) -> Result<(), Error> {
        write_with(&LocalFilesystem, &self.path, value)
    }
}

pub(super) fn write_with<T: Serialize>(
    files: &impl ConfigFilesystem,
    path: &Path,
    value: &T,
) -> Result<(), Error> {
    match files
        .install(path, encode(value)?.as_bytes(), true)
        .map_err(Error::Io)?
    {
        InstallOutcome::Installed => Ok(()),
        InstallOutcome::Occupied => Err(Error::Io(ErrorKind::AlreadyExists.into())),
    }
}

pub(super) fn encode<T: Serialize>(value: &T) -> Result<String, Error> {
    toml::to_string(value).map_err(Error::Encode)
}
