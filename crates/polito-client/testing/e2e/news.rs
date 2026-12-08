//! News, read-only.

use std::collections::BTreeMap;

use anyhow::{Context, Result};

use crate::setup::Setup;

/// The list deserializes (`id` as integer by overlay, nullable event times).
pub async fn list_is_readable(setup: Setup) -> Result<()> {
    let list = setup.client.news().list().await.context("list")?;
    let events = list.iter().filter(|n| n.is_event).count();
    eprintln!("    {} news, {events} events", list.len());
    Ok(())
}

/// The detail of the first listed item deserializes (extras type enum,
/// nullable size).
pub async fn detail_is_readable(setup: Setup) -> Result<()> {
    let news = setup.client.news();
    let list = news.list().await.context("list")?;
    let Some(overview) = list.first() else {
        eprintln!("    no news: skipped");
        return Ok(());
    };

    let item = news.get(overview.id).await.context("get")?;
    let mut extras = BTreeMap::new();
    for extra in &item.extras {
        *extras.entry(format!("{:?}", extra.r#type)).or_insert(0) += 1;
    }
    eprintln!("    extras by type {extras:?}");
    Ok(())
}
