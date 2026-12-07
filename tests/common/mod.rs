// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! Shared helpers: a local mock server and the recorded fixtures.
#![allow(dead_code)]

use wiremock::ResponseTemplate;

/// The test token. Not a real credential.
pub const TOKEN: &str = "test-token-not-real";

/// A recorded response body from tests/fixtures.
pub fn fixture(name: &str) -> serde_json::Value {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// A JSON response with the given status and fixture body.
pub fn json(status: u16, name: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(fixture(name))
}
