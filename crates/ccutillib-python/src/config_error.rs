use crate::source_retained_error::SourceRetainedError;
use crate::toml_error::TomlError;
use ::ccutillib::config_file::Error;
use pyo3::exceptions::{PyFileExistsError, PyFileNotFoundError, PyOSError, PyValueError};
use pyo3::{PyErr, PyTypeInfo};
use std::io::{self, ErrorKind};

pub(crate) fn config_error(error: Error) -> PyErr {
    match error {
        Error::InvalidStem => PyValueError::new_err("invalid configuration file stem"),
        Error::Decode(_) => TomlError::new_err("cannot decode configuration TOML"),
        Error::Encode(_) => TomlError::new_err("cannot encode configuration TOML"),
        Error::Conflict => PyFileExistsError::new_err("configuration destination is occupied"),
        Error::SourceRetained(source) => os_error::<SourceRetainedError>(
            source.raw_os_error(),
            "configuration copied, but the source could not be removed",
        ),
        Error::Io(source) => match (source.kind(), source.raw_os_error()) {
            (ErrorKind::NotFound, code) => os_error::<PyFileNotFoundError>(code, "file not found"),
            (kind, None) => io::Error::from(kind).into(),
            (_, code) => os_error::<PyOSError>(code, "configuration file operation failed"),
        },
    }
}

fn os_error<T: PyTypeInfo>(code: Option<i32>, message: &'static str) -> PyErr {
    match code {
        None => PyErr::new::<T, _>(message),
        #[cfg(windows)]
        Some(winerror) => PyErr::new::<T, _>((0, message, None::<String>, winerror)),
        #[cfg(not(windows))]
        Some(errno) => PyErr::new::<T, _>((errno, message)),
    }
}
