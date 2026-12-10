use chrono::NaiveDate;
use polito_client::auth::Credentials;
use polito_client::bookings::{BookingSlot, BookingTopic};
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

pub async fn sdk_topics_map_spec_examples() {
    let sdk = logged_in(config::sdk()).await;

    let topics = sdk.bookings().topics().await.expect("topics");

    let expected: BookingTopic = spec::schema_example("BookingTopic");
    assert_eq!(topics, vec![expected]);
}

pub async fn sdk_slots_map_spec_examples() {
    let sdk = logged_in(config::sdk()).await;

    let slots = sdk
        .bookings()
        .slots("DID_ING_VC_EN", None, None)
        .await
        .expect("slots");

    let expected: BookingSlot = spec::schema_example("BookingSlot");
    assert_eq!(slots, vec![expected]);
}

/// Prism validates the query: dates must be sent as `format: date`.
pub async fn sdk_slots_date_range_is_accepted() {
    let sdk = logged_in(config::sdk()).await;

    let slots = sdk
        .bookings()
        .slots(
            "DID_ING_VC_EN",
            Some(date("2021-10-04")),
            Some(date("2021-10-10")),
        )
        .await
        .expect("slots");

    assert!(!slots.is_empty());
}

/// The topic id is a path segment: reserved characters must be encoded, not
/// change the route.
pub async fn sdk_topic_id_is_encoded() {
    let sdk = logged_in(config::sdk()).await;
    let bookings = sdk.bookings();

    bookings.slots("a/b c?d", None, None).await.expect("slots");
    bookings.seats("a/b c?d", 1).await.expect("seats");
}

/// Prism validates the body: `slotId` is required, `seatId` optional.
pub async fn sdk_create() {
    let sdk = logged_in(config::sdk()).await;
    let bookings = sdk.bookings();

    bookings.create(103051, None).await.expect("without seat");
    bookings
        .create(103051, Some(20018))
        .await
        .expect("with seat");
}

pub async fn sdk_delete() {
    let sdk = logged_in(config::sdk()).await;

    sdk.bookings().delete(258674).await.expect("delete");
}

pub async fn sdk_set_location_checked() {
    let sdk = logged_in(config::sdk()).await;
    let bookings = sdk.bookings();

    bookings
        .set_location_checked(258674, true)
        .await
        .expect("checked");
    bookings
        .set_location_checked(258674, false)
        .await
        .expect("unchecked");
}

/// Every endpoint, each yielding one error.
async fn every_endpoint(sdk: &PolitoClient) -> Vec<ApiError> {
    let bookings = sdk.bookings();
    vec![
        bookings.topics().await.expect_err("topics"),
        bookings.slots("T", None, None).await.expect_err("slots"),
        bookings.seats("T", 1).await.expect_err("seats"),
        bookings.list().await.expect_err("list"),
        bookings.create(1, None).await.expect_err("create"),
        bookings.delete(1).await.expect_err("delete"),
        bookings
            .set_location_checked(1, true)
            .await
            .expect_err("set location checked"),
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

pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let bookings = sdk.bookings();

    for _ in 0..10 {
        bookings.topics().await.expect("topics");
        bookings.slots("T", None, None).await.expect("slots");
        bookings.seats("T", 1).await.expect("seats");
        bookings.list().await.expect("list");
    }
}
