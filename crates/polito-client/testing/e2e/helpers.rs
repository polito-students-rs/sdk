use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::setup::Setup;

pub fn load_dotenv() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("testing/e2e/.env.test");
    if path.exists() {
        dotenvy::from_path(&path).with_context(|| format!("cannot load {}", path.display()))?;
    }
    Ok(())
}

/// Raw `GET {base_url}{path}` with the session token, bypassing the
/// generated models: to inspect a payload they reject.
#[allow(dead_code)]
pub async fn get_json(setup: &Setup, path: &str) -> Result<Value> {
    let session = setup.client.session().context("not logged in")?;
    let response = reqwest::Client::new()
        .get(format!("{}{path}", setup.base_url))
        .bearer_auth(session.token())
        .send()
        .await
        .with_context(|| format!("GET {path}"))?
        .error_for_status()
        .with_context(|| format!("GET {path}"))?;
    response
        .json()
        .await
        .with_context(|| format!("GET {path}: not JSON"))
}

/// Fields of a JSON object that break its spec schema, by name only (values
/// may be personal).
#[allow(dead_code)]
#[derive(Default)]
pub struct FieldReport {
    objects: usize,
    /// required field -> objects where it is missing
    missing: BTreeMap<&'static str, usize>,
    /// non-nullable field -> objects where it is null
    null: BTreeMap<&'static str, usize>,
    /// field not in the spec -> objects that have it
    unknown: BTreeMap<String, usize>,
}

#[allow(dead_code)]
impl FieldReport {
    /// - `required`: required fields
    /// - `nullable`: fields that may be null
    /// - `optional`: other fields declared by the spec
    pub fn check(
        &mut self,
        object: &Value,
        required: &[&'static str],
        nullable: &[&'static str],
        optional: &[&'static str],
    ) {
        let Some(map) = object.as_object() else {
            return;
        };
        self.objects += 1;
        for &field in required {
            match map.get(field) {
                None => *self.missing.entry(field).or_default() += 1,
                Some(Value::Null) if !nullable.contains(&field) => {
                    *self.null.entry(field).or_default() += 1
                }
                Some(_) => {}
            }
        }
        for &field in optional {
            if matches!(map.get(field), Some(Value::Null)) && !nullable.contains(&field) {
                *self.null.entry(field).or_default() += 1;
            }
        }
        for key in map.keys() {
            let key = key.as_str();
            if !required.contains(&key) && !optional.contains(&key) {
                *self.unknown.entry(key.to_owned()).or_default() += 1;
            }
        }
    }

    /// Prints the report under `name`. Unknown fields are only listed:
    /// serde ignores them.
    pub fn finish(&self, name: &str) -> Result<()> {
        let n = self.objects;
        eprintln!("    {name}: {n} objects");
        for (field, count) in &self.unknown {
            eprintln!("      not in spec: `{field}` in {count}/{n}");
        }
        for (field, count) in &self.missing {
            eprintln!("      MISSING: `{field}` in {count}/{n}");
        }
        for (field, count) in &self.null {
            eprintln!("      NULL (not nullable): `{field}` in {count}/{n}");
        }
        ensure!(
            self.missing.is_empty() && self.null.is_empty(),
            "{name}: payload does not match the spec, see the fields above"
        );
        Ok(())
    }
}
