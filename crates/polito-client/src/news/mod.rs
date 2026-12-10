//! News and events published by the university.

mod models;

pub use models::{NewsItem, NewsItemExtra, NewsItemExtraType, NewsItemOverview};

use crate::client::PolitoClient;
use crate::error::Result;

/// News endpoints, obtained from [`PolitoClient::news`].
pub struct News<'a> {
    client: &'a PolitoClient,
}

impl<'a> News<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Published news, without the content of [`News::get`].
    pub async fn list(&self) -> Result<Vec<NewsItemOverview>> {
        let response = self.client.news_api.news_get_news().await?;
        Ok(response.data)
    }

    /// One news item, with location, HTML content and attachments
    /// ([`NewsItem::extras`]). `id` comes from [`NewsItemOverview::id`].
    pub async fn get(&self, id: i32) -> Result<NewsItem> {
        let response = self.client.news_api.news_get_news_item(id).await?;
        Ok(*response.data)
    }
}
