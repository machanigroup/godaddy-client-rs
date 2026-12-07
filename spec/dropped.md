<!-- Copyright 2026 Machani Group. SPDX-License-Identifier: Apache-2.0 -->
# Dropped and changed operations

**No operation is dropped.** v1: 23 of 23 generate. v2: 30 of 30 generate.

`spec/to-3.0.jq` changes the descriptions so that progenitor 0.17 can read them. Each change is listed here.

| Change | Where | Why |
| --- | --- | --- |
| OpenAPI 3.1.1 to 3.0.3 (type arrays with null to nullable, const to enum, examples to example, numeric exclusive bounds) | everywhere | progenitor 0.17 reads 3.0 only |
| One media type per body (JSON) | everywhere | XML and JSONP variants carry the same schema |
| Lower-case duplicate enum values removed | v1 `checkType` (GET and POST /v1/domains/available), `sources` (GET /v1/domains/suggest) | The enums list FAST/fast, FULL/full, EXTENSION/extension, PREMIUM/premium; Rust variants cannot differ only by case. The upper-case value is sent. |
| `JsonSchema.properties.type` becomes a string property | v1, v2 | The description writes the bare string `"object"` where a schema belongs |
| Format-only schemas get `type: string` | v1, v2 (`format: host-name`) | typify panics on a schema with no type |
| Inline enum `DomainNotification.type` titled `NotificationType` | v1, v2 | It would collide with the `DomainNotificationType` component |
| Object defaults/examples of the wrong JSON type removed | `DomainNotification.metadata` (default `""`) | typify rejects it |
| Required names with no matching property removed | `DomainSummary`, `DomainDetail`, `DomainDetailV2` (`v1-privacy`, `v1-transferProtected`), `DomainTransferStatus` (`v1-transferStatusCodes`), `JsonDataType` (`$ref`) | They would become required fields and real responses would not parse |
| `ErrorLimit` and `ErrorDomainContactsValidate` merged into `Error` (optional `retryAfterSec`; optional `domains` on `ErrorField`) | all error responses | progenitor takes one error type per operation |
| 200 of POST /v1/domains/available uses `DomainAvailableBulkMixed` | v1 | 200 and 203 had different types; Mixed is the same plus an optional `errors` list |
| Operation ids added | v2 (all but forwarding) | The description has none; progenitor names methods after them |
