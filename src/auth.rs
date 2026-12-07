// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! Authentication: a GoDaddy Personal Access Token sent as a bearer token.

use std::fmt;

use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};

/// The production API, the only server GoDaddy's descriptions list.
pub const PRODUCTION_URL: &str = "https://api.godaddy.com";

/// A token that could not be used to build a client.
#[derive(Debug)]
#[non_exhaustive]
pub enum AuthError {
    /// The token is empty, or has characters an HTTP header cannot carry.
    InvalidToken,
    /// The HTTP client could not be built.
    Client(reqwest::Error),
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Never echo the token itself.
            Self::InvalidToken => {
                f.write_str("the GoDaddy token is empty or not a valid header value")
            }
            Self::Client(e) => write!(f, "could not build the HTTP client: {e}"),
        }
    }
}

impl std::error::Error for AuthError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidToken => None,
            Self::Client(e) => Some(e),
        }
    }
}

/// A `reqwest::Client` that sends `Authorization: Bearer <token>` on every
/// request. The header is marked sensitive, so it is left out of debug output.
///
/// Use it with `v1::Client::new_with_client` or `v2::Client::new_with_client`
/// to choose another base URL, or to share one connection pool.
pub fn http_client(token: &str) -> Result<reqwest::Client, AuthError> {
    let token = token.trim();
    if token.is_empty() {
        return Err(AuthError::InvalidToken);
    }
    let mut value =
        HeaderValue::from_str(&format!("Bearer {token}")).map_err(|_| AuthError::InvalidToken)?;
    value.set_sensitive(true);
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, value);
    reqwest::Client::builder()
        .default_headers(headers)
        .user_agent(concat!("godaddy-client-rs/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(AuthError::Client)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_and_invalid_tokens() {
        assert!(matches!(http_client(""), Err(AuthError::InvalidToken)));
        assert!(matches!(http_client("  "), Err(AuthError::InvalidToken)));
        assert!(matches!(
            http_client("bad\ntoken"),
            Err(AuthError::InvalidToken)
        ));
    }

    #[test]
    fn display_never_contains_the_token() {
        let text = http_client("bad\nsecret-value").unwrap_err().to_string();
        assert!(!text.contains("secret-value"));
    }

    #[test]
    fn accepts_a_plain_token() {
        assert!(http_client("example-token").is_ok());
    }
}
