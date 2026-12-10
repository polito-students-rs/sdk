//! European Student Card, read-only.
//!
//! `request` and `delete` change the account state on the server.

use anyhow::{Context, Result};

use crate::setup::Setup;

/// The card deserializes (nullable `details`, status enum). Card number and
/// QR code are personal: not printed.
pub async fn card_is_readable(setup: Setup) -> Result<()> {
    let card = setup.client.esc().card().await.context("card")?;
    match card.details {
        Some(details) => eprintln!(
            "    card {:?}, can be requested: {}",
            details.status, card.can_be_requested
        ),
        None => eprintln!("    no card, can be requested: {}", card.can_be_requested),
    }
    Ok(())
}
