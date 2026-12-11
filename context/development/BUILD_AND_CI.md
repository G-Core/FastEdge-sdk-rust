# Build System and CI

## Workspace Configuration

Root `Cargo.toml` defines a workspace:

```toml
[workspace]
members = ["derive"]

[workspace.package]
version = "0.3.5"
edition = "2021"
license = "Apache-2.0"
```

Both `fastedge` and `fastedge-derive` share the workspace version. Examples are standalone crates with `path = "../.."` dependencies.

---

## Build Target

**Default target**: `wasm32-wasip1` (WebAssembly System Interface Preview 1)

Set in `.cargo/config.toml`:
```toml
[build]
target = "wasm32-wasip1"
```

This means `cargo build` defaults to WASM output without needing `--target`.

---

## Common Commands

| Command | Purpose |
|---------|---------|
| `rustup target add wasm32-wasip1` | One-time setup |
| `cargo build --release` | Release build (WASM) |
| `cargo check` | Type-check without building |
| `cargo clippy --all-targets --all-features` | Lint |
| `cargo fmt` | Format code |
| `cargo test` | Run Rust-native tests (not WASM) |
| `cargo build --release --package <name>` | Build a specific example |
| `cargo doc` | Generate documentation |
| `cargo clean` | Clear build artifacts (useful after WIT changes) |

---

## Build Outputs

- Debug: `target/wasm32-wasip1/debug/*.wasm`
- Release: `target/wasm32-wasip1/release/*.wasm`

Examples build as `cdylib` (dynamic library), producing `.wasm` files.

---

## CI Pipeline (`.github/workflows/ci.yaml`)

Triggered on every push. Steps:

1. **Checkout** with submodules (recursive)
2. **Setup Rust** with `wasm32-wasip1` target
3. **Security audit**: `cargo-audit` on binary crate
4. **Build**: `cargo build --release --all-features`
5. **Documentation**: `cargo doc`
6. **Lint**: `cargo clippy --all-targets --all-features`
7. **Tests**: unit tests and doctests on the host target (the default target in `.cargo/config.toml` is `wasm32-wasip1`, which cannot run them): `cargo test --workspace --all-features --target <host>`, plus the unit tests with `--no-default-features`. Doctest-only crates (`anyhow`, `proxy-wasm`, `wstd`) are dev-dependencies. Doctests for code that defines its own entry point (`#[fastedge::http] fn main(req)`, `proxy_wasm::main!`) carry a hidden `# #![no_main]` line.
8. **Strict check without default features**: `cargo check --no-default-features` (with and without `json`). Code used only by the `proxywasm` feature (e.g. `helper::deserialize_list`) must be gated on it, or `-Dwarnings` fails on dead code.

A second job, **audit-examples**, runs `cargo audit` on every example `Cargo.lock` (the `rustsec/audit-check` step only scans the root lockfile). Only vulnerabilities fail it; unmaintained and yanked crates are warnings. `RUSTSEC-2023-0071` (`rsa`) is ignored for `examples/cdn/jwt` only: the example uses HS256 and never runs an RSA operation.

Environment: `RUSTFLAGS="-Dwarnings"` — all warnings treated as errors.

## Build Examples (`.github/workflows/build-examples.yaml`)

Builds every example (`examples/cdn/*` and `examples/http/basic/*` for `wasm32-wasip1`, `examples/http/wasi/*` for `wasm32-wasip2`) on stable Rust, **against the SDK in the checkout**: for examples that depend on `fastedge`, it runs `cargo update --package fastedge` and `cargo build --locked` with `--config 'patch.crates-io.fastedge.path="$GITHUB_WORKSPACE"'`. All other dependencies stay pinned by the example's own `Cargo.lock`; the repository files are not changed. `./build-examples.sh` does the same locally and restores each example's `Cargo.lock` afterwards (`FASTEDGE_FROM_REGISTRY=1` builds against crates.io instead).

