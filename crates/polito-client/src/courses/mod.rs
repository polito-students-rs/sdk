//! Courses of the user: details, notices, files, assignments, lectures,
//! guide, video lectures and virtual classrooms, and per-course preferences.

mod models;

pub use models::{
    CourseAssignment, CourseDirectory, CourseDirectoryEntry, CourseEnrollmentRole,
    CourseFileOverview, CourseModuleEdition, CourseModuleEditionYear, CourseModuleOverview,
    CourseModuleStyle, CourseModuleTeachingPeriod, CourseModuleYear, CourseNotice,
    CourseNoticeStatus, CourseOverview, CoursePreferencesRequest,
    CoursePreferencesRequestNotifications, CourseStaffRole, CourseStylePreferencesPatch, CourseV2,
    CourseV2AllOfLinks, CourseV2AllOfMoodleCourses, CourseV2AllOfNotifications, CourseV2AllOfStaff,
    CourseV2AllOfVcOtherCourses, GuideSection, Lecture, PlaceRef, RelatedVirtualClassroom,
    VideoLecture, VirtualClassroom, VirtualClassroomLive, VirtualClassroomRecording,
};

use std::path::Path;

use chrono::Utc;
use polito_api_students::models::UpdateAssignmentRequest;

use crate::client::PolitoClient;
use crate::error::Result;

/// Course endpoints, obtained from [`PolitoClient::courses`].
///
/// Every method but [`Courses::list`] takes the id of a course instance
/// ([`CourseOverview::id`]): it is `None` for teachings without a course
/// page (e.g. the thesis).
pub struct Courses<'a> {
    client: &'a PolitoClient,
}

impl<'a> Courses<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Courses of the current career, with their modules and the previous
    /// editions the user attended.
    pub async fn list(&self) -> Result<Vec<CourseOverview>> {
        let response = self.client.courses_api.courses_v2_get_courses().await?;
        Ok(response.data)
    }

    /// One course, with links, staff and notification preferences.
    pub async fn get(&self, course_id: i32) -> Result<CourseV2> {
        let response = self
            .client
            .courses_api
            .courses_v2_get_course(course_id)
            .await?;
        Ok(*response.data)
    }

    /// Notices published by the teachers.
    pub async fn notices(&self, course_id: i32) -> Result<Vec<CourseNotice>> {
        let response = self
            .client
            .courses_api
            .courses_get_course_notices(course_id)
            .await?;
        Ok(response.data)
    }

    /// The course material: a tree of directories ([`CourseDirectory::files`])
    /// and files.
    pub async fn files(&self, course_id: i32) -> Result<Vec<CourseDirectoryEntry>> {
        let response = self
            .client
            .courses_api
            .courses_get_course_files(course_id)
            .await?;
        Ok(response.data)
    }

    /// Content of a file ([`CourseFileOverview::id`]), whole in memory. Name
    /// and type are in [`CourseFileOverview::name`] and
    /// [`CourseFileOverview::mime_type`].
    pub async fn download_file(&self, course_id: i32, file_id: &str) -> Result<Vec<u8>> {
        let bytes = self
            .client
            .courses_api
            .courses_get_course_file(course_id, file_id)
            .await?;
        Ok(bytes)
    }

    /// Assignments uploaded by the user, withdrawn ones included
    /// ([`CourseAssignment::deleted_at`]).
    pub async fn assignments(&self, course_id: i32) -> Result<Vec<CourseAssignment>> {
        let response = self
            .client
            .courses_api
            .courses_get_course_assignments(course_id)
            .await?;
        Ok(response.data)
    }

    /// Uploads the file at `path` as an assignment. The file name sent is
    /// the last component of `path`.
    pub async fn upload_assignment(
        &self,
        course_id: i32,
        description: &str,
        path: &Path,
    ) -> Result<()> {
        self.client
            .courses_api
            .courses_upload_course_assignment(course_id, description, path.to_path_buf())
            .await?;
        Ok(())
    }

    /// Withdraws an assignment ([`CourseAssignment::id`]), as of now.
    pub async fn withdraw_assignment(&self, course_id: i32, assignment_id: i32) -> Result<()> {
        self.update_assignment(course_id, assignment_id, Some(Utc::now().into()))
            .await
    }

    /// Restores a withdrawn assignment ([`CourseAssignment::id`]).
    pub async fn restore_assignment(&self, course_id: i32, assignment_id: i32) -> Result<()> {
        self.update_assignment(course_id, assignment_id, None).await
    }

    /// Asks the teacher to remove an assignment ([`CourseAssignment::id`]).
    pub async fn request_assignment_removal(
        &self,
        course_id: i32,
        assignment_id: i32,
    ) -> Result<()> {
        self.client
            .courses_api
            .courses_request_assignment_removal(course_id, assignment_id)
            .await?;
        Ok(())
    }

    async fn update_assignment(
        &self,
        course_id: i32,
        assignment_id: i32,
        deleted_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    ) -> Result<()> {
        self.client
            .courses_api
            .courses_update_assignment(
                course_id,
                assignment_id,
                UpdateAssignmentRequest::new(deleted_at),
            )
            .await?;
        Ok(())
    }

    /// Next scheduled lecture.
    pub async fn next_lecture(&self, course_id: i32) -> Result<Lecture> {
        let response = self
            .client
            .courses_api
            .courses_get_next_lecture(course_id)
            .await?;
        Ok(*response.data)
    }

    /// Course guide, by section.
    pub async fn guide(&self, course_id: i32) -> Result<Vec<GuideSection>> {
        let response = self
            .client
            .courses_api
            .courses_get_course_guide(course_id)
            .await?;
        Ok(response.data)
    }

    /// Recorded video lectures.
    pub async fn video_lectures(&self, course_id: i32) -> Result<Vec<VideoLecture>> {
        let response = self
            .client
            .courses_api
            .courses_get_course_videolectures(course_id)
            .await?;
        Ok(response.data)
    }

    /// Virtual classrooms, live and recorded. `live` keeps only the live
    /// ones (`true`) or only the recordings (`false`); `None` keeps both.
    pub async fn virtual_classrooms(
        &self,
        course_id: i32,
        live: Option<bool>,
    ) -> Result<Vec<VirtualClassroom>> {
        let response = self
            .client
            .courses_api
            .courses_get_course_virtual_classrooms(course_id, live)
            .await?;
        Ok(response.data)
    }

    /// Changes notifications and style of a course. Fields left `None` are
    /// not changed; [`CourseStylePreferencesPatch::icon`] and
    /// [`CourseStylePreferencesPatch::label`] set to `Some(None)` reset them.
    pub async fn update_preferences(
        &self,
        course_id: i32,
        preferences: CoursePreferencesRequest,
    ) -> Result<()> {
        self.client
            .courses_api
            .courses_update_course_preferences(course_id, preferences)
            .await?;
        Ok(())
    }
}
