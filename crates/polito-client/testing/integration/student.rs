use polito_client::auth::Credentials;
use polito_client::student::{
    Deadline, EmailBadge, ExamGrade, GuideSection, Message, Notification, NotificationPreferences,
    ProvisionalGradeState, StudentCareerState, UpdateNotificationPreferencesRequest,
    UpdateNotificationPreferencesRequestData, UpdatePreferencesRequest,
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

/// `state` takes the example of `StudentCareer.state`, whose color is light/dark.
pub async fn sdk_career_maps_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let career = sdk.student().career().await.expect("career");
    let expected: StudentCareerState = spec::property_example("StudentCareer", "state");
    assert_eq!(*career.state, expected);
}

pub async fn sdk_grades_map_spec_examples() {
    let sdk = logged_in(config::sdk()).await;
    let grades = sdk.student().grades().await.expect("grades");
    let expected: ExamGrade = spec::property_examples("ExamGrade");
    assert_eq!(grades, vec![expected]);
}

pub async fn sdk_provisional_grades_map_spec_examples() {
    let sdk = logged_in(config::sdk()).await;
    let grades = sdk
        .student()
        .provisional_grades()
        .await
        .expect("provisional grades");
    let expected: ProvisionalGradeState = spec::property_examples("ProvisionalGradeState");
    assert_eq!(grades.states, vec![expected]);
    assert!(!grades.data.is_empty(), "no provisional grades");
}

pub async fn sdk_deadlines_map_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let deadlines = sdk
        .student()
        .deadlines(None, None)
        .await
        .expect("deadlines");
    let expected: Vec<Deadline> = spec::response_example("get", "/deadlines");
    assert_eq!(deadlines, expected);
}

pub async fn sdk_deadlines_range_is_accepted() {
    let sdk = logged_in(config::sdk()).await;
    let student = sdk.student();
    let example: Vec<Deadline> = spec::response_example("get", "/deadlines");
    let from = example.iter().map(|d| d.date).min();
    let to = example.iter().map(|d| d.date).max();

    student.deadlines(from, None).await.expect("from");
    student.deadlines(None, to).await.expect("to");
    student.deadlines(from, to).await.expect("range");
}

pub async fn sdk_guides_map_spec_examples() {
    let sdk = logged_in(config::sdk()).await;
    let guides = sdk.student().guides().await.expect("guides");
    let expected: GuideSection = spec::property_examples("GuideSection");
    assert!(!guides.is_empty(), "no guides");
    for guide in guides {
        assert_eq!(guide.sections, vec![expected.clone()]);
    }
}

pub async fn sdk_unread_emails_map_spec_example() {
    let sdk = logged_in(config::sdk()).await;
    let badge = sdk.student().unread_emails().await.expect("unread emails");
    let expected: EmailBadge = spec::property_examples("EmailBadge");
    assert_eq!(badge, expected);
}

pub async fn sdk_messages_map_spec_examples() {
    let sdk = logged_in(config::sdk()).await;
    let messages = sdk.student().messages().await.expect("messages");
    assert!(!messages.is_empty(), "no messages");
    for message in messages {
        let expected = Message {
            r#type: message.r#type,
            ..spec::property_examples("Message")
        };
        assert_eq!(message, expected);
    }
}

pub async fn sdk_notifications_map_spec_examples() {
    let sdk = logged_in(config::sdk()).await;
    let notifications = sdk.student().notifications().await.expect("notifications");
    let expected: Notification = spec::property_examples("Notification");
    assert_eq!(notifications, vec![expected]);
}

pub async fn sdk_notification_preferences_map_spec_examples() {
    let sdk = logged_in(config::sdk()).await;
    let preferences = sdk
        .student()
        .notification_preferences()
        .await
        .expect("notification preferences");
    let expected: NotificationPreferences = spec::property_examples("NotificationPreferences");
    assert_eq!(preferences, expected);
}

