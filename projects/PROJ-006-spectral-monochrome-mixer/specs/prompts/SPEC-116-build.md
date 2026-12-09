# SPEC-116 — build cycle prompt

You are the **implementer** for SPEC-116 (PROJ-006, STAGE-042), build cycle. Everything
is on `main` once the design PR is merged. Fetch, then cut your branch
`fix/spec-116-packed-row-padding` from `origin/main`. Use `/usr/bin/git` and `gh`, never
`rtk git`, which has served stale branch state in this repo.

Before you start, check that the maintainer has answered the spec's open questions
(Q1 to Q4). The spec's "Open questions" section and its timeline record the answers. If
an answer differs from the design's recommendation, follow the answer and say so in the
handback.

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-233-build-uncompressed-packed-rows-pad-to-a-byte-per-tiff-6-0.md`.
   It has your context, the probe's facts, the watch-outs and the handback you must
   fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-116-uncompressed-packed-rows-pad-to-a-byte-per-tiff-6-0.md`.
   The fixtures' bytes, the ACs, the Failing Tests, the site map, the mutants and the
   moved assertions are the contract.
3. `decisions/DEC-097-an-uncompressed-sub-byte-row-starts-on-a-byte-boundary-and-the-continuous-strip-form-is-never-valid.md`,
   then DEC-008, DEC-063, DEC-064 and DEC-056.
4. STAGE-042's finding 2 and Design Notes.
5. `src/plane.rs` (`StripWalk::span`, `check_strips`, `Plan`, `Units`, `decode_unit`,
   `unpack_bitstream` and the module docs), `src/lib.rs` (`PackedSizeMismatch` and its
   `Display`, `DEVELOP_VERSION`), `examples/fuzz-seeds.rs` (`unit_seeds`,
   `strips_seed`), then `AGENTS.md` and `guidance/toolchain-brief.md`.

## The change

- `src/plane.rs`:
  - the per-strip size check uses `rows × ceil(width × bits / 8)`;
  - every uncompressed strip splits into row bands, at a stride of
    `ceil(width × bits / 8)`, each row unpacked on its own when a row is not whole
    bytes;
  - the uncompressed whole-strip unit goes away (Compression 7 keeps it);
  - the docs (module, `unpack_into`, `units`, `unpack_bitstream`, `BitReader`).
- `src/lib.rs`: `PackedSizeMismatch`'s field docs and `Display`, and one sentence in the
  `DEVELOP_VERSION` `"9"` paragraph. `DEVELOP_VERSION` stays `"9"`.
- `src/ifd.rs` (`packed_bits` doc) and `src/bin/irr.rs` (the layer-0 line).
- The test packers and fixtures in the site map, the new tests, and the moved
  assertions.
- `examples/fuzz-seeds.rs` and `fuzz/seeds/plane/`: the seed changes in AC8.
- `docs/oracle-contract.md`'s "unsettled" section, and `CHANGELOG.md`: one
  `[Unreleased]` "Fixed" entry.

Do NOT:
- build the hand fixtures with any packer in the crate or its tests; copy their bytes
  from the spec;
- support the continuous form, behind a flag or otherwise;
- touch tiles, Compression 7, or the 8- and 16-bit paths beyond what the site map
  lists;
- bump `DEVELOP_VERSION` again, add a dependency or `unsafe`;
- touch PROJ-007 or PROJ-008 files;
- commit any `-PB` file or pixels derived from one;
- put `dng_validate` in any test or CI job.

## Order of work

1. On `main`, add the fixtures and the new tests. Record each red and how it fails. It
   should match the spec's "On `main`" column.
2. Make the fix, move the listed assertions, and change the seeds.
3. Show each mutant M1 to M9 red, in a scratch copy of the tree or with a patch reverted
   in the same command, so a crash cannot leave it applied. Name the failing test, and
   say so if any turns out to be equivalent.
4. Commit. Then run the gates, long ones in the background, each with a single blocking
   wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`, so never add it. State the tier-B
     count. Redirect its log into `target/`, not the scratchpad.
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just wasm-check`, `just validate`, `just cost-audit` and `just decisions-audit`.
   - The `plane` fuzz target, at least 10 minutes.

## Hand back

Fill HANDOFF-233's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a
PR against `main` (SPEC-116 only), referencing HANDOFF-233, SPEC-116, STAGE-042,
PROJ-006 and DEC-097. Its subject says that it changes decoded pixel output for packed
rows that are not whole bytes.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
