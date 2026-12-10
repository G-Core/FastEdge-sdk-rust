# Agent Decision Log

This file tracks agent decisions, architectural changes, and context for future agents working in this repository. It is **not** related to the root `CHANGELOG.md` which tracks release versions.

---

## [2026-12-10] — CI runs tests, audits examples, builds examples against the repo SDK (FAST-43)

### Overview
CI now runs unit tests and doctests, checks the build without default features, scans every example lockfile with RustSec, and builds the examples against the SDK in the checkout.

### Decisions
- Examples keep `fastedge = "0.4"` from crates.io (copyable as is), but Build Examples patches `fastedge` to the checkout (`cargo update --package fastedge` + `--locked` build with `patch.crates-io`). Chosen with the user over keeping the crates.io build (never tests the SDK being changed) or running both (one of the two always fails between a breaking change and its release). The job fails if the patch is not used, so a version bump that leaves examples behind cannot silently fall back to crates.io.
- This immediately caught `examples/cdn/large_env_variable` breaking on the `proxywasm::dictionary::get` `Result` API (#101); adapted here. It now builds only against the repo SDK until 0.5.0 is released.
- Doctests: dev-dependencies `anyhow`, `proxy-wasm`, `wstd` instead of `ignore`, so the examples are compiled. Handlers named `main` and `proxy_wasm::main!` (which defines `extern "C" fn main` on native targets) get a hidden `# #![no_main]`; the visible examples are unchanged. The Component Model `dictionary` example was wrong (`get` returns `Option<String>`) and is fixed.
- `helper::deserialize_list` and its tests are gated on `proxywasm`, so `--no-default-features` builds with `-Dwarnings`.
- Example audit uses `cargo audit` per lockfile; only vulnerabilities fail. `RUSTSEC-2023-0071` (`rsa`, HS256-only `cdn/jwt`) is ignored for that lockfile only.
- Example lockfiles are not refreshed to `fastedge` 0.4.5 here: CI no longer uses the locked `fastedge`, and Dependabot (#103) keeps it current.

### Changes
- `.github/workflows/ci.yaml` — tests and doctests on the host target, `--no-default-features` checks, `audit-examples` job
- `.github/workflows/build-examples.yaml` — one step that builds all examples against the repo SDK
- `Cargo.toml` — doctest dev-dependencies
- `src/lib.rs`, `src/proxywasm/cache.rs`, `src/proxywasm/key_value.rs` — doctests compile
- `src/helper.rs` — `deserialize_list` behind `proxywasm`
- `examples/cdn/large_env_variable/src/lib.rs` — handles `dictionary::get` as `Result`
- `context/development/BUILD_AND_CI.md` — CI, Build Examples, example dependency pattern

---

## [2026-12-10] — Header values and sorted-set decoding (FAST-43)

### Overview
Non-UTF-8 header values are no longer corrupted, and sorted-set replies keep empty members and reject truncated entries.

### Decisions
- Header values (WIT `string`): valid UTF-8 is kept as is; any other value is mapped byte by byte to U+0000..=U+00FF (the Latin-1 / WHATWG isomorphic-decode mapping) instead of `from_utf8_lossy`. This is not an assumption that headers are Latin-1 (they carry no charset): it is the only byte-to-char mapping that accepts any bytes and keeps distinct values distinct. It is not reversible for the recipient: the host sends UTF-8, so `caf\xE9` arrives as the same `café` a UTF-8 value would. Windows-1252 (5 undefined bytes) and charset detection (unreliable on short values) were rejected. Chosen with the user over keeping lossy (loses information, merges distinct values), rejecting (breaks apps that forward obs-text from origins) and dropping the header. Exact bytes still cannot cross the WIT `string` boundary: the host sends the characters as UTF-8. Applies to `#[fastedge::http]` responses and `send_request` requests only; `wstd` / `wasi:http` carries bytes.
- Sorted sets: `split_score` replaces the `len > 8` check, so an empty member keeps its score instead of becoming `(vec![], 0.0)`, and an entry shorter than 8 bytes fails the whole reply with `Error::Other("invalid list returned by host")` instead of a placeholder.

### Changes
- `src/helper.rs` — `header_value_to_string` and tests
- `src/lib.rs`, `src/http_client.rs` — use it; tests expect `café` for `caf\xE9`
- `src/proxywasm/key_value.rs` — `split_score` shared by `zrange_by_score` and `zscan`, tests, rustdoc
- `fastedge-plugin-source/.generation-config.md`, `context/architecture/SDK_ARCHITECTURE.md`, `context/architecture/HOST_SDK_CONTRACT.md` — new behavior
- `docs/` regenerated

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

## [2026-12-09] — SDK hardening: handler errors, KV list decoding, ProxyWasm panics (FAST-43)

### Overview
Removed three ways a host reply or an app error could leak internals or trap the guest: `#[fastedge::http]` error bodies, `deserialize_list` bounds, and panics in `proxywasm::dictionary` / `proxywasm::utils`.

### Decisions
- `#[fastedge::http]` returns a generic `Internal Server Error` body and prints the error to stdout (the only captured log stream) instead of copying `error.to_string()` into the response, which could expose backend addresses, queries or credentials.
- `deserialize_list` returns `Option` and validates every count, size and offset with checked arithmetic; the three `key_value` callers (`zrange_by_score`, `scan`, `zscan`) map `None` to `Error::Other("invalid list returned by host")`. An empty buffer is still an empty list; a 1–3 byte buffer is now an error instead of an empty list.
- `proxywasm::dictionary::get` → `Result<Option<String>, u32>` and `proxywasm::utils::set_user_diag` → `Result<(), u32>`: chosen (with the user) over keeping the signatures and swallowing errors, so callers can handle host failures. `u32` status matches `proxywasm::secret`. This is a breaking change for the `proxywasm` feature (next release must be 0.5.0); the host ABI is unchanged.
- The sorted-set decoders' `> size_of::<f64>()` check (empty members) is a separate FAST-43 correctness item and is left unchanged here.

### Changes
- `derive/src/lib.rs` — generic 500 body, error written to stdout with an ignored-on-failure `write_fmt` (a failed log write must not trap the guest before the response); doc comment updated
- `src/helper.rs` — bounds-checked `deserialize_list` with a fallible `try_reserve_exact` for the item vector, tests for empty, truncated and oversized lists
- `src/proxywasm/key_value.rs` — callers propagate an invalid list as `Error::Other`
- `src/proxywasm/dictionary.rs`, `src/proxywasm/utils.rs` — return `Result<_, u32>` instead of panicking; docs updated
- `fastedge-plugin-source/.generation-config.md`, `context/architecture/SDK_ARCHITECTURE.md`, `context/reference/ERROR_CODES.md` — new error and signature behavior
- `examples/cdn/large_env_variable` still uses `fastedge = "0.4"` from crates.io; it needs `dictionary::get(...)` handled as a `Result` when it moves to 0.5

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
