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
  id: HANDOFF-261
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5       # corrected to what ran; tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 18328600           # REAL combined count — what cost-audit reads
  estimated_usd: 7.41              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 40
  branch: fix/spec-126-skip-optional-opcode
  pr: 517
  completed_at: 2026-12-10         # YYYY-MM-DD
  notes: "FLOOR, measured live before the last commits. Transcript of this build session only (76 deduplicated messages of claude-sonnet-5-5; input 152, cache creation 252,213, cache read 18,005,332, output 70,903). The rate is an ASSUMPTION: 3 USD in and 15 USD out per Mtok with the cache multipliers of docs/cost-tracking.md, because this repo records no list price for claude-sonnet-5-5. to_agent was corrected from the tier_map's claude-opus-5 to the model that ran. Ship should re-sum after the session ends." 
  synced_at: 2026-12-09
---

# HANDOFF-261: Build SPEC-126, the colour develop skips a malformed optional opcode

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `SPEC-126` to `claude-opus-5` (acting as
`implementer`) for the **build** cycle: make `tests/colour_optional_opcode.rs` pass, in the
shape `DEC-104` fixes, with no change to any output that develops today.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-045-a-malformed-optional-opcode-no-longer-stops-the-colour-devel.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-126-the-colour-develop-skips-a-malformed-optional-opcode.md`
  (the ACs, the failing tests, the rule-clause map, the planned mutants and the moved
  assertions are the contract)
- **Decision:** `./decisions/DEC-104-the-colour-family-skips-an-optional-opcode-whose-parameters-cannot-be-read-and-never-reads-one-it-does-not-apply.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 5's measured
  toolchain table.
- **Notes folder** (outside the repo; the probe that measured the 0.2.7 and 0.3.0 answers):
  `/Users/jyashinsky/Library/Application Support/Claude/side-session-notes/local_3dcd014f-4ca4-4c0e-ad92-ea92b5e4e42b/spec-optional-opcode-design/`
  holds `zz_probe_gen.rs` (builds one DNG per opcode-list case), `zz_probe_run.rs` (runs
  each case through every colour-family entry and the mono develop and prints a hash or the
  error) and the two result tables (`probe-v0.2.7.txt`, `probe-head-0.3.0plus-main-ce79dba.txt`).
  They are prototypes for the test file, not code to commit: copy the case list, not the
  harness.

### Decisions that apply

