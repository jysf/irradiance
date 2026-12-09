#!/usr/bin/env bash
# scripts/semver-guard-red-proof.sh — PATCH-011. oracle-must-be-shown-red for
# the "default features" half of scripts/semver-checks-guarded.sh.
#
# The guard runs cargo-semver-checks twice, once labelled "default features".
# That run had no `--default-features`, so the tool's own heuristic enabled this
# crate's ordinary opt-in features (`write`), and an API moved behind `write`
# was still visible to it. This proves the repaired run sees the move, on a
# throwaway crate with a feature `write` that is not a default feature:
#
#   baseline   semverproof 0.1.0: `pub fn moved()`, always compiled
#   honest     the same source: the guard passes (control)
#   red        `moved` now only under `#[cfg(feature = "write")]`: the guard
#              fails, in the "default features" run, while the "--all-features"
#              run (which still contains `moved`) reports nothing
#   unfixed    the guard with `--default-features` removed, the shape before
#              PATCH-011, lets the red crate through (exit 0): the red crate is
#              a real discriminator, not a failure for any reason
#
# Offline, no dependencies, nothing outside a temp directory. Exit 0 when every
# case behaves, 1 naming the first that does not.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
GUARD="$ROOT/scripts/semver-checks-guarded.sh"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

fail() { echo "✗ semver-guard red-proof: $*" >&2; exit 1; }

# make_crate <dir> <lib.rs body>
make_crate() {
    mkdir -p "$1/src"
    cat >"$1/Cargo.toml" <<'TOML'
[package]
name = "semverproof"
version = "0.1.0"
edition = "2021"

[features]
write = []
TOML
    printf '%s\n' "$2" >"$1/src/lib.rs"
}

make_crate "$WORK/baseline" 'pub fn moved() {}'
make_crate "$WORK/honest" 'pub fn moved() {}'
make_crate "$WORK/red" '#[cfg(feature = "write")]
pub fn moved() {}'

# The guard as it was before PATCH-011.
sed 's/ --default-features//' "$GUARD" >"$WORK/unfixed-guard.sh"
cmp -s "$GUARD" "$WORK/unfixed-guard.sh" && fail "the guard has no --default-features to remove"

# run_guard <guard> <crate dir>: sets out (combined, colour stripped) and rc.
run_guard() {
    set +e
    out="$(cd "$2" && CARGO_NET_OFFLINE=true bash "$1" run semver-guard-red-proof minor \
        --baseline-root "$WORK/baseline" 2>&1 | sed $'s/\x1b\\[[0-9;]*[A-Za-z]//g')"
    rc=${PIPESTATUS[0]}
    set -e
}

# The part of $out between the "default features" and "--all-features" headers.
default_section() { sed -n '/^── default features/,/^── --all-features/p' <<<"$out"; }
all_features_section() { sed -n '/^── --all-features/,$p' <<<"$out"; }

# control: an honest tree passes both runs.
run_guard "$GUARD" "$WORK/honest"
[ "$rc" -eq 0 ] || fail "control: the guard failed on an honest crate (exit $rc): $out"
grep -q '^── default features' <<<"$out" || fail "control: no default-features run was printed"
grep -q '^── --all-features' <<<"$out" || fail "control: no all-features run was printed"
echo "✓ control: honest crate passes both runs"

# red: moved behind `write`, caught by the default-features run alone.
run_guard "$GUARD" "$WORK/red"
[ "$rc" -ne 0 ] || fail "red: the guard passed a crate that moved an API behind a non-default feature: $out"
default_section | grep -q 'function_missing' \
    || fail "red: the default-features run did not report the missing function: $out"
if all_features_section | grep -q 'function_missing'; then
    fail "red: the all-features run reported it too, so this is not the default-feature case: $out"
fi
echo "✓ red: the default-features run fails on the API moved behind write; all-features sees nothing"

# unfixed: without the flag the same crate passes, so the red above is the fix.
run_guard "$WORK/unfixed-guard.sh" "$WORK/red"
[ "$rc" -eq 0 ] || fail "unfixed: expected the pre-PATCH-011 guard to pass the red crate (exit $rc): $out"
echo "✓ unfixed: the guard without --default-features passes the same crate (the gap)"
