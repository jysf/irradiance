#!/usr/bin/env bash
# scripts/semver-checks-guarded.sh — the release-type check and the 0-checks
# guard shared by `just semver-check` and `just semver-check-offline`
# (PATCH-009, then its verify's punch items P-1 and P-2).
#
#   semver-checks-guarded.sh validate <recipe> <release_type>
#   semver-checks-guarded.sh run <recipe> <release_type> [cargo semver-checks args...]
#
# `validate` accepts `minor` or `patch` and refuses everything else. `major` is
# refused by name: cargo-semver-checks runs 0 checks for it (every change is
# allowed), and it is also what the tool infers for a 0.x minor bump.
#
# `run` validates, then runs `cargo semver-checks --release-type <release_type>`
# with the extra arguments twice, `--default-features` and then `--all-features`,
# and fails unless EACH run printed a summary line reporting a positive number of
# checks ("Checked [ 0.011s] 202 checks: ..."). The output is read with ANSI
# colour codes stripped (CARGO_TERM_COLOR=always colours it), and the guard asks
# for a positive count rather than refusing a zero, so a missing or reworded
# summary line fails too. The first run passes `--default-features` explicitly:
# without it the tool's own heuristic enables every feature but `unstable`,
# `nightly`, `bench`, `no_std` and the underscore ones, so this crate's opt-in
# `write` feature was ON in the run labelled "default features", and an API
# moved behind `write` went unseen by it (PATCH-011; scripts/
# semver-guard-red-proof.sh proves it). The verify found the plain-text "0 checks" match let
# a coloured zero and a missing line through.
#
# Environment (for example CARGO_NET_OFFLINE) passes through to cargo.
set -euo pipefail

usage() {
    echo "usage: $0 validate|run <recipe> <release_type> [cargo semver-checks args...]" >&2
    exit 2
}

[ "$#" -ge 3 ] || usage
mode="$1"
recipe="$2"
release_type="$3"
shift 3

case "$release_type" in
    minor|patch) ;;
    major)
        echo "$recipe: release_type major runs 0 checks (every change is allowed); use minor or patch" >&2
        exit 1 ;;
    *)
        echo "$recipe: release_type must be minor or patch, not '$release_type'" >&2
        exit 1 ;;
esac

case "$mode" in
    validate) exit 0 ;;
    run) ;;
    *) usage ;;
esac

out="$(mktemp)"
trap 'rm -f "$out"' EXIT

# One cargo-semver-checks run on one feature set, guarded.
check() {
    local label="$1"
    shift
    echo "── $label"
    cargo semver-checks --release-type "$release_type" "$@" 2>&1 | tee "$out"
    # Strip colour (ESC [ ... letter) before matching; the tool colours its
    # status words when CARGO_TERM_COLOR=always or a terminal is attached.
    local plain
    plain="$(sed $'s/\x1b\\[[0-9;]*[A-Za-z]//g' "$out")"
    # A positive count is required, and no summary line may report zero (a
    # workspace run prints one line per package).
    if ! grep -Eq 'Checked \[[^]]*\] +[1-9][0-9]* checks' <<<"$plain" \
        || grep -Eq 'Checked \[[^]]*\] +0+ checks' <<<"$plain"; then
        echo "$recipe: the $label run above did not report a positive number of checks" >&2
        echo "  (no \"Checked [...] N checks\" line with N > 0: a vacuous run, or the summary line is missing or reworded); that is not a pass" >&2
        exit 1
    fi
}

check "default features" --default-features "$@"
check "--all-features" "$@" --all-features
