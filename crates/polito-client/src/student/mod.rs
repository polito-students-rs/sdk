//! The student: career and grades, provisional grades to accept or reject,
//! deadlines, guides, messages, notifications and their preferences.

mod models;

pub use models::{
    Deadline, EmailBadge, ExamGrade, Guide, GuideField, GuideSection, Message, MessageType,
    Notification, NotificationPreferences, NotificationScopeInner, ProvisionalGrade,
    ProvisionalGradeState, ProvisionalGradeStatus, ProvisionalGrades, StudentCareer, Symbol,
    SymbolColor, ThemeColors, UpdateNotificationPreferencesRequest,
    UpdateNotificationPreferencesRequestData, UpdatePreferencesRequest,
};

use chrono::NaiveDate;

use crate::client::PolitoClient;
use crate::error::Result;

/// Student endpoints, obtained from [`PolitoClient::student`].
pub struct Student<'a> {
    client: &'a PolitoClient,
}

impl<'a> Student<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Degree, enrollment years, averages and credits of the current
    /// career.
    pub async fn career(&self) -> Result<StudentCareer> {
        let response = self
            .client
            .student_api
            .student_new_get_student_career()
            .await?;
        Ok(*response.data)
    }

    /// Grades of the passed exams.
    pub async fn grades(&self) -> Result<Vec<ExamGrade>> {
        let response = self
            .client
            .student_api
            .student_ns_get_student_grades()
            .await?;
        Ok(response.data)
    }

    /// Provisional grades, with the description of every state they can be
    /// in ([`ProvisionalGrades::states`]).
    pub async fn provisional_grades(&self) -> Result<ProvisionalGrades> {
        let response = self
            .client
            .student_api
            .provisional_grades_get_student_provisional_grades()
            .await?;
        Ok(response)
    }

    /// Accepts a provisional grade ([`ProvisionalGrade::id`]), allowed when
    /// [`ProvisionalGrade::can_be_accepted`] is `true`.
    pub async fn accept_provisional_grade(&self, id: i32) -> Result<()> {
        self.client
            .student_api
            .provisional_grades_accept_provisional_grade(id)
            .await?;
        Ok(())
    }

    /// Rejects a provisional grade ([`ProvisionalGrade::id`]), allowed when
    /// [`ProvisionalGrade::can_be_rejected`] is `true`, until
    /// [`ProvisionalGrade::rejecting_expires_at`].
    pub async fn reject_provisional_grade(&self, id: i32) -> Result<()> {
        self.client
            .student_api
            .provisional_grades_reject_provisional_grade(id)
            .await?;
        Ok(())
    }

    /// Deadlines between `from` and `to`, both included. When omitted, the
    /// server uses 7 days before and 7 days after today.
    pub async fn deadlines(
        &self,
        from: Option<NaiveDate>,
        to: Option<NaiveDate>,
    ) -> Result<Vec<Deadline>> {
        let response = self
            .client
            .student_api
            .student_ns_get_deadlines(from, to)
            .await?;
        Ok(response.data)
    }

    /// Guides for students, with their fields and sections.
    pub async fn guides(&self) -> Result<Vec<Guide>> {
        let response = self.client.student_api.student_ns_get_guides().await?;
        Ok(response.data)
    }

    /// Unread emails, as the server counts them (e.g. `99+`).
    pub async fn unread_emails(&self) -> Result<EmailBadge> {
        let response = self
            .client
            .student_api
            .student_ns_get_unread_emails_number()
            .await?;
        Ok(*response.data)
    }

    /// Messages sent to the student.
    pub async fn messages(&self) -> Result<Vec<Message>> {
        let response = self.client.student_api.messages_get_messages().await?;
        Ok(response.data)
    }

    /// Marks a message ([`Message::id`]) as read.
    pub async fn mark_message_as_read(&self, id: i32) -> Result<()> {
        self.client
            .student_api
            .messages_mark_message_as_read(id)
            .await?;
        Ok(())
    }

    /// Deletes a message ([`Message::id`]).
    pub async fn delete_message(&self, id: i32) -> Result<()> {
        self.client.student_api.messages_delete_message(id).await?;
        Ok(())
    }

    /// Notifications of the student.
    pub async fn notifications(&self) -> Result<Vec<Notification>> {
        let response = self
            .client
            .student_api
            .notifications_get_notifications()
            .await?;
        Ok(response.data)
    }

    /// Marks a notification ([`Notification::id`]) as read.
    pub async fn mark_notification_as_read(&self, id: i32) -> Result<()> {
        self.client
            .student_api
            .notifications_mark_notification_as_read(id)
            .await?;
        Ok(())
    }

    /// Deletes a notification ([`Notification::id`]).
    pub async fn delete_notification(&self, id: i32) -> Result<()> {
        self.client
            .student_api
            .notifications_delete_notification(id)
            .await?;
        Ok(())
    }

    /// Which kinds of notifications the student receives.
    pub async fn notification_preferences(&self) -> Result<NotificationPreferences> {
        let response = self
            .client
            .student_api
            .notifications_get_notification_preferences()
            .await?;
        Ok(*response.data)
    }

    /// Changes the kinds of notifications set in `request`; the others
    /// keep their value.
    pub async fn update_notification_preferences(
        &self,
        request: UpdateNotificationPreferencesRequest,
    ) -> Result<()> {
        self.client
            .student_api
            .notifications_update_notification_preferences(request)
            .await?;
        Ok(())
    }

    /// Changes the preferences of this device, e.g. the language
    /// ([`Language`](crate::Language)) of its notifications.
    pub async fn update_preferences(&self, request: UpdatePreferencesRequest) -> Result<()> {
        self.client
            .student_api
            .student_ns_update_device_preferences(request)
            .await?;
        Ok(())
    }
}
