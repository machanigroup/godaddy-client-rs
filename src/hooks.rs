// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The post-response check behind the `ClientHooks` impls in `v1` and `v2`.
//!
//! GoDaddy's error bodies are JSON, but a gateway in front of the API can
//! answer 401, 403 or 429 with a plain-text or HTML body. progenitor would
//! then report a body that did not parse, with no status. This hook stops
//! such responses first and reports them as `Error::Custom` with a marker
//! that `GoDaddyError` turns back into `AccessDenied` or `RateLimited`.

use reqwest::{
    StatusCode,
    header::{CONTENT_TYPE, HeaderMap, RETRY_AFTER},
};

pub(crate) const ACCESS_DENIED: &str = "godaddy-client:access-denied:";
pub(crate) const RATE_LIMITED: &str = "godaddy-client:rate-limited:";

fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("json"))
}

pub(crate) fn check_status(result: &reqwest::Result<reqwest::Response>) -> Result<(), String> {
    let Ok(response) = result else { return Ok(()) };
    if is_json(response.headers()) {
        return Ok(());
    }
    match response.status() {
        s @ (StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => {
            Err(format!("{ACCESS_DENIED}{}", s.as_u16()))
        }
        StatusCode::TOO_MANY_REQUESTS => {
            let wait = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<u64>().ok())
                .map(|s| s.to_string())
                .unwrap_or_default();
            Err(format!("{RATE_LIMITED}{wait}"))
        }
        _ => Ok(()),
    }
}
