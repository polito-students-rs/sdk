use polito_client::auth::Credentials;
use polito_client::news::{NewsItem, NewsItemOverview};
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
    let list = sdk.news().list().await.expect("list");
    let expected: NewsItemOverview = spec::property_examples("NewsItemOverview");
    assert_eq!(list, vec![expected]);
}

pub async fn sdk_get_maps_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let expected: NewsItem = spec::schema_example("NewsItem");
    let item = sdk.news().get(expected.id).await.expect("get");
    assert_eq!(item, expected);
}

pub async fn sdk_get_listed_news() {
    let sdk = logged_in(config::sdk()).await;
    let news = sdk.news();
    for overview in news.list().await.expect("list") {
        let item = news.get(overview.id).await.expect("get");
        assert_eq!(item.title, overview.title);
    }
}

/// Every endpoint, each yielding one error.
async fn every_endpoint(sdk: &PolitoClient) -> Vec<ApiError> {
    let news = sdk.news();
    vec![
        news.list().await.expect_err("list"),
        news.get(1).await.expect_err("get"),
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

/// Nullable event times and attachment size, extra type enum: dynamic
/// payloads exercise every shape.
pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let news = sdk.news();

    for _ in 0..10 {
        news.list().await.expect("list");
        news.get(1).await.expect("get");
    }
}
