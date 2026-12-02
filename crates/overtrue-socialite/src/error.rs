use thiserror::Error;

/// Errors raised by framework-agnostic Socialite helpers (not Laravel HTTP errors).
#[derive(Debug, Error)]
pub enum Error {
    /// The response body could not be parsed as JSON.
    #[error("invalid JSON from the provider: {0}")]
    InvalidJson(String),
    /// A required field was missing from the provider response.
    #[error("missing required field `{field}` in the provider response")]
    MissingField {
        /// Name of the missing field.
        field: &'static str,
    },
    /// The provider returned an error payload.
    #[error("provider error {code}: {message}")]
    ProviderApi {
        /// Provider error code, such as WeChat `errcode`.
        code: i64,
        /// Human-readable message.
        message: String,
    },
    /// URL construction failed.
    #[error("invalid URL: {0}")]
    Url(String),
}
