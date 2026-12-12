//! Error types for the Qobuz API client.

#[cfg(test)]
pub mod diagnostics;

use std::{
    error::Error,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IoError,
    path::PathBuf,
};

use reqwest::Error as ReqwestError;

/// Credential pipeline stage that produced a [`QobuzApiError::CredentialsError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialStage {
    /// Reading credentials from the `.env` file.
    EnvFile,
    /// Locating the web player bundle URL.
    BundleUrl,
    /// Extracting the application ID.
    AppId,
    /// Extracting seed material for the application secret.
    SeedMaterial,
    /// Decoding the application secret.
    SecretDecode,
    /// Refreshing application credentials.
    Refresh,
    /// Verifying a credential proof.
    Proof,
}

/// Download pipeline stage that produced a [`QobuzApiError::DownloadError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadStage {
    /// Issuing the download HTTP request.
    Request,
    /// Downloading a playlist.
    Playlist,
    /// Downloading an artist's releases.
    ArtistReleases,
    /// Acquiring track content.
    Acquire,
    /// Resolving the download URL.
    UrlResolve,
    /// Joining a spawned download task.
    TaskJoin,
}

/// Error type for all Qobuz API operations.
///
/// Implements `Send + Sync + 'static` for use in async Tokio tasks.
#[derive(Debug)]
pub enum QobuzApiError {
    /// Authentication failure (invalid credentials, expired tokens).
    AuthenticationError {
        /// Error description.
        message: String,
        /// Numeric user ID involved in the failure, when known.
        user_id: Option<i64>,
    },
    /// HTTP request failure (network, timeout).
    HttpError(ReqwestError),
    /// I/O failure (file system, permissions).
    IoError(IoError),
    /// API returned an error response with code and message.
    ApiErrorResponse {
        /// API error code.
        code: i32,
        /// API error message.
        message: String,
        /// API error status.
        status: String,
    },
    /// Failed to parse the API response body.
    ApiResponseParseError {
        /// The content that failed to parse.
        content: String,
        /// Optional source of the parse failure.
        source_info: Option<String>,
        /// HTTP status of the response that failed to parse, when known.
        status: Option<u16>,
    },
    /// Service initialization failure.
    InitializationError {
        /// Error description.
        message: String,
        /// Whether the application ID was empty.
        empty_app_id: bool,
        /// Whether the application secret was empty.
        empty_app_secret: bool,
    },
    /// Invalid or missing credentials.
    CredentialsError {
        /// Error description.
        message: String,
        /// Pipeline stage that produced the failure.
        stage: CredentialStage,
    },
    /// Download failure (file creation, network, disk).
    DownloadError {
        /// Error description.
        message: String,
        /// Pipeline stage that produced the failure.
        stage: DownloadStage,
    },
    /// Metadata tagging failure.
    MetadataError {
        /// Error description.
        message: String,
        /// Audio file the tagging operation targeted.
        path: PathBuf,
    },
    /// Requested resource not found by ID.
    ResourceNotFoundError {
        /// Type of resource (album, artist, track, playlist).
        resource_type: String,
        /// Identifier that was not found.
        resource_id: String,
        /// HTTP status of the response, when known.
        status: Option<u16>,
    },
    /// Rate limited by the API (retries exhausted).
    RateLimitError {
        /// Error description.
        message: String,
        /// Retry attempt that produced the failure.
        attempt: u32,
    },
    /// Invalid parameter passed to an API method.
    InvalidParameterError {
        /// Error description.
        message: String,
        /// Parameter position, when known.
        position: Option<usize>,
    },
    /// Unexpected API response structure or content.
    UnexpectedApiResponseError {
        /// Error description.
        message: String,
        /// HTTP status of the unexpected response, when known.
        status: Option<u16>,
    },
    /// Download was cancelled by the user.
    Canceled,
}

impl Display for QobuzApiError {
    /// Formats the error for reporting.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::AuthenticationError { message, .. } => {
                write!(f, "Authentication failed: {message}")
            }
            Self::HttpError(error) => write!(f, "HTTP request failed: {error}"),
            Self::IoError(error) => write!(f, "I/O error: {error}"),
            Self::ApiErrorResponse { code, message, .. } => {
                write!(f, "API error {code}: {message}")
            }
            Self::ApiResponseParseError { content, .. } => {
                write!(f, "Failed to parse API response: {content}")
            }
            Self::InitializationError { message, .. } => {
                write!(f, "Service initialization failed: {message}")
            }
            Self::CredentialsError { message, .. } => {
                write!(f, "Invalid credentials: {message}")
            }
            Self::DownloadError { message, .. } => write!(f, "Download failed: {message}"),
            Self::MetadataError { message, .. } => write!(f, "Metadata error: {message}"),
            Self::ResourceNotFoundError {
                resource_type,
                resource_id,
                ..
            } => write!(f, "{resource_type} not found: {resource_id}"),
            Self::RateLimitError { message, .. } => write!(f, "Rate limited: {message}"),
            Self::InvalidParameterError { message, .. } => {
                write!(f, "Invalid parameter: {message}")
            }
            Self::UnexpectedApiResponseError { message, .. } => {
                write!(f, "Unexpected API response: {message}")
            }
            Self::Canceled => write!(f, "Download cancelled"),
        }
    }
}

impl Error for QobuzApiError {
    /// Returns the underlying request or I/O cause when present.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::HttpError(error) => Some(error),
            Self::IoError(error) => Some(error),
            Self::AuthenticationError { .. }
            | Self::ApiErrorResponse { .. }
            | Self::ApiResponseParseError { .. }
            | Self::InitializationError { .. }
            | Self::CredentialsError { .. }
            | Self::DownloadError { .. }
            | Self::MetadataError { .. }
            | Self::ResourceNotFoundError { .. }
            | Self::RateLimitError { .. }
            | Self::InvalidParameterError { .. }
            | Self::UnexpectedApiResponseError { .. }
            | Self::Canceled => None,
        }
    }

    /// Deprecated description hook; kept for the denied missing-method lint.
    fn description(&self) -> &'static str {
        "qobuz api error"
    }

    /// Deprecated cause hook; forwards to `source`.
    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}

impl From<ReqwestError> for QobuzApiError {
    /// Wraps a request failure.
    fn from(error: ReqwestError) -> Self {
        Self::HttpError(error)
    }
}

impl From<IoError> for QobuzApiError {
    /// Wraps an I/O failure.
    fn from(error: IoError) -> Self {
        Self::IoError(error)
    }
}
