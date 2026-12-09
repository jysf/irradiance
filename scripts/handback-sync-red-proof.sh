#!/usr/bin/env bash
# PATCH-006's red-proof for `just handback-sync` (signal
# handback-sync-does-not-take-a-patch, and the STAGE-041 close's "Spec not
# found" for a spec already under specs/done/).
#
# Before PATCH-006 the script took only a SPEC-NNN argument ("Unknown argument:
# PATCH-005"), so a patch's verify handback was copied into cost.sessions by
# hand and its synced_at stayed null; and it resolved the file with find_spec,
# which skips done/, so a spec archived before its last handback was synced
# could not be synced at all. Every scenario below runs, so one run shows every
# failure.
#
#   1. An archived patch (PATCH-005, patches/done/) whose verify session is
#      taken off its ledger: the sync appends HANDOFF-239's session, stamps
#      synced_at and recomputes the totals to the sum of the sessions.
#   2. The same patch moved out of done/ (an active patch at its ship): the
#      same result.
#   3. An archived spec (SPEC-122, specs/done/) with HANDOFF-247's verify
#      session taken off: appended from the handback, totals recomputed.
#   4. Idempotence: a second run on scenario 1's tree changes nothing.
#   5. (PATCH-007, PATCH-006/V-4) An id that is not SPEC or PATCH plus digits
#      ("PATCH-00*", "SPEC-1?2", "PATCH-", "SPEC-12a", "PATCH-005-x", and
#      "PATCH-005" and "PATCH-1" on two lines) is refused by the id check,
#      non-zero, and the tree is left as it was. Before, a glob went
#      straight to find -name and exited 0 with "no handoffs found".
#
# Everything happens in a temp copy; the working tree is never written to.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

failures=0
bad() { printf '✗ %s\n' "$1" >&2; failures=$((failures + 1)); }

# The same subset cost-audit-red-proof copies: the scripts read scripts/,
# projects/ and the repo-root markers, nothing else.
fresh_copy() {
    rm -rf "$TMP/repo"
    mkdir -p "$TMP/repo"
    for d in scripts projects; do cp -R "$ROOT/$d" "$TMP/repo/$d"; done
    for f in .repo-context.yaml VERSION justfile app.just AGENTS.md decisions guidance; do
        [ -e "$ROOT/$f" ] && cp -R "$ROOT/$f" "$TMP/repo/$f"
    done
}

# Take the session that names handoff $2 off file $1's cost.sessions, and set
# that handoff's synced_at back to null.
unsync() {
    python3 - "$1" "$2" <<'INNER'
import re, sys
path, hid = sys.argv[1], sys.argv[2]
text = open(path).read()
head, sep, body = text.partition("\n---\n")
entries = re.split(r"(?m)^(?=    - cycle:)", head)
kept = [e for e in entries if not re.search(r"(?m)^      handoff: " + re.escape(hid) + r"\s*$", e)]
if len(kept) != len(entries) - 1:
    sys.exit("expected exactly one session naming " + hid + " in " + path)
open(path, "w").write("".join(kept) + sep + body)
INNER
    local hf
    hf="$(find "$TMP/repo/projects" -path "*/handoffs/$2-*.md" | head -1)"
    [ -n "$hf" ] || { echo "no handoff file for $2" >&2; return 1; }
    sed -E 's/^(  synced_at:) [^#]*/\1 null /' "$hf" > "$hf.tmp" && mv "$hf.tmp" "$hf"
}

# A front-matter scalar of a session naming handoff $2 in file $1.
session_field() {
    awk -v hid="$2" -v key="$3" '
        /^---$/ { n++; next }
        n != 1 { next }
        /^    - cycle:/ { inh = 0 }
        $0 ~ "^      handoff: " hid "$" { inh = 1 }
        inh && $1 == key ":" { print $2; exit }
    ' "$1"
}
totals_field() {
    awk -v key="$2" '
        /^---$/ { n++; next }
        n != 1 { next }
        /^  totals:/ { t = 1; next }
        t && /^  [a-z]/ { t = 0 }
        t && $1 == key ":" { print $2; exit }
    ' "$1"
}
sessions_sum() {
    ( cd "$TMP/repo" && REPO_ROOT="$PWD" bash -c 'source scripts/_lib.sh; printf "%s %s\n" "$(sum_cost_tokens_for_spec "$1")" "$(sum_cost_usd_for_spec "$1")"' _ "$1" )
}

