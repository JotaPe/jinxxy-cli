//! Build and send requests to the Jinxxy Creator API.

/// Build HTTP requests and read JSON responses.
pub use jinxxy_api as api;
/// Save and read API keys from the operating system credential store.
pub mod auth;
/// Read command arguments and turn them into API requests.
pub mod cli;
pub mod output;
