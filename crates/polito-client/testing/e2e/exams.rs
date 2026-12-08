//! Exams, read-only.
//!
//! `book`, `cancel` and `reschedule` change the account state on the server.

use std::collections::BTreeMap;

use anyhow::{Context, Result};

use crate::setup::Setup;

/// Every exam deserializes (status enum, nullable dates and question,
/// `courseId` declared as a nullable number). Courses are not printed.
pub async fn list_is_readable(setup: Setup) -> Result<()> {
    let list = setup.client.exams().list().await.context("list")?;
    let mut by_status = BTreeMap::new();
    for exam in &list {
        *by_status.entry(format!("{:?}", exam.status)).or_insert(0) += 1;
    }
    let null_course_ids = list.iter().filter(|e| e.course_id.is_none()).count();
    let fractional_course_ids = list
        .iter()
        .filter_map(|e| e.course_id)
        .filter(|id| id.fract() != 0.0)
        .count();
    eprintln!(
        "    {} exams by status {by_status:?}, {null_course_ids} null course ids, \
         {fractional_course_ids} fractional course ids",
        list.len()
    );
    Ok(())
}
