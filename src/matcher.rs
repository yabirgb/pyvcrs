use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::types::Request;

pub enum Matcher {
    Builtin(String),
    Python(Py<PyAny>),
}

pub fn parse_matchers(py: Python, raw: Vec<PyObject>) -> PyResult<Vec<Matcher>> {
    let mut matchers = Vec::with_capacity(raw.len());
    for item in raw {
        let bound = item.bind(py);
        if bound.is_instance_of::<PyString>() {
            let name = bound.extract::<String>()?;
            matchers.push(Matcher::Builtin(name));
        } else if bound.is_callable() {
            matchers.push(Matcher::Python(item));
        } else {
            return Err(pyo3::exceptions::PyTypeError::new_err(
                "Matchers must be strings or callables",
            ));
        }
    }
    Ok(matchers)
}

pub fn evaluate_matchers(
    py: Python,
    r1: &Request,
    r2: &Request,
    matchers: &[Matcher],
    fast_fail: bool,
) -> PyResult<(Vec<String>, Vec<String>)> {
    let mut successes = Vec::new();
    let mut failures = Vec::new();

    let py_r1 = Py::new(py, r1.clone())?;
    let py_r2 = Py::new(py, r2.clone())?;

    for matcher in matchers {
        let (name, success) = match matcher {
            Matcher::Builtin(name) => (name.clone(), builtin_match(name, r1, r2)),
            Matcher::Python(callable) => {
                let bound = callable.bind(py);
                let result = bound.call1((py_r1.clone_ref(py), py_r2.clone_ref(py)))?;
                let success = result.is_truthy()?;
                let name = bound
                    .getattr("__name__")
                    .and_then(|value| value.extract::<String>())
                    .unwrap_or_else(|_| "<matcher>".to_string());
                (name, success)
            }
        };

        if success {
            successes.push(name);
        } else {
            failures.push(name);
            if fast_fail {
                break;
            }
        }
    }

    Ok((successes, failures))
}

fn builtin_match(name: &str, r1: &Request, r2: &Request) -> bool {
    match name {
        "method" => r1.method == r2.method,
        "uri" => r1.url == r2.url,
        "headers" => r1.headers == r2.headers,
        "body" => r1.body == r2.body,
        "scheme" => r1.scheme() == r2.scheme(),
        "host" => r1.host() == r2.host(),
        "port" => r1.port() == r2.port(),
        "path" => r1.path() == r2.path(),
        "query" => r1.query() == r2.query(),
        _ => false,
    }
}
