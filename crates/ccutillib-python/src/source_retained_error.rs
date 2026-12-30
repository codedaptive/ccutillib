use pyo3::exceptions::PyOSError;

pyo3::create_exception!(ccutillib, SourceRetainedError, PyOSError);
