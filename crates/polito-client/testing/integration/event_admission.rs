use chrono::{DateTime, Utc};
use polito_client::auth::Credentials;
use polito_client::{ApiError, PolitoClient};

use crate::config;

async fn logged_in(sdk: PolitoClient) -> PolitoClient {
    sdk.auth()
        .login(Credentials::basic("s123456", "password"))
        .await
        .expect("login failed");
    sdk
}

fn utc(rfc3339: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(rfc3339)
        .expect("valid date")
        .with_timezone(&Utc)
}

/// The response has no example: Prism builds one from the property examples.
pub async fn sdk_list_maps_spec_examples() {
    let sdk = logged_in(config::sdk()).await;

    let list = sdk.event_admissions().list().await.expect("list");

    assert_eq!(list.len(), 1);
    let event = &list[0];
    assert_eq!(event.id, "graduation-2026-01");
    assert_eq!(event.context_name, "Lauree");
    assert_eq!(event.context_id, "LAUREE");
    assert_eq!(event.title, "Cerimonia di proclamazione");
    assert_eq!(event.event_starts_at, utc("2026-07-20T09:00:00Z"));
    assert_eq!(event.event_ends_at, utc("2026-07-20T12:00:00Z"));
    assert_eq!(
        event.access_info,
        "La invitiamo a presentarsi mezz’ora prima dell’orario previsto"
    );
    assert_eq!(
        event.description.as_deref(),
        Some("Cerimonia di proclamazione e consegna dei diplomi")
    );
    assert_eq!(event.place.as_deref(), Some("TO_CEN03_XPTE_000"));
    assert_eq!(event.place_name.as_deref(), Some("Aula Magna"));
    assert_eq!(event.total_admissions, 15);
    assert_eq!(event.remaining_admissions, 8);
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
