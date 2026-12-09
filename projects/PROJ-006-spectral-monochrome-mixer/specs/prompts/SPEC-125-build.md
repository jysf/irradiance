# SPEC-125 — build cycle prompt

You are the **implementer** for SPEC-125 (PROJ-006, STAGE-044), build cycle: Phase 1 of the
irradiance 0.3.0 release, the reversible prep PR. Everything is on `main` once the design PR
is merged. Cut your branch (`release/0.3.0-prep`) from `origin/main` (fetch first). Use
`/usr/bin/git` and `gh` (not `rtk git`, which has served stale branch state in this repo).

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-255-build-irradiance-0-3-0-release-the-spectral-monochrome-mixer.md`.
   It has your context, the environment and the handback you must fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-125-irradiance-0-3-0-release-the-spectral-monochrome-mixer.md`.
   The design probes, the changed-input list, Build work steps 1 to 11 and the Open
   Questions are the contract. If the maintainer has answered an Open Question in the
   spec or the PR thread, follow the answer; otherwise follow the recommended option and
   say so in the handback.
3. The 0.2.7 release spec, `projects/PROJ-005-public-dng-writer-for-the-onyx-darkroom/specs/done/SPEC-095-irradiance-0-2-7-release-the-public-dng-writer.md`,
   as the model for the notes, the internal record and the Pre-Flight.
4. STAGE-044, then `AGENTS.md` and `guidance/toolchain-brief.md`.

Do NOT:
- change `src/`, `tests/`, `examples/`, fuzz targets, any output bit, `DEVELOP_VERSION`
  (`"9"`) or `MONO_MIX_VERSION` (`"1"`); a defect is a handback finding;
- change any `Cargo.toml` line but the version;
- tag, publish, download, or run `cargo publish` (not even `--dry-run`), or
  `just semver-check` (it fetches its baseline); use `just semver-check-offline` and
  `cargo package --offline`;
- commit, fixture, digest or quote a value derived from the -PB files; the local pin file
  stays out of git; the consumer check uses the CC0 M10 and Q2 and the K-3 III only;
- touch PROJ-007 or PROJ-008 files.

Run long jobs (`just test`, the packaged lanes) in the background with one blocking wait
each. `just test` runs bare with `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`.

## Hand back

Fill HANDOFF-255's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md` "Measuring a cycle" (anchor on your scratchpad-dir
UUID), and `estimated_usd` per component per its "Pricing" (5 and 25 USD per million,
cache reads 0.1x, 1-hour cache writes 2x), and its `## Handback` section. Then open a PR
against `main` titled like "release(spec-125): prep irradiance 0.3.0 ...", referencing
HANDOFF-255, SPEC-125, STAGE-044, PROJ-006 and the decisions the handoff lists.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
