use std::path::PathBuf;

#[derive(Debug)]
pub struct ConfigFile {
    pub(super) path: PathBuf,
}
