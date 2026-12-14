//! Renders the generator config of every API (`spec/<api>/codegen/rust.yml`) to
//! `target/codegen/<api>.yml`, with the version its crate currently has: the generator
//! rewrites the whole `Cargo.toml`, so each crate keeps its own version.

use crate::api::Api;
use anyhow::{Context, Result, anyhow};
use askama::Template;
use cargo_toml::Manifest;
use fs_utils::copy;
use std::fs;
use std::path::Path;

#[derive(Template)]
enum RustGeneratorTemplate<'a> {
    #[template(path = "auth/codegen/rust.yml")]
    Auth { package_version: &'a str },
    #[template(path = "students/codegen/rust.yml")]
    Students { package_version: &'a str },
    #[template(path = "places/codegen/rust.yml")]
    Places { package_version: &'a str },
}

fn render(api: Api, package_version: &str) -> Result<String> {
    let template = match api {
        Api::Auth => RustGeneratorTemplate::Auth { package_version },
        Api::Students => RustGeneratorTemplate::Students { package_version },
        Api::Places => RustGeneratorTemplate::Places { package_version },
    };
    Ok(template.render()?)
}

fn retrieve_version(api: Api) -> Result<String> {
    let path = api.manifest();
    let manifest = Manifest::from_path(path).with_context(|| format!("cannot read {path}"))?;
    let package: cargo_toml::Package = manifest
        .package
        .ok_or_else(|| anyhow!("{path}: missing `package`"))?;
    Ok(package.version.get()?.to_string())
}

pub fn render_rust_gen_config() -> Result<()> {
    let out_dir = Path::new("target").join("codegen");
    if out_dir.exists() {
        fs::remove_dir_all(&out_dir)?;
    }
    for api in Api::ALL {
        let api_dir = api.codegen_dir();
        fs::create_dir_all(&api_dir)?;
        copy::copy_directory(api.spec_dir().join("codegen").join("shared"), &api_dir)?;
        let version = retrieve_version(api)?;
        let config = out_dir.join(format!("{}.yml", api.name()));
        fs::write(&config, render(api, &version)?)
            .with_context(|| format!("cannot write {}", config.display()))?;
        println!("{} {version} -> {}", api.crate_name(), config.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_api_renders_its_own_crate_and_version() {
        for api in Api::ALL {
            let config = render(api, "1.2.3").expect("template renders");
            for expected in [
                "packageVersion: \"1.2.3\"".to_owned(),
                format!("packageName: \"{}\"", api.crate_name()),
                format!("outputDir: 'crates/{}'", api.crate_name()),
                format!("inputSpec: 'target/codegen/{}/openapi.yaml'", api.name()),
                "templateDir: 'spec/templates'".to_owned(),
                format!("'!include': '{}/shared/common.yml'", api.name()),
            ] {
                assert!(config.contains(&expected), "{api:?}: missing {expected}");
            }
        }
    }
}
