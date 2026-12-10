# SPEC-126 — build cycle prompt

You are the **implementer** for SPEC-126 (PROJ-006, STAGE-045), build cycle: the colour
develop skips an optional opcode whose parameter block cannot be read. Everything is on `main`
once the design PR is merged. Cut your branch (`fix/spec-126-skip-optional-opcode`) from
`origin/main` (fetch first). Use `/usr/bin/git` and `gh`, not `rtk git`.

Read, in order:
1. `projects/PROJ-006-spectral-monochrome-mixer/handoffs/HANDOFF-261-build-the-colour-develop-skips-a-malformed-optional-opcode.md`
   (context, watch-outs, the handback you fill).
2. `projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-126-the-colour-develop-skips-a-malformed-optional-opcode.md`
   (the measured table, ACs, failing tests, mutants, moved assertions).
3. `DEC-104`, then `DEC-086` item 7 and `DEC-088` item 5.
4. The code the spec cites, then `AGENTS.md` and `guidance/toolchain-brief.md`.

Order of work: (1) write `tests/colour_optional_opcode.rs` from the spec's table and the
notes-folder probe cases; run it on `main` and keep the red output; commit it alone. (2) the
two lookups in `src/opcode.rs` and the five call sites. (3) the moved assertions. (4) docs,
CHANGELOG, fuzz hook, differential and seeds. (5) gates. Do not change `DEVELOP_VERSION`.

Cost: record a real `tokens_total` in the handback (transcript basis).
