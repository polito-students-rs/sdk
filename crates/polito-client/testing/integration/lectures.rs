use chrono::{DateTime, NaiveDate, Utc};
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

fn date(ymd: &str) -> NaiveDate {
    NaiveDate::parse_from_str(ymd, "%Y-%m-%d").expect("valid date")
}

pub async fn sdk_list_maps_spec_examples() {
    let sdk = logged_in(config::sdk()).await;

    let list = sdk.lectures().list(None, None, &[]).await.expect("list");

    assert_eq!(list.len(), 40);
    let first = &list[0];
    assert_eq!(first.id, 12131312);
    assert_eq!(first.starts_at, utc("2021-09-28T14:30:00Z"));
    assert_eq!(first.ends_at, utc("2021-09-28T17:30:00Z"));
    assert_eq!(first.r#type, "Lezione");
    assert_eq!(first.description, None);
    assert_eq!(first.course_id, 252258);
    assert_eq!(first.course_name, "Human Computer Interaction");
    assert_eq!(first.teacher_id, 1847);
    assert_eq!(first.place.building_id, "TO_CIT22");
    assert_eq!(first.place.floor_id, "XPTE");
    assert_eq!(first.place.room_id, "036");
    assert_eq!(first.place.site_id, "TO_CIT");
    assert_eq!(first.place.name, "Aula 1P");
    assert_eq!(first.virtual_classrooms.len(), 1);
    assert_eq!(first.virtual_classrooms[0].id, 149336);
    assert_eq!(
        first.virtual_classrooms[0].title,
        "CYB / lecture 28.09.2021 (TLS, slides 1-40)"
    );

    let practice = &list[3];
    assert_eq!(practice.id, 12131315);
    assert_eq!(practice.r#type, "Esercitazione aula");
    assert_eq!(
        practice.description.as_deref(),
        Some("Demos about TLS and SSH. Introduction to the laboratory.")
    );
    assert!(practice.virtual_classrooms.is_empty());
}

/// Prism validates the query: dates as `format: date`, course ids as
/// integers (overlay), one `courseIds[]` per id.
pub async fn sdk_filters_are_accepted() {
    let sdk = logged_in(config::sdk()).await;
    let lectures = sdk.lectures();

    lectures
        .list(Some(date("2021-09-27")), Some(date("2021-10-10")), &[])
        .await
        .expect("date range");
    lectures
        .list(None, None, &[252258])
        .await
        .expect("one course");
    lectures
        .list(
            Some(date("2021-09-27")),
            Some(date("2021-10-10")),
            &[252258, 262147],
        )
        .await
        .expect("every filter");
}

pub async fn sdk_requires_login() {
    let sdk = config::sdk();

    let err = sdk
        .lectures()
        .list(None, None, &[])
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
        .lectures()
        .list(None, None, &[])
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
        .lectures()
        .list(None, None, &[])
        .await
        .expect_err("list: expected 500");

    assert!(
        matches!(err, ApiError::Server { status: 500, .. }),
        "unexpected error: {err:?}"
    );
}

/// Nullable description, empty or full virtual classrooms: dynamic payloads
/// exercise every shape.
pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let lectures = sdk.lectures();

    for _ in 0..10 {
        lectures
            .list(None, None, &[])
            .await
            .expect("dynamic payload did not deserialize");
    }
}
