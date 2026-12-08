//! Bookings, read-only.

use anyhow::{Context, Result, ensure};
use polito_client::bookings::BookingPlaceRef;
use serde_json::Value;

use crate::helpers::{FieldReport, get_json};
use crate::setup::Setup;

/// Topics and subtopics deserialize (optional `startDate`, requirements).
pub async fn topics_are_readable(setup: Setup) -> Result<()> {
    let topics = setup.client.bookings().topics().await.context("topics")?;
    let subtopics: usize = topics.iter().map(|t| t.subtopics.len()).sum();
    eprintln!("    {} topics, {subtopics} subtopics", topics.len());
    Ok(())
}

/// Slots of the current week of the first subtopic deserialize.
pub async fn slots_are_readable(setup: Setup) -> Result<()> {
    let bookings = setup.client.bookings();
    let topics = bookings.topics().await.context("topics")?;
    let Some(id) = topics
        .iter()
        .flat_map(|t| &t.subtopics)
        .map(|s| &s.id)
        .next()
    else {
        eprintln!("    no subtopics: skipped");
        return Ok(());
    };

    let slots = bookings.slots(id, None, None).await.context("slots")?;
    eprintln!("    {} slots for {id} this week", slots.len());
    Ok(())
}

/// The user's bookings deserialize. `location` is a union tagged by `type`,
/// a property the spec does not declare.
pub async fn list_is_readable(setup: Setup) -> Result<()> {
    let list = setup.client.bookings().list().await.context("list")?;
    let virtual_places = list
        .iter()
        .filter(|b| matches!(*b.location, BookingPlaceRef::VirtualPlace(_)))
        .count();
    eprintln!(
        "    {} bookings, {virtual_places} in virtual places",
        list.len()
    );
    Ok(())
}
