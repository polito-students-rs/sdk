use std::path::PathBuf;

use polito_client::auth::Credentials;
use polito_client::courses::{
    CourseAssignment, CourseDirectoryEntry, CourseNotice, CoursePreferencesRequest,
    CoursePreferencesRequestNotifications, CourseStylePreferencesPatch, CourseV2, GuideSection,
    Lecture, VirtualClassroom,
};
use polito_client::{ApiError, PolitoClient};

use crate::{config, spec};

async fn logged_in(sdk: PolitoClient) -> PolitoClient {
    sdk.auth()
        .login(Credentials::basic("s123456", "password"))
        .await
        .expect("login failed");
    sdk
}

pub async fn sdk_get_listed_courses() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let courses = sdk.courses();
    let list = courses.list().await.expect("list");
    for id in list.iter().filter_map(|c| c.id) {
        courses.get(id).await.expect("get");
    }
}

pub async fn sdk_notices_map_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let notices = sdk.courses().notices(1).await.expect("notices");
    let expected: Vec<CourseNotice> = spec::response_example("get", "/courses/{courseId}/notices");
    assert_eq!(notices, expected);
}

/// Upstream still sends the previous shape of a notice, without
/// `visibleUntil` and `status`; `visibleUntil` may also be `null`.
pub async fn notice_without_visible_until_and_status_deserializes() {
    let mut notices: Vec<serde_json::Value> =
        spec::response_example("get", "/courses/{courseId}/notices");
    let notice = notices
        .first_mut()
        .and_then(serde_json::Value::as_object_mut)
        .expect("a notice in the example");

    notice.remove("visibleUntil");
    notice.remove("status");
    let missing: CourseNotice =
        serde_json::from_value(notice.clone().into()).expect("missing `visibleUntil` and `status`");
    assert_eq!(missing.visible_until, None);
    assert_eq!(missing.status, None);

    notice.insert("visibleUntil".to_owned(), serde_json::Value::Null);
    let null: CourseNotice =
        serde_json::from_value(notice.clone().into()).expect("null `visibleUntil`");
    assert_eq!(null.visible_until, None);
}

pub async fn sdk_get_maps_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let course = sdk.courses().get(1).await.expect("get");
    let expected: CourseV2 = spec::response_example("get", "/v2/courses/{courseId}");
    assert_eq!(course, expected);
}

pub async fn sdk_files_map_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let files = sdk.courses().files(1).await.expect("files");
    let expected: Vec<CourseDirectoryEntry> =
        spec::response_example("get", "/courses/{courseId}/files");
    assert_eq!(files, expected);
}

pub async fn sdk_assignments_map_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let assignments = sdk.courses().assignments(1).await.expect("assignments");
    let expected: Vec<CourseAssignment> =
        spec::response_example("get", "/courses/{courseId}/assignments");
    assert_eq!(assignments, expected);
}

pub async fn sdk_guide_maps_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let guide = sdk.courses().guide(1).await.expect("guide");
    let expected: Vec<GuideSection> = spec::response_example("get", "/courses/{courseId}/guide");
    assert_eq!(guide, expected);
}

pub async fn sdk_next_lecture_maps_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let lecture = sdk.courses().next_lecture(1).await.expect("next lecture");
    let expected: Lecture = spec::response_example("get", "/courses/{courseId}/nextLecture");
    assert_eq!(lecture, expected);
}

pub async fn sdk_virtual_classrooms_map_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let classrooms = sdk
        .courses()
        .virtual_classrooms(1, None)
        .await
        .expect("virtual classrooms");
    let expected: Vec<VirtualClassroom> =
        spec::response_example("get", "/courses/{courseId}/virtual-classrooms");
    assert_eq!(classrooms, expected);
}
pub async fn sdk_virtual_classrooms_live_filter_is_accepted() {
    let sdk = logged_in(config::sdk()).await;
    let courses = sdk.courses();
    courses
        .virtual_classrooms(1, Some(true))
        .await
        .expect("live");
    courses
        .virtual_classrooms(1, Some(false))
        .await
        .expect("recordings");
}

pub async fn sdk_video_lectures_are_accepted() {
    let sdk = logged_in(config::sdk()).await;
    sdk.courses()
        .video_lectures(1)
        .await
        .expect("video lectures");
}

pub async fn sdk_download_file_returns_bytes() {
    let sdk = logged_in(config::sdk()).await;
    let bytes = sdk
        .courses()
        .download_file(1, "33352562")
        .await
        .expect("download");
    assert!(!bytes.is_empty());
}

pub async fn sdk_download_file_id_is_encoded() {
    let sdk = logged_in(config::sdk()).await;
    sdk.courses()
        .download_file(1, "a/b c?d")
        .await
        .expect("download");
}

