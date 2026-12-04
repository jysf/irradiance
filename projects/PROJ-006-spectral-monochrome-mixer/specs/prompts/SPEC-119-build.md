# SPEC-119 — build cycle prompt

You are the **implementer** for SPEC-119 (PROJ-006, STAGE-042), build cycle. Everything
is on `main` once the design PR is merged. Fetch, then cut your branch
`fix/spec-119-reshaped-ljpeg-strips` from `origin/main`. Use `/usr/bin/git` and `gh`,
never `rtk git`, which has served stale branch state in this repo.

Before you start, check that the maintainer has answered the spec's open questions (Q1
to Q5). The spec's "Open questions" section and its timeline record the answers. If an
answer differs from the design's recommendation, follow the answer and say so in the
handback. Stop and ask the orchestrator for a revised design in two cases:
- Q1 is answered "refuse everywhere": the ACs, tests and mutants assume support.
- Q2 is answered "support tiles too": that needs its own design.

If Q3 is answered "keep `LjpegPlaneShapeMismatch`", drop the new variant: AC5 expects
`LjpegPlaneShapeMismatch` with the same four fields (still `Corrupt`), AC8 and the
`DEC-051` row fall away, AC7's tile half expects `LjpegPlaneShapeMismatch`, and mutant
M6 is equivalent. Say so in the handback. Q4 and Q5 do not block the build.

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-240-build-a-reshaped-lossless-jpeg-strip-decodes-in-tiff-order.md`.
   It has your context, the probe's facts, the watch-outs and the handback you must
   fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-119-a-reshaped-lossless-jpeg-strip-decodes-in-tiff-order.md`.
   The reproduction table, the ACs, the Failing Tests, the site map, the rule-clause
   map, the mutants and the moved assertions are the contract.
3. `decisions/DEC-100-a-lossless-jpeg-strip-binds-its-frame-s-sample-count-and-a-reshaped-tile-is-refused-as-unsupported.md`,
   then `DEC-047`, `DEC-056` §3, `DEC-096`, `DEC-051`, `DEC-016` and `DEC-009`.
4. STAGE-042's finding 6 and Design Notes.
5. Then:
   - `src/plane.rs`: the docs and functions the spec's Inputs list;
   - `src/ljpeg.rs`: `Frame`, `Window`, `decode_parsed_into`,
     `decode_parsed_window_into`;
   - `src/lib.rs`: `__fuzz_ljpeg`, `LjpegPlaneShapeMismatch`, its `Display` and kind;
   - `tests/ljpeg_shape_binding.rs`, `tests/plane_tiles.rs`, `tests/plane_validate.rs`,
     `tests/error_kind.rs`, `tests/support/tiff.rs`, `examples/fuzz-seeds.rs`;
   - `AGENTS.md` and `guidance/toolchain-brief.md`.

## The change

- `src/plane.rs`:
  - S1: the strip arm of `decode_unit` calls a new `check_strip_samples` in place of
    `check_strip_shape`, with its comment rewritten;
  - S2: `check_strip_samples` beside `check_strip_shape`, comparing `X × Nf × Y`
    with `width × rows` in `u64`, refusing a difference with `LjpegPlaneShapeMismatch`;
  - S3: the tile arm keeps `check_strip_shape`; on its failure with equal counts it
    returns `LjpegReshapedTileUnsupported` (Q3);
  - the docs D1.
- `src/lib.rs`: the new variant, its `Display` and `kind` (`Unsupported`);
  `LjpegPlaneShapeMismatch`'s docs and `Display` (Q4); the fuzz hook's invariant (D2).
- `src/ljpeg.rs`: the doc line D3.
- `decisions/DEC-047-…md`: an amended-by-`DEC-100` line under rule 1.
  `decisions/DEC-051-…md`: the new variant's row and the counts (85 variants,
  `Unsupported` 30). Set `DEC-100` to `accepted` on the answers, add jysf to its
  `deciders`, then run `just decisions-index` and commit `INDEX.md` if it changes.
- `docs/provenance-ledger.md`: the amended-by clauses on the SPEC-053 and SPEC-058
  rows, and the new row the spec's Outputs describe.
- `CHANGELOG.md`: the `[Unreleased]` "Fixed" and "Changed" entries.
- `tests/ljpeg_reshaped_frames.rs` (new), and the moved assertions, exactly as listed.
- `examples/fuzz-seeds.rs`: the transposed-frame seed's comment and the two new seeds,
  regenerated into `fuzz/seeds/plane/`.

Do NOT:
- regenerate the literal frames with `encode_scan`, or compute an expected plane by
  decoding. The frames come from `spec-119-design-fixtures-hex.txt` in the notes folder
  and the expected planes are the hand formula;
- change any decoder inner loop, `Window`, or the tile decode beyond its error;
- support reshaped tiles;
- bump `DEVELOP_VERSION`, or add a dependency, an allocation or `unsafe`;
- move any assertion other than those listed;
- touch PROJ-007 or PROJ-008 files;
- commit any `-PB` file or bytes derived from one;
- put `dng_validate` in any test or CI job.

## Order of work

1. On `main`, add the new tests. Record each red and how it fails. It should match the
   spec's "On `main`" notes; the controls are green.
2. Make the change (S1 to S3). Then move the assertions, exactly as listed. Then the
   fuzz invariant and seeds, the docs, the DEC lines, the ledger and the CHANGELOG.
3. Show each mutant M1 to M6 red, in a scratch copy of the tree or with a patch
   reverted in the same command, so a crash cannot leave it applied. Name the failing
   test, and say so if any turns out to be equivalent.
4. Commit. Then run the gates, long ones in the background, each with a single blocking
   wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`, so never add it. State the tier-B
     count, and that every SOF-3 corpus checksum is unchanged. Redirect its log into
     `target/`, not the scratchpad.
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just wasm-check`, `just validate`, `just cost-audit` and `just decisions-audit`.
   - `just fuzz-ljpeg 600` and `just fuzz-plane 600` (the recipes are in `app.just`;
     the argument is seconds).

## Hand back

Fill HANDOFF-240's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a
PR against `main` (SPEC-119 only), referencing HANDOFF-240, SPEC-119, STAGE-042,
PROJ-006, DEC-100 and DEC-047. Its subject says that a reshaped strip now decodes and a
reshaped tile is refused as unsupported, with no held file's output changed.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
