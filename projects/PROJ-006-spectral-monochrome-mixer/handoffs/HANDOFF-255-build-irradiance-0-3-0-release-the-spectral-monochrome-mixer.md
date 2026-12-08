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
  id: HANDOFF-255
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-125

project:
  id: PROJ-006
  stage: STAGE-044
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
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 19752673           # REAL combined count — what cost-audit reads
  estimated_usd: 13.45             # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 18
  branch: release/0.3.0-prep
  pr: null
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "FLOOR, measured before the handback commit, the push, the PR and the CI wait. Transcript 0a30dfe9-596e-4f7f-a5df-159fced95850.jsonl (this session's tool-results directory carries that id; scratchpad s/782560313489), 97 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 198 + cache-creation 211,229 (all 1-hour) + cache-read 19,477,454 + output 63,792, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span to the measurement."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-255: irradiance 0.3.0 release: the spectral monochrome mixer

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-125` to a fresh `claude-opus-5-5`
session (acting as implementer) for the **build** cycle: Phase 1 of the 0.3.0 release, the
reversible prep PR. You never tag, publish or download, and you never run `cargo publish`.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-125-irradiance-0-3-0-release-the-spectral-monochrome-mixer.md`.
  Its "Build work" list, steps 1 to 11 in order, is your task list. Its "Design probes"
  are what you re-run on your candidate and compare.
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-044-the-0-3-0-release-the-spectral-monochrome-mixer.md`
  (the maintainer's answers to Open Questions 1 to 5, the success criteria, the licence
  findings and the risks).
- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`.
- **The model to copy:** `./projects/PROJ-005-public-dng-writer-for-the-onyx-darkroom/specs/done/SPEC-095-irradiance-0-2-7-release-the-public-dng-writer.md`
  (0.2.7: the Release Notes shape, the internal record, the packaged-crate check and the
  filled Release Pre-Flight). Also SPEC-083 (0.2.4) and SPEC-090 (0.2.6) under
  `projects/*/specs/done/`.
- **PATCH-008:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/done/` (the local
  pin file, `just pb-guard`, `just semver-check-offline`).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-006` (`docs/decisions/`): the two-phase release and the pre-flight categories.
- `DEC-028`: irradiance publishes to crates.io, honestly scoped.
- `DEC-096`: `DEVELOP_VERSION` `"9"`, STAGE-042's one bump.
- `DEC-100`: the reshaped-tile refusal. `DEC-101`: the mono develop's exact, smaller
  scratch (SPEC-120). `DEC-102`: the threaded develop and `scratch_len_threaded`.
- `DEC-083`, `DEC-084`: the mixer's weights and the developed mix. `DEC-103`: the five
  presets are frozen once published.

### Constraints that apply

- `library-not-application`: no binary ships; `irr` stays behind its dev feature.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `license-policy`: nothing derived from the -PB files is committed, packaged or quoted.

### Prior related work

- PR 345 / HANDOFF-197 / SPEC-095: the 0.2.7 prep.
- PRs 490, 491, 493, 494: PATCH-008, which cleared the tree the package check reads.
- PR 489: the STAGE-044 frame.

### Environment

- `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images` (the corpus and
  the local pin file `irradiance-local-pins.toml`).
- `IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate`
  (local only; never vendored or in CI).
- `just test` bare (it already passes `--all-features`), in the background with one
  blocking wait; nothing heavy beside it.
- `/usr/bin/git`, not `rtk git`, to establish branch and HEAD.
- `wasm32-unknown-unknown` is installed; the cached 0.2.7 is at
  `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/irradiance-0.2.7/`.

## Expected Deliverables

- Branch `release/0.3.0-prep`, cut from an up-to-date `origin/main` after the SPEC-125
  design PR merges, past step 1's PROJ-007 guard. **If any `src/` or `Cargo.toml` commit
  since `v0.2.7` is not PROJ-006's, stop with `[?]` and report; do not re-scope.**
- One PR against `main` carrying only: `Cargo.toml` (the version line), `CHANGELOG.md`
  (the promotion and corrections), README wording, and this project's records (the spec's
  Release Notes, internal record and Pre-Flight; the timeline; this handoff's handback).
- The spec's `## Release Notes` and internal record written, the Pre-Flight filled
  `[now]` / `[cut]` / `N/A`, and every gate in step 11 green.
- The packaged-crate lanes (step 6) and the -PB check on the package (step 7) recorded:
  commands, exit codes, the consumer's CC0 digests, pb-guard counts.
- PR description referencing HANDOFF-255, SPEC-125, STAGE-044, PROJ-006 and the decisions
  above.

## Out of Scope

- Any change to `src/`, `tests/`, `examples/`, fuzz targets or any output bit.
  `DEVELOP_VERSION` stays `"9"`, `MONO_MIX_VERSION` `"1"`. A defect found in prep goes in
  the handback.
- Any `Cargo.toml` line besides the version; the seal batch.
- Tagging, `cargo publish` (dry run included), a GitHub release, any download.
- PROJ-007 and PROJ-008 files; SPEC-122 F-1 to F-3; negative weights.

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

- **Branch / PR:** `release/0.3.0-prep` (the PR is opened from this branch after this commit;
  its link is in the PR thread and the session report)
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes. Steps 1 to 11 done on candidate `27f8347` (the version
  bump; later commits change only the CHANGELOG, README and records). Every step-11 gate
  green. Two items need the maintainer's eye before the tag (findings 1 and 2 below); neither
  blocks Phase 1, and neither touched `src/`.
