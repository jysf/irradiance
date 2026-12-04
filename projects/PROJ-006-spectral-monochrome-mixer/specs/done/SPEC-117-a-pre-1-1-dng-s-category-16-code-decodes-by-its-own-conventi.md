---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-117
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
  decisions: [DEC-098, DEC-065, DEC-077, DEC-051, DEC-096]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation, one-spec-per-pr]
  related_specs: [SPEC-036, SPEC-037, SPEC-070, SPEC-086, SPEC-115, SPEC-116]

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
value_link: "a pre-1.1 DNG's category-16 code is decoded by its own convention, never silently mis-synchronised (STAGE-042 finding 3)"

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
  tokens_estimate: 50000000       # design 18M + build 13M + verify 14M + ship 5M (S spec: about 40 production lines in two files, one new test file of hand fixtures, three unit tests, ten mutants, no moved assertions; SPEC-116, M, landed at 59.0M against 70M with build 15.1M and verify 16.6M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 23482391
      estimated_usd: 16.70
      duration_minutes: 30
      recorded_at: 2026-12-02
      notes: "Design in a side session started by the PROJ-006 orchestrator: three 16-bit lossless-JPEG fixtures and a payload fixture and a truncated one encoded by hand from T.81 and the pre-1.1 rule, wrapped as DNG 1.0, 1.1 and 1.4 strips and a tile, decoded on main ad2e467 through unpack_into and the units (a scratch probe crate, no repo source edited), the same files cross-checked with Adobe dng_validate 1.7.1 and its source read for the version gate, a 17-file corpus header scan for DNGVersion and SSSS 16, a scratch prototype of the fix with a full suite run with the corpus (1,136 passed, nothing moved), DEC-098, this design, HANDOFF-235 and the build prompt. A FLOOR measured just before the commit over transcript 4f18578e-82fe-4a61-ac8c-d0f38bc4704b.jsonl (85 unique message.ids, all claude-opus-5-5, no subagents): input 169 + cache-creation 248,935 (all 1-hour) + cache-read 17,626,532 + output 89,472, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, PR and CI wait come after; the ship re-sums the whole transcript. Re-summed at the SPEC-117 ship over the whole transcript, the commit, PR and CI wait included (103 unique message.ids, all claude-opus-5-5, no subagents): input 211 + cache-creation 265,472 (all 1-hour) + cache-read 23,117,357 + output 99,351 = 23,482,391 tokens, 16.70 USD; 30 minutes first to last timestamp. The floor above was 17,965,108 / 13.54 USD."
    - cycle: build
      handoff: HANDOFF-235
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 21896754
      estimated_usd: 14.47
      duration_minutes: 40
      recorded_at: 2026-12-03
      notes: "A FLOOR measured just before the handback commit over transcript 779d41a3-0060-4023-a9c1-65ab177ad629.jsonl (89 unique message.ids, all claude-opus-5-5, no subagents): input 184 + cache-creation 210,706 (all 1-hour) + cache-read 17,984,557 + output 51,535, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x; 27 minutes first to last timestamp. The push, PR, CI wait and report come after; the ship re-sums the whole transcript. Maintainer answered Q1 to Q4 as recommended. Nothing moved; mutants M1 to M10 red; corpus digests identical. Re-summed at the SPEC-117 ship over the whole transcript, the push, PR, CI wait and report included (103 unique message.ids, all claude-opus-5-5, no subagents): input 218 + cache-creation 221,126 (all 1-hour) + cache-read 21,617,584 + output 57,826 = 21,896,754 tokens, 14.47 USD; 40 minutes first to last timestamp. The floor above was 18,246,982 / 12.39 USD."
    - cycle: verify
      handoff: HANDOFF-236
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 14663976
      estimated_usd: 10.26
      duration_minutes: 21
      recorded_at: 2026-12-03
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript e6b1dc5f-527b-4916-8c3a-46c8891de441.jsonl (62 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 127 + cache-creation 179,235 (all 1-hour) + cache-read 10,941,995 + output 36,346, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI wait come after. Re-summed at the SPEC-117 ship over the whole transcript, the PR and CI wait included (77 unique message.ids, all claude-opus-5-5, no subagents): input 159 + cache-creation 190,693 (all 1-hour) + cache-read 14,427,631 + output 45,493 = 14,663,976 tokens, 10.26 USD; 21 minutes first to last timestamp. The floor above was 11,157,703 / 8.17 USD."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 7938663
      estimated_usd: 6.32
      duration_minutes: 15
      recorded_at: 2026-12-03
      notes: "Ship in a side session started by the PROJ-006 orchestrator: the verify's N-1 closed by a sentence in DEC-098 on the SDK reading a malformed DNGVersion, N-2 by a hand-encoded DNG 1.0 B-LEGACY seed for the plane fuzz target (fuzz-seeds example, regenerated; nothing else moved), N-3 by B-T81 labelled 1.0 in the AC7 test and a new legacy restart-interval test with its T.81 control (hand-worked, cross-checked locally with dng_validate), the two-component case recorded as a follow-up; the design, build and verify transcripts re-summed whole, the reflection, follow-ups, the estimate signal, the STAGE-042 backlog, archive, brag. A FLOOR measured before the final commit over transcript 90f2faa6-ad17-4889-8cd6-f954c08874fc.jsonl (46 unique message.ids, all claude-opus-5-5, no subagents): input 93 + cache-creation 162,964 (all 1-hour) + cache-read 7,742,871 + output 32,735, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI wait are not counted."
  totals:                        # corrected at the STAGE-042 close: the sum of the four sessions above, which the ship re-summed after writing 60043121 / 41.43 here
    tokens_total: 67981784
    estimated_usd: 47.75
    session_count: 4
shipped_at: 2026-12-03
---

# SPEC-117: a pre-1.1 DNG's category-16 code decodes by its own convention

## Context

STAGE-042 (PROJ-006) fixes six findings from an external review of `main` at 7f0b584.
This spec is the third line of its backlog, finding 3 (the review's item [4]):

- **What is wrong:** a lossless-JPEG difference of category `SSSS` 16 is read with no
  magnitude bits, in both entropy paths: `ScanReader::receive_and_extend`
  (`src/ljpeg.rs:1078`, the arm at `:1081`) and the lookahead `decode_buffered`
  (`:1126`, the arm at `:1149`). The `fast` table bakes the same rule in
  (`build_lookahead`, `:354`).
- **The standard:** ITU-T T.81 H.1.2.2. In lossless mode the difference is taken modulo
  2^16, and for `SSSS` 16 no extra bits are appended (the difference is 32768). Today's
  code is right for T.81.
- **The DNG convention:** Adobe's encoder before DNG 1.1 wrote 16 extra bits after the
  code. Adobe's DNG SDK 1.7.1 still reads them for such files:
  - `dng_info.cpp` (around line 2770): when `DNGVersion < 1.1.0.0`, the main IFD's
    `fLosslessJPEGBug16` is set;
  - `dng_lossless_jpeg_shared.cpp` (around line 1910): `if (s == 16 && !fBug16) d =
    -32768; else { d = get_bits (s); HuffExtend (d, s); }`;
  - the SDK's encoder (around line 3400) casts each difference to `int16` and emits
    extra bits only when `nbits & 15`. A pre-1.1 encoder that emitted all 16 wrote
    `0x7FFF` for the one difference, `-32768`.
- **Why it hid:** no held file's Huffman table lists `SSSS` 16 (corpus scan below), and
  the test encoder `encode_scan` writes T.81, so its round trips agree with the reader.

### The reproduction (2026-12-02, `main` ad2e467)

Every stream below was encoded by hand. Each difference's category and extra bits were
written from T.81 F.1.2.1 (Table F.1, the ones'-complement form for a negative value),
and each code from the DHT given, by Annex C's canonical assignment. The legacy streams
add `0111111111111111` after each category-16 code. A script only concatenates the bit
strings, pads with 1-bits and stuffs `0x00` after `0xFF` (F.1.2.3), then wraps the
stream as the single strip (or tile) of a minimal monochrome `LinearRaw` DNG. Nothing
came from irradiance or `encode_scan`. The scripts are in the notes folder
(`spec-117-design-handcat16.py.txt`, `-wrapdng.py.txt`, `-wraptile.py.txt`).

**The frame (all fixtures but T):** SOF-3, P = 16, X = 4, Y = 2, Nf = 1, predictor 1,
Pt = 0, no restart interval.

**The samples (C):** `0 5 32773 32770 / 32768 100 101 65535`. The predictor (H.1.2.1)
is `2^15` for the first sample, `Ra` along row 0, `Rb` for row 1's first sample and
`Ra` after it, so the differences are:

| Sample | Prediction | Difference mod 2^16 | `SSSS` | Extra bits (T.81) |
|---|---|---|---|---|
| 0 | 32768 | 32768 | 16 | none |
| 5 | 0 | +5 | 3 | `101` |
| 32773 | 5 | 32768 | 16 | none |
| 32770 | 32773 | −3 | 2 | `00` |
| 32768 | 0 (`Rb`) | 32768 | 16 | none |
| 100 | 32768 | −32668 | 15 | `000000001100011` |
| 101 | 100 | +1 | 1 | `1` |
| 65535 | 101 | −102 | 7 | `0011001` |

**Table A** (`BITS` L2 = 1, L3 = 5; `HUFFVAL` 16 1 2 3 7 15): `16 → 00`, `1 → 010`,
`2 → 011`, `3 → 100`, `7 → 101`, `15 → 110`. `111` is unused, as in an Annex K.2 table.

**Table B** (`BITS` L2 = 2, L3 = 3, L4 = 1, L5 = 1; `HUFFVAL` 16 14 1 2 3 7 15):
`16 → 00`, `14 → 01`, `1 → 100`, `2 → 101`, `3 → 110`, `7 → 1110`, `15 → 11110`.
`11111` is unused.

**The streams** (the bytes from `FF D8` to `FF D9`; SOF-3, DHT and SOS as above):

```
A-T81     FF D8 FF C3 00 0B 10 00 02 00 04 01 01 11 00
          FF C4 00 19 00 00 01 05 00 00 00 00 00 00 00 00 00 00 00 00 00 10 01 02 03 07 0F
          FF DA 00 08 01 01 00 01 00 00
          25 18 60 0C 6B 4C FF 00 FF D9
A-LEGACY  (headers as A-T81)  1F FF 00 E5 1F FF 00 D8 3F FF 00 E0 0C 6B 4C FF 00 FF D9
B-T81     FF D8 FF C3 00 0B 10 00 02 00 04 01 01 11 00
          FF C4 00 1A 00 00 02 03 01 01 00 00 00 00 00 00 00 00 00 00 00 10 0E 01 02 03 07 0F
          FF DA 00 08 01 01 00 01 00 00
          35 28 78 03 1C F1 9F FF D9
B-LEGACY  (headers as B-T81)  1F FF 00 F5 1F FF 00 E8 3F FF 00 F8 03 1C F1 9F FF D9
X         (headers as A-T81)  00 00 08 00 03 FF 00 FC 12 34 1F FF 00 CA BC D1 00 00 C0 00 FF D9
T         FF D8 FF C3 00 0B 10 00 01 00 01 01 01 11 00 (then A-T81's DHT and SOS)
          1F FF 00 FF D9
```

Worked check, A-T81: `00 100101 00 01100 00 110000000001100011 0101 1010011001` plus
seven pad `1`s is `00100101 00011000 01100000 00001100 01101011 01001100 11111111`, so
`25 18 60 0C 6B 4C FF` and a stuffed `00`.

**X (payloads)** is every sample of category 16 under table A, each code followed by a
different payload. A pre-1.1 Adobe encoder only ever wrote `0x7FFF`, so X is what pins
that the 16 bits are decoded and not skipped. By `EXTEND(V, 16)` (`V < 0x8000` gives
`V − 65535`), with the predictions of the frame above:

| Payload | Difference | Prediction | Sample |
|---|---|---|---|
| `0000` | −65535 | 32768 | 32769 |
| `8000` | +32768 | 32769 | 1 |
| `FFFF` | +65535 | 1 | 0 |
| `1234` | −60875 | 0 | 4661 |
| `7FFF` | −32768 | 32769 (`Rb`) | 1 |
| `ABCD` | +43981 | 1 | 43982 |
| `4000` | −49151 | 43982 | 60367 |
| `C000` | +49152 | 60367 | 43983 |

**T (truncated)** is a 1 × 1 frame under table A whose one category-16 code is followed
by only 8 payload bits (`01111111`), then the 1-bit padding and `EOI`.

**What `main` does** (`unpack_into`, and `units` at band 1 with `unpack_unit_into` on
each unit, which agree on every row; the probe is `spec-117-design-probe.rs.txt`):

| Fixture | `DNGVersion` | Expected | `main` |
|---|---|---|---|
| B-LEGACY | 1.0.0.0 | C | `Ok`, **`0 16383 16388 49156 / 16383 16380 49148 65531`**. Silent wrong pixels. |
| A-LEGACY | 1.0.0.0 | C | `Err(LjpegInvalidHuffmanTable)` |
| X | 1.0.0.0 | X's samples | `Ok`, **`0 32768 0 32768 / 32768 0 32768 0`**. Silent. |
| B-LEGACY, X as one 4 × 2 tile | 1.0.0.0 | as the strips | as the strips, silent |
| T | 1.0.0.0 | `Err(LjpegUnexpectedMarker { marker: 0xD9 })` | `Ok`, `0` |
| A-T81, B-T81 | 1.1.0.0, 1.4.0.0 | C | C (right) |

`main`'s B-LEGACY was worked by hand before running it. After the first code (`00`, so
sample 0 is right by luck), `main` reads the 16 legacy bits `0` + fifteen `1`s as table
B's category-14 code `01` plus 14 extra bits, a difference of +16383. It is then back in
sync on the next real code, one sample late, and stops at the sample count, so the last
real sample is never read. Table A meets its unused all-ones code instead, which is why
A-LEGACY is a typed error. Whether a real pre-1.1 file is silent or refused depends on
its table.

**Independent oracle.** Adobe `dng_validate` 1.7.1 (`-1`, stage 1) decodes A-LEGACY,
B-LEGACY and X in a DNG 1.0 file to exactly the expected samples, as strips and as one
tile. Labelled 1.1 or 1.4, it reads the legacy streams by T.81: B-LEGACY gives exactly
`main`'s output above. Labelled 1.0, it reads A-T81 and B-T81 with 16 extra bits and
gets them wrong (`5217 5210 17928 …` and `21665 21538 30656 …`). On T it pads the
missing bits and returns `65533`. So the SDK's reading is set by `DNGVersion` alone. It
is a local cross-check only, never in a test or CI.

**Prototype.** A scratch patch of the change below (never committed;
`spec-117-design-prototype.diff.txt`) decodes every legacy fixture in a DNG 1.0 file to
the expected samples through all entry points, strips and tile, and every T.81 fixture
under 1.1 and 1.4 as before. T is `LjpegUnexpectedMarker { marker: 0xD9 }`. A-T81
labelled 1.0 gives the SDK's first three samples and then
`LjpegUnexpectedMarker { marker: 0xD9 }`. Its full suite run, with the corpus, is in
"Moved assertions".

### The corpus (`IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`)

A header scan of all 17 files (`spec-117-design-cat16scan.py.txt`; its output is
`spec-117-design-corpus.txt`):

- **Pre-1.1:** one file, the M Monochrom `L1000622.DNG` (`DNGVersion` 1.0.0.0). It is
  uncompressed, so it has no SOF-3 scan and never reaches the entropy decoder.
- **SOF-3:** ten files (the three Pixels tiled, 192 tiles each; the Typ 246, M10, M11,
  Q3, SL3 and the K-3 III DNG one strip each). Every one is DNG 1.2 or later, and no
  table in any of them lists `SSSS` 16 (the largest is 15 on the Pixels, 14 on the
  rest). A scan cannot code a category it has no code for.
- **No held file's output changes**, on either convention. The `fast` table change
  (category 16 leaves it) changes no held file's path either, since no held table has a
  category-16 entry.

### `DEVELOP_VERSION`

The fix changes the output of a DNG before 1.1 whose Compression-7 plane carries a
category-16 code (silently wrong or refused before), and of a T.81 stream labelled DNG
1.0 (decoded before, now read as the SDK reads it). SPEC-115 bumped `DEVELOP_VERSION`
to `"9"` as STAGE-042's one bump (`src/lib.rs:212`), and no release has been cut since:
the last tag, `v0.2.7` (2026-11-25), predates SPEC-115's design. **This spec rides
`"9"`** and adds one sentence to its paragraph (`src/lib.rs:197-208`). (Q3.)

### Open questions for the maintainer

The design recommends the first option in each. The build follows the answers recorded
here and in the timeline.

- **Q1. Decode or refuse.** Decode the pre-1.1 convention (DEC-098, option E), or refuse
  a pre-1.1 category-16 code with a new typed error? The design recommends decoding:
  both need the same version plumbing into both entropy paths, and decoding matches
  Adobe's reader on every fixture. If refusing, `Error` is `#[non_exhaustive]`
  (`src/lib.rs:356`), so the variant is additive; today it has 84 variants, 34
  classified `Corrupt`. The new one would be `ErrorKind::Corrupt` (the 35th), as every
  other `Ljpeg*` stream defect is, with a row in DEC-051's table and a case in
  `tests/error_kind.rs`.
- **Q2. A versionless input.** A bare stream, a non-DNG TIFF, or a DNG whose
  `DNGVersion` is absent or malformed follows T.81 (today's behaviour)? The design
  recommends T.81: it is the standard, and nothing but a DNG version says a stream used
  Adobe's 1.0 convention.
- **Q3. `DEVELOP_VERSION`.** Ride SPEC-115's unreleased `"9"`, as the stage's Design
  Notes say, or bump to `"10"`? The design recommends riding `"9"`. No held file's output
  changes.
- **Q4. A T.81 stream labelled DNG 1.0.** Such a file contradicts its own version. Read
  it as the SDK does (by the legacy rule, usually ending in a typed error), or try to
  detect it? The design recommends reading it as the SDK does: no reliable detector
  exists, and the SDK is the reader such a file was written for.

**Answered at build (2026-12-02):** the maintainer answered all four as the design
recommends. (Q1) Decode the pre-1.1 convention, do not refuse: a file whose `DNGVersion`
is below 1.1.0.0 reads the 16 extra magnitude bits for category 16, on both entropy paths
(`receive_and_extend` and the lookahead), for strips and tiles; category 16 leaves the
`fast` table, which amends DEC-065. No public item and no `Error` variant, so DEC-051's
table is unchanged. (Q2) An input with no version (a bare stream, a non-DNG TIFF, a
missing or malformed `DNGVersion`) follows T.81, as before. (Q3) The spec rides SPEC-115's
unreleased `DEVELOP_VERSION` `"9"`, with no bump. (Q4) The label is trusted: a stream
labelled DNG 1.0 is read by the old rule, with no mislabel detection. DEC-098 is accepted
at build on these answers.

## Goal

A Compression-7 plane in a DNG whose `DNGVersion` is below 1.1.0.0 decodes a
category-16 code with its 16 extra bits, as Adobe's encoder wrote them and Adobe's SDK
reads them, through both entropy paths, on strips and tiles. Every other input follows
ITU-T T.81 as today.

## Inputs

- **Files to read:**
  - `src/ljpeg.rs`: the module docs (1-60), `FAST_DIFF_BIAS` and `build_lookahead`
    (270-370), `ScanReader` (795-1225: `new`, `receive`, `receive_and_extend`,
    `decode_difference`, `decode_buffered`, `decode_bit_at_a_time`), `extend`
    (1222-1240), `decode_into` to `open_scan` (1800-1935), and the SPEC-070 tests
    (`ReferenceReader`, `random_table`, `buffered_reader_matches_the_bit_at_a_time_reader`,
    from 4215).
  - `src/plane.rs`: `decode_unit`'s Compression-7 strip arm (1780-1806) and
    `decode_tile_row`'s JPEG arm (1920-1950).
  - `src/ifd.rs`: `Sensor::dng_version` (925-935) and the comment in `Container::sensor`
    (2685-2692).
  - `src/lib.rs`: `DEVELOP_VERSION` (160-212).
  - `tests/support/tiff.rs`: `compression7_entries`, `inline_bytes`, `tiff`, `long`.
  - DEC-098, DEC-065, DEC-077, DEC-051, DEC-096.
- **Related code paths:** `src/lib.rs:252-300` (`__fuzz_ljpeg`, which uses
  `decode_into` and stays T.81).

## Outputs

- **Files modified:**
  - `src/ljpeg.rs`: the sites L1 to L6 below, and the docs D1 and D2.
  - `src/plane.rs`: the two call sites P1 and P2.
  - `src/ifd.rs`: the docs D3.
  - `src/lib.rs`: one sentence in the `"9"` paragraph. `DEVELOP_VERSION` stays `"9"`.
  - `decisions/DEC-065-…md`: one amended-by-DEC-098 line at its "`SSSS` 16" bullet
    (line 94).
  - `CHANGELOG.md` (`[Unreleased]`, "Fixed").
- **Files created:** `tests/ljpeg_category16.rs`.
- **New public items:** none. Every new item is `pub(crate)` or private.
  **Changed public behaviour:** the decoded output (or error) of a DNG-before-1.1
  Compression-7 plane that carries a category-16 code.
- **New flags or options:** none.

### Site map (`main` ad2e467)

**Production code:**

| # | Where | Today | Becomes |
|---|---|---|---|
| L1 | `src/ljpeg.rs` new `pub(crate) enum` (name free, e.g. `Category16 { T81, Dng10 }`) and a constructor from `Option<[u8; 4]>` | none | `Some(v)` with `v < [1, 1, 0, 0]` (byte-wise, as arrays compare) is the legacy convention; `None` and everything else is T.81 |
| L2 | `src/ljpeg.rs:813` `ScanReader`, `:835` `new` | no convention | holds the convention; `new` gives T.81, so every existing caller and test is unchanged |
| L3 | `src/ljpeg.rs:1078` `receive_and_extend`, arm `:1081` | `16 => Ok(32768)` | legacy: `RECEIVE(16)` then `EXTEND(V, 16)`; T.81: unchanged |
| L4 | `src/ljpeg.rs:1126` `decode_buffered`, arm `:1149` | `16 =>` consume the code, `Some(32768)` | T.81: unchanged. Legacy: when 16 bits are buffered after the code, consume both and return `EXTEND(V, 16)`; otherwise `None` having consumed nothing (DEC-065 §2) |
| L5 | `src/ljpeg.rs:354` `build_lookahead` | `16 => (0, 32768)`: a short category-16 code is a `fast` entry | `16` is never a `fast` entry (the `lookup` arm decides, L4). Update `FAST_DIFF_BIAS`'s doc (`:282`): `fast` never holds 32768 now |
| L6 | `src/ljpeg.rs:1873`, `:1900` `decode_parsed_into`, `decode_parsed_window_into`, and `:1925` `open_scan` | no convention | take the convention and hand it to the reader. `decode_into` and `decode_window_into` pass T.81 |
| P1 | `src/plane.rs:1805` (strip) | `decode_parsed_into(strip, …, band)` | passes the convention of `sensor.dng_version` |
| P2 | `src/plane.rs:1942` (tile) | `decode_parsed_window_into(tile, …, window)` | the same |

Not changed: `extend` already works at `T = 16` (`pow2(16)` fits, and the result
`−65535..=65535` fits `i32`); only its doc's range changes (D1). Reconstruction adds the
difference with `wrapping_add` and `& 0xFFFF` (`:1588`, `:1785`, `:1795`), so a legacy
difference needs no change there. `ReferenceReader` (from `:4228`) is frozen by its own
doc and stays T.81: the SPEC-070 differential test runs with T.81, as `new` gives.

**Docs (no behaviour):**

| # | Where | Becomes |
|---|---|---|
| D1 | `src/ljpeg.rs`: module docs (`:31-40`), `receive`'s "`count` is `0..=15`" (`:996`), `receive_and_extend` (`:1070-1077`), `decode_buffered` step 3 (`:1121-1124`), `extend` "`ssss` is `1..=15`" (`:1225-1227`) | the two conventions, DEC-098; `count` and `ssss` reach 16 under the legacy one |
| D2 | `src/ljpeg.rs` `decode_parsed_into`, `decode_parsed_window_into`, `open_scan` | the new parameter |
| D3 | `src/ifd.rs:930-933` (`dng_version`: "Read for the backward version's default") and `:2685-2691` ("the plane read here is unaffected") | `DNGVersion` also selects the category-16 convention of a Compression-7 plane (DEC-098) |

**Test helpers:** none encode a legacy stream. `encode_scan` and `lj92_strip*` write
T.81 and stay as they are; nothing in this spec may use them for an expected value.

## Acceptance Criteria

- [ ] **AC1. Legacy strips decode.** B-LEGACY, A-LEGACY and X, each the single strip of
  a DNG whose `DNGVersion` is 1.0.0.0, decode through `unpack_into` and through `units`
  at band 1 and at `u32::MAX` (with `unpack_unit_into` on each unit) to exactly their
  expected samples. On `main`: B-LEGACY is `Ok` with index 1 = 16383 (expected 5),
  A-LEGACY is `LjpegInvalidHuffmanTable`, X is `Ok` with index 0 = 0 (expected 32769).
- [ ] **AC2. Legacy tiles decode.** B-LEGACY and X as one 4 × 2 tile (`TileWidth` 4,
  `TileLength` 2) of a DNG 1.0.0.0 decode to the same samples. On `main`, as AC1.
- [ ] **AC3. T.81 is unchanged from DNG 1.1.** A-T81 and B-T81 labelled 1.1.0.0 and
  1.4.0.0 decode to C. B-LEGACY labelled 1.1.0.0 decodes to `main`'s reading,
  `0 16383 16388 49156 / 16383 16380 49148 65531`, and A-LEGACY labelled 1.1.0.0 is
  `LjpegInvalidHuffmanTable`: at 1.1 the 16 bits are not read. Green on `main` (a
  control); it pins the boundary.
- [ ] **AC4. A versionless or malformed version follows T.81.** A-T81 and B-T81 with no
  `DNGVersion` tag, and with a malformed one (type SHORT, or count 3), decode to C; and
  B-LEGACY with no `DNGVersion` decodes to `main`'s reading above. Green on `main`.
- [ ] **AC5. The version is compared as a version.** B-LEGACY under `DNGVersion`
  1.0.255.255 and 0.9.0.0 decodes to C (legacy). Under 1.1.0.0 it does not (AC3).
- [ ] **AC6. Truncation is a typed error.** T in a DNG 1.0.0.0 is
  `Err(LjpegUnexpectedMarker { marker: 0xD9 })`, through `unpack_into` and `units`. On
  `main` it is `Ok` with sample 0. (The SDK pads the missing bits; irradiance keeps its
  own truncation rule, as for every other category.)
- [ ] **AC7. A T.81 stream labelled 1.0 is read as the SDK reads it.** A-T81 in a DNG
  1.0.0.0 is `Err(LjpegUnexpectedMarker { marker: 0xD9 })`. Worked by hand: its first
  code `00` takes the next 16 bits `1001010001100001` (`0x9461`, 37985, so +37985) as
  the payload, so sample 0 is `(32768 + 37985) mod 2^16 = 5217`, the SDK's first sample.
  The misread stream then runs into `EOI`. On `main` it is `Ok` with C. (Q4.)
- [ ] **AC8. Both entropy paths agree.** Unit tests in `src/ljpeg.rs`:
  - a reader under the legacy convention returns, from `receive_and_extend(16)`,
    `−65535`, `−32768`, `+32768` and `+65535` for the payloads `00 00`, `7F FF 00`
    (the `FF` stuffed), `80 00` and `FF 00 FF 00`, and leaves no extra bit consumed;
    under T.81, `receive_and_extend(16)` reads nothing (the existing test at `:2105`);
  - **the long code (bit-at-a-time path):** `BITS` = twelve 1s then four 0s, `HUFFVAL`
    `0 1 2 3 4 5 6 7 8 9 10 16`, so 16's code is `111111111110` (12 bits, beyond the
    11-bit lookahead). The stream `FF 00 E0 00 0B` (`111111111110` +
    `0000000000000000` + `10` + `1` + one pad bit) gives `decode_difference` twice:
    `−65535` then `+1` under the legacy convention, and `32768` then `0` under T.81;
  - **random consistency:** on random tables that include `SSSS` 16 (the SPEC-070
    `random_table`) and random streams that put 16 random extra bits after each
    category-16 code, `decode_difference` and `decode_bit_at_a_time`, each on its own
    reader under the legacy convention, return the same values and the same first
    error. This is an internal check between the two paths, not a value oracle.
- [ ] **AC9. The corpus is unchanged.** `just test` with the corpus set passes with every
  tier-B test running; state the count. The ten SOF-3 files' `unpack_into` digests are
  identical on `main` and on the branch. Compare all ten locally, but record only the
  seven that are not `-PB` (the design measured the prototype's suite with the corpus,
  see "Moved assertions").
- [ ] **AC10. `DEVELOP_VERSION` stays `"9"`.** One sentence is added to its `"9"`
  paragraph naming SPEC-117 and DEC-098. CHANGELOG `[Unreleased]` gets a "Fixed" entry
  that names the output change for a DNG before 1.1 with a category-16 code, and that a
  T.81 stream labelled 1.0 is now read as the SDK reads it.
- [ ] **AC11. Mutants.** Every pre-registered mutant below is shown red by its named
  test, in a scratch copy.
- [ ] **AC12. Gates.** `just test` (never pass it `--all-features`), `just lint-ci`,
  `just fmt-check`, `just doc-check`, `just lint-no-allow`, `just wasm-check`,
  `just validate`, `just cost-audit` and `just decisions-audit`. The `ljpeg` and `plane`
  fuzz targets run at least 10 minutes each with zero crashes.

No numeric tolerance is involved: every check is exact equality of `u16` samples, an
`i32` difference, or a typed error with its fields.

## Failing Tests

The DNG-level tests go in `tests/ljpeg_category16.rs`. The streams are `const` byte
arrays copied from Context, each with a comment giving its bit string, table and
samples (`#[rustfmt::skip]`, as SPEC-116's fixtures did). They must not be built by
`encode_scan`, `lj92_strip`, `lj92_strip_components` or any encoder in the crate or its
tests. Wrap them with `tests/support/tiff.rs`: `compression7_entries`, plus
`inline_bytes(50706, version, 4, order)` for `DNGVersion` (or a SHORT entry for the
malformed case), plus `StripOffsets`/`StripByteCounts` or the four tile tags. Run every
DNG case in both byte orders. `Error` has no `PartialEq`, so match with `matches!`.

- **`legacy_category16_decodes_in_a_dng_1_0_strip`:** AC1. On `main` it fails at
  B-LEGACY index 1 (16383 against 5).
- **`legacy_category16_decodes_all_16_payload_bits`:** AC1's X. On `main`, index 0 is 0
  against 32769.
- **`legacy_category16_decodes_in_a_dng_1_0_tile`:** AC2. On `main`, as the strips.
- **`category16_follows_t81_from_dng_1_1`:** AC3. Green on `main`.
- **`versionless_category16_follows_t81`:** AC4. Green on `main`.
- **`dng_version_compares_as_a_version`:** AC5. On `main`, 1.0.255.255 and 0.9.0.0 give
  `main`'s B-LEGACY reading.
- **`a_truncated_legacy_payload_is_a_typed_error`:** AC6. On `main`, `Ok`.
- **`a_t81_stream_labelled_dng_1_0_is_read_by_the_legacy_rule`:** AC7. On `main`, `Ok`.
- **In `src/ljpeg.rs`'s test module:** AC8's three tests. The first two need the new
  constructor or field, so they do not compile on `main`; the build records them red
  by the mutants M2 and M5 instead.

### Rule-clause map (T.81, the DNG convention and DEC-098 → test → where right and wrong differ)

| Clause | Test and the point where right and wrong differ |
|---|---|
| pre-1.1: 16 extra bits after a category-16 code, lookahead path (L4) | AC1 B-LEGACY index 1 (5 against 16383) |
| the same, bit-at-a-time path (L3) | AC8 long code: `−65535` against `32768` |
| the 16 bits are decoded by `EXTEND(V, 16)`, not skipped | AC1 X: index 0 (32769 against 32768 if skipped) |
| 16 is never a `fast` entry (L5) | AC1 B-LEGACY: its `00` code is 2 bits, so a `fast` entry would answer first |
| the strip path passes the version (P1) | AC1 |
| the tile path passes the version (P2) | AC2 |
| the boundary is 1.1.0.0, exclusive | AC3 (1.1.0.0 is T.81), AC5 (1.0.255.255 is legacy) |
| no version, or a malformed one, is T.81 | AC4 |
| a payload that is not all buffered falls back, then fails typed | AC6 |
| a T.81 stream labelled 1.0 is read by the legacy rule | AC7 |
| T.81 streams are unchanged | AC3, AC4, the existing suite |

### Pre-registered mutants (each in a scratch copy, never on the branch)

| # | Mutant | Must turn red |
|---|---|---|
| M1 | L4's legacy arm removed: `decode_buffered` returns 32768 for 16 under both conventions | AC1 B-LEGACY |
| M2 | L3's legacy arm removed: `receive_and_extend(16)` returns 32768 under both | AC8 long code; AC6 |
| M3 | L4 reads the 16 bits but returns 32768 (DEC-098 option D) | AC1 X |
| M4 | L4 returns the payload without `EXTEND` (`V` as is) | AC1 X (index 0: 32768 + 0) |
| M5 | L5 reverted: `16 => (0, 32768)` stays a `fast` entry | AC1 B-LEGACY |
| M6 | L1 with `<=` (1.1.0.0 is legacy) | AC3 |
| M7 | L1 maps `None` to the legacy convention | AC4 |
| M8 | P1 passes T.81 | AC1 |
| M9 | P2 passes T.81 | AC2 |
| M10 | L4's legacy arm drops its "16 bits buffered" guard and takes what is there | AC6 |

### Moved assertions

None. The prototype's full suite with the corpus (`IRRADIANCE_CORPUS_DIR` set, `cargo
test --all-features --profile corpus --no-fail-fast`) is recorded in
`spec-117-design-prototype-suite.txt`: 1,136 passed, 0 failed and 1 ignored (the
existing SB-1), with no tier-B skip. One of the passes is the prototype's throwaway unit
check, so the existing suite is 1,135 green with nothing moved. (This ran the recipe's
first `cargo test` line only; `just test` also re-runs the allocation tests.) If the build finds an
assertion that must move, it stops and reports it; none is pre-approved.

### Claims about existing code (all at `main` ad2e467)

- `ScanReader::new` is the only constructor (`src/ljpeg.rs:835`), and every
  `ScanReader` in production comes from `open_scan` (`:1925-1933`), so the convention
  needs setting in one place.
- `decode_parsed_into` and `decode_parsed_window_into` have exactly one production
  caller each, `plane.rs:1805` and `:1942`. `decode_into` is reached from `plane`'s
  tests, the hardening tests and `__fuzz_ljpeg` (`src/lib.rs:297`), all bare streams.
- `Sensor::dng_version` is IFD0's `DNGVersion`, `None` when absent or malformed
  (`src/ifd.rs:930-933`, read at `:2692`).
- `fast_entry` stores `diff + 32767` in 16 bits (`src/ljpeg.rs:282-296`), so a legacy
  difference (`|d|` up to 65535) cannot be a `fast` entry.
- `Error` is `#[non_exhaustive]` (`src/lib.rs:356`); this spec adds no variant (Q1).

## Non-Goals

- Any other STAGE-042 finding.
- Detecting a T.81 stream mislabelled DNG 1.0 (Q4).
- Changing `encode_scan` or the test writers to emit the legacy form. Fixtures stay
  hand-encoded.
- Applying the convention to anything but the sensor plane's Compression-7 strips and
  tiles (irradiance decodes no other lossless-JPEG plane).
- Performance. No held table lists `SSSS` 16, so no held file takes a new path. No
  perf-bench is required.

## Notes for the Implementer

- Write the fixtures from the bytes in Context. Do not regenerate them. Their value is
  that no code in this crate produced them.
- Order of work: the DNG-level tests (red on `main` where AC1, AC2, AC5, AC6 and AC7
  say), then L1 to L6, P1 and P2, then the unit tests, the docs, DEC-065's line and the
  CHANGELOG.
- Keep the convention out of the hot path for T.81: the `fast` hit and the `0` and
  `1..=15` arms do not look at it. Only the `16` arms branch.
- The SDK cross-check is done. Do not add it to any test or CI job.
- No `-PB` file or pixel derived from one, anywhere.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Read the oracle's tag parser, not only its decoder, before writing "set by the version
   alone": the SDK takes a malformed `DNGVersion` that irradiance treats as absent (N-1).
   And seed the fuzz targets with the hand fixtures in the build, since the stock seeds
   could not reach the new arms (N-2). As in SPEC-115 and SPEC-116, the bug hid because
   the test encoder wrote the reader's own rule; the hand-encoded streams found it at once.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-098` gains one sentence recording that Adobe's SDK reads a malformed
   `DNGVersion` anyway, so a malformed tag saying 1.0 decodes by the legacy rule there,
   while irradiance follows T.81 for it (Q2). No template or constraint change. The
   estimate signal (`token-estimate-undershoots-corpus-probing-specs`) records this
   spec's result.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec. A two-component legacy strip (N-3's remaining case) is recorded below as an
   optional test-only follow-up; it shares the reader with the single-component path and
   no held file is two-component and pre-1.1.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — design
   *(The defect itself escaped into `main` and was found by an external review; within
   this spec's cycles the design reproduced and pinned it. The build and verify found no
   defect in the fix; the verify's notes were documentation and coverage.)*
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — Before, a DNG before 1.1 whose lossless-JPEG plane codes a category-16 difference
   decoded to silently wrong pixels or a false `LjpegInvalidHuffmanTable`, depending on
   its Huffman table; now it decodes as Adobe's SDK decodes it, on strips, tiles and
   restart intervals, matching `dng_validate` on every hand fixture, and no held file's
   output moves (17 of 17 corpus digests identical).

## Follow-ups

Raised in HANDOFF-236 (verify), numbered as the verify numbered them. HANDOFF-235 (build)
raised none. Nothing in the shipped code is open.

| id | finding | disposition |
|---|---|---|
| `N-1` | Adobe's SDK only warns on a `DNGVersion` of the wrong type or count and reads it anyway, so a malformed tag saying 1.0 decodes by the legacy rule there; irradiance follows T.81 (Q2), and DEC-098 did not say they differ | `fixed` — DEC-098's "A versionless input follows T.81" paragraph records the divergence and that no held file has a malformed `DNGVersion`; the decisions index is unchanged by it |
| `N-2` | The fuzz runs could not reach the new arms: `ljpeg` is T.81-only, and no `plane` seed was a DNG before 1.1 with a SOF-3 plane | `fixed` — `examples/fuzz-seeds.rs` adds `compression7-dng10-category16`, SPEC-117's hand-encoded B-LEGACY as the strip of a DNG 1.0.0.0, regenerated into `fuzz/seeds/plane/` (no other seed changed); it decodes to C, and a 121-second `plane` run from the seeds (3,024,931 runs) found no crash |
| `N-3` | Untested: table B's T.81 stream labelled 1.0; a two-component or restart-interval legacy stream | `fixed` in part — B-T81 labelled 1.0 joins the AC7 test (worked by hand: 21665, 21538, 30656, then a 16-bit payload cut by EOI, a typed `LjpegUnexpectedMarker`); a new test, `a_legacy_restart_interval_decodes_in_a_dng_1_0_strip`, decodes a hand-encoded legacy stream with a one-row restart interval in a DNG 1.0 and its T.81 control in a DNG 1.1, both to `0 5 32773 32770` per row. `dng_validate` agreed with every value locally. The two-component legacy strip is `deferred`: it needs a new interleaved hand encoding, it shares the reader with the tested path, and no held file is two-component and pre-1.1 |
