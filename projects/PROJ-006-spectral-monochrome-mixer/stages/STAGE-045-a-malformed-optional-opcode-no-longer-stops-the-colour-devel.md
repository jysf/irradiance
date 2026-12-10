---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-045                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-006                      # parent project
repo:
  id: irradiance

created_at: 2026-12-09
shipped_at: null

value_contribution:
  advances: "the thesis's success signal that a colour file onyx can already develop with 0.2.7 still develops with a release it can pin: 0.3.0 refuses, and so regressed, a file whose OpcodeList1 carries an optional opcode with a malformed parameter block"
  delivers:
    - "the colour develop, the sensor-geometry planes, the mixed planes and the developed mix develop a file whose optional opcode has an unreadable parameter block, as 0.2.7 developed it, and still refuse a mandatory one"
    - "one acceptance set across every colour-family entry, so a file one entry develops, all of them develop"
    - "a 0.3.1 patch release candidate: no new public API, no DEVELOP_VERSION bump, no output of any file that developed before changes"
  explicitly_does_not:
    - "change the mono develop, which refused these files in 0.2.7 and in 0.3.0 and keeps refusing them"
    - "change a public parser (parse_opcode_list, parse_warp_rectilinear, parse_fix_bad_pixels_constant), or the OpcodeList2 GainMap rule (a malformed GainMap is refused, optional or not)"
    - "report which opcodes were skipped (that needs a new public API; DEC-104 item 6 records the option)"
    - "tag, publish or cut 0.3.1 (a release is its own spec, the maintainer's to tag and publish)"
    - "touch the negative-weights stage or any PROJ-007 or PROJ-008 file"

orchestration_cost:
  sessions: []                      # filled at the stage close
---

# STAGE-045: A malformed optional opcode no longer stops the colour develop

## What This Stage Is

The colour family of develop entries (the colour develop and its threaded and `f32`
forms, the sensor-geometry planes, the mixed planes and the developed mix) regains the
0.2.7 rule that an optional opcode the library cannot read is skipped, not fatal. 0.3.0
made every recognised opcode in `OpcodeList1` and `OpcodeList3` parse-checked, so an
optional `FixBadPixelsConstant`, `GainMap` or `WarpRectilinear` with a bad parameter
block, which 0.2.7 developed past, returns `MalformedOpcodeParams`. The stage is one spec
and one decision, aimed at 0.3.1.

## Why Now

The PROJ-006 code review ran against 0.3.0 and its six findings are fixed (PATCH-010,
PATCH-011). The one product signal left open for the close,
`colour-develop-could-skip-a-malformed-optional-opcode`, is a regression against the
last published release, so the maintainer chose to fix it before the project close and
to ship it as a 0.3.x patch. It cannot be a patch in this repo's sense: it needs a
policy choice, it reverses an accepted decision (DEC-086 item 7), and which opcode is
"the first" once one is skipped can change decoded pixels, so it is a spec with a DEC.

## Success Criteria

- Every probe case that 0.2.7 developed and 0.3.0 refuses develops again on every
  colour-family entry, with exactly the output of the same file with the opcode removed.
- A mandatory malformed opcode, a truncated list, a bad declared size and an
  unreadable list are still refused; the mono develop's answers are unchanged.
- No file that develops today changes by a bit, so `DEVELOP_VERSION` stays `"9"` and
  `MONO_MIX_VERSION` stays `"1"`, and the offline semver check with release type patch
  passes.

## Scope

### In scope

- A crate-private optional-aware first-instance lookup for `OpcodeList1`'s
  `FixBadPixelsConstant` and `OpcodeList3`'s `WarpRectilinear`, and the colour-family
  call sites that use it.
- `opcode::sensor_geometry_warp`, which follows the entries (DEC-104 item 5).
- The moved assertions, the fuzz differential and seeds, and the doc comments that state
  the 0.3.0 refusal.

### Explicitly out of scope

- The mono develop, the public parsers, `OpcodeList2`, a skip report, the 0.3.1 release
  cut.

## Spec Backlog

- [ ] SPEC-126 (design) [M] — the colour family skips an optional opcode whose parameter block cannot be read, and refuses a mandatory one as before (DEC-104)

**Count:** 0 shipped / 1 active / 0 pending

## Design Notes

- The 0.2.7 behaviour was measured, not remembered: this stage's design ran the
  same 39 opcode-list cases against the v0.2.7 tag and against `main` at ce79dba. The
  table is in SPEC-126's Implementation Context.
- The Adobe DNG SDK is stricter than either release: it parses every opcode when the
  list is read and a malformed block is a bad-format failure whatever the flags. The skip
  is therefore a library choice made for 0.2.7 compatibility, not an SDK behaviour, and
  DEC-104 says so.

## Dependencies

### Depends on

- STAGE-034 (SPEC-098, DEC-086 and DEC-088 made the colour family read these opcodes)
- STAGE-044 (0.3.0 is the baseline)

### Enables

- The PROJ-006 close, and a 0.3.1 release spec.

## Stage-Level Reflection

*Filled in when status moves to shipped.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** n/a, not framed with `just frame-stage`.
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** <note what codified / what's still watch>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items>
