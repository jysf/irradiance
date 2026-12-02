---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-115
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-006
  stage: STAGE-042
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-096, DEC-035, DEC-037, DEC-047, DEC-056, DEC-065, DEC-028]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation, one-spec-per-pr]
  related_specs: [SPEC-037, SPEC-046, SPEC-058, SPEC-070]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-042's <capability>". Optional; null is acceptable.
value_link: "lossless-JPEG planes with restart intervals decode as T.81 says (STAGE-042 finding 1)"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 45000000       # design 15M + build 16M + verify 10M + ship 4M (S spec: two one-line rule changes, a parse-time refusal, five test-local copies of the rule, a seed regenerate, ten mutants; SPEC-114, also S, landed at 50.9M against 70M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 16861579
      estimated_usd: 12.67
      duration_minutes: 25
      recorded_at: 2026-12-02
      notes: "Design in a side session started by the PROJ-006 orchestrator: T.81 read from the W3C PDF (H.1.1, H.1.2.1, H.2.1, Table B.7), two lossless-JPEG streams hand-encoded and decoded on main 319051b in a scratch worktree (no repo source edited), the same streams cross-checked with Adobe dng_validate 1.7.1, a mid-row restart probe, a DRI scan of the 17-file corpus, DEC-096, this design, HANDOFF-231 and the build prompt. A FLOOR measured just before the commit over transcript 19bfb347-0e71-45d1-9b5a-3045a030687e.jsonl (70 unique message.ids, all claude-opus-5-5): input 142 + cache-creation 216,826 (all 1-hour) + cache-read 13,137,976 + output 75,015, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x; plus one claude-haiku-5-5 web-fetch subagent of 82,102 tokens (about 0.06 USD at 1 and 5 USD per million). Duration is the main transcript's first-to-last timestamp. Re-summed at the SPEC-115 ship over the whole transcript, the PR and CI watch included (82 unique message.ids, all claude-opus-5-5): input 170 + cache-creation 228,740 (all 1-hour) + cache-read 16,466,903 + output 83,664 = 16,779,477 tokens, 12.61 USD, plus the same haiku subagent of 82,102 tokens (0.06 USD); 25 minutes first to last timestamp. The floor above was 13,512,061 / 10.67 USD."
    - cycle: build
      handoff: HANDOFF-231
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 15431036
      estimated_usd: 11.17
      duration_minutes: 43
      recorded_at: 2026-12-02
      notes: "Build in a side session started by the PROJ-006 orchestrator. A FLOOR measured just before the handback commit over transcript 23de5c89-d302-4719-96a8-46e1530bdc2e.jsonl (71 unique message.ids, all claude-opus-5-5, no subagents): input 144 + cache-creation 197,493 (all 1-hour) + cache-read 12,952,257 + output 53,421, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The CI wait and final report that follow are not counted; the ship re-sums the whole transcript. Re-summed at the SPEC-115 ship over the whole transcript (80 unique message.ids, all claude-opus-5-5, no subagents): input 164 + cache-creation 207,040 (all 1-hour) + cache-read 15,163,034 + output 60,798 = 15,431,036 tokens, 11.17 USD; 43 minutes first to last timestamp. The floor above was 13,203,315 / 9.79 USD."
    - cycle: verify
      handoff: HANDOFF-232
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 20208018
      estimated_usd: 13.57
      duration_minutes: 28
      recorded_at: 2026-12-02
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript fb05214f-bc21-458d-944a-cc6f2c955f17.jsonl (72 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 154 + cache-creation 188,911 (all 1-hour) + cache-read 13,329,806 + output 47,116, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp plus the commit. The PR and CI wait come after. Re-summed at the SPEC-115 ship over the whole transcript, the PR and CI wait included (98 unique message.ids, all claude-opus-5-5, no subagents): input 212 + cache-creation 209,303 (all 1-hour) + cache-read 19,938,350 + output 60,153 = 20,208,018 tokens, 13.57 USD; 28 minutes first to last timestamp. The floor above was 13,565,987 / 9.73 USD."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 6263261
      estimated_usd: 6.25
      duration_minutes: 30
      recorded_at: 2026-12-02
      notes: "Ship in a side session started by the PROJ-006 orchestrator: DEC-096 accepted with an acceptance section, verify F-1 pinned (a zero-width frame test, red on mutant V3) and documented in DEC-096 and the CHANGELOG, F-2 fixed (the two reference decoders driven on fixtures S and T, red on mutants V11 and V12), the design, build and verify transcripts re-summed whole, the follow-ups table, the reflection, the estimate signal note, the STAGE-042 backlog, archive, brag. A FLOOR measured before the final commit over transcript 4d6b5bf9-d36b-4a66-a608-94a2cc063e27.jsonl (42 unique message.ids, all claude-opus-5-5 apart from one zero-usage synthetic message, no subagents; the 30 minutes leave out a stall of about three and a half hours on an expired login token), priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI wait are not counted."
  totals:
    tokens_total: 58763894
    estimated_usd: 43.66
    session_count: 4
shipped_at: 2026-12-02
---


# SPEC-115: lossless-JPEG restart intervals predict from the interval's first row

## Context

STAGE-042 (PROJ-006) fixes six findings from an external review of `main` at 7f0b584.
This spec is the first line of its backlog, finding 1:

- **What is wrong:** the SOF-3 reconstruction chooses the first-line predictor (`Ra`) by
  the image row. It should use the first row of each restart interval.
- **Where:** `src/ljpeg.rs:1549` (`reconstruct_window`, `} else if r == 0 {`) and
  `src/ljpeg.rs:1619` (`predict_component`, `} else if row == 0 {`), on `main` 319051b.
- **The standard:** ITU-T T.81 (1992), page 133, H.1.2.1 says the horizontal predictor
  `Ra` "is used for the first line of samples at the start of the scan and at the
  beginning of each restart interval".
- **Why it hid:** the test encoders make the same error, so every restart round trip
  agreed with the decoder. Predictor 1 cannot show the bug at all, because both readings
  use `Ra`. Every held SOF-3 file and most existing restart tests use predictor 1.

### The reproduction (2026-12-02, `main` 319051b)

Two streams were encoded by hand from T.81, with my own DHT tables (Annex C), my own
category and magnitude bits (F.1.2.1, Table F.1), padding with 1-bits (F.1.2.3) and an
`RST0` between intervals. Nothing came from irradiance's encoder or decoder. The bit
strings and the script that only concatenates them are in the notes folder
(`spec-115-design-handfix.py.txt`). The expected samples were picked first and the
differences worked from them by hand.

**Fixture S:** `Nf = 1`, 3 × 4, `P = 8`, predictor 2 (`Rb`), `Ri = 6` (two rows). Its DHT
is `BITS` 1,1,1,1 with `HUFFVAL` 4,5,7,8.

| row | samples (expected) | differences per T.81 | `main` decodes |
|---|---|---|---|
| 0 | 100 110 120 | −28 +10 +10 | 100 110 120 |
| 1 | 90 95 130 | −10 −15 +10 | 90 95 130 |
| 2 (restart) | 50 60 70 | −78 +10 +10 | 50 **105 140** |
| 3 | 40 45 200 | −10 −15 +130 | 40 **90 270** |

Row 2 is an interval's first line, so T.81 predicts samples 1 and 2 from the left (50,
then 60). `main` predicts them from above (95, then 130), and the error carries into
row 3.

