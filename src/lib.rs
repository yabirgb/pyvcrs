use pyo3::prelude::*;
use pyo3::wrap_pyfunction;

mod cassette;
mod cassette_yaml;
mod constants;
mod matcher;
mod types;

#[pyfunction]
fn load_cassette(path: &str) -> PyResult<Vec<types::RecordEntry>> {
    cassette_yaml::load_cassette(path)
        .map_err(|err| pyo3::exceptions::PyValueError::new_err(err))
}

#[pyfunction]
fn request_matches(
    py: Python,
    r1: &types::Request,
    r2: &types::Request,
    matchers: Vec<PyObject>,
    fast_fail: Option<bool>,
) -> PyResult<(Vec<String>, Vec<String>)> {
    let matchers = matcher::parse_matchers(py, matchers)?;
    matcher::evaluate_matchers(py, r1, r2, &matchers, fast_fail.unwrap_or(false))
}

#[pyfunction]
fn find_match(
    py: Python,
    request: &types::Request,
    entries: Vec<types::RecordEntry>,
    matchers: Vec<PyObject>,
    fast_fail: Option<bool>,
) -> PyResult<Option<types::RecordEntry>> {
    let matchers = matcher::parse_matchers(py, matchers)?;
    let fast_fail = fast_fail.unwrap_or(false);
    for entry in entries {
        let (_successes, failures) =
            matcher::evaluate_matchers(py, request, &entry.request, &matchers, fast_fail)?;
        if failures.is_empty() {
            return Ok(Some(entry));
        }
    }
    Ok(None)
}

/// A Python module implemented in Rust.
#[pymodule]
fn pyvcrs_core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<types::Request>()?;
    m.add_class::<types::Response>()?;
    m.add_class::<types::RecordEntry>()?;
    m.add_function(wrap_pyfunction!(load_cassette, m)?)?;
    m.add_function(wrap_pyfunction!(request_matches, m)?)?;
    m.add_function(wrap_pyfunction!(find_match, m)?)?;
    Ok(())
}
