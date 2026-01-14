use std::vec;

use pyo3::prelude::*;

use crate::{constants::RecordMode, types::Request};

pub struct Cassette {
    name: String,
    match_on: Vec<String>,
    record_mode: RecordMode,
    filter_functions: Vec<Py<PyAny>>,
    allow_playback_repeat: bool,
}

impl Cassette {
    pub fn _get_requests_matches(
        &self,
        r1: Request,
        r2: Request,
        fast_fail: bool,
    ) -> (Vec<&str>, Vec<&str>) {
        let mut successes = Vec::new();
        let mut failures = Vec::new();

        for matcher in &self.match_on {
            let success = match matcher.as_ref() {
                "method" => r1.method == r2.method,
                "uri" => r1.url == r2.url,
                "headers" => r1.headers == r2.headers,
                "body" => r1.body == r2.body,
                "scheme" => r1.scheme() == r2.scheme(),
                "host" => r1.host() == r2.host(),
                "port" => r1.port() == r2.port(),
                "path" => false, // TODO!
                _ => false,
            };

            if success {
                successes.push(matcher.as_ref());
            } else {
                failures.push(matcher.as_ref());
            }
        }

        (successes, failures)
    }
}
