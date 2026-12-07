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
  id: HANDOFF-249
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5         # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-007

project:
  id: PROJ-006
  # No `stage:` — a patch attaches to the PROJECT, not a stage (projects/_templates/patch.md).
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
  tokens_total: 11622122           # REAL combined count — what cost-audit reads
  estimated_usd: 8.44              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 25
  branch: verify/patch-007
  pr: 476
  completed_at: 2026-12-07         # YYYY-MM-DD
  notes: "Independent verify of PATCH-007 at dd835b8 in a side session started by the PROJ-006 orchestrator, verdict approved with fixes V-1 (handback-sync id check matched line by line) and V-2 (doc-check red-proof never proved the no-default private build), plus V-3 wording. A FLOOR measured over transcript 8503a2a0-3f0d-48b4-bcf4-fd12b565b1a1.jsonl before the handback commit (72 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 159 + cache-creation 165,456 (all 1-hour) + cache-read 11,413,482 + output 43,025, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit, push and CI wait come after." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-249: private doc links and hygiene residuals before 0.3.0

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-007` to `claude-opus-5`
(acting as `verifier`) for the **`verify`** cycle. You did not write this patch.
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/PATCH-007-private-doc-links-and-hygiene-residuals-before-0-3-0.md`
  (Problem, Fix, Failing Tests and the red/green evidence per item).
