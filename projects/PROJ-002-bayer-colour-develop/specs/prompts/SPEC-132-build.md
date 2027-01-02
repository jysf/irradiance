# SPEC-132 — build cycle prompt

You are the **implementer** for SPEC-132 (PROJ-002, STAGE-049), build cycle: report DNG `BaselineExposure`,
`BaselineExposureOffset` and `NoiseProfile` on `Sensor`, changing no output. You run as your own Claude Code session
in your own worktree.

**Check first, and stop if false:** SPEC-132, DEC-110, STAGE-049, HANDOFF-280 and this prompt are on `origin/main`.

Cut your branch, `feat/spec-132-exposure-noise-metadata`, from `origin/main` after a fetch. Use `/usr/bin/git` and
`gh`, not `rtk git`. If your worktree has no `Cargo.lock`, copy in the main checkout's gitignored one, and prefer
`--offline`. Set `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`.

Read, in order:
1. `projects/PROJ-002-bayer-colour-develop/handoffs/HANDOFF-280-build-report-baselineexposure-and-noiseprofile-on-sensor.md`
   (context, watch-outs, and the handback you fill).
2. `projects/PROJ-002-bayer-colour-develop/specs/SPEC-132-report-baselineexposure-and-noiseprofile-on-sensor.md`.
3. `DEC-110`, then `DEC-012`, `DEC-015`, `DEC-049`, `DEC-078` §7.1 and `DEC-033`.
4. The code the spec cites: `src/ifd.rs` (the `Sensor` struct, `sensor()`, the IFD0 colour readers, `rationals`),
   `src/bin/irr.rs`, `fuzz/fuzz_targets/ifd.rs`, `tests/support/tiff.rs` and `tests/colour_metadata_oracle.rs`. Then
   `AGENTS.md` section 15, "During build", and `guidance/toolchain-brief.md`.

**Clean room.** Do not open the source of any RAW engine or image library (dcraw, LibRaw, rawspeed, darktable,
rawler and so on). The DNG specification, `DEC-110` and the probed values in the spec are all you need. exiftool
and `dng_validate` may be run as black boxes; `dng_validate` stays outside the repo and out of CI.

Order of work:
1. **Stub and tests.** Add the constants, the types, the fields (always `None`) and the helper returning `0.0`.
   Write every test in the spec's `## Failing Tests`, generate the committed exiftool fixture from the live tool,
   run the tests, keep the red output for the handback, and commit the stub and tests alone. The spec says which
   tests are green on the stub by design.
2. **`Container::doubles`**, with its unit tests.
3. **The reads** in `sensor()`: the exposures through the existing `IFD0` shape reader, the profile with sensor-IFD
   precedence, the `IFD0` fallback and the `DEC-015` recording rule.
4. **The helper and its doctest**, then `irr ifd`, the fuzz calls and seeds, the ledger row and `CHANGELOG.md`.
5. **Mutants.** Apply M1 to M16 one at a time, confirm the named test goes red, revert. Record each.
6. **Gates.** HANDOFF-280 lists them.
7. **Hand back.**
   - Run `just advance-cycle SPEC-132 verify` and mark the timeline's build line done.
   - Fill the HANDOFF-280 handback with a real `tokens_total` from your own session transcript per
     `docs/cost-tracking.md` "Measuring a cycle": anchor on your session UUID, not a text grep, with
     `basis: transcript`.
   - Run `just handback-sync SPEC-132`.
   - Push and open the PR. Do not merge it. jysf merges every PR.
