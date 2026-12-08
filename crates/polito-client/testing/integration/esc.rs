use polito_client::auth::Credentials;
use polito_client::esc::EuropeanStudentCardStatus;
use polito_client::{ApiError, PolitoClient};

use crate::config;

async fn logged_in(sdk: PolitoClient) -> PolitoClient {
    sdk.auth()
        .login(Credentials::basic("s123456", "password"))
        .await
        .expect("login failed");
    sdk
}

/// The spec has no example: Prism builds one from the schema.
pub async fn sdk_card_maps_spec_schema() {
    let sdk = logged_in(config::sdk()).await;

    let card = sdk.esc().card().await.expect("card");

    assert!(card.can_be_requested);
    let details = card.details.expect("details");
    assert_eq!(details.status, EuropeanStudentCardStatus::Active);
    assert_eq!(details.inactive_status_reason.as_deref(), Some("string"));
    assert_eq!(details.card_number, "string");
    assert_eq!(details.expires_at, "string");
    assert_eq!(details.qr_code, "string");
}

/// 201 with a `null` JSON body.
pub async fn sdk_request() {
    let sdk = logged_in(config::sdk()).await;

    sdk.esc().request().await.expect("request");
}

/// 204 without body.
pub async fn sdk_delete() {
    let sdk = logged_in(config::sdk()).await;

    sdk.esc().delete().await.expect("delete");
}

/// Every endpoint, each yielding one error.
async fn every_endpoint(sdk: &PolitoClient) -> Vec<ApiError> {
    let esc = sdk.esc();
    vec![
        esc.card().await.expect_err("card"),
        esc.request().await.expect_err("request"),
        esc.delete().await.expect_err("delete"),
    ]
}

pub async fn sdk_requires_login() {
    let sdk = config::sdk();

    for err in every_endpoint(&sdk).await {
        assert!(
            matches!(err, ApiError::Unauthorized),
            "unexpected error: {err:?}"
        );
    }
}

pub async fn sdk_bad_request_is_rejected() {
    let sdk = config::sdk_with_prefer_authorized("code=400");

    for err in every_endpoint(&sdk).await {
        assert!(
            matches!(err, ApiError::Rejected { status: 400, .. }),
            "unexpected error: {err:?}"
        );
    }
}

pub async fn sdk_server_error_is_reported() {
    let sdk = config::sdk_with_prefer_authorized("code=500");

    for err in every_endpoint(&sdk).await {
        assert!(
            matches!(err, ApiError::Server { status: 500, .. }),
            "unexpected error: {err:?}"
        );
    }
}

/// `details` is nullable: dynamic payloads exercise both shapes.
pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let esc = sdk.esc();

    for _ in 0..10 {
        esc.card()
            .await
            .expect("dynamic payload did not deserialize");
        esc.request()
            .await
            .expect("dynamic payload did not deserialize");
    }
}
