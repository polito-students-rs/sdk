use chrono::{DateTime, Utc};
use polito_api::apis::{
    Error,
    announcements_api::{AnnouncementsApi, AnnouncementsApiClient},
};
use polito_client::announcements::AnnouncementScope;
use polito_client::auth::Credentials;
use polito_client::{ApiError, PolitoClient};

use crate::config;

pub async fn returns_spec_examples() {
    let api = AnnouncementsApiClient::new(config::authenticated());

    let res = api
        .announcements_get_announcements(None)
        .await
        .expect("request failed");

    // static examples from the spec: deterministic
    assert_eq!(res.data.len(), 2);
    assert_eq!(res.data[0].id, "abc-123");
    assert!(!res.data[0].seen);
}

pub async fn missing_token_is_unauthorized() {
    let api = AnnouncementsApiClient::new(config::unauthenticated());

    let err = api
        .announcements_get_announcements(None)
        .await
        .expect_err("expected 401");

    match err {
        Error::ResponseError(r) => assert_eq!(r.status, 401),
        other => panic!("unexpected error: {other}"),
    }
}

pub async fn server_error_is_reported() {
    let api = AnnouncementsApiClient::new(config::with_prefer("code=500"));

    let err = api
        .announcements_get_announcements(None)
        .await
        .expect_err("expected 500");

    match err {
        Error::ResponseError(r) => assert_eq!(r.status, 500),
        other => panic!("unexpected error: {other}"),
    }
}

pub async fn random_payloads_deserialize() {
    let api = AnnouncementsApiClient::new(config::with_prefer("dynamic=true"));

    // checks that models accept every valid shape
    for _ in 0..10 {
        api.announcements_get_announcements(None)
            .await
            .expect("dynamic payload did not deserialize");
    }
}

// SDK wrapper: `PolitoClient::announcements`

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

pub async fn sdk_list_maps_spec_examples() {
    let sdk = logged_in(config::sdk()).await;

    let list = sdk.announcements().list().await.expect("list");

    assert_eq!(list.len(), 2);
    let first = &list[0];
    assert_eq!(first.id, "abc-123");
    assert_eq!(first.title, "Welcome to the app");
    assert_eq!(first.contents, "Here is a quick guide to get started.");
    assert_eq!(
        first.description.as_deref(),
        Some("Onboarding announcement")
    );
    assert_eq!(first.scope, AnnouncementScope::Onboarding);
    assert!(!first.seen);
    assert_eq!(first.date, utc("2026-01-01T12:00:00Z"));
    assert_eq!(first.cover, None);

    let second = &list[1];
    assert_eq!(second.id, "def-456");
    assert_eq!(second.description, None);
    assert_eq!(second.scope, AnnouncementScope::AppInfo);
    assert!(second.seen);
    assert_eq!(second.date, utc("2026-02-15T09:30:00Z"));
}

/// Prism validates the `new` query parameter: the request must match the spec.
pub async fn sdk_list_new_is_accepted() {
    let sdk = logged_in(config::sdk()).await;

    let list = sdk.announcements().list_new().await.expect("list new");

    assert!(!list.is_empty());
}

pub async fn sdk_mark_as_read() {
    let sdk = logged_in(config::sdk()).await;
    let announcements = sdk.announcements();
    let list = announcements.list().await.expect("list");

    for announcement in &list {
        announcements
            .mark_as_read(&announcement.id)
            .await
            .expect("mark as read");
    }
}

/// The id is a path segment: reserved characters must be encoded, not change
/// the route.
pub async fn sdk_mark_as_read_id_is_encoded() {
    let sdk = logged_in(config::sdk()).await;

    sdk.announcements()
        .mark_as_read("a/b c?d")
        .await
        .expect("mark as read");
}

pub async fn sdk_requires_login() {
    let sdk = config::sdk();
    let announcements = sdk.announcements();

    let list = announcements.list().await.expect_err("list: expected 401");
    let new = announcements
        .list_new()
        .await
        .expect_err("list new: expected 401");
    let read = announcements
        .mark_as_read("abc-123")
        .await
        .expect_err("mark as read: expected 401");

    for err in [list, new, read] {
        assert!(
            matches!(err, ApiError::Unauthorized),
            "unexpected error: {err:?}"
        );
    }
}

pub async fn sdk_bad_request_is_rejected() {
    let sdk = config::sdk_with_prefer_authorized("code=400");
    let announcements = sdk.announcements();

    let list = announcements.list().await.expect_err("list: expected 400");
    let read = announcements
        .mark_as_read("abc-123")
        .await
        .expect_err("mark as read: expected 400");

    for err in [list, read] {
        assert!(
            matches!(err, ApiError::Rejected { status: 400, .. }),
            "unexpected error: {err:?}"
        );
    }
}

pub async fn sdk_server_error_is_reported() {
    let sdk = config::sdk_with_prefer_authorized("code=500");
    let announcements = sdk.announcements();

    let list = announcements.list().await.expect_err("list: expected 500");
    let read = announcements
        .mark_as_read("abc-123")
        .await
        .expect_err("mark as read: expected 500");

    for err in [list, read] {
        assert!(
            matches!(err, ApiError::Server { status: 500, .. }),
            "unexpected error: {err:?}"
        );
    }
}

pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let announcements = sdk.announcements();

    for _ in 0..10 {
        announcements
            .list()
            .await
            .expect("dynamic payload did not deserialize");
        announcements
            .list_new()
            .await
            .expect("dynamic payload did not deserialize");
    }
}
