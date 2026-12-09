---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-099
  type: decision
  confidence: 0.9                    # the rule is Appendix A's and Adobe's own writer's; probed with dng_validate 1.7.1
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-006
repo:
  id: irradiance

created_at: 2026-12-03
supersedes: null
superseded_by: null
status: accepted                   # jysf, 2026-12-03: Q1 to Q5 answered as recommended; accepted at the SPEC-118 build

deciders: [claude, jysf]

affected_scope:
  - src/dng/write.rs
  - src/write_types.rs
  - src/opcode.rs
  - src/lib.rs
  - tests/**
  - fuzz/**

tags:
  - dng-writer
  - dng-version
  - opcodes
  - correctness
  - stage-042
---

# DEC-099: The writer's DNGBackwardVersion covers every mandatory opcode, and a mandatory opcode newer than 1.7.1.0 is refused

## Decision

This amends `DEC-075` item 3. It does not replace the rest of `DEC-075`. The public
writer (`irradiance::dng::write`, feature `write`) sets the two version tags from the
opcode lists it writes, as follows.

1. **The writer reads every list's opcode headers.** It walks all three lists,
   `OpcodeList1`, `OpcodeList2` and `OpcodeList3`, under every framing. For each opcode
   it reads only the header (ID, version, flags and parameter size). It never reads the
   parameters, and it still copies every list verbatim (`DEC-073`, `DEC-075` item 5).
   A list whose headers do not add up to its length is
   `InvalidWriteInput(MalformedOpcodeList { list })` (`ErrorKind::CallerError`), for any
   list at any framing. Before this decision, only list 1 was walked, and only under a
   framing that cuts.
2. **`DNGBackwardVersion`** is the highest of:
   - `1.1.0.0`;
   - `1.3.0.0`, when any opcode list is written (opcode lists are a DNG 1.3 feature, so
     `DEC-075` item 3's floor stays);
   - the declared version of every **mandatory** opcode, in any of the three lists. An
     opcode is mandatory when bit 0 of its flags is clear.

   Optional opcodes (flags bit 0 set) never raise it. The source is DNG 1.7.1.0
   Appendix A, issue 7: "DNG writers should not set the DNGBackwardVersion to a version
   less than the DNG version for any opcode that is not marked optional". Issue 16
   applies it to `WarpRectilinear2`. Issues 12 to 15 say that a feature a reader may
   skip should not raise it.
3. **`DNGVersion`** is the higher of `1.4.0.0` and `DNGBackwardVersion`. Optional opcodes
   do not raise it either. Adobe `dng_validate` warns "DNGBackwardVersion >
   DNGVersion" when it is lower.
4. **The ceiling is 1.7.1.0**, the newest version irradiance knows. This is the
   specification the writer is written from, and the reader's
   `MAX_SUPPORTED_OPCODE_VERSION` (`src/opcode.rs`). The writer and the reader share
   that one constant.
   - A **mandatory** opcode declaring a version newer than 1.7.1.0 is refused with the
     existing `Error::UnsupportedOpcodeVersion { id, version }`
     (`ErrorKind::Unsupported`). The first such opcode is reported, in list order 1, 2,
     3. No new `Error` variant is added. The variant's `Display` text and docs say
     "irradiance", not "this reader", since the writer now returns it too.
   - An **optional** opcode declaring a newer version is copied, and raises nothing.
     Readers skip it (DNG 1.7.1.0 ch. 7; irradiance's reader and Adobe's SDK both do).
5. **The order of the checks.** In `plan`'s step 7, after the empty-list check, which is
   unchanged:
   1. walk lists 1, 2 and 3 in order, so a malformed list is reported first;
   2. refuse a mandatory opcode newer than 1.7.1.0;
   3. apply list 1's position-independent allow-list under a cut, which is unchanged
      (`DEC-075` item 5). The walk takes that allow-list as an argument, so the walk
      itself is the same for every list.

   `written_len` runs the same checks in the same order, with the same errors, as
   `DEC-075`'s agreement requires.

The versions are computed from the bytes the writer is about to write, so mono and CFA
writes follow the same rule. PROJ-007's colour writer inherits it.

## Context

An external review of `main` at 7f0b584 (STAGE-042 finding 4) reported that `DEC-075`
item 3 hard-codes `DNGVersion` 1.4.0.0 and `DNGBackwardVersion` 1.3.0.0 whenever any
opcode list is present, whatever the opcodes declare.

**The standard.** DNG 1.7.1.0, ch. 7: each opcode's header carries "the DNG
specification version in which the opcode ID was defined", and flags bit 0 marks it
optional. "A DNG reader should never attempt to process an opcode with a version higher
than DNG specification it was written to support." Appendix A, issue 7 is quoted in
item 2 above. Issue 16 says "if a DNG writer includes a WarpRectilinear2 opcode that is
marked as required, then the DNGBackwardVersion tag must be set to at least 1.6.0.0".

**Adobe's SDK 1.7.1** (read locally, never vendored):

- **The writer.** `dng_image_writer.cpp` (around lines 7815 to 7996) starts from
  `dngVersion` 1.4.0.0 and `dngBackwardVersion` 1.1.0.0. It raises the backward version
  by each list's `MinVersion (false)`, which is the highest version among the list's
  non-optional opcodes (`dng_opcode_list.cpp`, around line 108). Then it sets
  `dngVersion = Max (dngVersion, dngBackwardVersion)`. Items 2 and 3 are that rule, plus
  `DEC-075`'s 1.3 floor.
- **The reader.** `dng_opcodes.cpp` `AboutToApply` (around line 122): a mandatory opcode
  newer than `dngVersion_Current` (1.7.1.0) throws a bad-format error, with the comment
  "Somebody screwed up computing the DNGBackwardVersion". `dng_shared.cpp` (around line
  4232) refuses a file whose `DNGBackwardVersion` is above 1.7.1.0.

**The reproduction** (SPEC-118, `main` 20c99f5). Every list below was written through
the public writer, and the tags were read from IFD0's bytes:

- a mandatory `WarpRectilinear2` (1.6.0.0) in list 3 is written under `DNGVersion`
  1.4.0.0 and `DNGBackwardVersion` 1.3.0.0. The rule above gives 1.6.0.0 and 1.6.0.0;
- the Q2 Monochrom's shape (a mandatory `WarpRectilinear`, 1.4.0.0) is written with
  backward 1.3.0.0. The rule gives 1.4.0.0;
- a mandatory opcode declaring 1.8.0.0 is written with backward 1.3.0.0. `dng_validate`
  accepts the file's versions and then fails on the opcode: "File format is invalid".

**Leica.** The held Q2 Monochrom files carry a mandatory `WarpRectilinear` declaring
1.4.0.0, and Leica writes `DNGBackwardVersion` 1.3.0.0. So `DEC-075` item 3 copied the
camera, and the camera is below issue 7's floor. Under this decision, a Q2 Monochrom
re-write says 1.4.0.0. Every DNG 1.4 reader can read it, and a DNG 1.3 reader could not
have applied its warp anyway.

## Alternatives Considered

- **Refuse any mandatory opcode above `DNGVersion` 1.4.0.0 and keep the fixed tags**
  (the review's option (b)). Rejected. It refuses a correct file, one with a mandatory
  `WarpRectilinear2`, that a DNG 1.6 reader handles. It would also still have to raise
  the Q2 Monochrom's backward version to 1.4.0.0 to conform. And it makes full sensor
  unavailable for that file.
- **Raise with no ceiling.** Rejected. The writer would declare conformance to a
  specification version that does not exist yet. Adobe's reader refuses such a file at
  once ("DNGBackwardVersion (or DNGVersion) is too high", probed), and irradiance's
  reader refuses the opcode at develop.
- **Let optional opcodes raise `DNGVersion`.** Rejected. Adobe's writer does not, and
  Appendix A, issues 12 to 15, ask writers not to raise the versions for features a
  reader may skip.
- **Drop the 1.3 floor, as Adobe's writer does.** Rejected as needless churn. Every real
  opcode is 1.3.0.0 or later, so the floor only matters for a list whose opcodes all
  declare less, or for a count-0 list. `DEC-075` already argues for the floor.
- **A new `Error` variant for the writer's ceiling** (for example one that also names
  the list). Rejected in favour of reuse: the fact is the same one the reader refuses,
  `UnsupportedOpcodeVersion { id, version }`, `Unsupported`. It would have been the
  85th variant, `Unsupported`, leaving the 34 `Corrupt` unchanged. The maintainer
  chose reuse (SPEC-118 Q3, 2026-12-03).
- **Copy a malformed list 2 or 3 verbatim, as today.** Rejected. Without its headers
  the writer cannot know the version the list needs, so it cannot write a correct
  `DNGBackwardVersion`.

## Consequences

- **Positive:**
  - Every written file's `DNGBackwardVersion` is at least the version of each mandatory
    opcode it carries, so a reader that accepts the file by its versions can apply
    every opcode it must.
  - The writer never writes a file that Adobe's reader accepts and then fails on.
- **Negative:**
  - A held Q2 Monochrom re-write's `DNGBackwardVersion` changes from 1.3.0.0 (the
    camera's) to 1.4.0.0. No pixel changes.
  - Two new refusals, at every framing, full sensor included:
    - a malformed list 2 or 3, or a malformed list 1 at full sensor;
    - a mandatory opcode newer than 1.7.1.0.

    `DEC-075`'s agreement with onyx (`monorail-000/DEC-078` §5) says "full sensor
    always stays available". That now holds only for well-formed lists irradiance can
    read. A source with either defect also fails irradiance's own develop, so
    `mono-core` could not have shown it. The maintainer accepted this on 2026-12-03
    (SPEC-118 Q4): DEC-075's full-sensor-always-available promise is broken for
    these two inputs, and the CHANGELOG says so to downstream consumers (onyx).
  - Mono pins that carry a mandatory opcode of 1.4.0.0 or later move. These are the
    oracle-2 "three lists" MD5 and `backward_version_follows_opcode_lists`'s list-3
    case, listed in SPEC-118's "Moved assertions". A malformed list 2 or 3 that used to
    be copied is now refused.
- **Neutral:**
  - No pixel output changes, so `DEVELOP_VERSION` is unaffected (it covers develop
    output, not written tags).
  - `Error` gains no variant. `DEC-051`'s table is unchanged.

## Validation

- SPEC-118's tests:
  - the hand-built lists give the versions above, expected values from Appendix A;
  - the ceiling refuses with the existing variant;
  - each check-order case holds;
  - `written_len` agrees with `write_into`;
  - each pre-registered mutant fails a named test.
- `dng_validate` 1.7.1, locally only: every output is clean, and its stage-3 render is
  byte-identical to that of the same file with the old tags.
- The held mono files: only the three Q2 Monochrom re-writes change, in the one byte of
  `DNGBackwardVersion`.

## References

- Adobe DNG Specification 1.7.1.0: ch. 7 (the opcode list header, flags bit 0,
  `WarpRectilinear2`), Appendix A, issues 7, 12 to 16.
- Adobe DNG SDK 1.7.1: `dng_image_writer.cpp` (the version computation),
  `dng_opcode_list.cpp` (`MinVersion`), `dng_opcodes.cpp` (`AboutToApply`),
  `dng_shared.cpp` (the version checks).
- `DEC-075` (item 3 amended here; items 5 and 9 and its agreement apply), `DEC-073`
  (lists are never edited), `DEC-090` item 4 (PROJ-007's CFA allow-list, which can pass an
  empty allow-list to the same walk), `DEC-051` (unchanged).
- SPEC-118, STAGE-042 finding 4.