Fixture S's 70 bytes are below. Interval 1's 32 bits pack to `86 A5 14 0A` with no pad.
Interval 2's 42 bits plus six 1-bits pack to `CC 54 A2 83 A0 BF`.

```
FF D8  FF C3 00 0B 08 00 04 00 03 01 01 11 00
FF C4 00 17 00 01 01 01 01 00 00 00 00 00 00 00 00 00 00 00 00 04 05 07 08
FF DD 00 04 00 06  FF DA 00 08 01 01 00 02 00 00
86 A5 14 0A  FF D0  CC 54 A2 83 A0 BF  FF D9
```

**Fixture T:** `Nf = 2`, 2 MCUs × 4 rows (a 4 × 4 plane, column-interleaved), `P = 8`,
predictor 7, `Ri = 4` MCUs (two rows). Both components use `Td = 0`, with `BITS` 1,1,1,1
and an unsorted `HUFFVAL` 4,5,3,7.

| plane row | samples (expected) | `main` decodes |
|---|---|---|
| 0 | 100 200 104 190 | same |
| 1 | 120 180 130 170 | same |
| 2 (restart) | 60 220 70 210 | 60 220 **105 185** |
| 3 | 64 216 80 200 | 64 216 **97 187** |

The differences in MCU order (component 0, then component 1) are:

