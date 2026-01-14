use std::collections::HashMap;
use std::fs;

use yaml_rust2::{yaml::Hash as YamlHash, Yaml, YamlLoader};

use crate::types::{RecordEntry, Request, Response};

pub fn load_cassette(path: &str) -> Result<Vec<RecordEntry>, String> {
    let contents = fs::read_to_string(path).map_err(|err| err.to_string())?;
    let docs = YamlLoader::load_from_str(&contents).map_err(|err| err.to_string())?;
    let root = docs
        .get(0)
        .ok_or_else(|| "YAML document is empty".to_string())?;
    let interactions = root["interactions"]
        .as_vec()
        .ok_or_else(|| "Missing interactions list".to_string())?;

    let mut entries = Vec::with_capacity(interactions.len());
    for interaction in interactions {
        let request_yaml = &interaction["request"];
        let response_yaml = &interaction["response"];
        let request = parse_request(request_yaml)?;
        let response = parse_response(response_yaml)?;
        entries.push(RecordEntry::from_parts(request, response));
    }

    Ok(entries)
}

fn parse_request(yaml: &Yaml) -> Result<Request, String> {
    let method = yaml_string(yaml, "method")?;
    let url = yaml_string(yaml, "uri")?;
    let body = yaml_body(yaml.get("body"))?;
    let headers_yaml = yaml.get("headers").ok_or_else(|| "Missing headers".to_string())?;
    let headers = parse_headers_string(headers_yaml)?;
    Ok(Request::from_parts(method, url, body, headers))
}

fn parse_response(yaml: &Yaml) -> Result<Response, String> {
    let body_yaml = yaml.get("body").ok_or_else(|| "Missing response body".to_string())?;
    let body = yaml_body(Some(body_yaml))?.into_bytes();
    let headers_yaml = yaml
        .get("headers")
        .ok_or_else(|| "Missing response headers".to_string())?;
    let headers = parse_headers_vec(headers_yaml)?;
    let status_yaml = yaml
        .get("status")
        .ok_or_else(|| "Missing response status".to_string())?;
    let status = yaml_u16(status_yaml, "code")?;
    Ok(Response::from_parts(body, headers, status))
}

fn yaml_body(node: Option<&Yaml>) -> Result<String, String> {
    match node {
        None | Some(Yaml::Null) => Ok(String::new()),
        Some(Yaml::String(value)) => Ok(value.clone()),
        Some(Yaml::Hash(map)) => {
            if let Some(value) = map.get(&Yaml::String("string".to_string())) {
                value
                    .as_str()
                    .map(str::to_string)
                    .ok_or_else(|| "Body string is not a string".to_string())
            } else {
                Ok(String::new())
            }
        }
        Some(_) => Err("Unsupported body type".to_string()),
    }
}

fn yaml_string(yaml: &Yaml, key: &str) -> Result<String, String> {
    yaml.get(key)
        .and_then(Yaml::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("Missing or invalid string for key: {key}"))
}

fn yaml_u16(yaml: &Yaml, key: &str) -> Result<u16, String> {
    yaml.get(key)
        .and_then(Yaml::as_i64)
        .and_then(|value| u16::try_from(value).ok())
        .ok_or_else(|| format!("Missing or invalid u16 for key: {key}"))
}

fn parse_headers_string(yaml: &Yaml) -> Result<HashMap<String, String>, String> {
    let map = yaml.as_hash().ok_or_else(|| "Headers must be a map".to_string())?;
    let mut headers = HashMap::with_capacity(map.len());
    for (key, value) in map.iter() {
        let key = key
            .as_str()
            .ok_or_else(|| "Header name must be a string".to_string())?
            .to_string();
        let values = yaml_string_list(value)?;
        headers.insert(key, values.join(", "));
    }
    Ok(headers)
}

fn parse_headers_vec(yaml: &Yaml) -> Result<HashMap<String, Vec<String>>, String> {
    let map = yaml.as_hash().ok_or_else(|| "Headers must be a map".to_string())?;
    let mut headers = HashMap::with_capacity(map.len());
    for (key, value) in map.iter() {
        let key = key
            .as_str()
            .ok_or_else(|| "Header name must be a string".to_string())?
            .to_string();
        let values = yaml_string_list(value)?;
        headers.insert(key, values);
    }
    Ok(headers)
}

fn yaml_string_list(yaml: &Yaml) -> Result<Vec<String>, String> {
    match yaml {
        Yaml::Array(items) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| "Header values must be strings".to_string())
            })
            .collect(),
        Yaml::String(value) => Ok(vec![value.clone()]),
        _ => Err("Header values must be a list or string".to_string()),
    }
}

trait YamlGet {
    fn get(&self, key: &str) -> Option<&Yaml>;
}

impl YamlGet for Yaml {
    fn get(&self, key: &str) -> Option<&Yaml> {
        match self {
            Yaml::Hash(map) => map.get(&Yaml::String(key.to_string())),
            _ => None,
        }
    }
}

impl YamlGet for YamlHash {
    fn get(&self, key: &str) -> Option<&Yaml> {
        self.get(&Yaml::String(key.to_string()))
    }
}
