//! Job offers, read-only.

use anyhow::{Context, Result};

use crate::setup::Setup;

/// The list deserializes (`id` as integer by overlay, dates).
pub async fn list_is_readable(setup: Setup) -> Result<()> {
    let list = setup.client.job_offers().list().await.context("list")?;
    eprintln!("    {} job offers", list.len());
    Ok(())
}

/// The detail of the first listed offer deserializes (nullable contacts,
/// `freePositions` as integer by overlay).
pub async fn detail_is_readable(setup: Setup) -> Result<()> {
    let job_offers = setup.client.job_offers();
    let list = job_offers.list().await.context("list")?;
    let Some(overview) = list.first() else {
        eprintln!("    no job offers: skipped");
        return Ok(());
    };

    let offer = job_offers.get(overview.id).await.context("get")?;
    eprintln!(
        "    free positions {} \n url: {} \n email: {} \n companyId: {}",
        offer.free_positions,
        offer.url.is_some(),
        offer.email.is_some(),
        offer.company_id,
    );
    Ok(())
}
