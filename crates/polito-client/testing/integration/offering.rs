use polito_client::auth::Credentials;
use polito_client::offering::{OfferingClass, OfferingResponse};
use polito_client::{ApiError, PolitoClient};

use crate::{config, spec};

async fn logged_in(sdk: PolitoClient) -> PolitoClient {
    sdk.auth()
        .login(Credentials::basic("s123456", "password"))
        .await
        .expect("login failed");
    sdk
}

/// The response has no example: Prism uses the `OfferingClass` one for both
/// levels.
pub async fn sdk_get_maps_spec_examples() {
    let sdk = logged_in(config::sdk()).await;
    let offering = sdk.offering().get().await.expect("get");
    let class: OfferingClass = spec::schema_example("OfferingClass");
    let expected = OfferingResponse {
        bachelor: Some(vec![class.clone()]),
        master: Some(vec![class]),
    };
    assert_eq!(offering, expected);
}

/// Ids flow from one endpoint to the next: offering -> degree -> course ->
/// statistics by teacher. Prism validates every path and query parameter.
pub async fn sdk_ids_are_accepted_downstream() {
    let sdk = logged_in(config::sdk()).await;
    let offering = sdk.offering();

    let classes = offering.get().await.expect("get");
    let degree_ids = classes
        .bachelor
        .iter()
        .chain(&classes.master)
        .flatten()
        .flat_map(|class| &class.degrees)
        .map(|degree| degree.id.clone());
    for degree_id in degree_ids {
        let degree = offering.degree(&degree_id, None).await.expect("degree");
        let shortcodes = degree.tracks.iter().flat_map(|t| &t.courses);
        for overview in shortcodes {
            let course = offering
                .course(&overview.shortcode, None)
                .await
                .expect("course");
            let statistics = offering
                .course_statistics(&course.shortcode, None, None)
                .await
                .expect("statistics");
            for teacher in &statistics.teachers {
                offering
                    .course_statistics(&course.shortcode, None, Some(teacher.id))
                    .await
                    .expect("statistics by teacher");
            }
        }
    }
}

/// Path segments with reserved characters must be encoded, not change the
/// route.
pub async fn sdk_path_segments_are_encoded() {
    let sdk = logged_in(config::sdk()).await;
    let offering = sdk.offering();

    offering.degree("a/b c?d", None).await.expect("degree");
    offering.course("a/b c?d", None).await.expect("course");
    offering
        .course_statistics("a/b c?d", None, None)
        .await
        .expect("statistics");
}

pub async fn sdk_year_is_accepted() {
    let sdk = logged_in(config::sdk()).await;
    let offering = sdk.offering();

    offering.degree("81-6", Some("2024")).await.expect("degree");
    offering
        .course("01NYHOV", Some("2024"))
        .await
        .expect("course");
    offering
        .course_statistics("01NYHOV", Some(2024), Some(1847))
        .await
        .expect("statistics");
}

/// Every endpoint, each yielding one error.
async fn every_endpoint(sdk: &PolitoClient) -> Vec<ApiError> {
    let offering = sdk.offering();
    vec![
        offering.get().await.expect_err("get"),
        offering.degree("D", None).await.expect_err("degree"),
        offering.course("C", None).await.expect_err("course"),
        offering
            .course_statistics("C", None, None)
            .await
            .expect_err("statistics"),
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

/// Optional levels and hours, nullable average and group, grade and
/// language enums: dynamic payloads exercise every shape.
pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let offering = sdk.offering();

    for _ in 0..10 {
        offering.get().await.expect("get");
        offering.degree("D", None).await.expect("degree");
        offering.course("C", None).await.expect("course");
        offering
            .course_statistics("C", None, None)
            .await
            .expect("statistics");
    }
}
