//! Live integration tests against the real Qobuz API.
//!
//! Run with `cargo nextest run --profile heavy --test live --features live-tests`.
//!
//! Shared setup for the live test modules lives in this parent index.

pub mod acquisition;
pub mod browse;
pub mod conformance;
pub mod login;
pub mod search;
pub mod verification;

use std::{
    collections::HashMap,
    env::{VarError::NotPresent, var},
    path::Path,
    sync::OnceLock,
};

use qobuz_api::{
    api::service_state::QobuzApiService,
    credentials::parse_env_file,
    errors::{
        CredentialStage::EnvFile,
        QobuzApiError::{self, CredentialsError, UnexpectedApiResponseError},
    },
};

/// Test support imports macro for integration tests.
#[macro_export]
macro_rules! test_support_imports {
    () => {
        use qobuz_api::api::content::records::{Album, Artist, Playlist, Track};
    };
}

/// Parsed `.env` file contents, cached for the lifetime of the process.
static ENV_MAP: OnceLock<HashMap<String, String>> = OnceLock::new();

/// Global logging guard, ensures logging is initialized exactly once.
static LOG_GUARD: OnceLock<()> = OnceLock::new();

/// Search keywords for search tests, initialized once from environment variables.
static TEST_KEYWORDS: OnceLock<TestKeywords> = OnceLock::new();

/// Search keywords for integration tests, configurable via `.env`.
#[derive(Debug)]
pub struct TestKeywords {
    /// Album search query #1.
    pub album_query_1: String,
    /// Album search query #2.
    pub album_query_2: String,
    /// Artist search query #1.
    pub artist_query_1: String,
    /// Artist search query #2.
    pub artist_query_2: String,
    /// Track search query #1.
    pub track_query_1: String,
    /// Track search query #2.
    pub track_query_2: String,
    /// Playlist search query #1.
    pub playlist_query_1: String,
    /// Catalog search query.
    pub catalog_query: String,
    /// Pagination search query.
    pub pagination_query: String,
}

impl TestKeywords {
    /// Creates a `TestKeywords` instance from environment variables.
    ///
    /// # Returns
    ///
    /// A `TestKeywords` with values from `.env` or defaults.
    fn from_env() -> Self {
        let env = load_env_file();

        Self {
            album_query_1: env_var_or(
                env,
                "TEST_SEARCH_ALBUM_QUERY_1",
                "The Dark Side of the Moon Pink Floyd",
            ),
            album_query_2: env_var_or(env, "TEST_SEARCH_ALBUM_QUERY_2", "Kind of Blue Miles Davis"),
            artist_query_1: env_var_or(env, "TEST_SEARCH_ARTIST_QUERY_1", "Pink Floyd"),
            artist_query_2: env_var_or(env, "TEST_SEARCH_ARTIST_QUERY_2", "Miles Davis"),
            track_query_1: env_var_or(
                env,
                "TEST_SEARCH_TRACK_QUERY_1",
                "Comfortably Numb Pink Floyd",
            ),
            track_query_2: env_var_or(env, "TEST_SEARCH_TRACK_QUERY_2", "So What Miles Davis"),
            playlist_query_1: env_var_or(env, "TEST_SEARCH_PLAYLIST_QUERY_1", "jazz classics"),
            catalog_query: env_var_or(env, "TEST_SEARCH_CATALOG_QUERY", "0190244849000"),
            pagination_query: env_var_or(env, "TEST_SEARCH_PAGINATION_QUERY", "Pink Floyd"),
        }
    }
}

/// Returns the test keywords from environment variables.
///
/// # Returns
///
/// A static reference to `TestKeywords` with values from `.env` or defaults.
pub fn get_test_keywords() -> &'static TestKeywords {
    TEST_KEYWORDS.get_or_init(TestKeywords::from_env)
}

/// Loads and caches environment variables from `.env` file if present.
///
/// # Returns
///
/// A static reference to the cached environment map.
pub fn load_env_file() -> &'static HashMap<String, String> {
    ENV_MAP.get_or_init(|| {
        let env_path = Path::new(".env");
        if !env_path.exists() {
            return HashMap::new();
        }

        match parse_env_file(env_path) {
            Ok(pairs) => pairs.into_iter().collect(),
            Err(e) => {
                eprintln!("ERROR: Failed to load .env: {e}");
                HashMap::new()
            }
        }
    })
}

