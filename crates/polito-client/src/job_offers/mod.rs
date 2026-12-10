//! Job offers published by companies for students and graduates.

mod models;

pub use models::{JobOffer, JobOfferOverview};

use crate::client::PolitoClient;
use crate::error::Result;

/// Job offer endpoints, obtained from [`PolitoClient::job_offers`].
pub struct JobOffers<'a> {
    client: &'a PolitoClient,
}

impl<'a> JobOffers<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Open job offers, without the details of [`JobOffers::get`].
    pub async fn list(&self) -> Result<Vec<JobOfferOverview>> {
        let response = self
            .client
            .job_offers_api
            .job_offers_get_job_offers()
            .await?;
        Ok(response.data)
    }

    /// One job offer, with company, requirements and contacts. `id` comes
    /// from [`JobOfferOverview::id`].
    pub async fn get(&self, id: i32) -> Result<JobOffer> {
        let response = self
            .client
            .job_offers_api
            .job_offers_get_job_offer(id)
            .await?;
        Ok(*response.data)
    }
}
