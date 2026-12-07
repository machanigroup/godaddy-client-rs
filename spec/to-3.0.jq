# Copyright 2026 Machani Group
# SPDX-License-Identifier: Apache-2.0
# Turns one of GoDaddy's OpenAPI 3.1.1 Domains descriptions into the OpenAPI
# 3.0.3 subset progenitor 0.17 can read. Run by `just regenerate`; the input is
# the pinned download, the output is spec/domains-v{1,2}.json.

# Operation ids for operations the description leaves without one (all of v2,
# except the forwarding operations). progenitor names methods after them.
def operation_ids: {
  "DELETE /v2/customers/{customerId}/domains/{domain}/changeOfRegistrant": "cancelChangeOfRegistrant",
  "GET /v2/customers/{customerId}/domains/{domain}/changeOfRegistrant": "getChangeOfRegistrant",
  "PUT /v2/customers/{customerId}/domains/{domain}/nameServers": "updateNameServers",
  "POST /v2/customers/{customerId}/domains/{domain}/transfer": "transferIn",
  "POST /v2/customers/{customerId}/domains/{domain}/transferInAccept": "transferInAccept",
  "POST /v2/customers/{customerId}/domains/{domain}/transferInCancel": "transferInCancel",
  "POST /v2/customers/{customerId}/domains/{domain}/transferInRestart": "transferInRestart",
  "POST /v2/customers/{customerId}/domains/{domain}/transferInRetry": "transferInRetry",
  "GET /v2/customers/{customerId}/domains/{domain}": "getDomain",
  "GET /v2/customers/{customerId}/domains/{domain}/privacy/forwarding": "getPrivacyForwarding",
  "PATCH /v2/customers/{customerId}/domains/{domain}/privacy/forwarding": "updatePrivacyForwarding",
  "POST /v2/customers/{customerId}/domains/{domain}/transferOut": "transferOut",
  "POST /v2/customers/{customerId}/domains/{domain}/transferOutAccept": "transferOutAccept",
  "POST /v2/customers/{customerId}/domains/{domain}/transferOutReject": "transferOutReject",
  "GET /v2/customers/{customerId}/domains/{domain}/actions": "listActions",
  "DELETE /v2/customers/{customerId}/domains/{domain}/actions/{type}": "cancelAction",
  "GET /v2/customers/{customerId}/domains/{domain}/actions/{type}": "getAction",
  "GET /v2/customers/{customerId}/domains/notifications": "getNotification",
  "GET /v2/customers/{customerId}/domains/notifications/optIn": "listNotificationOptIns",
  "PUT /v2/customers/{customerId}/domains/notifications/optIn": "optInNotifications",
  "GET /v2/customers/{customerId}/domains/notifications/schemas/{type}": "getNotificationSchema",
  "POST /v2/customers/{customerId}/domains/notifications/{notificationId}/acknowledge": "acknowledgeNotification",
  "POST /v2/customers/{customerId}/domains/register": "register",
  "GET /v2/customers/{customerId}/domains/register/schema/{tld}": "getRegisterSchema",
  "POST /v2/customers/{customerId}/domains/register/validate": "validateRegister",
  "GET /v2/domains/usage/{yyyymm}": "getUsage"
};

# Operations left out, as "METHOD path". Each is listed with its reason in
# spec/dropped.md; keep the two in step.
def dropped: [
];

def methods: ["get","put","post","patch","delete","head","options","trace"];

