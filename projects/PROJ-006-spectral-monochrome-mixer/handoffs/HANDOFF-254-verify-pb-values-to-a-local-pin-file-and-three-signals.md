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
  id: HANDOFF-254
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5         # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-008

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 8705991               # REAL combined count — what cost-audit reads
  estimated_usd: 6.29              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 50
  branch: claude/patch-008-verify-fbe6a9
  pr: 491
  completed_at: 2026-12-08               # YYYY-MM-DD
  notes: "Verify of PATCH-008 in a side session. FLOOR measured before the commit and CI wait from transcript aefddece-2054-417f-878c-b32000948d00.jsonl (57 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 114 + cache-creation 125,129 (all 1-hour) + cache-read 8,550,075 + output 30,673, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Punch list: three -PB-derived figures left in test comments and two pb-guard blind spots; the package is clean."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-254: the -PB values move to a local pin file, and three tooling signals

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-008` to `claude-opus-5-5`
(acting as `verifier`) for the **`verify`** cycle. You did not write this patch.
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/PATCH-008-pb-values-to-a-local-pin-file-and-three-signals.md`
  (Problem, Fix, the audit, Failing Tests and the red/green evidence per item).
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-044-the-0-3-0-release-the-spectral-monochrome-mixer.md`,
  its Licence and Provenance Findings and the maintainer's answers to Open Questions 1
  (c) and 5 (a). They set the scope: every -PB-derived value out of `src/` and `tests/`,
  prose measurements stay, no history rewrite.
- **Signals:** `semver-check-recipe-does-not-name-the-offline-baseline`,
  `no-fuzz-seed-reaches-the-mix-ca-arm`, `cost-audit-misreports-a-quoted-session-count`
  in `guidance/signals.yaml`.
- **Patch lane:** AGENTS.md "The patch lane" and the handoff/handback contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `decisions/DEC-003` — the corpus lives outside the repo; the patch lane: no pixel change.
- `decisions/DEC-009` — a gate's red-proof runs a control green, then a mutation red.
- `decisions/DEC-010` — `toml` is a dev-only dependency; the pin-file reader uses it.
- `decisions/DEC-013` — the delegated-cost handback contract.

### Constraints that apply

- `oracle-must-be-shown-red` — the new gate (`pb-guard`) and each signal fix ship with a
  red before and a control.
- `no-panics-on-untrusted-input` — the new seeds take the develop and demosaic fuzz
  smokes into `mix_strips_shifted`.
- `cost-captured-per-cycle` — cost-audit's message.

## What it does

1. **The -PB values leave the tree.** The M11, Q3 and SL3 manifest entries (sha256, size,
   dnglab checksum, preview pins) and every tier-B pin on those files (the `leica_colour.rs`
   digests, warp sets, Bayer phases, scratch literals and the SL3's bad-column counts; the
   `develop_scratch.rs` lengths) move to `irradiance-local-pins.toml` in the corpus root.
   `tests/support/corpus.rs` merges its `[[file]]` entries and serves its
   `[pins."<path>".<section>]` tables; each test that names a -PB file skips it by name
   without the file. `src/warp.rs`'s test helper and one test there take the CC0 Q2's set
   and a synthetic set; `tests/perf_bench.rs`'s Q3-measured figures become synthetic.
   `scripts/local-pins.py` recreates the pin file from history at `80bc39f`.
2. **A guard.** `scripts/pb-guard.py` (`just pb-guard`, CI `cost-data`): a -PB path beside a
   pin-shaped literal (always), and any value of the local pin file in scope (where it is
   present); `scripts/pb-guard-red-proof.sh`.
3. **Signals.** `just semver-check-offline [baseline]`; three synthetic CA seeds; the
   cost-audit message shows a non-numeric total as written.

## What to attack

1. **The audit.** Grep the tree yourself for every -PB-derived value: the pin file's values
   (`just pb-guard` with `IRRADIANCE_CORPUS_DIR` set), and things the pin file does not hold
   (a dimension, a count, a measured time or memory figure beside a Q3, SL3 or M11 name; a
   value reached through an alias). Do you agree with each "left, with reasons" in the patch?
2. **The moved checks still run.** With the corpus and the pin file, every moved assertion
   runs and passes (look for the "3/3 present" lines with `--nocapture`); without the pin
   file each skips by name; without the corpus every tier-B test skips. Does any test now
   pass vacuously with the pin file present (a pin read but not compared)?
3. **The pins are the registered ones.** Re-extract them from `80bc39f` yourself, or diff the
   recreated file's values against `git show 80bc39f:tests/leica_colour.rs` and the old
   manifest entries. A pin re-measured from today's code would hide a regression.
4. **The pin file never enters git.** `.gitignore`, the generator's refusal of an unignored
   path inside the work tree, and the corpus root being outside the repository.
5. **pb-guard.** Red on main's tree (both checks), green on the branch, and its blind spots:
   is check 1's window and literal shape too loose (false positives) or too tight?
6. **No output change.** `DEVELOP_VERSION` and `MONO_MIX_VERSION` untouched; the only `src/`
   change is in `src/warp.rs`'s `#[cfg(test)]` module.
