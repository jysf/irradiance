---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-118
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
  decisions: [DEC-099, DEC-075, DEC-073, DEC-051, DEC-090]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation, one-spec-per-pr]
  related_specs: [SPEC-061, SPEC-081, SPEC-094, SPEC-102, SPEC-115, SPEC-116, SPEC-117]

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
value_link: "the public writer declares a DNGBackwardVersion no lower than any mandatory opcode it carries (STAGE-042 finding 4)"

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
  tokens_estimate: 62000000       # design 20M + build 18M + verify 16M + ship 8M (S: about 60 production lines in one file plus docs, 11 new tests, 6 pre-approved moved assertions, a fuzz property and 4 seeds, 17 mutants; STAGE-042's three shipped specs totalled 58.8M, 59.0M and 60.0M in their front matter)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 17886233
      estimated_usd: 13.53
      duration_minutes: 16
      recorded_at: 2026-12-03
      notes: "Design in a side session started by the PROJ-006 orchestrator. A scratch probe crate on the public writer wrote hand-built opcode lists (R1 to R10) and read the version tags from IFD0's raw bytes. The same files went through Adobe dng_validate 1.7.1, as written and with the tags hand-patched, comparing stage-3 renders. The SDK writer, opcode list and reader sources were read for the version rule. A 16-DNG corpus opcode-header scan, and the six held mono files re-written on main and on a prototype, compared byte for byte. A scratch prototype with a full suite run, corpus and dng_validate set: 1,142 passed, the 6 pre-approved moves. Then DEC-099, this design, HANDOFF-237 and the build prompt. No repo source edited. A FLOOR measured just before the commit over transcript 38a253d8-863d-4cba-bf66-858a9149f446.jsonl (83 unique message.ids, all claude-opus-5-5, no subagents): input 165 + cache-creation 267,997 (all 1-hour) + cache-read 17,534,840 + output 83,231, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, PR and CI wait come after; the ship re-sums the whole transcript."
    - cycle: build
      handoff: HANDOFF-237
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 12125060
      estimated_usd: 9.07
      duration_minutes: 21
      recorded_at: 2026-12-03
      notes: "A FLOOR measured before the handback commit over transcript f466867e-1f18-443a-9294-d750796f5cc0.jsonl (61 unique message.ids, all claude-opus-5-5, no subagents): input 123 + cache-creation 191,758 (all 1-hour) + cache-read 11,884,784 + output 48,395, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit, push, PR and CI wait come after; the ship re-sums the whole transcript."
    - cycle: verify
      handoff: HANDOFF-238
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 13201180
      estimated_usd: 9.47
      duration_minutes: 22
      recorded_at: 2026-12-03
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 9f136f5c-3e5a-49de-81c2-5e263942bb71.jsonl (72 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 150 + cache-creation 184,260 (all 1-hour) + cache-read 12,970,979 + output 45,791, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI wait come after."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5416624
      estimated_usd: 4.49
      duration_minutes: 12
      recorded_at: 2026-12-03
      notes: "Ship in a side session started by the PROJ-006 orchestrator: the verify's N-1 fixed in AC11, the corpus bullet and HANDOFF-237 (offset 175, 0-based, which cmp -l prints as 176); N-2 fixed by one new tests/dng_write.rs case, list 3 [m 1.4.0.1, m 1.5.0.0] giving 1.5.0.0 / 1.5.0.0, shown red under the verify's V9 byte-order mutant in a scratch copy and green on the real code; N-3, N-5 and the SPEC-102 staleness (Q5) recorded as signals, N-4 closed; the onyx CHANGELOG note checked present; reflection, follow-ups, STAGE-042 backlog, the estimate signal, archive, brag; just test with the corpus 1,183 passed, 0 failed, 1 ignored, 17/17. The design, build and verify figures are their own recorded floors, not re-summed. A FLOOR measured before the ship commit over transcript b39728eb-214e-40a0-b585-fef62de1cf7b.jsonl (36 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 72 + cache-creation 136,948 (all 1-hour) + cache-read 5,260,008 + output 19,596, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, PR and CI wait come after."
  totals:
    tokens_total: 48629097
    estimated_usd: 36.56
    session_count: 4
shipped_at: 2026-12-03
---

# SPEC-118: the writer's versions cover every mandatory opcode

## Context

STAGE-042 (PROJ-006) fixes six findings from an external review of `main` at 7f0b584.
This spec is the fourth line of its backlog: finding 4, the review's item [3].

- **What is wrong.** `DEC-075` item 3 fixes `DNGVersion` at 1.4.0.0, and fixes
  `DNGBackwardVersion` at 1.3.0.0 whenever any opcode list is written (1.1.0.0
  otherwise). The writer applies it at `src/dng/write.rs:899-907`, and the
  constants are at `:455-458`. It never looks at what the opcodes declare. Only
  `OpcodeList1` is walked (`walk_list_1`, `:1162`), and only under a framing that
  cuts (`:858`). That walk reads the opcode IDs and never the versions or flags.
- **The standard.** DNG 1.7.1.0, ch. 7: each opcode header carries "the DNG
  specification version in which the opcode ID was defined", and flags bit 0 marks it
  optional. Appendix A, issue 7: "DNG writers should not set the DNGBackwardVersion to
  a version less than the DNG version for any opcode that is not marked optional".
  Issue 16: a required `WarpRectilinear2` (ID 14, DNG 1.6.0.0) means "the
  DNGBackwardVersion tag must be set to at least 1.6.0.0". Issues 12 to 15: features a
  reader may skip should not raise it.
- **Adobe's own writer** (SDK 1.7.1, `dng_image_writer.cpp`, around lines 7815 to
  7996) starts from `dngVersion` 1.4.0.0 and `dngBackwardVersion` 1.1.0.0. It raises
  the backward version by each list's highest non-optional opcode version
  (`dng_opcode_list.cpp` `MinVersion (false)`, around line 108), then sets
  `dngVersion = Max (dngVersion, dngBackwardVersion)`. Adobe's reader
  (`dng_opcodes.cpp` `AboutToApply`, around line 122) throws a bad-format error on a
  mandatory opcode newer than 1.7.1.0, with the comment "Somebody screwed up computing
  the DNGBackwardVersion".
