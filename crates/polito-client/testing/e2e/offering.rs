//! Course offering, read-only. Public data: names are not personal, but only
//! counts are printed to keep the output short.

use anyhow::{Context, Result};
use polito_client::offering::OfferingClass;

use crate::setup::Setup;

fn degree_count(classes: &Option<Vec<OfferingClass>>) -> usize {
    classes.iter().flatten().map(|c| c.degrees.len()).sum()
}

/// Degree classes and degrees deserialize (optional levels).
pub async fn get_is_readable(setup: Setup) -> Result<()> {
    let offering = setup.client.offering().get().await.context("get")?;
    eprintln!(
        "    {} bachelor degrees, {} master degrees",
        degree_count(&offering.bachelor),
        degree_count(&offering.master)
    );
    Ok(())
}

pub async fn degree_course_statistics_are_readable(setup: Setup) -> Result<()> {
    let offering = setup.client.offering();
    let classes = offering.get().await.context("get")?;
    let Some(degree_id) = classes
        .bachelor
        .iter()
        .chain(&classes.master)
        .flatten()
        .flat_map(|c| &c.degrees)
        .map(|d| d.id.clone())
        .next()
    else {
        eprintln!("    no degrees: skipped");
        return Ok(());
    };

    let degree = offering.degree(&degree_id, None).await.context("degree")?;
    let courses = degree.tracks.iter().flat_map(|t| &t.courses);
    eprintln!(
        "    degree ({degree_id}, {}): year {}, {} tracks, {} courses",
        degree.name,
        degree.year,
        degree.tracks.len(),
        courses.clone().count()
    );
    eprintln!(
        "   degree ({degree_id}, {}): editions: {:?}",
        degree.name, degree.editions,
    );
    if let Some(edition) = degree.editions.first() {
        offering
            .degree(&degree_id, Some(edition))
            .await
            .context("degree by edition")?;
    }
    let Some(shortcode) = courses.map(|c| c.shortcode.clone()).next() else {
        eprintln!("    no courses: skipped");
        return Ok(());
    };

    let course = offering.course(&shortcode, None).await.context("course")?;
    eprintln!(
        "    course {shortcode}: {} staff, {} editions",
        course.staff.len(),
        course.editions.len()
    );
    eprintln!("   course {shortcode} editions: {:?}", course.editions);

    if let Some(edition) = course.editions.first() {
        offering
            .course(&shortcode, Some(edition))
            .await
            .context("course by edition")?;
    }

    let statistics = offering
        .course_statistics(&shortcode, None, None)
        .await
        .context("statistics")?;
    eprintln!(
        "    statistics: years {:?}, {} teachers",
        statistics.years,
        statistics.teachers.len()
    );
    if let Some(&year) = statistics.years.first() {
        offering
            .course_statistics(&shortcode, Some(year), None)
            .await
            .context("statistics by year")?;
    }
    if let Some(teacher) = statistics.teachers.first() {
        offering
            .course_statistics(&shortcode, None, Some(teacher.id))
            .await
            .context("statistics by teacher")?;
    }
    Ok(())
}