# Run the sync on $1 (an id) and check file $2 got handoff $3's session with
# tokens $4, a stamped handoff, and totals equal to the sum of its sessions.
check_sync() {
    local label="$1" id="$2" file="$3" hid="$4" tok="$5" out rc
    set +e
    out="$(cd "$TMP/repo" && ./scripts/handback-sync.sh "$id" 2>&1)"; rc=$?
    set -e
    if [ "$rc" -ne 0 ]; then
        bad "$label: handback-sync $id exited $rc: $(printf '%s' "$out" | tr '\n' ' ')"
        return
    fi
    local got
    got="$(session_field "$file" "$hid" tokens_total)"
    [ "$got" = "$tok" ] || { bad "$label: no $hid session with tokens_total $tok on the ledger (got '${got}')"; return; }
    local hf stamp
    hf="$(find "$TMP/repo/projects" -path "*/handoffs/$hid-*.md" | head -1)"
    stamp="$(awk '/^  synced_at:/ { print $2; exit }' "$hf")"
    [ -n "$stamp" ] && [ "$stamp" != "null" ] || bad "$label: $hid's synced_at was not stamped"
    local sum tt tu
    sum="$(sessions_sum "$file")"
    tt="$(totals_field "$file" tokens_total)"; tu="$(totals_field "$file" estimated_usd)"
    [ "$tt $(printf '%.2f' "$tu")" = "$sum" ] \
        || bad "$label: totals read $tt and $tu, the sessions sum to $sum"
}

# ── 1. An archived patch.
fresh_copy
P5="$(cd "$TMP/repo" && find projects -path '*/patches/done/PATCH-005-*.md' | head -1)"
[ -n "$P5" ] || { echo "✗ no archived PATCH-005 to test with" >&2; exit 1; }
unsync "$TMP/repo/$P5" HANDOFF-239
check_sync "archived patch" PATCH-005 "$TMP/repo/$P5" HANDOFF-239 3044088

# ── 4. Idempotence, on scenario 1's tree.
if [ "$failures" -eq 0 ]; then
    cp "$TMP/repo/$P5" "$TMP/p5-after-first"
    (cd "$TMP/repo" && ./scripts/handback-sync.sh PATCH-005 >/dev/null 2>&1) \
        || bad "idempotence: a second handback-sync PATCH-005 failed"
    cmp -s "$TMP/repo/$P5" "$TMP/p5-after-first" \
        || bad "idempotence: a second handback-sync PATCH-005 changed the patch file"
fi

# ── 2. The same patch, active (out of done/).
fresh_copy
ACTIVE="$(dirname "$(dirname "$P5")")/$(basename "$P5")"
mv "$TMP/repo/$P5" "$TMP/repo/$ACTIVE"
unsync "$TMP/repo/$ACTIVE" HANDOFF-239
check_sync "active patch" PATCH-005 "$TMP/repo/$ACTIVE" HANDOFF-239 3044088

# ── 3. An archived spec.
fresh_copy
S122="$(cd "$TMP/repo" && find projects -path '*/specs/done/SPEC-122-*.md' -not -name '*-timeline.md' | head -1)"
[ -n "$S122" ] || { echo "✗ no archived SPEC-122 to test with" >&2; exit 1; }
unsync "$TMP/repo/$S122" HANDOFF-247
check_sync "archived spec" SPEC-122 "$TMP/repo/$S122" HANDOFF-247 14336517

# ── 5. Ids that are not SPEC or PATCH plus digits.
fresh_copy
before="$(cd "$TMP/repo" && find projects -type f -exec cksum {} + | sort)"
# Refused BY the id check, by name: a later "not found" exit is not a refusal
# (the PATCH-007 verify found an id with a newline passing a line-based grep
# and stopping only because no file matched).
for bad_id in 'PATCH-00*' 'SPEC-1?2' 'PATCH-' 'SPEC-12a' 'PATCH-005-x' $'PATCH-005\nPATCH-1'; do
    set +e
    out="$(cd "$TMP/repo" && ./scripts/handback-sync.sh "$bad_id" 2>&1)"; rc=$?
    set -e
    [ "$rc" -ne 0 ] \
        || bad "bad id: handback-sync '$bad_id' exited 0: $(printf '%s' "$out" | tr '\n' ' ')"
    grep -q 'Not a spec or patch id' <<<"$out" \
        || bad "bad id: handback-sync '$bad_id' was not refused by the id check: $(printf '%s' "$out" | tr '\n' ' ')"
done
after="$(cd "$TMP/repo" && find projects -type f -exec cksum {} + | sort)"
[ "$before" = "$after" ] || bad "bad id: a refused id changed files under projects/"

if [ "$failures" -gt 0 ]; then
    printf '✗ handback-sync red-proof: %d scenario check(s) failed (see above)\n' "$failures" >&2
    exit 1
fi
printf '✓ handback-sync red-proof: a patch (archived and active) and an archived spec each get their verify handback appended to cost.sessions, the handoff stamped and the totals recomputed; a second run changes nothing; an id that is not SPEC or PATCH plus digits is refused.\n'
