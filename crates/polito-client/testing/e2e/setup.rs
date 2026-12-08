//! What every e2e test receives.

use std::fmt;
use std::error;
use std::env;

use anyhow::Result;
use polito_client::PolitoClient;

/// Inputs of a test, built once by `main` after login.
#[derive(Clone)]
pub struct Setup {
    pub client: PolitoClient,
    pub base_url: String,
}

impl Setup {
    /// Environment variable a test cannot run without. When it is missing the
    /// runner reports the test as ignored, not failed.
    pub fn require(&self, name: &'static str) -> Result<String> {
        env::var(name).map_err(|_| MissingEnv(name).into())
    }
}

/// A required environment variable is not set: the test is skipped.
#[derive(Debug)]
pub struct MissingEnv(pub &'static str);

impl fmt::Display for MissingEnv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "set {} in .env.test to run this test", self.0)
    }
}

impl error::Error for MissingEnv {}
