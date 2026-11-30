//! Announcements shown by the app (onboarding, app news) and their read
//! state.

mod models;

pub use models::{Announcement, AnnouncementScope};

use crate::client::PolitoClient;
use crate::error::Result;

/// Announcement endpoints, obtained from [`PolitoClient::announcements`].
pub struct Announcements<'a> {
    client: &'a PolitoClient,
}

impl<'a> Announcements<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Every announcement for the current user, read or not.
    pub async fn list(&self) -> Result<Vec<Announcement>> {
        self.fetch(None).await
    }

    /// Only the announcements the server reports as new (`new=true`).
    pub async fn list_new(&self) -> Result<Vec<Announcement>> {
        self.fetch(Some(true)).await
    }

    /// Marks the announcement as read: [`Announcement::is_seen`] becomes
    /// `true` from the next [`Announcements::list`].
    pub async fn mark_as_read(&self, id: &str) -> Result<()> {
        self.client
            .announcements_api
            .announcements_mark_announcement_as_read(id)
            .await?;
        Ok(())
    }

    async fn fetch(&self, new: Option<bool>) -> Result<Vec<Announcement>> {
        let response = self
            .client
            .announcements_api
            .announcements_get_announcements(new)
            .await?;
        Ok(response
            .data
            .into_iter()
            .map(Announcement::from_model)
            .collect())
    }
}
