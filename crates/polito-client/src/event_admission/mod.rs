//! Event admissions: upcoming events (e.g. graduation ceremonies) the user is
//! admitted to.

mod models;

pub use models::Event;

use crate::client::PolitoClient;
use crate::error::Result;

/// Event admission endpoints, obtained from [`PolitoClient::event_admissions`].
pub struct EventAdmissions<'a> {
    client: &'a PolitoClient,
}

impl<'a> EventAdmissions<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Upcoming events the user is admitted to.
    pub async fn list(&self) -> Result<Vec<Event>> {
        let response = self
            .client
            .event_admissions_api
            .event_admission_get_event_admissions()
            .await?;
        Ok(response.data)
    }
}
