//! People, read-only. Names, emails and phone numbers are personal.

use anyhow::{Context, Result, ensure};
use polito_client::ApiError;
use polito_client::offering::Teacher;

use crate::setup::Setup;

const MAX_COURSES: usize = 5;

/// A teacher of one of the first courses of the first offered degree.
/// `None` if none of them lists a teacher.
async fn some_teacher(setup: &Setup) -> Result<Option<Teacher>> {
    let offering = setup.client.offering();
    let classes = offering.get().await.context("offering")?;
    let Some(degree_id) = classes
        .bachelor
        .iter()
        .chain(&classes.master)
        .flatten()
        .flat_map(|c| &c.degrees)
        .map(|d| d.id.clone())
        .next()
    else {
        return Ok(None);
    };

    let degree = offering.degree(&degree_id, None).await.context("degree")?;
    let courses = degree.tracks.iter().flat_map(|t| &t.courses);
    for course in courses.take(MAX_COURSES) {
        let statistics = offering
            .course_statistics(&course.shortcode, None, None)
            .await
            .with_context(|| format!("statistics of {}", course.shortcode))?;
        if let Some(teacher) = statistics.teachers.into_iter().next() {
            return Ok(Some(teacher));
        }
    }
    Ok(None)
}

/// Searching a teacher's last name deserializes and finds that teacher.
pub async fn search_is_readable(setup: Setup) -> Result<()> {
    let Some(teacher) = some_teacher(&setup).await? else {
        eprintln!("    no teachers in the offering: skipped");
        return Ok(());
    };

    let list = setup
        .client
        .people()
        .search(&teacher.last_name)
        .await
        .context("search")?;
    eprintln!("    {} people found", list.len());
    ensure!(
        list.iter().any(|p| p.id == teacher.id),
        "the teacher is not among the people found by their last name"
    );
    Ok(())
}

/// The detail of a teacher deserializes.
pub async fn person_is_readable(setup: Setup) -> Result<()> {
    let Some(teacher) = some_teacher(&setup).await? else {
        eprintln!("    no teachers in the offering: skipped");
        return Ok(());
    };

    let person = setup.client.people().get(teacher.id).await.context("get")?;
    ensure!(person.id == teacher.id, "asked for one person, got another");
    let courses = person
        .courses
        .as_ref()
        .map_or_else(|| "null".to_owned(), |c| c.len().to_string());
    eprintln!(
        "    {} phone numbers, facility: {}, profile: {}, courses: {courses}",
        person.phone_numbers.len(),
        person.facility_short_name.is_some(),
        person.profile_url.is_some(),
    );
    Ok(())
}

/// The picture of a teacher downloads, or is missing (404).
pub async fn picture_is_readable(setup: Setup) -> Result<()> {
    let Some(teacher) = some_teacher(&setup).await? else {
        eprintln!("    no teachers in the offering: skipped");
        return Ok(());
    };

    match setup.client.people().picture(teacher.id).await {
        Ok(bytes) => eprintln!("    picture of {} bytes", bytes.len()),
        Err(ApiError::NotFound) => eprintln!("    no picture (404)"),
        Err(e) => return Err(e).context("picture"),
    }
    Ok(())
}
