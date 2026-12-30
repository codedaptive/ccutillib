use std::path::Path;

use ::ccutillib::config_file::ConfigFile;
use pyo3::prelude::*;

use crate::config_error::config_error;

#[pyfunction]
pub fn relocate(dir: &str, product: &str, old: &str) -> PyResult<()> {
    ConfigFile::new(Path::new(dir), product)
        .and_then(|file| file.relocate_from(Path::new(old)))
        .map_err(config_error)
}
