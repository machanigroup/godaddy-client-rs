# godaddy-client

A typed Rust client for the GoDaddy Domains REST API, v1 and v2, generated with [progenitor](https://github.com/oxidecomputer/progenitor) 0.17 from GoDaddy's published OpenAPI descriptions.

| API | Feature | Operations generated |
| --- | --- | --- |
| Domains v1 (`/v1/domains...`) | `v1` (default) | 23 of 23 |
| Domains v2 (`/v2/customers/{customerId}/domains...`, `/v2/domains/usage`) | `v2` (default) | 30 of 30 |

The changes made to the descriptions so that progenitor can read them are listed in [spec/dropped.md](spec/dropped.md).

## Install

Not published to crates.io. Use it as a git dependency with a tag:

```toml
[dependencies]
godaddy-client = { git = "https://github.com/machanigroup/godaddy-client-rs", tag = "v0.1.0" }
# Only v1:
# godaddy-client = { git = "...", tag = "v0.1.0", default-features = false, features = ["v1"] }
```

## Authentication

GoDaddy Personal Access Token, sent as `Authorization: Bearer <token>`. Read it from the environment or a secret store, never from source.

```rust,no_run
use godaddy_client::v1;

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let client = v1::Client::with_token(&std::env::var("GODADDY_TOKEN")?)?;
match client.list().send().await.map_err(v1::ApiError::from) {
    Ok(domains) => {
        for d in domains.into_inner() {
            println!("{} {}", d.domain, d.status);
        }
    }
    Err(e) if e.is_access_denied() => eprintln!("{e}"),
    Err(e) => return Err(e.into()),
}
# Ok(())
# }
```

`v1::Client::with_token_at(url, token)` targets another base URL. `godaddy_client::http_client(token)` gives the authenticated `reqwest::Client` for `Client::new_with_client`.

## Errors

`v1::ApiError` and `v2::ApiError` (`GoDaddyError<types::Error>`) sort a failed call:

- `AccessDenied`: 401 or 403. Check the token and its scopes. GoDaddy also limits API access on some accounts.
- `RateLimited`: 429, with the wait from `retryAfterSec` or `Retry-After`.
- `Api`: any other documented error, with GoDaddy's `code`, `message` and `fields`.
- `Other`: transport errors and responses that did not parse.

## The descriptions and their licence

> [!IMPORTANT]
> GoDaddy's descriptions carry no licence statement, so the originals are not committed. The repository has only the lock (`spec/domains-v{1,2}.lock`: URL, SHA-256, date), the jq script (`spec/to-3.0.jq`), the OpenAPI 3.0 cut that the generator reads (`spec/domains-v{1,2}.json`), and the generated code (`src/v{1,2}/generated.rs`). The cut and the generated code are derived from GoDaddy's descriptions.

## Regenerate

Needs `just`, `jq`, `curl` and the pinned toolchain (`rust-toolchain.toml`).

```sh
just regenerate   # download, verify the SHA-256, cut to 3.0, generate
just probe        # list any operation progenitor rejects, with its reason
just ci           # fmt, clippy -D warnings, feature checks, tests, generated-code check, cargo deny
```

Tests run against recorded JSON fixtures on a local mock server (wiremock). They never call the live API.

## Licence

Apache-2.0. Copyright 2026 Machani Group. The runtime dependency `progenitor-client` is MPL-2.0 (allowed per crate in `deny.toml`).
