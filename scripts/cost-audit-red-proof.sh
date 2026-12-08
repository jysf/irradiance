#!/usr/bin/env bash
# PATCH-002's red-proof for the stage orchestration-cost gate.
#
# `constraints.yaml`: a job that exists and has never passed is a deleted job.
# The sibling failure is a gate that exists and has never FAILED — indistinguish-
# able from one that never ran. STAGE-001 shipped with `sessions: []` and nothing
# noticed for fifteen days, so this gate is adopted precisely because its absence
# was invisible. It ships proven red.
#
# Everything happens in a temp copy; the working tree is never written to.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

fail() { printf '✗ cost-audit red-proof: %s\n' "$1" >&2; exit 1; }

# `find`, not `ls` (SC2012) — and the same shape `find_all_stages` uses.
SUBJECT="$(cd "$ROOT" && find projects/*/stages -maxdepth 1 -name 'STAGE-002-*.md' -type f | sort | head -1)"
GRANDFATHERED="$(cd "$ROOT" && find projects/*/stages -maxdepth 1 -name 'STAGE-001-*.md' -type f | sort | head -1)"
[ -n "$SUBJECT" ] || fail "no STAGE-002 file found to mutate"

# FU-7 (PATCH-003 verify): `cp -R "$ROOT"` copied `target/` — 105 s locally
# against 3.8 s from a clean clone, and 0.87 s in CI where target/ does not
# exist. The gate reads scripts/, projects/ and nothing else, so copy that.
mkdir -p "$TMP/repo"
for d in scripts projects; do cp -R "$ROOT/$d" "$TMP/repo/$d"; done
# require_initialized() checks for AGENTS.md (_lib.sh:41), and _lib.sh reads the
# active project from .repo-context.yaml. Without these the control fails for a
# reason that has nothing to do with the gate — which is how the first attempt at
# this optimisation looked exactly like a regression.
for f in .repo-context.yaml VERSION justfile app.just AGENTS.md decisions guidance; do
    [ -e "$ROOT/$f" ] && cp -R "$ROOT/$f" "$TMP/repo/$f"
done
cd "$TMP/repo"

# ⚠ REPRODUCE THE REAL SHIPPED SHAPE, template comment included. An injection
# that writes a bare `sessions: []` also deletes the commented example — and
# then even a naive `grep -q tokens_total` implementation passes this proof,
# because no text remains to false-match. MEASURED 2026-09-06: the naive version
# passed the first draft of this script. AGENTS.md §16's own warning, verbatim:
# "The obvious test exercises the wrong path."
empty_block() {
    python3 - "$1" <<'INNER'
import sys, re
p = sys.argv[1]
s = open(p).read()
m = re.search(r'^orchestration_cost:\n.*?(?=^---$)', s, re.S | re.M)
if not m:
    sys.exit("orchestration_cost block not found in " + p)
s = s[:m.start()] + (
    "orchestration_cost:\n"
    "  sessions: []                      # - tokens_total: N\n"
    "                                    #   estimated_usd: N\n"
    "                                    #   recorded_at: YYYY-MM-DD\n"
    '                                    #   notes: "framing + spec breakdown"\n'
) + s[m.end():]
open(p, 'w').write(s)
INNER
}

# ── 1. CONTROL: the honest tree must PASS, or a red below proves nothing.
./scripts/cost-audit.sh >/dev/null 2>&1 \
    || fail "control failed — cost-audit is already red on the honest tree, so the injection below would prove nothing"

# ── 2. INJECT into a shipped, non-grandfathered stage.
empty_block "$SUBJECT"

# ⚠ The clause that has caught four false red-proofs in three specs: assert the
# mutation CHANGED THE FILE before concluding anything about what was caught.
if diff -q "$SUBJECT" "$ROOT/$SUBJECT" >/dev/null 2>&1; then
    fail "the injection did not change the file — this red-proof has caught NOTHING"
