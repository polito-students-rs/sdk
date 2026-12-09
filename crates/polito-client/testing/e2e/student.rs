//! Student, read-only. Grades, messages and the career are personal: only
//! counts and shapes are printed.

use anyhow::{Context, Result, ensure};
use chrono::{Days, Local};
use polito_client::student::{NotificationScopeInner, SymbolColor};

use crate::setup::Setup;

pub async fn career_is_readable(setup: Setup) -> Result<()> {
    let career = setup.client.student().career().await.context("career")?;
    let color = match career.state.color.as_deref() {
        Some(SymbolColor::String(_)) => "string",
        Some(SymbolColor::ThemeColors(_)) => "light/dark",
        None => "none",
    };
    eprintln!("    state color: {color}");
    Ok(())
}

pub async fn grades_are_readable(setup: Setup) -> Result<()> {
    let grades = setup.client.student().grades().await.context("grades")?;
    let on_time = grades
        .iter()
        .filter(|g| g.on_time_exam_points.is_some())
        .count();
    eprintln!("    {} grades, {on_time} with on-time points", grades.len());
    Ok(())
}

pub async fn provisional_grades_are_readable(setup: Setup) -> Result<()> {
    let grades = setup
        .client
        .student()
        .provisional_grades()
        .await
        .context("provisional grades")?;
    eprintln!(
        "    {} provisional grades, {} states",
        grades.data.len(),
        grades.states.len()
    );
    Ok(())
}

/// Deadlines of the default range (7 days around today) deserialize.
pub async fn deadlines_are_readable(setup: Setup) -> Result<()> {
    let deadlines = setup
        .client
        .student()
        .deadlines(None, None)
        .await
        .context("deadlines")?;
    eprintln!("    {} deadlines", deadlines.len());
    Ok(())
}

pub async fn deadlines_range_is_applied(setup: Setup) -> Result<()> {
    let from = Local::now().date_naive();
    let to = from
        .checked_add_days(Days::new(30))
        .context("date overflow")?;
    let deadlines = setup
        .client
        .student()
        .deadlines(Some(from), Some(to))
        .await
        .context("deadlines")?;
    ensure!(
        deadlines.iter().all(|d| from <= d.date && d.date <= to),
        "a deadline falls outside the requested range"
    );
    eprintln!("    {} deadlines in the next 30 days", deadlines.len());
    Ok(())
}

pub async fn guides_are_readable(setup: Setup) -> Result<()> {
    let guides = setup.client.student().guides().await.context("guides")?;
    let sections: usize = guides.iter().map(|g| g.sections.len()).sum();
    eprintln!("    {} guides, {sections} sections", guides.len());
    Ok(())
}

pub async fn unread_emails_is_readable(setup: Setup) -> Result<()> {
    setup
        .client
        .student()
        .unread_emails()
        .await
        .context("unread emails")?;
    Ok(())
}

pub async fn messages_are_readable(setup: Setup) -> Result<()> {
    let messages = setup
        .client
        .student()
        .messages()
        .await
        .context("messages")?;
    let unread = messages.iter().filter(|m| !m.is_read).count();
    eprintln!("    {} messages, {unread} unread", messages.len());
    Ok(())
}

pub async fn notifications_are_readable(setup: Setup) -> Result<()> {
    let notifications = setup
        .client
        .student()
        .notifications()
        .await
        .context("notifications")?;
    let unread = notifications.iter().filter(|n| !n.is_read).count();
    let integer_segments = notifications
        .iter()
        .flat_map(|n| n.scope.iter().flatten())
        .filter(|s| matches!(s, NotificationScopeInner::Integer(_)))
        .count();
    eprintln!(
        "    {} notifications, {unread} unread, {integer_segments} integer scope segments",
        notifications.len()
    );
    Ok(())
}

pub async fn notification_preferences_are_readable(setup: Setup) -> Result<()> {
    setup
        .client
        .student()
        .notification_preferences()
        .await
        .context("notification preferences")?;
    Ok(())
}
