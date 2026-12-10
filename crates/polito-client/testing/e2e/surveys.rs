//! Surveys, read-only. Only counts are printed.

use anyhow::{Context, Result};

use crate::setup::Setup;

pub async fn surveys_are_readable(setup: Setup) -> Result<()> {
    let surveys = setup.client.surveys().list().await.context("surveys")?;
    let compiled = surveys.iter().filter(|s| s.is_compiled).count();
    let mandatory = surveys.iter().filter(|s| s.is_mandatory).count();
    let null_course = surveys
        .iter()
        .filter(|s| matches!(s.course, Some(None)))
        .count();
    let courses = || surveys.iter().filter_map(|s| s.course.as_ref()?.as_deref());
    let with_course = courses().count();
    let named = courses().filter(|c| c.name.is_some()).count();
    let with_shortcode = courses().filter(|c| c.shortcode.is_some()).count();
    eprintln!(
        "    {} surveys, {compiled} compiled, {mandatory} mandatory, \
         {with_course} with a course ({named} named, {with_shortcode} with a shortcode), \
         {null_course} with a null course",
        surveys.len()
    );
    Ok(())
}
