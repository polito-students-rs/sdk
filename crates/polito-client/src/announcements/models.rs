use chrono::{DateTime, Utc};
use polito_api::models::{Announcement as AnnouncementModel, AnnouncementScope as ScopeModel};

/// Where the app shows an announcement.
///
/// The server may add scopes without breaking callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AnnouncementScope {
    /// Guide shown to new users.
    Onboarding,
    /// News about the app (new features, changes).
    AppInfo,
}

impl AnnouncementScope {
    fn from_model(model: ScopeModel) -> Self {
        match model {
            ScopeModel::Onboarding => Self::Onboarding,
            ScopeModel::AppInfo => Self::AppInfo,
        }
    }
}

/// Announcement for the current user, from [`super::Announcements::list`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement {
    id: String,
    title: String,
    contents: String,
    description: Option<String>,
    scope: AnnouncementScope,
    seen: bool,
    date: DateTime<Utc>,
    cover: Option<String>,
}

impl Announcement {
    pub(crate) fn from_model(model: AnnouncementModel) -> Self {
        Self {
            id: model.id,
            title: model.title,
            contents: model.contents,
            description: model.description,
            scope: AnnouncementScope::from_model(model.scope),
            seen: model.seen,
            date: model.date.with_timezone(&Utc),
            cover: model.cover,
        }
    }

    /// Identifier to pass to [`super::Announcements::mark_as_read`].
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn contents(&self) -> &str {
        &self.contents
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn scope(&self) -> AnnouncementScope {
        self.scope
    }

    /// Whether the user already read it, see
    /// [`super::Announcements::mark_as_read`].
    pub fn is_seen(&self) -> bool {
        self.seen
    }

    pub fn date(&self) -> DateTime<Utc> {
        self.date
    }

    /// Cover image URL, as sent by the server (not validated).
    pub fn cover(&self) -> Option<&str> {
        self.cover.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(rfc3339: &str) -> DateTime<chrono::FixedOffset> {
        DateTime::parse_from_rfc3339(rfc3339).unwrap()
    }

    fn model(scope: ScopeModel) -> AnnouncementModel {
        AnnouncementModel::new(
            "abc-123".to_owned(),
            "Title".to_owned(),
            "Contents".to_owned(),
            scope,
            true,
            at("2026-01-01T13:00:00+01:00"),
        )
    }

    #[test]
    fn maps_fields_and_converts_to_utc() {
        let mut model = model(ScopeModel::Onboarding);
        model.description = Some("Description".to_owned());
        model.cover = Some("https://example.com/cover.jpg".to_owned());

        let announcement = Announcement::from_model(model);

        assert_eq!(announcement.id(), "abc-123");
        assert_eq!(announcement.title(), "Title");
        assert_eq!(announcement.contents(), "Contents");
        assert_eq!(announcement.description(), Some("Description"));
        assert_eq!(announcement.scope(), AnnouncementScope::Onboarding);
        assert!(announcement.is_seen());
        assert_eq!(
            announcement.date(),
            at("2026-01-01T12:00:00Z").with_timezone(&Utc)
        );
        assert_eq!(announcement.cover(), Some("https://example.com/cover.jpg"));
    }

    #[test]
    fn optional_fields_stay_empty() {
        let announcement = Announcement::from_model(model(ScopeModel::AppInfo));

        assert_eq!(announcement.description(), None);
        assert_eq!(announcement.cover(), None);
    }

    #[test]
    fn maps_every_scope() {
        for (model, expected) in [
            (ScopeModel::Onboarding, AnnouncementScope::Onboarding),
            (ScopeModel::AppInfo, AnnouncementScope::AppInfo),
        ] {
            assert_eq!(AnnouncementScope::from_model(model), expected);
        }
    }
}
