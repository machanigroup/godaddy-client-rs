// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The v2 client against a local mock server and recorded fixtures.
#![cfg(feature = "v2")]

mod common;

use common::{TOKEN, json};
use godaddy_client::v2;
use wiremock::{
    Mock, MockServer,
    matchers::{header, method, path},
};

async fn client(server: &MockServer) -> v2::Client {
    v2::Client::with_token_at(&server.uri(), TOKEN).unwrap()
}

#[tokio::test]
async fn usage_parses_monthly_counts() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v2/domains/usage/2026-11"))
        .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
        .respond_with(json(200, "v2/usage.json"))
        .expect(1)
        .mount(&server)
        .await;

    let usage = client(&server)
        .await
        .get_usage()
        .yyyymm("2026-11")
        .send()
        .await
        .unwrap()
        .into_inner();
    assert_eq!(usage.total, 42);
    assert_eq!(usage.quota, Some(60000));
    assert_eq!(usage.details.len(), 2);
}

#[tokio::test]
async fn usage_rejects_a_bad_month_before_sending() {
    let server = MockServer::start().await;
    let err = client(&server)
        .await
        .get_usage()
        .yyyymm("November")
        .send()
        .await
        .unwrap_err();
    assert!(
        matches!(err, godaddy_client::RawError::InvalidRequest(_)),
        "{err:?}"
    );
}

#[tokio::test]
async fn privacy_forwarding_parses() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(
            "/v2/customers/customer-1/domains/example.com/privacy/forwarding",
        ))
        .respond_with(json(200, "v2/privacy-forwarding.json"))
        .mount(&server)
        .await;

    let forwarding = client(&server)
        .await
        .get_privacy_forwarding()
        .customer_id("customer-1")
        .domain("example.com")
        .send()
        .await
        .unwrap()
        .into_inner();
    assert_eq!(
        forwarding.forwarding_email.as_deref(),
        Some("hostmaster@example.com")
    );
}

#[tokio::test]
async fn forbidden_is_access_denied() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v2/customers/customer-1/domains/example.com"))
        .respond_with(json(403, "error-403.json"))
        .mount(&server)
        .await;

    let err = v2::ApiError::from(
        client(&server)
            .await
            .get_domain()
            .customer_id("customer-1")
            .domain("example.com")
            .send()
            .await
            .unwrap_err(),
    );
    assert!(err.is_access_denied());
    assert_eq!(err.body().unwrap().code, "ACCESS_DENIED");
}
