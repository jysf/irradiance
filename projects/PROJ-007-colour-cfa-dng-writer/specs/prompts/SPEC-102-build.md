# SPEC-102 — build cycle prompt

You are the **implementer** for SPEC-102 (PROJ-007, STAGE-035), build cycle.
Everything is on `main`. The design was refreshed on 2026-12-31 (the spec's "Refreshed"
note). Use `/usr/bin/git` and `gh` (not `rtk git`, which has served
stale branch state in this repo).

Read, in order:
- `projects/PROJ-007-colour-cfa-dng-writer/handoffs/HANDOFF-214-build-cfa-plane-core-the-cfa-options-value-on-writeoptions-none-is.md`:
  your context, the watch-outs and the handback you must fill.
- `projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-102-cfa-plane-core-the-cfa-options-value-on-writeoptions-none-is.md`:
  Design, Implementation Context, Acceptance Criteria, Failing Tests and the rule-clause
  map are the contract.
- `decisions/DEC-090-the-writer-takes-a-borrowed-cfa-pattern-and-colormatrix1-and-keeps-the-cfa-phase-across-a-cut.md`.
- DEC-075 (§1, §3, §5 with its dated amendment line, §9), DEC-073, DEC-040, DEC-078 §7,
  DEC-080 and DEC-099.
- `AGENTS.md` and `guidance/toolchain-brief.md`.

## The change

- `src/dng/write.rs`:
  - add `CfaPattern<'a>` and `CfaPattern::new`;
  - add the fields `cfa`, `color_matrix_1`, `as_shot_neutral` and `black_level_exact` on
    `WriteOptions`, with defaults;
  - add the `SRATIONAL` and `RATIONAL` slice values;
  - add six slots (41 → 47) in tag order;
  - extend `plan` with steps 4, 4a and 4b (DEC-090 item 5);
  - pass `walk_list` an empty list-1 allow-list for an odd-origin CFA cut (item 4);
  - update the module docs: the title line, the CFA tag table, the checks order, "Tags
    not written" (item 7) and "Camera name" (item 8).
- `src/write_types.rs`: the eight new `WriteInputError` reasons and their `Display` arms.
- `src/lib.rs`: `Error::UnsupportedCfaForWriting { repeat_dim, colors }`
  (`ErrorKind::Unsupported`), with its `Display` and kind arms.
- Tests, as the spec's Failing Tests list:
  - `tests/dng_write_cfa.rs` (new);
  - `tests/dng_write_cfa_corpus.rs` (new);
  - `tests/dng_write.rs` and `tests/dng_write_corpus.rs` (the AC1 pins);
  - `tests/dng_write_alloc.rs`;
  - `tests/support/dng_write_oracle.rs` (`Expected` and `check_round_trip` with the CFA
    and colour fields, `cfa_options_from_sensor`);
  - `tests/support/dng_write_fuzz.rs`, `fuzz/fuzz_targets/dng_write.rs` and
    `fuzz/seeds/dng_write/`;
  - `tests/error_kind.rs`.
- `docs/provenance-ledger.md` (one row, class 1) and `CHANGELOG.md` `[Unreleased]`.

Do NOT:
- accept any pattern other than the four 2×2 Bayer phases over `plane_color` `[0, 1, 2]`;
- call crate develop code from the writer's checks;
- rewrite `CFAPattern`, `BayerPhase`, a black level or an opcode list, or inset the crop;
- add any colour tag beyond `ColorMatrix1` and `AsShotNeutral` (SPEC-103);
- change any mono output or the version rule (DEC-099), the reader, the develop or `DEVELOP_VERSION`;
- add a dependency or `unsafe`.

If a pre-registered MD5 or the dng_validate bar fails, report it; do not edit it.
**Never copy `LEICA-M11-PB/leica_m11_01.dng`, `LEICA-Q3-PB/leica_q3_01.dng`,
`LEICA-SL3-PB/leica_sl3_01.dng` (or any `-PB` file), any written re-wrap or any
dng_validate output into the repo, a fixture, a seed or CI, nor any value read from a `-PB`
file (PATCH-008).**

## Order of work

1. Pin the mono outputs (AC1) on `main` in the first commit, before any `src/` edit.
2. Write the Failing Tests and see each fail against `main` (most will not compile;
   record that). Record it in the handback.
3. Implement; make the tests pass.
4. Apply each mutant in the rule-clause map (the order mutants first), record which test
   fails, and revert. HANDOFF-212's handback describes a scripted string-replacement
   harness that worked.
5. Run AC8 to AC10 locally:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`;
   - `IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate`;
   - exiftool and dnglab on PATH.

   Confirm that all ten colour files ran, not skipped (the `-PB` three need
   `irradiance-local-pins.toml` in the corpus folder).
6. Run the gates:
   - `just test` with the corpus set (NEVER `just test --all-features`);
   - `just lint-ci`, `just lint-fuzz`, `just fmt-check`, `just doc-check`,
     `just wasm-check`;
   - `just validate`, `just pb-guard`, `just cost-audit`;
   - `just semver-check-offline 0.3.2 minor` (additions only). A fresh worktree has no
     `Cargo.lock`: copy the main checkout's in first.

## Hand back

Fill HANDOFF-214's `handback:` (a REAL `tokens_total`, measured from your transcript per
`docs/cost-tracking.md`) and its `## Handback` section. Then open a PR against `main`
(SPEC-102 only) from `feat/spec-102-cfa-plane-core`. Reference HANDOFF-214, SPEC-102,
STAGE-035, PROJ-007, DEC-090, DEC-075, DEC-073, DEC-040, DEC-078, DEC-080 and
DEC-099.

The commit-message BODY must be plain prose. A push with code tokens like `#[...]`, `->`
or `--flag` is rejected; reword it, do not retry. End the
commit message and the PR description with the attribution lines your own session gives.

Report back:
- the PR number;
- whether C1, C2 and C3 and the new mono pins matched as registered;
- AC9's result per file and framing;
- which test each mutant failed;
- the true token cost.
