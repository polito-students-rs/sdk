use polito_client::auth::Credentials;
use polito_client::people::{Person, PersonOverview};
use polito_client::{ApiError, PolitoClient};

use crate::{config, spec};

async fn logged_in(sdk: PolitoClient) -> PolitoClient {
    sdk.auth()
        .login(Credentials::basic("s123456", "password"))
        .await
        .expect("login failed");
    sdk
}

pub async fn sdk_search_maps_spec_examples() {
    let sdk = logged_in(config::sdk()).await;
    let list = sdk.people().search("Corno").await.expect("search");
    let expected: PersonOverview = spec::property_examples("PersonOverview");
    assert_eq!(list, vec![expected]);
}

pub async fn sdk_get_maps_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let expected: Person = spec::schema_example("Person");
    let person = sdk.people().get(expected.id).await.expect("get");
    assert_eq!(person, expected);
}

pub async fn sdk_get_searched_people() {
    let sdk = logged_in(config::sdk()).await;
    let people = sdk.people();
    for overview in people.search("Corno").await.expect("search") {
        let person = people.get(overview.id).await.expect("get");
        assert_eq!(person.first_name, overview.first_name);
        assert_eq!(person.last_name, overview.last_name);
    }
}

pub async fn sdk_teacher_ids_are_accepted() {
    let sdk = logged_in(config::sdk()).await;
    let people = sdk.people();

    let lectures = sdk
        .lectures()
        .list(None, None, &[])
        .await
        .expect("lectures");
    let statistics = sdk
        .offering()
        .course_statistics("01NYHOV", None, None)
        .await
        .expect("statistics");
    let ids = lectures
        .iter()
        .map(|lecture| lecture.teacher_id)
        .chain(statistics.teachers.iter().map(|teacher| teacher.id));
    for id in ids {
        people.get(id).await.expect("get");
    }
}

pub async fn sdk_picture_returns_bytes() {
    let sdk = logged_in(config::sdk()).await;
    let bytes = sdk.people().picture(1).await.expect("picture");
    assert!(!bytes.is_empty());
}

pub async fn sdk_missing_picture_is_not_found() {
    let sdk = config::sdk_with_prefer_authorized("code=404");
    let err = sdk.people().picture(1).await.expect_err("expected 404");
    assert!(
        matches!(err, ApiError::NotFound),
        "unexpected error: {err:?}"
    );
}

/// Every endpoint, each yielding one error.
async fn every_endpoint(sdk: &PolitoClient) -> Vec<ApiError> {
    let people = sdk.people();
    vec![
        people.search("Corno").await.expect_err("search"),
        people.get(1).await.expect_err("get"),
        people.picture(1).await.expect_err("picture"),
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
    let people = sdk.people();

    for _ in 0..10 {
        people.search("Corno").await.expect("search");
        people.get(1).await.expect("get");
    }
}
