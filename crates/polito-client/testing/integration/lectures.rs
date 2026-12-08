use chrono::NaiveDate;
use polito_client::auth::Credentials;
use polito_client::lectures::Lecture;
use polito_client::{ApiError, PolitoClient};

use crate::{config, spec};

async fn logged_in(sdk: PolitoClient) -> PolitoClient {
    sdk.auth()
        .login(Credentials::basic("s123456", "password"))
        .await
        .expect("login failed");
    sdk
}

fn date(ymd: &str) -> NaiveDate {
    NaiveDate::parse_from_str(ymd, "%Y-%m-%d").expect("valid date")
}

pub async fn sdk_list_maps_spec_examples() {
    let sdk = logged_in(config::sdk()).await;

    let list = sdk.lectures().list(None, None, &[]).await.expect("list");

    let expected: Vec<Lecture> = spec::response_example("get", "/lectures");
    assert_eq!(list, expected);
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
