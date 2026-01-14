use pyo3::prelude::*;
use std::collections::HashMap;
use urlparse::Url;

#[pyclass]
#[derive(Clone)]
pub struct Request {
    #[pyo3(get)]
    pub method: String,
    #[pyo3(get)]
    pub url: String,
    #[pyo3(get)]
    pub body: String,
    #[pyo3(get)]
    pub headers: HashMap<String, String>,
    parsed_url: Url,
}

#[pyclass]
#[derive(Clone)]
pub struct Response {
    #[pyo3(get)]
    body: Vec<u8>,
    #[pyo3(get)]
    headers: HashMap<String, Vec<String>>,
    #[pyo3(get)]
    status: u16,
}

#[pyclass]
#[derive(Clone)]
pub struct RecordEntry {
    #[pyo3(get)]
    pub request: Request,
    #[pyo3(get)]
    pub response: Response,
}

impl Request {
    pub fn from_parts(
        method: String,
        url: String,
        body: String,
        headers: HashMap<String, String>,
    ) -> Self {
        let parsed_url = Url::parse(&url);
        Self {
            method,
            url,
            body,
            headers,
            parsed_url,
        }
    }

}

impl Response {
    pub fn from_parts(
        body: Vec<u8>,
        headers: HashMap<String, Vec<String>>,
        status: u16,
    ) -> Self {
        Self {
            body,
            headers,
            status,
        }
    }
}

impl RecordEntry {
    pub fn from_parts(request: Request, response: Response) -> Self {
        Self { request, response }
    }
}

#[pymethods]
impl Request {
    #[new]
    pub fn new(
        method: String,
        url: String,
        body: Option<String>,
        headers: Option<HashMap<String, String>>,
    ) -> PyResult<Self> {
        Ok(Self::from_parts(
            method,
            url,
            body.unwrap_or_default(),
            headers.unwrap_or_default(),
        ))
    }

    pub fn host(&self) -> Option<&str> {
        self.parsed_url.hostname.as_deref()
    }

    pub fn scheme(&self) -> &str {
        self.parsed_url.scheme.as_ref()
    }

    pub fn port(&self) -> Option<u16> {
        match self.parsed_url.scheme.as_ref() {
            "https" => Some(443),
            "http" => Some(80),
            _ => self.parsed_url.port,
        }
    }

    pub fn path(&self) -> &str {
        self.parsed_url.path.as_str()
    }

    pub fn query(&self) -> Option<HashMap<String, Vec<String>>> {
        self.parsed_url.get_parsed_query()
    }
}

#[pymethods]
impl Response {
    #[new]
    pub fn new(
        body: Option<Vec<u8>>,
        headers: Option<HashMap<String, Vec<String>>>,
        status: u16,
    ) -> PyResult<Self> {
        Ok(Self::from_parts(
            body.unwrap_or_default(),
            headers.unwrap_or_default(),
            status,
        ))
    }
}

#[pymethods]
impl RecordEntry {
    #[new]
    pub fn new(request: Request, response: Response) -> PyResult<Self> {
        Ok(Self::from_parts(request, response))
    }
}