- **Leica.** The three held Q2 Monochrom files carry a mandatory `WarpRectilinear`
  that declares 1.4.0.0, and Leica writes `DNGBackwardVersion` 1.3.0.0, so `DEC-075`
  item 3 copied the camera. The real hole is a mandatory opcode that needs more than
  1.4: today it is written under `DNGVersion` 1.4.0.0 and backward 1.3.0.0.

### The reproduction (2026-12-03, `main` 20c99f5)

A scratch crate on the public API (`spec-118-design-repro.rs.txt` in the notes folder)
wrote a 6 × 4 mono plane through `write_to_vec` at `FullSensor`, with the opcode lists
below built byte by byte from DNG 1.7.1.0 ch. 7. Each opcode is an ID, a version, flags,
a size and the parameters, all big-endian. `WarpRectilinear` (ID 1) and
`WarpRectilinear2` (ID 14) are identity warps with N = 1, at 68 and 176 parameter bytes.
`FixBadPixelsConstant` (ID 4) has 8 zero bytes. The probe read `DNGVersion` (50706) and
`DNGBackwardVersion` (50707) straight from IFD0's bytes, not through irradiance's
reader. The expected values are the rule in `DEC-099`: Appendix A issue 7 as Adobe's
writer applies it, with `DEC-075`'s 1.3 floor and a 1.7.1.0 ceiling.

| # | Lists (m = mandatory, o = optional) | Expected `DNGVersion` / backward | `main` |
|---|---|---|---|
| R1 | list 3: m ID 14 v1.6.0.0 | 1.6.0.0 / 1.6.0.0 | **1.4.0.0 / 1.3.0.0** |
| R2 | list 3: o ID 14 v1.6.0.0, then m ID 1 v1.4.0.0 (issue 16's pairing) | 1.4.0.0 / 1.4.0.0 | **1.4.0.0 / 1.3.0.0** |
| R3 | list 3: m ID 1 v1.4.0.0 (the Q2 Monochrom shape) | 1.4.0.0 / 1.4.0.0 | **1.4.0.0 / 1.3.0.0** |
| R4 | list 3: o ID 14 v1.6.0.0 only | 1.4.0.0 / 1.3.0.0 | 1.4.0.0 / 1.3.0.0 |
| R5 | list 1: m ID 4 v1.3.0.0 | 1.4.0.0 / 1.3.0.0 | 1.4.0.0 / 1.3.0.0 |
| R6 | list 1: m ID 4 declaring v1.5.0.0 | 1.5.0.0 / 1.5.0.0 | **1.4.0.0 / 1.3.0.0** |
| R7 | list 2: m ID 14 v1.6.0.0 | 1.6.0.0 / 1.6.0.0 | **1.4.0.0 / 1.3.0.0** |
| R8 | list 3: m ID 14 declaring v1.8.0.0 | refused, `UnsupportedOpcodeVersion { id: 14, version: 0x0108_0000 }` | **written, 1.4.0.0 / 1.3.0.0** |
| R9 | list 3: o ID 14 declaring v1.8.0.0 | 1.4.0.0 / 1.3.0.0 | 1.4.0.0 / 1.3.0.0 |
| R10 | no lists | 1.4.0.0 / 1.1.0.0 | 1.4.0.0 / 1.1.0.0 |

**Independent oracle (Adobe `dng_validate` 1.7.1, local only, never in a test or
CI).** Results are in `spec-118-design-sdk.txt`:
- every `main` output passes, except R8: "File format is invalid". The SDK accepts R8's
  versions, then reaches the mandatory 1.8 opcode and throws. So `main` writes a file
  that Adobe's reader accepts at first and then cannot read;
- R1 hand-patched to 1.6.0.0 / 1.6.0.0, R2 and R3 to 1.4.0.0 / 1.4.0.0, R6 to 1.5.0.0 /
  1.5.0.0 and R7 to 1.6.0.0 / 1.6.0.0 all pass with no warning. Their stage-3 renders
  are byte-identical to the unpatched files' renders: tags only, no pixels;
- R1 patched to 1.4.0.0 / 1.6.0.0 gives "Warning: DNGBackwardVersion > DNGVersion",
  which is why `DNGVersion` is raised too;
- R8 patched to 1.8.0.0 / 1.8.0.0 gives "DNGBackwardVersion (or DNGVersion) is too
  high", which is why a newer mandatory opcode is refused and not declared.

**Prototype.** A scratch patch of the change below, never committed
(`spec-118-design-prototype.diff.txt`), gives the Expected column on R1 to R10, and
`dng_validate` passes every output it writes. Its full suite with the corpus is in
"Moved assertions".

### The corpus (`IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`)

All 17 held files were scanned: 16 DNGs and the K-3 III `.PEF`, which the writer never
sees. The scan read every opcode header in each DNG's three lists
(`spec-118-design-corpus.txt`):

- **Mono files, which the writer writes today:**
  - the three Q2 Monochrom files (`L1021223`, `L1026016`, `L1026192`): list 1 has a
    mandatory ID 4 at 1.3.0.0, and list 3 a mandatory ID 1 at **1.4.0.0**. Their
    written backward version becomes 1.4.0.0, and `DNGVersion` stays 1.4.0.0;
  - the M Monochrom, Typ 246 and K-3 III Monochrome have no lists. They are unchanged
    at 1.4.0.0 / 1.1.0.0.
- **The re-writes, compared byte for byte with `main`'s** (the six mono files at all
  three framings, `spec-118-design-rewrite-compare.txt`):
  - each Q2 Monochrom output differs in **exactly one byte**: offset 175 (0-based;
    `cmp -l`, which counts from 1, prints it as 176), the backward version's minor,
    3 → 4;
  - the other nine outputs are identical;
  - no sample changes.