- **The patch it follows:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/done/PATCH-006-pre-release-hygiene-before-0-3-0.md`,
  its Follow-ups table (V-3, V-4, V-6 and item 7 are this patch's scope; V-5 is not).
- **Signals:** `ljpeg-private-doc-links-break-the-private-items-doc-build`,
  `handback-sync-does-not-take-a-patch`, `spec-cost-totals-not-checked-against-sessions`,
  `fuzz-ac-does-not-reach-the-new-entries` in `guidance/signals.yaml`.
- **Patch lane:** AGENTS.md "The patch lane" and the handoff/handback contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `decisions/DEC-003` — the patch lane: no new product command or flag, no pixel change.
- `decisions/DEC-009` — a gate's red-proof runs a control green, then a mutation red.
- `decisions/DEC-013` — the delegated-cost handback contract `handback-sync` serves.

### Constraints that apply

- `oracle-must-be-shown-red` — each item was shown red before its fix.
- `no-panics-on-untrusted-input` — the new seeds take the develop and demosaic fuzz
  smoke jobs into the developed mix.
- `cost-captured-per-cycle` — cost-audit's session_count check.

## What it does

1. **Doc links.** 26 unresolved intra-doc links in the private-items doc build, fixed
   in doc comments: the outer doc on `mod ljpeg;` (lib.rs) becomes a plain comment (it
   merged with the module's inner docs, which rustdoc then resolved from the crate
   root: 14 links), and 12 links to `cfg(test)`-only items in `color.rs`, `warp.rs`
   and `demosaic.rs` now point at the production items or name the test item as code.
   `scripts/doc-check.sh` (the `docs` CI job and `just doc-check`) also builds both
   feature surfaces with `--document-private-items`, after the public builds;
   `scripts/doc-check-red-proof.sh` plants one broken private link.
2. **V-4.** `scripts/handback-sync.sh` refuses an id that is not SPEC or PATCH plus
   digits; `scripts/handback-sync-red-proof.sh` scenario 5.
3. **V-6.** `cost_totals_mismatch` (`scripts/_lib.sh`) compares `session_count` with the
   number of session entries; three cases in `scripts/cost-audit-red-proof.sh`.
4. **V-3.** A synthetic colour-calibrated CFA seed (`examples/fuzz-seeds.rs`
   `colour_mix_seed`): `fuzz/seeds/demosaic/colour-cfa-calibrated.tiff` and two
   develop seeds with option bit 6. No target change.

## What to attack

1. **Red before, green after, by yourself.** In a disposable copy: main's
   `doc-check.sh` with the new red-proof (red: "did NOT go red on a private doc");
   main's `handback-sync.sh` with the new red-proof; main's `_lib.sh` with the new
   cost-audit red-proof. Then each on the branch head.
2. **The doc fixes say true things.** Read each of the 26 rewordings against the code:
   does each linked item exist outside tests, and is each sentence still accurate?
   Is anything in the public docs changed (it should not be)?
3. **The gate's shape.** Is the private build in the same script, job and recipe, and
   does a public doc linking a private item still fail by `private_intra_doc_links`
   (the private builds turn that lint off, so they must run after)?
4. **handback-sync.** Other bad ids (`SPIKE-001`, `spec-007`, an empty string,
   `PATCH-007 extra`): clean refusal, nothing written?
5. **cost-audit.** Every shipped spec and patch still passes; a missing
   `session_count` line, and a count that is right but written `"3"`.
6. **V-3.** On a scratch copy with a panic at the top of `developed_mix_strips`, run each
   CI fuzz command (`cargo +nightly fuzz run <t> fuzz/corpus/<t> fuzz/seeds/<t> --
   -max_total_time=60`, empty corpus) with main's seeds and with the branch's: survives
   then found. And the unplanted tree runs 60 s clean. Does the seed reach the CA arm
   (`MixCa`) or only the plain strips? (It has no CA warp; say whether that matters.)
7. **No output change.** `DEVELOP_VERSION` and `MONO_MIX_VERSION` unchanged, no `src/`
   edit outside doc comments, digest tests and the corpus suite unchanged.

## Out of Scope

- PATCH-006/V-5 (the 62-round bound; its signal note stays as it is), the perf AC
  wording, anything under PROJ-007 or PROJ-008.
- CHANGELOG and archiving: the ship cycle's job. Merging.

## Return Criteria — how to hand back

1. Gates you ran, pasted: at least `just validate`, `just cost-audit`,
   `just cost-audit-red-proof`, `just handback-sync-red-proof`, `just doc-check`,
   `just doc-check-red-proof`, `just gate-audit`, `just lint-ci`, and `just test`
   (bare; it already has all features) with `IRRADIANCE_CORPUS_DIR` set.
2. Red before reproduced and green on the branch head.
3. Mutate only in disposable copies; use `/usr/bin/git` for anything you report.
4. Fill the `handback:` front-matter with a real `tokens_total` measured from your
   transcript (each `message.id` once), priced per `docs/cost-tracking.md`
   "Pricing", and correct `handoff.to_agent` to the model that ran. `notes:` on
   one physical line.
5. Verdict: ✅ APPROVED (with SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `verify/patch-007` → https://github.com/jysf/irradiance/pull/476 (base `patch/patch-007-private-doc-links`)
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes, with two small fixes in the verify PR (V-1, V-2)
- **For `verify`:** ✅ APPROVED at dd835b8, with fixes V-1 and V-2 on the verify branch
  and the notes below.

Gates, run by the verifier on dd835b8 plus the verify's fixes: `just test` bare with `IRRADIANCE_CORPUS_DIR` set, 1,224 passed, 0 failed, 1 ignored,
corpus 17/17; `just lint-ci`, `just lint-fuzz`, `just fmt-check`, `just validate` (129
artifacts), `just cost-audit`, `just cost-audit-red-proof`, `just handback-sync-red-proof`,
`just gate-audit` (16 scripts), `just doc-check` (four builds, 0 warnings) and
`just doc-check-red-proof` (now three mutations), all green.

Item by item (evidence log: the orchestrator's notes folder,
`patch-007-verify-evidence.md`):

1. **Doc links, 26 to 0.** Re-measured on 3410bce with the gate's own flags
   (`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --lib <features>
   --document-private-items`): 26 unresolved links on both `--all-features` and
   `--no-default-features`, exit 101. By target: 14 ljpeg (`parse_headers` 2,
   `HuffTable` 3, `HuffTable::build`, `ScanReader` 3, `ScanReader::restart`, `Frame`,
   `reconstruct`, `decode_into`, `Category16`), `ChromaticShift::resample` 6 (color.rs 3,
   warp.rs 3), `ChromaticShift::value` 3, `bilinear_sample` 2, `GreenPlane` 1. On dd835b8:
   0 on both, exit 0. `mod ljpeg;` is private (no `pub`, no re-export), so its docs never
   reach the public build; the ljpeg.rs `//!` docs are unchanged and now resolve. The
   public docs did not change: I built both public surfaces on 3410bce and dd835b8 and
   diffed the HTML; with source-line anchors normalised, every item page is identical
   (only the `src/` source-view pages differ). Every `src/` diff line is a comment, and
   `DEVELOP_VERSION` and `MONO_MIX_VERSION` are untouched. Each of the 12 relinks says a
   true thing: `CaDelay::finish_row` calls `resample_column` with a column from its
   `CaColumnSource`; `RingRows` is the `CaSamples` passed to it; `TableColumns` is the
   lookup `resample` does (table entry, else `ChromaticShift::column`);
   `RadialMap::sample` is `bilinear_sample_with`'s two halves; `resample_column` is
   `resample` minus its lookup. One small gap, fixed (see V-3 below). The gate: a
   broken private link planted in ljpeg fails each private build on its own (all
   features and no default features); one planted in `dng` (write only) fails only
   the all-features private build; both public builds pass with either plant. But the
   red-proof stopped at the all-features private build, so dropping the no-default
   private build went unnoticed (V-2, fixed).
