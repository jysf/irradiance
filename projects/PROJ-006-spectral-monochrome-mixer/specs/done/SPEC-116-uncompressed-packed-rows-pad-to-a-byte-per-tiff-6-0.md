---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-116
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  decisions: [DEC-097, DEC-008, DEC-063, DEC-064, DEC-056, DEC-096, DEC-028]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation, one-spec-per-pr]
  related_specs: [SPEC-012, SPEC-028, SPEC-057, SPEC-068, SPEC-069, SPEC-115]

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
value_link: "uncompressed packed rows whose bit width is not a whole byte decode with TIFF's per-row padding (STAGE-042 finding 2)"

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
  tokens_estimate: 70000000       # design 18M + build 22M + verify 22M + ship 8M (M spec: three production sites plus docs, four test packers and one seed generator moved, eight moved tests, nine mutants; the verify is priced like SPEC-115's, which built its own independent oracle at about 20M; SPEC-115, S, landed at 58.8M against 45M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 21128192
      estimated_usd: 14.85
      duration_minutes: 28
      recorded_at: 2026-12-02
      notes: "Design in a side session started by the PROJ-006 orchestrator: four packed fixtures built by hand from bit strings and decoded on main e7d8fbd through validate, unpack_into and the units (a scratch probe crate, no repo source edited), the same fixtures cross-checked with Adobe dng_validate 1.7.1, a brute-force search for the silent case, a scratch prototype of the fix with a full suite run to measure the moved tests, a 17-file corpus scan with digests on main and the prototype, DEC-097, this design, HANDOFF-233 and the build prompt. A FLOOR measured just before the commit over transcript 19ef988d-85eb-4e48-bf95-d421a12eb4be.jsonl (81 unique message.ids, all claude-opus-5-5, no subagents): input 161 + cache-creation 249,523 (all 1-hour) + cache-read 16,245,508 + output 64,696, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, PR and CI wait come after; the ship re-sums the whole transcript. Re-summed at the SPEC-116 ship over the whole transcript, the PR and CI wait included (96 unique message.ids, all claude-opus-5-5, no subagents): input 193 + cache-creation 262,421 (all 1-hour) + cache-read 20,792,240 + output 73,338 = 21,128,192 tokens, 14.85 USD; 28 minutes first to last timestamp. The floor above was 16,559,888 / 12.24 USD."
    - cycle: build
      handoff: HANDOFF-233
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 15110831
      estimated_usd: 10.97
      duration_minutes: 35
      recorded_at: 2026-12-02
      notes: "A FLOOR measured just before the handback commit over transcript f550f09d-226f-4872-8694-669d47e8ed5f.jsonl (68 unique message.ids, all claude-opus-5-5, no subagents): input 136 + cache-creation 197,059 (all 1-hour) + cache-read 12,607,491 + output 52,005, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The push, CI wait and report come after; the ship re-sums the whole transcript. Maintainer answered Q1 to Q4 YES. One unlisted assertion moved (plane_unpack layer0 140 to 144, the padded size Q1 requires). Re-summed at the SPEC-116 ship over the whole transcript, the push, CI wait and report included (77 unique message.ids, all claude-opus-5-5, no subagents): input 156 + cache-creation 207,899 (all 1-hour) + cache-read 14,844,156 + output 58,620 = 15,110,831 tokens, 10.97 USD; 35 minutes first to last timestamp. The floor above was 12,856,691 / 9.58 USD."
    - cycle: verify
      handoff: HANDOFF-234
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 16643787
      estimated_usd: 11.93
      duration_minutes: 45
      recorded_at: 2026-12-02
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 3a7cb6cc-12dd-480f-8c49-47f5b1f360d5.jsonl (65 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 129 + cache-creation 184,583 (all 1-hour) + cache-read 11,738,532 + output 48,135, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp plus the commit. The PR and CI wait come after. Re-summed at the SPEC-116 ship over the whole transcript, the PR and CI wait included (83 unique message.ids, all claude-opus-5-5, no subagents): input 167 + cache-creation 210,133 (all 1-hour) + cache-read 16,367,841 + output 65,646 = 16,643,787 tokens, 11.93 USD; 45 minutes first to last timestamp. The floor above was 11,971,379 / 8.92 USD."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 6092893
      estimated_usd: 4.82
      duration_minutes: 20
      recorded_at: 2026-12-02
      notes: "Ship in a side session started by the PROJ-006 orchestrator: DEC-097 accepted with an acceptance section (and its SDK sentence corrected), the verify's N-1 stale docs fixed (the test writer's RowNotWholeBytes reason, the layer-0 test's description, an amended-by-DEC-097 line on SPEC-028's provenance row), N-2 fixed in docs/oracle-contract.md, N-3 pinned by a band-past-its-strip case in foreign_unit_is_a_typed_mismatch_before_any_write (red on the verify's mutant V6 in a scratch copy), the design, build and verify transcripts re-summed whole, the follow-ups table, the reflection, the estimate signal note, the STAGE-042 backlog, archive, brag. A FLOOR measured before the final commit over transcript 91afc9e5-d210-4f7a-b9c0-6672e977819e.jsonl (41 unique message.ids, all claude-opus-5-5, no subagents): input 88 + cache-creation 124,549 (all 1-hour) + cache-read 5,944,015 + output 24,241, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI wait are not counted."
  totals:
    tokens_total: 58975703
    estimated_usd: 42.57
    session_count: 4
shipped_at: 2026-12-02
---

# SPEC-116: uncompressed packed rows pad to a byte per TIFF 6.0

## Context

STAGE-042 (PROJ-006) fixes six findings from an external review of `main` at 7f0b584.
This spec is the second line of its backlog, finding 2 (the review's item [1]):

- **What is wrong:** TIFF 6.0 Compression 1 ends every row on a byte. When `width × bits`
  is not a multiple of 8, each row's last byte carries unused bits and the next row
  starts on a fresh byte. irradiance pads once per strip instead:
  - the strip size check rounds the strip's bit count up to a byte once
    (`src/plane.rs:1277`, `StripWalk::span`);
  - the strip unpack reads the strip as one continuous bitstream
    (`src/plane.rs:1756`, `decode_unit`'s whole-strip arm, through `unpack_bitstream`
    at `:339`).
- **The standard:** TIFF 6.0 (1992), Section 3, Compression = 1: data is packed as
  tightly as possible into bytes, leaving unused bits only at the end of a row.
- **History:** `SPEC-028` chose the continuous strip (each strip independent and
  byte-padded at its end) and wrote no DEC. `DEC-008`, `DEC-063` §1 and `DEC-064` §1
  repeat it. `SPEC-057`'s design probe (2026-11-11) noticed the disagreement with TIFF,
  found dnglab 0.7.2 matched neither form, and left it unsettled
  (`docs/oracle-contract.md:148`); its test-only writer refuses such rows.
- **Why it hid:** every held uncompressed file has whole-byte rows, and the test packers
  pack each strip continuously, so their round trips agree with the reader.

### The reproduction (2026-12-02, `main` e7d8fbd)

Four fixtures were packed by hand from bit strings: each sample written MSB-first in
`bits` binary digits, each row zero-padded to a multiple of 8, the rows concatenated.
Nothing came from irradiance or its test packers. The samples were picked first. The
script, which only concatenates bit strings and writes a minimal monochrome
`LinearRaw` DNG around them, is in the notes folder (`spec-116-design-handpack.py.txt`).

| Fixture | Shape | Strip bytes (padded) | Strip bytes (continuous) |
|---|---|---|---|
| P | 14-bit, 5 × 2, one strip | 18 | 18 |
| P4 | 14-bit, 5 × 4, `RowsPerStrip` 2 | 18, 18 | 18, 18 |
| Q | 12-bit, 3 × 4, one strip | 20 | 18 |
| R | 12-bit, 3 × 5, `RowsPerStrip` 2 (final strip 1 row) | 10, 10, 5 | 9, 9, 5 |

A 14-bit row of 5 samples is 70 bits and pads to 9 bytes (2 unused bits). A 12-bit row
of 3 samples is 36 bits and pads to 5 bytes (4 unused bits).

**The bytes (padded, TIFF 6.0):**

```
P   strip 0:  00 04 00 20 00 C0 04 00 14  FF FE 00 05 55 4A AA 04 00
P4  strip 0:  as P
    strip 1:  00 24 00 80 01 C0 06 00 14  40 00 00 1C 00 00 03 AA A8
Q   strip 0:  12 34 56 78 90  AB CD EF 00 10  FF F8 00 7F F0  01 00 20 03 00
R   strip 0:  12 34 56 78 90  AB CD EF 00 10
    strip 1:  FF F8 00 7F F0  01 00 20 03 00
    strip 2:  0F 0F 0F 5A 50
```

**The bytes (continuous, the old form):**

```
P   strip 0:  00 04 00 20 00 C0 04 00 17 FF F8 00 15 55 2A A8 10 00
Q   strip 0:  12 34 56 78 9A BC DE F0 01 FF F8 00 7F F0 10 02 00 30
R   strip 0:  12 34 56 78 9A BC DE F0 01
    strip 1:  FF F8 00 7F F0 10 02 00 30
    strip 2:  0F 0F 0F 5A 50
```

Worked check, P row 0 (1, 2, 3, 4, 5): `00000000000001 00000000000010 00000000000011
00000000000100 00000000000101` plus `00` is `00 04 00 20 00 C0 04 00 14`. Row 1 (16383,
8192, 5461, 2730, 256): `11111111111111 10000000000000 01010101010101 00101010101010
00000100000000` plus `00` is `FF FE 00 05 55 4A AA 04 00`. Q row 0 (0x123, 0x456,
0x789) plus `0000` is `12 34 56 78 90`.

**The expected samples (row-major):**

- **P:** `1 2 3 4 5 / 16383 8192 5461 2730 256`
- **P4:** P's rows, then `9 8 7 6 5 / 4096 1 12288 3 10922`
- **Q:** `291 1110 1929 / 2748 3567 1 / 4095 2048 2047 / 16 32 48`
- **R:** Q's rows, then `240 3855 1445`

**What `main` does** (`validate`, `unpack_into`, and `units` at band 1 with
`unpack_unit_into` on each unit; the probe is `spec-116-design-probe.rs.txt`):

| Fixture (padded) | `main` |
|---|---|
| P | `Ok`, row 1 = **`4095 14336 1365 4778 8256`**. Silent wrong pixels. |
| P4 | `Ok`, row 1 as P, row 3 = **`1024 0 7168 0 15018`**. Silent, on both strips and on every unit. |
| Q | `Err(PackedSizeMismatch { expected_bits: 144, strip_bits: 160 })` from all three entry points |
| R | `Err(PackedSizeMismatch { expected_bits: 72, strip_bits: 80 })` (strip 0) |

`main`'s P row 1 starts two bits early: its first sample is bits 70 to 83, `00` then
twelve `1`s, which is 4095. That is the value worked by hand before running it.

**Independent oracle.** Adobe `dng_validate` 1.7.1 (`-1`, stage 1) decodes all four
padded fixtures to exactly the expected samples. On the continuous forms it reports
"File format is invalid" for Q, and reads P, P4 and R by the row-padded rule (P row 1
comes out `16382 1 5460 10920 1024`). So the SDK reads rows padded and does not read the
continuous form. It is a local cross-check only, never in a test or CI.

**When the error is silent.** The two forms have the same byte count only when
`ceil(rows × width × bits / 8) = rows × ceil(width × bits / 8)`. A search over 12 and
14 bits, widths 1 to 399 and 2 to 63 rows found exactly two cases: 14-bit with
`width ≡ 1 (mod 4)` (two unused bits a row) in a strip of 2 or 3 rows. Every other strip
of two or more rows whose row is not whole bytes is falsely refused. A one-row strip is
the same in both forms.

**Prototype.** A scratch patch of the change below (three edits in `src/plane.rs`, never
committed) decodes P, P4, Q and R to the expected samples through all three entry
points and through units at band 1, and refuses continuous Q and R. Its full suite run
failed exactly the eight tests listed under "Moved assertions", and nothing else
(1,123 passed). The patch is `spec-116-design-prototype.diff.txt`.

### The corpus (`IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`)

Seven of the 17 files are uncompressed: the Canon 5D Mark III (16-bit), the M Monochrom
(16-bit), the Nikon D300S (16-bit, 12 strips), the Q2 and the three Q2 Monochroms
(14-bit × 8424, so 117,936 bits = 14,742 bytes a row). Every one has whole-byte rows.
The other ten are Compression 7 (the Pixels tiled, the rest one strip) or the PEF.
`unpack_into` FNV-1a digests of the seven are identical on `main` and on the prototype
(`spec-116-design-corpus-digests.txt`). **No held file's output changes.**

### `DEVELOP_VERSION`

The fix changes the develop output of a conforming uncompressed DNG whose sub-byte rows
are not whole bytes and whose strips hold two or three rows (the silent case), and turns
a false refusal into output for the rest. SPEC-115 bumped `DEVELOP_VERSION` to `"9"` as
STAGE-042's one bump (`src/lib.rs:212`), and no release has been cut since: the last tag,
`v0.2.7` (2026-11-25), predates SPEC-115's design commit `0fe35b3`. **This spec reuses
`"9"`** and adds one sentence to its paragraph (`src/lib.rs:197`). (Q3.)

### Open questions for the maintainer

The design recommends the first option in each. The build follows the answers recorded
here and in the timeline.

- **Q1. Error surface.** Reuse `Error::PackedSizeMismatch` with `expected_bits`
  redefined as the padded size (`rows × ceil(width × bits / 8) × 8`), or add a new
  variant for a strip that looks continuous? The design recommends reuse: the byte count
  cannot tell a continuous strip from any other wrong count, and the redefinition is
  identical for whole-byte rows, so no held file's error changes. A new variant would be
  additive (`Error` is `#[non_exhaustive]`) but would also touch DEC-051's table.
- **Q2. Behaviour change.** A file in the continuous form is refused, or in the
  equal-size case read by TIFF's rule. `units()` yields more units for such planes (one
  per band, not one per strip). Accept? The alternative is to keep accepting the
  continuous form where only its count matches (DEC-097 Option B), which the design
  rejects: it blesses a form no writer is known to produce and cannot be decided in
  the silent case.
- **Q3. `DEVELOP_VERSION`.** Ride SPEC-115's unreleased `"9"`, as the stage's Design
  Notes say, or bump to `"10"`? The design recommends riding `"9"`.
- **Q4. Tiles and the test writer.** Leave `UnsupportedTileRowBits` and the test-only
  writer's `RowNotWholeBytes` refusal as they are? TIFF 6.0 §15 requires `TileWidth` to be
  a multiple of 16, so a conforming tile row is always whole bytes and the tile refusal
  only meets non-conforming files. The design recommends leaving both. Lifting either is
  a follow-up, not this spec.

**Answered at build (2026-12-02):** the maintainer answered all four YES, each the
design's recommendation. (Q1) `PackedSizeMismatch` is reused, its `expected_bits` the
padded size; no new variant, so DEC-051's table is unchanged. (Q2) The behaviour change is
accepted: the continuous form is refused when its size differs and read by the per-row
rule when the sizes match, and `units()` yields more units for such planes. (Q3) The spec
rides SPEC-115's unreleased `DEVELOP_VERSION` `"9"`, with no bump to `"10"`; the
CHANGELOG's `[Unreleased]` entry says this spec changes output under `"9"`. (Q4) The tile
refusal (`UnsupportedTileRowBits`) and the test writer's `RowNotWholeBytes` refusal are
unchanged.

## Goal

An uncompressed 12- or 14-bit strip plane whose rows are not whole bytes decodes as TIFF
6.0 says, each row starting on a byte, through `validate`, `unpack_into`, `units` and
`unpack_unit_into` alike. A strip whose byte count is not its padded size is refused
with `PackedSizeMismatch`, whose `expected_bits` is the padded size.

## Inputs

- **Files to read:**
  - `src/plane.rs`: the module docs (1-160), `BitReader` and `unpack_bitstream`
    (200-366), `Plan` and `Units` (655-930), `StripWalk` (1170-1320), `check_strips`
    (1320-1381), `decode_unit` (1696-1810) and the test module from 2000.
  - `src/lib.rs`: `PackedSizeMismatch` (615-626), its `Display` (1531-1540) and
    `DEVELOP_VERSION` (160-212).
  - `examples/fuzz-seeds.rs`: `unit_seeds` and `strips_seed` (398-490).
  - DEC-097, DEC-008, DEC-063, DEC-064, DEC-056.
- **Related code paths:** `src/ifd.rs:1064-1079` (`packed_bits` and its doc),
  `src/bin/irr.rs:240-251` (the layer-0 line), `docs/oracle-contract.md:148-160`.

## Outputs

- **Files modified:**
  - `src/plane.rs`: the three code sites S1 to S3 below, the removal of the uncompressed
    whole-strip unit, and the docs D1 to D6.
  - `src/lib.rs`: `PackedSizeMismatch`'s field docs and `Display`, and one sentence in
    the `"9"` paragraph. `DEVELOP_VERSION` stays `"9"`.
  - `src/ifd.rs` (`packed_bits` doc only) and `src/bin/irr.rs` (layer-0 line).
  - The four test files T1 to T4, and the new test file below.
  - `examples/fuzz-seeds.rs` and `fuzz/seeds/plane/` (AC8).
  - `docs/oracle-contract.md:148-160` and `CHANGELOG.md` (`[Unreleased]`, "Fixed").
- **Files created:** `tests/plane_row_padding.rs`.
- **New public items:** none. **Changed public behaviour:** the strip size check,
  the decoded pixels in the silent case, `PackedSizeMismatch`'s `expected_bits` for rows
  that are not whole bytes, and the unit count of such planes.
- **New flags or options:** none.

### Site map: every place the continuous assumption lives (`main` e7d8fbd)

**Production code:**

| # | Where | Today | Becomes |
|---|---|---|---|
| S1 | `src/plane.rs:1277` `StripWalk::span` | `expected_bytes = ceil(rows × width × bits / 8)` | `rows × ceil(width × bits / 8)`; the error's `expected_bits` is that times 8 |
| S2 | `src/plane.rs:1350` `check_strips` undershoot | `expected_bits: sensor.packed_bits()`, `covered_bits = rows × width × bits` | both padded: `height × row_bytes × 8` and `row_start × row_bytes × 8` |
| S3 | `src/plane.rs:727` `Plan::new` | `whole_byte_rows = width × bits % 8 == 0` | every uncompressed strip yields bands; the field and the `false` arms at `:787` and `:853` serve Compression 7 only |
| S4 | `src/plane.rs:1737` `decode_unit`, `StripBand` arm | `row_bytes = width × bits / 8` (floor); the band is one stream | `row_bytes = ceil(width × bits / 8)`; when a row is not whole bytes, each row is unpacked from its own `row_bytes` slice into its own `width` samples |
| S5 | `src/plane.rs:1756` `decode_unit`, uncompressed `Strip` arm | the whole strip as one stream | unreachable for uncompressed strips; remove the arm (or let `yields` reject it), so `_ => Err(mismatch)` covers it |
| S6 | `src/plane.rs:762` `Plan::yields` | an uncompressed `Strip` unit is valid when rows are not whole bytes | invalid: only bands are units of an uncompressed strip plane |

Not changed: `unpack_bitstream`, `BitReader`, `unpack_groups12/14` and
`unpack_byte_aligned` are called per row on whole slices, so they need no change.
The tile path (`decode_tile_row`, `src/plane.rs:1873-1900`) already unpacks row by row,
and `check_tile_rows` (`:1594`) keeps refusing tile rows that are not whole bytes (Q4).
The partial final strip needs no special case: S1 uses the strip's own `rows`
(`StripWalk::span` already computes `rows = min(RowsPerStrip, remaining)`), and fixture
R pins it.

**Docs (no behaviour):**

| # | Where | Becomes |
|---|---|---|
| D1 | `src/plane.rs:14-20` (module, Strips), `:57-63` (Units), `:975-976` (`units` table) | each row starts on a byte; every uncompressed strip splits into bands |
| D2 | `src/plane.rs:140-146` (`DEC-008`'s two paths) and `:210-213` (`BitReader`) | the stream is one row, not one strip |
| D3 | `src/plane.rs:329-338` (`unpack_bitstream`) | drop "Groups may straddle rows: the stream is continuous"; the caller hands it one row, or a band of whole-byte rows |
| D4 | `src/plane.rs:553-564` (`unpack_into` errors) and `:1725-1727`, `:1752-1753` | "rounded up to a byte" becomes "each row rounded up to a byte" |
| D5 | `src/lib.rs:615-626` and `:1537` | `expected_bits` is the padded size; the message says the padded size, not `width x height x bits_per_sample` |
| D6 | `src/ifd.rs:1064-1071`, `src/bin/irr.rs:240-251`, `docs/oracle-contract.md:148-160` | `packed_bits` is the unpadded product, equal to the strip bytes × 8 only for whole-byte rows; the oracle note says settled for strips by DEC-097, still refused for tiles |

**Test helpers and fixtures that encode the continuous form** (each found by the
prototype's suite run, so the list is measured, not guessed):

| # | Where | Today | Becomes |
|---|---|---|---|
| T1 | `tests/plane_groups.rs:168-188` `strip_plane` | `pack_msb` over each strip's samples | `pack_msb` over each row, rows concatenated per strip. `pack_msb` itself is right and stays (it is a per-sample MSB packer) |
| T2 | `tests/plane_units.rs:194-210` `uncompressed` | `pack` over each strip | `pack` over each row |
| T3 | `tests/plane_validate.rs:196-210` `uncompressed` | `pack` over each strip | `pack` over each row |
| T4 | `tests/plane_units_alloc.rs:214` `odd12` | one 15-byte strip for 12-bit 5 × 2 | 16 bytes (2 rows × 8) |
| F1 | `examples/fuzz-seeds.rs:454-490` `strips_seed` | `pack` over each strip | `pack` over each row |

**Checked and unchanged:**

- `tests/plane_unpack.rs:671` `pack_msb` and `:770`: one row per strip (width 2,
  `RowsPerStrip` 1), so both forms are the same bytes.
- `tests/determinism.rs:224` `pack_msb`: its fixtures' rows are whole bytes.
- `tests/support/dng_writer.rs:495` `pack_row`: refuses rows that are not whole bytes
  (`WriteError::RowNotWholeBytes`), so it never encodes either form (Q4).
- `src/plane.rs` and `src/ifd.rs` test modules: green on the prototype. The `ifd.rs`
  multi-strip DSL tests use whole-byte rows or one-row strips.
- Every other `fuzz/seeds/plane/` file: its rows are whole bytes or one row a strip,
  except the one named in AC8.

## Acceptance Criteria

- [x] **AC1. P and P4 decode as TIFF says.** Through `validate` (`Ok(10)`, `Ok(20)`),
  `unpack_into`, and `units` at bands 1, 2 and `u32::MAX` with `unpack_unit_into` on each
  unit in reverse order, P and P4 give exactly their expected samples. On `main`, P row 1
  is `4095 14336 1365 4778 8256` and P4 row 3 is `1024 0 7168 0 15018`.
- [x] **AC2. Q decodes.** All three entry points give Q's expected samples. On `main`
  each returns `PackedSizeMismatch { expected_bits: 144, strip_bits: 160 }`.
- [x] **AC3. R, the partial final strip.** All three entry points give R's samples. At
  band 1 the units are `(0,1) (1,1) (2,1) (3,1) (4,1)`; at band 2, `(0,2) (2,2) (4,1)`;
  at `u32::MAX`, the three strips. On `main`, `PackedSizeMismatch { expected_bits: 72,
  strip_bits: 80 }`.
- [x] **AC4. The continuous form.** Continuous Q is refused by all three entry points
  with `PackedSizeMismatch { expected_bits: 160, strip_bits: 144 }`, and continuous R with
  `{ expected_bits: 80, strip_bits: 72 }`, with a sentinel-filled `dst` unchanged.
  Continuous P decodes `Ok` to `1 2 3 4 5 / 16382 1 5460 10920 1024`: the equal-size case
  is read by TIFF's rule, as the SDK reads it. That assertion pins DEC-097's "never
  valid, undetectable when equal" and must name DEC-097 in its message.
- [x] **AC5. Whole-byte rows are unchanged.** Every existing test whose rows are whole
  bytes passes untouched. The corpus digests (AC9) do not move.
- [x] **AC6. The error's surface.** `PackedSizeMismatch`'s field docs and `Display` say
  the padded size. Its `ErrorKind` is unchanged. A unit test checks the `Display` of
  continuous Q's error contains `160` and `144`.
- [x] **AC7. Moved assertions.** Every assertion in "Moved assertions" is moved as listed
  and green.
- [x] **AC8. The fuzz seeds.** `strips_seed` packs per row. `cargo run --example
  fuzz-seeds` changes exactly one file in `fuzz/seeds/plane/`:
  `units-whole-strips-12bit-odd-width.tiff` is removed and
  `units-strip-bands-12bit-odd-width.tiff` added (the same 5 × 6 12-bit plane, strips of
  2 rows, now 16 bytes each). `git status` shows only those two paths. The `plane` fuzz
  target runs at least 10 minutes with zero crashes. Its header comment that names unit
  kinds is updated.
- [x] **AC9. The corpus is unchanged.** `just test` with the corpus set passes with every
  tier-B test running; state the count. The seven uncompressed files' `unpack_into`
  digests equal the design's (`spec-116-design-corpus-digests.txt`).
- [x] **AC10. `DEVELOP_VERSION` stays `"9"`.** One sentence is added to its `"9"`
  paragraph naming SPEC-116 and DEC-097. CHANGELOG `[Unreleased]` gets a "Fixed" entry
  that names the output change, the newly accepted planes, the refusal of the continuous
  form and the changed unit count.
- [x] **AC11. Mutants.** Every pre-registered mutant below is shown red by its named test,
  in a scratch copy.
- [x] **AC12. Gates.** `just test` (never pass it `--all-features`), `just lint-ci`,
  `just fmt-check`, `just doc-check`, `just lint-no-allow`, `just wasm-check`,
  `just validate`, `just cost-audit` and `just decisions-audit`.

No numeric tolerance is involved: every check is exact equality of `u16` samples, a unit
list, or a typed error with its fields.

## Failing Tests

All new tests go in `tests/plane_row_padding.rs`. The strip bytes are `const` arrays
copied from Context, with a comment per row giving its samples. They must not be built
by `pack_msb`, `pack`, `strips_seed`, the DNG writer or any packer in the crate or its
tests. Wrap them with the existing tier-A TIFF support (`tests/support/tiff.rs`, as
`tests/plane_units.rs`'s `Dng` does). `Error` has no `PartialEq`, so match with
`matches!`.

- **`packed_rows_pad_to_a_byte_silent_case`:** AC1. On `main` it fails at P index 5
  (4095 against 16383).
- **`packed_rows_pad_to_a_byte_size_case`:** AC2. On `main`, `validate` returns
  `PackedSizeMismatch { 144, 160 }`.
- **`packed_rows_pad_to_a_byte_partial_final_strip`:** AC3. On `main`,
  `PackedSizeMismatch { 72, 80 }`.
- **`the_continuous_strip_form_is_never_valid`:** AC4. On `main`, continuous Q and R
  decode `Ok` and continuous P gives P's expected samples, so all three asserts fail.
- **`packed_size_mismatch_reports_the_padded_size`:** AC6. On `main`, continuous Q is
  `Ok`, so there is no error to inspect.
- The moved tests below are green after the change.

### Rule-clause map (TIFF 6.0 and DEC-097 → test → the path where the clause changes output)

| Clause | Test and the point where right and wrong differ |
|---|---|
| each row starts on a byte, strip unpack (`unpack_into`, band `u32::MAX`) | AC1: P index 5 (16383 against 4095) |
| the same, multi-strip | AC1: P4 strip 1, index 15 (4096 against 1024) |
| the same, through units below a strip (S4's per-row loop) | AC1 at band 1 and band 2; AC3 at band 1 and 2 |
| the row stride is `ceil`, not floor (S4) | AC1 P at band 1: unit 1 starts at byte 9 (floor gives 8) |
| the strip size is `rows × row_bytes` (S1) | AC2 (Q, 20 bytes), AC3 (R strips 0 and 1) |
| the strip's own rows, for a partial final strip (S1) | AC3: R strip 2 is 5 bytes (`RowsPerStrip × row_bytes` would be 10) |
| the plane undershoot uses the padded size (S2) | fixture U: R's two padded 10-byte strips under `ImageLength` 5 and `RowsPerStrip` 2, so they cover 4 of 5 rows: `PackedSizeMismatch { expected_bits: 200, strip_bits: 160 }` (add to `packed_size_mismatch_reports_the_padded_size`). On `main` U is refused at strip 0 with `{ 72, 80 }`; with S1 fixed but S2 not, `{ 180, 144 }` |
| every uncompressed strip yields bands (S3, S6) | AC3's unit lists; moved `unit_counts_and_coverage` |
| the continuous form is refused when its size differs | AC4: continuous Q and R |
| the continuous form is read by TIFF's rule when its size is equal | AC4: continuous P |
| `expected_bits` is the padded size | AC4's fields; AC6 |
| whole-byte rows are unchanged | AC5, AC9 |

**Every fixture distinguishes.** P and P4 are the only shapes where the two forms have
the same size, so they are the only ones that show wrong pixels. Q and R show the size
rule. P's band-1 unit 1 is where a floor stride (8) and a ceil stride (9) differ. R's
final strip is where a strip's own rows and `RowsPerStrip` differ.

### Pre-registered mutants (each in a scratch copy, never on the branch)

| # | Mutant | Must turn red |
|---|---|---|
| M1 | S1 back to `ceil(rows × width × bits / 8)` | AC2, AC3 (and AC4: continuous Q accepted) |
| M2 | S1 with a floor row size (`width × bits / 8`) | AC1 (P refused, 16 against 18), AC2 |
| M3 | S1 with `RowsPerStrip` in place of the strip's own rows | AC3 (R strip 2) |
| M4 | S3 back to the `width × bits % 8` test (whole strips, continuous decode) | AC1, AC3's unit lists |
| M5 | S4 with a floor stride | AC1 at band 1 (P unit 1) |
| M6 | S4 without the per-row loop: the band read as one stream | AC1 at band `u32::MAX` (P index 5) |
| M7 | the error's `expected_bits` left unpadded (`rows × width × bits`) | AC4's fields, AC6 |
| M8 | S2 left unpadded | the S2 row of `packed_size_mismatch_reports_the_padded_size` |
| M9 | T1's `strip_plane` back to per-strip packing | `packed_strips_round_trip_on_every_residue` (it then disagrees with the fixed reader) |

### Moved assertions (pre-approved; the prototype's run found exactly these eight)

| Where (`main` e7d8fbd) | Today | Becomes |
|---|---|---|
| `tests/plane_groups.rs:225` `packed_strips_round_trip_on_every_residue` and `:249` `packed_bands_round_trip_on_every_residue` | strips packed continuously (T1) | the same loops over T1's per-row packing. The band test's doc ("a band of a strip whose rows are whole bytes starts mid-strip") covers every width now |
| `tests/plane_units.rs` `units_assemble_in_any_order_on_tier_a_layouts`, `wrong_length_band_is_refused_before_any_write` (the `ac2_layouts` 12-bit 5 × 7 case, `:371-379`) | continuous strips, "the whole-strip fallback" | per-row strips (T2); the comment says they split into bands |
| `tests/plane_units.rs` `unit_counts_and_coverage` (`:625-627`, `:642-646`) | `odd12` (5 × 7, `RowsPerStrip` 3) yields 3 units at band 1 and at MAX; units are exactly the strips | 7 units at band 1, 3 at MAX; at band 1 the rows are `(0,1)…(6,1)`. Keep the "exactly the strips" check at band MAX |
| `tests/plane_units.rs` `foreign_unit_is_a_typed_mismatch_before_any_write` (`:1016-1018`) | "whole strip onto bands" and back, with an uncompressed odd-width plane | drop the two uncompressed whole-strip cases (no such unit exists now); the Compression-7 whole-strip case at `:1020` stays and covers the kind |
| `tests/plane_units_alloc.rs:214` and `:251`, used by `units_and_unit_decode_allocate_nothing` (`:318`) | `odd12` 15 bytes, flagged as whole strips | 16 bytes (T4), flagged as bands |
| `tests/plane_validate.rs:269` `validate_ok_n_matches_pixel_count` | continuous strips for `(5, 7)` at 12 and 14 bits | per-row strips (T3) |
| `examples/fuzz-seeds.rs:440-445` | `units-whole-strips-12bit-odd-width` | `units-strip-bands-12bit-odd-width` (AC8) |

### Claims about existing code (all at `main` e7d8fbd)

- `StripWalk::span` computes `rows = min(rows_per_strip, height − row_start)` before the
  size check (`src/plane.rs:1255-1256`), so S1 can use `rows` directly.
- `decode_unit`'s `StripBand` arm slices the strip at `row_in_strip × row_bytes` and
  `row_count × row_bytes` (`src/plane.rs:1746-1749`); only `row_bytes` and the decode
  of the slice change.
- `unpack_bitstream` starts at byte 0 of the slice it is handed and decodes
  `dst.len()` samples (`src/plane.rs:339-366`), so a per-row call needs no new kernel.
- `unpack_into` iterates `Units::new(sensor, plan, u32::MAX)` through the same
  `decode_unit` (`src/plane.rs:619-628`), so S3 and S4 cover the whole-plane path too.
- `Error` is `#[non_exhaustive]` (`src/lib.rs:351`). `PackedSizeMismatch` is at
  `src/lib.rs:621` and its `Display` at `:1531`.

## Non-Goals

- Any other STAGE-042 finding.
- Supporting the continuous form, behind a flag or otherwise (DEC-097).
- Tile rows that are not whole bytes, and lifting the test-only writer's refusal (Q4).
- Bit depths outside `SUPPORTED_BITS`, Compression 7, and the 8- and 16-bit paths.
- Performance. No held file has rows that are not whole bytes, so the per-row loop runs
  on no held file. No perf-bench is required.

## Notes for the Implementer

- Write the fixtures from the bytes in Context. Do not regenerate them. Their whole
  value is that no code in this crate produced them.
- Order of work: the new tests (red on `main`), then S1 to S6, then the docs, then the
  moved tests and the seed.
- Keep the whole-byte path a single `unpack_packed` over the band, as today. The per-row
  loop is only for rows that are not whole bytes, so held files take the same code.
- The SDK cross-check is done. Do not add it to any test or CI job.
- No `-PB` file or pixel derived from one, anywhere.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Read an external oracle's refusal as closely as its agreement. The design took
   `dng_validate`'s "File format is invalid" on continuous Q as the SDK refusing the
   continuous form; the verify showed it was an end-of-file overrun, because the SDK
   ignores `StripByteCounts`. Placing a fixture's strips before the IFD would have shown
   that at design. And, as SPEC-115 found, the bug hid because every test packer encoded
   the reader's own rule; the hand-packed fixtures found it at once.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-097` is accepted, with an "Accepted at the SPEC-116 ship" section (the SDK's
   real behaviour, the verify's measurements, the band upper-bound pin), and its Context
   sentence on the SDK is corrected. SPEC-028's provenance row carries an amended-by-DEC-097
   line. No template or constraint change. The estimate signal
   (`token-estimate-undershoots-corpus-probing-specs`) records this spec's result.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. Lifting the tile-row refusal and the test writer's `RowNotWholeBytes` stay
   possible follow-ups (Q4, non-goals), with no file needing either. All three verify
   notes were closed here.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — design
   *(The defect itself escaped into `main` and was found by an external review; within
   this spec's cycles the design reproduced and pinned it. The worst in-cycle slip, an
   unlisted moved assertion, was caught at build.)*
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
   — Before, a 12- or 14-bit uncompressed strip whose rows are not whole bytes was read as
   one continuous bitstream: 232 of the verify's random planes decoded silently wrong and
   605 were falsely refused; now all 2,795 decode as TIFF 6.0 says, `dng_validate` agrees
   on 36 of 36, the continuous form is refused or read by the per-row rule, and no held
   file's output moves.

## Follow-ups

Raised in HANDOFF-234 (verify), numbered as the verify numbered them. HANDOFF-233 (build)
raised none new. Nothing in the shipped code is open.

| id | finding | disposition |
|---|---|---|
| `N-1` | Stale doc comments still state the continuous or unpadded rule: `RowNotWholeBytes` in `tests/support/dng_writer.rs`, the layer-0 check's description in `tests/plane_unpack.rs`, SPEC-028's row in `docs/provenance-ledger.md` | `fixed` — the writer's reason now says it does not encode padded rows (refusal kept, Q4); the layer-0 fixture doc, heading and comments say the padded size; SPEC-028's row gains an amended-by-DEC-097 line |
| `N-2` | `docs/oracle-contract.md` says `dng_validate` reads the continuous form by the row-padded rule "or refuses it"; the SDK ignores `StripByteCounts` and reads padded rows from each strip's offset, and its one refusal was an end-of-file overrun | `fixed` — `docs/oracle-contract.md` corrected; the same sentence in DEC-097's Context corrected, and the acceptance section records the 40 of 40 continuous-plane measurement |
| `N-3` | Nothing pins `Plan::yields`'s band upper bound; the verify's mutant V6 (a band one row past its strip accepted) survived | `fixed` — `tests/plane_units.rs` `foreign_unit_is_a_typed_mismatch_before_any_write` adds a 4-row strip's band on a 3-row-strip plane, which must be `PlaneUnitMismatch`; red on V6 in a scratch copy, test code only |
