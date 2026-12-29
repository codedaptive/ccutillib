use super::{local_filesystem::LocalFilesystem, ConfigFile, Error};
use ccutillib_interfaces::ConfigFilesystem;

impl ConfigFile {
    pub fn exists(&self) -> Result<bool, Error> {
        LocalFilesystem.exists(&self.path).map_err(Error::Io)
    }
}
