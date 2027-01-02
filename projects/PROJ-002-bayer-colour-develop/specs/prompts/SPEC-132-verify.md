# SPEC-132 — verify cycle prompt

You are the **cold reviewer** for SPEC-132 (PROJ-002, STAGE-049): `Sensor` reports DNG
`BaselineExposure` (50730), `BaselineExposureOffset` (51109) and `NoiseProfile` (51041) as the
file writes them, and `Sensor::baseline_exposure_ev()` returns their total in stops. Nothing
applies them. You did not build it. The design merged in PR 554 (`6eab8e45`) and the build in
PR 564 (squash `75ab1848`). Treat the builder's report (35 new tests, M1 to M16 red, every gate
green) as claims to check.

Setup: `/usr/bin/git fetch origin`, then work on `verify/spec-132-exposure-noise-metadata`, cut
from `origin/main`, which must contain `75ab1848` and `6eab8e45`. Mint the verify handoff with
`just new-handoff SPEC-132 verify` from fresh main (HANDOFF-282; 280 is the build, 281 is held
on another branch). Use `/usr/bin/git`, not `rtk git`, for branch and HEAD state, and stage
explicit paths. Commit-message bodies are plain prose with no code tokens.

Read, in order:
1. The spec, then `DEC-110`, then `DEC-012`, `DEC-015`, `DEC-049`, `DEC-078` §7.1 and `DEC-033`.
2. The code on `main`: `src/ifd.rs` (the new constants, `NoiseProfile`, the three `Sensor` fields,
   `baseline_exposure_ev`, `Container::doubles`, `noise_profile_in` and the reads in `sensor()`),
   `src/bin/irr.rs`, `fuzz/fuzz_targets/ifd.rs`, `tests/exposure_noise.rs`,
   `tests/exposure_noise_oracle.rs` and the committed exiftool sample.
3. `AGENTS.md` §15 "During verify" and `guidance/toolchain-brief.md`.
4. HANDOFF-280's handback, last, as a claim to check.

Check:
1. AC1 to AC15 are each met and tested, and every test in `## Failing Tests` exists and passes.
2. No drift from `DEC-110`: `just decisions-audit --changed` over `6eab8e45..75ab1848`; the
   `NoiseProfile` precedence (sensor IFD, then `IFD0`); the `DEC-015` rule (a value recovered
   from `IFD0` is not recorded); exposures from `IFD0` only; `baseline_exposure_ev` as two
   divisions and one add with no `mul_add`; `Container::doubles` type-first, capped, bounds-checked
   and `pub(crate)`.
3. Report only: no develop, tone, mixer or writer path reads the new fields; `DEVELOP_VERSION`,
   `TONE_MAP_VERSION` and the `tests/determinism.rs` pins are unchanged.
4. Adversarial mutation on a scratch copy outside the worktree: at least M4, M7, M10, M12, M14
   and M16, plus one mutant of your own that the spec did not list. Each goes red; revert.
5. The oracle: tier B with `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`
   really shells out to exiftool and compares all 13 manifest DNGs; the red-proof fails for the
   reason it claims.
6. Panic-freedom: `just lint-no-allow` passes and no new `allow` was added; the fuzz `ifd` target
   runs 60 s from the seeds with nothing found.
7. The known spec slips (AC9's `-1.0`, and the stub-colour predictions for AC3, AC6, AC10 and
   AC12's control): judge the test behaviour, and say whether the spec text needs a fix at ship.
   Do not fix the spec here.
8. Gates: `just test` (no extra args, corpus set), `just lint-ci`, `just lint-no-allow`,
   `just doc-check`, `just wasm-check`, `just validate`, `just decisions-index --check`, and
   `just semver-check-offline` against the newest cached baseline (no download).

Rules: change no library code; report defects as PUNCH LIST items. Never read another RAW
engine's source. exiftool and `dng_validate` are local black boxes only.

Output exactly one verdict: APPROVED (at a commit SHA), PUNCH LIST, or REJECTED, with numbered
follow-ups FU-n for anything non-blocking. Fill HANDOFF-282's handback with a real
`tokens_total` from your own transcript (`basis: transcript`), tick the timeline's verify line,
run `just advance-cycle SPEC-132 ship` if approved, then `just handback-sync SPEC-132`. Open a
docs-only verify PR against `main` and do not merge it: jysf merges every PR.
