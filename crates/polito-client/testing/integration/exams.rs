use chrono::{DateTime, Utc};
use polito_client::auth::Credentials;
use polito_client::exams::{BookExamRequest, ExamStatus, RescheduleExamRequest};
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

pub async fn sdk_list_maps_spec_examples() {
    let sdk = logged_in(config::sdk()).await;

    let list = sdk.exams().list().await.expect("list");

    assert_eq!(list.len(), 2);
    let booked = &list[0];
    assert_eq!(booked.id, 888137);
    assert_eq!(booked.course_id, Some(262147.0));
    assert_eq!(booked.course_shortcode, "01UDROV");
    assert_eq!(booked.course_name, "Cybersecurity (AA-ZZ)");
    assert_eq!(booked.teacher_id, 1847);
    assert_eq!(booked.r#type, "Scritto");
    assert_eq!(booked.status, ExamStatus::Booked);
    assert_eq!(booked.booking_starts_at, None);
    assert_eq!(booked.booking_ends_at, utc("2022-08-23T14:00:00Z"));
    assert_eq!(
        booked.exam_starts_at,
        Some(utc("2022-08-29T08:00:00Z").into())
    );
    assert_eq!(
        booked.exam_ends_at,
        Some(utc("2022-08-29T10:00:00Z").into())
    );
    assert_eq!(booked.booked_count, 12);
    assert_eq!(booked.available_count, 8);
    assert_eq!(booked.module_number, 1);
    assert_eq!(booked.notes, None);
    assert_eq!(booked.places.as_deref(), Some(&[][..]));
    assert!(!booked.is_reschedulable);
    assert_eq!(booked.question, None);
    assert_eq!(
        booked.feedback.as_deref(),
        Some("Esiste già una prenotazione per l'esame in questione")
    );
    assert_eq!(booked.request_reason, None);
    assert_eq!(booked.request_details, None);

    let available = &list[1];
    assert_eq!(available.id, 887981);
    assert_eq!(available.course_shortcode, "01NYHOV");
    assert_eq!(available.status, ExamStatus::Available);
    assert_eq!(available.booked_count, 42);
    assert_eq!(available.available_count, 108);
    assert_eq!(available.feedback, None);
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
