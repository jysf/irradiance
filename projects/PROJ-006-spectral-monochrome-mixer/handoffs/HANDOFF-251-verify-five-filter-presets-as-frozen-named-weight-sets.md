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
  id: HANDOFF-251
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-123

project:
  id: PROJ-006
  stage: STAGE-043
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 7831994            # REAL combined count — what cost-audit reads
  estimated_usd: 5.79              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 20
  branch: claude/spec-123-verify-5d5ce1
  pr: 482
  completed_at: 2026-12-07         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the PR-number commit and the CI wait over transcript 07c8b0c7-35cb-4457-8d19-c2463d805d11.jsonl (50 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 100 + cache-creation 129,472 (all 1-hour) + cache-read 7,675,954 + output 26,468, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x). Verdict approved; V-1 rustdoc nit fixed; V-2 nit and V-3 build-cost re-measure left for the ship."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-251: Verify five filter presets as frozen named weight sets

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-123` to a cold
`claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the build in
PR 481 (`feat/spec-123-filter-presets`, head `1336504`, HANDOFF-250's handback).

## Context the Receiving Agent Needs

### Primary

- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-043-filter-presets-as-named-weight-sets.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-123-five-filter-presets-as-frozen-named-weight-sets.md`
- **Build handback:** HANDOFF-250; build and design evidence in the notes folder
  (`spec-123-build-*`, `spec-123-design-*`, `spec-123-failing-tests.patch`).

### Decisions that apply

- `DEC-103` (the rule, the table, the freeze, the ordering claims), `DEC-079` (weights on
  linear sRGB), `DEC-083` item 1 (the weight check), `DEC-084` (the developed mix),
  `DEC-018` (full scale).

### Constraints that apply

- `oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`.
- STAGE-043: additions only; `DEVELOP_VERSION` `"9"` and `MONO_MIX_VERSION` `"1"` do not
  move; nothing derived from a Photography Blog (`-PB`) file; nothing downloaded.

## Expected Deliverables

A verdict on PR 481: the table recomputed from `DEC-103`'s rule outside the crate; the
rule's wording checked across `DEC-103`, the spec and the rustdoc; every preset through
the mixer's real validation on both paths, and `weights()` against hand-typed rationals;
the ordering and patch claims re-derived; mutants of the verifier's own beyond M1 to M6;
the API, the freeze, semver (offline), provenance, CHANGELOG and the build's cost. The
verify PR targets `feat/spec-123-filter-presets`.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Output exactly ONE of:
✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any change to a preset value, the rule or the API (a finding, not a fix); the judging
  spec; PROJ-007 and PROJ-008 files; merging.

## Return Criteria — how to hand back

Fill the `handback:` front matter and the `## Handback` section; set both statuses to
`completed`; return the verdict.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/spec-123-verify-5d5ce1`, PR 482 (https://github.com/jysf/irradiance/pull/482), base `feat/spec-123-filter-presets`.
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes, each re-checked here (Apple M4 Pro; corpus at
  `~/PSeven/experiments/crustimg_redo_plus/images`). Scratch scripts and output in the notes
  folder as `spec-123-verify-*`.
- **For `verify`:** ✅ APPROVED at `1336504`. One rustdoc nit fixed in this PR (V-1); no
  value, rule or API change.

**Branch state.** `/usr/bin/git rev-parse HEAD` and `origin/feat/spec-123-filter-presets`
both `1336504`. Against `origin/main` (`a5fc674`) the build changes `src/color.rs` (one
module-doc sentence and the new `FilterPreset` block, nothing else), adds
`tests/filter_presets.rs`, one ledger row, one CHANGELOG line and the spec's own records.
No `Cargo.toml`, `Cargo.lock`, `src/bin`, `examples` or existing test changes; no `unsafe`.

**1. The rule reproduces the table** (`spec-123-verify-rule.py.txt`, Python `fractions`,
sharing nothing with the crate or the test). From `DEC-103` item 2 alone (the BT.709 row
2126, 7152, 722 over 10000; bands red 600 to 700, green 500 to 600, blue 400 to 500;
long-pass 495, 550, 590 as `[c, ∞)`; band-pass 480 to 580 and 420 to 520), the passed
fractions are Yellow 1, 1, 1/20; Green 0, 4/5, 1/5; Orange 1, 1/2, 0; Red 1, 1/10, 0;
Ortho 0, 1/5, 4/5. Renormalised and written over the least common denominator with the
four numbers' common factor removed, they are exactly the code's
`21260, 71520, 361 / 93141`, `0, 14304, 361 / 14665`, `1063, 1788, 0 / 2851`,
`5315, 1788, 0 / 7103`, `0, 894, 361 / 1255`: five of five match field for field, every
number fits an `i32`.

**The rule's wording.** `DEC-103` item 2 (formula, half-open bands, `t_i` as covered
length over 100, long-pass `[c, ∞)`, band-pass `[c − 50, c + 50)`), the spec's Context
and the rustdoc agree. The rustdoc states the band-pass windows directly (480 to 580,
420 to 520) and the bands without half-open brackets; since `t` is a length, an endpoint
convention cannot change it, so there is no ambiguity. The one difference was the zero
weights' written form (V-1).

**2. Fit with the mixer.** `ac2` drives every preset through `mono_mix_row`,
`mono_mix_plane_into`, `mono_mix_plane_rows_into` and both develop entries (via
`developed`) with the crate's own `mix_weights` check; it passed. My scratch probe
(`spec-123-verify-probe-filter_presets.rs.txt`, scratch worktree only) typed the five sets
by hand as `Rational`s and asserted, per preset, the same `mono_mix_row` row, the same
mixed plane, the same developed output on the patch fixture and the same developed output
on SPEC-093's `odd_warped` fixture: 5 of 5 byte-identical.

**3. The oracle can go red.**

- *Ordering and patches re-derived* (`spec-123-verify-patches.py.txt`, exact rationals):
  O1 to O7 all hold. Exact patch values (Yellow, Green, Orange, Red, Ortho; luminance
  last) over grey, red, green, blue, sky, foliage, skin are
  `39321, 8975.26, 30193.34, 152.40, 19969.03, 14433.45, 29188.82`;
  `39321, 0, 38353.06, 967.94, 22597.84, 17153.35, 26106.45`;
  `39321, 14660.90, 24660.10, 0, 18587.02, 12589.03, 31100.97`;
  `39321, 29422.94, 9898.06, 0, 15306.57, 7668.35, 36021.65`;
  `39321, 0, 28010.34, 11310.66, 30642.18, 13705.78, 24957.26`;
  luminance `39321, 8359.64, 28122.38, 2838.98, 22195.39, 13743.13, 28685.11`.
  Grey is `65535 · 3/5 = 39321` exactly under every preset (each set sums to one). The
  design's measured centres are each within one code of these. P2 (8975 < 14661 < 29423,
  Green and Ortho 0), P3 (Ortho 11311 the largest; Orange and Red 0), P4 (Green 38353 the
  largest), P5 (15307 < 18587 < 19969 < 22195 < 30642) and P6 (Green 17153 above 13743,
  Red 7668 below) all hold with margins of hundreds of codes or more. Every patch value
  times 65535 is an integer and at most 4/5, so no channel reaches the fade band.
- *My own mutants* (`spec-123-verify-mutants.py.txt`, pre-registered in the script before
  any run; a scratch worktree's `src/color.rs` only, restored after each; this tree's
  `src/` and `tests/` never mutated). Failing tests named in
  `spec-123-verify-mutants.txt`:
  - V1 Yellow's denominator 93141 to 93142 (renormalisation off by one): caught (ac1, ac2,
    ac3, ac5, ac6, ac7).
  - V2 Green and Ortho weights exchanged (windows swapped): caught (ac1, ac3, ac4, ac5,
    ac6, ac7).
  - V3 Red's cut-on moved 590 to 580, derived honestly (5315, 3576, 0 / 8891): caught
    (ac1, ac3, ac7).
  - V4 Ortho's name spelt with a zero: caught (ac1, ac3, ac4, ac7).
  - V5 `ALL` without Ortho: caught (ac1, ac3, ac4, ac5, ac6, ac7).
  - V6 Yellow's cut-on moved 495 to 500, derived honestly (1063, 3576, 0 / 4639): caught
    (ac1, ac3, ac4, ac7).
  - V7 Orange moves one part from green to blue, still summing to one: caught (ac1, ac3,
    ac4, ac5, ac6, ac7).
  - V8 Ortho the same value with every numerator and the denominator negated: caught
    (ac1, ac2, ac3, ac5, ac6, ac7).
  - **8 of 8 caught, no survivor.** Each also turned my probe red where it moved a value.
    `ac7` goes red on every mutant because it uses the library's table as its green
    control, which is the intended design.

**4. API and freeze.** `#[non_exhaustive]`, `#[derive(Debug, Clone, Copy, PartialEq, Eq,
Hash)]`; `weights()` and `name()` are `pub const fn` with `#[must_use]` (`ac1` uses both
in `const` items); `ALL` is `&'static [FilterPreset]` in the frozen order. The enum doc
and each of the five variant docs say "An approximation, not a real filter's response";
wavelengths appear only in prose and the table; no maker or trademark anywhere, no
wavelength in an identifier. `cargo semver-checks` 0.51.0 offline
(`CARGO_NET_OFFLINE=true`, `--baseline-root` on the cached
`~/.cargo/registry/src/index.crates.io-…/irradiance-0.2.7`, nothing fetched): 202 checks,
202 pass, 58 skip, "no semver update required". `MONO_MIX_VERSION` `"1"`
(`src/color.rs:1004`), `DEVELOP_VERSION` `"9"` (`src/lib.rs:225`). The only removed line
in `src/` is the module doc's sentence end, extended by one sentence.

