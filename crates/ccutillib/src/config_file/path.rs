use std::path::Path;

use super::ConfigFile;

impl ConfigFile {
    pub fn path(&self) -> &Path {
        &self.path
    }
}