2. **V-4, handback-sync.** Refused, exit 1, nothing written under projects/:
   `patch-007`, `spec-122`, ` PATCH-007`, `SPIKE-001` ("Unknown argument"); `PATCH-007 `,
   `PATCH-`, `PATCH-007 extra`, `PATCH-007/../x`, `PATCH-../../x`, `PATCH-00*`, and an
   Arabic-Indic digit ("Not a spec or patch id"). Extra digits (`PATCH-0070000000000`,
   `SPEC-999999`): accepted by shape, "not found". A valid id with no handoff
   (`PATCH-001`): exit 0, "no handoffs found", as before. A valid unsynced id (`PATCH-007`,
   handback pending) exits 1 and names HANDOFF-249. One hole: an id with a newline
   (`PATCH-007` and `PATCH-1` on two lines) passed the check, because `grep` matches line
   by line, and was stopped only by "not found" later (V-1, fixed). The red-proof's
   scenarios 1 to 4 (archived and active patch, archived spec, idempotence) still pass.
3. **V-6, cost-audit.** On a copy, SPEC-122 (4 sessions) with `session_count` 5, 3,
   `null`, `~`, missing, `"4"` or `-4`: each refused by name with "totals". `4   # note`
   and `04` pass. A quoted `"4"` is refused but reported as "0 sessions" (the parser reads
   a non-integer as 0); refusing a string is right, the wording is a nit. Across all 129
   spec and patch files, a YAML parse agrees with the awk count for every shipped one
   (121): no shipped record is refused wrongly or accepted wrongly. The one mismatch is
   SPEC-102 (PROJ-007, not shipped, `session_count: 0` with one session), which the gate
   will catch at its ship; I did not touch it. `just cost-audit` green.
4. **V-3, seeds.** Regenerated with `cargo run --all-features --example fuzz-seeds` into a
   copy with `fuzz/seeds/develop` and `demosaic` deleted first: the whole `fuzz/seeds`
   tree is byte-identical to dd835b8. The two develop seeds differ only in their last
   byte (0x40, 0x43); the demosaic seed ends in 13 zeros and a 6. Built from synthetic
   numbers by `tests/support/dng_writer.rs`; nothing reads the corpus; no "Leica" bytes
   in them. Fuzz runs, `cargo +nightly fuzz run <t> <empty corpus> <seeds> --
   -max_total_time=60`, scratch copies:
   - panic at the top of `developed_mix_strips`, main's seeds: `develop` 1,480,183 runs,
     `demosaic` 1,677,478 runs, both exit 0, not reached;
   - the same plant, the branch's seeds: both exit 1 on the plant while loading the
     seeds, before INITED;
   - panic at the top of `mix_strips_shifted` (the `MixCa` arm), the branch's seeds:
     `develop` 955,603 runs, `demosaic` 1,655,285 runs, both exit 0, NOT reached;
   - the real tree: branch seeds `develop` 1,002,694 and `demosaic` 1,590,862 runs; main's
     seeds 1,407,699 and 1,669,939; all exit 0. The existing seeds load as before (INITED
     with the same corpus size and coverage as main: develop 30 inputs and cov 2231,
     demosaic 11 and 1787); the new ones add coverage (develop cov 2890, demosaic 2610).
   The CA arm matters: it is the developed mix's other strip path, with its own ring and
   column arithmetic, and no seed reaches it. The patch says so; a follow-up is below.
