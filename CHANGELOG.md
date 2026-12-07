# Changelog

## 0.1.0 (unreleased)

- First version: typed clients for the GoDaddy Domains API v1 (23 operations) and v2 (30 operations), generated with progenitor 0.17 from pinned descriptions.
- Bearer-token authentication (`Client::with_token`, `http_client`).
- `GoDaddyError`: 401 and 403 as `AccessDenied`, 429 as `RateLimited`, other API errors with GoDaddy's body.
