//! Lectures of the user's courses, with their place and virtual classrooms.

mod models;

pub use models::{Lecture, PlaceRef, RelatedVirtualClassroom};

use chrono::NaiveDate;

use crate::client::PolitoClient;
use crate::error::Result;

/// Lecture endpoints, obtained from [`PolitoClient::lectures`].
pub struct Lectures<'a> {
    client: &'a PolitoClient,
}

impl<'a> Lectures<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Lectures between `from` and `to`, both included. When omitted, the
    /// server uses 7 days before and 7 days after today.
    ///
    /// `course_ids` ([`Lecture::course_id`]) keeps only the lectures of
    /// those courses; empty means every course.
    pub async fn list(
        &self,
        from: Option<NaiveDate>,
        to: Option<NaiveDate>,
        course_ids: &[i32],
    ) -> Result<Vec<Lecture>> {
        let course_ids = (!course_ids.is_empty()).then(|| course_ids.to_vec());
        let response = self
            .client
            .lectures_api
            .lectures_get_lectures(from, to, course_ids)
            .await?;
        Ok(response.data)
    }
}
