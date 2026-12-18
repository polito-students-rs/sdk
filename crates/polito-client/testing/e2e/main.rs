//! Automated end-to-end tests against the real API, with a real account.
//!
//! Never part of `cargo test` (`test = false`). Run them with `just e2e`.
//! Usual libtest arguments work, e.g. `just e2e service_link`.
//!
//! The runner logs in once, runs the tests one at a time in registration
//! order and always logs out at the end.
//!
//! Environment variables, loaded from `testing/e2e/.env.test` (see the
//! `.env.test.example` next to it):
//! - `POLITO_E2E_USERNAME`, `POLITO_E2E_PASSWORD`: account, required;
//! - `POLITO_E2E_MOODLE_COURSE`: Moodle course id, needed by `moodle_link`;
//! - `POLITO_E2E_MEETING_ID`: LiveClass meeting id, needed by `live_class_link`.
//!
//! A test whose variable is missing (see `Setup::require`) is reported as
//! ignored, not failed.
//!
//! To add a test, write an `async fn(Setup) -> anyhow::Result<()>` in a
//! module and register it in `tests()`.

mod announcements;
mod auth;
mod bookings;
mod courses;
mod esc;
mod event_admission;
mod exams;
mod helpers;
mod job_offers;
mod lectures;
mod mfa;
mod news;
mod offering;
mod people;
mod service_link;
mod setup;
mod student;
mod surveys;

use std::env;
use std::future::Future;

use anyhow::{Context, Result};
use libtest_mimic::{Arguments, Completion, Trial};
use polito_client::PolitoClient;
use polito_client::auth::Credentials;
use tokio::runtime::{Handle, Runtime};

use helpers::load_dotenv;
use setup::{MissingEnv, Setup};

fn tests(run: &Option<(Handle, Setup)>) -> Vec<Trial> {
    vec![
        async_test("auth::session_is_complete", auth::session_is_complete, run),
        async_test(
            "auth::no_session_is_unauthorized",
            auth::no_session_is_unauthorized,
            run,
        ),
        async_test("service_link::mail_link", service_link::mail_link, run),
        async_test(
            "service_link::smart_card_link",
            service_link::smart_card_link,
            run,
        ),
        async_test("service_link::moodle_link", service_link::moodle_link, run),
        async_test(
            "service_link::live_class_link",
            service_link::live_class_link,
            run,
        ),
        async_test(
            "announcements::list_is_readable",
            announcements::list_is_readable,
            run,
        ),
        async_test(
            "announcements::list_new_is_readable",
            announcements::list_new_is_readable,
            run,
        ),
        async_test(
            "bookings::topics_are_readable",
            bookings::topics_are_readable,
            run,
        ),
        async_test(
            "bookings::slots_are_readable",
            bookings::slots_are_readable,
            run,
        ),
        async_test(
            "bookings::list_is_readable",
            bookings::list_is_readable,
            run,
        ),
        async_test("esc::card_is_readable", esc::card_is_readable, run),
        async_test(
            "event_admission::list_is_readable",
            event_admission::list_is_readable,
            run,
        ),
        async_test("exams::list_is_readable", exams::list_is_readable, run),
        async_test(
            "job_offers::list_is_readable",
            job_offers::list_is_readable,
            run,
        ),
        async_test(
            "job_offers::detail_is_readable",
            job_offers::detail_is_readable,
            run,
        ),
        async_test(
            "lectures::list_is_readable",
            lectures::list_is_readable,
            run,
        ),
        async_test(
            "lectures::course_filter_is_applied",
            lectures::course_filter_is_applied,
            run,
        ),
        async_test("news::list_is_readable", news::list_is_readable, run),
        async_test("news::detail_is_readable", news::detail_is_readable, run),
        async_test("offering::get_is_readable", offering::get_is_readable, run),
        async_test(
            "offering::degree_course_statistics_are_readable",
            offering::degree_course_statistics_are_readable,
            run,
        ),
        async_test(
            "people::search_is_readable",
            people::search_is_readable,
            run,
        ),
        async_test(
            "people::person_is_readable",
            people::person_is_readable,
            run,
        ),
        async_test(
            "people::picture_is_readable",
            people::picture_is_readable,
            run,
        ),
        async_test(
            "student::career_is_readable",
            student::career_is_readable,
            run,
        ),
        async_test(
            "student::grades_are_readable",
            student::grades_are_readable,
            run,
        ),
        async_test(
            "student::provisional_grades_are_readable",
            student::provisional_grades_are_readable,
            run,
        ),
        async_test(
            "student::deadlines_are_readable",
            student::deadlines_are_readable,
            run,
        ),
        async_test(
            "student::deadlines_range_is_applied",
            student::deadlines_range_is_applied,
            run,
        ),
        async_test(
            "student::guides_are_readable",
            student::guides_are_readable,
            run,
        ),
        async_test(
            "student::unread_emails_is_readable",
            student::unread_emails_is_readable,
            run,
        ),
        async_test(
            "student::messages_are_readable",
            student::messages_are_readable,
            run,
        ),
        async_test(
            "student::notifications_are_readable",
            student::notifications_are_readable,
            run,
        ),
        async_test(
            "student::notification_preferences_are_readable",
            student::notification_preferences_are_readable,
            run,
        ),
        async_test("courses::list_is_readable", courses::list_is_readable, run),
        async_test(
            "courses::content_is_readable",
            courses::content_is_readable,
            run,
        ),
        async_test(
            "courses::download_is_readable",
            courses::download_is_readable,
            run,
        ),
        async_test(
            "surveys::surveys_are_readable",
            surveys::surveys_are_readable,
            run,
        ),
        async_test("mfa::status_is_readable", mfa::status_is_readable, run),
        async_test(
            "mfa::status_details_follow_spec",
            mfa::status_details_follow_spec,
            run,
        ),
        async_test(
            "mfa::pending_challenge_is_readable",
            mfa::pending_challenge_is_readable,
            run,
        ),
        async_test(
            "auth::logout_invalidates_token",
            auth::logout_invalidates_token,
            run,
        ),
    ]
}

