//! University staff directory: search people by name and read their
//! contacts and courses.

mod models;

pub use models::{Person, PersonCourse, PersonOverview, PhoneNumber};

use crate::client::PolitoClient;
use crate::error::Result;

/// People endpoints, obtained from [`PolitoClient::people`].
pub struct People<'a> {
    client: &'a PolitoClient,
}

impl<'a> People<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// People whose full name contains `query`, without the contacts and
    /// courses of [`People::get`].
    pub async fn search(&self, query: &str) -> Result<Vec<PersonOverview>> {
        let response = self.client.people_api.people_get_people(query).await?;
        Ok(response.data)
    }

    /// One person, with email, phone numbers and courses. `id` comes from
    /// [`PersonOverview::id`] or from any teacher id, e.g.
    /// [`Teacher::id`](crate::offering::Teacher::id) or
    /// [`Lecture::teacher_id`](crate::lectures::Lecture::teacher_id).
    pub async fn get(&self, id: i32) -> Result<Person> {
        let response = self.client.people_api.people_get_person(id).await?;
        Ok(*response.data)
    }

    /// Staff picture of a person (same `id` as [`People::get`]), whole in
    /// memory. [`ApiError::NotFound`](crate::ApiError::NotFound) if the
    /// person has none.
    pub async fn picture(&self, id: i32) -> Result<Vec<u8>> {
        let bytes = self.client.people_api.people_get_person_picture(id).await?;
        Ok(bytes)
    }
}
