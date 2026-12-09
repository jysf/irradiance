---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-256
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-125

project:
  id: PROJ-006
  stage: STAGE-044
repo:
  id: irradiance

handback:
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 16487873          # REAL combined count — what cost-audit reads
  estimated_usd: 11.54           # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 13
  branch: claude/spec-125-verify
  pr: 497
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "FLOOR, measured before the handback commit, the push, the PR and the CI wait. Transcript 9091e484-75c8-47ff-9ec5-dc61620e8cc2.jsonl (this session's tool-results directory carries that id; scratchpad s/782970953291), 84 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 170 + cache-creation 199,399 (all 1-hour) + cache-read 16,231,153 + output 57,151, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript span to the measurement. Approved at 27f8347; V-1 (the colour refusal covers any malformed recognised opcode in OpcodeList1) fixed in wording; V-2 to V-7 low or nit."
  synced_at: 2026-12-08
---

# HANDOFF-256: Verify irradiance 0.3.0 release, the spectral monochrome mixer (SPEC-125)

## Delegation Summary

`claude-opus-5` (acting as architect, the PROJ-006 orchestrator) hands `SPEC-125` to a cold
`claude-opus-5-5` session (acting as verifier) for the **`verify`** cycle of the 0.3.0
release's Phase 1 prep: PR 496 (`release/0.3.0-prep`, head `44bc509`, HANDOFF-255's
handback). The candidate is `27f8347` (the version bump); the commits after it change only
the CHANGELOG, the README and records. Nothing is tagged or published, and the verifier
must not tag, publish or download.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-125-irradiance-0-3-0-release-the-spectral-monochrome-mixer.md`
  ("Cold verify (the second delegated cycle)", Build work steps 1 to 11, the Release
  Notes, the internal record, the Pre-Flight and the Phase 2 runbook).
- **Build handback:** HANDOFF-255, with three findings (the colour develop's optional
  `FixBadPixelsConstant`; the vacuous post-bump semver recipe; `DevelopPath::MonoMix`).
- **The model:** SPEC-095 (0.2.7, `projects/PROJ-005-public-dng-writer-for-the-onyx-darkroom/specs/done/`)
  and its cold verify HANDOFF-199.

### Decisions that apply

- `DEC-006`, `DEC-028`, `DEC-083`, `DEC-084`, `DEC-096`, `DEC-100`, `DEC-101`, `DEC-102`,
  `DEC-103`.

### Constraints that apply

- `library-not-application`, `no-new-top-level-deps-without-decision`, `license-policy`.
- No network: every cargo command offline; `just semver-check-offline` only; no `cargo
  publish`, not even the dry run. Nothing derived from a -PB file is committed, quoted or
  digested. `just test` bare.

## Expected Deliverables

A verdict on PR 496: the cut point and the PROJ-007 guard; the manifest; the offline
semver check (the recipe and release-type minor, default and all features); the packaged
crate from the verifier's own `cargo package --offline` (list, contents, the write,
no-default, docs and wasm32 lanes, `package-targets-check`, its own consumer); pb-guard on
the tree and the package; the CHANGELOG and notes against the diff since `v0.2.7` (at
least one changed input per class read in the code, every `scratch_len` line against the
code); the README examples compiled; `doc-check`; `just test`. Doc and record fixes on the
release branch only if trivial; anything in `src/`, `tests/`, `examples/` or fuzz is a
punch-list item.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Output exactly ONE of:
✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Tagging, publishing, a GitHub release (Phase 2 is the maintainer's); merging.
- Any change to `src/`, `tests/`, `examples/`, fuzz or `Cargo.toml`.
- PROJ-007 and PROJ-008 files.

## Return Criteria — how to hand back

Fill the `handback:` front matter and the `## Handback` section; set both statuses to
`completed`; return the verdict.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/spec-125-verify` (https://github.com/jysf/irradiance/pull/497), cut from `release/0.3.0-prep` at
  `44bc509` (established with `/usr/bin/git`); the verify PR targets
  `release/0.3.0-prep`. Not merged, tagged or published.
- **Completed at:** 2026-12-08
- **For `verify`:** ✅ **APPROVED at `27f8347`**
  (`27f8347b0612aae5d0d13f08b4517e8c76f75bb1`), with the wording fix V-1 made on this
  branch. Everything after `27f8347` changes no `src/`, test, fuzz, example or
  `Cargo.toml` line.

**Evidence** (re-run here; the build's numbers not reused). Scratch work in this
session's scratchpad: a clean detached worktree of `27f8347` (with the main checkout's
ignored `Cargo.lock`, see V-4), a detached worktree of `v0.2.7`, the unpacked package,
and scratch crates.

1. **Cut point and PROJ-007 guard.** `git diff --stat v0.2.7 27f8347 -- src Cargo.toml`:
   13 files, +14,985 / −2,964, all modified, none added or removed (12 under `src/` plus
   `Cargo.toml`). `git log v0.2.7..27f8347 -- src Cargo.toml`: 34 commits, SPEC-091 to 093,
   097 to 100, 108 to 112, 114 to 123, PATCH-006 to 008, and the bump; no PROJ-007,
   PROJ-008 or other project's commit. The `SPEC-10[2-6]|DEC-090|PROJ-007` grep over the
   `src` diff is empty (exit 1); `src/dng/` holds `mod.rs` and `write.rs`. `git diff --stat
   27f8347 44bc509` touches only `CHANGELOG.md`, `README.md` and three SPEC-125 records.
   `origin/main` is still `4cde67d` (an ancestor of the PR head); no SPEC-102 build PR is
   merged; no `v0.3*` tag locally or on origin.
2. **Manifest.** `git diff v0.2.7 27f8347 -- Cargo.toml` is the version line only
   (`0.2.7` to `0.3.0`).
3. **Semver** (`cargo-semver-checks 0.51.0`, offline, baseline the cached 0.2.7 source).
   `just semver-check-offline` exits 0 but reads `v0.2.7 -> v0.3.0 (major change)`, `0
   checks: 0 pass, 260 skip`, both feature sets: the build's finding 2, reproduced (V-2).
   The same offline command with release-type minor: `assume minor change`, `202 checks:
   202 pass, 58 skip`, "no semver update required", with default features and with all
   features. `size_of::<irradiance::Error>()` is 40, align 8, on 0.2.7 and on the package,
   each with and without `write` (four scratch crates).
4. **The packaged crate.** `cargo package --offline` on the clean `27f8347` tree: `Packaged
   22 files, 2.4MiB (541.6KiB compressed)`, verified, exit 0; 75 example/test "not
   included" warnings and three `yanked` warnings (V-3). `cargo package --list --offline`
   on `27f8347` and `v0.2.7`: identical, 22 paths. Unpacked: `.cargo_vcs_info.json`
   `sha1` `27f8347b0612aae5d0d13f08b4517e8c76f75bb1`; the manifest has version `0.3.0`,
   `rust-version = "1.90"`, features `fuzzing`, `irr`, `test-fixtures`, `write` (all
   empty), an empty `[dependencies]`, dev-dependencies `ssimulacra2` and `toml` only, `irr`
   with `required-features = ["irr"]`, and `[package.metadata.docs.rs] features =
   ["write"]`. In the unpacked package: `cargo build`, `--features write`,
   `--no-default-features` and `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --features
   write` exit 0 with no warning (the docs hold `color::FilterPreset`, `dng::write` and
   `opcode::DevelopPath`); with rustup's cargo first on `PATH`, `cargo build --target
   wasm32-unknown-unknown` with and without `write` exit 0. `just package-targets-check`
   green.
5. **My own consumer** (release build, path dependency on the unpacked package with
   `write`; CC0 files and the K-3 III only). It asserts `DEVELOP_VERSION == "9"` and
   `MONO_MIX_VERSION == "1"`. For the Leica M10 `f5381888.dng` and Q2 `L1000750.DNG`:
   `mono_mix_plane_into` with every `FilterPreset::ALL` entry reproduces each of the
   build's ten FNV-1a digests in the internal record; the developed mix with `Red`
   reproduces the build's two digests, and with `Ortho` too. For both presets
   `develop_with_into_threaded` at 1, 3 and 4 threads (into a pre-filled buffer),
   `develop_with_scratch_into_threaded` at the same counts sized by
   `scratch_len_threaded`, and `develop_with_scratch_into` sized by `scratch_len` are all
   byte-equal to `develop_with_into`; a scratch one sample long gives
   `DevelopScratchWrongLength`. A second run printed byte-identical output. Cross-version:
   the K-3 III Monochrome through `develop_into`, 6192×4128, `ab4b018e2b8cc1cd` on the
   unpacked 0.3.0 and on the cached 0.2.7 (two crates). A consumer without `write` naming
   `irradiance::dng::write::EXIF_BLOCK_BASE` fails with `E0433`, "gated behind the `write`
   feature". A counting global allocator: `develop_with_scratch_into` with `mono_mix` set
   (M10, Q2) and without (K-3 III), at `warp_alpha` 1 and 0, made 0 allocations, so the
   headline's "allocates nothing" holds under the mix too.
6. **-PB.** `just pb-guard` on the tree (`44bc509`) with `IRRADIANCE_CORPUS_DIR` set:
   check 1 over 389 tracked files, 0 findings; check 2, 84 pin values, 0 findings. The
   unpacked package copied, `git init`, `git add -A`, then `scripts/pb-guard.py --root`:
   16 files, 0 findings; 84 values, 0 findings. The packaged `leica_geometries()` holds
   "Q2" and "synthetic 60 MP" only. The packaged `src/` mentions a -PB model once, in a
   `warp.rs` comment that gives a prose timing; no value. My evidence quotes nothing
   measured on a -PB file.
7. **CHANGELOG and notes against the diff.** `Error`: 78 variants at 0.2.7, 85 on the
   package; the 7 added are the notes' list, none removed; their `kind()` arms match the
   notes (`InvalidRowRange`, `InvalidMixWeights`, `MonoBufferWrongLength` `CallerError`;
   `MixRowOutOfRange`, `UnsupportedWarpFold`, `LjpegReshapedTileUnsupported`
   `Unsupported`; `LjpegRestartIntervalNotWholeRows` `Corrupt`); `ErrorKind` is the same
   three at both. `DevelopPath::MonoMix` and `SensorGeometry` are present, and the notes
   name both (the build's finding 3, upheld). `DEVELOP_VERSION` is `"9"` (was `"8"`),
   `MONO_MIX_VERSION` `"1"` and new. **`scratch_len`:** 0.2.7's `layout_len` gives
   `(fix, warp)` 0, `P`, `2A`, `P + A`; 0.3.0's, reached when `mono_mix` is `None`, gives
   0, `P`, `A`, `P`; `non_identity_warp` and `validate_warp_alpha` are identical in both,
   and the `fix` lookup is the same call. So exactly SPEC-120's two arms change against a
   released length, as the notes say; the `mono_mix` arm and `scratch_len_threaded` are
   new. **One changed input per class, read in the code or run:**
   - decoded pixels: SPEC-116's padded rows apply to 12 and 14 bits only (`plane.rs`),
     as the notes say;
   - refused with a different error: the Q2 Monochrom through `develop_color_into` is
     `UnsupportedRequiredOpcode { list: 1, id: 4 }` on 0.2.7 and `NotAColorFilterArray`
     on 0.3.0 (run on both);
   - new refusals: the writer walks all three opcode lists under every framing and
     returns `UnsupportedOpcodeVersion` before the cut's allow-list (`dng/write.rs`),
     where 0.2.7 walked only list 1, only under a cutting framing, with no version
     check; `LjpegRestartIntervalNotWholeRows` at header parse;
   - **the build's finding 1, re-checked by running both versions.** On the Nikon D300S
     with an injected `OpcodeList1`, 0.2.7 developed every optional case to the
     unmodified output and refused a malformed mandatory `FixBadPixelsConstant` as
     `UnsupportedRequiredOpcode`; 0.3.0 changed the output with a valid optional constant
     and returned `MalformedOpcodeParams` for a malformed optional `FixBadPixelsConstant`
     (first or second), `GainMap` and `WarpRectilinear`, and for the mandatory one. The
     build's wording covered only the first `FixBadPixelsConstant` (V-1, fixed).
   The rest of the notes (Added, Known limitations, the writer, the frozen presets and the
   negative-weight line, both version strings) read true against the code and the
   CHANGELOG; the notes quote no -PB value.
8. **README.** None of its eight `rust` blocks is a doctest: nothing includes
   `README.md` into the crate, so `cargo test --doc` never compiles them (V-5). I compiled
   and ran all eight in my consumer (glued to the held M Monochrom Typ 246 and the M10):
   the usage block, the Bayer block, the two develop-options blocks, the new mixing block
   (its digest equals the developed mix's), the parallel plane decode (equal to
   `unpack_into`), previews and the writer. The new threaded-develop prose and the "starts
   no thread unless you call a `_threaded` develop" sentence hold: the non-threaded colour
   entries pass one thread, and `run_bands` spawns `bands − 1` threads. `just doc-check`
   on `27f8347`: 2 feature surfaces, 0 rustdoc warnings.
9. **`just test`**, bare, on `44bc509` (`src/` identical to `27f8347`) with
   `IRRADIANCE_CORPUS_DIR` and `IRRADIANCE_DNG_VALIDATE` set: "corpus: 17/17 present",
   exiftool and dnglab present, "local-pins: present", "dng-validate: present". 76 test
   results, doctests included: 1,253 passed, 0 failed, 1 ignored, exit 0. The SDK
   stage-2, stage-3 and colour lanes printed SKIP, by design.

**Punch list.**

- **V-1 (medium, fixed here, wording):** the new colour refusal is wider than the
  CHANGELOG and notes said. `parse_fix_bad_pixels_constant` walks the whole `OpcodeList1`
  and parses every recognised opcode's parameters, so a malformed optional
  `FixBadPixelsConstant`, `GainMap` or `WarpRectilinear`, at any position, now refuses the
  colour develop that 0.2.7 ran. Fixed in the CHANGELOG's SPEC-098 release correction, the
  notes' "New refusals" line and the internal record.
- **V-2 (low, follow-up after the tag; build finding 2 upheld):** `just
  semver-check-offline` runs 0 checks on a 0.x minor bump and still prints "no semver
  update required". The release-type minor run is the real evidence and passes 202 of 202
  both ways. The recipe should take the release type.
- **V-3 (low, for the maintainer at Phase 2):** the packaged `Cargo.lock` pins `serde`,
  `serde_core` and `serde_derive` 1.0.229, which the registry index now marks yanked;
  `cargo package` warns. They are dev-dependency packages only (`toml`), so no library
  consumer resolves them, and the lock only matters to `cargo install --features irr`. The
  build's record says "no other warning", so the yank is newer than the build or its index.
  `cargo publish` will print the same warning; updating the lock is the maintainer's call.
- **V-4 (low, environment):** `Cargo.lock` is ignored, so a fresh offline tree resolves
  `serde_derive` 1.0.230, which is not in the local cache, and `just
  semver-check-offline` fails with "attempting to make an HTTP request". It worked here
  with the main checkout's lock. Not a release defect; worth a line in the recipe's comment.
- **V-5 (low, follow-up, carried from 0.2.7's verify):** the README's examples are
  compiled nowhere in CI. All eight compile and run (item 8). A `#[doc = include_str!]`
  doctest module or an example target would pin them; a `src/` or tests change, after the
  tag.
