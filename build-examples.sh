#!/usr/bin/env bash
# Build all FastEdge SDK examples.
#
# Each example is a standalone crate (its own [workspace] root), so a single
# cargo build from the repo root won't pick them up. This script iterates over
# each example directory and runs `cargo build --release` with the right target.
#
# Targets:
#   examples/cdn/*          -> wasm32-wasip1
#   examples/http/basic/*   -> wasm32-wasip1
#   examples/http/wasi/*    -> wasm32-wasip2
#
# Examples depend on `fastedge` from crates.io; like CI, this script builds
# them against the SDK in this checkout instead (a `patch.crates-io` override).
# The example's Cargo.lock is restored afterwards, so the working tree is
# left unchanged. Set FASTEDGE_FROM_REGISTRY=1 to build against crates.io.
#
# Usage:
#   ./build-examples.sh                # build everything
#   ./build-examples.sh cdn            # build only CDN examples
#   ./build-examples.sh http-basic     # build only http/basic examples
#   ./build-examples.sh http-wasi      # build only http/wasi examples
#   ./build-examples.sh update         # cargo update every example's Cargo.lock
#   ./build-examples.sh clean          # cargo clean every example

set -u

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$REPO_ROOT"

GROUP="${1:-all}"

PATCH="patch.crates-io.fastedge.path=\"$REPO_ROOT\""

# Build one example; against the repo SDK when it depends on fastedge.
build_example() {
    local target="$1"
    if [ -n "${FASTEDGE_FROM_REGISTRY:-}" ] || ! grep -q '^name = "fastedge"$' Cargo.lock; then
        cargo build --release --locked --target "$target"
        return
    fi
    local saved rc
    saved="$(mktemp)" || return 1
    cp Cargo.lock "$saved" || return 1
    if cargo update --package fastedge --config "$PATCH" \
        && ! grep -A2 '^name = "fastedge"$' Cargo.lock | grep -q '^source = "registry'; then
        cargo build --release --locked --target "$target" --config "$PATCH"
        rc=$?
    else
        echo "fastedge still resolves from crates.io; update the example's fastedge version requirement" >&2
        rc=1
    fi
    cp "$saved" Cargo.lock
    rm -f "$saved"
    return $rc
}

PASSED=()
FAILED=()
SKIPPED=()

build_group() {
    local label="$1"
    local target="$2"
    local glob="$3"

    shopt -s nullglob
    local dirs=($glob)
    shopt -u nullglob

    if [ ${#dirs[@]} -eq 0 ]; then
        echo "[$label] no example directories matched: $glob"
        return
    fi

    echo
    echo "=========================================="
    echo "  Building $label (target: $target)"
    echo "=========================================="

    for dir in "${dirs[@]}"; do
        [ -f "$dir/Cargo.toml" ] || { SKIPPED+=("$dir (no Cargo.toml)"); continue; }
        local name="${dir#$REPO_ROOT/}"
        echo
        echo "--- $name ---"
        if (cd "$dir" && build_example "$target"); then
            PASSED+=("$name")
        else
            FAILED+=("$name")
        fi
    done
}

update_group() {
    local label="$1"
    local glob="$2"

    shopt -s nullglob
    local dirs=($glob)
    shopt -u nullglob

    if [ ${#dirs[@]} -eq 0 ]; then
        echo "[$label] no example directories matched: $glob"
        return
    fi

    echo
    echo "=========================================="
    echo "  Updating $label (cargo update)"
    echo "=========================================="

    for dir in "${dirs[@]}"; do
        [ -f "$dir/Cargo.toml" ] || { SKIPPED+=("$dir (no Cargo.toml)"); continue; }
        local name="${dir#$REPO_ROOT/}"
        echo
        echo "--- $name ---"
        if (cd "$dir" && cargo update); then
            PASSED+=("$name")
        else
            FAILED+=("$name")
        fi
    done
}

clean_group() {
    local label="$1"
    local glob="$2"

    shopt -s nullglob
    local dirs=($glob)
    shopt -u nullglob

    if [ ${#dirs[@]} -eq 0 ]; then
        echo "[$label] no example directories matched: $glob"
        return
    fi

    echo
    echo "=========================================="
    echo "  Cleaning $label"
    echo "=========================================="

    for dir in "${dirs[@]}"; do
        [ -f "$dir/Cargo.toml" ] || { SKIPPED+=("$dir (no Cargo.toml)"); continue; }
        local name="${dir#$REPO_ROOT/}"
        echo
        echo "--- $name ---"
        if (cd "$dir" && cargo clean); then
            PASSED+=("$name")
        else
            FAILED+=("$name")
        fi
    done
}

case "$GROUP" in
    cdn)
        build_group "cdn" "wasm32-wasip1" "$REPO_ROOT/examples/cdn/*/"
        ;;
    http-basic)
        build_group "http/basic" "wasm32-wasip1" "$REPO_ROOT/examples/http/basic/*/"
        ;;
    http-wasi)
        build_group "http/wasi" "wasm32-wasip2" "$REPO_ROOT/examples/http/wasi/*/"
        ;;
    all)
        build_group "cdn"        "wasm32-wasip1" "$REPO_ROOT/examples/cdn/*/"
        build_group "http/basic" "wasm32-wasip1" "$REPO_ROOT/examples/http/basic/*/"
        build_group "http/wasi"  "wasm32-wasip2" "$REPO_ROOT/examples/http/wasi/*/"
        ;;
    update)
        update_group "cdn"        "$REPO_ROOT/examples/cdn/*/"
        update_group "http/basic" "$REPO_ROOT/examples/http/basic/*/"
        update_group "http/wasi"  "$REPO_ROOT/examples/http/wasi/*/"
        ;;
    clean)
        clean_group "cdn"        "$REPO_ROOT/examples/cdn/*/"
        clean_group "http/basic" "$REPO_ROOT/examples/http/basic/*/"
        clean_group "http/wasi"  "$REPO_ROOT/examples/http/wasi/*/"
        ;;
    *)
        echo "Unknown group: $GROUP" >&2
        echo "Usage: $0 [all|cdn|http-basic|http-wasi|update|clean]" >&2
        exit 2
        ;;
esac

echo
echo "=========================================="
echo "  Summary"
echo "=========================================="
echo "  passed:  ${#PASSED[@]}"
echo "  failed:  ${#FAILED[@]}"
echo "  skipped: ${#SKIPPED[@]}"

if [ ${#FAILED[@]} -gt 0 ]; then
    echo
    echo "Failed examples:"
    for f in "${FAILED[@]}"; do echo "  - $f"; done
    exit 1
fi