- **Interval 1:** −28 +72, +4 −10, +20 −20, +18 −15.
- **Interval 2:** −68 +92, +10 −10, +4 −4, +13 −13.

The 79 bytes are:

```
FF D8  FF C3 00 0E 08 00 04 00 02 02 01 11 00 02 11 00
FF C4 00 17 00 01 01 01 01 00 00 00 00 00 00 00 00 00 00 00 00 04 05 03 07
FF DD 00 04 00 04  FF DA 00 0A 02 01 00 02 00 07 00 00
87 D2 34 2D 49 74 81  FF D0  E7 7D 71 45 D3 36 8B  FF D9
```

**Evidence:**

- `main` gives exactly the values in bold. These are the values I derived by hand for
  the absolute-row rule before running it, so the mechanism is confirmed, not just a
  mismatch.
- **Independent oracle.** Each stream was wrapped as the single strip of a tiny
  monochrome `LinearRaw` DNG (`spec-115-design-wrapdng.py.txt`). Adobe `dng_validate`
  1.7.1 (`-1`, stage 1) reports "Validation complete" for both, and its stage-1 pixels
  equal the expected columns exactly. That makes two independent derivations, by hand
  and by the SDK, against the decoder under test.
- **Mid-row interval.** A 3 × 2 predictor-2 stream with `Ri = 2`, whose interval ends
  mid-row, gives three different answers:
  - the SDK returns `[138, 139, 139, 137, 138, 138]` with "Validation complete". It does
    not reset at the second interval.
  - `main` returns `Ok([138, 139, 130, 141, 132, 135])`, the absolute-row reading.
  - No implementation of "Ra for the next row's worth of samples" exists to compare
    against.
- The SDK is a local, optional cross-check only. It never goes into CI or the tests
  (`AGENTS.md` §6 `sdk-stage2`/`sdk-stage3`).

### What T.81 requires of an interval that is not whole rows

T.81 forbids it, in three places:

- **H.1.1:** "For the lossless processes the restart interval shall be an integer
  multiple of the number of MCU in an MCU-row."
- **H.2.1:** "Restrictions on the restart interval are specified in H.1.1." This applies
  the rule to decoders.
- **Table B.7:** a lossless `Ri` is `n × MCUR`.

For both supported frame shapes, the MCUs per MCU-row is `samples_per_line`.
`H = V = 1` is enforced at parse (`LjpegUnsupportedSampling`), so an `Nf = 2` MCU is one
sample per component and its MCU-row is `X` MCUs. The final interval may be shorter
(E.2.4 NOTE), which is already how the decoder counts.

**Decision (DEC-096):** a nonzero `Ri` that is not a multiple of `samples_per_line` is
refused at `parse_headers` with a new typed error. Keeping today's behaviour would leave
a silent `Ok` that no implementation agrees on. Defining a predictor would invent one
with no oracle. Refusing is what the standard implies, and it is loud.

### The corpus (`IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`)

A header walk of every SOF-3 stream in the 17 files (`spec-115-design-dri-scan.py.txt`)
found 9 files with lossless JPEG:

- the three Pixels, each with 192 tiles of `Nf = 2` 128 × 256 at `P = 16`;
- the M Monochrom Typ 246, the M10, the M11, the Q3, the SL3 and the K-3 III DNG, each
  one `Nf = 2` strip.

All use predictor 1, and every stream has `Ri = 0`. The other 8 files are uncompressed,
or PEF. **No held file's output changes.**

