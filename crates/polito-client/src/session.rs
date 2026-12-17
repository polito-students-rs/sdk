//! Authenticated session and the store shared with the HTTP middleware.

use std::fmt;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use http::HeaderValue;
use polito_api_auth::models::Identity;

use crate::error::{ApiError, Result};

/// Identity returned by login / switch career.
///
/// Wraps the generated [`Identity`] without exposing it: a change in the spec
/// stays behind these accessors instead of breaking the SDK public API.
#[derive(Clone, PartialEq)]
pub struct Session {
    identity: Identity,
}

impl Session {
    pub(crate) fn from_identity(identity: Identity) -> Self {
        Self { identity }
    }

    /// Rebuilds a session saved by the caller (from [`Session::username`],
    /// [`Session::kind`], [`Session::client_id`] and [`Session::token`]), to
    /// resume it with [`crate::auth::Auth::restore`] without logging in again.
    ///
    /// Nothing is sent to the server: an expired or revoked token shows up as
    /// [`ApiError::Unauthorized`] on the first protected request. A token that
    /// is empty or cannot be sent in a header is rejected with
    /// [`ApiError::InvalidSessionToken`].
    pub fn restore(
        username: impl Into<String>,
        kind: impl Into<String>,
        client_id: impl Into<String>,
        token: impl Into<String>,
    ) -> Result<Self> {
        let token = token.into();
        if token.is_empty() || HeaderValue::from_str(&format!("Bearer {token}")).is_err() {
            return Err(ApiError::InvalidSessionToken);
        }
        Ok(Self::from_identity(Identity::new(
            username.into(),
            kind.into(),
            client_id.into(),
            token,
        )))
    }

    pub fn username(&self) -> &str {
        &self.identity.username
    }

    /// Identity type as reported by the API (e.g. student).
    pub fn kind(&self) -> &str {
        &self.identity.r#type
    }

    pub fn client_id(&self) -> &str {
        &self.identity.client_id
    }

    pub fn token(&self) -> &str {
        &self.identity.token
    }
}

// the token never ends up in logs
impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("username", &self.username())
            .field("kind", &self.kind())
            .field("client_id", &self.client_id())
            .field("token", &"<redacted>")
            .finish()
    }
}

/// Current session, shared between the client and [`crate::middleware::AuthMiddleware`].
///
/// A poisoned lock is recovered: the data is a plain `Option<Session>` that a
/// panicking writer cannot leave half-updated.
#[derive(Clone, Default, Debug)]
pub(crate) struct SessionStore(Arc<RwLock<Option<Session>>>);

impl SessionStore {
    pub(crate) fn get(&self) -> Option<Session> {
        self.read().clone()
    }

    pub(crate) fn token(&self) -> Option<String> {
        self.read().as_ref().map(|s| s.token().to_owned())
    }

    pub(crate) fn set(&self, session: Session) {
        *self.write() = Some(session);
    }

    pub(crate) fn clear(&self) -> Option<Session> {
        self.write().take()
    }

    fn read(&self) -> RwLockReadGuard<'_, Option<Session>> {
        self.0.read().unwrap_or_else(|e| e.into_inner())
    }

    fn write(&self) -> RwLockWriteGuard<'_, Option<Session>> {
        self.0.write().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restore_keeps_the_saved_fields() {
        let saved = Session::from_identity(Identity::new(
            "s123456".to_owned(),
            "student".to_owned(),
            "client".to_owned(),
            "token".to_owned(),
        ));

        let restored = Session::restore(
            saved.username(),
            saved.kind(),
            saved.client_id(),
            saved.token(),
        )
        .expect("valid session");

        assert_eq!(restored, saved);
    }

    #[test]
    fn restore_rejects_unusable_tokens() {
        for token in ["", "line\nbreak", "nul\0"] {
            let result = Session::restore("s123456", "student", "client", token);
            assert!(
                matches!(result, Err(ApiError::InvalidSessionToken)),
                "{token:?}"
            );
        }
    }

    #[test]
    fn restored_token_is_redacted_in_debug() {
        let session =
            Session::restore("s123456", "student", "client", "secret").expect("valid session");
        assert!(!format!("{session:?}").contains("secret"));
    }
}
