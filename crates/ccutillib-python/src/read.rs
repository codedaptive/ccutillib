use std::path::Path;

use ::ccutillib::config_file::{ConfigFile, Error};
use pyo3::prelude::*;

use crate::config_error::config_error;

#[pyfunction]
pub fn read(dir: &str, product: &str) -> PyResult<Option<String>> {
    ConfigFile::new(Path::new(dir), product)
        .and_then(|file| file.read::<toml::Table>())
        .and_then(|table| {
            table
                .map(|table| toml::to_string(&table).map_err(Error::Encode))
                .transpose()
        })
        .map_err(config_error)
}
