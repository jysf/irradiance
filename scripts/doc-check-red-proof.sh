#!/usr/bin/env bash
# scripts/doc-check-red-proof.sh — proves `just doc-check` actually bites
# (SPEC-056; `oracle-must-be-shown-red` covers gates). Mechanism per DEC-009:
#
#   1. copy the crate (Cargo.toml, Cargo.lock, README.md, src/) to a temp dir;
#   2. CONTROL — run scripts/doc-check.sh, the exact gate CI runs, over the
#      UNMUTATED copy. It must exit 0, or a red below proves nothing;
#   3. inject ONE public item whose doc comment links a private item (the
#      `ljpeg` module, which is `mod ljpeg;` in src/lib.rs) into the COPIED
#      src/lib.rs;
#   4. MUTATION — run the same gate again. It must exit non-zero, and the
#      failure must be attributable to the injection: rustdoc's
#      private-intra-doc-links error naming the INJECTED item, exactly once,
#      and the lint named in the diagnostic.
#   5. PRIVATE MUTATION (PATCH-007) — on a fresh copy of src/, plant ONE
#      private item whose doc links an item that does not exist, in the
#      private `ljpeg` module. The gate must exit non-zero with rustdoc's
#      broken-intra-doc-links error naming the planted target, exactly once,
#      and only after both public surfaces passed: the public build cannot see
#      a private item's links, which is how 26 of them rotted unseen.
#   6. NO-DEFAULT PRIVATE MUTATION (PATCH-007 verify, V-2) — on a fresh copy
#      of src/, plant ONE private item in `ljpeg` whose doc links
#      `crate::dng::write`, which exists only under the `write` feature. It
#      resolves in the all-features private build, so only the
#      --no-default-features private build can reject it: without this step,
#      dropping that build from the gate went unnoticed (step 5's plant fails
#      the all-features private build first and the gate stops there).
#
# The working tree is never mutated, so there is no restore path to get wrong.
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

fail() { printf '✗ doc-check red-proof: %s\n' "$1" >&2; exit 1; }

GATE="${SCRIPT_DIR}/doc-check.sh"
[ -x "${GATE}" ] || fail "missing or non-executable ${GATE} — there is no gate to prove"
[ -f "${ROOT}/src/lib.rs" ] || fail "missing ${ROOT}/src/lib.rs — nothing to inject into"

COPY="${TMP}/crate"
mkdir -p "${COPY}"
cp "${ROOT}/Cargo.toml" "${COPY}/"
[ -f "${ROOT}/Cargo.lock" ] && cp "${ROOT}/Cargo.lock" "${COPY}/"
[ -f "${ROOT}/README.md" ] && cp "${ROOT}/README.md" "${COPY}/"
cp -R "${ROOT}/src" "${COPY}/src"
# Keep the copy's build out of the caller's target dir (and the caller's out of
# the copy): an inherited CARGO_TARGET_DIR would share artefacts between them.
export CARGO_TARGET_DIR="${TMP}/target"

# The private item the injection links. It must exist, and be private, for the
# injection to mean anything: `mod ljpeg;` (no `pub`) at the start of a line.
private_mods="$(grep -c '^mod ljpeg;$' "${COPY}/src/lib.rs" || true)"
private_mods="${private_mods:-0}"
[ "${private_mods}" -eq 1 ] \
    || fail "expected exactly one private 'mod ljpeg;' in src/lib.rs, found ${private_mods} — the injection target moved; update this red-proof"

run_gate() {
    set +e
    out="$("${GATE}" "${COPY}" 2>&1)"
    rc=$?
    set -e
}

# ── CONTROL (DEC-009) ────────────────────────────────────────────────────────
run_gate
[ "${rc}" -eq 0 ] \
    || fail "control failed — doc-check is already red on the unmutated copy; an injected red below would prove nothing (out: ${out})"
control_errors="$(grep -c 'links to private item' <<<"${out}" || true)"
control_errors="${control_errors:-0}"
[ "${control_errors}" -eq 0 ] \
    || fail "control passed but printed ${control_errors} private-link diagnostic(s) — the gate is not denying warnings (out: ${out})"

# ── MUTATION ─────────────────────────────────────────────────────────────────
INJECTED="__doc_check_red_proof_injection"
cat >> "${COPY}/src/lib.rs" <<EOF

/// RED-PROOF INJECTION (scripts/doc-check-red-proof.sh): a public doc comment
/// linking the private [\`ljpeg\`] module.
pub fn ${INJECTED}() {}
EOF
injected="$(grep -c "^pub fn ${INJECTED}() {}\$" "${COPY}/src/lib.rs" || true)"
injected="${injected:-0}"
[ "${injected}" -eq 1 ] || fail "the injection did not land in the copied src/lib.rs — this red-proof has caught NOTHING"

run_gate
[ "${rc}" -ne 0 ] \
    || fail "the gate did NOT go red on a public doc linking a private item — warnings are not denied (out: ${out})"