- **The maintainer's answers to the Open Questions (2026-12-08), all the recommended options,
  recorded in SPEC-125:** (1) the notes name only SPEC-120's `scratch_len` shrink as a break;
  SPEC-111's and SPEC-112's developed-mix lengths are new surface; (2) the -PB prose figures
  in `[Unreleased]` are kept in `[0.3.0]`, and the notes quote none; (3) `cargo publish
  --dry-run` is Phase 2's; the build ran `cargo package --offline`.
- **Step results:**
  1. Cut point: 34 commits since `v0.2.7` touch `src`/`Cargo.toml`, the design's 33 PROJ-006
     commits plus the bump; the PROJ-007 grep is empty; `src/dng/` is `mod.rs` and `write.rs`.
  2. Reconciliation: 7 new `Error` variants (the design's), `ErrorKind` unchanged, `Error` 40
     bytes on 0.2.7 and 0.3.0 with and without `write`; only SPEC-120's two `scratch_len` arms
     change against 0.2.7; two corrections (findings 1 and 3).
  3. `Cargo.toml`: the version line only.
  4. Semver: `just semver-check-offline` exit 0 but vacuous (0 checks); `--release-type
     minor` 202 of 202 pass both ways (finding 2).
  5. CHANGELOG promoted to `[0.3.0] - 2026-12-08` with a lead paragraph and a fresh
     `[Unreleased]`; SPEC-098, 100, 111, 112 entries corrected or annotated.
  6. Package: 22 files, sha1 the candidate; write, no-default, docs and wasm32 lanes green;
     CC0 M10 and Q2 consumer digests recorded, threaded 1 = 4 = single, reproducible; K-3 III
     equal to 0.2.7; no-`write` consumer fails to compile.
  7. Package list equal to 0.2.7's 22 paths; pb-guard 0 findings on the tree (389 files, 84
     values) and on the unpacked package (16 files, 84 values); `leica_geometries()` holds Q2
     and synthetic only.
  8. Release Notes written from the CHANGELOG in 0.2.7's shape; no -PB value quoted.
  9. README: the mixer, developed mix, presets, threaded develop, the colour path's opcodes,
     `"0.3"`, PROJ-006; `cargo test --doc --all-features` 7 passed; `just doc-check` 0
     warnings.
  10. `just test` on `27f8347`: 1,253 passed, 0 failed, 1 ignored; corpus 17/17, local pins
      and dng_validate present.
  11. All gates green; the Pre-Flight filled `[now]` / `[cut]` / `N/A`.

### Cost self-report

- **Tokens (total):** 19,752,673 (a floor: before the handback commit, the PR and the CI wait)
- **Estimated USD:** 13.45
- **Duration (minutes):** 18 (transcript span to the measurement)
- **Source of the number:** harness report: the session transcript, per
  `docs/cost-tracking.md` "Measuring a cycle" (97 message.ids, no subagents)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - Step 4: the recipe's summary is not the evidence the spec meant (finding 2), so the
    build also ran the same offline command with `--release-type minor`; the recipe is
    unchanged.
  - The wasm32 lanes in the unpacked package ran with the rustup toolchain
    (`~/.cargo/bin/cargo`), as `just wasm-check` does; the first `PATH` cargo here is
    Homebrew's, which has no wasm32 std.
- **Findings:**
  1. **A changed input the design and the CHANGELOG missed (corrected in the CHANGELOG
     and the notes, not in `src/`).** 0.2.7's colour develop skipped every optional
     `OpcodeList1` opcode unparsed; since SPEC-098 every colour entry applies the first
     `FixBadPixelsConstant` whatever its flags. So `develop_color_into`,
     `develop_color_f32_into` and their threaded forms change output on a colour file with
     an optional first `FixBadPixelsConstant`, and refuse a malformed optional one that
     0.2.7 developed. No held file has one. Also `check_required_processing` with
     `DevelopPath::Colour` now accepts the two mandatory Leica opcodes. Across 0.2.7 to
     0.3.0 the `DEVELOP_VERSION` move from `"8"` to `"9"` covers the pixel change, but
     the `"9"` paragraph of `DEVELOP_VERSION`'s rustdoc does not name it, though the
     `"6"` precedent bumped for the analogous case (optional `GainMap`s applied). A
     follow-up: one rustdoc sentence in `src/lib.rs` after the tag (doc only; no output
     change).
  2. **`just semver-check-offline` is vacuous after a 0.x minor bump.** cargo-semver-checks
     0.51.0 reads 0.2.7 to 0.3.0 as a major change and runs 0 checks (260 skipped), yet
     prints "no semver update required" and exits 0. The design's gate ("the summary, not
     the header") would pass anything. Follow-up: the recipe should pass
     `--release-type minor` (or take it as a parameter) so a future 0.x minor release runs
     the 202 checks; a red-proof could show a removed item fails it.
  3. **The design's additions list omitted `DevelopPath::MonoMix`** (SPEC-093); the notes
     name it. No other difference in the public-item diff.
- **Follow-up work identified:** findings 1 (the `DEVELOP_VERSION` rustdoc sentence) and 2
  (the semver recipe), both small and for after `v0.3.0` is tagged so the release tree is
  untouched.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The "every input whose result changes" list framed the Leica opcode work as
   affecting only refused files and new entries, which hid that "whatever its flags" also
   reaches an optional opcode an existing entry used to skip. Reading 0.2.7's `applied()`
   table against the new one found it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That the semver tool skips everything on a 0.x minor bump. The design's probe P2 ran
   before the bump, where the tool assumes minor, so it could not see this.

3. **If you did this task again, what would you do differently?**
   — Diff the required-processing `applied()` table and every opcode resolver call site
   between the two versions first, before reading CHANGELOG entries; and check the semver
   tool's "Checked" line, not only its summary.
