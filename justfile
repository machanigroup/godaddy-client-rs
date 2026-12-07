# Copyright 2026 Machani Group
# SPDX-License-Identifier: Apache-2.0
set shell := ["bash", "-euo", "pipefail", "-c"]

export PATH := env_var("HOME") + "/.cargo/bin:" + env_var("PATH")

default: ci

fmt:
    cargo fmt --all -- --check

clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

# Each feature on its own, and none.
features:
    cargo check -q --no-default-features
    cargo check -q --no-default-features --features v1
    cargo check -q --no-default-features --features v2

test:
    cargo test --workspace --all-features

# Fails if src/v*/generated.rs is not what spec/ produces.
generated:
    cargo run -q -p xtask -- check

deny:
    cargo deny check

# Download each pinned description, refuse it unless its SHA-256 matches the
# lock, cut it to OpenAPI 3.0 and regenerate the clients.
regenerate:
    mkdir -p target/spec
    for v in v1 v2; do \
      url=$(sed -n 's/^url = "\(.*\)"$/\1/p' spec/domains-$v.lock); \
      want=$(sed -n 's/^sha256 = "\(.*\)"$/\1/p' spec/domains-$v.lock); \
      curl -fsSL "$url" -o target/spec/domains-$v.json; \
      got=$(shasum -a 256 target/spec/domains-$v.json | cut -d' ' -f1); \
      if [ "$got" != "$want" ]; then echo "domains-$v: sha256 $got, lock says $want; refusing" >&2; exit 1; fi; \
      jq -f spec/to-3.0.jq target/spec/domains-$v.json > spec/domains-$v.json; \
    done
    cargo run -q -p xtask -- generate

# Generate each operation on its own and list the ones progenitor rejects.
probe:
    cargo run -q -p xtask -- probe spec/domains-v1.json
    cargo run -q -p xtask -- probe spec/domains-v2.json

ci: fmt clippy features test generated deny