attributed="$(grep -c "public documentation for \`${INJECTED}\` links to private item \`ljpeg\`" <<<"${out}" || true)"
attributed="${attributed:-0}"
[ "${attributed}" -eq 1 ] \
    || fail "the gate went red, but ${attributed} (not 1) diagnostic(s) name the injected item — red for the wrong reason (out: ${out})"
all_private="$(grep -c 'links to private item' <<<"${out}" || true)"
all_private="${all_private:-0}"
[ "${all_private}" -eq 1 ] \
    || fail "expected exactly 1 private-link diagnostic (the injection), saw ${all_private} (out: ${out})"
lint_named="$(grep -c 'rustdoc::private.intra.doc.links' <<<"${out}" || true)"
lint_named="${lint_named:-0}"
[ "${lint_named}" -ge 1 ] \
    || fail "the gate went red but the diagnostic does not name rustdoc::private_intra_doc_links (out: ${out})"

# ── PRIVATE MUTATION (PATCH-007) ─────────────────────────────────────────────
rm -rf "${COPY}/src"
cp -R "${ROOT}/src" "${COPY}/src"
[ -f "${COPY}/src/ljpeg.rs" ] || fail "missing src/ljpeg.rs in the copy — the private plant target moved; update this red-proof"
PLANT_FN="__doc_check_red_proof_private_plant"
PLANT_TARGET="__doc_check_red_proof_missing_item"
cat >> "${COPY}/src/ljpeg.rs" <<EOF

/// RED-PROOF PLANT (scripts/doc-check-red-proof.sh): a private item's doc
/// linking an item that does not exist, [\`${PLANT_TARGET}\`].
fn ${PLANT_FN}() {}
EOF
planted="$(grep -c "^fn ${PLANT_FN}() {}\$" "${COPY}/src/ljpeg.rs" || true)"
planted="${planted:-0}"
[ "${planted}" -eq 1 ] || fail "the private plant did not land in the copied src/ljpeg.rs — this red-proof has caught NOTHING"

run_gate
[ "${rc}" -ne 0 ] \
    || fail "the gate did NOT go red on a private doc with a broken link — private items are not documented (out: ${out})"
named="$(grep -c "unresolved link to \`${PLANT_TARGET}\`" <<<"${out}" || true)"
named="${named:-0}"
[ "${named}" -eq 1 ] \
    || fail "the gate went red, but ${named} (not 1) diagnostic(s) name the planted link — red for the wrong reason (out: ${out})"
all_unresolved="$(grep -c 'unresolved link to' <<<"${out}" || true)"
all_unresolved="${all_unresolved:-0}"
[ "${all_unresolved}" -eq 1 ] \
    || fail "expected exactly 1 unresolved-link diagnostic (the plant), saw ${all_unresolved} (out: ${out})"
grep -q 'rustdoc::broken.intra.doc.links' <<<"${out}" \
    || fail "the gate went red but the diagnostic does not name rustdoc::broken_intra_doc_links (out: ${out})"
# The public surfaces ran first and passed (set -e in the gate), so the red
# came from a private-items build: the public build is blind to this link.
grep -q -- '--all-features --document-private-items' <<<"${out}" \
    || fail "the gate went red before reaching the private-items build — the red is not the private surface's (out: ${out})"

# ── NO-DEFAULT PRIVATE MUTATION (PATCH-007 verify, V-2) ──────────────────────
rm -rf "${COPY}/src"
cp -R "${ROOT}/src" "${COPY}/src"
[ -f "${COPY}/src/dng/write.rs" ] || fail "missing src/dng/write.rs in the copy — the feature-only link target moved; update this red-proof"
NODEF_FN="__doc_check_red_proof_no_default_plant"
cat >> "${COPY}/src/ljpeg.rs" <<EOF

/// RED-PROOF PLANT (scripts/doc-check-red-proof.sh): a private item's doc
/// linking [\`crate::dng::write\`], which only the \`write\` feature compiles.
fn ${NODEF_FN}() {}
EOF
planted="$(grep -c "^fn ${NODEF_FN}() {}\$" "${COPY}/src/ljpeg.rs" || true)"
planted="${planted:-0}"
[ "${planted}" -eq 1 ] || fail "the no-default plant did not land in the copied src/ljpeg.rs — this step has caught NOTHING"

run_gate
[ "${rc}" -ne 0 ] \
    || fail "the gate did NOT go red on a private doc link that breaks only without default features — the --no-default-features private build is not run (out: ${out})"
named="$(grep -c 'unresolved link to `crate::dng::write`' <<<"${out}" || true)"
named="${named:-0}"
[ "${named}" -eq 1 ] \
    || fail "the gate went red, but ${named} (not 1) diagnostic(s) name the no-default plant — red for the wrong reason (out: ${out})"
all_unresolved="$(grep -c 'unresolved link to' <<<"${out}" || true)"
all_unresolved="${all_unresolved:-0}"
[ "${all_unresolved}" -eq 1 ] \
    || fail "expected exactly 1 unresolved-link diagnostic (the no-default plant), saw ${all_unresolved} (out: ${out})"
# The all-features private build ran and passed (set -e in the gate), so the
# red is the no-default private build's.
grep -q -- '--no-default-features --document-private-items' <<<"${out}" \
    || fail "the gate went red before reaching the no-default private-items build (out: ${out})"

printf '✓ doc-check red-proof: control green on the unmutated copy → one injected public doc linking the private `ljpeg` module is rejected by rustdoc::private_intra_doc_links, attributed to the injected item (1 of 1 diagnostics) → one planted private doc with a broken link passes both public surfaces and is rejected by the private-items build with rustdoc::broken_intra_doc_links (1 of 1 diagnostics) → one private doc link that breaks only without default features passes the all-features builds and is rejected by the no-default private build (1 of 1 diagnostics).\n'
