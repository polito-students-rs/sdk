//! Surveys the student is asked to fill in.

mod models;

pub use models::{Survey, SurveyCourseRef, SurveyTaxonomy};

use crate::client::PolitoClient;
use crate::error::Result;

/// Surveys endpoints, obtained from [`PolitoClient::surveys`].
pub struct Surveys<'a> {
    client: &'a PolitoClient,
}

impl<'a> Surveys<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// The student's surveys, compiled or not: [`Survey::url`] opens the
    /// form, [`Survey::course`] is the course it refers to, if any.
    pub async fn list(&self) -> Result<Vec<Survey>> {
        let response = self.client.surveys_api.surveys_get_surveys().await?;
        Ok(response.data)
    }
}
