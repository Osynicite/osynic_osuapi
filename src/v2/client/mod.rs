#[cfg(feature = "wasm")]
pub mod gloo;
pub(crate) mod oauth_request;
pub mod query;
#[cfg(feature = "not-wasm")]
pub mod request;
