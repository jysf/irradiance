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
  id: HANDOFF-250
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4391576            # REAL combined count — what cost-audit reads
  estimated_usd: 3.51              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 25
  branch: feat/spec-123-filter-presets
  pr: null                         # set in the PR description; the PR is opened after this commit
  completed_at: 2026-12-07         # YYYY-MM-DD
  notes: "FLOOR, measured before the handback commit. Transcript 7a079208-90ea-4235-873b-c093f3ff840c.jsonl, 30 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents: input 62 + cache-creation 108398 (all 1-hour) + cache-read 4271473 + output 11643, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span to that point. Re-sum at the ship."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-250: five filter presets as frozen named weight sets

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-123` to `claude-opus-5` (acting as
implementer) for the **build** cycle: STAGE-043's first spec. Publish
`irradiance::color::FilterPreset` (Yellow, Green, Orange, Red, Ortho), five frozen
linear-sRGB weight sets derived by `DEC-103`'s rule from the BT.709 luminance row, with
`weights()`, `name()` and `ALL`; a provenance-ledger row and a CHANGELOG entry that call
them approximations. No mixer change and no output change.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-043-filter-presets-as-named-weight-sets.md`
  (the maintainer's answers to Open Questions 1 to 4, the licence rule, the freeze)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-123-five-filter-presets-as-frozen-named-weight-sets.md`
  (the table, the ACs, the failing tests, the rule-clause map, the drafted ledger row and
  CHANGELOG entry are the contract)
- **Decision:** `./decisions/DEC-103-filter-presets-are-frozen-weight-sets-from-bt709-luminance-times-an-ideal-filter-s-passed-band.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe**, outside the repo, in
  `/Users/jyashinsky/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`:
  - **`spec-123-failing-tests.patch`**: apply it first (`git apply`) on `main` (5550c97
    or later); it adds `tests/filter_presets.rs`, rustfmt- and clippy-clean with the
    prototype.
  - `spec-123-design-prototype.diff.txt`: the enum, its rustdoc and the table in
    `src/color.rs`, lint-clean (`lint-ci`, `fmt --check`, `lint-no-allow`, `doc-check`
    exit 0). It may be applied as it stands; check it against the spec.
  - `spec-123-design-red-on-main.txt`: the red on `main` (`E0432`).
  - `spec-123-design-mutants.txt`: M1 to M6 in a scratch worktree, each red.

### Decisions that apply

- `DEC-103` (proposed by this spec's design): the source, the rule, the table, the freeze,
  the ordering, the API and the licence rule. Accepted at this spec's ship.
- `DEC-083` item 1: the weight check the presets must pass (`mix_weights`,
  `src/color.rs:1163`). Unchanged.
- `DEC-079`: weights live on linear sRGB, one set for every body. `DEC-084`: the developed
  mix takes the same weights. `DEC-018`: full scale.

### Constraints that apply

- `test-before-implementation`: apply the patch, record the red, then build.
- `oracle-must-be-shown-red`: AC7 is in-process; also show M1 to M6 red in a scratch
  worktree (never in this tree's `src/`), naming the failing tests.
- `no-panics-on-untrusted-input`: the new items take no input; nothing to index.
- `no-new-top-level-deps-without-decision`: none needed.

### Prior related work

- SPEC-092 (the mixer, `DEC-083`) and SPEC-093 (the developed mix, `DEC-084`):
  `tests/mono_mix.rs` and `tests/support/developed_mix.rs` are the shapes the new test
  reuses.
- PR 479: STAGE-043's framing, with the source and API options the maintainer chose from.

### The design's probe, in brief

Apple M4 Pro, `main` 5550c97.

- Red on `main`: `tests/filter_presets.rs` does not compile (`E0432`).
- Green on the prototype: 10 passed (8 new, 2 from the support module), the rustdoc
  example passes, and the four lints exit 0.
- The patch fixture's camera matrix is the identity to 1.8e-6, so every preset's patch
  centres sit within one code of the exact rational value on both mixer paths.
- Mutants M1 to M6 each turn four to six tests red.
- Moving the red band's lower edge cannot change the table (no window ends inside it);
  the red-proof perturbs the green band's edge instead.

### Watch-outs

- **The table is the contract.** If a pin or the rule test disagrees, report it; never
  re-pin, never tune. Do not open a Photography Blog (`-PB`) file for this spec.
- **`ALL` is a slice** (`&'static [FilterPreset]`), not an array, so a sixth preset is not
  a type change. Keep `#[non_exhaustive]`.
- **`just semver-check`** (AC8) may fetch the published crate. If it needs a download, ask
  the maintainer before running it and record the answer.
- **Ledger row and CHANGELOG** are drafted in the spec's Outputs without backticks; put
  the code spans back in backticks and keep the word "approximation".
- **Commit-message bodies are plain prose** (no backticks, arrows, flags, attributes); the
  push ruleset rejects code tokens. Reword, do not retry.

## Expected Deliverables

- The failing-tests patch applied and passing unedited; `FilterPreset` in `src/color.rs`
  with the rustdoc the spec's Outputs describe and one sentence in the module doc; the
  ledger row; the CHANGELOG "Added" entry.
- The handback with AC1 to AC9's evidence: the red, the green run, each mutant's failing
  tests, the `just test` summary, the semver-check output (or the maintainer's answer on
  the fetch), the lint results.
- A PR against `main` from `feat/spec-123-filter-presets`, its description per AGENTS.md
  §13: this handoff, SPEC-123, STAGE-043, PROJ-006, `DEC-103`, `DEC-083`, `DEC-079`;
  provenance class 1 (the ledger row); oracle: the rule recomputed and the analytic
  patches, shown red in-process and by M1 to M6.

## Out of Scope

- Any change to the mixer, its check, row or fade, an existing signature, an output bit,
  `MONO_MIX_VERSION` or `DEVELOP_VERSION`.
- Judging on Leica files, any tier-B test, an example program, an `irr` subcommand.
- `FromStr`, serde or `Display` for the presets.
- Any download; the CIE route; manufacturer curves.
- `tests/leica_colour.rs` and its `-PB` digests; PROJ-007 and PROJ-008 files.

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

- **Branch / PR:** `feat/spec-123-filter-presets`, cut from `origin/main` a5fc674; the PR
  against `main` is named in its own description and the final report.
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes.
  - **Red on the branch** (the patch applied to a5fc674, before the change):
    `tests/filter_presets.rs` does not compile, `E0432` unresolved import
    `irradiance::color::FilterPreset` (`tests/filter_presets.rs:33:66`).
  - **Green:** `cargo test --all-features --test filter_presets` 10 passed (AC1 to AC8 and
    the two support-module tests); the rustdoc example on `FilterPreset` passes. The patch is
    applied unedited; the prototype diff is applied as it stood, plus one module-doc
    sentence.
  - **AC7 mutants, scratch worktree** (detached at the build commit, removed afterwards;
    this tree's `src/` and `tests/` never mutated), honest control 10 passed:
    M1 Red's red numerator +1: ac1, ac2, ac3, ac5, ac6, ac7 red (6).
    M2 Ortho as 0/1788/722 over 2510: ac1, ac2, ac3, ac7 red (4).
    M3 Yellow's name spelt Orange: ac1, ac3, ac4, ac7 red (4).
    M4 `ALL` with Red before Orange: ac1, ac3, ac5, ac6, ac7 red (5).
    M5 Green as luminance 2126/7152/722 over 10000: ac1, ac2, ac3, ac4, ac5, ac6, ac7
    red (7; the design's 6 used the lowest form, so ac2's form check did not fire there).
    M6 Orange's and Red's weights exchanged: ac1, ac3, ac4, ac5, ac6, ac7 red (6).
  - **AC8:** `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`
    exit 0, 1235 passed, 0 failed, 1 ignored (pre-existing). `MONO_MIX_VERSION` "1" and
    `DEVELOP_VERSION` "9" unchanged; no existing test edited; no pinned digest changed.
    `just semver-check`: run fully offline, no download. The recipe's crates.io baseline was
    replaced by the identical published 0.2.7 source already in the local cargo registry
    cache (`cargo semver-checks` with `--baseline-root` on that directory and
    `CARGO_NET_OFFLINE=true`); 0.2.7 is the latest tag. Result: 202 checks, 202 pass,
    58 skip, "no semver update required".
  - **Gates:** `just lint-ci`, `fmt-check`, `doc-check`, `lint-no-allow`, `wasm-check`,
    `validate`, `cost-audit`, `decisions-audit` each exit 0.
  - **AC9:** the ledger row (after the mixer's) and the CHANGELOG `[Unreleased]` "Added"
    entry as drafted, code spans in backticks, "approximation" kept in both.

### Cost self-report

- **Tokens (total):** 4,391,576 (FLOOR, before the handback commit)
- **Estimated USD:** 3.51
- **Duration (minutes):** 25
- **Source of the number:** harness transcript, deduplicated per `docs/cost-tracking.md`

### Drift and new artifacts

- **New decisions emitted:**
  - none (`DEC-103` untouched; accepted at ship)
- **Deviations from spec:**
  - AC8's semver check ran against the cached published 0.2.7 source by path rather than
    letting the recipe resolve the crates.io baseline, so nothing was fetched. Same crate,
    same version.
  - M5 was written in a non-lowest form and turned seven tests red, not six.
- **Follow-up work identified:**
  - none

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. Where `just semver-check` lives (`app.just`) and whether it would
   fetch took a moment to find.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the published crate is usually already in `~/.cargo/registry/src`, so the
   semver check can run offline with `--baseline-root`; worth naming in the recipe's
   comment.

3. **If you did this task again, what would you do differently?**
   — Start `just test` with the harness's background mode from the first call instead of a
   shell `&`, so one wait covers it.