fi
# And assert it reproduced the shape it claims to: the comment must survive, or
# this is the weaker proof the header warns about.
grep -q '# - tokens_total: N' "$SUBJECT" \
    || fail "the injection removed the template comment, so it exercises the wrong path — see this script's header"

# ── 3. The gate must now FAIL, through its OWN die, with a reason.
set +e
out="$(./scripts/cost-audit.sh 2>&1)"; rc=$?
set -e
[ "$rc" -ne 0 ] || fail "gate did NOT go red on a shipped stage with sessions: [] — the gate is decorative"
printf '%s\n' "$out" | grep -q 'missing cost on: orchestration' \
    || fail "gate went red but never named the FIELD; a proof that dies without a message cannot be told from one that never ran"
# FU-2 (PATCH-003): this script's own success line claims the stage is rejected
# BY NAME, and until now it only ever checked the reason — replacing "$name"
# with a literal in cost-audit.sh survived the proof while making the output
# useless. Assert the claim the summary makes.
subject_id="$(basename "$SUBJECT" .md)"
printf '%s\n' "$out" | grep -q -- "$subject_id" \
    || fail "gate went red but never named the STAGE (expected '$subject_id'), while this proof's own summary claims it is rejected by name"
printf '%s\n' "$out" | grep -q 'orchestration_cost.sessions' \
    || fail "the failure message does not say what to do about it"

# ── 3b. SB-2 (PATCH-003): PROSE MUST NOT SATISFY THE GATE.
#      The block stays empty, and the BODY gets a horizontal rule followed by a
#      line that looks exactly like a real entry. Before PATCH-003 this passed:
#      the awk toggled its front-matter flag on every bare `---`, so the third
#      one flipped the body back into "front matter", and `orchestration_cost:`
#      is the last front-matter key in the template and all five stage files —
#      the repo's default shape. Documentation about the field satisfying a
#      check on the field is the exact class this gate exists to prevent.
cp "$ROOT/$SUBJECT" "$SUBJECT"
empty_block "$SUBJECT"
printf '\n\n---\n\nProse about the cost of this stage:\n\n    - tokens_total: 84200000\n' >> "$SUBJECT"
grep -q '^    - tokens_total: 84200000' "$SUBJECT" \
    || fail "the SB-2 injection did not land in the body — this case proves nothing"
set +e
out2="$(./scripts/cost-audit.sh 2>&1)"; rc2=$?
set -e
[ "$rc2" -ne 0 ] \
    || fail "SB-2 REGRESSION: prose in the body satisfied the gate — the front-matter scan is leaking into the body again"
printf '%s\n' "$out2" | grep -q 'missing cost on: orchestration' \
    || fail "SB-2 case went red for the wrong reason"

# ── 3c. PATCH-003 round 2: THE FENCE IS NOT `^---$`.
#      Round 1 claimed the body was "unreachable" in four places, off one
#      modelled shape. The reviewer found it was ONE SPACE away. These cases
#      exist so that claim is falsifiable rather than asserted — each is a
#      shape that bypassed the gate at 15c7fe0.
#
#      N1 trailing space on the closing fence   N2 no closing fence at all
#      N3 CRLF line endings                     N5 no front matter
fence_case() {  # $1 = label, $2 = closing fence text ('' for none)
    cp "$ROOT/$SUBJECT" "$SUBJECT"
    empty_block "$SUBJECT"
    if [ -n "$2" ]; then
        # replace the SECOND `---` (the closing fence) with the variant
        python3 - "$SUBJECT" "$2" <<'INNER2'
import sys
p, fence = sys.argv[1], sys.argv[2]
lines = open(p).read().split('\n')
seen = 0
for i, l in enumerate(lines):
    if l.strip() == '---' and l == '---':
        seen += 1
        if seen == 2:
            lines[i] = fence
            break
open(p, 'w').write('\n'.join(lines))
INNER2
    fi
    printf '\n\n    - tokens_total: 84200000\n' >> "$SUBJECT"
    set +e; ./scripts/cost-audit.sh >/dev/null 2>&1; local rc=$?; set -e
    [ "$rc" -ne 0 ] || fail "$1: prose in the body satisfied the gate — the front-matter scan is leaking again"
}

