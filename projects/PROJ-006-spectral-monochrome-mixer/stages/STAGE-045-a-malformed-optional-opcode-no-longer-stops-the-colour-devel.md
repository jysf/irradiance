---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-045                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-006                      # parent project
repo:
  id: irradiance

created_at: 2026-12-09
shipped_at: 2026-12-10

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
  sessions:
    - tokens_total: 9416306
      estimated_usd: 5.21
      recorded_at: 2026-12-10
      notes: "FLOOR. The PROJ-006 orchestrator session, transcript 16a1ce0b-315c-4311-8778-166fcdc41def.jsonl, from 2026-12-10T01:04:16Z (the maintainer's go-ahead on the malformed-opcode work) to this close, measured before the commit: 67 message.ids deduped by largest output, all claude-sonnet-5-5, no subagents: input 166 + cache-creation 331,313 (all 1-hour) + cache-read 9,051,332 + output 33,495. The rate is an ASSUMPTION (3 USD in, 15 USD out per Mtok, cache reads 0.1x, 1-hour writes 2x) because this repo records no list price for claude-sonnet-5-5. It covers the 0.2.7-versus-0.3.0 probe, dispatching and relaying the design, build, verify and re-verify sessions, and this ship. The transcript before that time is the PATCH-010 and PATCH-011 orchestration, recorded with those patches."
    - tokens_total: 766794
      estimated_usd: 0.71
      recorded_at: 2026-12-10
      notes: "The abandoned patch session (local_a1578ef7), transcript 71df7986-a57d-4472-9bab-c2e8127aaece.jsonl, whole file: 7 message.ids, claude-sonnet-5-5, no subagents: input 14 + cache-creation 72,708 + cache-read 689,368 + output 4,704, priced as above. It stopped at the patch-lane guardrail, changed no code and opened no PR; the work became SPEC-126."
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

- [x] SPEC-126 (shipped on 2026-12-10) [M] — the colour family skips an optional opcode whose parameter block cannot be read, and refuses a mandatory one as before (DEC-104)

**Count:** 1 shipped / 0 active / 0 pending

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

*Filled in at the close, 2026-12-10, from SPEC-126's reflection and cost record.*

- **Did we deliver the outcome in "What This Stage Is"?** Yes. The colour develop, the
  sensor-geometry and mixed planes and the developed mix skip an optional opcode whose
  parameter block cannot be read, in `OpcodeList1` and `OpcodeList3`, and still refuse a
  mandatory one and a broken list. The mono develop, `OpcodeList2` and the public parsers are
  unchanged, there is no new public item and `DEVELOP_VERSION` stays `"9"`. The build (PR 517)
  and verify (PR 518, two rounds, both approved) merged on 2026-12-10. Not done here: the
  `just semver-check-offline 0.3.0 patch` run (0.3.0 is not cached on the build and verify
  hosts), which is verify FU-4, and the 0.3.1 cut, which is the maintainer's.
- **How many specs did it actually take?** One, as planned. A patch was tried first and
  stopped at the patch-lane guardrail (it can change decoded pixels and reverses an accepted
  decision), so the first attempt cost one session and no code.
- **How many outlines survived unchanged?** n/a, not framed with `just frame-stage`.
- **What changed between starting and shipping?** Nothing in scope: the five Open Questions
  were approved as recommended, and the build kept to them; the verify's three follow-ups
  (stale public rustdoc, CHANGELOG and DEC-084 wording, the flags-3 case that kills mutant M9)
  were fixed in one fix-up commit and re-verified.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - A new refusal should be compared with the last published release at the spec that adds
    it. SPEC-098 and SPEC-125 recorded it as accepted strictness and the signal called the
    reversal "additive"; the comparison showed a regression. Candidate release-prep line, not
    added here.
- **Signals dispositioned at this close?** `colour-develop-could-skip-a-malformed-optional-opcode`
  is dispositioned `spec: SPEC-126` here; it is closed at the PROJ-006 close.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - The measure-against-the-last-release lesson above.
