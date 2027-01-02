# SPEC-133 — build cycle prompt

You are the **implementer** for SPEC-133 (PROJ-007, STAGE-035), build cycle. Everything is on
`main`. Use `/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch state in
this repo).

Read, in order:
- `projects/PROJ-007-colour-cfa-dng-writer/handoffs/HANDOFF-281-build-camera-profile-tags-name-copyright-embed-policy-hue-sat-maps.md`:
  your context, the watch-outs and the handback you must fill.
- `projects/PROJ-007-colour-cfa-dng-writer/specs/SPEC-133-camera-profile-tags-name-copyright-embed-policy-hue-sat-maps.md`:
  the contract.
- `decisions/DEC-112-the-writer-takes-the-camera-profile-as-typed-tables-and-checks-what-dng-validate-does-not.md`,
  then DEC-111, DEC-109, DEC-090 item 6 and DEC-081.
- `AGENTS.md` and `guidance/toolchain-brief.md`.

Do NOT:
- put a new error reason anywhere but the end of `WriteInputError`;
- refuse an input DEC-112 item 6 says is written;
- apply a profile, enforce an embed policy, or write any tag of DEC-112 item 8;
- change the reader, the develop, `DEVELOP_VERSION`, the version rule, or any existing pin;
- add a dependency or `unsafe`;
- commit anything read or derived from a `-PB` file, any written re-wrap, or any
  dng_validate output.

If a pre-registered MD5 or the dng_validate bar fails, report it. Do not edit the pin or widen
the bound.

## Order of work

1. Write the Failing Tests and see each fail against `main`.
2. Add the fields and the reasons, then run `just semver-check-offline 0.3.2 minor` straight
   away. A fresh worktree has no `Cargo.lock`: copy the main checkout's in first.
3. Implement, and make the tests pass.
4. Apply each mutant in the rule-clause map, record which test fails, and revert.
5. Run AC7 to AC9 locally, and confirm that all ten files ran and none was skipped:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`;
   - `IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate`;
   - exiftool on PATH.
6. Run the gates: the full test suite with the corpus set (`just test`, never
   `just test --all-features`), `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`,
   `just fmt-check`, `just doc-check`, `just wasm-check`, `just msrv`, `just validate`,
   `just pb-guard`, `just cost-audit`, and the semver gate again.

## Hand back

Fill HANDOFF-281's `handback:` (a REAL `tokens_total`, measured from your transcript per
`docs/cost-tracking.md`) and its `## Handback` section. Then open a PR against `main`
(SPEC-133 only) from `feat/spec-133-camera-profile-tags`. Do not merge it.

The commit-message BODY must be plain prose. A push with code tokens like `#[...]`, `->` or
`--flag` is rejected; reword it, do not retry. End the commit message and the PR description
with the attribution lines your own session gives.

Report back: the PR number; whether F1, F2 and F3 matched; the dng_validate result per file
and framing; which test each mutant failed; the true token
cost.
