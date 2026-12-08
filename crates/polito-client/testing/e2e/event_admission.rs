//! Event admissions, read-only.

use anyhow::{Context, Result, ensure};

use crate::setup::Setup;

/// Every event deserializes (dates, nullable place). Titles and places are
/// not printed.
pub async fn list_is_readable(setup: Setup) -> Result<()> {
    let list = setup
        .client
        .event_admissions()
        .list()
        .await
        .context("list")?;
    for event in &list {
        ensure!(!event.id.is_empty(), "event with empty id");
        ensure!(
            event.event_starts_at <= event.event_ends_at,
            "event ends before it starts"
        );
    }
    let without_place = list.iter().filter(|e| e.place.is_none()).count();
    eprintln!("    {} events, {without_place} without place", list.len());
    Ok(())
}