### `DEVELOP_VERSION`

`src/lib.rs:174-177` says to bump it "in the same change that alters develop output". The
fix alters the develop output of any DNG whose SOF-3 plane has a nonzero restart interval
and a predictor from 2 to 7. A downstream cache could hold such a file's wrong pixels.
The stage's Design Notes give one bump, made by the first spec that changes any output,
and this is that spec. So `DEVELOP_VERSION` goes `"8"` → `"9"` here (DEC-096). Findings 2
and 3 ride on it if they change output. This is an open question for the maintainer: the
alternative reading is "held files only", under which this spec would not bump.

**Answered at build (2026-12-02):** the maintainer answered both design questions YES.
(1) This spec bumps `DEVELOP_VERSION` `"8"` → `"9"`, STAGE-042's one bump, though no held
file's output changes; the CHANGELOG says so. (2) A restart interval that is not a whole
multiple of the MCUs per row is refused in `parse_headers` with
`LjpegRestartIntervalNotWholeRows { restart_interval, mcus_per_row }`, `Corrupt`, before
any write, as DEC-096 says.

## Goal

A SOF-3 restart interval's first row predicts from the left, and its first sample from
the initial value, on every decode path and for both component counts, as T.81 H.1.2.1
says. A restart interval that is not whole MCU-rows is refused with a typed error before
any sample is written.

## Inputs

- **Files to read:**
  - `src/ljpeg.rs`: parse (477-556), reconstruction (1393-1797) and the test module from
    1920.
  - `examples/fuzz-seeds.rs`: 1272-1330 and 1360-1378.
  - `src/lib.rs`: the `Ljpeg*` error variants (1018-1240), `Display` (1770-1890),
    `ErrorKind` (2025-2113) and `DEVELOP_VERSION` (160-204).
  - DEC-096.
- **Related code paths:** `src/plane.rs:1776` and `:1911` call `parse_headers`, so the
  refusal reaches the strip and tile paths with no change there.

## Outputs

- **Files modified:**
  - `src/ljpeg.rs`: the refusal in `parse_headers`, the first-row rule in
    `reconstruct_window` and `predict_component`, docs, the test-local copies of the rule,
    and the new and moved tests.
  - `src/lib.rs`: the new variant, its `Display` and `ErrorKind`, and `DEVELOP_VERSION`
    `"9"` with its paragraph.
  - `examples/fuzz-seeds.rs`: the rule, a whole-rows assert, and two seeds.
  - `fuzz/seeds/ljpeg/`: two new files.
  - The four test files that pin `DEVELOP_VERSION`, `docs/determinism.md:130` and
    `CHANGELOG.md`.
- **New public item:** `Error::LjpegRestartIntervalNotWholeRows { restart_interval: u16,
  mcus_per_row: u16 }`.
  - `Display` names both numbers and T.81 H.1.1.
  - `ErrorKind::Corrupt`.
  - Doc: `SPEC-115`, `DEC-096`.
- **Changed signature, crate-private:** `predict_component` takes `first_line: bool` in
  place of `row: usize`.
- **New flags or options:** none.

## Acceptance Criteria

- [ ] **AC1. Fixture S, dense.** It decodes `Ok` with `restart_interval == 6` to
  `[100,110,120, 90,95,130, 50,60,70, 40,45,200]` through `decode_into`. On `main` it gives
  `[…, 50,105,140, 40,90,270]`.
- [ ] **AC2. Fixture T, dense.** It decodes `Ok` with `restart_interval == 4` to
  `[100,200,104,190, 120,180,130,170, 60,220,70,210, 64,216,80,200]` through
  `decode_into`. On `main` it gives `[…, 60,220,105,185, 64,216,97,187]`.
- [ ] **AC3. Windows.** Through `decode_window_into`, both fixtures write exactly the
  expected samples at their window positions and leave every other slot at its sentinel.
  - **S:** a 5 × 6 plane, window `x0 = 1, y0 = 1, stride 5`, visible 2 × 4.
  - **T:** a 6 × 5 plane, window `x0 = 2, y0 = 1, stride 6`, visible width 3, which drops
    component 1 of MCU 1, and visible height 3, so row 3 is never decoded.
