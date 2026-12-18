//! The document Prism serves, merged from the spec of every API, and the
//! examples read from it.
//!
//! The specs share some schema names (e.g. `Device`) that may diverge upstream:
//! in the merged document each schema is prefixed with its API (`auth.Device`).

use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::helpers::workspace_root;

/// Merged document, relative to the workspace root.
pub const MOCK_SPEC_PATH: &str = "target/prism-mock.json";

const APIS: [&str; 3] = ["auth", "students", "places"];
const SCHEMA_REF: &str = "#/components/schemas/";

pub fn write_mock_spec() -> Result<()> {
    let path = workspace_root()?.join(MOCK_SPEC_PATH);
    let text = serde_json::to_string(document()).context("cannot serialize the mock spec")?;
    std::fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
}

fn document() -> &'static Value {
    static DOCUMENT: OnceLock<Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| merged_specs().unwrap_or_else(|e| panic!("mock spec: {e:#}")))
}

fn merged_specs() -> Result<Value> {
    let root = workspace_root()?;
    let mut paths = Map::new();
    let mut schemas = Map::new();
    let mut security = Value::Null;
    let mut security_schemes = Value::Null;

    for api in APIS {
        let path = root.join(format!("target/codegen/{api}/openapi.yaml"));
        let text = std::fs::read_to_string(&path).with_context(|| {
            format!(
                "cannot read {}: run `cargo xtask apply-overlays` (or `just codegen`)",
                path.display()
            )
        })?;
        let mut spec: Value = serde_norway::from_str(&text)
            .with_context(|| format!("cannot parse {}", path.display()))?;
        prefix_schema_refs(&mut spec, api);

        for (key, item) in object(&mut spec, "/paths")? {
            let previous = paths.insert(key.clone(), item);
            ensure!(previous.is_none(), "{key} is declared by more than one API");
        }
        for (name, schema) in object(&mut spec, "/components/schemas")? {
            schemas.insert(format!("{api}.{name}"), schema);
        }
        // the same for every API: checked, a difference would be lost
        for (pointer, merged) in [
            ("/security", &mut security),
            ("/components/securitySchemes", &mut security_schemes),
        ] {
            let value = spec.pointer(pointer).cloned().unwrap_or_default();
            ensure!(
                merged.is_null() || *merged == value,
                "{pointer} of {api} differs from the other APIs"
            );
            *merged = value;
        }
    }

    Ok(json!({
        "openapi": "3.0.0",
        "info": { "title": "Polito API mock", "version": "0.0.0" },
        "paths": paths,
        "security": security,
        "components": { "schemas": schemas, "securitySchemes": security_schemes },
    }))
}

/// Takes the object at `pointer` out of `spec`.
fn object(spec: &mut Value, pointer: &str) -> Result<Map<String, Value>> {
    match spec.pointer_mut(pointer).map(Value::take) {
        Some(Value::Object(map)) => Ok(map),
        _ => anyhow::bail!("{pointer} is not an object"),
    }
}

/// Covers `$ref`s and discriminator mappings.
fn prefix_schema_refs(value: &mut Value, api: &str) {
    match value {
        Value::String(text) => {
            if let Some(name) = text.strip_prefix(SCHEMA_REF) {
                *text = format!("{SCHEMA_REF}{api}.{name}");
            }
        }
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| prefix_schema_refs(item, api)),
        Value::Object(map) => map
            .values_mut()
            .for_each(|item| prefix_schema_refs(item, api)),
        _ => {}
    }
}

/// Schema `name` of the students API.
fn schema(name: &str) -> &'static Value {
    document()
        .pointer(&format!("/components/schemas/students.{name}"))
        .unwrap_or_else(|| panic!("schema {name} not in the students spec"))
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

/// `example` of the property `property` of schema `name`.
pub fn property_example<T: DeserializeOwned>(name: &str, property: &str) -> T {
    let example = schema(name)
        .pointer(&format!("/properties/{property}/example"))
        .unwrap_or_else(|| panic!("property {name}.{property} has no example"))
        .clone();
    parse(&format!("example of {name}.{property}"), example)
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