fn main() {
    let mut args = Arguments::from_args();
    args.test_threads = Some(1);

    if args.list {
        libtest_mimic::run(&args, tests(&None)).exit();
    }

    let runtime = match Runtime::new() {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("e2e: cannot start the tokio runtime: {e}");
            std::process::exit(101);
        }
    };
    let setup = match runtime.block_on(login()) {
        Ok(setup) => setup,
        Err(e) => {
            eprintln!("e2e: {e:#}");
            std::process::exit(101);
        }
    };

    let run = Some((runtime.handle().clone(), setup.clone()));
    let conclusion = libtest_mimic::run(&args, tests(&run));

    runtime.block_on(logout(&setup.client));
    conclusion.exit();
}

async fn login() -> Result<Setup> {
    load_dotenv()?;
    let base_url = polito_api_students::spec::SERVERS[0].url.to_owned();
    eprintln!("e2e: running against {base_url}");

    let username =
        env::var("POLITO_E2E_USERNAME").context("set POLITO_E2E_USERNAME in .env.test")?;
    let password =
        env::var("POLITO_E2E_PASSWORD").context("set POLITO_E2E_PASSWORD in .env.test")?;

    // secrets are never printed, not even in errors
    let credentials = Credentials::basic(&username, &password);
    let client = PolitoClient::builder()
        .base_path(&base_url)
        .build()
        .context("cannot build the client")?;

    client
        .auth()
        .login(credentials)
        .await
        .context("login failed")?;

    let student_id = username.split_once("@").context("switch career failed")?.0;

    let session = client
        .auth()
        .switch_career(student_id)
        .await
        .context("switch career failed")?;

    eprintln!(
        "e2e: logged in as {} ({})",
        session.username(),
        session.kind()
    );

    Ok(Setup { client, base_url })
}

/// Logs out if a test did not.
async fn logout(client: &PolitoClient) {
    if client.is_authenticated() {
        match client.auth().logout().await {
            Ok(()) => eprintln!("e2e: logged out"),
            Err(e) => eprintln!("e2e: logout failed: {e:?}"),
        }
    }
}

fn async_test<F, Fut>(name: &'static str, test: F, run: &Option<(Handle, Setup)>) -> Trial
where
    F: FnOnce(Setup) -> Fut + Send + 'static,
    Fut: Future<Output = Result<()>>,
{
    let run = run.clone();
    Trial::ignorable_test(name, move || {
        let (handle, setup) = run.ok_or("e2e: not logged in")?;
        match handle.block_on(test(setup)) {
            Ok(()) => Ok(Completion::Completed),
            Err(e) => match e.downcast_ref::<MissingEnv>() {
                Some(missing) => Ok(Completion::ignored_with(missing)),
                None => Err(format!("{e:#}").into()),
            },
        }
    })
}
