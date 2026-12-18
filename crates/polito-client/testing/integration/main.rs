//! Integration tests against a Prism mock of the `spec/<api>/openapi.yaml`
//! documents with the overlays applied (`target/codegen/<api>/openapi.yaml`).
//!
//! Custom runner (`harness = false`): starts the mock (or reuses one already
//! listening at `MOCK_HOST:MOCK_PORT`), runs the tests, then stops it. Runs
//! with plain `cargo test`; `just integration` runs only this target. Usual
//! libtest arguments work, e.g. `just integration announcements`.
//!
//! To add a test, write an `async fn` in a module and register it in `tests()`.

mod announcements;
mod auth;
mod bookings;
mod config;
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
mod server;
mod service_link;
mod spec;
mod student;
mod surveys;

use std::future::Future;

use libtest_mimic::{Arguments, Trial};

fn tests() -> Vec<Trial> {
    vec![
        async_test(
            "announcements::returns_spec_examples",
            announcements::returns_spec_examples,
        ),
        async_test(
            "announcements::missing_token_is_unauthorized",
            announcements::missing_token_is_unauthorized,
        ),
        async_test(
            "announcements::server_error_is_reported",
            announcements::server_error_is_reported,
        ),
        async_test(
            "announcements::random_payloads_deserialize",
            announcements::random_payloads_deserialize,
        ),
        async_test(
            "announcements::sdk_list_maps_spec_examples",
            announcements::sdk_list_maps_spec_examples,
        ),
        async_test(
            "announcements::sdk_list_new_is_accepted",
            announcements::sdk_list_new_is_accepted,
        ),
        async_test(
            "announcements::sdk_mark_as_read",
            announcements::sdk_mark_as_read,
        ),
        async_test(
            "announcements::sdk_mark_as_read_id_is_encoded",
            announcements::sdk_mark_as_read_id_is_encoded,
        ),
        async_test(
            "announcements::sdk_requires_login",
            announcements::sdk_requires_login,
        ),
        async_test(
            "announcements::sdk_bad_request_is_rejected",
            announcements::sdk_bad_request_is_rejected,
        ),
        async_test(
            "announcements::sdk_server_error_is_reported",
            announcements::sdk_server_error_is_reported,
        ),
        async_test(
            "announcements::sdk_random_payloads_deserialize",
            announcements::sdk_random_payloads_deserialize,
        ),
        async_test(
            "bookings::sdk_topics_map_spec_examples",
            bookings::sdk_topics_map_spec_examples,
        ),
        async_test(
            "bookings::sdk_slots_map_spec_examples",
            bookings::sdk_slots_map_spec_examples,
        ),
        async_test(
            "bookings::sdk_slots_date_range_is_accepted",
            bookings::sdk_slots_date_range_is_accepted,
        ),
        async_test(
            "bookings::sdk_topic_id_is_encoded",
            bookings::sdk_topic_id_is_encoded,
        ),
        async_test("bookings::sdk_create", bookings::sdk_create),
        async_test("bookings::sdk_delete", bookings::sdk_delete),
        async_test(
            "bookings::sdk_set_location_checked",
            bookings::sdk_set_location_checked,
        ),
        async_test("bookings::sdk_requires_login", bookings::sdk_requires_login),
        async_test(
            "bookings::sdk_bad_request_is_rejected",
            bookings::sdk_bad_request_is_rejected,
        ),
        async_test(
            "bookings::sdk_server_error_is_reported",
            bookings::sdk_server_error_is_reported,
        ),
        async_test(
            "bookings::sdk_random_payloads_deserialize",
            bookings::sdk_random_payloads_deserialize,
        ),
        async_test("esc::sdk_request", esc::sdk_request),
        async_test("esc::sdk_delete", esc::sdk_delete),
        async_test("esc::sdk_requires_login", esc::sdk_requires_login),
        async_test(
            "esc::sdk_bad_request_is_rejected",
            esc::sdk_bad_request_is_rejected,
        ),
        async_test(
            "esc::sdk_server_error_is_reported",
            esc::sdk_server_error_is_reported,
        ),
        async_test(
            "esc::sdk_random_payloads_deserialize",
            esc::sdk_random_payloads_deserialize,
        ),
        async_test(
            "event_admission::sdk_list_maps_spec_examples",
            event_admission::sdk_list_maps_spec_examples,
        ),
        async_test(
            "event_admission::sdk_requires_login",
            event_admission::sdk_requires_login,
        ),
        async_test(
            "event_admission::sdk_bad_request_is_rejected",
            event_admission::sdk_bad_request_is_rejected,
        ),
        async_test(
            "event_admission::sdk_server_error_is_reported",
            event_admission::sdk_server_error_is_reported,
        ),
        async_test(
            "event_admission::sdk_random_payloads_deserialize",
            event_admission::sdk_random_payloads_deserialize,
        ),
        async_test(
            "exams::sdk_list_maps_spec_examples",
            exams::sdk_list_maps_spec_examples,
        ),
        async_test("exams::sdk_book", exams::sdk_book),
        async_test("exams::sdk_cancel", exams::sdk_cancel),
        async_test("exams::sdk_reschedule", exams::sdk_reschedule),
        async_test("exams::sdk_requires_login", exams::sdk_requires_login),
        async_test(
            "exams::sdk_bad_request_is_rejected",
            exams::sdk_bad_request_is_rejected,
        ),
        async_test(
            "exams::sdk_server_error_is_reported",
            exams::sdk_server_error_is_reported,
        ),
        async_test(
            "exams::sdk_random_payloads_deserialize",
            exams::sdk_random_payloads_deserialize,
        ),
        async_test(
            "job_offers::sdk_get_listed_offers",
            job_offers::sdk_get_listed_offers,
        ),
        async_test(
            "job_offers::sdk_requires_login",
            job_offers::sdk_requires_login,
        ),
        async_test(
            "job_offers::sdk_bad_request_is_rejected",
            job_offers::sdk_bad_request_is_rejected,
        ),
        async_test(
            "job_offers::sdk_server_error_is_reported",
            job_offers::sdk_server_error_is_reported,
        ),
        async_test(
            "job_offers::sdk_random_payloads_deserialize",
            job_offers::sdk_random_payloads_deserialize,
        ),
        async_test(
            "lectures::sdk_list_maps_spec_examples",
            lectures::sdk_list_maps_spec_examples,
        ),
        async_test(
            "lectures::sdk_filters_are_accepted",
            lectures::sdk_filters_are_accepted,
        ),
        async_test("lectures::sdk_requires_login", lectures::sdk_requires_login),
        async_test(
            "lectures::sdk_bad_request_is_rejected",
            lectures::sdk_bad_request_is_rejected,
        ),
        async_test(
            "lectures::sdk_server_error_is_reported",
            lectures::sdk_server_error_is_reported,
        ),
        async_test(
            "lectures::sdk_random_payloads_deserialize",
            lectures::sdk_random_payloads_deserialize,
        ),
        async_test(
            "news::sdk_list_maps_spec_examples",
            news::sdk_list_maps_spec_examples,
        ),
        async_test(
            "news::sdk_get_maps_spec_example",
            news::sdk_get_maps_spec_example,
        ),
        async_test("news::sdk_get_listed_news", news::sdk_get_listed_news),
        async_test("news::sdk_requires_login", news::sdk_requires_login),
        async_test(
            "news::sdk_bad_request_is_rejected",
            news::sdk_bad_request_is_rejected,
        ),
        async_test(
            "news::sdk_server_error_is_reported",
            news::sdk_server_error_is_reported,
        ),
        async_test(
            "news::sdk_random_payloads_deserialize",
            news::sdk_random_payloads_deserialize,
        ),
        async_test(
            "offering::sdk_get_maps_spec_examples",
            offering::sdk_get_maps_spec_examples,
        ),
        async_test(
            "offering::sdk_ids_are_accepted_downstream",
            offering::sdk_ids_are_accepted_downstream,
        ),
        async_test(
            "offering::sdk_path_segments_are_encoded",
            offering::sdk_path_segments_are_encoded,
        ),
        async_test(
            "offering::sdk_year_is_accepted",
            offering::sdk_year_is_accepted,
        ),
        async_test("offering::sdk_requires_login", offering::sdk_requires_login),
        async_test(
            "offering::sdk_bad_request_is_rejected",
            offering::sdk_bad_request_is_rejected,
        ),
        async_test(
            "offering::sdk_server_error_is_reported",
            offering::sdk_server_error_is_reported,
        ),
        async_test(
            "offering::sdk_random_payloads_deserialize",
            offering::sdk_random_payloads_deserialize,
        ),
        async_test(
            "people::sdk_search_maps_spec_examples",
            people::sdk_search_maps_spec_examples,
        ),
        async_test(
            "people::sdk_get_maps_spec_example",
            people::sdk_get_maps_spec_example,
        ),
        async_test(
            "people::sdk_get_searched_people",
            people::sdk_get_searched_people,
        ),
        async_test(
            "people::sdk_teacher_ids_are_accepted",
            people::sdk_teacher_ids_are_accepted,
        ),
        async_test(
            "people::sdk_picture_returns_bytes",
            people::sdk_picture_returns_bytes,
        ),
        async_test(
            "people::sdk_missing_picture_is_not_found",
            people::sdk_missing_picture_is_not_found,
        ),
        async_test("people::sdk_requires_login", people::sdk_requires_login),
        async_test(
            "people::sdk_bad_request_is_rejected",
            people::sdk_bad_request_is_rejected,
        ),
        async_test(
            "people::sdk_server_error_is_reported",
            people::sdk_server_error_is_reported,
        ),
        async_test(
            "people::sdk_random_payloads_deserialize",
            people::sdk_random_payloads_deserialize,
        ),
        async_test(
            "student::sdk_career_maps_spec_example",
            student::sdk_career_maps_spec_example,
        ),
        async_test(
            "student::sdk_grades_map_spec_examples",
            student::sdk_grades_map_spec_examples,
        ),
        async_test(
            "student::sdk_provisional_grades_map_spec_examples",
            student::sdk_provisional_grades_map_spec_examples,
        ),
        async_test(
            "student::sdk_deadlines_map_spec_example",
            student::sdk_deadlines_map_spec_example,
        ),
        async_test(
            "student::sdk_deadlines_range_is_accepted",
            student::sdk_deadlines_range_is_accepted,
        ),
        async_test(
            "student::sdk_guides_map_spec_examples",
            student::sdk_guides_map_spec_examples,
        ),
        async_test(
            "student::sdk_unread_emails_map_spec_example",
            student::sdk_unread_emails_map_spec_example,
        ),
        async_test(
            "student::sdk_messages_map_spec_examples",
            student::sdk_messages_map_spec_examples,
        ),
        async_test(
            "student::sdk_notifications_map_spec_examples",
            student::sdk_notifications_map_spec_examples,
        ),
        async_test(
            "student::sdk_notification_preferences_map_spec_examples",
            student::sdk_notification_preferences_map_spec_examples,
        ),
        async_test(
            "student::sdk_listed_ids_are_accepted",
            student::sdk_listed_ids_are_accepted,
        ),
        async_test(
            "student::sdk_preferences_are_accepted",
            student::sdk_preferences_are_accepted,
        ),
        async_test("student::sdk_requires_login", student::sdk_requires_login),
        async_test(
            "student::sdk_bad_request_is_rejected",
            student::sdk_bad_request_is_rejected,
        ),
        async_test(
            "student::sdk_server_error_is_reported",
            student::sdk_server_error_is_reported,
        ),
        async_test(
            "student::sdk_random_payloads_deserialize",
            student::sdk_random_payloads_deserialize,
        ),
        async_test(
            "surveys::sdk_list_maps_spec_example",
            surveys::sdk_list_maps_spec_example,
        ),
        async_test("surveys::sdk_requires_login", surveys::sdk_requires_login),
        async_test(
            "surveys::sdk_bad_request_is_rejected",
            surveys::sdk_bad_request_is_rejected,
        ),
        async_test(
            "surveys::sdk_server_error_is_reported",
            surveys::sdk_server_error_is_reported,
        ),
        async_test(
            "surveys::sdk_random_payloads_deserialize",
            surveys::sdk_random_payloads_deserialize,
        ),
        async_test(
            "courses::sdk_get_listed_courses",
            courses::sdk_get_listed_courses,
        ),
        async_test(
            "courses::sdk_notices_map_spec_example",
            courses::sdk_notices_map_spec_example,
        ),
        async_test(
            "courses::notice_without_visible_until_and_status_deserializes",
            courses::notice_without_visible_until_and_status_deserializes,
        ),
        async_test(
            "courses::sdk_get_maps_spec_example",
            courses::sdk_get_maps_spec_example,
        ),
        async_test(
            "courses::sdk_files_map_spec_example",
            courses::sdk_files_map_spec_example,
        ),
        async_test(
            "courses::sdk_assignments_map_spec_example",
            courses::sdk_assignments_map_spec_example,
        ),
        async_test(
            "courses::sdk_guide_maps_spec_example",
            courses::sdk_guide_maps_spec_example,
        ),
        async_test(
            "courses::sdk_next_lecture_maps_spec_example",
            courses::sdk_next_lecture_maps_spec_example,
        ),
        async_test(
            "courses::sdk_virtual_classrooms_map_spec_example",
            courses::sdk_virtual_classrooms_map_spec_example,
        ),
        async_test(
            "courses::sdk_virtual_classrooms_live_filter_is_accepted",
            courses::sdk_virtual_classrooms_live_filter_is_accepted,
        ),
        async_test(
            "courses::sdk_video_lectures_are_accepted",
            courses::sdk_video_lectures_are_accepted,
        ),
        async_test(
            "courses::sdk_download_file_returns_bytes",
            courses::sdk_download_file_returns_bytes,
        ),
        async_test(
            "courses::sdk_download_file_id_is_encoded",
            courses::sdk_download_file_id_is_encoded,
        ),
        async_test(
            "courses::sdk_download_missing_file_is_not_found",
            courses::sdk_download_missing_file_is_not_found,
        ),
        async_test(
            "courses::sdk_upload_assignment",
            courses::sdk_upload_assignment,
        ),
        async_test(
            "courses::sdk_upload_assignment_without_extension",
            courses::sdk_upload_assignment_without_extension,
        ),
        async_test(
            "courses::sdk_upload_missing_file_is_io_error",
            courses::sdk_upload_missing_file_is_io_error,
        ),
        async_test(
            "courses::sdk_withdraw_and_restore_assignment",
            courses::sdk_withdraw_and_restore_assignment,
        ),
        async_test(
            "courses::sdk_request_assignment_removal",
            courses::sdk_request_assignment_removal,
        ),
        async_test(
            "courses::sdk_update_preferences",
            courses::sdk_update_preferences,
        ),
        async_test("courses::sdk_requires_login", courses::sdk_requires_login),
        async_test(
            "courses::sdk_bad_request_is_rejected",
            courses::sdk_bad_request_is_rejected,
        ),
        async_test(
            "courses::sdk_server_error_is_reported",
            courses::sdk_server_error_is_reported,
        ),
        async_test(
            "courses::sdk_random_payloads_deserialize",
            courses::sdk_random_payloads_deserialize,
        ),
        async_test("auth::login_stores_session", auth::login_stores_session),
        async_test(
            "auth::login_again_while_logged_in",
            auth::login_again_while_logged_in,
        ),
        async_test(
            "auth::sso_login_stores_session",
            auth::sso_login_stores_session,
        ),
        async_test(
            "auth::protected_route_without_login_is_unauthorized",
            auth::protected_route_without_login_is_unauthorized,
        ),
        async_test(
            "auth::token_is_sent_after_login",
            auth::token_is_sent_after_login,
        ),
        async_test("auth::logout_clears_session", auth::logout_clears_session),
        async_test(
            "auth::logout_without_session_is_noop",
            auth::logout_without_session_is_noop,
        ),
        async_test(
            "auth::login_server_error_is_reported",
            auth::login_server_error_is_reported,
        ),
        async_test(
            "auth::login_bad_request_is_rejected",
            auth::login_bad_request_is_rejected,
        ),
        async_test(
            "auth::login_with_custom_device",
            auth::login_with_custom_device,
        ),
        async_test(
            "auth::login_without_device_info_is_rejected",
            auth::login_without_device_info_is_rejected,
        ),
        async_test(
            "auth::random_login_payloads_deserialize",
            auth::random_login_payloads_deserialize,
        ),
        async_test(
            "mfa::pending_challenge_maps_spec_example",
            mfa::pending_challenge_maps_spec_example,
        ),
        async_test(
            "mfa::enrol_then_approve_and_decline",
            mfa::enrol_then_approve_and_decline,
        ),
        async_test(
            "mfa::restored_key_answers_only_its_challenges",
            mfa::restored_key_answers_only_its_challenges,
        ),
        async_test("mfa::mfa_requires_login", mfa::mfa_requires_login),
        async_test(
            "mfa::random_payloads_are_handled",
            mfa::random_payloads_are_handled,
        ),
        async_test("auth::sso_redirect_logs_in", auth::sso_redirect_login),
        async_test(
            "auth::restored_session_is_used",
            auth::restored_session_is_used,
        ),
        async_test(
            "auth::restored_session_replaces_and_logs_out",
            auth::restored_session_replaces_and_logs_out,
        ),
        async_test(
            "service_link::links_are_browser_urls",
            service_link::links_are_browser_urls,
        ),
        async_test(
            "service_link::live_class_id_is_encoded",
            service_link::live_class_id_is_encoded,
        ),
        async_test(
            "service_link::links_require_login",
            service_link::links_require_login,
        ),
        async_test(
            "service_link::random_payloads_deserialize",
            service_link::random_payloads_deserialize,
        ),
    ]
}

fn main() {
    let args = Arguments::from_args();

    if args.list {
        libtest_mimic::run(&args, tests()).exit();
    }

    let server = match server::MockServer::start() {
        Ok(server) => server,
        Err(e) => {
            eprintln!("mock: {e:#}");
            std::process::exit(101);
        }
    };
    config::set_base_url(server.base_url());

    let conclusion = libtest_mimic::run(&args, tests());

    // `exit` skips destructors: stop Prism first
    drop(server);
    conclusion.exit();
}

fn async_test<F, Fut>(name: &'static str, test: F) -> Trial
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = ()>,
{
    Trial::test(name, move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        rt.block_on(test());
        Ok(())
    })
}
