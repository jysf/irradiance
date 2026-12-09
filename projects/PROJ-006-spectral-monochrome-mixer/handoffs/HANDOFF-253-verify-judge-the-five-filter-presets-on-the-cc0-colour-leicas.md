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
  id: HANDOFF-253
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-124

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
  tokens_total: 7983689            # REAL combined count — what cost-audit reads
  estimated_usd: 6.21              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 29
  branch: claude/spec-124-verify-6258a5
  pr: 486
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the verify commit, the PR and the CI wait over transcript 6d69d038-02ca-4d98-8946-7e3d47ef18d7.jsonl (35 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 70 + cache-creation 145,562 (all 1-hour) + cache-read 5,501,756 + output 25,074, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x). Verdict approved, no punch items; two nits left for the ship (V-2, V-3). PR 485 was already merged to main (be5b0d1) when this verify started, so the verify PR targets main, not the deleted build branch. RE-SUMMED AT THE SHIP over the whole transcript (46 unique message.ids, no subagents): input 96 + cache-creation 156,461 (all 1-hour) + cache-read 7,797,283 + output 29,849 = 7,983,689, so 6.21 USD; the floor above was 5,672,462 / 4.83."
  synced_at: 2026-12-08
---

# HANDOFF-253: Verify judge the five filter presets on the CC0 colour Leicas

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-124` to a cold
`claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the build in
PR 485 (`feat/spec-124-build-judge-filter-presets`, head `b5f9af0`, HANDOFF-252's
handback).

## Context the Receiving Agent Needs

### Primary

- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-043-filter-presets-as-named-weight-sets.md`
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-124-judge-the-five-filter-presets-on-the-cc0-colour-leicas.md`
  (AC0 to AC9, the Failing Tests' MT1 to MT3, the Judging Record)
- **Build handback:** HANDOFF-252; build and design evidence in the notes folder
  (`spec-124-build-*`, `spec-124-design-*`, `spec-124-failing-tests.patch`).

### Decisions that apply

- `DEC-103` (items 3, 4 and 5), `DEC-083` (the fold and the fade), `DEC-084` and `DEC-088`
  (the developed mix), `DEC-003` (tier B).

### Constraints that apply

- `oracle-must-be-shown-red`, `provenance-recorded-per-algorithm`,
  `library-not-application`.
- STAGE-043's licence rule: the Photography Blog (`-PB`) Q3 and M11 may be viewed locally
  by eye, rendered only outside the repository and deleted afterwards; nothing from them
  is committed, fixtured, digested or tested, and no number from their pixels is quoted.
- No weight is changed or tuned; no PROJ-007 or PROJ-008 file is touched; `dng_validate`
  stays local.

## Expected Deliverables

A verdict on PR 485: each AC's test re-run; `just test` with the corpus set and the
tier-B tests with it unset; MT1 to MT3 re-run in a scratch worktree; `src/` and
`tests/leica_colour.rs` untouched; the viewer run for AC7 with the in-repo refusal; the
Judging Record checked against AC8 and the `ac4` output; the ledger row checked.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Output exactly ONE of:
✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any change to a preset value, `TABLE`, a threshold or `src/` (a finding, not a fix);
  PROJ-007 and PROJ-008 files; merging.

## Return Criteria — how to hand back

Fill the `handback:` front matter and the `## Handback` section; set both statuses to
`completed`; return the verdict.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/spec-124-verify-6258a5`, PR 486 (https://github.com/jysf/irradiance/pull/486), base `main`.
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes, each re-checked here (Apple M4 Pro; corpus at
  `~/PSeven/experiments/crustimg_redo_plus/images`). Scratch scripts and output in the notes
  folder as `spec-124-verify-*`.
- **For `verify`:** ✅ APPROVED at `b5f9af0`. No punch items; nothing changed in the build's
  files.

**Branch state.** The worktree was cut at `b5f9af0` (`/usr/bin/git rev-parse HEAD`). By the
time this verify ran, PR 485 had already been squash-merged into `main` as `be5b0d1` and
the remote build branch deleted; `git diff b5f9af0 origin/main` is empty, so everything
below holds for `main` as it stands. This verify's commit therefore sits on
`origin/main` and its PR targets `main` (the requested base no longer exists). Against
`ed38328` (the build's base) the build adds `tests/filter_presets_leica.rs`,
`tests/preset_sheet.rs`, `tests/support/preset_sheet.rs`, `examples/filter-presets.rs`,
one ledger row and the spec's and HANDOFF-252's records; no `Cargo.toml` or `Cargo.lock`
change.

**AC0 (licence).** `ac0_only_cc0_files_are_read` passed (tier A, also with the corpus
unset). `FILES` is the M10 and the Q2 only; the only `-PB` strings in the four new code
files are the doc comments and AC0's own assertion. Neither manifest entry is a `-PB` path
and both read `CC0-1.0`.

**AC1 to AC5** (`cargo test --all-features --profile corpus --test filter_presets_leica
-- --nocapture`, corpus set): 6 passed in 35 s, peak RSS 2.33 GB; `ac1: 2/2 CC0 file(s)
present`. AC2's region 0.894 of the M10 (21,350,228 pixels) and 0.996 of the Q2
(47,242,927), both over the 0.5 floor. `ac4`'s eight class lines equal the design's probe
and the Judging Record to the code (below). With `IRRADIANCE_CORPUS_DIR` unset: 6 passed,
`ac1: 0/2 CC0 file(s) present`. I also read the test against the spec: `TABLE` is
`DEC-103` item 3 field for field; AC2 checks luminance as a control; the class rules,
first match wins, are AC4's (a neutral pixel cannot meet the sky, warm or foliage rule
under the 1.04 ratio, so the order does not change AC3's class); AC3's bound is
`0.08·65535·m + 2`; AC5's six perturbations are the spec's (a) to (f).

**AC6.** `tests/preset_sheet.rs` 5 passed. Its decoder is its own (its own CRC and
Adler-32; the support module's are private). As an outside check, `sips` reads the
viewer's sheets and a single look as 8-bit Gray at the right sizes, and Python's `zlib`
and `crc32` decode the Q2's `red.png` (1395 × 931, every chunk CRC good, every row filter
0).

**MT1 to MT3** (scratch worktree at `b5f9af0` with its own target directory, removed
afterwards; this tree's `src/` never touched; `spec-124-verify-mutants.txt`): unmutated
control 6 passed; MT1 (Red 5316, 1787 over 7103) red in `ac2`, `ac5` (4 passed, 2 failed);
MT2 (Green as luminance) red in `ac2`, `ac4`, `ac5`; MT3 (Orange and Red exchanged) red in
`ac2`, `ac4`, `ac5`. Each mutant's diff was confirmed before its run. Same tests and lines
as the design's and the build's runs. **3 of 3 killed.**

**AC7** (`spec-124-verify-ac7.txt`). `cargo build --release --all-features --example
filter-presets`, then `--out <scratchpad>/views/cc0 LEICA-M10/f5381888.dng
LEICA-Q2/L1000750.DNG` exit 0, seven PNGs per file. `--out ./target/spec124v-refuse/x`
exit 2 ("refusing ... inside the repository"), the directory absent before and after;
`--out .` exit 2; a missing file exit 1; no arguments exit 2 (usage). `git status --short`
afterwards empty (`--ignored` lists only `Cargo.lock` and `target/`). An extra probe, an
`--out` that climbs back into the worktree's `target/` through a nonexistent directory
and `..`, exits 1 ("cannot resolve the output directory") and creates nothing.

**AC8 (the Judging Record).**
- Every CC0 figure the record quotes matches the `ac4` output printed here: M10 sky
  9649/9810, 9432, 8891, 10554; warm 8734/8434, 9870, 12794, 6902, 6215; foliage
  13738/12614, 11484; neutral 210,807 px within 7 codes (10163 to 10170) around 10167. Q2
  sky 68.61 %, 6305/8107, 7308, 7714, 9782; warm 3624, 4080, 5256 against 2890 and 2652;
  foliage 4226/3831, 3451, 3381; neutral 130,216 px spanning 14 codes (9214 to 9228).
  The "a little over half a stop" (12794/8434, 0.60 stop) and "about a third of a stop"
  (6305/8107, 0.36 stop) are right.
- The Q3-PB and M11-PB entries contain no digit except their file names; they quote no
  value, mean, percentage, count or digest and name no region by a figure.
- The attestation is present (no weight, `TABLE` entry or threshold changed; `-PB`
  rendered only outside the repository and deleted; nothing from them committed; no
  committed test reads them). Findings: none, with the Q2 red-sky observation tied to
  `DEC-103` item 5.
- By eye: I rendered the CC0 sheets and, under the licence rule, the Q3-PB and M11-PB
  sheets into the session scratchpad (outside the repository) and looked at downscaled
  copies. The prose matches what the sheets show (the M10's brick lightest and its red
  disc faded under Red, the disc dark under Green and Ortho; the Q2's sky darkest under
  Red and palest under Ortho; on the M11 the brick lightest and the sky darkest under Red,
  the brick darker and the sky paler under Ortho; on the Q3 the sky gaps darken through
  Yellow, Orange and Red). The `-PB` renders were deleted straight after; nothing from them
  is in this commit or the notes folder.

**AC9.** `git diff origin/main -- src/` and `git diff origin/main -- tests/leica_colour.rs`
are empty, and against the build's base `ed38328` the build's `tests/` changes are three
added files, nothing modified. `IRRADIANCE_CORPUS_DIR=… just test` (bare) exit 0: 1,246
passed, 0 failed, 1 ignored (the pre-existing SPEC-017 Q2M measurement) across 77 test
binaries, 589 s. SPEC-123's `ac8_no_existing_output_moves` is in that run.

**Provenance row.** `docs/provenance-ledger.md` line 73, directly after the
`tests/support/dng_writer.rs` row, five columns, the code spans back in backticks, and the
text is the spec's draft word for word. It is accurate to the code: the PNG writer uses
only signature, `IHDR` (8-bit, colour type 0), one `IDAT` of zlib header `78 01` and
stored blocks of at most 65535 bytes, Adler-32 and `IEND`; the CRC-32 is the reflected
`edb88320` form; the box mean is our own; no dependency was added; the test's decoder
is separate and round-trips 3 × 2, 1 × 1 and 301 × 250 (75,250 bytes of rows).

**Findings** (no ship-blocker, no punch item):

- **V-1 (process note).** PR 485 merged to `main` before verify, so this PR targets
  `main` and the maintainer's "merge verify into build" step does not apply.
- **V-2 (nit, example; left).** `out_dir_allowed` guards `CARGO_MANIFEST_DIR`, as the spec
  says. Run from a worktree under `.claude/worktrees/`, that is the worktree, so an
  `--out` into the main checkout (its parent) is allowed. Not an AC failure; the default
  `$TMPDIR` path is unaffected. For the ship to take or leave.
- **V-3 (note for the ship).** The build's cost (5.76M, 4.43 USD) is a floor taken before
  its handback commit, PR and CI wait; re-measure at ship, as its notes say.

### Cost self-report

- **Tokens (total):** 5,672,462 (a FLOOR: measured before the verify commit, the PR and the
  CI wait)
- **Estimated USD:** 4.83 per component under `docs/cost-tracking.md` "Pricing"
  (input 70 + cache-creation 145,562 (all 1-hour) + cache-read 5,501,756 + output 25,074; 5 and 25 USD per million, cache reads 0.1x, 1-hour cache writes 2x)
- **Duration (minutes):** 14 (first to last transcript line at measurement)
- **Source of the number:** this session's own transcript
  (`6d69d038-02ca-4d98-8946-7e3d47ef18d7.jsonl`), deduplicated by `message.id`, largest
  `output_tokens` per message, input + cache creation + cache read + output.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none. The PR base is `main` instead of the build branch (V-1).
- **Follow-up work identified:** none beyond V-2 and V-3 for the ship.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the contract. Only the stacking: the build had merged by the time the
   verify started, so the requested base was gone.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Check the build PR's state with `gh` before cutting the verify commit, not after the
   evidence runs, so the branch is placed on `main` from the start.
