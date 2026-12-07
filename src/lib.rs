// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! A typed Rust client for the GoDaddy Domains REST API, v1 and v2.
//!
//! The clients in [`v1`] and [`v2`] are generated with
//! [progenitor](https://github.com/oxidecomputer/progenitor) from GoDaddy's
//! published OpenAPI descriptions (see `spec/` in the repository). Each sits
//! behind a cargo feature of the same name; both are on by default.
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use godaddy_client::v1;
//!
//! let token = std::env::var("GODADDY_TOKEN")?;
//! let client = v1::Client::with_token(&token)?;
//! let domains = client.list().limit(std::num::NonZeroU64::new(10).unwrap()).send().await
//!     .map_err(v1::ApiError::from)?;
//! for domain in domains.into_inner() {
//!     println!("{} {}", domain.domain, domain.status);
//! }
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]

mod auth;
mod error;
mod hooks;

pub use auth::{AuthError, PRODUCTION_URL, http_client};
pub use error::{ApiErrorBody, GoDaddyError};
pub use progenitor_client::{Error as RawError, ResponseValue};

#[cfg(feature = "v1")]
pub mod v1;
#[cfg(feature = "v2")]
pub mod v2;
