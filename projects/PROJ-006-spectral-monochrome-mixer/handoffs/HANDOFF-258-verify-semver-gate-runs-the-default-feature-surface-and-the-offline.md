---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-258
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-09
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-011

project:
  id: PROJ-006
  stage: null
repo:
  id: irradiance

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed   # completed | blocked | rejected
  agent: claude-sonnet-5-5   # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved   # verify handoffs: approved | punch-list | rejected
  basis: transcript   # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 1446152   # REAL combined count — what cost-audit reads
  estimated_usd: null   # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 10
  branch: verify/patch-011
  pr: null
  completed_at: 2026-12-09   # YYYY-MM-DD
  notes: "tokens_total measured from this session transcript (14 deduplicated messages, largest output per message) before the final commit, so it is a hair low. estimated_usd is null: docs/cost-tracking.md has no Sonnet 5.5 rate and none is invented."   # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-258: PATCH-011 verify, approved

`claude-opus-5` (architect) handed PATCH-011 to an independent verifier for
the **verify** cycle; it ran as `claude-sonnet-5-5`. Branch under review:
`claude/patch-011-semver-gate-and-baseline` at f95ae28 (PR 509).

## Verdict: APPROVED

No fix is required before ship. Four low notes follow; none blocks.

## Evidence

**Finding 4 (default-features run).**

- Diff read: `scripts/semver-checks-guarded.sh` now runs the first check with
  `--default-features`, the second with `--all-features`; both go through the
  same `check` function with the positive-count guard. A stub cargo that echoes
  its arguments confirmed the two real invocations
  (`--release-type minor --default-features --baseline-root X`, then the same
  without it plus `--all-features`).
- `scripts/semver-checks-guarded.sh` is the only caller of cargo-semver-checks
  in recipes and scripts (grep of app.just, scripts, .github); both
  `semver-check` and `semver-check-offline` go through it, so there is no
  unflagged second path.
- Red-proof run: control, red and unfixed all print green, exit 0.
- Mutation: replacing the flag with a trailing comment (so the proof's own
  "no flag to remove" precondition does not fire) makes the proof exit 1 with
  "red: the guard passed a crate that moved an API behind a non-default
  feature". Deleting the flag outright also goes red, via the precondition.
  Restored: exit 0. Tree clean after.
- Zero-check trip, with a stub cargo: a "0 checks" line exits 1; a missing
  summary line exits 1; positive counts pass. The guard is intact on each run.

**Finding 5 (baseline).**

- `app.just` default is now 0.3.0; the override is the first positional
  argument and still works: `just semver-check-offline 0.2.7` (with the main
  checkout's lock copied in, then removed) ran the default-features set (202 checks, all pass) and
  started the all-features set, no network.
- Default run: `just semver-check-offline` selects 0.3.0 and **refuses**,
  naming `irradiance-0.3.0` under the registry cache. The cache on this host
  holds 0.2.1 to 0.2.7 only, in both src and cache. This is a reported
  limitation, not a failure of the patch: it never substitutes an older
  version. Release-time needs the maintainer to cache 0.3.0 first.
- Stale-reference grep: the remaining 0.2.7 mentions in AGENTS.md (lines 22,
  24), README.md, the release-spec template, CHANGELOG, signals and closed
  specs are historical records or a past-tense example; none points the next
  release check at 0.2.7.
- Patch file Fix text says the AGENTS.md example was made positional; the diff
  agrees.

**Scope.** The diff touches AGENTS.md, app.just, two scripts and the patch
file. No file under src, tests, benches or Cargo.toml changed, so no decoded
pixel can differ. Tooling only; no behaviour change mixed in.

**Gates (run on this host, with the main checkout's Cargo.lock copied in and
removed afterwards).** `just validate` 0, `just lint-ci` 0, `just test` 0
(1257 tests passed, not `--all-features`), `shellcheck` on both scripts clean.
No DEC added, so no decisions-index check applies.

## Punch list (all low, none blocking)

1. The patch file's "Patch Completion" section (branch, PR, fix summary,
   defect-catch-stage) is still the unfilled template; fill it at ship.
2. One comment line in the guard script now runs well past the width of its
   neighbours (the "went unseen" sentence); cosmetic.
3. The red-proof is local only, not a CI job (stated in app.just); acceptable
   because the semver check itself is not a CI job.
4. `just semver-check-offline` cannot pass on this host until 0.3.0 is cached;
   caching it is the maintainer's call and was not done here.

## Notes for ship

- HANDOFF-258 was numbered from the repo as it stood; the sibling PATCH-010
  verify may also have taken the next number, so check for a collision before
  merging either PR.
- Run `just handback-sync PATCH-011` at ship; this verify did not.
