# Agent Decision Log

This file tracks agent decisions, architectural changes, and context for future agents working in this repository. It is **not** related to the root `CHANGELOG.md` which tracks release versions.

---

## [2026-12-11] — wit: FastEdge-wit main

### Overview
The `wit` submodule moves to FastEdge-wit `ed7b72b` (FastEdge-wit #15), so `0.5.0-beta.1` ships against the current WIT.

### Changes
- `wit` → `ed7b72b`.
- `src/lib.rs`: the `wit_bindgen` `with:` block lists only `gcore:db/sql-types` and `gcore:db/sql-sync`, the `gcore:db` interfaces the world imports.

---

## [2026-12-11] — db::sql: strict json decode, redacted example errors, path-example locks on release

### Overview
These changes address the second Copilot review on #96: decoding stays type-correct, the example no longer echoes database errors to callers, and releases keep standalone examples buildable.

### Decisions
- `rows_as` used to turn a `json`/`jsonb` value serde_json can't parse (e.g. `1e400`, outside the `f64` range) into a string, which let a `String` field decode a number. It now fails with `QueryAsError::Decode` and names the column.
- The example returns `{"error":"database error"}` with only the SQLSTATE `code`, because messages and decode errors can contain table names, column names and values. Details go to stdout.
- The example parses the query with `form_urlencoded`, so `?id=%32` and `?%69d=2` mean `id=2`.
- Examples with a path dependency on the SDK record its version in their own lockfile. `release.yml` now runs `cargo update -p fastedge -p fastedge-derive` for each one, otherwise `build-examples` (`--locked`) fails after any bump. I checked this with a simulated bump to `0.5.0-beta.1`.
- The batch example in HOST_SERVICES must not be a money transfer: a statement that matches zero rows still commits.
- A JSON integer outside `i64`/`u64` (e.g. `18446744073709551617`) would be read as an `f64` and silently rounded. It is rejected with `QueryAsError::Decode`. Turning on serde_json's `arbitrary_precision` was rejected: Cargo unifies features, so it would change `serde_json` for every app that uses the SDK.
- Only integer literals (no `.` or exponent) are range-checked. `18446744073709551617.0` and `…e0` are JSON floats and round through `f64`, like `0.1`. Rejecting inexact floats has no clean boundary short of `arbitrary_precision`, so it is documented instead.
- The `release.yml` lockfile loop checks each manifest inside an `if`, so zero path examples no longer aborts the job under `set -euo pipefail`.

### Changes
- `src/db.rs`: `to_json` returns `Result`; `out_of_range_integer` check; tests for a json column, an out-of-range number, an out-of-range integer and a 64-bit round-trip.
- `examples/http/wasi/db_sql_postgres/`: `form_urlencoded`, generic 500s, README error table.
- `.github/workflows/release.yml`: refreshes the path-example lockfiles.
- `.generation-config.md`: batch-example rule and json decode rule; `docs/HOST_SERVICES.md` regenerated.

---

## [2026-12-10] — db_sql_postgres: 400 on invalid id; `json` feature docs

### Overview
These changes address the Copilot review on #96: invalid user input in the SQL example is now a client error, and the feature table in `SDK_API.md` covers the typed SQL rows enabled by `json`.

### Decisions
- `?id=abc` (or an out-of-range integer) answers 400 before the database is opened, instead of leaving the handler through `?` as a 500.
- The HOST_SERVICES scope rules exempt `db::sql` from "no feature flags / no Cargo.toml changes", so regeneration no longer gets contradictory instructions (the beta pin and `json`).
- SDK_API.md may only say HOST_SERVICES.md covers what it actually covers: key-value, secrets, dictionary, utilities and the SQL database. There is no cache section.

### Changes
- `examples/http/wasi/db_sql_postgres/`: 400 `{"error":"invalid id"}`; README usage and error table.
- `.generation-config.md`: `json` feature rule, HOST_SERVICES exceptions, HOST_SERVICES coverage list. `generate-docs.sh`: `src/db.rs` added to the SDK_API.md sources.
- `docs/SDK_API.md` regenerated.

---

## [2026-12-10] — db: ship `db::sql` only (beta), document SQL in HOST_SERVICES

### Overview
The beta SDK exposes only `fastedge::db::sql`, documented as running on the host's PostgreSQL backend.

### Decisions
- No `db::postgres` module (the slim variant): the WIT is dialect-neutral, and the docs say the backend is PostgreSQL and the SQL is PostgreSQL SQL, with SQLSTATE codes in `DbError::code`.
- The docs do not describe the `FASTEDGE_DB_*` secrets: that binding is a local POC mechanism.
- The docs pin `fastedge = "=0.5.0-beta.1"` in the SQL section: Cargo selects a pre-release only when the requirement names it, so a plain `0.x` requirement would resolve to a release without `db`. The repo example keeps its `path` dependency.

### Changes
- `src/db.rs`: the `sql` module doc names the PostgreSQL backend, PostgreSQL syntax and SQLSTATE codes.
- `src/db.rs`: `rows_as` (and so `query_as`) returns `QueryAsError::Decode` on duplicate column names, which used to make the last column silently win, and on a row whose length differs from the column count, which `zip` used to truncate silently. Unit tests cover both.
- `wit` submodule moved to FastEdge-wit main (`57b273e`).
- `.generation-config.md`: HOST_SERVICES gains the `db::sql` source files, required content and an "SQL Database (Beta)" section; `generate-docs.sh` and `manifest.json` were updated to match. `docs/HOST_SERVICES.md` was regenerated, and its four SQL examples compile for `wasm32-wasip2`.

---

## [2026-12-10] — CI: remove the repo FOSSA workflow

### Overview
`.github/workflows/fossa.yml` is removed: FOSSA coverage for this public repo comes from the organization's weekly FOSSA scan.

### Decisions
- The org FOSSA workflow (`required_workflows`, via ruleset) cannot run here: GitHub does not run workflows from a private repo on a public repo, and a public repo can only call public reusable workflows. So no in-repo replacement is possible either.
- The security team confirmed that the weekly scan covers `FastEdge-sdk-rust`, so the repo's CI doesn't need FOSSA.
- The removed workflow also installed the FOSSA CLI with an unpinned `curl … install-latest.sh | bash` from `master`.

### Changes
- `.github/workflows/fossa.yml` deleted.

---

## [2026-12-10] — Release workflow: pre-releases (`0.5.0-beta.1`)

### Overview
`release.yml` can cut pre-releases: new `bump` choices `prerelease` / `release` and a `pre_id` input.

### Decisions
- Version forms are `X.Y.Z` and `X.Y.Z-<label>.<n>` only (label: lowercase letters). `patch`/`minor`/`major` with `pre_id` start `<label>.1`; `prerelease` increments `n` or switches label; `release` drops the suffix.
- Cargo selects a pre-release only when the requirement names it, so for pre-releases the `fastedge-derive` requirement and every example's `fastedge` requirement are pinned exactly (`=X.Y.Z-label.N`); stable releases keep `"X.Y"`. Without the example rewrite, a minor bump (0.4 → 0.5) would also leave the examples on the old series.
- Example lockfiles are not updated by the release PR: the version is not on crates.io yet, and Build Examples (with the repo-SDK patch) re-resolves `fastedge` itself.
- GitHub release is marked `prerelease` and not `latest` for pre-release versions.

### Changes
- `.github/workflows/release.yml`: inputs, version computation, requirement rewrites, `git add -u examples`, publish version parsing, release flags.
- `context/development/BUILD_AND_CI.md`: bump table.

---

## [2026-12-10] — proxy-wasm 0.2.6, Build Examples back on stable Rust

### Overview
CDN examples move to proxy-wasm 0.2.6, which links on Rust 1.100+, so Build Examples drops the Rust 1.99 pin (reverts `00389c7`, PR #100).

### Decisions
- proxy-wasm 0.2.6 (2026-12-10, "Fixed compatibility with Rust v1.100.0") picks the `proxy_wasm::main!` expansion from the compiler version in `build.rs`, so it no longer defines an `_initialize` that clashes with `crt1-reactor.o` on Rust 1.100+.
- Examples require `proxy-wasm = "0.2.6"` (not `"0.2"`): an app copied from an example with an older lockfile would otherwise keep 0.2.5 and fail to link on current Rust.
- Verified: all 23 proxy-wasm examples build with `--locked` on Rust 1.100.1 and 1.99.1; the other 28 examples build on 1.100.1.

### Changes
- `.github/workflows/build-examples.yaml` — `dtolnay/rust-toolchain@stable` again
- 23 CDN example `Cargo.toml` (`proxy-wasm = "0.2.6"`) and `Cargo.lock` (0.2.5 → 0.2.6, adds `version_check`)
- `fastedge-plugin-source/.generation-config.md`, `docs/CDN_APPS.md` — `proxy-wasm = "0.2.6"` and why

---

## [2026-12-10] — Dependency security updates and Dependabot (FAST-43)

### Overview
Removed every RustSec vulnerability and yanked crate from the root and example lockfiles, and added Dependabot to keep them current.

### Decisions
- `rusty-s3` 0.5 → 0.12 in `s3upload` and `watermark`: 0.5 pulls `quick-xml` 0.30 (RUSTSEC-2026-0194/0195) and no 0.5.x release fixes it; 0.12 drops `quick-xml`. The examples' API calls are unchanged and a presigned URL at a fixed time is byte-identical between 0.5 and 0.12. The default `rustcrypto` backend is pure Rust and builds for `wasm32-wasip1`.
- Lockfile-only updates for the rest (no `Cargo.toml` changes): `url` 2.5.9 (RUSTSEC-2026-0592), `serde_json` 1.0.157 (RUSTSEC-2026-0649/0650/0659), yanked `serde`/`serde_core`/`serde_derive` 1.0.229 → 1.0.230 and `pin-project-lite` 0.2.17 → 0.2.19.
- `exr` 1.74.3 drops `pulp` and with it `paste` in `watermark`; `convert_image` still gets `paste` through `rav1e` (no fix upstream).
- Yanked `num-modular` 0.6.6 in `custom_error_pages` pinned back to 0.6.5 (what a fresh resolve picks; `num-order` requires `^0.6`).
- `instant` stays: `wstd` 0.6.8 (latest) still depends on `futures-lite` 1.

### Changes
- Root `Cargo.lock` and 36 example `Cargo.lock` files
- `examples/http/basic/{s3upload,watermark}/Cargo.toml` — `rusty-s3 = "0.12"`
- `.github/dependabot.yml` — weekly grouped updates for the SDK, examples and GitHub Actions
- `context/development/BUILD_AND_CI.md` — Dependabot section and known informational warnings

---

## [2026-11-05] — db: dialect-neutral SQL; `Column.type_name`; example `db_sql_postgres`

### Overview
`gcore:db/sql` is documented as dialect-neutral: SQL text, placeholders and error codes are the bound
database's, and the host picks the backend from the binding's configuration. Still `0.1.0`
(unreleased).

### Decisions
- No `dialect()` call: binding a database of the wrong dialect is the developer's mistake
- The example is named after its dialect (PostgreSQL schema, `$1` placeholders), so a SQLite example
  can sit beside it later

### Changes
- `wit` submodule → FastEdge-wit `feat/db-interface-all` a23194c
- `Column.type_name` (the database's type name, e.g. `int4`) replaces the PostgreSQL `type_oid`
- `src/db.rs` — module docs describe the dialect as the bound database's
- `examples/http/wasi/db_sql/` → `examples/http/wasi/db_sql_postgres/`

## [2026-10-27] — db: bind `gcore:db/sql-sync` (WIT split)

### Overview
FastEdge-wit split `gcore:db/sql` into `sql-types` + `sql-sync`, mirroring `cache-types` / `cache-sync`.

### Decisions
- Rust stays on the sync interface by default; the plain `sql` name is reserved for an async (pollable)
  variant intended for the JS SDK. Public API `fastedge::db::sql` is unchanged.

### Changes
- `wit` submodule → FastEdge-wit `feat/db-interface` 83a7d08
- `src/lib.rs` — `with:` generates `gcore:db/sql-types@0.1.0` and `gcore:db/sql-sync@0.1.0`
- `src/db.rs` — re-exports `Database` from `sql_sync`, data types from `sql_types`

---

## [2026-10-27] — POC: `fastedge::db::sql` (gcore:db/sql@0.1.0)

### Overview
Added `fastedge::db::sql`: SQL database (PostgreSQL, Neon in the POC) bound to the app by name; the host holds the credentials.

### Decisions
- Module path `fastedge::db::sql` mirrors the WIT package `gcore:db/sql`, and keeps it apart from `fastedge::key_value` (Edge Storage).
- Re-export the generated types (`Database`, `Value`, `QueryResult`, `Error`, `DbError`, ...) as is, plus a thin layer: `params!` / `ToSql` for parameters, and `QueryAs::query_as::<T>` / `rows_as` decoding rows by column name via serde_json.
- `query_as` is behind the existing `json` feature (now also enables optional `serde`), so the default build gains no deps. Alternatives: sqlx/diesel (own the connection, don't fit), a custom serde Deserializer (more code, same result).
- Calls are blocking (sync WIT). Async (futures / WASI p3) is an open decision; see coordinator `db-integration/context/async-calls.md`.

### Changes
- `wit` submodule → FastEdge-wit `feat/db-interface` (`deps/db/sql.wit`, world imports `gcore:db/sql@0.1.0`)
- `src/lib.rs` — `with: { "gcore:db/sql@0.1.0": generate }` in `generate!`; `pub mod db`
- `src/db.rs` — new: `db::sql` re-exports, `ToSql`, `params!`, `QueryAs`, `rows_as`, `QueryAsError`
- `Cargo.toml` — optional `serde`, `json = ["serde_json", "serde"]`
- `examples/http/wasi/db_sql/` — new wstd example + `schema.sql`; `examples/README.md` entry

### Follow-up
- `examples/http/wasi/db_sql/Cargo.toml` uses a path dependency until `fastedge::db` is published (same as `examples/cdn/cache`).
- The `wit` submodule points at a FastEdge-wit commit that is not pushed yet (`6ddb92e`).
- Not yet: fixtures, SDK_ARCHITECTURE/PROJECT_OVERVIEW updates, plugin manifest entries, docs generation.

---

## [2026-09-14] — ProxyWasm cache module

### Overview
Added `fastedge::proxywasm::cache` — the ProxyWasm/CDN counterpart of the `cache-sync` WIT interface already exposed to HTTP apps as `fastedge::cache`.

### Decisions
- Free functions rather than a handle-based `Store` (as in `key_value`): the `cache-sync` WIT interface has no named stores or handles, every operation is scoped to the calling app and addressed by key alone.
- `Error` mirrors the WIT `cache-types.error` variant (`AccessDenied`, `InternalError`, `Other(String)`) instead of reusing `key_value::Error` (which carries `NoSuchStore`).
- `option<u64>` TTL is carried over FFI as a plain `u64` with `0` meaning "no expiry", avoiding an extra flag/pointer parameter for a value that has no meaningful zero case.
- Host status codes follow the real ProxyWasm status enum (`0` ok, `1` not found, `2` bad argument — which also carries access denial, as in `key_value` — `10` internal failure); "not found" is folded into `Ok(None)` / `Ok(false)` / no-op per the WIT contract. Note `reference/ERROR_CODES.md` previously listed `3`/`6` for these, which does not match the host enum; corrected in the same change.

### Changes
- `src/proxywasm/cache.rs` — new module: `get`, `set`, `delete`, `exists`, `incr`, `expire`, `purge`, `purge_prefix`
- `src/proxywasm/mod.rs` — `pub mod cache`, eight `proxy_cache_*` FFI declarations, module docs
- `context/architecture/HOST_SDK_CONTRACT.md` — documented the `proxy_cache_*` FFI functions
- `examples/cdn/cache/` — new CDN example exercising all eight operations via query parameters, modelled on `examples/cdn/key_value/` (no `store` param — the cache has no named stores)
- `examples/README.md` — listed the new CDN example
- `fastedge-plugin-source/manifest.json` — `cdn-cache-blueprint` / `cdn-cache-pattern` source + target entries

### Follow-up
- The `proxy_cache_*` symbol names and signatures were derived from the existing `proxy_kv_store_*` convention — they must be confirmed against the host implementation before release.
- `examples/cdn/cache/Cargo.toml` uses a path dependency (`fastedge = { path = "../../.." }`) because `proxywasm::cache` is not in the published 0.4.2 crate. Every other example uses the registry dep — switch this one to `{ version = "0.4", features = ["proxywasm"] }` once the module is published.
- Per `context/PLUGIN_CONTRACT.md` steps 3-4, the `fastedge-plugin` repo still needs intent files (`cdn/cache-rust.md`, `cdn/examples-cache-rust.md`) and placeholder reference files at the mapped target paths, or the next sync will fail for the two new manifest entries.

---

## [2026-04-07] — Migrated Rust examples from FastEdge-examples

### Overview
Migrated all Rust examples from the FastEdge-examples repository into this SDK repo, completing the pattern already established for JavaScript (FastEdge-sdk-js) and AssemblyScript (proxy-wasm-sdk-as).

### Examples Added

**CDN (proxy-wasm):**
- `jwt` — JWT token validation (signature + expiration)
- `md2html` — Markdown-to-HTML conversion in response body
- `convert_image` — Image-to-AVIF conversion with configurable quality/speed
- `custom_error_pages` — Branded error pages using Handlebars templates (includes build.rs, images, message templates)
- `geoblock` — Country-based request blocking with optional time windows

**HTTP basic (sync):**
- `s3upload` — S3 file upload via signed URLs
- `smart_switch` — SmartThings API device toggling

### Decisions
- Each example follows the existing standalone pattern: empty `[workspace]`, crates.io dependencies (not path deps), `src/lib.rs`, own README
- `markdown` and `kv-store` from FastEdge-examples were **not** migrated — they duplicate `markdown_render` and `key_value` already in this repo
- `custom_error_pages` had its Tailwind CSS dependency removed — replaced with hand-written CSS (~60 lines) covering the exact utility classes used. Removed `package.json`, `tailwind.css`, `.prettierrc`
- `custom_error_pages` had a bug fix: `on_http_response_body` previously defaulted `status_code` to 200 when `response.status` was missing/invalid, which could replace successful responses with the error template. Now returns `Action::Continue` early if the property is missing, not 2 bytes, or outside 4xx/5xx
- `custom_error_pages` includes 6 fastedge-test fixtures for testing different error states via the built-in responder's `x-debugger-status` header
- Renamed `tailwind_styles` to `styles` in both Rust source and Handlebars template

### Files Updated
- `examples/README.md` — Added all 7 new examples to the tables
- `examples/cdn/` — 5 new example directories
- `examples/http/basic/` — 2 new example directories

---

## [2026-03-31] — Added Host-Side Context (Contract, Lifecycle, Properties, Errors)

### Overview
Added 4 new context files documenting the host-SDK relationship from the SDK developer's perspective. Based on research of the host runtime source code (rust_host/proxywasm), distilled to high-level concepts without exposing proprietary implementation details.

### Decisions
- Host internals are proprietary — context docs describe the **contract** (what the SDK developer needs to know), not the implementation
- Properties, error codes, and lifecycle phases documented as reference material for debugging and development
- HTTP callout pause/resume mechanism documented as a conceptual flow — this was a gap that made CDN-mode development harder to understand

### Files Created
- `context/architecture/HOST_SDK_CONTRACT.md` — ABI contract, FFI functions, memory conventions, execution constraints
- `context/architecture/REQUEST_LIFECYCLE.md` — Handler phases, HTTP callout pause/resume, local response short-circuit
- `context/reference/PROPERTIES_REFERENCE.md` — Available request properties (geo, IP, host, tracing)
- `context/reference/ERROR_CODES.md` — Host status codes (3100-3120), SDK errors, module errors

### Files Updated
- `context/CONTEXT_INDEX.md` — Added entries for all 4 new files + 5 new decision tree scenarios
- `context/architecture/RUNTIME_ARCHITECTURE.md` — Cross-references to HOST_SDK_CONTRACT and REQUEST_LIFECYCLE
- `context/architecture/SDK_ARCHITECTURE.md` — Added HTTP callout pause/resume mention + host constraint note
- `CLAUDE.md` — Updated context organization tree + decision tree table

---

## [2026-03-31] — Documented Two Handler Patterns

### Overview
Added documentation for `#[wstd::http_server]` (async, WASI-HTTP) alongside `#[fastedge::http]` (sync, original).

### Decisions
- `#[wstd::http_server]` is the recommended approach for new apps — documented as the forward path
- `#[fastedge::http]` is the original basic pattern — `#[wstd::http_server]` is preferred for new apps
- New examples should use the wstd async pattern, not fastedge sync
- Updated all context docs (SDK_ARCHITECTURE, PROJECT_OVERVIEW, CONTEXT_INDEX, CLAUDE.md) to reflect both patterns

---

## [2026-03-31] — Context System Created

### Overview

Established discovery-based context system (CLAUDE.md + context/) for AI agent discoverability, following the pattern used by FastEdge-sdk-js and fastedge-test.

### Decisions

- Followed the **FastEdge-sdk-js pattern** (lean SDK-style) rather than fastedge-test (full-stack app with more surface area)
- Content distilled from existing `AGENTS.md` (827 lines) and `DOCUMENTATION.md` (844 lines) into structured context/ files
- `AGENTS.md` converted to a pointer file directing agents to `CLAUDE.md`
- `DOCUMENTATION.md` removed — all content absorbed into context/
- Context docs kept under 170 lines each for single-sitting reads

### Files Created

- `CLAUDE.md` — entry point for AI agents
- `context/CONTEXT_INDEX.md` — discovery hub
- `context/PROJECT_OVERVIEW.md` — lightweight overview
- `context/architecture/SDK_ARCHITECTURE.md` — core architecture
- `context/architecture/RUNTIME_ARCHITECTURE.md` — WIT + runtime
- `context/development/BUILD_AND_CI.md` — build system + CI
- `context/CHANGELOG.md` — this file
