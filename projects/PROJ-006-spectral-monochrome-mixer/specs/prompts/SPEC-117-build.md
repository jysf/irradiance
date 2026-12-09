# SPEC-117 — build cycle prompt

You are the **implementer** for SPEC-117 (PROJ-006, STAGE-042), build cycle. Everything
is on `main` once the design PR is merged. Fetch, then cut your branch
`fix/spec-117-category-16-pre-dng-1-1` from `origin/main`. Use `/usr/bin/git` and `gh`,
never `rtk git`, which has served stale branch state in this repo.

Before you start, check that the maintainer has answered the spec's open questions
(Q1 to Q4). The spec's "Open questions" section and its timeline record the answers. If
an answer differs from the design's recommendation, follow the answer and say so in the
handback. In particular, if Q1 is answered "refuse", stop and ask the orchestrator for a
revised design: the site map, ACs and mutants assume decoding.

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-235-build-a-pre-1-1-dng-s-category-16-code-decodes-by-its-own-conventi.md`.
   It has your context, the probe's facts, the watch-outs and the handback you must
   fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-117-a-pre-1-1-dng-s-category-16-code-decodes-by-its-own-conventi.md`.
   The fixtures' bytes, the ACs, the Failing Tests, the site map and the mutants are the
   contract.
3. `decisions/DEC-098-a-pre-1-1-dng-s-lossless-jpeg-category-16-code-carries-16-extra-bits-and-a-versionless-stream-follows-t-81.md`,
   then DEC-065, DEC-077 and DEC-096.
4. STAGE-042's finding 3 and Design Notes.
5. `src/ljpeg.rs` (the module docs, `build_lookahead`, `ScanReader`, `extend`,
   `decode_into` to `open_scan`, the SPEC-070 tests), `src/plane.rs` (the two
   Compression-7 call sites), `src/ifd.rs` (`Sensor::dng_version`), `src/lib.rs`
   (`DEVELOP_VERSION`), `tests/support/tiff.rs`, then `AGENTS.md` and
   `guidance/toolchain-brief.md`.

## The change

- `src/ljpeg.rs`:
  - a `pub(crate)` convention type with a constructor from `Option<[u8; 4]>` (below
    1.1.0.0 is legacy; `None` and the rest are T.81);
  - `ScanReader` holds it, `new` gives T.81;
  - `receive_and_extend` and `decode_buffered` read 16 extra bits and `EXTEND` them for
    `SSSS` 16 under the legacy convention; the lookahead falls back, having consumed
    nothing, when the 16 bits are not all buffered;
  - `build_lookahead` never makes `SSSS` 16 a `fast` entry;
  - `decode_parsed_into`, `decode_parsed_window_into` and `open_scan` take the
    convention; `decode_into` and `decode_window_into` pass T.81;
  - the docs D1 and D2.
- `src/plane.rs`: both Compression-7 call sites pass the convention of
  `sensor.dng_version`.
- `src/ifd.rs`: the docs D3.
- `src/lib.rs`: one sentence in the `DEVELOP_VERSION` `"9"` paragraph. It stays `"9"`.
- `decisions/DEC-065-…md`: an amended-by-DEC-098 line at its "`SSSS` 16" bullet.
- `CHANGELOG.md`: one `[Unreleased]` "Fixed" entry.
- `tests/ljpeg_category16.rs` (new) and AC8's unit tests in `src/ljpeg.rs`.

Do NOT:
- build the hand fixtures with `encode_scan`, `lj92_strip*` or any encoder in the crate
  or its tests; copy their bytes from the spec;
- give `ReferenceReader` the convention;
- add a public item or an `Error` variant (unless Q1 says refuse, in which case stop);
- bump `DEVELOP_VERSION`, add a dependency or `unsafe`;
- touch PROJ-007 or PROJ-008 files;
- commit any `-PB` file or pixels derived from one;
- put `dng_validate` in any test or CI job.

## Order of work

1. On `main`, add `tests/ljpeg_category16.rs`. Record each red and how it fails. It
   should match the spec's "On `main`" notes; AC3 and AC4 are green controls.
2. Make the fix, then the unit tests, the docs and the CHANGELOG.
3. Show each mutant M1 to M10 red, in a scratch copy of the tree or with a patch
   reverted in the same command, so a crash cannot leave it applied. Name the failing
   test, and say so if any turns out to be equivalent.
4. Commit. Then run the gates, long ones in the background, each with a single blocking
   wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`, so never add it. State the tier-B
     count. Redirect its log into `target/`, not the scratchpad.
   - The ten SOF-3 corpus files' `unpack_into` digests on `main` and on the branch
     (AC9); they must be identical. Record only the seven that are not `-PB`.
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just wasm-check`, `just validate`, `just cost-audit` and `just decisions-audit`.
   - The `ljpeg` and `plane` fuzz targets, at least 10 minutes each.

## Hand back

Fill HANDOFF-235's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a
PR against `main` (SPEC-117 only), referencing HANDOFF-235, SPEC-117, STAGE-042,
PROJ-006 and DEC-098. Its subject says that it changes decoded pixel output for a DNG
before 1.1 with a category-16 code.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