fence_case "N1 (closing fence with a trailing space)" '--- '
fence_case "N2 (no closing fence)" ''

# N3 — CRLF. A real, filled entry must still be FOUND, and the stage must not
# be silently skipped by get_stage_status. Before round 2 both failed, and the
# gate then reported success about a stage it never opened.
cp "$ROOT/$SUBJECT" "$SUBJECT"
python3 -c "
import sys
p=sys.argv[1]; d=open(p,'rb').read().replace(b'\r\n',b'\n').replace(b'\n',b'\r\n')
open(p,'wb').write(d)" "$SUBJECT"
set +e; ./scripts/cost-audit.sh >/dev/null 2>&1; rc3=$?; set -e
[ "$rc3" -eq 0 ] \
    || fail "N3 (CRLF): a stage with a REAL orchestration entry was reported missing under CRLF"
cp "$ROOT/$SUBJECT" "$SUBJECT"

# ── 3d. PATCH-006: cost.totals MUST BE THE SUM OF cost.sessions.
#      Signal spec-cost-totals-not-checked-against-sessions: SPEC-117, SPEC-108
#      and SPEC-110 shipped totals that left a session out, and the gate passed
#      them because it only asked whether the metered cycles carried a number.
#      Tokens must match exactly, USD to the cent; a shipped spec and a shipped
#      patch are each pushed off by the smallest amount that counts.
set_total() {  # $1 = file, $2 = totals key, $3 = new value
    python3 - "$1" "$2" "$3" <<'INNER3'
import re, sys
p, key, val = sys.argv[1], sys.argv[2], sys.argv[3]
s = open(p).read()
s2, n = re.subn(r"(?m)^(  totals:\n(?:    .*\n)*?    " + re.escape(key) + r": )\S+", lambda m: m.group(1) + val, s, count=1)
if n != 1:
    sys.exit("totals." + key + " not found in " + p)
open(p, "w").write(s2)
INNER3
}
total_of() {  # $1 = file, $2 = key
    awk -v key="$2" '/^  totals:/ { t = 1; next } t && /^  [a-z]/ { exit } t && $1 == key ":" { print $2; exit }' "$1"
}
SPEC_SHIPPED="$(find projects/*/specs/done -name 'SPEC-122-*.md' -not -name '*-timeline.md' -type f | head -1)"
PATCH_SHIPPED="$(find projects/*/patches/done -name 'PATCH-005-*.md' -type f | head -1)"
[ -n "$SPEC_SHIPPED" ] && [ -n "$PATCH_SHIPPED" ] || fail "no shipped SPEC-122 or PATCH-005 to mutate"
totals_case() {  # $1 = label, $2 = file, $3 = key, $4 = new value
    cp "$ROOT/$2" "$2"
    set_total "$2" "$3" "$4"
    if diff -q "$2" "$ROOT/$2" >/dev/null 2>&1; then
        fail "$1: the injection did not change the file — this case proves nothing"
    fi
    set +e; local out; out="$(./scripts/cost-audit.sh 2>&1)"; local rc=$?; set -e
    cp "$ROOT/$2" "$2"
    [ "$rc" -ne 0 ] || fail "$1: totals that are not the sum of the sessions passed the gate"
    printf '%s\n' "$out" | grep -q -- "$(basename "$2" .md).*totals" \
        || fail "$1: the gate went red but did not name the file and its totals: $out"
}
tok="$(total_of "$SPEC_SHIPPED" tokens_total)"; usd="$(total_of "$SPEC_SHIPPED" estimated_usd)"
totals_case "spec tokens one high" "$SPEC_SHIPPED" tokens_total "$((tok + 1))"
totals_case "spec USD one cent low" "$SPEC_SHIPPED" estimated_usd "$(awk -v u="$usd" 'BEGIN { printf "%.2f", u - 0.01 }')"
ptok="$(total_of "$PATCH_SHIPPED" tokens_total)"
totals_case "patch tokens one low" "$PATCH_SHIPPED" tokens_total "$((ptok - 1))"
# Negative case: the same USD written with a third decimal place is the same
# number of cents, and must pass.
cp "$ROOT/$SPEC_SHIPPED" "$SPEC_SHIPPED"
set_total "$SPEC_SHIPPED" estimated_usd "$(awk -v u="$usd" 'BEGIN { printf "%.3f", u }')"
./scripts/cost-audit.sh >/dev/null 2>&1 \
    || fail "USD totals equal to the cent but written with three decimals were rejected"
