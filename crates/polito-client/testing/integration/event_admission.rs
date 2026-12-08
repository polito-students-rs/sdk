use polito_client::auth::Credentials;
use polito_client::event_admission::Event;
use polito_client::{ApiError, PolitoClient};

use crate::{config, spec};

async fn logged_in(sdk: PolitoClient) -> PolitoClient {
    sdk.auth()
        .login(Credentials::basic("s123456", "password"))
        .await
        .expect("login failed");
    sdk
}

/// The response has no example: Prism builds one from the property examples.
pub async fn sdk_list_maps_spec_examples() {
    let sdk = logged_in(config::sdk()).await;

    let list = sdk.event_admissions().list().await.expect("list");

    let expected: Event = spec::property_examples("Event");
    assert_eq!(list, vec![expected]);
}

pub async fn sdk_requires_login() {
    let sdk = config::sdk();

    let err = sdk
        .event_admissions()
        .list()
        .await
        .expect_err("list: expected 401");

    assert!(
        matches!(err, ApiError::Unauthorized),
        "unexpected error: {err:?}"
    );
}

pub async fn sdk_bad_request_is_rejected() {
    let sdk = config::sdk_with_prefer_authorized("code=400");

    let err = sdk
        .event_admissions()
        .list()
        .await
        .expect_err("list: expected 400");

    assert!(
        matches!(err, ApiError::Rejected { status: 400, .. }),
        "unexpected error: {err:?}"
    );
}

pub async fn sdk_server_error_is_reported() {
    let sdk = config::sdk_with_prefer_authorized("code=500");

    let err = sdk
        .event_admissions()
        .list()
        .await
        .expect_err("list: expected 500");

    assert!(
        matches!(err, ApiError::Server { status: 500, .. }),
        "unexpected error: {err:?}"
    );
}

/// `place` and `placeName` are nullable, `description` optional: dynamic
/// payloads exercise every shape.
pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let event_admissions = sdk.event_admissions();

    for _ in 0..10 {
        event_admissions
            .list()
            .await
            .expect("dynamic payload did not deserialize");
    }
}
