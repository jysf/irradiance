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
  id: HANDOFF-262
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5       # corrected to what ran; tier_map.verify predicted claude-opus-5
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-09
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-126

project:
  id: PROJ-006
  stage: STAGE-045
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model)
  verdict: approved                # approved with follow-ups, no ship-blocker
  basis: transcript
  tokens_total: 13371303
  estimated_usd: 5.86
  duration_minutes: 32
  branch: claude/verify-spec-126-f2af33
  pr: 518
  completed_at: 2026-12-10
  notes: "Verify in a side session started by the PROJ-006 orchestrator. FLOOR measured before the verify commit and PR, over this session's transcript 88476958-3608-43e7-861f-9613e49de28d.jsonl (64 unique message.ids, largest output each, all claude-sonnet-5-5, no subagents): input 128 + cache-creation 209227 (all 1-hour) + cache-read 13117040 + output 44908. The rate is an ASSUMPTION (3 USD in, 15 USD out per Mtok, cache reads 0.1x, 1-hour writes 2x) because this repo records no list price for claude-sonnet-5-5. to_agent corrected from the tier_map's claude-opus-5 to the model that ran. Verdict approved at d0c2707, no ship-blocker, five follow-ups. Ship should re-sum."
  synced_at: 2026-12-09
---

# HANDOFF-262: Verify the colour develop skips a malformed optional opcode

## Delegation Summary

