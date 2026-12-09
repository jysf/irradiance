#!/usr/bin/env bash
# scripts/package-targets-check-red-proof.sh — proves scripts/package-targets-check.sh
# inspects the archive it built, and no other (PATCH-005; STAGE-042 finding 5;
# `oracle-must-be-shown-red` covers gates).
#
# Until PATCH-005 the check ran `cargo package` and then read the archive from a
# hard-coded `$ROOT/target/package/`. Cargo writes it under the target dir it
# was given, so with CARGO_TARGET_DIR (or build.target-dir) pointed elsewhere
# the check either reported a missing archive, or inspected whatever stale
# archive of the same name-version was lying in `$ROOT/target/package/`.
#
# Every scenario runs the check over a temp copy of the crate (with the check
# itself copied in, so its `$ROOT` is the copy) with the target dir pointed
# OUTSIDE the copy: by CARGO_TARGET_DIR in 1-3, and by the two other ways cargo
# takes one in 4-5. The working tree is never written to.
#
#   1. CONTROL — a clean copy, nothing planted. The check must pass. (Before
#      the fix: "cargo package succeeded but …/target/package/….crate is
#      missing".)
#   2. STALE BAD ARCHIVE — a clean copy, with an archive built from the
#      pre-SPEC-055 manifest (required-features stripped) planted at
#      `copy/target/package/<name>-<version>.crate`. The check must pass: the
#      crate it builds is clean. (Before the fix: a false red, "the PACKAGED
#      crate's default build produced executable(s): irr", about an archive
#      it never built.)
#   3. STALE GOOD ARCHIVE OVER A BROKEN PACKAGE — the copy's `include` is
#      narrowed so the packaged crate omits every module file and cannot build,
#      and an archive built from the clean copy is planted as in 2. The check
#      must FAIL at the packaged build. (Before the fix: a false green — it
#      built the planted archive, not the broken one cargo had just written.)
#   4. STALE BAD ARCHIVE, TARGET DIR FROM A CARGO CONFIG — as 2, but the target
#      dir comes from `build.target-dir` in the copy's `.cargo/config.toml`, with
#      CARGO_TARGET_DIR unset. The check must pass.
#   5. STALE BAD ARCHIVE, TARGET DIR FROM CARGO_BUILD_TARGET_DIR — as 2, with
#      CARGO_TARGET_DIR unset. The check must pass.
#   4 and 5 are what pin `--target-dir`: a half-fix that reads the archive from
#   `${CARGO_TARGET_DIR:-$ROOT/target}` passes 1-3 but fails both (ship of
#   PATCH-005, verify note N-1).
#
# Scenario 1 is the negative control (DEC-009): if the check fails a clean
# crate, the other scenarios cannot say which archive it inspected, and the
# summary says so instead of blaming the archive.
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

fail() { printf '✗ package-targets-check red-proof: %s\n' "$1" >&2; exit 1; }

CHECK="${SCRIPT_DIR}/package-targets-check.sh"
[ -x "${CHECK}" ] || fail "missing or non-executable ${CHECK} — there is no check to prove"
command -v python3 >/dev/null 2>&1 || fail "python3 is not on PATH — the check needs it. Not running is not passing."

cd "$ROOT"
NAME_VERSION="$(cargo metadata --no-deps --format-version 1 | python3 -c '
import json, sys
pkgs = json.load(sys.stdin)["packages"]
p = [p for p in pkgs if p["name"] == "irradiance"][0]
print(p["name"] + "-" + p["version"])
')"

# A temp copy of what `cargo package` needs (the manifest's `include` list),
# plus the check itself under scripts/ so the check's $ROOT is the copy.
make_copy() { # dest
    local dest="$1"
    mkdir -p "${dest}/scripts"
    cp "${ROOT}/Cargo.toml" "${dest}/"
    [ -f "${ROOT}/Cargo.lock" ] && cp "${ROOT}/Cargo.lock" "${dest}/"
    local f
    for f in README.md LICENSE-MIT LICENSE-APACHE; do
        [ -f "${ROOT}/${f}" ] && cp "${ROOT}/${f}" "${dest}/"
    done
    # -L: a symlinked src must be copied as files, or mutating the copy writes
    # through to the real tree.
    cp -RL "${ROOT}/src" "${dest}/src"
    cp "${CHECK}" "${dest}/scripts/"
}

# Package a copy into a target dir of its own and print the archive's path.
package_copy() { # copy target-dir
    (cd "$1" && cargo package --quiet --allow-dirty --no-verify --target-dir "$2" >/dev/null 2>&1) \
        || fail "could not build a fixture archive from $1"
    [ -f "$2/package/${NAME_VERSION}.crate" ] || fail "fixture archive $2/package/${NAME_VERSION}.crate is missing"
    printf '%s\n' "$2/package/${NAME_VERSION}.crate"
}

plant() { # archive copy
    mkdir -p "$2/target/package"
    cp "$1" "$2/target/package/${NAME_VERSION}.crate"
}

# A scenario that goes wrong is recorded, not fatal: every scenario runs, so one
# run shows each failure mode at once.
FAILED=()
miss() { printf '✗ %s\n' "$1" >&2; FAILED+=("$1"); }

