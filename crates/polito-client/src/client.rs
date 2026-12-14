use std::sync::Arc;

use polito_api_auth::apis::auth_api::{AuthApi, AuthApiClient};
use polito_api_auth::models::{Client as AppInfo, Device};
use polito_api_students::apis::announcements_api::{AnnouncementsApi, AnnouncementsApiClient};
use polito_api_students::apis::bookings_api::{BookingsApi, BookingsApiClient};
use polito_api_students::apis::configuration::Configuration;
use polito_api_students::apis::courses_api::{CoursesApi, CoursesApiClient};
use polito_api_students::apis::esc_api::{EscApi, EscApiClient};
use polito_api_students::apis::event_admissions_api::{
    EventAdmissionsApi, EventAdmissionsApiClient,
};
use polito_api_students::apis::exams_api::{ExamsApi, ExamsApiClient};
use polito_api_students::apis::job_offers_api::{JobOffersApi, JobOffersApiClient};
use polito_api_students::apis::lectures_api::{LecturesApi, LecturesApiClient};
use polito_api_students::apis::news_api::{NewsApi, NewsApiClient};
use polito_api_students::apis::offering_api::{OfferingApi, OfferingApiClient};
use polito_api_students::apis::people_api::{PeopleApi, PeopleApiClient};
use polito_api_students::apis::student_api::{StudentApi, StudentApiClient};
use polito_api_students::apis::surveys_api::{SurveysApi, SurveysApiClient};
use polito_api_students::models::update_preferences_request::Language;

use crate::announcements::Announcements;
use crate::auth::Auth;
use crate::bookings::Bookings;
use crate::courses::Courses;
use crate::error::{ApiError, Result};
use crate::esc::Esc;
use crate::event_admission::EventAdmissions;
use crate::exams::Exams;
use crate::job_offers::JobOffers;
use crate::lectures::Lectures;
use crate::middleware::AuthMiddleware;
use crate::news::News;
use crate::offering::Offering;
use crate::people::People;
use crate::session::{Session, SessionStore};
use crate::student::Student;
use crate::surveys::Surveys;

/// First server of the students spec (production). The auth spec declares the
/// same servers: one base path serves every API.
const DEFAULT_BASE_PATH: &str = polito_api_students::spec::SERVERS[0].url;
const DEFAULT_DEVICE_MODEL: &str = "polito-client";
const DEFAULT_USER_AGENT: &str = concat!("polito-client/", env!("CARGO_PKG_VERSION"));

/// Entry point of the SDK.
///
/// Every `polito-api-*` crate has its own `Configuration` type: they all share
/// one HTTP client carrying [`AuthMiddleware`]. Once logged in, the token is
/// attached to every request without rebuilding anything.
#[derive(Clone)]
pub struct PolitoClient {
    pub(crate) session: SessionStore,
    pub(crate) auth_api: Arc<dyn AuthApi>,
    pub(crate) announcements_api: Arc<dyn AnnouncementsApi>,
    pub(crate) bookings_api: Arc<dyn BookingsApi>,
    pub(crate) courses_api: Arc<dyn CoursesApi>,
    pub(crate) esc_api: Arc<dyn EscApi>,
    pub(crate) event_admissions_api: Arc<dyn EventAdmissionsApi>,
    pub(crate) exams_api: Arc<dyn ExamsApi>,
    pub(crate) job_offers_api: Arc<dyn JobOffersApi>,
    pub(crate) lectures_api: Arc<dyn LecturesApi>,
    pub(crate) news_api: Arc<dyn NewsApi>,
    pub(crate) offering_api: Arc<dyn OfferingApi>,
    pub(crate) people_api: Arc<dyn PeopleApi>,
    pub(crate) student_api: Arc<dyn StudentApi>,
    pub(crate) surveys_api: Arc<dyn SurveysApi>,
    pub(crate) app: Option<AppInfo>,
    pub(crate) device: Device,
    pub(crate) language: Option<Language>,
}

impl PolitoClient {
    pub fn builder() -> PolitoClientBuilder {
        PolitoClientBuilder::default()
    }

    pub fn auth(&self) -> Auth<'_> {
        Auth::new(self)
    }

    pub fn announcements(&self) -> Announcements<'_> {
        Announcements::new(self)
    }

    pub fn bookings(&self) -> Bookings<'_> {
        Bookings::new(self)
    }

    pub fn courses(&self) -> Courses<'_> {
        Courses::new(self)
    }

    pub fn esc(&self) -> Esc<'_> {
        Esc::new(self)
    }

    pub fn event_admissions(&self) -> EventAdmissions<'_> {
        EventAdmissions::new(self)
    }

    pub fn exams(&self) -> Exams<'_> {
        Exams::new(self)
    }

    pub fn job_offers(&self) -> JobOffers<'_> {
        JobOffers::new(self)
    }

    pub fn lectures(&self) -> Lectures<'_> {
        Lectures::new(self)
    }

    pub fn news(&self) -> News<'_> {
        News::new(self)
    }

    pub fn offering(&self) -> Offering<'_> {
        Offering::new(self)
    }

    pub fn people(&self) -> People<'_> {
        People::new(self)
    }

    pub fn student(&self) -> Student<'_> {
        Student::new(self)
    }

    pub fn surveys(&self) -> Surveys<'_> {
        Surveys::new(self)
    }

    /// Current session, if logged in.
    pub fn session(&self) -> Option<Session> {
        self.session.get()
    }

    pub fn is_authenticated(&self) -> bool {
        self.session.token().is_some()
    }
}