The PROJ-006 orchestrator session (acting as architect) hands `SPEC-126` to a cold
`claude-sonnet-5-5` session (acting as verifier) for the **verify** cycle of the build in PR 517
(`fix/spec-126-skip-optional-opcode`, head `d0c2707`, HANDOFF-261's handback). The verify is
independent and non-negotiable (`DEC-003`); the checks were re-derived from the spec, `DEC-104`
and the diff (`/usr/bin/git diff origin/main...HEAD`), not taken from the builder's report.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-126-the-colour-develop-skips-a-malformed-optional-opcode.md`
- **Decision:** `DEC-104` (items 1 to 8, as ruled by the maintainer on 2026-12-09), amending `DEC-086`
  item 7 and `DEC-088` item 5.
- **Build handback:** `HANDOFF-261`. Evidence from this verify (mutant script, results, extra probe
  cases, red-on-main log, `just test` log) is in the shared notes folder under `spec-126-verify/`.

### Constraints that apply

`no-panics-on-untrusted-input`, `oracle-must-be-shown-red`, `library-not-application`.

## Expected Deliverables

A verdict on PR 517 with a punch list ranked by severity; no change to the build's files.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Output exactly ONE of: APPROVED / PUNCH LIST / REJECTED.

## Out of Scope

Fixing anything found (a finding, not a fix); publishing, tagging, merging, pushing to the build branch.

## Return Criteria — how to hand back

Fill the `handback:` front matter and the `## Handback` section; set both statuses to `completed`.

---

## Handback

### Execution notes

- **Branch / PR:** `claude/verify-spec-126-f2af33`, PR 518 (base: the build branch `fix/spec-126-skip-optional-opcode`, so the diff shows only the verify's files; retarget to `main` once PR 517 merges).
- **Completed at:** 2026-12-10
- **All acceptance criteria met?** Yes, AC1 to AC12, each re-checked here. One AC12 wording is unattainable as written (below) and the build's weaker form is correct.
- **For `verify`:** **APPROVED at `d0c2707`**, with five follow-ups and no ship-blocker. Re-verified and still approved at `8f0d789` (section at the end): FU-1 to FU-3 closed.

**1. Red on main.** A scratch worktree at `origin/main` (987b734) with `tests/colour_optional_opcode.rs` and the two changed support files copied in: `cargo test --all-features --test colour_optional_opcode` gave **8 failed, 8 passed**. Red: `ac1`, `ac2`, `ac3_an_optional_malformed_..._cfa_check`, `ac6` (both), `ac8`, `ac10` (both). Green guards: `ac3_a_mandatory_...`, `ac4`, `ac5`, `ac7`, `ac9`, and the reference-differ sanity test. The set equals the spec's list and the build's claim exactly. The unit and fuzz parts need the lookups, so they cannot run on main. On the branch all 16 pass. I read the tests against the spec: every expected value is the same entry's output on a different file (`base`, `fbpc4000`, `warp_mand`) or an error's `Debug` text, with exact equality; `the_references_differ_...` proves the references are distinguishable, so `Base` cannot pass as `Fbpc4000` (AC2). A wrong implementation would not pass them (see the mutants).

**2. The rule (DEC-104), checked by reading `first_skipping` and by test.** (a) Only an optional, recognised-id, same-id first instance whose params parse returns `MalformedOpcodeParams` is skipped; every params parser maps all its failures to that variant, so skipping only that variant is exact. Mandatory, framing (`read_raw_opcode` runs on every opcode), an unknown or newer mandatory id, and an unreadable list tag still refuse. (b) `seen` is set before the parse, so a skipped first instance stays the first and a later well-formed one never takes over; the later instance is framed, never parsed. (c) Mono: the three mono lookups (`non_identity_warp`, `scratch_len_for`'s non-mix arm, `develop_core`'s mono arm) still call the strict public parsers; `ac9` pins three mono digests as literals (re-derived by the build) and the mono column. (d) `OpcodeList2` `GainMap` untouched (`GainMaps::from_list`), `ac5`. (e) `OpcodeList3` and the accessor are in scope: `sensor_geometry_warp`, `resolve_colour_warp` and `resolve_chromatic_shift` all call `first_warp_planes_skipping`. (f) Silent, no new public item: `git diff` of every `pub` line shows only `#[cfg(feature = "fuzzing")] #[doc(hidden)] pub fn __fuzz_skipping_lookups`; the two new lookups are `pub(crate)`; `first_warp_planes` became `cfg(any(test, feature = "fuzzing"))`; `Cargo.toml` and `Cargo.lock` untouched; `DEVELOP_VERSION` is `"9"` and `MONO_MIX_VERSION` `"1"`. **Entry completeness:** the callers of `resolve_colour_bad_pixels`, `resolve_colour_warp`, `resolve_chromatic_shift`, `mix_ca_halo` and `resolve_mix_stage_two` map onto the 13 entries of `ENTRIES` (colour four, planes four, mix planes two, developed mix three); `to_srgb_linear_into` and the demosaic primitives read framing only. `scratch_len` and the allocating develop agree (`ac10`). The strict `first_warp_planes` has no develop caller left.

**3. Pixel safety.** `just test` with `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images` on the branch: **1290 passed, 0 failed, 1 ignored** (the build's number); `corpus: 17/17 present`; only the four optional SDK cross-checks skip, as always. No existing expected value (digest, hash, literal) changed in the diff; the existing-test edits are the three listed moved assertions plus the unlisted ones the build disclosed (`tests/support/developed_mix.rs` F8 fixture and `ac8_one_warp_block_...`, flags 1 to 0, so they keep asserting a refusal), all behaviour-preserving. By construction the skipping lookups equal the strict walks whenever the strict walk is `Ok` (unit test over seven lists, and the fuzz differential), and a file that develops on main reads no opcode block the lookups newly skip. Determinism: the pinned corpus digests are exact-equality assertions and held.

**4. Mutants.** All eight planned (M1 to M8) are killed, plus extras, on a scratch worktree with its own target directory; each mutant's diff is in `spec-126-verify/mutate.py`. Killed: M1, M2, M3b (framing error skipped), M4 (parsing another id's block, per id, three variants, and later same-id instances), M5, M6 (a read warp with `kt` not 0 dropped on the developed mix, killed by `ac7`), M7, M7b (unknown mandatory unrefused), M8a, M8b, and reverting each of the three colour call sites (bad pixels, `resolve_colour_warp`, `resolve_chromatic_shift`). **Survivors:** M3a (skip on any parse error) is equivalent, as every params parse maps to `MalformedOpcodeParams`. M9 (`optional()` as `flags == 1`) survives the new tests: none uses a flags word with bit 1 set (FU-3). My own cases (flags 3 and 2, unknown optional then bad optional, two bad optionals, a NaN third set optional and mandatory, an `N` of `0xFFFFFFFF`, a bad optional in list 1 beside a mandatory good warp in list 3, optional good then mandatory bad second) all pass on the branch on all 13 entries.

**5. Gates.** `just validate`, `just lint`, `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just doc-check`, `just msrv`, `just decisions-audit` (0 structural errors) and `just cost-audit`: green. `just decisions-audit --changed origin/main` is advisory and lists the expected governing decisions. Fuzz, 60 seconds each, no crash: `opcode` 1,609,563 runs (with the new differential), `warp_opcode` 2,254,807, `demosaic` 515,240, `develop` 301,111. **Not run: `just semver-check-offline 0.3.0 patch`** (0.3.0 is not in this host's cargo registry cache; only 0.2.1 to 0.2.7). The public-API claim was verified by diff instead (item 2); the one added `pub` item is `#[doc(hidden)]` behind the `fuzzing` feature, as `__fuzz_warp_planes` is. Run the offline gate on a host that has 0.3.0 cached before the cut.

**AC12 wording.** "If the lookup returns `Err(e)` the strict one returns an `Err` of the same variant" cannot hold (a list with an unread bad block before a truncation: strict says `Malformed`, the lookup reaches the truncation). The differential asserts the weaker form that holds and still catches a swallowed framing error. Accepted; the spec text is the thing to correct at ship.

### Punch list (ranked)

No ship-blockers. Follow-ups, most important first:

- **FU-1 (docs; fix before the 0.3.1 cut, cheap).** Public rustdoc still describes the old behaviour. `opcode::sensor_geometry_warp` (`src/opcode.rs`, the `# Errors` list and the first line): "whatever its flags", "Whatever `parse_opcode_list` returns for the list's bytes" and `MalformedOpcodeParams` for an unreadable block are no longer true of an optional first warp, which is now `Ok(None)`, nor of a malformed optional `GainMap` or `FixBadPixelsConstant` in list 3. Also unqualified "a malformed first `FixBadPixelsConstant` is `MalformedOpcodeParams`" / "`N` other than 1 or 3 is `MalformedOpcodeParams`" in `DevelopOptions::mono_mix` (`src/develop.rs` about 405 to 414), `scratch_len` (about 2064), and the plane entries' error lists (`src/color.rs` about 785 to 790). They say "malformed" without "mandatory". Doc-only; `DevelopPath` and the entry docs the spec listed were updated correctly.
- **FU-2 (record wording).** `CHANGELOG.md` `[Unreleased]` keeps the PATCH-010 line (about 66 to 68) that says a malformed optional opcode "in `OpcodeList1` is refused", which contradicts the new `Fixed` entry in the same section; the 0.3.0 notes (about 356 and 368) carry no "release correction" marker although the new entry says it "corrects the 0.3.0 release note" and `DEC-104` item 7 says so too. `DEC-084`'s SPEC-098 amendment ("an optional malformed one is refused rather than skipped") has no `DEC-104` pointer, although `DEC-086` and `DEC-088` do.
- **FU-3 (test).** Add a flags word with bit 1 set (3) beside the flags 0 and 1 cases in `tests/colour_optional_opcode.rs` (kills M9 for the new lookups); optionally compare the warp's sets, not presence only, in the fuzz differential (the unit test does compare full `WarpPlanes`).
- **FU-4 (process).** The spec's `task.cycle` is still `design`; the build's checklist says to advance it to `verify`. The semver offline gate still has to run on the maintainer's host (above). The AC12 sentence should be corrected at ship.
- **FU-5 (note).** The unlisted test edits (F8 fixture to mandatory) remove the optional-malformed-warp case from the developed-mix ranked-pair tests; the same case is now covered by `ac6` and `ac10` here. No action.

### Cost self-report

- **Tokens (total):** 13371303 (a floor, measured before the verify commit and PR)
- **Estimated USD:** 5.86, at an ASSUMED 3 USD in and 15 USD out per Mtok with the cache multipliers of `docs/cost-tracking.md` (1-hour cache writes at 2.0), the same assumption as the build, because this repo records no list price for `claude-sonnet-5-5`.
- **Duration (minutes):** about 32
- **Source of the number:** this session's transcript, each `message.id` once at its largest output, no subagents (`basis: transcript`).

### Reflection

1. **What was unclear?** — Which AC12 form is attainable; and `--lib X` plus `--test Y` with one name filter applies the filter to both, so my first mutant loop silently skipped the integration test and reported survivors that were not (caught because C1 to C3 "survived").
2. **A constraint or decision that should have been listed?** — None.
3. **Do differently?** — Run the mutant loop with the two targets as separate commands from the start, and run only one loop at a time on a shared worktree.

## Re-verify at `8f0d789` (2026-12-10)

Requested by the maintainer through the orchestrator after the build's fix-up commit for FU-1 to FU-3 (previous head `d0c2707`). Re-derived from the diff, not from the builder's note.

**Verdict: APPROVED at `8f0d789`. No ship-blocker. FU-1, FU-2 and FU-3 are closed; FU-4 and FU-5 stay open notes for the maintainer, plus one new nit (FU-6).**

1. **Diff scope.** `/usr/bin/git diff d0c2707 8f0d789` touches seven files: `CHANGELOG.md`, `DEC-084`, `HANDOFF-261` (a note), `src/color.rs`, `src/develop.rs`, `src/opcode.rs`, `tests/colour_optional_opcode.rs`. In `src/` every changed line is a `//` doc comment (a filter for non-comment changed lines returned nothing), so there is no behaviour and no public API change; `lib.rs` and `Cargo.*` are untouched.
2. **FU-1 closed.** `sensor_geometry_warp` now says an optional first warp with an unreadable block is `Ok(None)`, that framing and unknown-mandatory errors still apply, and that other opcodes' blocks are left unread. `DevelopOptions::mono_mix`, `scratch_len`, `develop_warp`, `mix_ca_halo` and the plane entries' error list say "mandatory" for the refusals and describe the skip. A grep for the old wording ("optional or not", unqualified refusals) finds nothing stale; the remaining "whatever its flags" lines describe which instance is applied, which is still true. `just doc-check` green.
3. **FU-2 closed.** The PATCH-010 line and both 0.3.0 notes carry a release-correction marker; the Unreleased wording ("`GainMap` in `OpcodeList2` is still refused") matches the behaviour; `DEC-084`'s SPEC-098 amendment now points to `DEC-104`. **FU-6 (nit):** the 0.3.0 `OpcodeList1` note says "a malformed `GainMap` is still refused", but a `GainMap` in `OpcodeList1` is now never read; only `OpcodeList2` ones are refused. Say "in `OpcodeList2`".
4. **FU-3 closed.** Flags-3 cases (optional bad fbpc, optional NaN warp, optional unknown) and a flags-2 mandatory case exist in AC1 and AC3. With mutant M9 (`optional()` as `flags == 1`) applied to `8f0d789` in a scratch worktree, `ac1` and `ac9` fail (14 passed, 2 failed); clean, all 16 pass. The spec lists M1 to M8 only, so its mutant table is unchanged and still consistent; M9 is an extra of this verify.
5. **Gates at `8f0d789`.** `just test` with `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`: 1290 passed, 0 failed, 1 ignored. `just validate`, `lint`, `lint-ci`, `lint-no-allow`, `doc-check`, `decisions-audit` and `cost-audit` green. Fuzz was not re-run: no code changed. **`just semver-check-offline 0.3.0 patch` still cannot run on this host** (0.3.0 not in the cargo cache); the public surface is unchanged by this diff.

**Open notes for the maintainer:** FU-4 (spec `task.cycle` still `design`; run the offline semver gate on a host with 0.3.0 cached; correct the AC12 "same variant" sentence at ship), FU-5 (the F8 fixture edits; no action), FU-6 (wording above).
