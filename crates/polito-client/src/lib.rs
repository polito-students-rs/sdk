#![allow(clippy::too_many_arguments)]

pub mod announcements;
pub mod auth;
pub mod bookings;
mod client;
mod error;
pub mod esc;
pub mod event_admission;
pub mod exams;
pub mod job_offers;
pub mod lectures;
mod middleware;
pub mod news;
pub mod offering;
pub mod people;
pub mod student;
pub mod surveys;
mod session;

pub use client::{PolitoClient, PolitoClientBuilder};
pub use error::{ApiError, Result};
pub use polito_api::models::{Client as AppInfo, Device, update_preferences_request::Language};
pub use session::Session;
