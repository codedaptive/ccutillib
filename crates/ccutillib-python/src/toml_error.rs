use pyo3::exceptions::PyValueError;

pyo3::create_exception!(ccutillib, TomlError, PyValueError);
