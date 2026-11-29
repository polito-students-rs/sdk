//! Announcements, read-only.
//!
//! `mark_as_read` changes the account state on the server.

use anyhow::{Context, Result, ensure};
use polito_client::announcements::Announcement;

use crate::setup::Setup;

fn check(announcements: &[Announcement]) -> Result<()> {
    for announcement in announcements {
        ensure!(!announcement.id().is_empty(), "announcement with empty id");
    }
    Ok(())
}

/// Every announcement deserializes (scope, date)
pub async fn list_is_readable(setup: Setup) -> Result<()> {
    let list = setup.client.announcements().list().await.context("list")?;
    check(&list)?;
    let unseen = list.iter().filter(|a| !a.is_seen()).count();
    eprintln!("    {} announcements, {unseen} not seen", list.len());
    Ok(())
}

pub async fn list_new_is_readable(setup: Setup) -> Result<()> {
    let list = setup
        .client
        .announcements()
        .list_new()
        .await
        .context("list new")?;
    check(&list)?;
    let seen = list.iter().filter(|a| a.is_seen()).count();
    eprintln!("    {} new announcements, {seen} already seen", list.len());
    Ok(())
}