/// Reads an environment variable from the cached `.env` file, falling back to
/// process environment variables, then to a default.
fn env_var_or(map: &HashMap<String, String>, key: &str, default: &str) -> String {
    if let Some(value) = map.get(key) {
        return value.clone();
    }
    var(key).unwrap_or_else(|_| default.to_string())
}

/// Loads and caches the `.env` file at `path`, returning an error on I/O failure.
///
/// # Arguments
///
/// * `path` - Path to the `.env` file.
///
/// # Returns
///
/// The parsed `.env` map.
fn load_env_file_at(path: &Path) -> Result<HashMap<String, String>, QobuzApiError> {
    parse_env_file(path)
        .map(|pairs| pairs.into_iter().collect())
        .map_err(|e| CredentialsError {
            message: format!("Failed to parse .env: {e}"),
            stage: EnvFile,
        })
}

/// Checks a live-test precondition, producing a typed error on failure.
///
/// # Arguments
///
/// * `condition` - Precondition that must be true to continue.
/// * `message` - Context describing what was expected when `condition` is false.
///
/// # Returns
///
/// `Ok(())` if `condition` is true, otherwise `Err` with the given context.
///
/// # Errors
///
/// Fails with `UnexpectedApiResponseError` carrying `message` if `condition` is false.
pub fn require(condition: bool, message: String) -> Result<(), QobuzApiError> {
    if !condition {
        return Err(UnexpectedApiResponseError {
            message,
            status: None,
        });
    }
    Ok(())
}

/// Initializes logging for tests.
pub fn init_logging() {
    let () = LOG_GUARD.get_or_init(|| {
        println!("live test logging initialized");
    });
}

/// Validates that user credentials exist in the environment.
///
/// Loads the `.env` file and checks for either email/password or user ID/token credentials.
///
/// # Returns
///
/// The parsed `.env` map if valid credentials are found.
///
/// # Errors
///
/// Returns a `QobuzApiError` if no `.env` file exists or no valid credential pair is found.
pub fn ensure_env_credentials() -> Result<HashMap<String, String>, QobuzApiError> {
    let env_path = Path::new(".env");

    if !env_path.exists() {
        return Err(CredentialsError {
            message: "No .env file found. Copy .env.example to .env and fill in your Qobuz \
                      credentials. Set either QOBUZ_EMAIL + QOBUZ_PASSWORD or QOBUZ_USER_ID + \
                      QOBUZ_USER_AUTH_TOKEN."
                .to_string(),
            stage: EnvFile,
        });
    }

    let env_map = load_env_file_at(env_path)?;

    let email = env_map
        .get("QOBUZ_EMAIL")
        .or_else(|| env_map.get("QOBUZ_USERNAME"))
        .cloned();
    let password = env_map.get("QOBUZ_PASSWORD").cloned();
    let user_id = env_map.get("QOBUZ_USER_ID").cloned();
    let user_auth_token = env_map.get("QOBUZ_USER_AUTH_TOKEN").cloned();

    let has_email_auth = email.is_some() && password.is_some();
    let has_token_auth = user_id.is_some() && user_auth_token.is_some();

    if !has_email_auth && !has_token_auth {
        return Err(CredentialsError {
            message: "No user credentials in .env. Provide one of: QOBUZ_EMAIL (or \
                      QOBUZ_USERNAME) + QOBUZ_PASSWORD or QOBUZ_USER_ID + QOBUZ_USER_AUTH_TOKEN"
                .to_string(),
            stage: EnvFile,
        });
    }

    if email.is_some() && password.is_none() {
        return Err(CredentialsError {
            message: "QOBUZ_EMAIL is set but QOBUZ_PASSWORD is missing in .env".to_string(),
            stage: EnvFile,
        });
    }

    Ok(env_map)
}

/// Creates an authenticated Qobuz API service.
///
/// # Returns
///
/// An authenticated service if credentials are valid.
///
/// # Errors
///
/// Returns a `QobuzApiError` if credentials are missing or authentication fails.
pub fn create_authenticated_service() -> Result<QobuzApiService, QobuzApiError> {
    let env_map = ensure_env_credentials()?;

    let mut service = QobuzApiService::new()?;
    service.authenticate_with_env_from(|key| env_map.get(key).cloned().ok_or(NotPresent))?;
    Ok(service)
}