If `fastedge` still resolves from crates.io after the update (the patch was not used), the job fails. This happens when the SDK version moves past the example's requirement, e.g. after a release bumps the workspace to 0.5.0 while examples still ask for `fastedge = "0.4"`: bump the examples' requirement together with the release.

---

## Release Pipeline (`.github/workflows/release.yml`)

Triggered on push to `main` or manual `workflow_dispatch`. Two jobs:

### 1. Prepare

- Analyzes conventional commits since last release
- Determines version bump (major/minor/patch)
- Creates a version bump PR

Manual inputs: `bump` (`patch` / `minor` / `major` / `prerelease` / `release`) and `pre_id` (e.g. `beta`, `rc`):

| Current | bump | pre_id | New |
|---------|------|--------|-----|
| `0.4.5` | `minor` | | `0.5.0` |
| `0.4.5` | `minor` | `beta` | `0.5.0-beta.1` |
| `0.5.0-beta.1` | `prerelease` | | `0.5.0-beta.2` |
| `0.5.0-beta.2` | `prerelease` | `rc` | `0.5.0-rc.1` |
| `0.5.0-rc.1` | `release` | | `0.5.0` |

The `fastedge-derive` requirement in `Cargo.toml` and the `fastedge` requirement in every example's
`Cargo.toml` follow the new version: `"X.Y"` for a stable release, `"=X.Y.Z-label.N"` for a pre-release,
because Cargo selects a pre-release only when the requirement names it.

### 2. Publish

- Tags release as `v{version}`
- Creates GitHub release (marked pre-release, and not latest, for `X.Y.Z-label.N`)
- Publishes `fastedge-derive` to crates.io first (dependency)
- Publishes `fastedge` to crates.io second

Version management uses `release-plz` (config in `release-plz.toml`).

---

## FOSSA Compliance (`.github/workflows/fossa.yml`)

License compliance checking via FOSSA. Runs on push to ensure all dependencies meet licensing requirements.

---

## Dependency Updates (`.github/dependabot.yml`)

Dependabot opens weekly grouped update PRs for three scopes: the root SDK workspace, every example crate (`examples/cdn/*`, `examples/http/basic/*`, `examples/http/wasi/*` — each is its own workspace root with its own `Cargo.lock`), and the GitHub Actions used by the workflows.

Known RustSec warnings with no upstream fix (informational, not vulnerabilities):
- `instant` (unmaintained) — via `wstd 0.6` → `futures-lite 1` → `fastrand 1`, in the wasi examples
- `paste` (unmaintained) — via `ravif` → `rav1e`, in `examples/cdn/convert_image`

---

## Example Build Pattern

Each example is a **standalone crate** that must be independent of the root workspace. Every example `Cargo.toml` **must** start with an empty `[workspace]` table — this tells Cargo the example is its own workspace root and prevents it from being absorbed by the parent SDK workspace.

```toml
# examples/http/basic/hello_world/Cargo.toml
[workspace]

[package]
name = "hello-world"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
fastedge = "0.4"
anyhow = "1.0"
```

Examples depend on the published crate so they can be copied out of the repository unchanged; CI builds them against the repository SDK (see Build Examples above).

**CRITICAL: The `[workspace]` line is required.** Without it, Cargo walks up the directory tree, finds the root `Cargo.toml`, and fails because the example isn't listed as a workspace member. This breaks standalone builds from within the example directory (e.g., from IDE extensions or `cd examples/http/basic/hello_world && cargo build`).

Build (from the example directory): `cargo build --release --target wasm32-wasip1`
Output: `target/wasm32-wasip1/release/hello_world.wasm`

---

## Size Optimization

For production WASM binaries:

```toml
[profile.release]
opt-level = "z"    # Optimize for size
lto = true         # Link-time optimization
codegen-units = 1  # Single codegen unit
strip = true       # Remove debug info
```

Optional post-build: `wasm-opt -Oz -o output.wasm input.wasm` (requires binaryen).

---

**Last Updated**: March 2026
