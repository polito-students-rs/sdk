//! Course offering: degree classes, degrees with their tracks, courses and
//! their exam statistics.

mod models;

pub use models::{
    CourseHours, CourseStatistics, Degree, DegreeClass, DegreeDepartment, DegreeFaculty,
    DegreeJobOpportunities, DegreeObjectives, DegreeOverview, Grade, GradeCount, GuideSection,
    OfferingClass, OfferingCourse, OfferingCourseLanguage, OfferingCourseOverview,
    OfferingCourseStaff, OfferingResponse, PreviousYearsToCompare, Teacher, Track, YearStatistics,
};

use crate::client::PolitoClient;
use crate::error::Result;

/// Offering endpoints, obtained from [`PolitoClient::offering`].
pub struct Offering<'a> {
    client: &'a PolitoClient,
}

impl<'a> Offering<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Bachelor and master degree classes, each with its degrees.
    pub async fn get(&self) -> Result<OfferingResponse> {
        let response = self.client.offering_api.offering_get_offering().await?;
        Ok(*response.data)
    }

    /// A degree ([`DegreeOverview::id`]) with its tracks and their courses.
    /// `year` selects an edition ([`Degree::editions`]); when omitted, the
    /// server picks one.
    pub async fn degree(&self, degree_id: &str, year: Option<&str>) -> Result<Degree> {
        let response = self
            .client
            .offering_api
            .offering_get_offering_degree(degree_id, year)
            .await?;
        Ok(*response.data)
    }

    /// A course ([`OfferingCourseOverview::shortcode`]) with hours, staff and
    /// guide. `year` selects an edition ([`OfferingCourse::editions`]); when
    /// omitted, the server picks one.
    pub async fn course(&self, shortcode: &str, year: Option<&str>) -> Result<OfferingCourse> {
        let response = self
            .client
            .offering_api
            .offering_get_offering_course(shortcode, year)
            .await?;
        Ok(*response.data)
    }

    /// Exam statistics of a course. `year` ([`CourseStatistics::years`]) and
    /// `teacher_id` ([`CourseStatistics::teachers`]) narrow them to one
    /// academic year and one teacher.
    ///
    /// Unlike [`Offering::degree`] and [`Offering::course`], `year` is an
    /// integer: the server lists the years as integers here, editions as
    /// strings there.
    pub async fn course_statistics(
        &self,
        shortcode: &str,
        year: Option<i32>,
        teacher_id: Option<i32>,
    ) -> Result<CourseStatistics> {
        let response = self
            .client
            .offering_api
            .offering_get_course_statistics(shortcode, year, teacher_id)
            .await?;
        Ok(*response.data)
    }
}