/// Ids flow from the lists to the actions on them. Prism validates the
/// path parameters as integers (the ids are integers by overlay).
pub async fn sdk_listed_ids_are_accepted() {
    let sdk = logged_in(config::sdk()).await;
    let student = sdk.student();

    for message in student.messages().await.expect("messages") {
        student
            .mark_message_as_read(message.id)
            .await
            .expect("mark message");
        student
            .delete_message(message.id)
            .await
            .expect("delete message");
    }
    for notification in student.notifications().await.expect("notifications") {
        student
            .mark_notification_as_read(notification.id)
            .await
            .expect("mark notification");
        student
            .delete_notification(notification.id)
            .await
            .expect("delete notification");
    }
    let grades = student
        .provisional_grades()
        .await
        .expect("provisional grades");
    for grade in grades.data {
        student
            .accept_provisional_grade(grade.id)
            .await
            .expect("accept");
        student
            .reject_provisional_grade(grade.id)
            .await
            .expect("reject");
    }
}

/// Prism validates the bodies: the notification preferences read are
/// written back, the device preferences are the
/// `UpdatePreferencesRequest` example.
pub async fn sdk_preferences_are_accepted() {
    let sdk = logged_in(config::sdk()).await;
    let student = sdk.student();

    let current = student
        .notification_preferences()
        .await
        .expect("notification preferences");
    let data = UpdateNotificationPreferencesRequestData {
        notices: Some(current.notices),
        files: Some(current.files),
        lectures: Some(current.lectures),
        bookings: Some(current.bookings),
        tickets: Some(current.tickets),
    };
    student
        .update_notification_preferences(UpdateNotificationPreferencesRequest {
            data: Some(Box::new(data)),
        })
        .await
        .expect("update notification preferences");

    let device: UpdatePreferencesRequest = spec::property_examples("UpdatePreferencesRequest");
    student
        .update_preferences(device)
        .await
        .expect("update device preferences");
}

/// Every endpoint, each yielding one error.
async fn every_endpoint(sdk: &PolitoClient) -> Vec<ApiError> {
    let student = sdk.student();
    let device: UpdatePreferencesRequest = spec::property_examples("UpdatePreferencesRequest");
    vec![
        student.career().await.expect_err("career"),
        student.grades().await.expect_err("grades"),
        student
            .provisional_grades()
            .await
            .expect_err("provisional grades"),
        student
            .accept_provisional_grade(1)
            .await
            .expect_err("accept"),
        student
            .reject_provisional_grade(1)
            .await
            .expect_err("reject"),
        student.deadlines(None, None).await.expect_err("deadlines"),
        student.guides().await.expect_err("guides"),
        student.unread_emails().await.expect_err("unread emails"),
        student.messages().await.expect_err("messages"),
        student
            .mark_message_as_read(1)
            .await
            .expect_err("mark message"),
        student.delete_message(1).await.expect_err("delete message"),
        student.notifications().await.expect_err("notifications"),
        student
            .mark_notification_as_read(1)
            .await
            .expect_err("mark notification"),
        student
            .delete_notification(1)
            .await
            .expect_err("delete notification"),
        student
            .notification_preferences()
            .await
            .expect_err("notification preferences"),
        student
            .update_notification_preferences(UpdateNotificationPreferencesRequest::default())
            .await
            .expect_err("update notification preferences"),
        student
            .update_preferences(device)
            .await
            .expect_err("update device preferences"),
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

/// Nullable averages, grades and messages, optional on-time points and
/// scopes, string or integer scope segments, string or object state
/// colors, provisional grade states: dynamic payloads exercise every shape.
pub async fn sdk_random_payloads_deserialize() {
    let sdk = logged_in(config::sdk_with_prefer("dynamic=true")).await;
    let student = sdk.student();

    for _ in 0..10 {
        student.career().await.expect("career");
        student.grades().await.expect("grades");
        student
            .provisional_grades()
            .await
            .expect("provisional grades");
        student.deadlines(None, None).await.expect("deadlines");
        student.guides().await.expect("guides");
        student.unread_emails().await.expect("unread emails");
        student.messages().await.expect("messages");
        student.notifications().await.expect("notifications");
        student
            .notification_preferences()
            .await
            .expect("notification preferences");
    }
}