#[derive(Default)]
pub struct PolitoClientBuilder {
    base_path: Option<String>,
    user_agent: Option<String>,
    http: Option<reqwest::Client>,
    app: Option<AppInfo>,
    device: Option<Device>,
    language: Option<Language>,
}

impl PolitoClientBuilder {
    /// Defaults to the production server.
    pub fn base_path(mut self, base_path: impl Into<String>) -> Self {
        self.base_path = Some(base_path.into());
        self
    }

    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    /// Custom `reqwest::Client` (timeouts, proxies, default headers...).
    /// The auth middleware is layered on top of it.
    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.http = Some(http);
        self
    }

    pub fn app_info(mut self, app: AppInfo) -> Self {
        self.app = Some(app);
        self
    }

    /// Device sent on login and career switch. The server requires one:
    /// defaults to platform = host OS, version = SDK version,
    /// model = `polito-client`.
    pub fn device(mut self, device: Device) -> Self {
        self.device = Some(device);
        self
    }

    /// Language preference sent on login.
    pub fn language(mut self, language: Language) -> Self {
        self.language = Some(language);
        self
    }

    pub fn build(self) -> Result<PolitoClient> {
        let http = match self.http {
            Some(http) => http,
            None => reqwest::Client::builder().build()?,
        };

        let base_path = self
            .base_path
            .unwrap_or_else(|| DEFAULT_BASE_PATH.to_owned());
        let base_url = parse_base_path(&base_path)?;

        let session = SessionStore::default();
        let middleware_client = reqwest_middleware::ClientBuilder::new(http)
            .with(AuthMiddleware::new(session.clone(), &base_url))
            .build();

        let user_agent = self
            .user_agent
            .unwrap_or_else(|| DEFAULT_USER_AGENT.to_owned());

        let auth_configuration = Arc::new(polito_api_auth::apis::configuration::Configuration {
            base_path: base_path.clone(),
            user_agent: Some(user_agent.clone()),
            client: middleware_client.clone(),
            basic_auth: None,
            oauth_access_token: None,
            bearer_access_token: None,
            api_key: None,
        });
        let configuration = Arc::new(Configuration {
            base_path,
            user_agent: Some(user_agent),
            client: middleware_client,
            basic_auth: None,
            oauth_access_token: None,
            bearer_access_token: None,
            api_key: None,
        });

        Ok(PolitoClient {
            session,
            auth_api: Arc::new(AuthApiClient::new(auth_configuration)),
            announcements_api: Arc::new(AnnouncementsApiClient::new(Arc::clone(&configuration))),
            bookings_api: Arc::new(BookingsApiClient::new(Arc::clone(&configuration))),
            courses_api: Arc::new(CoursesApiClient::new(Arc::clone(&configuration))),
            esc_api: Arc::new(EscApiClient::new(Arc::clone(&configuration))),
            event_admissions_api: Arc::new(EventAdmissionsApiClient::new(Arc::clone(
                &configuration,
            ))),
            exams_api: Arc::new(ExamsApiClient::new(Arc::clone(&configuration))),
            job_offers_api: Arc::new(JobOffersApiClient::new(Arc::clone(&configuration))),
            lectures_api: Arc::new(LecturesApiClient::new(Arc::clone(&configuration))),
            news_api: Arc::new(NewsApiClient::new(Arc::clone(&configuration))),
            offering_api: Arc::new(OfferingApiClient::new(Arc::clone(&configuration))),
            people_api: Arc::new(PeopleApiClient::new(Arc::clone(&configuration))),
            student_api: Arc::new(StudentApiClient::new(Arc::clone(&configuration))),
            surveys_api: Arc::new(SurveysApiClient::new(configuration)),
            app: self.app,
            device: self.device.unwrap_or_else(default_device),
            language: self.language,
        })
    }
}

/// Device used when none is set on the builder: the server rejects a login
/// without platform, version and model.
fn default_device() -> Device {
    Device {
        name: Some(DEFAULT_DEVICE_MODEL.to_owned()),
        ..Device::new(
            std::env::consts::OS.to_owned(),
            env!("CARGO_PKG_VERSION").to_owned(),
            DEFAULT_DEVICE_MODEL.to_owned(),
            false,
        )
    }
}

/// The base path decides which origin receives the token.
fn parse_base_path(base_path: &str) -> Result<reqwest::Url> {
    let invalid = || ApiError::InvalidBasePath(base_path.to_owned());
    let url = reqwest::Url::parse(base_path).map_err(|_| invalid())?;
    match url.scheme() {
        "http" | "https" if url.has_host() => Ok(url),
        _ => Err(invalid()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_declare_the_same_default_server() {
        assert_eq!(polito_api_auth::spec::DEFAULT_SERVER.url, DEFAULT_BASE_PATH);
    }

    #[test]
    fn accepts_http_and_https_base_paths() {
        for base in [
            "https://app.didattica.polito.it/api",
            "http://127.0.0.1:4010",
        ] {
            assert!(
                PolitoClient::builder().base_path(base).build().is_ok(),
                "{base}"
            );
        }
    }

    #[test]
    fn rejects_invalid_base_paths() {
        for base in [
            "",
            "/api",
            "app.didattica.polito.it/api",
            "file:///tmp/api",
            "data:text/plain,x",
        ] {
            let result = PolitoClient::builder().base_path(base).build();
            assert!(
                matches!(result, Err(ApiError::InvalidBasePath(ref b)) if b == base),
                "{base}"
            );
        }
    }
}
