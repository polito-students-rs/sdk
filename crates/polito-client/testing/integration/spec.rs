//! Examples read from the spec Prism serves (`target/codegen/openapi.yaml`).

use std::sync::OnceLock;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::helpers::workspace_root;

pub const SPEC_PATH: &str = "target/codegen/openapi.yaml";

fn document() -> &'static Value {
    static DOCUMENT: OnceLock<Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| {
        let path = workspace_root().expect("workspace root").join(SPEC_PATH);
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        serde_norway::from_str(&text)
            .unwrap_or_else(|e| panic!("cannot parse {}: {e}", path.display()))
    })
}

fn schema(name: &str) -> &'static Value {
    document()
        .pointer(&format!("/components/schemas/{name}"))
        .unwrap_or_else(|| panic!("schema {name} not in the spec"))
}

fn parse<T: DeserializeOwned>(what: &str, value: Value) -> T {
    serde_json::from_value(value).unwrap_or_else(|e| panic!("{what} does not deserialize: {e}"))
}

pub fn schema_example<T: DeserializeOwned>(name: &str) -> T {
    let example = schema(name)
        .get("example")
        .unwrap_or_else(|| panic!("schema {name} has no example"))
        .clone();
    parse(&format!("example of {name}"), example)
}

pub fn property_examples<T: DeserializeOwned>(name: &str) -> T {
    let properties = schema(name)
        .get("properties")
        .and_then(Value::as_object)
        .unwrap_or_else(|| panic!("schema {name} has no properties"));
    let object: Map<String, Value> = properties
        .iter()
        .map(|(key, property)| {
            let example = property
                .get("example")
                .unwrap_or_else(|| panic!("property {name}.{key} has no example"));
            (key.clone(), example.clone())
        })
        .collect();
    parse(
        &format!("property examples of {name}"),
        Value::Object(object),
    )
}

/// `data` of the media type `example` of the lowest 2xx response of
/// `method path` (`path` as templated in the spec, e.g. `/news/{newsItemId}`).
pub fn response_example<T: DeserializeOwned>(method: &str, path: &str) -> T {
    let responses = document()
        .get("paths")
        .and_then(|paths| paths.get(path))
        .and_then(|item| item.get(method))
        .and_then(|operation| operation.get("responses"))
        .and_then(Value::as_object)
        .unwrap_or_else(|| panic!("{method} {path} not in the spec"));
    let data = responses
        .iter()
        .filter(|(code, _)| code.starts_with('2'))
        .min_by_key(|(code, _)| code.as_str())
        .and_then(|(_, response)| response.pointer("/content/application~1json/example/data"))
        .unwrap_or_else(|| panic!("{method} {path}: no response example"))
        .clone();
    parse(&format!("example of {method} {path}"), data)
}