- **V-6 (nit, follow-up after the tag; build finding 1's doc gap upheld):**
  `DEVELOP_VERSION`'s `"9"` paragraph names SPEC-115 to 117 but not the colour develop's
  optional `FixBadPixelsConstant`, which also changes pixels across 0.2.7 to 0.3.0.
- **V-7 (nit, follow-up):** no test pins `develop_with_scratch_into`'s zero allocations
  with `mono_mix` set (`tests/develop_scratch_alloc.rs` covers the mono develop); my
  counting allocator found 0 on the M10 and Q2.

### Cost self-report

- **Tokens (total):** 16,487,873 (a FLOOR: measured before the handback commit, the PR and the CI wait)
- **Estimated USD:** 11.54 per component under `docs/cost-tracking.md` "Pricing" (5 and 25 USD
  per million, cache reads 0.1x, 1-hour cache writes 2x)
- **Duration (minutes):** 13 (first to last transcript line at measurement)
- **Source of the number:** this session's own transcript (`9091e484-75c8-47ff-9ec5-dc61620e8cc2.jsonl`; 84 unique messages, all `claude-opus-5-5`, no subagents), deduplicated by
  `message.id`, largest `output_tokens` per message, input + cache creation + cache read
  + output.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none. My fixes, wording and records only:
  - `CHANGELOG.md`: SPEC-098's release correction names the three opcodes and the
    mandatory case;
  - SPEC-125's Release Notes: the colour refusal line under "Breaking / action required";
  - SPEC-125's internal record: the widened finding and the probe;
  - the SPEC-125 timeline's verify line, and this handoff.
- **Follow-up work identified:** V-2, V-5, V-6 and V-7, all after `v0.3.0` is tagged; V-3
  is the maintainer's call at Phase 2.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only the environment: the ignored `Cargo.lock` made the first offline semver run fail
   on a fresh tree, and the wasm32 lane needs rustup's `rustc` as well as its `cargo`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `parse_fix_bad_pixels_constant` validates the whole list (its rustdoc says so).
   The reconciliation framed finding 1 around "the first `FixBadPixelsConstant`", which is
   what the lookup returns, not what it refuses.

3. **If you did this task again, what would you do differently?**
   — Run the changed-input probe on both versions first, with injected opcode lists on a
   file both versions read: it settled finding 1's real extent in one run.