- [ ] **AC4. Refusal.** A nonzero `Ri` that is not a multiple of `samples_per_line` is
  `Err(LjpegRestartIntervalNotWholeRows { restart_interval, mcus_per_row })` from
  `parse_headers`, `decode_into` and `decode_window_into`. A sentinel-filled `out` comes
  back unchanged. Cases:
  - the hand-encoded 3 × 2 `Ri = 2` stream gives `{2, 3}`;
  - fixture T with its DRI patched to 1 or 3 gives `{1, 2}` and `{3, 2}`;
  - fixture S patched to 4 gives `{4, 3}`.
  - Accepted, on the other side of the line: `Ri = 0`, `Ri = samples_per_line` (one row,
    `Nf = 1` and `Nf = 2`), `Ri = 2 × samples_per_line`, and a final interval shorter than
    `Ri` (5 × 4 with `Ri = 15`).
- [ ] **AC5. The error's surface.** `ErrorKind::Corrupt`. `Display` contains both
  numbers. The variant is documented with `SPEC-115` and `DEC-096`.
- [ ] **AC6. The test encoders follow H.1.2.1.**
  - `encode_lj92` and `encode_lj92_two_component` compute their differences through new
    test helpers (`lj92_differences`, `lj92_two_component_differences`).
  - Those helpers return the hand differences of S and T exactly when given S's and T's
    sample grids.
  - Both encoders assert that `restart_interval` is whole rows.
  - The test-local reference decoders `reference_decode` (2626),
    `reference_decode_two_component` (3175) and `reference_reader_decode_into` (4636) use
    the same first-row rule.
- [ ] **AC7. Moved assertions.** Every assertion in "Moved assertions" is moved as listed,
  and every round trip is green over predictors 1 to 7 with whole-row intervals.
- [ ] **AC8. The fuzz seeds.**
  - `examples/fuzz-seeds.rs` `lj_encode` uses the rule and asserts whole rows.
  - `cargo run --example fuzz-seeds` adds exactly two files to `fuzz/seeds/ljpeg/`:
    - `valid-restart-pred2-p8`: 4 × 4, predictor 2, `Ri = 8`;
    - `restart-not-whole-rows`: `valid-restart-p8` with `Ri` patched 4 → 6.
  - No existing seed's bytes change. `valid-restart-p8` is predictor 1, which cannot see
    the rule. `git status` shows only the two new files.
  - `fuzz_seed_corpus_decodes_without_panic` also asserts that every `valid-*` seed
    decodes `Ok` and that `restart-not-whole-rows` is refused with the new variant.
  - The `ljpeg` and `plane` fuzz targets run at least 10 minutes each with zero crashes.
- [ ] **AC9. The corpus is unchanged.** `just test` with the corpus set passes with every
  tier-B test running; state the count. No digest or pin moves except `DEVELOP_VERSION`.
