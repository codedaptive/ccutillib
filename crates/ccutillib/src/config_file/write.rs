use super::{local_filesystem::LocalFilesystem, ConfigFile, Error};
use ccutillib_interfaces::ConfigFilesystem;
use serde::Serialize;

impl ConfigFile {
    pub fn write<T: Serialize>(&self, value: &T) -> Result<(), Error> {
        LocalFilesystem
            .install(&self.path, encode(value)?.as_bytes(), true)
            .map_err(Error::Io)
    }
}

pub(super) fn encode<T: Serialize>(value: &T) -> Result<String, Error> {
    toml::to_string(value).map_err(Error::Encode)
}