**5. Provenance and docs.** The ledger row (after the mixer's) is class 1, says
"approximation" twice, names only BT.709 and IEC 61966-2-1 (already ledgered) and our own
rule; no third-party data. The CHANGELOG "Added" entry matches the code (names, items,
the freeze, additive, both version constants unchanged). `tests/filter_presets.rs` reads
no corpus path and no `-PB` file; its fixtures are built in memory. No `-PB` file was
opened in this verify.

**Gates** (this branch, after the V-1 fix): `IRRADIANCE_CORPUS_DIR=… just test` exit 0, 1,235 passed, 0 failed, 1 ignored (pre-existing), `tests/filter_presets.rs` 10 of 10 (run on the build head; V-1 is doc-only, and its doctest re-ran green after the fix);
`just lint-ci`, `fmt-check`, `doc-check`, `lint-no-allow`, `wasm-check`, `validate`,
`cost-audit`, `decisions-audit` each exit 0. `just decisions-audit --changed` names `DEC-103` (and the colour DECs) for `src/color.rs`; the change is consistent with it.

**6. The build's cost.** Transcript `7a079208-90ea-4235-873b-c093f3ff840c.jsonl` (in the
`brave-sinoussi-25b828` project directory), measured here by the same method (41 unique
`message.id`s, largest `output_tokens` each, all `claude-opus-5-5`, no sidechains): input
86 + cache creation 118,826 (all 1-hour) + cache read 6,157,942 + output 18,337 =
6,295,191 tokens, 4.73 USD per component. The handback's 4,391,576 / 3.51 is a floor
taken before the handback commit and the orchestrator's 5.77M / 4.41 re-measure was taken
later still; the transcript has grown since (the CI wait). All three are consistent as
successive floors. Not edited here: for the ship to re-measure and record.

