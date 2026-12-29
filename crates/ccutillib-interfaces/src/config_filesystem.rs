use crate::InstallOutcome;
use std::io;
use std::path::Path;

pub trait ConfigFilesystem {
    fn exists(&self, path: &Path) -> io::Result<bool>;
    fn entry_exists(&self, path: &Path) -> io::Result<bool>;
    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>>;
    fn install(&self, path: &Path, bytes: &[u8], replace: bool) -> io::Result<InstallOutcome>;
    fn remove(&self, path: &Path) -> io::Result<()>;
}
