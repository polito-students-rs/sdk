pub type Result<T> = std::result::Result<T, ApiError>;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("authentication required or expired token")]
    Unauthorized,
    #[error("resource not found")]
    NotFound,
    #[error("request rejected {status}: {message}")]
    Rejected { status: u16, message: String },
    #[error("server error {status}: {message}")]
    Server { status: u16, message: String },
    #[error("unexpected payload from API's response: {0}")]
    Malformed(String),
    #[error("transport error")]
    Transport(#[from] reqwest::Error),
    #[error("middleware error: {0}")]
    Middleware(String),
    #[error("I/O error")]
    Io(#[from] std::io::Error),
    #[error("invalid base path {0:?}: expected an absolute http(s) URL")]
    InvalidBasePath(String),
    /// The token is not echoed: it is a credential.
    #[error("invalid session token: empty or not a valid header value")]
    InvalidSessionToken,
    #[error("invalid MFA key")]
    InvalidMfaKey,
    #[error("failed to sign the MFA challenge")]
    FailedMfaSignature,
    #[error("MFA challenge belongs to another authenticator")]
    MfaDifferentSerial,
    #[error("MFA answer not accepted by the server")]
    MfaValidationFailed,
    #[error("system random number generator unavailable")]
    RandomUnavailable,
    /// The redirect carries the SSO key: no details.
    #[error("invalid SSO redirect")]
    InvalidSsoRedirect,
}

impl From<reqwest_middleware::Error> for ApiError {
    fn from(e: reqwest_middleware::Error) -> Self {
        match e {
            reqwest_middleware::Error::Reqwest(e) => Self::Transport(e),
            reqwest_middleware::Error::Middleware(e) => Self::Middleware(format!("{e:#}")),
        }
    }
}

/// Collapses the per-endpoint errors of a generated crate into [`ApiError`].
/// Every `polito-api-*` crate has its own `Error` type.
macro_rules! from_generated_error {
    ($($krate:ident),+ $(,)?) => {$(
        impl<T> From<$krate::apis::Error<T>> for ApiError {
            fn from(e: $krate::apis::Error<T>) -> Self {
                use $krate::apis::Error;
                match e {
                    Error::Reqwest(e) => Self::Transport(e),
                    Error::ReqwestMiddleware(e) => e.into(),
                    Error::Serde(e) => Self::Malformed(e.to_string()),
                    Error::Io(e) => Self::Io(e),
                    Error::ResponseError(r) => Self::from_response(r.status.as_u16(), r.content),
                }
            }
        }
    )+};
}

from_generated_error!(polito_api_auth, polito_api_students);

impl ApiError {
    fn from_response(status: u16, message: String) -> Self {
        match status {
            401 => Self::Unauthorized,
            404 => Self::NotFound,
            500..=599 => Self::Server { status, message },
            _ => Self::Rejected { status, message },
        }
    }
}
