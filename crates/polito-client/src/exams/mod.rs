//! Exams: the sessions the user can book, their booking and reschedule
//! requests.

mod models;

pub use models::{
    BookExamRequest, Exam, ExamQuestion, ExamStatus, PlaceRef, RescheduleExamRequest,
};

use crate::client::PolitoClient;
use crate::error::Result;

/// Exam endpoints, obtained from [`PolitoClient::exams`].
pub struct Exams<'a> {
    client: &'a PolitoClient,
}

impl<'a> Exams<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Exam sessions of the user, booked or not: see [`Exam::status`].
    pub async fn list(&self) -> Result<Vec<Exam>> {
        let response = self.client.exams_api.exams_get_exams().await?;
        Ok(response.data)
    }

    /// Books an exam session. `request` carries the course
    /// ([`Exam::course_shortcode`]) and, when the exam asks one
    /// ([`Exam::question`]), the chosen option.
    pub async fn book(&self, exam_id: i32, request: BookExamRequest) -> Result<()> {
        self.client
            .exams_api
            .exams_book_exam(exam_id, request)
            .await?;
        Ok(())
    }

    /// Cancels the booking of an exam session.
    pub async fn cancel(&self, exam_id: i32) -> Result<()> {
        self.client
            .exams_api
            .exams_delete_exam_booking_by_id(exam_id)
            .await?;
        Ok(())
    }

    /// Asks the teacher to reschedule an exam session, allowed when
    /// [`Exam::is_reschedulable`] is `true`.
    pub async fn reschedule(&self, exam_id: i32, request: RescheduleExamRequest) -> Result<()> {
        self.client
            .exams_api
            .exams_reschedule_exam(exam_id, request)
            .await?;
        Ok(())
    }
}
