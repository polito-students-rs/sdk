//! `Configuration`s pointing at the mock server.
//!
//! Prism serves the paths at the root, without the `/api` prefix of the
//! production `servers.url`, and accepts any bearer token.

#![allow(dead_code)]

use std::sync::{Arc, OnceLock};

use polito_api_students::apis::configuration::Configuration;
use reqwest::header::{HeaderMap, HeaderValue};

static BASE_URL: OnceLock<String> = OnceLock::new();

pub fn set_base_url(url: &str) {
    BASE_URL.set(url.to_owned()).expect("base url set twice");
}

fn base_url() -> String {
    BASE_URL.get().expect("mock server not started").clone()
}

/// Authenticated configuration. Prism only checks that the header is present.
pub fn authenticated() -> Arc<Configuration> {
    Arc::new(Configuration {
        base_path: base_url(),
        bearer_access_token: Some("mock-token".to_owned()),
        ..Default::default()
    })
}

/// Configuration without a token, so protected routes answer 401.
pub fn unauthenticated() -> Arc<Configuration> {
    Arc::new(Configuration {
        base_path: base_url(),
        ..Default::default()
    })
}

/// Authenticated configuration that sends `Prefer: <prefer>` on every request,
/// e.g. `code=500` (only codes declared in the spec) or `dynamic=true`.
pub fn with_prefer(prefer: &str) -> Arc<Configuration> {
    let mut headers = HeaderMap::new();
    headers.insert(
        "Prefer",
        HeaderValue::from_str(prefer).expect("valid header value"),
    );
    let http = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("reqwest client");

    Arc::new(Configuration {
        base_path: base_url(),
        bearer_access_token: Some("mock-token".to_owned()),
        client: reqwest_middleware::ClientBuilder::new(http).build(),
        ..Default::default()
    })
}

/// SDK client pointing at the mock server, not logged in.
pub fn sdk() -> polito_client::PolitoClient {
    sdk_builder().build().expect("sdk client")
}

/// SDK builder pointing at the mock server, to customise before `build`.
pub fn sdk_builder() -> polito_client::PolitoClientBuilder {
    polito_client::PolitoClient::builder().base_path(base_url())
}

/// Raw JSON `POST`, bypassing the generated types, e.g. to send bodies they
/// cannot express. Returns the status only.
pub async fn post_json(path: &str, body: String) -> reqwest::StatusCode {
    reqwest::Client::new()
        .post(format!("{}{path}", base_url()))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body)
        .send()
        .await
        .expect("request failed")
        .status()
}

/// SDK client that sends `Prefer: <prefer>` on every request.
pub fn sdk_with_prefer(prefer: &str) -> polito_client::PolitoClient {
    sdk_with_headers(prefer_headers(prefer))
}

/// SDK client that sends `Prefer: <prefer>` and a mock bearer token on every
/// request, without logging in: with `Prefer: code=...` the login itself
/// would fail. Protected routes then answer the preferred code instead of
/// 401.
pub fn sdk_with_prefer_authorized(prefer: &str) -> polito_client::PolitoClient {
    let mut headers = prefer_headers(prefer);
    headers.insert(
        reqwest::header::AUTHORIZATION,
        HeaderValue::from_static("Bearer mock-token"),
    );
    sdk_with_headers(headers)
}

fn prefer_headers(prefer: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        "Prefer",
        HeaderValue::from_str(prefer).expect("valid header value"),
    );
    headers
}

fn sdk_with_headers(headers: HeaderMap) -> polito_client::PolitoClient {
    let http = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("reqwest client");

    polito_client::PolitoClient::builder()
        .base_path(base_url())
        .http_client(http)
        .build()
        .expect("sdk client")
}
