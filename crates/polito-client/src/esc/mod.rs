//! European Student Card (ESC)

mod models;

pub use models::{EuropeanStudentCard, EuropeanStudentCardDetails, EuropeanStudentCardStatus};

use crate::client::PolitoClient;
use crate::error::Result;

/// European Student Card endpoints, obtained from [`PolitoClient::esc`].
pub struct Esc<'a> {
    client: &'a PolitoClient,
}

impl<'a> Esc<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// The user's card: [`EuropeanStudentCard::details`] is `None` until one
    /// has been issued, [`EuropeanStudentCard::can_be_requested`] tells
    /// whether [`Esc::request`] is allowed.
    pub async fn card(&self) -> Result<EuropeanStudentCard> {
        let response = self.client.esc_api.esc_esc_get().await?;
        Ok(*response.data)
    }

    /// Requests a new card, allowed when
    /// [`EuropeanStudentCard::can_be_requested`] is `true`.
    pub async fn request(&self) -> Result<()> {
        // the spec declares a nullable body without a schema: nothing to return
        self.client.esc_api.esc_esc_request().await?;
        Ok(())
    }

    /// Deletes all the student's data on the ESC Router, every card included.
    ///
    /// On failure the server may answer 500 ([`crate::ApiError::Server`])
    /// with one error per career in the body.
    pub async fn delete(&self) -> Result<()> {
        self.client.esc_api.esc_esc_delete().await?;
        Ok(())
    }
}