**Findings** (no ship-blocker):

- **V-1 (nit, rustdoc; fixed in this PR).** The enum's rustdoc table wrote the four zero
  weights as a bare `0` (Green's and Ortho's red, Orange's and Red's blue), while
  `DEC-103` item 3 and the code write them over the common denominator, and the doc
  itself says the form, not only the value, is frozen. Now `0/14665`, `0/2851`, `0/7103`,
  `0/1255`. Doc only; no test reads it.
- **V-2 (nit, rustdoc; left).** Orange's and Red's variant docs ("halves green against
  red", "keeps a tenth of green") describe the passed fraction `t`, not the final weight
  (Red's green weight is 0.2517, about a third of luminance's). Read with the enum's
  table this is clear; for the ship to take or leave.
- **V-3 (note for the ship).** The build's cost floor should be re-measured at ship (item 6
  above).

### Cost self-report

- **Tokens (total):** 7,831,994 (a FLOOR: measured before the PR-number commit and the CI wait)
- **Estimated USD:** 5.79 per component under `docs/cost-tracking.md` "Pricing" (5 and 25 USD
  per million, cache reads 0.1x, 1-hour cache writes 2x)
- **Duration (minutes):** 20 (first to last transcript line at measurement)
- **Source of the number:** this session's own transcript
  (`07c8b0c7-35cb-4457-8d19-c2463d805d11.jsonl`), deduplicated by `message.id`, largest
  `output_tokens` per message, input + cache creation + cache read + output.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:** none beyond V-2 and V-3 for the ship.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the contract. The spec's Context and `DEC-103` gave every input needed to
   recompute the table without opening the test.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The semver recipe's offline form (`--baseline-root` on the registry cache), which the
   build also named; it belongs in the recipe's comment.

3. **If you did this task again, what would you do differently?**
   — Start the mutant scratch worktree on its own target directory first, as here, so
   mutants and `just test` never contend for one build lock.