- **Colour files, which PROJ-007's CFA writer will write.** Every mandatory opcode is
  1.3.0.0, so none would change:
  - the Q2, Q3 and SL3 have list 1 ID 4 and list 3 ID 1, both mandatory at 1.3.0.0;
  - the three Pixels have four mandatory `GainMap`s at 1.3.0.0 in list 2, and an
    optional ID 1 in list 3;
  - the 5D3, M10, M11 and D300S have no lists.
- **`DEVELOP_VERSION` is not affected.** It stays `"9"`. It versions develop output
  (`src/lib.rs:160-220`), and this spec changes no decoded or developed pixel, only
  two written tags and which writer inputs are refused.

### PROJ-007 coordination (checked 2026-12-03)

- **No open PR, and no branch with PROJ-007 work on `src/dng/write.rs`.** The only
  remote branches whose history touches the file outside `main` are four stale
  verify bases (`claude/spec-061-verify-base`, `-081-`, `-082-`, `-094-`), all for
  shipped specs. `plan/proj-007-writer-considerations` touches only PROJ-007's brief
  and stage docs.
- **SPEC-102** (PROJ-007's CFA plane core) has its design merged (PR 384). Its build
  has not started, and SPEC-103 to SPEC-106 are outlines. SPEC-102 plans to edit the
  same region of `plan`:
  - `DEC-090` item 4 empties list 1's allow-list on a CFA write whose `ActiveArea`
    origin is odd;
  - its text assumes the versions "stay as `DEC-075` §3";
  - its AC1 pins "mono outputs byte-identical to 0.2.7"
    (`ac1_mono_outputs_are_byte_identical_to_0_2_7`,
    `ac1_held_mono_rewraps_are_byte_identical`).

  After this spec, the oracle-2 "three lists" output and the Q2 Monochrom re-writes are
  no longer 0.2.7's bytes. SPEC-102's C1 to C3 CFA pins carry no opcode list, so they
  do not move.
- **How the build avoids conflicts:**
  - this spec lands first, while SPEC-102's build has not started;
  - the walk takes the allow-list as an argument (`DEC-099` item 5), so `DEC-090`
    item 4 becomes one argument at one call site, not a second walk;
  - the version rule reads only the lists, so a CFA write inherits it unchanged.

  This spec edits no PROJ-007 file. Q5 asks the orchestrator to re-base SPEC-102's
  "byte-identical to 0.2.7" pins on `main` after this spec, before SPEC-102's build.

### Open questions for the maintainer

The design recommends the first option in each. The build follows the answers recorded
here and in the timeline.

- **Q1. Raise or refuse.** Raise both versions to cover every mandatory opcode, up to
  1.7.1.0, and refuse only beyond it (`DEC-099`, the review's option (a))? Or keep
  `DNGVersion` 1.4.0.0 and refuse any mandatory opcode above 1.4 (option (b))? The
  design recommends raising:
  - it is Appendix A's rule and Adobe's own writer's;
  - (b) refuses correct files, such as a mandatory `WarpRectilinear2`;
  - (b) would still have to raise the Q2 Monochrom's backward version to 1.4.0.0.
- **Q2. The Q2 Monochrom's backward version.** Write 1.4.0.0, as issue 7 requires,
  not the camera's 1.3.0.0? The design recommends 1.4.0.0. Leica's 1.3.0.0 is below the
  floor issue 7 sets, a DNG 1.3 reader could not apply the warp anyway, and every
  reader that can still reads the file. Only one byte of each re-write changes.
- **Q3. The ceiling's error.** Reuse `Error::UnsupportedOpcodeVersion { id, version }`
  (`ErrorKind::Unsupported`), rewording its docs and `Display` from "this reader" to
  "irradiance"? Or add a writer-only variant that also names the list? The design
  recommends reuse: it is the same fact, irradiance's develop refuses the same opcode,
  and `Error` stays at 84 variants. A new variant would be the 85th, classified
  `Unsupported` (34 `Corrupt` unchanged), with a row in `DEC-051`'s table and a case in
  `tests/error_kind.rs`.
- **Q4. Full sensor can now be refused.** `DEC-075`'s agreement with onyx
  (`monorail-000/DEC-078` §5) says "full sensor always stays available". After this
  spec, full sensor is refused for a malformed list (any of the three) and for a
  mandatory opcode newer than 1.7.1.0. Both inputs also fail irradiance's own develop.
  Accept that, and tell onyx through the usual channel? The design recommends yes. The
  alternative, copying an unreadable list and guessing its version, writes a file whose
  versions may be wrong.
- **Q5. SPEC-102's pins (PROJ-007).** Should the orchestrator, not this spec, re-word
  SPEC-102's AC1 from "byte-identical to 0.2.7" to "byte-identical to `main` at its
  build's base", and its "versions stay as `DEC-075` §3" to "as `DEC-099`", before
  SPEC-102's build? The design recommends yes, and recommends that this spec land
  first.

**Answered at build (2026-12-03):** the maintainer answered all five as the design
recommends. (Q1) Raise: `DNGBackwardVersion` is the highest of `DEC-075`'s floor and
every mandatory opcode's version across all three lists, and `DNGVersion` the higher of
1.4.0.0 and that. Optional opcodes raise neither. The ceiling is 1.7.1.0, and a mandatory
opcode above it is refused. (Q2) The Q2 Monochrom re-write's backward version becomes
1.4.0.0, not the camera's 1.3.0.0. (Q3) The ceiling reuses
`Error::UnsupportedOpcodeVersion` (`Unsupported`), its message saying "irradiance"
rather than "this reader"; no new variant, so `DEC-051`'s table is unchanged. (Q4)
Full-sensor writes can now be refused (a malformed list, or a mandatory opcode above
1.7.1.0), breaking `DEC-075`'s full-sensor-always-available promise; `DEC-099` and the
CHANGELOG say so plainly for downstream consumers (onyx). (Q5) This spec edits no
PROJ-007 file: SPEC-102's AC1 and its versions line become stale, and that is recorded
as a signal at this spec's ship. `DEC-099` is accepted at build on these answers, and
`DEC-075` item 3 carries its amended-by line.

## Goal

The public writer sets `DNGBackwardVersion` to at least the version of every mandatory
opcode in any of its three opcode lists, and `DNGVersion` to at least that, as DNG
Appendix A issue 7 and Adobe's writer do. It refuses a mandatory opcode newer than
1.7.1.0 with a typed error, and it changes no sample.

## Inputs

- **Files to read:**
  - `src/dng/write.rs`: the module docs (`:27-117`), the constants (`:453-476`),
    `plan` step 7 to the version choice (`:842-907`), the IFD0 entries (`:955-962`) and
    `walk_list_1` (`:1153-1198`).
  - `src/write_types.rs`: `MalformedOpcodeList` (`:142-148`).
  - `src/opcode.rs`: `FLAG_OPTIONAL` (`:355-356`) and `MAX_SUPPORTED_OPCODE_VERSION`
    (`:761-769`).
  - `src/lib.rs`: `Error::UnsupportedOpcodeVersion` (`:1194-1205`), its `Display`
    (`:1681-1688`) and its kind (`:2105`).
  - `tests/dng_write.rs`: the helpers (`list_1` to `list_3` `:103-116`, `ifd0_entries`
    `:129`, `assert_refused` `:421`), and the tests named in "Moved assertions".
  - `tests/support/opcode.rs` (`raw_opcode` `:15`, `opcode_list` `:31`), the fuzz
    target `fuzz/fuzz_targets/dng_write.rs`, `tests/support/dng_write_fuzz.rs`
    (`:146-148`) and `examples/fuzz-seeds.rs` (`:1599-1656`).
  - `DEC-099`, `DEC-075` (items 3, 5, 9 and the agreement), `DEC-073`, `DEC-051`, and
    `DEC-090` item 4 (PROJ-007's, read only).
- **External:** DNG 1.7.1.0 ch. 7 and Appendix A. The SDK reading is done; do not
  repeat it.

## Outputs

- **Files modified:**
  - `src/dng/write.rs`: sites W1 to W6 below, and the docs D1.
  - `src/write_types.rs`: D2.
  - `src/opcode.rs`: `MAX_SUPPORTED_OPCODE_VERSION` becomes `pub(crate)`, and its doc
    says the writer shares it (D3).
  - `src/lib.rs`: D4, the `UnsupportedOpcodeVersion` docs and `Display` ("irradiance",
    not "this reader").
  - `decisions/DEC-075-…md`: an amended-by-`DEC-099` line under item 3.
  - `CHANGELOG.md` (`[Unreleased]`): a "Fixed" entry naming the written-tag change and
    the two new refusals.
  - `tests/dng_write.rs`: the new tests, and the moved assertions below.
  - `fuzz/fuzz_targets/dng_write.rs`, `tests/support/dng_write_fuzz.rs`: property 5.
  - `examples/fuzz-seeds.rs`, and the four new seeds it regenerates into
    `fuzz/seeds/dng_write/`.
- **Files created:** none.
- **New public items:** none. No `Error` variant (Q3).
- **Changed public behaviour:**
  - the two version tags the writer emits;
  - two new refusals: a malformed list 2 or 3, or a malformed list 1 at full sensor,
    as `MalformedOpcodeList`; and a mandatory opcode newer than 1.7.1.0, as
    `UnsupportedOpcodeVersion`.
- **New flags or options:** none.

### Site map (`main` 20c99f5)

| # | Where | Today | Becomes |
|---|---|---|---|
| W1 | `src/dng/write.rs:1162` `walk_list_1` | list 1 only; reads ID and size; returns the first ID outside the allow-list | one walk for any list, taking the list number (for `MalformedOpcodeList { list }`) and the allow-list as arguments. It also reads version and flags. It returns the first ID outside the allow-list, the highest mandatory version, and the first mandatory opcode newer than `MAX_SUPPORTED_OPCODE_VERSION` as `(id, version)`. Its malformed rules are unchanged. |
| W2 | `:856-870` step 7, after the empty check | list 1 walked only under a cut | walk lists 1, 2, 3 in order at every framing; then the first too-new mandatory opcode, in list order, is `UnsupportedOpcodeVersion`; then, under a cut, list 1's first unlisted ID is `UnsupportedOpcodeForFraming` (as today) |
| W3 | `:899-907` | `backward` = 1.3.0.0 with any list, else 1.1.0.0 | `backward` = max(that floor, every walk's highest mandatory version), compared as a big-endian `u32` |
| W4 | `:959` | `Value::Bytes4(DNG_VERSION)` | max(`DNG_VERSION`, `backward`) |
| W5 | `:455-458` | three constants | kept as the floors; their docs cite `DEC-099` |
| W6 | `:474-476` `LIST_1_POSITION_INDEPENDENT` | read inside the walk | passed to the walk for list 1. Lists 2 and 3 pass an empty slice and ignore that result. |

`DEC-075` item 9 still holds: the walk allocates nothing (fixed-size results), as
today's does. `tests/dng_write_alloc.rs` proves it.

**Docs (no behaviour):**

| # | Where | Becomes |
|---|---|---|
| D1 | `src/dng/write.rs` module docs `:30-32` (the versions), `:83-86` (lists copied, list 1 walked), `:96-105` (the check order: the walk of all three lists, then the ceiling, then the cut), `:114-116` (provenance: Appendix A issues 7 and 16, not "1.3 for opcode lists") | `DEC-099`'s rule and order |
| D2 | `src/write_types.rs:142-144` ("Only `OpcodeList1` is walked, and only under a framing that cuts") | every list is walked, at every framing |
| D3 | `src/opcode.rs:761-769` | the writer refuses a mandatory opcode above this constant too |
| D4 | `src/lib.rs:1194-1198` and `:1685-1686` | "newer than irradiance supports"; returned by the reader and by the writer |

## Acceptance Criteria

All values are exact bytes or typed errors. No tolerance is involved.

- [ ] **AC1. Mandatory opcodes raise both versions.** Each of R1, R2, R3, R6 and R7,
  written at `FullSensor`, has exactly the Expected tags of the reproduction table,
  read from IFD0's raw entries (`ifd0_entries`). On `main` each gives 1.4.0.0 / 1.3.0.0.
- [ ] **AC2. The highest mandatory version wins, across and within lists.**
  - V1: list 1 m ID 4 v1.4.0.0, list 2 m ID 14 v1.6.0.0, list 3 m ID 1 v1.5.0.0 gives
    1.6.0.0 / 1.6.0.0.
  - V2: list 3 [m ID 14 v1.6.0.0, m ID 1 v1.4.0.0] gives 1.6.0.0 / 1.6.0.0.
  - V3: list 3 [m ID 1 v1.4.0.0, m ID 14 v1.6.0.0] gives 1.6.0.0 / 1.6.0.0.
  - V4: list 3 m ID 1 declaring 1.4.0.1 gives 1.4.0.1 / 1.4.0.1, since all four
    tiers count.
- [ ] **AC3. Only flags bit 0 makes an opcode optional.** V5: list 3 m ID 14 v1.6.0.0
  with flags 2 (skip-if-preview only) gives 1.6.0.0 / 1.6.0.0. V6: the same with
  flags 3 gives 1.4.0.0 / 1.3.0.0. R4 and R9 give 1.4.0.0 / 1.3.0.0. R4, R9 and V6 are
  green on `main` (controls).
- [ ] **AC4. The floors stay.** R10 gives 1.4.0.0 / 1.1.0.0. R5 gives 1.4.0.0 /
  1.3.0.0. V7 (list 3 m ID 1 declaring 1.2.0.0) gives 1.4.0.0 / 1.3.0.0. A count-0
  list (`00 00 00 00`) gives 1.4.0.0 / 1.3.0.0. All are green on `main`.
- [ ] **AC5. The ceiling.**
  - V8: m ID 14 declaring exactly 1.7.1.0 writes 1.7.1.0 / 1.7.1.0.
  - V9 (1.7.1.1) and R8 (1.8.0.0) are
    `Err(UnsupportedOpcodeVersion { id: 14, version })`, with the declared version,
    kind `Unsupported`.
  - Checked with `assert_refused` (`written_len`, `write_into` and `write_to_vec`
    agree), at every framing.
  - On `main`, V9 and R8 are written.
- [ ] **AC6. The first too-new mandatory opcode is reported.**
  - V10: list 2 m ID 9 declaring 1.8.0.0, and list 3 m ID 14 declaring 1.9.0.0, give
    `{ id: 9, version: 0x0108_0000 }`.
  - V11: list 3 [m ID 14 declaring 1.9.0.0, m ID 1 declaring 1.8.0.0] gives
    `{ id: 14, version: 0x0109_0000 }`.
- [ ] **AC7. Every list is walked, at every framing.** At each of the three framings
  (with `margin_area()`), `MalformedOpcodeList { list }` is returned, kind
  `CallerError`, through `assert_refused`, for:
  - list 2 = `FF FF FF` (no full count word);
  - list 3 = `00 00 00 01` + 15 bytes (a truncated header);
  - list 2 = `00 00 00 00 AB` (trailing bytes after the count);
  - list 1 = `00 00 00 02` + one well-formed ID 4 opcode, at `FullSensor`.

  On `main` all are written (list 1 only at `FullSensor`).
- [ ] **AC8. The check order.**
  - O1: list 1 m ID 4 declaring 1.8.0.0, and list 3 = `FF`, give
    `MalformedOpcodeList { list: 3 }`, because malformed comes before the ceiling.
  - O2: under `StandardCrop`, list 1 = [m ID 5 v1.3.0.0] and list 2 m ID 14 declaring
    1.8.0.0 give `UnsupportedOpcodeVersion { id: 14, .. }`, because the ceiling comes
    before the cut's allow-list.
  - O3: list 2 malformed and list 3 malformed give `{ list: 2 }`.
  - O4: an empty list 3 and a malformed list 1 give `EmptyOpcodeList { list: 3 }`, as
    today (SPEC-094).
- [ ] **AC9. The cut's allow-list is unchanged.**
  `opcode_list_1_allow_list_under_cutting_framings`'s ID 4 and ID 5 cases pass as
  today. A list 1 of [m ID 4 declaring 1.5.0.0] under `StandardCrop` writes 1.5.0.0 /
  1.5.0.0, so list 1's version counts under a cut too.
- [ ] **AC10. Tags only.** The oracle-2 output "FullSensor, masked, three lists"
  hashes to `c8346b2031f5f0b7321656ba00f98ee9`. The same bytes with the value of the
  50707 entry set back to `[1, 3, 0, 0]` hash to SPEC-081's pin
  `e5081b7db946fdc4461307e78b0ab592`. That entry's value is at offset 174, and only
  byte 175 changes, 4 → 3. The design checked both on the prototype. So the only byte
  that moved is the backward version's minor. For R1, R3 and V1, `read_back`'s samples
  equal the input plane.
- [ ] **AC11. The held mono re-writes** (tier B, in `tests/dng_write_corpus.rs`,
  skipping loudly without the corpus):
  - each Q2 Monochrom re-write at each framing has `DNGBackwardVersion` 1.4.0.0 and
    `DNGVersion` 1.4.0.0;
  - the M Monochrom, Typ 246 and K-3 III have 1.4.0.0 / 1.1.0.0;
  - the existing round-trip, `exiftool`, `dnglab` and env-gated `dng_validate` tests
    stay green (the prototype ran them, `dng_validate` included);
  - locally, the build compares every mono re-write with `main`'s byte for byte:
    exactly one byte differs for each Q2 Monochrom output (offset 175, 0-based: the
    50707 value's minor, 3 → 4), and none for the others. The design's probe reported
    176 because `cmp -l` numbers bytes from 1; both name the same byte (HANDOFF-238
    N-1).
- [ ] **AC12. Fuzz.**
  - The `dng_write` target gains property 5: on `Ok`, IFD0's `DNGBackwardVersion` and
    `DNGVersion` equal the `DEC-099` rule, computed by an independent header walk in
    `tests/support/dng_write_fuzz.rs`. On `Err(UnsupportedOpcodeVersion)`, the walk
    finds a mandatory opcode above 1.7.1.0.
  - Four new seeds in `examples/fuzz-seeds.rs`: `opcode-version-1-6` (R1),
    `opcode-optional-1-8` (R9), `refuse-opcode-version` (R8) and
    `refuse-malformed-list-3`. They are regenerated into `fuzz/seeds/dng_write/`, and
    no other seed changes.
  - `just fuzz-dng-write` runs at least 10 minutes with zero crashes.
- [ ] **AC13. Docs and records:**
  - D1 to D4;
  - `DEC-075` item 3 gains an amended-by-`DEC-099` line;
  - the CHANGELOG `[Unreleased]` "Fixed" entry;
  - `DEVELOP_VERSION` stays `"9"`, and no sentence is added to its paragraph (no
    develop output changes).
- [ ] **AC14. Mutants.** Every pre-registered mutant below is shown red by its named
  test, in a scratch copy.
- [ ] **AC15. Gates.**
  - `just test` (never pass it `--all-features`), with the corpus set; state the
    tier-B count;
  - `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
    `just wasm-check`, `just validate`, `just cost-audit` and
    `just decisions-audit`.

## Failing Tests

All in `tests/dng_write.rs`, a new section "SPEC-118: the versions cover every
mandatory opcode", except AC11's (in `tests/dng_write_corpus.rs`). Build every list
with `raw_opcode` and `opcode_list` (`tests/support/opcode.rs`). The parameters can be
any bytes of the stated length: the writer never reads them, and the tests read the
tags with `ifd0_entries`, not through the develop. Each expected version is a literal
in the test with a comment naming its Appendix A clause. None is computed by a helper
that mirrors the rule.

- **`mandatory_opcodes_raise_both_versions`:** AC1. On `main` it fails at R1:
  backward `[1, 3, 0, 0]` against `[1, 6, 0, 0]`.
- **`the_highest_mandatory_version_wins`:** AC2. On `main` it fails at V1.
- **`only_flags_bit_0_makes_an_opcode_optional`:** AC3. On `main` it fails at V5.
- **`the_version_floors_stay`:** AC4. Green on `main` (a control).
- **`a_mandatory_opcode_newer_than_1_7_1_is_refused`:** AC5. On `main`, V9 is written.
- **`the_first_too_new_mandatory_opcode_is_reported`:** AC6. On `main`, written.
- **`every_opcode_list_is_walked_at_every_framing`:** AC7. On `main`, written.
- **`the_opcode_checks_run_in_order`:** AC8. On `main`, O1 to O3 are written, and O4
  is green.
- **`list_1_versions_count_under_a_cut`:** AC9. On `main`, 1.4.0.0 / 1.3.0.0.
- **`only_the_version_tags_change`:** AC10. On `main`, the unpatched hash is the old
  pin, so the `c8346b…` assertion fails.
- **`held_mono_rewrites_declare_their_opcode_versions`** (corpus): AC11. On `main`, the
  Q2 Monochrom backward version is 1.3.0.0.

### Rule-clause map (`DEC-099` → test → where right and wrong differ)

| Clause | Test and the distinguishing point |
|---|---|
| item 1: lists 2 and 3 are read for versions | AC1 R7 (list 2), and R1 (list 3) |
| item 1: list 1 is read for versions, at full sensor and under a cut | AC1 R6; AC9 |
| item 1: a malformed list is refused, any list, any framing | AC7 |
| item 2: mandatory opcodes raise the backward version | AC1 R1, R3 |
| item 2: optional opcodes do not | AC3 R4, V6, R9 |
| item 2: "optional" is bit 0 alone | AC3 V5 (flags 2) |
| item 2: the highest, not the first or the last | AC2 V2 (last would give 1.4), V3 (first would give 1.4), V1 (across lists) |
| item 2: compared as a four-tier version | AC2 V4 |
| item 2: the 1.3 floor with any list, 1.1 without | AC4 V7, count-0, R10 |
| item 3: `DNGVersion` = max(1.4, backward) | AC1 R1 (1.6), R6 (1.5); AC4 (stays 1.4) |
| item 4: the ceiling, exclusive, mandatory only | AC5 V8 (1.7.1.0 written), V9 (1.7.1.1 refused); AC3 R9 |
| item 4: the first too-new opcode, in list order | AC6 V10, V11 |
| item 5: malformed, then ceiling, then cut | AC8 O1, O2, O3 |
| `written_len` agrees with `write_into` | `assert_refused` in AC5, AC7, AC8; fuzz property 2 |
| tags only, no sample | AC10 (one byte against SPEC-081's pin); AC11 (one byte against `main` on the corpus) |

### Pre-registered mutants (each in a scratch copy, never on the branch)

| # | Mutant | Must turn red |
|---|---|---|
| M1 | optional opcodes count too (flags ignored) | AC3 R4 (1.6 against 1.3) |
| M2 | optional = `flags != 0` | AC3 V5 |
| M3 | lists 1 and 2 not read for versions | AC1 R6, R7 |
| M4 | `DNGVersion` stays `DNG_VERSION` (W4 reverted) | AC1 R1 |
| M5 | backward stays the floor (W3 reverted) | AC1 R3 |
| M6 | the walk keeps the last mandatory version, not the highest | AC2 V2 |
| M7 | the walk keeps the first mandatory version | AC2 V3 |
| M8 | the ceiling test is `>=` | AC5 V8 |
| M9 | no ceiling | AC5 V9, R8 |
| M10 | the ceiling applies to optional opcodes too | AC3 R9 |
| M11 | the ceiling is checked inside the walk, before the list's end is validated (so a too-new opcode in a list malformed later is reported first) | AC8 O1 |
| M12 | the cut's allow-list is checked before the ceiling | AC8 O2 |
| M13 | lists 2 and 3 not walked for structure (today's) | AC7 |
| M14 | versions compared on the top two bytes only | AC2 V4 |
| M15 | the 1.3 floor dropped (Adobe's 1.1 floor) | AC4 V7 |
| M16 | the last too-new opcode is reported | AC6 V11 |
| M17 | the floor applied only when a list holds an opcode (count-0 gives 1.1) | AC4 count-0 |

### Moved assertions

The prototype's full suite with the corpus (`cargo test --all-features --profile corpus
--no-fail-fast`, `IRRADIANCE_CORPUS_DIR` and `IRRADIANCE_DNG_VALIDATE` set) is
`spec-118-design-prototype-suite.txt`. It has 1,142 passed, 6 failed and 1 ignored
(the existing SB-1), with no tier-B skip. All 6 failures are in `tests/dng_write.rs`,
and every one is pre-approved here. Every other test passed, the whole corpus writer
file included (`dng_write_corpus.rs`, 23 of 23, with `dng_validate`). This ran the
recipe's first `cargo test` line only; `just test` also re-runs the allocation tests. Each move keeps
its test's original purpose:

1. **`backward_version_follows_opcode_lists`** (`:367`): list 3's case becomes
   `[1, 4, 0, 0]`. `list_3()` is a mandatory `WarpRectilinear` declaring 1.4.0.0
   (`tests/support/opcode.rs:87`). Lists 1 and 2 stay `[1, 3, 0, 0]`. Rename nothing.
2. **`tags_match_the_spec_table`** (`:227`): the 50707 row (`:266`) becomes
   `[1, 4, 0, 0]`, for the same reason.
3. **`no_preview_output_is_byte_identical_to_spec_081`** (`:2143`): the third pin,
   "FullSensor, masked, three lists" (`:2147`, `e5081b7d…`), becomes
   `c8346b2031f5f0b7321656ba00f98ee9`. AC10 shows it is SPEC-081's bytes with only the
   backward version's minor changed. The other two pins do not move.
4. **`every_refusal_is_typed`**, the `OutputTooLarge` case (`:802-807`): the 4 GiB zero
   list 2 is now `MalformedOpcodeList { list: 2 }`. Make it a well-formed 4 GiB list
   instead: count 1, one opcode (ID 99, v1.3.0.0, flags 1) whose size field is
   `u32::MAX − 20`. Only the first 20 bytes are written, so no real memory is used.
   The case still expects `OutputTooLarge`.
5. **`opcode_list_1_allow_list_under_cutting_framings`**, the "Lists 2 and 3 are never
   walked" block (`:1207-1216`): the garbage lists (`FF ×3`, `FF ×7`) are now
   `MalformedOpcodeList { list: 2 }` at every framing. Its comment says so.
6. **`count_zero_opcode_list_header_is_still_written_verbatim`**, the short-list half
   (`:1305-1325`, the HANDOFF-196 M6 addition): a 1-byte list 2 and list 3 (`AB`) are
   now `MalformedOpcodeList { list: 2 }` at every framing. The M6 point, that only
   zero bytes is `EmptyOpcodeList`, still holds and the test keeps asserting it. The
   count-0 half does not move.

If the build finds any other assertion that must move, it stops and reports it. None
other is pre-approved.

### Claims about existing code (all at `main` 20c99f5)

- `walk_list_1` is the only opcode walk in the writer, and its one caller is
  `src/dng/write.rs:859`.
- The fixed versions are used only at `:899-907` and `:959-960`.
- `MAX_SUPPORTED_OPCODE_VERSION` is `0x0107_0100` and private (`src/opcode.rs:769`).
  `FLAG_OPTIONAL` is 1 (`:356`).
- `Error::UnsupportedOpcodeVersion { id: u32, version: u32 }` exists
  (`src/lib.rs:1199-1205`) and is classified `Unsupported` (`:2105`). No test asserts
  its `Display` text: a grep of `tests/` for "newer than this reader" finds nothing.
- `MalformedOpcodeList { list: u8 }` already carries the list number
  (`src/write_types.rs:145-148`).
- The `dng_write` fuzz input already sets all three lists
  (`tests/support/dng_write_fuzz.rs:146-148`).
- `DEVELOP_VERSION` is `"9"` (`src/lib.rs:220`) and documents develop output only.

## Non-Goals

- Any other STAGE-042 finding.
- Raising the versions for any feature other than opcodes, such as `CFALayout`. The
  writer writes no other feature that Appendix A versions. PROJ-007 owns its own.
- Applying, editing or re-ordering opcodes. They are copied verbatim (`DEC-073`).
- Accepting a mandatory opcode newer than 1.7.1.0 by declaring its version.
- Any PROJ-007 or PROJ-008 file. Q5 is for the orchestrator.

## Notes for the Implementer

- Order of work:
  1. the new tests, recording each red on `main`;
  2. W1 to W6;
  3. the moved assertions, exactly as listed;
  4. the fuzz property and seeds;
  5. the docs, `DEC-075`'s line and the CHANGELOG.
- Keep the walk allocation-free and panic-free: checked arithmetic, and `get` for
  every read, as today's walk does.
- The 4 GiB `OutputTooLarge` fixture must stay lazy: write only its first 20 bytes.
- No `-PB` file, nor any byte derived from one, goes into a fixture. The Q2 Monochrom
  checks are tier B and read the files at run time.
- The SDK cross-check is done. Do not add it to any test or CI job beyond the existing
  env-gated `dng_validate` tests.

---


## Reflection

1. **What would I do differently next time?**
   — Pre-register a byte-order mutant beside "top two bytes only" whenever a rule
   compares packed versions. The 17 pre-registered mutants missed it, and only the
   verify's independent random oracle caught it (V9). Every deterministic case
   differed in one tier, so a little-endian compare agreed with the real one on all
   of them; the ship's list-3 case [1.4.0.1, 1.5.0.0] is the shape that tells them
   apart. And state the base of any pinned byte offset: 175 and 176 named one byte,
   and a cycle spent a deviation on it.

2. **Does any template, constraint, or decision need updating?**
   — No change made here. Three signals recorded: `spec-102-pins-stale-after-dec-099`
   (PROJ-007's SPEC-102 AC1 and versions line, Q5), `dng-validate-does-not-check-backward-version-against-opcodes`
   (N-3) and `mono-writer-colour-rewrites-fail-dng-validate` (N-5, for PROJ-007).
   The verify's note that the spec should have cited DEC-077 (the reader's own
   1.7.1.0 gate, which the writer's ceiling matches) is recorded in the follow-ups,
   not as a change to DEC-099, which already names the ceiling.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. The SPEC-102 rewording belongs to PROJ-007's orchestrator before that
   build (signal). STAGE-042's remaining items are the package-check patch and
   finding 6, both already in its backlog.

4. **Where was the worst defect caught?** — verify
   *(a test gap, not a code defect: the byte-order mutant V9 survived the suite and
   120 s of fuzz until the verify's oracle killed it; the code was right.)*

5. **What can a user do now that they couldn't before?** — Before, the public DNG
   writer declared `DNGBackwardVersion` 1.3.0.0 under any opcode list, so a file
   carrying a mandatory `WarpRectilinear2` (1.6.0.0) told older readers they could
   read it, and a mandatory opcode newer than 1.7.1.0 was written into a file Adobe's
   reader accepts and then cannot read. After, both version tags cover every
   mandatory opcode in all three lists (9,000 random writes against an independent
   oracle, no mismatch), a newer mandatory opcode is refused with a typed error, and
   the only held output that changes is each Q2 Monochrom re-write, by one byte.

## Follow-ups

Raised in HANDOFF-238 (verify), numbered as the verify numbered them, plus the two
items HANDOFF-237 (build) carried to ship. Nothing in the shipped code is open.

| id | finding | disposition |
|---|---|---|
| `N-1` | The build said the corpus byte sat at 175, not the design's 176, because the design's thinner options moved IFD0; entries move in steps of 12, so that cannot be | `fixed` — AC11 and the Context's corpus bullet now say offset 175, 0-based, which `cmp -l` (counting from 1) prints as 176; HANDOFF-237's deviation, summary bullet and reflection corrected to match |
| `N-2` | A byte-swapped version compare (V9) survived the suite and 120 s of fuzz: no deterministic case had two mandatory versions differing in more than one tier in opposite directions | `fixed` — `tests/dng_write.rs` `the_highest_mandatory_version_wins_by_its_leading_tier`: list 3 [m 1.4.0.1, m 1.5.0.0] gives 1.5.0.0 / 1.5.0.0. Red under V9 in a scratch copy (it alone fails, reading 1.4.0.1 / 1.4.0.1; 44 passed, 1 failed), green on the real code (45 of 45) |
| `N-3` | `dng_validate` does not check `DNGBackwardVersion` against the opcodes below its ceiling, so its clean runs show validity, not the rule | `signal: dng-validate-does-not-check-backward-version-against-opcodes` |
| `N-4` | Two reader-side doc comments still say "this reader" (`src/opcode.rs:871`, `:1711`) | `closed` — they describe the develop path, where "this reader" is accurate; no `src/` change at ship |
| `N-5` | 9 of 48 corpus re-writes through the mono writer (colour planes with colour opcode lists) fail `dng_validate`, byte-identical on `main` | `signal: mono-writer-colour-rewrites-fail-dng-validate` (information for PROJ-007; not a regression) |
| `Q5` | PROJ-007's SPEC-102 AC1 ("byte-identical to 0.2.7") and its versions line ("as DEC-075 §3") are stale under DEC-099 | `signal: spec-102-pins-stale-after-dec-099` (no PROJ-007 file edited, per the maintainer) |
| `Q4` | onyx must hear that full-sensor writes can now be refused | `fixed` — the CHANGELOG `[Unreleased]` SPEC-118 entry carries the "Note for downstream consumers (onyx)", checked present at ship |
