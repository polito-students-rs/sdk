//! Lectures, read-only.

use anyhow::{Context, Result, ensure};

use crate::setup::Setup;

/// Lectures of the default range (7 days around today) deserialize (`id`
/// as integer by overlay).
pub async fn list_is_readable(setup: Setup) -> Result<()> {
    let list = setup
        .client
        .lectures()
        .list(None, None, &[])
        .await
        .context("list")?;
    for lecture in &list {
        ensure!(
            lecture.starts_at <= lecture.ends_at,
            "lecture ends before it starts"
        );
    }
    eprintln!("    {} lectures", list.len());
    Ok(())
}

/// The course filter (integers by overlay) is accepted and applied: every
/// lecture returned belongs to the requested course.
pub async fn course_filter_is_applied(setup: Setup) -> Result<()> {
    let lectures = setup.client.lectures();
    let list = lectures.list(None, None, &[]).await.context("list")?;
    let Some(course_id) = list.first().map(|l| l.course_id) else {
        eprintln!("    no lectures this week: skipped");
        return Ok(());
    };

    let filtered = lectures
        .list(None, None, &[course_id])
        .await
        .context("filtered list")?;
    ensure!(
        filtered.iter().all(|l| l.course_id == course_id),
        "filter returned lectures of other courses"
    );
    eprintln!(
        "    {} of {} lectures in the filtered course",
        filtered.len(),
        list.len()
    );
    Ok(())
}
