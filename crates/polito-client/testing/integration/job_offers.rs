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

/// An id from the list is accepted by the detail: Prism validates the path
/// parameter as an integer.
pub async fn sdk_get_listed_offers() {
    let sdk = logged_in(config::sdk()).await;
    let job_offers = sdk.job_offers();

    for overview in job_offers.list().await.expect("list") {
        let offer = job_offers.get(overview.id).await.expect("get");
        assert_eq!(offer.title, overview.title);
    }
}

/// Every endpoint, each yielding one error.
async fn every_endpoint(sdk: &PolitoClient) -> Vec<ApiError> {
    let job_offers = sdk.job_offers();
    vec![
        job_offers.list().await.expect_err("list"),
        job_offers.get(1).await.expect_err("get"),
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

/// Nullable contacts, dates: dynamic payloads exercise every shape.
pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let job_offers = sdk.job_offers();

    for _ in 0..10 {
        job_offers.list().await.expect("list");
        job_offers.get(1).await.expect("get");
    }
}
