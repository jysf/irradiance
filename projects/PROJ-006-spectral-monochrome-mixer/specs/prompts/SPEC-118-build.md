# SPEC-118 — build cycle prompt

You are the **implementer** for SPEC-118 (PROJ-006, STAGE-042), build cycle. Everything
is on `main` once the design PR is merged. Fetch, then cut your branch
`fix/spec-118-writer-versions-cover-mandatory-opcodes` from `origin/main`. Use
`/usr/bin/git` and `gh`, never `rtk git`, which has served stale branch state in this
repo.

Before you start, check that the maintainer has answered the spec's open questions (Q1
to Q5). The spec's "Open questions" section and its timeline record the answers. If an
answer differs from the design's recommendation, follow the answer and say so in the
handback. Stop and ask the orchestrator for a revised design in two cases:
- Q1 is answered "refuse above 1.4": the ACs and mutants assume raising.
- Q3 is answered "new variant": a new `Error` variant needs `DEC-051`'s row and
  `tests/error_kind.rs`, which the design has not specified.

Q5 is the orchestrator's (PROJ-007's SPEC-102). It does not block this build.

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-237-build-the-writer-s-versions-cover-every-mandatory-opcode.md`.
   It has your context, the probe's facts, the watch-outs and the handback you must
   fill.
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-118-the-writer-s-versions-cover-every-mandatory-opcode.md`.
   The reproduction table, the ACs, the Failing Tests, the site map, the mutants and
   the six moved assertions are the contract.
3. `decisions/DEC-099-the-writer-s-backward-version-covers-every-mandatory-opcode-and-one-newer-than-1-7-1-is-refused.md`,
   then `DEC-075` (items 3, 5, 9 and the agreement), `DEC-073`, `DEC-051`, and
   `DEC-090` item 4 (read only).
4. STAGE-042's finding 4 and Design Notes.
5. Then:
   - `src/dng/write.rs`: the module docs, the constants, `plan` step 7 to the IFD0
     entries, and `walk_list_1`;
   - `src/write_types.rs` (`MalformedOpcodeList`);
   - `src/opcode.rs` (`FLAG_OPTIONAL`, `MAX_SUPPORTED_OPCODE_VERSION`);
   - `src/lib.rs` (`UnsupportedOpcodeVersion`);
   - `tests/dng_write.rs`, `tests/support/opcode.rs`, the `dng_write` fuzz target and
     its support file;
   - `AGENTS.md` and `guidance/toolchain-brief.md`.

## The change

- `src/dng/write.rs`:
  - one header walk for any list (W1), taking the list number and an allow-list. It
    returns:
    - the first ID outside the allow-list;
    - the highest mandatory version;
    - the first mandatory opcode newer than 1.7.1.0.
  - step 7 walks lists 1, 2 and 3 at every framing, then applies the ceiling, then
    list 1's allow-list under a cut (W2);
  - `DNGBackwardVersion` = max(floor, the highest mandatory version) (W3);
  - `DNGVersion` = max(1.4.0.0, `DNGBackwardVersion`) (W4);
  - W5, W6 and the docs D1.
- `src/opcode.rs`: `MAX_SUPPORTED_OPCODE_VERSION` becomes `pub(crate)`, and its doc
  changes (D3).
- `src/write_types.rs` and `src/lib.rs`: the docs D2 and D4. The `Display` text says
  "irradiance", not "this reader".
- `decisions/DEC-075-…md`: an amended-by-`DEC-099` line under item 3. Set `DEC-099`
  to `accepted` on the answers, then run `just decisions-index` and commit `INDEX.md`
  if it changes.
- `CHANGELOG.md`: one `[Unreleased]` "Fixed" entry.
- `tests/dng_write.rs`: the new section, AC10, and the six moved assertions.
- `tests/dng_write_corpus.rs`: AC11's tier-B test.
- `fuzz/fuzz_targets/dng_write.rs` and `tests/support/dng_write_fuzz.rs`: property 5.
- `examples/fuzz-seeds.rs`: four seeds, regenerated into `fuzz/seeds/dng_write/`.

Do NOT:
- compute an expected version in a test with a helper that mirrors the rule. Write
  literals with an Appendix A comment;
- add a public item or an `Error` variant (unless Q3 says so, in which case stop);
- edit opcode bytes, or apply an opcode;
- bump `DEVELOP_VERSION`, or add a dependency or `unsafe`;
- move any assertion other than the six listed;
- touch PROJ-007 or PROJ-008 files;
- commit any `-PB` file or bytes derived from one;
- put `dng_validate` in any new test or CI job.

## Order of work

1. On `main`, add the new tests. Record each red and how it fails. It should match the
   spec's "On `main`" notes; AC4 is a green control.
2. Make the change (W1 to W6). Then move the six assertions, exactly as listed. Then
   the fuzz property and seeds, the docs, `DEC-075`'s line and the CHANGELOG.
3. Show each mutant M1 to M17 red, in a scratch copy of the tree or with a patch
   reverted in the same command, so a crash cannot leave it applied. Name the failing
   test, and say so if any turns out to be equivalent.
4. Commit. Then run the gates, long ones in the background, each with a single blocking
   wait:
   - `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images just test`.
     The recipe already passes `--all-features`, so never add it. State the tier-B
     count. Redirect its log into `target/`, not the scratchpad. Also set
     `IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate`
     locally, so the env-gated `dng_validate` writer tests run on the Q2 Monochrom
     re-writes.
   - AC11's local comparison: the six held mono files re-written at every framing on
     `main` and on the branch. Exactly one byte differs (offset 176) for each Q2
     Monochrom output, and none for the others.
   - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
     `just wasm-check`, `just validate`, `just cost-audit` and `just decisions-audit`.
   - `just fuzz-dng-write`, at least 10 minutes.

## Hand back

Fill HANDOFF-237's `handback:` block with a REAL `tokens_total`, measured from your
transcript per `docs/cost-tracking.md`. Fill its `## Handback` section too. Then open a
PR against `main` (SPEC-118 only), referencing HANDOFF-237, SPEC-118, STAGE-042,
PROJ-006, DEC-099 and DEC-075. Its subject says that it changes the written
`DNGBackwardVersion` and `DNGVersion`, not pixels.

The commit-message BODY must be plain prose. A push with code tokens such as `#[...]`,
`->` or `--flag` is rejected; reword it, do not retry. End it with:

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
