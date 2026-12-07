// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The v1 client against a local mock server and recorded fixtures.
#![cfg(feature = "v1")]

mod common;

use std::{num::NonZeroU64, time::Duration};

use common::{TOKEN, json};
use godaddy_client::{GoDaddyError, v1};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, header, method, path, query_param},
};

async fn client(server: &MockServer) -> v1::Client {
    v1::Client::with_token_at(&server.uri(), TOKEN).unwrap()
}

#[tokio::test]
async fn list_sends_the_bearer_token_and_parses_domains() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/domains"))
        .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
        .and(query_param("limit", "2"))
        .respond_with(json(200, "v1/domains.json"))
        .expect(1)
        .mount(&server)
        .await;

    let domains = client(&server)
        .await
        .list()
        .limit(NonZeroU64::new(2).unwrap())
        .send()
        .await
        .unwrap()
        .into_inner();
    assert_eq!(domains.len(), 2);
    assert_eq!(domains[0].domain, "example.com");
    assert_eq!(domains[0].status, "ACTIVE");
    assert!(domains[0].locked);
    assert_eq!(
        domains[0].name_servers,
        vec!["ns1.example.net", "ns2.example.net"]
    );
    assert_eq!(
        domains[0]
            .contact_registrant
            .address_mailing
            .country
            .to_string(),
        "US"
    );
    // Optional fields the second record leaves out.
    assert_eq!(domains[1].privacy, None);
}

#[tokio::test]
async fn record_get_builds_the_path_and_parses_records() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/domains/example.com/records/A/www"))
        .respond_with(json(200, "v1/records-a-www.json"))
        .expect(1)
        .mount(&server)
        .await;

    let records = client(&server)
        .await
        .record_get()
        .domain("example.com")
        .type_(v1::types::RecordGetType::A)
        .name("www")
        .send()
        .await
        .unwrap()
        .into_inner();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].data, "192.0.2.10");
    assert_eq!(records[0].ttl, Some(600));
}

#[tokio::test]
async fn available_parses_the_answer() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/domains/available"))
        .and(query_param("domain", "example.net"))
        .respond_with(json(200, "v1/available.json"))
        .mount(&server)
        .await;

    let answer = client(&server)
        .await
        .available()
        .domain("example.net")
        .send()
        .await
        .unwrap()
        .into_inner();
    assert!(!answer.available);
    assert!(answer.definitive);
    assert_eq!(answer.currency, "USD");
}

#[tokio::test]
async fn available_bulk_reads_partial_results() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/domains/available"))
        .and(body_json(serde_json::json!([
            "example.net",
            "invalid..example"
        ])))
        .respond_with(json(203, "v1/available-bulk-mixed.json"))
        .mount(&server)
        .await;

    let answer = client(&server)
        .await
        .available_bulk()
        .body(vec![
            "example.net".to_string(),
            "invalid..example".to_string(),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status().as_u16(), 203);
    let answer = answer.into_inner();
    assert_eq!(answer.domains.len(), 1);
    assert_eq!(answer.errors[0].code, "INVALID_DOMAIN");
}

#[tokio::test]
async fn unauthorized_is_access_denied() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/domains"))
        .respond_with(json(401, "error-401.json"))
        .mount(&server)
        .await;

    let err = v1::ApiError::from(client(&server).await.list().send().await.unwrap_err());
    assert!(err.is_access_denied());
    assert_eq!(err.status().map(|s| s.as_u16()), Some(401));
    assert_eq!(err.body().unwrap().code, "UNABLE_TO_AUTHENTICATE");
    let text = err.to_string();
    assert!(text.contains("denied access"), "{text}");
    assert!(
        !text.contains(TOKEN),
        "the message must not carry the token"
    );
}

#[tokio::test]
async fn forbidden_is_access_denied() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/domains/example.com"))
        .respond_with(json(403, "error-403.json"))
        .mount(&server)
        .await;

    let err = v1::ApiError::from(
        client(&server)
            .await
            .get()
            .domain("example.com")
            .send()
            .await
            .unwrap_err(),
    );
    match err {
        GoDaddyError::AccessDenied { status, body } => {
            assert_eq!(status.as_u16(), 403);
            assert_eq!(body.unwrap().code, "ACCESS_DENIED");
        }
        other => panic!("expected AccessDenied, got {other:?}"),
    }
}

#[tokio::test]
async fn plain_text_forbidden_is_access_denied() {
    // A gateway can answer 403 with a non-JSON body.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/domains/agreements"))
        .respond_with(ResponseTemplate::new(403).set_body_string("Forbidden"))
        .mount(&server)
        .await;

    let raw = client(&server)
        .await
        .get_agreement()
        .tlds(vec!["com".to_string()])
        .v1_privacy(false)
        .send()
        .await
        .unwrap_err();
    let err = v1::ApiError::from(raw);
    assert!(err.is_access_denied(), "{err:?}");
    assert!(err.body().is_none());
}

#[tokio::test]
async fn plain_text_too_many_requests_reads_retry_after() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/domains"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "12")
                .set_body_string("slow down"),
        )
        .mount(&server)
        .await;

    let err = v1::ApiError::from(client(&server).await.list().send().await.unwrap_err());
    match err {
        GoDaddyError::RateLimited { retry_after, body } => {
            assert_eq!(retry_after, Some(Duration::from_secs(12)));
            assert!(body.is_none());
        }
        other => panic!("expected RateLimited, got {other:?}"),
    }
}

#[tokio::test]
async fn too_many_requests_carries_the_wait() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/domains"))
        .respond_with(json(429, "error-429.json"))
        .mount(&server)
        .await;

    let err = v1::ApiError::from(client(&server).await.list().send().await.unwrap_err());
    match &err {
        GoDaddyError::RateLimited { retry_after, .. } => {
            assert_eq!(*retry_after, Some(Duration::from_secs(30)));
        }
        other => panic!("expected RateLimited, got {other:?}"),
    }
    assert!(err.to_string().contains("retry after 30s"));
}

#[tokio::test]
async fn contacts_validation_errors_keep_their_domains() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/domains/contacts/validate"))
        .respond_with(json(422, "v1/error-422-contacts.json"))
        .mount(&server)
        .await;

    let body = v1::types::DomainsContactsBulk {
        contact_admin: None,
        contact_billing: None,
        contact_presence: None,
        contact_registrant: None,
        contact_tech: None,
        domains: vec!["example.com".to_string()],
        entity_type: None,
    };
    let err = v1::ApiError::from(
        client(&server)
            .await
            .contacts_validate()
            .body(body)
            .send()
            .await
            .unwrap_err(),
    );
    match err {
        GoDaddyError::Api { status, body } => {
            assert_eq!(status.as_u16(), 422);
            assert_eq!(body.fields[0].code, "INVALID_EMAIL");
            assert_eq!(body.fields[0].domains, vec!["example.com"]);
        }
        other => panic!("expected Api, got {other:?}"),
    }
}