- [ ] **AC10. `DEVELOP_VERSION` is `"9"`.** The `src/lib.rs` doc gets a `"9"` paragraph (it
  is in DEC-096's Validation). The pins move as listed. CHANGELOG `[Unreleased]` gets a
  "Fixed" entry that names the output change, the refusal and the bump.
- [ ] **AC11. Mutants.** Every pre-registered mutant below is shown red by its named test,
  in a scratch copy.
- [ ] **AC12. Gates.** `just test` (never pass it `--all-features`), `just lint-ci`,
  `just fmt-check`, `just doc-check`, `just lint-no-allow`, `just wasm-check`,
  `just validate`, `just cost-audit` and `just decisions-audit`. The new variant is
  additive under `#[non_exhaustive]`.

No numeric tolerance is involved: every check is exact equality of `u16` samples or a
typed error.

## Failing Tests

All new tests go in `src/ljpeg.rs`'s test module, in a `SPEC-115` section, unless noted.
The two fixtures are `const` byte arrays copied from Context, with a comment per
interval giving its bit string. They must not be built by `BitWriter`, `encode_scan` or
any encoder in the crate. `Error` has no `PartialEq`, so match with `matches!`.

- **`restart_interval_first_row_predicts_from_the_left_one_component`:** AC1. On `main`
  the assertion fails at index 7 (105 against 60).
- **`restart_interval_first_row_predicts_from_the_left_two_components`:** AC2. On `main`
  it fails at index 10 (105 against 70).
- **`restart_interval_first_row_through_a_window`:** AC3, both fixtures. On `main` it
  fails at S row 2 column 1 and at T plane row 2 column 2.
- **`restart_interval_not_whole_rows_is_refused`:** AC4. On `main` the 3 × 2 stream
  decodes `Ok`, and the patched T and S fail with `LjpegUnexpectedMarker` or decode, not
  with the new variant. The accepted cases are in the same test.
- **`restart_interval_error_surface`** (here or in `src/lib.rs` tests): AC5. It does not
  compile on `main`, because the variant is missing.
- **`lj92_differences_match_t81_by_hand`:** AC6. Write the helpers first with the old
  rule, show this test red (S's row 2 gives −35 and −60 against +10 and +10), then fix.
- **`fuzz_seed_corpus_decodes_without_panic`** (extended): AC8.
- The moved tests below are green after the change.

### Rule-clause map (T.81 and DEC-096 → test → the path where the clause changes output)

| Clause | Test and the point where right and wrong differ |
|---|---|
| H.1.2.1 `Ra` on the first line of the scan | already pinned (`reconstruct_applies_each_predictor_1_through_7`). S row 0 rides along. |
| H.1.2.1 `Ra` on the first line of **each restart interval**, `Nf = 1` | AC1: S row 2 columns 1 and 2. Left is 50 and 60; above is 95 and 130. |
| the same, `Nf = 2` (`predict_component`) | AC2: T plane row 2 columns 2 and 3. Left is 60 and 220; above is 130 and 170. |
| the same, through a window (`reconstruct_window` with stride ≠ width; the two-component window with dropped component) | AC3 |
| the selected predictor on every other line, including an interval's second line | AC1 S row 3 columns 1 and 2 (`Rb`: 60 and 70, where `Ra` gives 40 and 45); AC2 T row 3 MCU 1, predictor 7 with `Ra ≠ Rb` (64 and 70, 216 and 210) |
| `Rb` at the start of each line except the first: inside an interval, not at its start | AC1 S rows 1 and 3 column 0; AC2 T rows 1 and 3 MCU 0 |
| initial `2^(P−Pt−1)` at the start of each interval | AC1 S row 2 column 0 (the difference is −78 from 128; `Ra` would be 130 and give 52); AC2 T row 2 MCU 0 for both components |
| H.1.1, H.2.1 and B.7: `Ri` is a multiple of MCUR, `Nf = 1` | AC4: the 3 × 2 `Ri = 2` stream and S patched to 4 |
| the same, `Nf = 2`: MCUR is `X` MCUs, not the plane width `2X` | AC4: T patched to 1 and 3 is refused; `Ri = X` is accepted (`two_component_interleaved_decodes_bit_exact` with `x = 3`, so 3 is not a multiple of 6) |
| E.2.4 NOTE: the final interval may be shorter | AC4 and the moved `round_trip_…` with 5 × 4 and `Ri = 15` |
| the refusal comes before any write | AC4: the sentinel `out` comes back unchanged |
| DEC-096: `ErrorKind::Corrupt` | AC5 |
| `DEVELOP_VERSION` `"9"` | AC10: the five moved pins |

**Every fixture distinguishes.** Each fixture uses a predictor from 2 to 7, and left
differs from above at every point the map names. Predictor 1 is not used for any new
assertion, because both readings agree under it.

### Pre-registered mutants (each in a scratch copy, never on the branch)

| # | Mutant | Must turn red |
|---|---|---|
| M1 | `reconstruct_window`'s first-row test put back to `r == 0` | AC1, AC3 |
| M2 | `predict_component`'s first-line test put back to `row == 0` (or `first_line` always passed as `y == 0`) | AC2, AC3 |
| M3 | `Nf = 1` first-row test off by one (`count_in_interval <= width`) | AC1: S row 1 column 0 gives 110, not 90 |
| M4 | `Nf = 2` first-line test off by one (`<= width`) | AC2: T row 1 MCU 0 component 0 gives 124, not 120 |
| M5 | the refusal deleted | AC4 |
| M6 | the refusal against the plane width (`samples_per_line × components`) | `two_component_interleaved_decodes_bit_exact` (`ri = x = 3`) and AC4's `Nf = 2` accepted case |
| M7 | the refusal against `lines` instead of `samples_per_line` | AC1 (`6 % 4 ≠ 0`, so S is refused) |
| M8 | the interval's first sample uses `Ra` instead of the initial value | AC1: S row 2 column 0 gives 52 |
| M9 | the test helper `lj92_differences` put back to the old rule | `lj92_differences_match_t81_by_hand` and the round trips |
| M10 | `reference_reader_decode_into` put back to the old rule | `decode_into_is_unchanged_on_lj92_streams_with_restarts` |

### Moved assertions (pre-approved)

| Where (`main` 319051b) | Today | Becomes |
|---|---|---|
| `src/ljpeg.rs:2872` `round_trip_is_bit_identical_…` | 5 × 4, `ri` {0, 7} | `ri` {0, 5, 10, 15}. 15 leaves a short final interval. |
| `src/ljpeg.rs:3852` `two_component_restart_is_pinned` | `x = 4`, `ri` {1, 2, 3} | Round trip at `ri` {4, 8} with the RST count asserted, and {1, 2, 3} asserted refused. The rename is free. |
| `src/ljpeg.rs:3887` `window_cases` | 6 × 5, restart {0, 3} for both `Nf` | `Nf = 1`: {0, 6, 12}. `Nf = 2` (`X = 3`): {0, 3, 6}. |
| `src/ljpeg.rs:4696` `decode_into_is_unchanged_on_lj92_streams_with_restarts`, and its doc at 4686 | `ri` in {0, 1, 2, 3, 5, 7, 16} on random `cols` | `ri = k × cols` for `k` in {0, 1, 2, 3}. Its three outcome-class asserts stay. |
| `src/ljpeg.rs:2024` `parse_headers_reads_precision_dimensions_pt_and_ri` | `Ri = 8` on `X = 1024` | `Ri = 2048` |
| `src/ljpeg.rs:2441`, `:2568`, `:2659`, `:3211`, `:4667` and `examples/fuzz-seeds.rs:1302` | `r == 0` / `y == 0` | the interval's first row, and an assert in the encoders |
| `tests/black_levels.rs:265`, `tests/determinism.rs:909`, `tests/develop_options.rs:309`, `tests/developed_mix.rs:1059` and `:1161` | `DEVELOP_VERSION == "8"` | `"9"`, with each message naming DEC-096 |
| `docs/determinism.md:130` | `"8"` | `"9"` |
| the docs of `reconstruct` (1456-1463), `predict_component` (1603-1607) and the encoders | "rest of the first line (`r == 0`)" | "the rest of the first row of the scan or of a restart interval" |

**Checked and unchanged:**

- `src/ljpeg.rs:3143`: the wrong-RST test, 2 × 2 with `ri = 2`, one row.
- `src/ljpeg.rs:3270` and `:3830`: `ri` {0, `x`} is one row.
- `src/ljpeg.rs:4592` `buffered_reader_matches_the_bit_at_a_time_reader`: `drive_both`
  (4538) drives `ScanReader` directly, with no `parse_headers`.
- `fuzz/seeds/ljpeg/valid-restart-p8.lj92`: 4 × 4, `Ri = 4`, predictor 1.
- `tests/support/tiff.rs:405-411`: its encoder has no restart interval.

### Claims about existing code (all at `main` 319051b)

- `parse_headers` returns at `src/ljpeg.rs:543`. `samples_per_line` and
  `restart_interval` are both known at `MARKER_SOS` (504). The point-transform refusal
  there (514-519) is the pattern to follow.
- The interval counter `count_in_interval` counts every sample, discarded ones included
  (`src/ljpeg.rs:1523-1527`, 1731-1733). So, with whole-row intervals,
  `count_in_interval < samples_per_line` is exactly "this sample is in the first row of
  its interval". Use that, or an explicit interval-start row; either is fine if the
  mutants above bite.
- `H = V = 1` is enforced in `parse_frame_header` (`LjpegUnsupportedSampling`,
  `src/lib.rs:1135`), so MCUs per row equals `samples_per_line` for `Nf` 1 and 2.
- `Error` is `#[non_exhaustive]` (`src/lib.rs:343`). `ErrorKind::Corrupt` holds
  `LjpegInvalidPointTransform` (`src/lib.rs:2108`).

## Non-Goals

- Any other STAGE-042 finding: packed-row padding, category 16, the writer's versions,
  the package check, reshaped frames.
- Supporting mid-row restart intervals (DEC-096 Option B).
- Changing restart counting, marker checking (`ScanReader::restart`) or the buffered
  reader.
- Any performance work. The predictor branch is per sample, but the held files have no
  restarts. No perf-bench is required. Do not add one unless `ljpeg-timing` shows a
  change above noise.

## Notes for the Implementer

- Write the fixtures from the bytes in Context. Do not regenerate them. Their whole
  value is that no code in this crate produced them.
- Order of work: failing tests and the difference helpers with the old rule (red on
  `main`), then the fix, then the moves, then the seeds.
- The SDK cross-check is done. Do not add it to any test or CI job.
- No `-PB` file or pixel derived from one, anywhere.

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write the test encoders from the standard, not from the decoder. The bug hid for as
   long as it did because `encode_lj92` made the same absolute-row mistake, so every restart
   round trip agreed with itself; and nearly every fixture used predictor 1, which cannot
   see the rule. Hand-encoded fixtures with a predictor from 2 to 7 found it at once. A new
   decoder rule should come with at least one fixture whose bytes no code in the crate
   produced.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-096` is accepted, with an "Accepted at the SPEC-115 ship" section: the zero-width
   refusal, the verify's measurements and the reference-decoder test. No template or
   constraint change. The estimate signal
   (`token-estimate-undershoots-corpus-probing-specs`) records a mild undershoot: the verify
   built its own T.81 oracle and doubled its guess.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. STAGE-042's other five findings are already its backlog. Both verify follow-ups
   were closed here.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — design
   *(The defect itself escaped into `main` and was found by an external review; within
   this spec's cycles the design reproduced and pinned it, and nothing worse turned up
   later.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not.
   — Before, a lossless-JPEG DNG plane with restart intervals and a predictor from 2 to 7
   decoded with the wrong pixels from the second interval on (146 of the verify's 300
   random streams), and a non-conforming mid-row interval decoded `Ok` to values no other
   decoder agrees with; now all 300 decode as T.81 says, `dng_validate` agrees on 58 of 58,
   a mid-row interval is refused as `Corrupt`, and no held file's output moves.

## Follow-ups

Raised in HANDOFF-232 (verify), numbered as the verify numbered them. HANDOFF-231 (build)
raised none. Nothing in the shipped code is open.

| id | finding | disposition |
|---|---|---|
| `F-1` | A zero-width frame (`X = 0`) with a nonzero `Ri` is now refused as `LjpegRestartIntervalNotWholeRows { mcus_per_row: 0 }` where `main` returned an empty `Ok`; consistent with T.81 but undocumented and unpinned (mutant V3 survived) | `fixed` — `src/ljpeg.rs` `restart_interval_on_a_zero_width_frame` (red on V3), a sentence in DEC-096's acceptance section and the CHANGELOG entry; behaviour kept, no code change |
| `F-2` | `reference_decode` and `reference_decode_two_component` carry the new rule but run only at `Ri = 0`, so mutants V11 and V12 were equivalent in use | `fixed` — `src/ljpeg.rs` `reference_decoders_follow_the_first_row_rule_on_restarts` drives both on fixtures S and T (red on V11 and V12) |