# Run the copied check with the target dir outside the copy, taken from one
# source: env (CARGO_TARGET_DIR), config (build.target-dir in the copy's
# .cargo/config.toml) or build-env (CARGO_BUILD_TARGET_DIR). The other target-dir
# variables are unset, so the caller's environment cannot pick the source.
# Sets out/rc.
run_check() { # copy source
    local copy="$1" source="$2" dir="${TMP}/elsewhere-$2"
    set +e
    case "$source" in
        env)
            out="$(env -u CARGO_BUILD_TARGET_DIR CARGO_TARGET_DIR="$dir" "$copy/scripts/package-targets-check.sh" 2>&1)" ;;
        config)
            mkdir -p "$copy/.cargo"
            printf '[build]\ntarget-dir = "%s"\n' "$dir" > "$copy/.cargo/config.toml"
            out="$(env -u CARGO_TARGET_DIR -u CARGO_BUILD_TARGET_DIR "$copy/scripts/package-targets-check.sh" 2>&1)" ;;
        build-env)
            out="$(env -u CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR="$dir" "$copy/scripts/package-targets-check.sh" 2>&1)" ;;
        *)
            fail "run_check: unknown target-dir source '$source'" ;;
    esac
    rc=$?
    set -e
}

# ── Fixtures: a good archive (clean copy) and a bad one (no required-features).
make_copy "${TMP}/good-src"
GOOD="$(package_copy "${TMP}/good-src" "${TMP}/good-target")"
make_copy "${TMP}/bad-src"
grep -q '^required-features = \["irr"\]$' "${TMP}/bad-src/Cargo.toml" \
    || fail "Cargo.toml has no 'required-features = [\"irr\"]' line — cannot build the stale bad archive"
grep -v '^required-features = \["irr"\]$' "${ROOT}/Cargo.toml" > "${TMP}/bad-src/Cargo.toml"
BAD="$(package_copy "${TMP}/bad-src" "${TMP}/bad-target")"

# ── 1. CONTROL: clean copy, CARGO_TARGET_DIR elsewhere — must pass. ─────────
make_copy "${TMP}/s1"
run_check "${TMP}/s1" env
CONTROL_OK=0
if [ "$rc" -ne 0 ]; then
    miss "control: with CARGO_TARGET_DIR outside the crate, the check failed on a clean crate (rc ${rc}): ${out}"
elif ! printf '%s\n' "$out" | grep -q "${NAME_VERSION}"; then
    miss "control: the check passed but did not name ${NAME_VERSION}: ${out}"
else
    CONTROL_OK=1
fi

# ── 2. STALE BAD ARCHIVE planted — the check must still pass. ───────────────
make_copy "${TMP}/s2"
plant "${BAD}" "${TMP}/s2"
run_check "${TMP}/s2" env
[ "$rc" -eq 0 ] \
    || miss "stale bad archive: the check failed on a clean crate because it inspected the planted ${TMP}/s2/target/package/${NAME_VERSION}.crate, not the archive it built (rc ${rc}): ${out}"

# ── 3. STALE GOOD ARCHIVE over a BROKEN package — the check must fail. ──────
make_copy "${TMP}/s3"
grep -q '^    "src/\*\*/\*\.rs",$' "${TMP}/s3/Cargo.toml" \
    || fail "Cargo.toml's include has no '\"src/**/*.rs\",' line — cannot narrow it to break the package"
python3 - "${TMP}/s3/Cargo.toml" <<'PY'
import sys
path = sys.argv[1]
text = open(path).read()
# Ship only lib.rs and the bin: every `mod` file is left out of the archive.
text = text.replace('    "src/**/*.rs",\n', '    "/src/lib.rs",\n    "/src/bin/*.rs",\n', 1)
open(path, "w").write(text)
PY
grep -q '"/src/lib.rs",' "${TMP}/s3/Cargo.toml" || fail "broken-package mutation did not land"
plant "${GOOD}" "${TMP}/s3"
run_check "${TMP}/s3" env
# The check names the failed step; step 2's build is the packaged crate's.
STEP2_FAILED="cargo build .* failed in step 2, the packaged crate's default build"
if [ "$rc" -eq 0 ]; then
    miss "stale good archive: the copy's package omits every module and cannot build, yet the check passed — it inspected the planted ${TMP}/s3/target/package/${NAME_VERSION}.crate, not the archive it built: ${out}"
elif ! printf '%s\n' "$out" | grep -q "${STEP2_FAILED}"; then
    miss "stale good archive: the check failed, but not at step 2's build of the packaged crate (want 'cargo build … failed in step 2, the packaged crate's default build'): ${out}"
fi

# ── 4-5. STALE BAD ARCHIVE, target dir from a config or CARGO_BUILD_TARGET_DIR.
for source in config build-env; do
    make_copy "${TMP}/s-${source}"
    plant "${BAD}" "${TMP}/s-${source}"
    run_check "${TMP}/s-${source}" "${source}"
    [ "$rc" -eq 0 ] \
        || miss "stale bad archive (target dir from ${source}): the check failed on a clean crate — it did not package into a target dir of its own, so it read the planted ${TMP}/s-${source}/target/package/${NAME_VERSION}.crate or found no archive (rc ${rc}): ${out}"
done

if [ "${#FAILED[@]}" -ne 0 ]; then
    [ "$CONTROL_OK" -eq 1 ] \
        || fail "${#FAILED[@]} scenario(s) failed, the control among them — the check does not pass a clean crate, so the other scenarios cannot say which archive it inspects (see above)"
    fail "${#FAILED[@]} scenario(s) failed — the check does not inspect the archive it built (see above)"
fi

printf '✓ package-targets-check red-proof: with CARGO_TARGET_DIR outside the crate, the check passes a clean crate (control), ignores a stale bad %s.crate planted under target/package (no false red), and fails at step 2 a package that cannot build despite a stale good archive planted there (no false green); with the target dir from a cargo config or CARGO_BUILD_TARGET_DIR instead, it still ignores the stale bad archive.\n' "$NAME_VERSION"
