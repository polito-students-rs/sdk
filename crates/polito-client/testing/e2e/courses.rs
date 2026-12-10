//! Courses, read-only: uploads, withdrawals and preferences change the
//! account.

use std::collections::BTreeSet;

use anyhow::{Context, Result};
use polito_client::ApiError;
use polito_client::courses::{CourseDirectoryEntry, CourseFileOverview};

use crate::setup::Setup;

fn first_file(entries: &[CourseDirectoryEntry]) -> Option<&CourseFileOverview> {
    entries.iter().find_map(|entry| match entry {
        CourseDirectoryEntry::File(file) => Some(file.as_ref()),
        CourseDirectoryEntry::Directory(directory) => first_file(&directory.files),
    })
}

pub async fn list_is_readable(setup: Setup) -> Result<()> {
    let list = setup.client.courses().list().await.context("list")?;
    let with_page = list.iter().filter(|c| c.id.is_some()).count();
    let styled = list.iter().filter(|c| c.style.is_some()).count();
    let modules: usize = list
        .iter()
        .filter_map(|c| c.modules.as_ref())
        .map(Vec::len)
        .sum();
    let periods: BTreeSet<String> = list
        .iter()
        .map(|c| format!("{:?}", c.teaching_period))
        .collect();
    eprintln!(
        "    {} courses, {with_page} with a course page, {styled} styled, {modules} modules, \
         teaching periods {periods:?}",
        list.len()
    );
    Ok(())
}

pub async fn content_is_readable(setup: Setup) -> Result<()> {
    let courses = setup.client.courses();
    let list = courses.list().await.context("list")?;
    let mut found = None;
    for overview in &list {
        let Some(id) = overview.id else { continue };
        match courses.get(id).await {
            Ok(course) => {
                found.get_or_insert((id, course));
            }
            Err(ApiError::NotFound) => eprintln!(
                "    404 on a course: category {:?}, teacher {}, role {:?}",
                overview.category,
                overview.teacher_id.is_some(),
                overview.enrollment_role
            ),
            Err(e) => return Err(e).context("get"),
        }
    }
    let Some((id, course)) = found else {
        eprintln!("    no course pages: skipped");
        return Ok(());
    };

    let notices = courses.notices(id).await.context("notices")?;
    let files = courses.files(id).await.context("files")?;
    let assignments = courses.assignments(id).await.context("assignments")?;
    let guide = courses.guide(id).await.context("guide")?;
    let videos = courses.video_lectures(id).await.context("video lectures")?;
    let classrooms = courses
        .virtual_classrooms(id, None)
        .await
        .context("virtual classrooms")?;
    let next_lecture = match courses.next_lecture(id).await {
        Ok(_) => "yes",
        Err(ApiError::NotFound) => "none",
        Err(e) => return Err(e).context("next lecture"),
    };
    eprintln!(
        "    course: {} staff, {} links, {} notices, {} top-level entries, {} assignments, \
         {} guide sections, {} video lectures, {} virtual classrooms, next lecture: {next_lecture}",
        course.staff.len(),
        course.links.len(),
        notices.len(),
        files.len(),
        assignments.len(),
        guide.len(),
        videos.len(),
        classrooms.len()
    );
    Ok(())
}

pub async fn download_is_readable(setup: Setup) -> Result<()> {
    let courses = setup.client.courses();
    let list = courses.list().await.context("list")?;
    for id in list.iter().filter_map(|c| c.id) {
        let files = courses.files(id).await.context("files")?;
        let Some(file) = first_file(&files) else {
            continue;
        };
        let bytes = courses
            .download_file(id, &file.id)
            .await
            .context("download")?;
        eprintln!(
            "    {} bytes downloaded, declared {} KB, type {}",
            bytes.len(),
            file.size_in_kilo_bytes,
            file.mime_type
        );
        return Ok(());
    }
    eprintln!("    no files in any course: skipped");
    Ok(())
}