- `DEC-104` (this repo's `/decisions/`) the rule: skippable means optional, recognised and
  `MalformedOpcodeParams` from the strict parse of the block; position decides which
  instance is the first; an unapplied optional opcode is never read; the mono develop,
  `OpcodeList2` and the public parsers stay strict; the accessor follows the entries; silent;
  `DEVELOP_VERSION` stays `"9"`.
- `DEC-086` item 7 and `DEC-088` item 5, the 0.3.0 refusals this amends; `DEC-087` item 1
  (`sensor_geometry_warp`); `DEC-069` section 3 (`GainMap` refusals, unchanged);
  `DEC-049` (the required-processing check, unchanged); `DEC-060` section 2 (the
  allocation-free walkers).

### Constraints that apply

- `no-panics-on-untrusted-input`: the new lookups read attacker bytes. No indexing, no
  `unwrap`, `checked_*` and `.get()`; the fuzz differential in AC12 is the mechanical proof.
- `oracle-must-be-shown-red`: the test file lands first, red on `main`, with its failure
  output in the handback; the planned mutants M1 to M8 are the verify's.
- `library-not-application`, `provenance-recorded-per-algorithm` (no new algorithm: no row).

### Prior related work

- `SPEC-098`, `SPEC-099`, `SPEC-100` (what made the colour family read these opcodes),
  `SPEC-054` (the required-processing check), `SPEC-065` (the walkers' differential).
- The signal `colour-develop-could-skip-a-malformed-optional-opcode`.

## Expected Deliverables

- The failing tests in `SPEC-126` passing, with the moved assertions edited as listed there
  and no other existing expected value changed (AC11).
- The two crate-private lookups, the five call-site changes, the doc updates, the fuzz hook,
  differential and seeds (AC12), the CHANGELOG entry, and the two amendment notes already in
  `DEC-086` and `DEC-088` left in place.
- A PR against `main` from branch `fix/spec-126-skip-optional-opcode`, whose description lists
  this handoff, the spec, the stage, the project, `DEC-104` and the decisions above, "new DEC:
  none", "provenance: none, no new algorithm", and the oracle layer and red-proof.
- Gates run and named in the handback: `just test` (not `just test --all-features`; the
  corpus set with `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`),
  `just lint`, `just lint-ci`, `just lint-no-allow`, `just doc-check`, `just fuzz-opcode`,
  `just fuzz-warp`, `just fuzz-demosaic` (60 seconds each), `just msrv`,
  `just semver-check-offline 0.3.0 patch` (needs the cached baseline; if it is not cached
  ask first, do not download).

### If `cycle: verify` — the verify contract

(Not this handoff; the verify handoff is written at the build's end.)

## Out of Scope

- The mono develop, `OpcodeList2`, the public parsers, any new public item or `Error` variant.
- A `DEVELOP_VERSION` or `MONO_MIX_VERSION` bump; cutting, tagging or publishing 0.3.1.
- Editing a pinned digest, a preset weight or a corpus fixture.
- Working around a failing existing test other than the listed moves: report it.

## Watch-outs (read before the first edit)

- Start with the test file alone and watch it fail on `main`; commit it first.
- Before the mono literals in `ac9` are pinned, re-derive them on `main`; stop if they differ
  from `SPEC-126`'s.
- `first_warp_planes_skipping` must refuse an unknown or newer mandatory id as
  `first_recognised` does, and walk the whole list for framing; a lookup that stops at the
  first match fails M7.
- Only `MalformedOpcodeParams` is skippable. Confirm by test that every params parse returns
  it (not `Truncated`) for a block that is too short, including a 0-byte block.
- Commit message bodies: plain prose, no code tokens, or the push is rejected. Use
  `/usr/bin/git`, not `rtk git`. Stage explicit paths. If the corpus is absent the tier-B tests
  skip loudly; do not report them green.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `fix/spec-126-skip-optional-opcode`, PR 517 (https://github.com/jysf/irradiance/pull/517).
- **Completed at:** 2026-12-10
- **All acceptance criteria met?** Yes, AC1 to AC12, with the two deviations below. The first commit (0a555ac) is `tests/colour_optional_opcode.rs` alone; the lookups, moved assertions, fuzz differential, seeds and docs follow in the second.
- **For `verify`:** not this handoff.

**Red on main before any code change** (`cargo test --all-features --test colour_optional_opcode` at 0a555ac, 16 tests): 8 failed, 8 passed. Red: `ac1_an_optional_opcode_that_cannot_be_read_is_skipped_in_list_1` (`Colour on 'l1 optional fbpc 7 bytes': expected the Base output, got MalformedOpcodeParams { id: 4, declared_size: 7 }`), `ac2_a_skipped_instance_is_still_the_first`, `ac3_an_optional_malformed_opcode_with_no_cfa_reaches_the_cfa_check` (`got MalformedOpcodeParams`, wanted `NotAColorFilterArray`), `ac6_list_3_skips_what_it_does_not_apply_and_cannot_read` (`Plane on 'l3 optional warp 4 bytes': ... got MalformedOpcodeParams { id: 1, declared_size: 4 }`), `ac6_a_mandatory_bad_warp_and_a_later_good_one`, `ac8_the_accessor_follows_the_entries_and_the_public_parsers_do_not` (`the accessor must answer Ok(None), got Err(MalformedOpcodeParams { id: 1, declared_size: 4 })`), `ac10_every_colour_entry_gives_the_same_answer_on_every_list_in_the_table` (`Plane answers differently from Colour: MalformedOpcodeParams vs accepted`), `ac10_scratch_len_agrees_with_the_develop_on_a_skipped_warp`. Green guards, as the spec predicted: `ac3_a_mandatory_malformed_...`, `ac4`, `ac5`, `ac7`, `ac9` (the three mono digests re-derived on main equal the spec's: `942c9728ac492c19`, `a8528cf5cf16d806`, `b8c3992726c7183f`), and the reference-differ sanity test. The full red output is in the session notes, and the failing set equals the spec's list exactly. After the change all 16 pass.

**Verify follow-ups FU-1 to FU-3 (fix-up commit on this branch, 2026-12-10).** FU-1: the rustdoc of `sensor_geometry_warp`, `DevelopOptions::mono_mix`, `scratch_len`, the warp-for-mix helper and the plane entries' error lists now say a mandatory opcode is refused and an optional one whose block cannot be read is skipped. FU-2: the PATCH-010 line and the two 0.3.0 notes in the CHANGELOG carry a release-correction marker, and DEC-084's SPEC-098 amendment points to DEC-104. FU-3: `tests/colour_optional_opcode.rs` gains flags-3 cases (optional bad fbpc, optional NaN warp, optional unknown) in AC1 and a flags-2 mandatory case in AC3; with the optional test changed to flags equal to 1 (mutant M9) `ac1` and `ac9` fail, on the branch all 16 pass. The spec lists no M9, so its mutant table is unchanged. No behaviour or public API change. `just test` with the corpus (1290 passed, 0 failed), `just validate`, `just lint` and `just doc-check` green. FU-4 and FU-5 untouched. The recorded cost is unchanged and stays a floor (the fix-up is not added to it; ship re-sums).

**Gates run, all green:** `just test` with `IRRADIANCE_CORPUS_DIR` set to the held corpus (1290 passed, 0 failed, 1 ignored; the corpus tier ran, only the four optional SDK cross-checks SKIP, as always); `just lint`; `just lint-ci`; `just lint-no-allow`; `just doc-check`; `just msrv`; `just validate`; `just fuzz-opcode`, `just fuzz-warp`, `just fuzz-demosaic` (60 seconds each: 1,202,202, 2,359,607 and 681,272 runs, no crash). **Not run: `just semver-check-offline 0.3.0 patch`**, because irradiance 0.3.0 is not in this host's registry cache (only 0.2.1 to 0.2.7 are); I did not download it. The public-surface check was done by hand instead: the only new `pub` item in the diff against main is the `#[doc(hidden)]` hook behind the `fuzzing` feature, so the default and `--all-features` surfaces gain nothing. Running the cached-baseline gate on the maintainer's checkout (where 0.3.0 is cached) before the 0.3.1 cut is the remaining step. I did not run the verify's mutants M1 to M8.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** 18,328,600 (a floor, measured before the final commits)
- **Estimated USD:** 7.41, at an assumed 3 USD in and 15 USD out per Mtok with the doc's cache multipliers (this repo records no list rate for the model that ran)
- **Duration (minutes):** about 40
- **Source of the number:** the build session's own transcript, each message.id counted once at its largest output (`basis: transcript`)

### Drift and new artifacts

- **New decisions emitted:** none (DEC-104 was the design's).
- **Deviations from spec:**
  - AC12 says "if the skipping lookup returns `Err(e)` then the strict one returns an `Err` of the same variant". That cannot hold: for `[optional bad GainMap, truncated framing]` the strict walk stops at the earlier `MalformedOpcodeParams` while the lookup, which never reads the `GainMap`, reaches the framing and returns `Truncated`. The differential asserts the weaker statement that does hold and still catches a swallowed framing error: a lookup `Err` implies a strict `Err`, equal answers where the strict walk is `Ok`, and a strict `Err` with a lookup `Ok` only when the strict error is `MalformedOpcodeParams`. The warp half is compared against the strict per-plane walk (`__fuzz_warp_planes`), not `parse_warp_rectilinear`, because the latter accepts an `N` of 2 that the per-plane parse refuses.
  - The spec's moved-assertion list was not complete. Besides the three it names, the developed-mix fixture for fault F8 (`tests/support/developed_mix.rs`, `malformed_optional_warp`) and the "one block both malformed and tangential" test in `tests/developed_mix.rs` built an optional malformed warp and were red after the change (also `tests/develop_scratch_alloc.rs` through that fixture). They were switched to a mandatory block (flags 0), which keeps the refusal they assert; the optional helper is kept for the skip. These match the spec's own instruction to move any OPTIONAL malformed fixture it finds, but they are more than the "none expected" it gave for the other files.
  - `first_warp_planes` (the strict per-plane walk) no longer has a develop caller, so it is now compiled only under `cfg(any(test, feature = "fuzzing"))`, as the reference for the differential and the unit tests. Otherwise `-D warnings` fails on dead code. `first_warp_is_mandatory` and the public parsers are unchanged.
  - `just semver-check-offline` could not run (baseline 0.3.0 not cached), see above.
- **Follow-up work identified:**
  - Run `just semver-check-offline 0.3.0 patch` on a host that has 0.3.0 cached before the 0.3.1 release spec.
  - The 0.3.0 release note and `DEC-086` item 7 / `DEC-088` item 5 amendment notes already name the change; the release spec should repeat the CHANGELOG line.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The AC12 "same variant" invariant is false for a list with an earlier unread bad block; and the listed moved assertions missed the F8 fixture and its alloc test. Neither cost long.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The `-D warnings` dead-code consequence for the retired strict `first_warp_planes`, and the note that `scratch_len` for the scratch entry runs before the required-processing check (so the table's `UnsupportedRequiredOpcode` row reads `Malformed` for that one entry while red).

3. **If you did this task again, what would you do differently?**
   — Run `cargo fmt` only in the root, not inside `fuzz/` (it reformatted four unrelated fuzz targets, reverted before commit), and measure the cost transcript once at the end.
