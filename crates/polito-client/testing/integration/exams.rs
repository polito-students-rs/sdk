use polito_client::auth::Credentials;
use polito_client::exams::{BookExamRequest, Exam, RescheduleExamRequest};
use polito_client::{ApiError, PolitoClient};

use crate::{config, spec};

async fn logged_in(sdk: PolitoClient) -> PolitoClient {
    sdk.auth()
        .login(Credentials::basic("s123456", "password"))
        .await
        .expect("login failed");
    sdk
}

pub async fn sdk_list_maps_spec_examples() {
    let sdk = logged_in(config::sdk()).await;

    let list = sdk.exams().list().await.expect("list");

    let expected: Vec<Exam> = spec::response_example("get", "/exams");
    assert_eq!(list, expected);
}

/// Prism validates the body: `courseShortcode` is required, the rest optional.
pub async fn sdk_book() {
    let sdk = logged_in(config::sdk()).await;
    let exams = sdk.exams();

    exams
        .book(887981, BookExamRequest::new("01NYHOV".to_owned()))
        .await
        .expect("course only");
    exams
        .book(
            887981,
            BookExamRequest {
                question_id: Some(1),
                question_option: Some(0),
                request_reason: Some("reason".to_owned()),
                ..BookExamRequest::new("01NYHOV".to_owned())
            },
        )
        .await
        .expect("every field");
}

pub async fn sdk_cancel() {
    let sdk = logged_in(config::sdk()).await;

    sdk.exams().cancel(888137).await.expect("cancel");
}

/// Prism validates the body: every field is required.
pub async fn sdk_reschedule() {
    let sdk = logged_in(config::sdk()).await;

    sdk.exams()
        .reschedule(
            888137,
            RescheduleExamRequest::new(
                "01UDROV".to_owned(),
                "reason".to_owned(),
                "details".to_owned(),
            ),
        )
        .await
        .expect("reschedule");
}

/// Every endpoint, each yielding one error.
async fn every_endpoint(sdk: &PolitoClient) -> Vec<ApiError> {
    let exams = sdk.exams();
    vec![
        exams.list().await.expect_err("list"),
        exams
            .book(1, BookExamRequest::new("C".to_owned()))
            .await
            .expect_err("book"),
        exams.cancel(1).await.expect_err("cancel"),
        exams
            .reschedule(
                1,
                RescheduleExamRequest::new("C".to_owned(), "r".to_owned(), "d".to_owned()),
            )
            .await
            .expect_err("reschedule"),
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

/// Nullable dates, question and request fields, optional places: dynamic
/// payloads exercise every shape.
pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let exams = sdk.exams();

    for _ in 0..10 {
        exams
            .list()
            .await
            .expect("dynamic payload did not deserialize");
    }
}