5. **Overall.** Pixel output unchanged (comments only; the digest and golden tests are in
   `just test`, green). Patch cost: totals 26,024,888 and 16.91 equal its one session, and
   I re-derived that session from transcript b288c102 at 126 messages. It was recorded as
   a floor: the whole transcript now reads 140 messages, 30,018,581 tokens, 19.13 USD
   (input 284, 1-hour cache writes 242,429, cache reads 29,701,815, output 74,053). The
   ship may replace the floor. Signal notes are accurate. Nothing out of scope: no
   PROJ-007 or PROJ-008 file, no new recipe, job, command, flag or public API.

**Mutants** (pre-registered, scratch copies only; expected outcome first):
- handback-sync, against the red-proof with the verify's newline case: H1 delete the
  check, H2 digits optional, H3 no end anchor, H4 no start anchor, H5 any characters,
  H6 back to the line-based grep: 6 of 6 caught (H4 was expected equivalent; the
  newline case catches it).
- cost-audit: C1 no count comparison, C2 only a high count, C3 only a low count, C5 the
  wrong key: caught. C4 (no null-to-0 step) survived, as expected: awk reads `null` as 0
  anyway, so it is equivalent. 4 of 4 non-equivalent caught.
- doc-check: D1 no private loop, D2 private all-features only, D3 private no-default only,
  D4 private without `-D warnings`: caught by the verify's red-proof. D2 SURVIVED the
  patch's own red-proof (V-2). D5 (private builds before the public ones) survived, as
  expected: equivalent, since `set -e` runs every build and any red fails the gate.
- Total: 14 of 14 non-equivalent mutants caught; 2 equivalent survivors (C4, D5).

**Findings:**
- **V-1 (fixed).** `handback-sync.sh` checked the id with `printf | grep -Eq`, which
  matches any one line, so an id with an embedded newline passed and was stopped only
  by "not found". Now a whole-string bash match; red-proof scenario 5 adds the newline
  id and requires the "Not a spec or patch id" refusal, not just a non-zero exit. Red on
  the patch's script, green on the fix.
- **V-2 (fixed).** `doc-check-red-proof.sh` never proved the no-default private build:
  its plant fails the all-features private build first, and the gate stops there.
  Step 6 plants a private doc linking `crate::dng::write`, which resolves only with
  `write` on, so only the no-default private build can reject it. D2 is now caught.
- **V-3 (fixed, nit).** Two of the patch's comments: `CaDelay::finish` said the column
  came from "the lent table or the developed mix's words", leaving out the computed
  column (`CaColumns::Computed`, `TableColumns(None)`); and `bilinear_sample_with`'s
  first sentence was broken across a short line. Reworded, no link added.
- **V-4 (not fixed, residual).** No seed reaches the developed mix's CA arm
  (`mix_strips_shifted`); a panic there survived both 60 s smokes. A seed with the
  colour calibration and a `WarpRectilinear` would close it. For the next hygiene patch
  or the 0.3.0 stage, under signal `fuzz-ac-does-not-reach-the-new-entries`.
- **V-5 (not fixed, nit).** cost-audit reports a quoted `session_count: "4"` as "0
  sessions". Refused correctly; only the wording misleads.
- **V-6 (info).** The patch cycle's cost is a floor (26.02M, 16.91 USD); the full
  transcript reads 30.02M, 19.13 USD. For the ship to update if it wants.

### Cost self-report

- **Tokens (total):** 11,622,122 (a FLOOR, measured before the handback commit, push and CI wait)
- **Estimated USD:** 8.44
- **Duration (minutes):** 25 (to the floor; the CI wait comes after)
- **Source of the number:** harness transcript (`basis: transcript`), each `message.id`
  once with its largest `output_tokens`, priced per `docs/cost-tracking.md` "Pricing".

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none. The fixes are to the patch's own scripts and comments.
- **Follow-up work identified:**
  - V-4: a seed that reaches the developed mix's CA arm.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. `cargo +nightly` needs `~/.cargo/bin` first on PATH here
   (the Homebrew cargo wins otherwise), as the `just fuzz-*` recipes already do.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. DEC-009 already implies a red-proof should prove each surface the gate adds,
   not only the first one reached.

3. **If you did this task again, what would you do differently?**
   — Mutate each loop iteration of a new gate on its own from the start. A gate that
   stops at its first red hides every later surface from a single plant.
