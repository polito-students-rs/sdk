//! The upstream APIs, each with its own spec (`spec/<api>`) and generated crate
//! (`crates/polito-api-<api>`).

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Api {
    Auth,
    Students,
    Places,
}

impl Api {
    pub const ALL: [Api; 3] = [Api::Auth, Api::Students, Api::Places];

    /// Name of the folder under `spec/` and suffix of the crate.
    pub fn name(self) -> &'static str {
        match self {
            Api::Auth => "auth",
            Api::Students => "students",
            Api::Places => "places",
        }
    }

    pub fn crate_name(self) -> &'static str {
        match self {
            Api::Auth => "polito-api-auth",
            Api::Students => "polito-api-students",
            Api::Places => "polito-api-places",
        }
    }

    pub fn manifest(self) -> &'static str {
        match self {
            Api::Auth => "crates/polito-api-auth/Cargo.toml",
            Api::Students => "crates/polito-api-students/Cargo.toml",
            Api::Places => "crates/polito-api-places/Cargo.toml",
        }
    }

    /// `spec/<api>`: upstream document, overlays and generator config.
    pub fn spec_dir(self) -> PathBuf {
        Path::new("spec").join(self.name())
    }

    /// `target/codegen/<api>`: patched document and shared generator settings.
    pub fn codegen_dir(self) -> PathBuf {
        Path::new("target").join("codegen").join(self.name())
    }
}
