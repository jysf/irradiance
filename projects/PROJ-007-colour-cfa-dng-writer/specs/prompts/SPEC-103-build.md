# SPEC-103 — build cycle prompt

You are the **implementer** for SPEC-103 (PROJ-007, STAGE-035), build cycle. Everything is on
`main`. Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch state in
this repo).

Read, in order:
- `projects/PROJ-007-colour-cfa-dng-writer/handoffs/HANDOFF-274-build-colour-tags-as-typed-options-colormatrix1-2-calibrationillum.md`:
  your context, the watch-outs and the handback you must fill.
- `projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-103-colour-tags-as-typed-options-colormatrix1-2-calibrationillum.md`:
  the contract.
- `decisions/DEC-109-the-writer-takes-the-full-dual-illuminant-colour-set-checks-shape-only-and-writes-no-raw-digest.md`,
  then DEC-090, DEC-078 §7 and DEC-076.
- `AGENTS.md` and `guidance/toolchain-brief.md`.

Do NOT:
- add an error reason unless a check cannot be expressed without one (then put it last);
- check illuminant pairs, matrix inverses or the D50 rule;
- write `AsShotWhiteXY` or any raw digest;
- change the reader, the develop, `DEVELOP_VERSION`, the version rule, or any existing pin;
- add a dependency or `unsafe`;
- commit anything read or derived from a `-PB` file, any written re-wrap, or any
  dng_validate output.

If a pre-registered MD5, the develop comparison or the dng_validate bar fails, report it. Do
not edit the pin or widen the bound.

## Order of work

1. Write the Failing Tests and see each fail against `main`.
2. Add the fields, then run `just semver-check-offline 0.3.2 minor` straight away. A fresh
   worktree has no `Cargo.lock`: copy the main checkout's in first.
3. Implement, and make the tests pass.
4. Apply each mutant in the rule-clause map, record which test fails, and revert.
5. Run AC7 to AC9 locally, and confirm that all ten files ran and none was skipped:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`;
   - `IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate`;
   - exiftool and dnglab on PATH.
6. Run the gates: the full test suite with the corpus set (`just test`, never
   `just test --all-features`), `just lint-ci`, `just lint-fuzz`, `just fmt-check`,
   `just doc-check`, `just wasm-check`, `just validate`, `just pb-guard`,
   `just cost-audit`, and the semver gate again.

## Hand back

Fill HANDOFF-274's `handback:` (a REAL `tokens_total`, measured from your transcript per
`docs/cost-tracking.md`) and its `## Handback` section. Then open a PR against `main`
(SPEC-103 only) from `feat/spec-103-colour-tags`. Do not merge it.

The commit-message BODY must be plain prose. A push with code tokens like `#[...]`, `->` or
`--flag` is rejected; reword it, do not retry. End the commit message and the PR description
with the attribution lines your own session gives.

Report back: the PR number; whether D1, D2 and D3 matched; the develop result and the
dng_validate result per file and framing; which test each mutant failed; the true token
cost.