cp "$ROOT/$SPEC_SHIPPED" "$SPEC_SHIPPED"
# PATCH-006 verify: a third decimal under half a cent off is still the same
# number of cents (the comparison is in whole cents, not on the strings), and a
# null total reads as 0, so it disagrees with sessions that sum to more.
cp "$ROOT/$SPEC_SHIPPED" "$SPEC_SHIPPED"
set_total "$SPEC_SHIPPED" estimated_usd "$(awk -v u="$usd" 'BEGIN { printf "%.3f", u + 0.004 }')"
./scripts/cost-audit.sh >/dev/null 2>&1 \
    || fail "USD totals within half a cent of the sum, written with three decimals, were rejected"
cp "$ROOT/$SPEC_SHIPPED" "$SPEC_SHIPPED"
totals_case "spec tokens null" "$SPEC_SHIPPED" tokens_total null
# PATCH-007 (PATCH-006/V-6): totals.session_count must be the number of
# session entries too, one high or one low, and a null count reads as 0.
cnt="$(total_of "$SPEC_SHIPPED" session_count)"
totals_case "spec session_count one high" "$SPEC_SHIPPED" session_count "$((cnt + 1))"
pcnt="$(total_of "$PATCH_SHIPPED" session_count)"
totals_case "patch session_count one low" "$PATCH_SHIPPED" session_count "$((pcnt - 1))"
totals_case "spec session_count null" "$SPEC_SHIPPED" session_count null
# PATCH-008 (signal cost-audit-misreports-a-quoted-session-count): a quoted
# count is refused, and the message shows it as written, never as "0 sessions".
cp "$ROOT/$SPEC_SHIPPED" "$SPEC_SHIPPED"
set_total "$SPEC_SHIPPED" session_count "\"$cnt\""
set +e; quoted_out="$(./scripts/cost-audit.sh 2>&1)"; quoted_rc=$?; set -e
cp "$ROOT/$SPEC_SHIPPED" "$SPEC_SHIPPED"
[ "$quoted_rc" -ne 0 ] || fail "a quoted session_count \"$cnt\" passed the gate"
printf '%s\n' "$quoted_out" | grep -qF -- "and \"$cnt\" sessions, the sessions sum to" \
    || fail "a quoted session_count was refused, but the message does not show it as written: $quoted_out"
printf '%s\n' "$quoted_out" | grep -qF -- "session_count \"$cnt\" is not a bare number, read as 0" \
    || fail "a quoted session_count was refused, but the message does not say why: $quoted_out"
if printf '%s\n' "$quoted_out" | grep -q -- " and 0 sessions,"; then
    fail "a quoted session_count is still reported as 0 sessions: $quoted_out"
fi

# ── 4. NEGATIVE CONTROL: restore the subject, empty the GRANDFATHERED stage,
#      and confirm the exemption still holds — otherwise STAGE-001 fails today.
cp "$ROOT/$SUBJECT" "$SUBJECT"
empty_block "$GRANDFATHERED"
./scripts/cost-audit.sh >/dev/null 2>&1 \
    || fail "the grandfathered STAGE-001 tripped the gate — the exemption does not work"

printf '✓ cost-audit red-proof: control clean → a shipped stage whose orchestration_cost is the UNFILLED TEMPLATE (comment and all) is REJECTED by name, with a reason → a shipped spec or patch whose cost.totals is not the sum of its sessions (one token, one cent, one session) is REJECTED by name → the grandfathered stage is still exempt.\n'
