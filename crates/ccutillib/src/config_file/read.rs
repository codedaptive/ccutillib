use super::{local_filesystem::LocalFilesystem, ConfigFile, Error};
use ccutillib_interfaces::ConfigFilesystem;
use serde::de::DeserializeOwned;

impl ConfigFile {
    pub fn read<T: DeserializeOwned>(&self) -> Result<Option<T>, Error> {
        LocalFilesystem
            .read(&self.path)
            .map_err(Error::Io)?
            .as_deref()
            .map(decode)
            .transpose()
    }
}

pub(super) fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Error> {
    toml::from_slice(bytes).map_err(Error::Decode)
}