7. **Signals.** `just semver-check-offline` runs offline against the cached 0.2.7 with both
   feature sets, and refuses a version not in the cache. The CA seeds: a panic planted at the
   top of `mix_strips_shifted` in a scratch copy survives main's seeds and is found by the
   branch's, for both CI fuzz commands; the unplanted tree runs 60 s clean. cost-audit's
   quoted-count message, and the red-proof's new case red on main's `_lib.sh`.

## Out of Scope

- The 0.3.0 release spec, the CHANGELOG and archiving (the ship cycle's job). Merging.
- Prose measurements in rustdoc, the CHANGELOG, specs and docs (the maintainer keeps them).
- SPEC-122 F-1 to F-3, anything under PROJ-007 or PROJ-008.

## Return Criteria — how to hand back

1. Gates you ran, pasted: at least `just validate`, `just cost-audit`,
   `just cost-audit-red-proof`, `just pb-guard`, `just pb-guard-red-proof`, `just gate-audit`,
   `just lint-ci`, `just fmt-check`, and `just test` (bare; it already has all features)
   three ways: with `IRRADIANCE_CORPUS_DIR` set and the pin file present, with it set and
   `IRRADIANCE_LOCAL_PINS` pointing at a missing file, and with it unset.
2. Red before reproduced and green on the branch head.
3. Mutate only in disposable copies; use `/usr/bin/git` for anything you report. Never copy,
   commit or quote a value from the pin file in the repository or the PR.
4. Fill the `handback:` front-matter with a real `tokens_total` measured from your
   transcript (each `message.id` once), priced per `docs/cost-tracking.md` "Pricing", and
   correct `handoff.to_agent` to the model that ran. `notes:` on one physical line.
5. Verdict: ✅ APPROVED (with SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/patch-008-verify-fbe6a9`, PR 491 (https://github.com/jysf/irradiance/pull/491), based on `patch/patch-008-pb-values-to-local-pins` (PR 490 open).
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** No. The package is clean, the library is unchanged, the moved
  checks run and fail when their pins are mutated, and every gate is green, but three groups of
  -PB-derived figures are still in test comments (V-1, V-2), and pb-guard has two blind spots
  that let them through (V-3).
- **For `verify`:** ⚠ PUNCH LIST, at `6dbf68a`.

**Gates on `6dbf68a`, all exit 0:** `just validate`, `cost-audit`, `cost-audit-red-proof`,
`gate-audit`, `pb-guard` (with the corpus: 389 files, check 1 0 findings, check 2 84 pin values
0 findings), `pb-guard-red-proof`, `fmt-check`, `lint-ci`, `doc-check`,
`semver-check-offline` (default and all features: no semver update required). CI on PR 490:
every check green.

**`just test`, bare, three ways:**
- corpus set, pin file present: 17/17 present, local-pins present; 1,253 passed, 0 failed, 1 ignored.
  With `--nocapture`: AC7 colour 2/2, opcode CA 3/3, opcode develop 3/3, scratch literals 4 of 4.
- corpus set, pin file moved aside (restored after, byte-identical): 14/14 present, local-pins SKIP;
  1,253 passed, 0 failed, 1 ignored; the same tests read 1/1 and 1 of 4, the SL3 bad-column test
  skips by name.
- `IRRADIANCE_CORPUS_DIR` unset: every corpus file SKIP; 1,253 passed, 0 failed, 1 ignored.

**No vacuous pass.** A scratch copy of the pin file with one value changed in each of the 11 pin
tables (via `IRRADIANCE_LOCAL_PINS`) fails all six consumers: the three AC7 tests, AC8, the
develop-scratch test and the scratch-literals test. A second copy with one SL3 warp coefficient and
the M11 `bytes` changed fails the CA test and `corpus_files_match_their_pinned_sha256`.

**The pins are the registered ones.** `just local-pins --out <scratch>` with
`IRRADIANCE_CORPUS_DIR` at an empty directory writes a file byte-identical to the local one
(no -PB file read; the script imports no network module and reads only `git show 80bc39f:`).
All 49 numeric and digest values of its pin tables occur in `80bc39f`'s `tests/leica_colour.rs`,
`tests/develop_scratch.rs` or manifest. `.gitignore` names the file, and an `--out` inside the
work tree is refused ("not ignored by git: refusing").

**The library.** `git diff 80bc39f HEAD -- src/` touches only `src/warp.rs`, every hunk inside
`mod tests` (from line 1335). `DEVELOP_VERSION` is "9" and `MONO_MIX_VERSION` "1", unchanged.

**The package.** `cargo package --list --offline`: 22 entries, `src/**/*.rs` and metadata only.
A copy of exactly those files: pb-guard (with the pin file) 0 and 0; my own sweep of every pin
value (including the `[[file]]` notes' figures) and every literal the patch removed found only
16383, the coincidental `src/tone_table.rs` entries (the table was added on 2026-10-27, before any
-PB file entered the corpus) and the width 9536 in `src/color.rs` (judged below).

**pb-guard.** Red on `80bc39f` with the regenerated pin file: check 1, 29 findings; check 2, 126
(both as the patch says); check 1 alone also fails (rc 1). On a scratch copy of the branch: a pin
coefficient planted in `src/lib.rs` is caught by check 2; a -PB path beside a planted hex is caught
by check 1. CI `cost-data` runs both `pb-guard.py` and `pb-guard-red-proof.sh`.

**Signals.**
- `semver-check-offline 9.9.9` exits 1 naming the directory it looked for.
- Fuzz, scratch copies only, the CI command with an emptied corpus, a panic planted as the first
  statement of `mix_strips_shifted`: branch seeds, `develop` rc 1 and `demosaic` rc 1 at the plant;
  `80bc39f`'s seeds, rc 0 (929,623 and 1,651,099 runs in 61 s); the unplanted branch, rc 0 for 61 s
  on both. `cargo run --example fuzz-seeds` in a clean copy rewrites every seed byte-identically,
  and the CA sets are round synthetic numbers.
- cost-audit: the red-proof is green; with `80bc39f`'s `_lib.sh` its new case fails ("0 sessions").
- The patch's cost entry adds up: 272 + 423,610 + 31,545,753 + 121,913 = 32,091,548; 23.06 USD at
  the Pricing rule with 1-hour writes.

**The "left in place" items.**
- 512 and 16383: acceptable. The CC0 Q2 (`LEICA-Q2/L1000750.DNG`) has BlackLevel 512 and WhiteLevel
  16383 in the committed manifest, and 16383 is the 14-bit maximum.
- 9536 in `src/color.rs`'s `the_mix_column_table_is_the_column` (packaged): acceptable. It is a bare
  sensor width that the three -PB bodies share, a camera fact rather than a value measured from a
  file, and the test needs only a wide width. A later patch could use the synthetic geometry's
  width instead, if the maintainer wants nothing -PB-shaped in the package.
- The perf-bench body list, `examples/perf-bench.rs` and the other path-only files: names only.

### Punch list

- **V-1.** `tests/leica_colour.rs` lines 911 to 915 (AC8's doc comment) still state the SL3's
  bad-photosite counts, its bad and changed column ranges and its crop's last column: the values the
  patch moved to the pin file's `bad_columns` table. Lines 1033 to 1035 state the Q3's and SL3's
  pre-SPEC-112 scratch length and `C`. `tests/colour_sdk_stage3.rs` line 21 states the SL3 bad-column
  range. These are rustdoc in `tests/`, not packaged, but they restate the moved pins next to the
  test that reads them. Fix: say "the pin file's counts" and drop the figures. The maintainer may
  instead judge them prose under Q1 (c).
- **V-2.** `tests/support/perf_bench.rs` lines 84 and 91 (comments in `parse_time_output`) still carry
  the Q3-measured peak RSS figures that the patch replaced with synthetic ones in
  `tests/perf_bench.rs`. Not packaged. Fix: use the synthetic figures.
- **V-3.** pb-guard's check 2 does not match a comma-grouped integer (the prose form V-1 uses) or an
  exact pin float written in exponent notation (planted in a scratch copy: missed). Fix: strip commas
  between digit groups and compare floats by value; add both to the red-proof.

### Cost self-report

- **Tokens (total):** 8,705,991 (a FLOOR, measured before the commit and the CI wait)
- **Estimated USD:** 6.29
- **Duration (minutes):** 50
- **Source of the number:** harness transcript `aefddece-2054-417f-878c-b32000948d00.jsonl`, each
  `message.id` once with its largest `output_tokens`, no subagents.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The patch file said the CA seed's warp is in `OpcodeList1`; the seed puts it in `OpcodeList3`
    (`colour_seed`'s `opcode_lists: [None, None, list3]`). Corrected in the patch file.
- **Follow-up work identified:**
  - V-1 to V-3 above, for the patch to fix before ship.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Whether rustdoc inside `tests/` counts as prose under Q1 (c); I listed it as a punch item and left the call to the maintainer.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the comma- and notation-aware value sweep first; it found what the guard could not.