pub async fn sdk_download_missing_file_is_not_found() {
    let sdk = config::sdk_with_prefer_authorized("code=404");
    let err = sdk
        .courses()
        .download_file(1, "33352562")
        .await
        .expect_err("expected 404");
    assert!(
        matches!(err, ApiError::NotFound),
        "unexpected error: {err:?}"
    );
}

/// A file of its own per test, removed on drop.
struct TempFile(PathBuf);

impl TempFile {
    fn new(name: &str, content: &[u8]) -> Self {
        let path = std::env::temp_dir().join(format!("polito-{}-{name}", std::process::id()));
        std::fs::write(&path, content).expect("write temp file");
        Self(path)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub async fn sdk_upload_assignment() {
    let sdk = logged_in(config::sdk()).await;
    let file = TempFile::new("lab_03.zip", b"PK\x03\x04 not really a zip");
    sdk.courses()
        .upload_assignment(1, "laboratorio 3", &file.0)
        .await
        .expect("upload");
}

pub async fn sdk_upload_assignment_without_extension() {
    let sdk = logged_in(config::sdk()).await;
    let file = TempFile::new("notes", b"plain bytes");
    sdk.courses()
        .upload_assignment(1, "appunti", &file.0)
        .await
        .expect("upload");
}

pub async fn sdk_upload_missing_file_is_io_error() {
    let sdk = logged_in(config::sdk()).await;
    let path = std::env::temp_dir().join("polito-does-not-exist.zip");
    let err = sdk
        .courses()
        .upload_assignment(1, "laboratorio 3", &path)
        .await
        .expect_err("expected I/O error");
    assert!(matches!(err, ApiError::Io(_)), "unexpected error: {err:?}");
}

pub async fn sdk_withdraw_and_restore_assignment() {
    let sdk = logged_in(config::sdk()).await;
    let courses = sdk.courses();
    courses
        .withdraw_assignment(1, 947503)
        .await
        .expect("withdraw");
    courses
        .restore_assignment(1, 947503)
        .await
        .expect("restore");
}

pub async fn sdk_request_assignment_removal() {
    let sdk = logged_in(config::sdk()).await;
    sdk.courses()
        .request_assignment_removal(1, 947503)
        .await
        .expect("removal request");
}

pub async fn sdk_update_preferences() {
    let sdk = logged_in(config::sdk()).await;
    let courses = sdk.courses();

    let notifications = CoursePreferencesRequest {
        notifications: Some(Box::new(CoursePreferencesRequestNotifications {
            files: Some(false),
            ..CoursePreferencesRequestNotifications::new()
        })),
        style: None,
    };
    courses
        .update_preferences(1, notifications)
        .await
        .expect("notifications");

    let style = CoursePreferencesRequest {
        notifications: None,
        style: Some(Box::new(CourseStylePreferencesPatch {
            color: Some("#2563EB".to_owned()),
            icon: Some(Some("faCode".to_owned())),
            label: Some(Some("SDP".to_owned())),
        })),
    };
    courses.update_preferences(1, style).await.expect("style");

    let reset = CoursePreferencesRequest {
        notifications: None,
        style: Some(Box::new(CourseStylePreferencesPatch {
            color: None,
            icon: Some(None),
            label: Some(None),
        })),
    };
    courses.update_preferences(1, reset).await.expect("reset");
}

/// Every endpoint but the upload (it reads the file first), each yielding
/// one error.
async fn every_endpoint(sdk: &PolitoClient) -> Vec<ApiError> {
    let courses = sdk.courses();
    vec![
        courses.list().await.expect_err("list"),
        courses.get(1).await.expect_err("get"),
        courses.notices(1).await.expect_err("notices"),
        courses.files(1).await.expect_err("files"),
        courses.download_file(1, "F").await.expect_err("download"),
        courses.assignments(1).await.expect_err("assignments"),
        courses
            .withdraw_assignment(1, 1)
            .await
            .expect_err("withdraw"),
        courses.restore_assignment(1, 1).await.expect_err("restore"),
        courses
            .request_assignment_removal(1, 1)
            .await
            .expect_err("removal request"),
        courses.next_lecture(1).await.expect_err("next lecture"),
        courses.guide(1).await.expect_err("guide"),
        courses.video_lectures(1).await.expect_err("video lectures"),
        courses
            .virtual_classrooms(1, None)
            .await
            .expect_err("virtual classrooms"),
        courses
            .update_preferences(1, CoursePreferencesRequest::new())
            .await
            .expect_err("preferences"),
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
    let courses = sdk.courses();

    for _ in 0..10 {
        courses.list().await.expect("list");
        courses.get(1).await.expect("get");
        courses.notices(1).await.expect("notices");
        courses.assignments(1).await.expect("assignments");
        courses.next_lecture(1).await.expect("next lecture");
        courses.guide(1).await.expect("guide");
        courses.video_lectures(1).await.expect("video lectures");
        courses
            .virtual_classrooms(1, None)
            .await
            .expect("virtual classrooms");
    }
}
