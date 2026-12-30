//! API client layer: HTTP primitives, authentication, content operations, and favorites.

pub mod auth;
pub mod content;
pub mod favorites;
pub mod http_client;
pub mod requests;
pub mod response;
pub mod retrieval;
pub mod service;
pub mod service_auth;
pub mod service_state;

#[cfg(test)]
pub mod dev_server;

use tokio::runtime::Runtime;

use crate::{
    api::{auth::refresh_app_credentials, service_state::QobuzApiService},
    errors::QobuzApiError::{self, ApiErrorResponse},
};

/// Blocks on an async operation using a fresh Tokio runtime.
///
/// # Arguments
///
/// * `future` - Future resolving to the API result
///
/// # Returns
///
/// * `Result<T, QobuzApiError>` - Operation result or runtime/API error
///
/// # Errors
///
/// Returns a `QobuzApiError` if the runtime cannot start or the operation fails.
fn block_on<F, T>(future: F) -> Result<T, QobuzApiError>
where
    F: Future<Output = Result<T, QobuzApiError>>,
{
    Runtime::new()?.block_on(future)
}

/// Blocks on an async operation, refreshing credentials once on a signature error.
///
/// # Arguments
///
/// * `service` - Mutable API service used by the request and credential refresh
/// * `operation` - Operation name reported when credentials are refreshed
/// * `request` - Reusable async request borrowing the service and its arguments
///
/// # Returns
///
/// * `Result<T, QobuzApiError>` - Operation result or runtime/refresh/API error
///
/// # Errors
///
/// Returns a `QobuzApiError` if the runtime cannot start, refreshing credentials fails, or
/// either request attempt fails.
fn block_on_with_refresh<F, T>(
    service: &mut QobuzApiService,
    operation: &str,
    request: &F,
) -> Result<T, QobuzApiError>
where
    F: AsyncFn(&QobuzApiService) -> Result<T, QobuzApiError>,
{
    let rt = Runtime::new()?;
    let result = rt.block_on(request(service));

    if matches!(
        &result,
        Err(ApiErrorResponse { message, .. })
            if message.contains("Invalid Request Signature")
    ) {
        println!("Signature invalid, refreshing credentials for {operation}");
        refresh_app_credentials(service)?;
        rt.block_on(request(service))
    } else {
        result
    }
}