# JSON Schema 2020-12 keywords that OpenAPI 3.0 spells differently.
def schema_to_30:
  walk(
    if type == "object" then
      (if (.type | type) == "array" then
         (if (.type | index("null")) then .nullable = true else . end)
         | .type = ((.type - ["null"]) | if length == 1 then .[0] else . end)
       else . end)
      | (if has("const") and (.const | type) != "object" then .enum = [.const] | del(.const) else . end)
      # Enums that list each value twice, upper and lower case (the
      # checkType and sources query parameters): Rust variants cannot differ
      # by case only, so each value is kept once, in its first (upper case)
      # spelling. Listed in spec/dropped.md.
      | (if (.enum | type) == "array" and (.enum | all(type == "string"))
            and ((.enum | map(ascii_downcase) | unique | length) < (.enum | length))
         then .enum |= reduce .[] as $v ([];
                if (map(ascii_downcase) | index($v | ascii_downcase)) then . else . + [$v] end)
         else . end)
      # A default or example of the wrong JSON type (DomainNotification.metadata
      # is an object with default ""): typify rejects it, so it is dropped.
      | (if (.type == "object" or .type == "array") and has("default")
            and ((.default | type) != .type) then del(.default) else . end)
      | (if (.type == "object" or .type == "array") and has("example")
            and ((.example | type) != .type) then del(.example) else . end)
      # Required names with no property of that name (DomainSummary requires
      # "v1-privacy" and "v1-transferProtected" and defines neither): typify
      # would make them required fields, and real responses would not parse.
      | (if (.properties | type) == "object" and (.required | type) == "array"
         then .properties as $p | .required |= map(select(. as $k | $p | has($k)))
         else . end)
      # A string format with no type ("format": "host-name"): typify needs the type.
      | (if has("format") and (has("type") | not) and (has("$ref") | not) then .type = "string" else . end)
      | (if (.examples | type) == "array" then .example = .examples[0] | del(.examples) else . end)
      | (if (.exclusiveMinimum | type) == "number" then .minimum = .exclusiveMinimum | .exclusiveMinimum = true else . end)
      | (if (.exclusiveMaximum | type) == "number" then .maximum = .exclusiveMaximum | .exclusiveMaximum = true else . end)
    else . end);

# One media type per body: JSON. GoDaddy also lists XML and JavaScript
# (JSONP) variants of the same schema; "*/*" is its JSON error body.
def json_only:
  if type == "object" and has("content") and (.content | type) == "object" then
    .content |= (
      if has("application/json") then {"application/json": .["application/json"]}
      elif has("*/*") then {"application/json": .["*/*"]}
      else . end)
  else . end;

.openapi = "3.0.3"
| del(.jsonSchemaDialect, .webhooks)
# The description writes one property as a bare type name
# (JsonSchema.properties.type = "object", not a schema). The field holds a
# JSON Schema type name, so it becomes a string property.
| if (.components.schemas.JsonSchema.properties.type | type) == "string"
  then .components.schemas.JsonSchema.properties.type = {"type": "string"}
  else . end
# typify names the inline enum DomainNotification.type "DomainNotificationType",
# which is also the name of a component schema. A title gives it its own name.
| if .components.schemas.DomainNotification.properties.type.enum
  then .components.schemas.DomainNotification.properties.type.title = "NotificationType"
  else . end
| .paths |= with_entries(
    .key as $path
    | .value |= with_entries(
        if (.key | IN(methods[])) then
          (.key | ascii_upcase) as $m
          | if (("\($m) \($path)") | IN(dropped[])) then empty
            else .value.operationId //= operation_ids["\($m) \($path)"]
            end
        else . end))
| .paths |= with_entries(select(.value | to_entries | any(.key | IN(methods[]))))
| walk(json_only)
| schema_to_30
# progenitor takes one error body type per operation. GoDaddy's three error
# schemas share code/message/fields; ErrorLimit (429) adds retryAfterSec and
# ErrorDomainContactsValidate (422) adds domains to each field. Error gets both
# as optional fields and every error response uses it.
| if .components.schemas.Error then
    .components.schemas.Error.properties.retryAfterSec = .components.schemas.ErrorLimit.properties.retryAfterSec
    | if .components.schemas.ErrorFieldDomainContactsValidate then
        .components.schemas.ErrorField.properties.domains = .components.schemas.ErrorFieldDomainContactsValidate.properties.domains
      else . end
    | .paths |= map_values(map_values(
        if type == "object" and has("responses") then
          .responses |= map_values(
            if (.content["application/json"].schema["$ref"] // "") | test("^#/components/schemas/Error(Limit|DomainContactsValidate)$")
            then .content["application/json"].schema = {"$ref": "#/components/schemas/Error"}
            else . end)
        else . end))
  else . end
# POST /v1/domains/available answers 200 with DomainAvailableBulk and 203 with
# DomainAvailableBulkMixed (the same plus an optional errors list). One success
# type per operation: both use the Mixed schema.
| if .paths["/v1/domains/available"].post.responses["200"] then
    .paths["/v1/domains/available"].post.responses["200"].content["application/json"].schema = {"$ref": "#/components/schemas/DomainAvailableBulkMixed"}
  else . end
