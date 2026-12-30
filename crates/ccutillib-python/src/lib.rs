mod config_error;
mod read;
mod relocate;
mod source_retained_error;
mod toml_error;

use pyo3::prelude::*;

#[pymodule]
fn ccutillib(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(read::read, module)?)?;
    module.add_function(wrap_pyfunction!(relocate::relocate, module)?)?;
    module.add("TomlError", module.py().get_type::<toml_error::TomlError>())?;
    module.add(
        "SourceRetainedError",
        module
            .py()
            .get_type::<source_retained_error::SourceRetainedError>(),
    )?;
    module.add("__version__", env!("CARGO_PKG_VERSION"))
}
