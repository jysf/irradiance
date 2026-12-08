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
  id: HANDOFF-252
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model)
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 8670116            # REAL combined count — what cost-audit reads
  estimated_usd: 6.20              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 54
  branch: feat/spec-124-build-judge-filter-presets
  pr: 485
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "FLOOR, measured before the handback commit, PR and CI wait. Transcript 94b04346-69ba-4507-8ae1-6948183096d4.jsonl, 39 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 78 + cache-creation 115,435 (all 1-hour) + cache-read 5,630,898 + output 18,539, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Re-sum at the ship. RE-SUMMED AT THE SHIP over the whole transcript (55 unique message.ids, no subagents): input 110 + cache-creation 128,152 (all 1-hour) + cache-read 8,515,351 + output 26,503 = 8,670,116, so 6.20 USD; the floor above was 5,764,950 / 4.43."
  synced_at: 2026-12-08
---

# HANDOFF-252: judge the five filter presets on the CC0 colour Leicas

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-124` to `claude-opus-5` (acting as
implementer) for the **build** cycle: STAGE-043's second and last spec. Land the tier-B
judging checks on the CC0 M10 and Q2 and their tier-A support tests (the design's patch),
the local viewer `examples/filter-presets.rs` and its support module, one dev-only ledger
row, and the spec's Judging Record: prose by eye on the CC0 files and on the Photography
Blog Q3 and M11, numbers only for the CC0 files. Nothing in `src/` changes and no weight
is tuned.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-043-filter-presets-as-named-weight-sets.md`
  (Open Question 4's answer, the licence rule, the "Q3 and M11 colour fixtures" note)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-124-judge-the-five-filter-presets-on-the-cc0-colour-leicas.md`
  (the ACs, the pre-registered thresholds, the class derivations, the failing tests, the
  drafted ledger row and the Judging Record's shape are the contract)
- **Decision:** `./decisions/DEC-103-filter-presets-are-frozen-weight-sets-from-bt709-luminance-times-an-ideal-filter-s-passed-band.md`
  (items 3, 4 and 5)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe**, outside the repo, in
  `/Users/jyashinsky/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`:
  - **`spec-124-failing-tests.patch`**: apply it first (`git apply`) on `main` (7047c7c
    or later); it adds `tests/filter_presets_leica.rs` and `tests/preset_sheet.rs`,
    rustfmt- and clippy-clean with the prototype.
  - `spec-124-design-prototype.diff.txt`: `tests/support/preset_sheet.rs` and
    `examples/filter-presets.rs`, lint-clean (`lint-ci`, `fmt --check`). It may be
    applied as it stands; check it against the spec's Outputs.
  - `spec-124-design-red-on-main.txt`: the red on `main` (`tests/preset_sheet.rs` does
    not compile) and the tier-B file green on `main` with its printed figures.
  - `spec-124-design-mutants.txt`: MT1 to MT3 in a scratch worktree, each red.

### Decisions that apply

- `DEC-103`: item 3 (the values `TABLE` copies), item 4 (a value moves only through this
  DEC and SPEC-123's oracle, before 0.3.0), item 5 (the orderings AC4 checks on scenes).
  Accepted; this spec does not amend it.
- `DEC-083` (the fold and the fade), `DEC-084` and `DEC-088` (the developed mix, green's
  set on the Q2): unchanged; AC1 and AC2 check them per preset.
- `DEC-003`: tier-B files are read in place and skipped by name when absent; CI skips them.

### Constraints that apply

- `test-before-implementation`: apply the patch, record the red of `tests/preset_sheet.rs`,
  then build. `tests/filter_presets_leica.rs` is green on `main` by design (it checks
  shipped code); its teeth are AC5 and MT1 to MT3.
- `oracle-must-be-shown-red`: AC5 (in process, on the M10) and AC6's decoder red-proof;
  rerun MT1 to MT3 in a scratch worktree (never in this tree's `src/`), naming the failing
  tests.
- `provenance-recorded-per-algorithm`: the drafted ledger row for
  `tests/support/preset_sheet.rs` (PNG, zlib stored blocks, CRC-32, Adler-32, from the
  specifications).
- `library-not-application`: the viewer is an example, not a product surface; no `irr`
  subcommand, no `just` recipe, no dependency.

### Prior related work

- SPEC-123 (PR 483): `FilterPreset` and its synthetic oracle, `tests/filter_presets.rs`.
- SPEC-097 to SPEC-100: the Leica colour bodies through every entry;
  `tests/leica_colour.rs` holds the tier-B loader and the composition shape this spec
  reuses. Do not edit it.

### The design's probe, in brief

Apple M4 Pro, `main` 7047c7c, corpus profile.

- Tier B green on `main`: 6 passed in 31 s with the corpus set (peak RSS 2.3 GB); 6
  passed, every file skipped by name, with it unset.
- AC2: zero pixels over one code below 0.875 on both files; the region at 0.75 is 89.4 %
  of the M10 and 99.6 % of the Q2.
- AC1: the developed mix equals the composition at every sample, every preset, both files.
- AC4: every class over 130,000 pixels, zero pixels out of order, means strictly ordered.
- Mutants MT1 to MT3 each turn two or three tier-B tests red.
- The viewer rendered both CC0 files outside the repo and refused an `--out` inside it
  (exit 2, nothing created).

### Watch-outs

- **Licence rule, absolute.** Only the M10 and Q2 feed a committed test. The Q3-PB and
  M11-PB are rendered with the viewer into a directory **outside** the repository, looked
  at, written up as prose with **no number derived from their pixels**, and the renders
  deleted afterwards. Never put a `-PB` path in a test, never copy a render or a figure
  from one into the repo.
- **Never tune.** If a look seems wrong, write a `J-N` finding in the Judging Record. Do
  not edit `src/color.rs`, `TABLE` or a threshold. A test that disagrees with the spec is
  reported, not adjusted.
- **Judge the CC0 files first**, from `ac4`'s printed class figures and the viewer's
  sheets, so the `-PB` viewing only confirms or questions a look.
- **Memory.** The tier-B binary holds both files' planes (about 2.3 GB peak). Run
  `just test` alone, not beside another heavy job.
- **`examples/filter-presets.rs` resolves `--out` before creating it** (the prototype's
  first version created the directory and then refused it; the diff in the notes folder is
  the fixed one).
- **The Read tool shows PNGs.** Downscale with `--max-side`, or `sips -Z 1400`, before
  viewing a sheet; do the `-PB` resizing outside the repository too.
- **Commit-message bodies are plain prose** (no backticks, arrows, flags, attributes); the
  push ruleset rejects code tokens. Reword, do not retry.

## Expected Deliverables

- The failing-tests patch applied and passing unedited; `tests/support/preset_sheet.rs`
  and `examples/filter-presets.rs` per the spec's Outputs; the ledger row.
- The spec's `## Judging Record` filled per AC8 (the four files, the attestation, the
  findings or "none").
- The handback with AC0 to AC9's evidence: the red, the green runs (tier A, and tier B
  with the corpus set and unset), each mutant's failing tests, AC7's commands and exit
  codes and a clean `git status`, the `just test` summary, `git diff origin/main -- src/`
  empty, the lint results.
- A PR against `main` from `feat/spec-124-judge-filter-presets`, its description per
  AGENTS.md §13: this handoff, SPEC-124, STAGE-043, PROJ-006, `DEC-103`, `DEC-083`,
  `DEC-088`, `DEC-003`; provenance: the one dev-only class-1 row; oracle: the tier-B
  relationship checks, shown red in process and by MT1 to MT3, and the PNG decoder's
  red-proof.

## Out of Scope

- Any change in `src/`, to an output bit, `MONO_MIX_VERSION` or `DEVELOP_VERSION`.
- Changing or tuning a preset; amending `DEC-103`.
- Any committed artefact from a `-PB` file; any image in the repository.
- An `irr` subcommand, a `just` recipe, a dependency, a CHANGELOG entry.
- Any download; the release; `tests/leica_colour.rs` and its `-PB` digests; PROJ-007 and
  PROJ-008 files.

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

### Execution notes

- **Branch / PR:** `feat/spec-124-build-judge-filter-presets` (PR 485, cut from `origin/main`
  ed38328; the design had already used `feat/spec-124-judge-filter-presets`).
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes.
  - **Red:** with the patch applied and no support module, `tests/preset_sheet.rs` does
    not compile (`couldn't find file tests/support/preset_sheet.rs`).
  - **AC0 to AC5:** `tests/filter_presets_leica.rs` 6 passed in 36 s with the corpus set
    (peak RSS 2.29 GB, `/usr/bin/time -l`); 6 passed with it unset (`ac1: 0/2 CC0
    file(s) present`). AC2's region: 0.894 of the M10, 0.996 of the Q2. AC4's printed
    class sizes and means equal the design's probe to the code (quoted in the Judging
    Record).
  - **AC6:** `tests/preset_sheet.rs` 5 passed, the decoder red-proof included.
  - **MT1 to MT3** (scratch worktree at `origin/main` ed38328, its own target directory,
    removed afterwards; this tree's `src/` untouched): MT1 red in `ac2`, `ac5` (4 passed,
    2 failed); MT2 red in `ac2`, `ac4`, `ac5`; MT3 red in `ac2`, `ac4`, `ac5`; unmutated
    control 6 passed. Same failing lines as the design's run. Log in the notes folder,
    `spec-124-build-mutants.txt`.
  - **AC7:** `cargo build --release --all-features --example filter-presets`, then
    `target/release/examples/filter-presets --out <scratchpad>/views/cc0
    LEICA-M10/f5381888.dng LEICA-Q2/L1000750.DNG` exit 0, 14 PNGs (seven per file);
    `--out ./target/spec124-refuse/x LEICA-M10/f5381888.dng` exit 2 ("refusing ...
    inside the repository"), and `target/spec124-refuse` does not exist before or after;
    `git status --short` afterwards lists only the five source files, no image.
  - **AC8:** the Judging Record is filled; findings none.
  - **AC9:** `git diff origin/main -- src/` is empty; no existing test edited;
    `IRRADIANCE_CORPUS_DIR=... just test` exit 0, 1246 passed, 0 failed, 1 ignored;
    `just lint-ci`, `fmt-check`, `doc-check`, `lint-no-allow`, `validate`, `cost-audit`,
    `decisions-audit` all exit 0. The ledger row is added as drafted.
- **For `verify`:** n/a (build).

### Cost self-report

- **Tokens (total):** 5,764,950 (floor: measured before the handback commit, PR and CI
  wait)
- **Estimated USD:** 4.43 (input 78, cache-creation 115,435 at the 1-hour rate,
  cache-read 5,630,898, output 18,539; claude-opus-5-5 at 5 and 25 USD per million)
- **Duration (minutes):** 23
- **Source of the number:** the session transcript, deduplicated by `message.id`
  (`docs/cost-tracking.md` "Measuring a cycle")

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - Branch name `feat/spec-124-build-judge-filter-presets` instead of the prompt's
    `feat/spec-124-judge-filter-presets`, which the design PR had already used.
  - None in content: the patch and prototype are applied unedited.
- **Follow-up work identified:** none from judging (Findings: none). The Q2's Red sky is
  milder than a film red filter's, which is `DEC-103` item 5's recorded cost of
  non-negative weights; the maintainer may want to confirm at verify or ship that this is
  acceptable for 0.3.0.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only the branch name, already taken by the design.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Anchor text edits on whole lines: the spec quotes its own `## Judging Record`
   heading inside AC8, and a substring match first replaced the wrong span (caught by
   the diff stat and redone before commit).
