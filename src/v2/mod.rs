// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The Domains API v2: `/v2/customers/{customerId}/domains...` and `/v2/domains/usage`.
//!
//! Everything in `generated` is re-exported here: [`Client`], one builder
//! method per operation, and the request and response [`types`].

#[rustfmt::skip]
mod generated;

pub use generated::*;

/// A failed v2 call, classified. `client.op().send().await.map_err(ApiError::from)`.
pub type ApiError = crate::GoDaddyError<types::Error>;

impl Client {
    /// A client for the production API that authenticates with a GoDaddy
    /// Personal Access Token.
    pub fn with_token(token: &str) -> Result<Self, crate::AuthError> {
        Self::with_token_at(crate::PRODUCTION_URL, token)
    }

    /// A client for `base_url` (a test server, for example) that
    /// authenticates with a GoDaddy Personal Access Token.
    pub fn with_token_at(base_url: &str, token: &str) -> Result<Self, crate::AuthError> {
        Ok(Self::new_with_client(base_url, crate::http_client(token)?))
    }
}

impl progenitor_client::ClientHooks for Client {
    async fn post<E>(
        &self,
        result: &reqwest::Result<reqwest::Response>,
        _info: &progenitor_client::OperationInfo,
    ) -> Result<(), progenitor_client::Error<E>> {
        crate::hooks::check_status(result).map_err(progenitor_client::Error::Custom)
    }
}

impl crate::ApiErrorBody for types::Error {
    fn code(&self) -> &str {
        &self.code
    }

    fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    fn retry_after_sec(&self) -> Option<i64> {
        self.retry_after_sec
    }
}
