// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! A classified error for GoDaddy calls.
//!
//! The generated methods return `progenitor_client::Error<types::Error>`.
//! `GoDaddyError` sorts that into the cases a caller acts on: access denied
//! (401 and 403, which GoDaddy also returns when an account has no API
//! access), rate limited (429), other API errors, and everything else.

use std::{fmt, time::Duration};

use progenitor_client::Error as RawError;
use reqwest::{StatusCode, header::RETRY_AFTER};

/// What the error bodies of both API versions have in common.
pub trait ApiErrorBody {
    /// GoDaddy's short error identifier, such as `UNABLE_TO_AUTHENTICATE`.
    fn code(&self) -> &str;
    /// The human-readable description, when there is one.
    fn message(&self) -> Option<&str>;
    /// Seconds to wait before retrying (429 bodies).
    fn retry_after_sec(&self) -> Option<i64>;
}

/// A failed GoDaddy call, sorted by what the caller can do about it.
#[derive(Debug)]
#[non_exhaustive]
pub enum GoDaddyError<E> {
    /// 401 or 403. The token is missing, wrong or expired, it lacks the
    /// scope, or GoDaddy does not allow API access for this account.
    AccessDenied {
        /// 401 or 403.
        status: StatusCode,
        /// GoDaddy's error body, when it sent one.
        body: Option<E>,
    },
    /// 429: too many requests.
    RateLimited {
        /// How long GoDaddy asks to wait, from the body or the
        /// `Retry-After` header.
        retry_after: Option<Duration>,
        /// GoDaddy's error body, when it sent one.
        body: Option<E>,
    },
    /// Any other documented error response (400, 404, 409, 422, 5xx...).
    Api {
        /// The response status.
        status: StatusCode,
        /// GoDaddy's error body.
        body: E,
    },
    /// Transport failures, undocumented responses and bodies that did not
    /// parse, as the generated client reported them.
    Other(RawError<E>),
}

impl<E> GoDaddyError<E> {
    /// The HTTP status, when the error came from a response.
    pub fn status(&self) -> Option<StatusCode> {
        match self {
            Self::AccessDenied { status, .. } | Self::Api { status, .. } => Some(*status),
            Self::RateLimited { .. } => Some(StatusCode::TOO_MANY_REQUESTS),
            Self::Other(e) => e.status(),
        }
    }

    /// True for 401 and 403.
    pub fn is_access_denied(&self) -> bool {
        matches!(self, Self::AccessDenied { .. })
    }

    /// GoDaddy's error body, when there is one.
    pub fn body(&self) -> Option<&E> {
        match self {
            Self::AccessDenied { body, .. } | Self::RateLimited { body, .. } => body.as_ref(),
            Self::Api { body, .. } => Some(body),
            Self::Other(_) => None,
        }
    }
}

fn header_retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    headers
        .get(RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()
        .map(Duration::from_secs)
}

impl<E: ApiErrorBody> From<RawError<E>> for GoDaddyError<E> {
    fn from(err: RawError<E>) -> Self {
        match err {
            RawError::ErrorResponse(rv) => {
                let status = rv.status();
                let from_header = header_retry_after(rv.headers());
                let body = rv.into_inner();
                match status {
                    StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Self::AccessDenied {
                        status,
                        body: Some(body),
                    },
                    StatusCode::TOO_MANY_REQUESTS => Self::RateLimited {
                        retry_after: body
                            .retry_after_sec()
                            .and_then(|s| u64::try_from(s).ok())
                            .map(Duration::from_secs)
                            .or(from_header),
                        body: Some(body),
                    },
                    _ => Self::Api { status, body },
                }
            }
            RawError::UnexpectedResponse(resp) => match resp.status() {
                status @ (StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => {
                    Self::AccessDenied { status, body: None }
                }
                StatusCode::TOO_MANY_REQUESTS => Self::RateLimited {
                    retry_after: header_retry_after(resp.headers()),
                    body: None,
                },
                _ => Self::Other(RawError::UnexpectedResponse(resp)),
            },
            RawError::Custom(text) => {
                if let Some(code) = text.strip_prefix(crate::hooks::ACCESS_DENIED) {
                    let status = code
                        .parse::<u16>()
                        .ok()
                        .and_then(|c| StatusCode::from_u16(c).ok())
                        .unwrap_or(StatusCode::FORBIDDEN);
                    Self::AccessDenied { status, body: None }
                } else if let Some(wait) = text.strip_prefix(crate::hooks::RATE_LIMITED) {
                    Self::RateLimited {
                        retry_after: wait.parse::<u64>().ok().map(Duration::from_secs),
                        body: None,
                    }
                } else {
                    Self::Other(RawError::Custom(text))
                }
            }
            other => Self::Other(other),
        }
    }
}

fn describe<E: ApiErrorBody>(f: &mut fmt::Formatter<'_>, body: Option<&E>) -> fmt::Result {
    if let Some(body) = body {
        write!(f, " [{}", body.code())?;
        if let Some(message) = body.message() {
            write!(f, ": {message}")?;
        }
        f.write_str("]")?;
    }
    Ok(())
}

impl<E: ApiErrorBody> fmt::Display for GoDaddyError<E>
where
    RawError<E>: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AccessDenied { status, body } => {
                write!(
                    f,
                    "GoDaddy denied access ({status}): check the token and its scopes; \
                     GoDaddy also refuses API access on some accounts"
                )?;
                describe(f, body.as_ref())
            }
            Self::RateLimited { retry_after, body } => {
                f.write_str("GoDaddy rate limit reached")?;
                if let Some(wait) = retry_after {
                    write!(f, ", retry after {}s", wait.as_secs())?;
                }
                describe(f, body.as_ref())
            }
            Self::Api { status, body } => {
                write!(f, "GoDaddy API error ({status})")?;
                describe(f, Some(body))
            }
            Self::Other(e) => write!(f, "GoDaddy request failed: {e}"),
        }
    }
}

impl<E: ApiErrorBody + fmt::Debug> std::error::Error for GoDaddyError<E> where
    RawError<E>: fmt::Display
{
}
