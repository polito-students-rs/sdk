//! Bookings: topics and their slots and seats, and the user's own bookings.

mod models;

pub use models::{
    Booking, BookingLocationCheck, BookingPhysicalPlaceRef, BookingPlaceRef, BookingSeat,
    BookingSeatCell, BookingSeatStatus, BookingSeats, BookingSeatsRow, BookingSlot,
    BookingSlotLocation, BookingSubtopic, BookingSubtopicAllOfRequirements, BookingTopic,
    BookingTopicOverview, BookingVirtualPlaceRef,
};

use chrono::NaiveDate;
use polito_api_students::models::{CreateBookingRequest, UpdateBookingRequest};

use crate::client::PolitoClient;
use crate::error::Result;

/// Booking endpoints, obtained from [`PolitoClient::bookings`].
pub struct Bookings<'a> {
    client: &'a PolitoClient,
}

impl<'a> Bookings<'a> {
    pub(crate) fn new(client: &'a PolitoClient) -> Self {
        Self { client }
    }

    /// Topics the user can book, each with its subtopics.
    pub async fn topics(&self) -> Result<Vec<BookingTopic>> {
        let response = self
            .client
            .bookings_api
            .booking_topics_get_booking_topics()
            .await?;
        Ok(response.data)
    }

    /// Slots of a subtopic ([`BookingTopic::subtopics`]) between `from` and
    /// `to`, both included. When omitted, the server uses Monday and Sunday
    /// of the current week.
    ///
    /// The server answers 500 ([`crate::ApiError::Server`]) for a topic that
    /// has subtopics.
    pub async fn slots(
        &self,
        topic_id: &str,
        from: Option<NaiveDate>,
        to: Option<NaiveDate>,
    ) -> Result<Vec<BookingSlot>> {
        let response = self
            .client
            .bookings_api
            .booking_topics_get_booking_slots(topic_id, from, to)
            .await?;
        Ok(response.data)
    }

    /// Seat map of a slot, see [`BookingSlot::has_seat_selection`].
    pub async fn seats(&self, topic_id: &str, slot_id: i32) -> Result<BookingSeats> {
        let response = self
            .client
            .bookings_api
            .booking_topics_get_booking_seats(topic_id, &slot_id.to_string())
            .await?;
        Ok(*response.data)
    }

    /// Bookings of the current user.
    pub async fn list(&self) -> Result<Vec<Booking>> {
        let response = self
            .client
            .bookings_api
            .bookings_management_get_bookings()
            .await?;
        Ok(response.data)
    }

    /// Books a slot. `seat_id` comes from [`Bookings::seats`] and is needed
    /// only for slots with seat selection.
    pub async fn create(&self, slot_id: i32, seat_id: Option<i32>) -> Result<()> {
        let request = CreateBookingRequest {
            seat_id,
            ..CreateBookingRequest::new(slot_id)
        };
        self.client
            .bookings_api
            .bookings_management_create_booking(request)
            .await?;
        Ok(())
    }

    /// Cancels a booking, allowed until [`Booking::cancelable_until`].
    pub async fn delete(&self, booking_id: i32) -> Result<()> {
        self.client
            .bookings_api
            .bookings_management_delete_booking(booking_id)
            .await?;
        Ok(())
    }

    /// Sets whether the user confirmed being on site, for bookings with
    /// [`Booking::location_check`] enabled.
    pub async fn set_location_checked(&self, booking_id: i32, checked: bool) -> Result<()> {
        self.client
            .bookings_api
            .bookings_management_update_booking(booking_id, UpdateBookingRequest::new(checked))
            .await?;
        Ok(())
    }
}
