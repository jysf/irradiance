---
# A PATCH is a lightweight fix to ALREADY-SHIPPED behavior (a bug or UX
# papercut) that adds NO new feature/command and doesn't warrant a full
# spec + stage. See AGENTS.md "Patch lane" and docs/decisions/DEC-003.
#
# Collapsed cycle: patch -> verify -> ship (design+build fused into one
# test-first pass; the INDEPENDENT verify is KEPT). It uses the same task.*
# schema as a spec, so `just validate`, `just cost-audit`, and `just status`
# treat a patch as first-class.

task:
  id: PATCH-009
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: patch                     # patch | verify | ship  (collapsed from a spec's 5)
  blocked: false
  priority: medium
  complexity: S                    # S | M  (an L fix is probably a spec, not a patch)

project:
  id: PROJ-006
  # No `stage:` — a patch attaches to the PROJECT, not a stage.
repo:
  id: irradiance

agents:
  implementer: claude-opus-5-5  # the patch pass (tier_map.build; DEC-005)
  verifier: claude-opus-5-5      # independent verify — KEPT (tier_map.verify; a separate session/agent)
  created_at: 2026-12-08

references:
  decisions: []                    # add a DEC only when there's a real decision

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 10495890
      estimated_usd: 8.03
      duration_minutes: 75
      recorded_at: 2026-12-08
      notes: "Patch cycle in a side session started by the PROJ-006 orchestrator: semver-check-offline takes the release type and refuses 0 checks, a missing lock or an uncached locked package (V-2, V-4), a publish-from-a-fresh-worktree runbook line (V-3), tests/readme_examples.rs (V-5), the DEVELOP_VERSION 9 rustdoc paragraph (V-6), the developed-mix allocation count on the CC0 Leica colour files (V-7), each red-proved in scratch copies; just test with the corpus and pin file. A FLOOR measured before the commit, push and CI wait from transcript d1935f70-d6b5-45da-a594-61786676a2ac.jsonl (62 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 126 (0.0006 USD) + cache-creation 169,258 all 1-hour (1.69) + cache-read 10,278,419 (5.14) + output 48,087 (1.20), at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x."
    - cycle: patch
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5834421
      estimated_usd: 4.55
      duration_minutes: 25
      recorded_at: 2026-12-08
      notes: "Fix-up of the verify's punch list (HANDOFF-257, PR 502) in a side session started by the PROJ-006 orchestrator, on a new branch from main e79d777: P-1 and P-2 the shared semver guard script (colour stripped, a positive count per feature set, the downloading recipe given the release type), red-proved through the real recipes with a stub cargo; P-3 the pinned README block count, red-proved with a block deleted in a scratch copy; P-6 the release-spec template and AGENTS.md lines; just test with the corpus (1,257 passed, 0 failed, 1 ignored). A FLOOR measured before the commit, push and CI wait from transcript 7d897ee6-50e7-4822-906b-f1b5f55238b7.jsonl (the session whose scratchpad is s/364982588688; 42 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 84 (0.0004 USD) + cache-creation 116,134 all 1-hour (1.16) + cache-read 5,696,776 (2.85) + output 21,427 (0.54), at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x."
  totals:
    tokens_total: 16330311
    estimated_usd: 12.58
    session_count: 2
---

# PATCH-009: post-0.3.0 tooling and test signals

## Problem

The SPEC-125 cold verify (HANDOFF-256) left six tooling and test follow-ups after the 0.3.0
tag, recorded as open signals at the SPEC-125 ship. The maintainer agreed to one patch for
them (V-2 to V-7 of that verify):

1. **V-2, `semver-check-release-type-on-a-0x-minor-bump`.** `just semver-check-offline`
   (PATCH-008) let cargo-semver-checks infer the release type. It reads 0.2.7 to 0.3.0 as a
   major change, runs 0 checks (260 skip), prints "no semver update required" and exits 0,
   on both feature surfaces: a green that checks nothing.
2. **V-3, `packaged-lock-pins-yanked-serde`.** A long-lived checkout's `Cargo.lock` pins
   serde, serde_core and serde_derive 1.0.229, since yanked; `cargo package` packs that lock
   and warns. They are dev-dependency packages (via `toml`), so no library consumer resolves
   them. The maintainer published 0.3.0 from a fresh detached worktree, so 0.3.0's packaged
   lock was resolved fresh.
3. **V-4, `ignored-cargo-lock-breaks-a-fresh-offline-semver-check`.** `Cargo.lock` is
   gitignored, so a fresh worktree has none. Offline, cargo resolves anew, picks
   serde_derive 1.0.230 (in the registry index, not downloaded) and the recipe fails with
   "attempting to make an HTTP request, but --offline was specified", leaving a new lock
   behind. Reproduced in this patch's own worktree, which had no lock.
4. **V-5, `readme-examples-compiled-nowhere`.** Nothing includes README.md into the crate,
   so no test or CI job compiles its eight Rust examples.
5. **V-6, `develop-version-9-doc-omits-colour-bad-pixel-change`.** `DEVELOP_VERSION`'s
   rustdoc for "9" names SPEC-115 to 117, but not SPEC-098's colour change (an optional
   `FixBadPixelsConstant` now applied, a malformed optional opcode now refused), which also
   changes output between 0.2.7 and 0.3.0.
6. **V-7, `no-alloc-test-for-the-developed-mix-scratch-develop`.** The signal's summary is
   partly wrong: `tests/develop_scratch_alloc.rs` already counts the developed mix on tier-A
   fixtures (SPEC-093 AC10, SPEC-100 AC5) and the Pixel 7 Pro. What no test counts is the
   mix on a file with a `FixBadPixelsConstant`: no tier-A mix fixture carries one, and the
   verify's 0-allocation result on the CC0 M10 and Q2 was its own probe.

## Fix

1. **V-2, `app.just` `semver-check-offline baseline="0.2.7" release_type="minor"`.** The
   release type is passed (`--release-type`), never inferred. `minor` is the default: the
   check that a release breaks nothing, this crate's policy for a 0.x minor bump. `patch`
   also runs the minor-level lints; `major` is refused (it checks nothing), as is any other
   value. A second guard: the recipe tees each run and fails one whose summary reports
   0 checks. The comment says why.
2. **V-4, the same recipe.** Before anything else touches cargo, it refuses when there is no
   `Cargo.lock`, saying why, and names the main checkout's lock to copy in (found through
   `git rev-parse --git-common-dir`), or a generic line outside a git checkout. With a lock,
   `cargo fetch --offline` must find every locked package in the cache first, or the recipe
   says so and prints cargo's error. It never resolves, writes a lock or downloads.
3. **V-3, a runbook line, no committed lock.** `projects/_templates/release-spec.md`
   Phase 2: publish from a fresh worktree of the tagged SHA (`git worktree add --detach`),
   or run `cargo update` first in an existing checkout, and `cargo package` must print no
   `yanked` warning before `cargo publish`. AGENTS.md "Publishing is the maintainer's" says
   the same in one sentence. Why not a committed lock: the signal's own analysis says the
   yanked packages are dev-dependencies only, the lock matters only to `cargo install
   --features irr`, and 0.3.0 already shipped clean this way; a committed lock would change
   how every worktree resolves and is a decision of its own, not a patch.
4. **V-5, `tests/readme_examples.rs`.** Each README `rust` block is copied verbatim into a
   function (in a `rustfmt::skip` module) whose parameters supply what the fragment uses
   (`sensor`, `raw`, `container`, `bytes`, `n`, `plane`, `max_pixels`); the first block,
   a whole program, sits in its own module. They compile under `cargo test` and are never
   called. `every_readme_rust_block_is_compiled_here` parses README.md's fenced `rust`
   blocks and requires each to appear in the file as whole lines (leading and trailing
   whitespace trimmed): edit a README example and it fails until the copy matches, and then
   the copy must compile. `the_check_catches_an_edited_block` pins the parser and matcher
   on synthetic Markdown. No new dependency, no change to README.md, `src/` or the rendered
   docs (the include-as-crate-docs route would have needed hidden `# ` lines that GitHub
   and crates.io render). The `write` block is `cfg(feature = "write")`; `just test` and
   CI's test job run `--all-features`.
5. **V-6, `src/lib.rs`.** One paragraph under `DEVELOP_VERSION`'s "9": SPEC-098 (`DEC-086`)
   changes colour output under it without a bump of its own; an optional first
   `FixBadPixelsConstant` is now applied, and a malformed optional `FixBadPixelsConstant`,
   `GainMap` or `WarpRectilinear` anywhere in `OpcodeList1` is now refused
   (`Error::MalformedOpcodeParams`); mono output does not change; no held file is one.
   Doc only; the constant stays "9".
6. **V-7, `tests/develop_scratch_alloc.rs`.**
   `the_developed_mix_allocates_nothing_on_the_cc0_leica_colour_files`: tier B, the CC0
   Leica M10 (`LEICA-M10/f5381888.dng`, no opcode lists) and Q2 (`LEICA-Q2/L1000750.DNG`,
   `OpcodeList1` and `OpcodeList3`), each under both framings and warp alpha 0 and 1 with
   orientation, `develop_with_scratch_into` with `mono_mix` at luminance weights: 0
   allocations, 0 bytes. Skipped without the corpus. The binary is already in `just test`'s
   debug re-run of the allocation tests.

## Failing Tests

Red before, green after, each in a scratch copy (never in `src/`). The raw outputs are in
the session's notes folder, outside the repository.

- **V-2.** On a 0.3.0 tree with the main checkout's lock: origin/main's recipe,
  `Checking irradiance v0.2.7 -> v0.3.0 (major change)`, `0 checks: 0 pass, 260 skip`,
  "no semver update required", both feature surfaces, exit 0. The branch's recipe on the
  same tree: `(assume minor change)`, `202 checks: 202 pass, 58 skip`, both surfaces, exit 0.
  `release_type=major`: refused, exit 1. The 0-checks guard: the branch's recipe with a stub
  `cargo` on PATH that prints the 0-checks summary and exits 0: "the run above reported
  0 checks; that is not a pass", exit 1.
- **V-4.** On a tree with no `Cargo.lock`: origin/main's recipe, exit 101, "attempting to
  make an HTTP request, but --offline was specified", and a `Cargo.lock` left behind. The
  branch's: exit 1, "no Cargo.lock here (it is gitignored, so a fresh worktree has none)",
  no lock written; in this patch's fresh git worktree it names the main checkout's
  `Cargo.lock` with a `cp` line. With a lock naming the uncached serde_derive 1.0.230: exit
  1, "Cargo.lock names a package that is not in the local cache", with cargo's error.
- **V-5.** Green on the branch: 8 README blocks, all found; the matcher test green. Red,
  three ways: (a) the README's end-to-end block edited (`develop_into` to `develop_intoo`),
  copy untouched: "1 of 8 README rust blocks are not copied verbatim", naming the block's
  first line; (b) the copy edited to match: `error[E0425]: cannot find function
  develop_intoo`, the test binary does not compile; (c) README and copy restored, `pub fn
  scratch_len` renamed in `src/develop.rs`: the library builds, the test binary does not
  (`cannot find function scratch_len`).
- **V-7.** Green on the branch with the corpus (the test prints nothing; a scratch probe
  confirmed both files load and only the Q2 carries `OpcodeList1`). Red: an allocation
  (`std::hint::black_box(Box::new(0u8))`) planted where the colour path resolves a
  `FixBadPixelsConstant` (`resolve_colour_bad_pixels`): the new test fails at
  `LEICA-Q2/L1000750.DNG StandardCrop alpha 0: allocated`, and the binary's other 14 tests
  pass. (An allocation planted per fixed photosite stays green: no photosite of the Q2's
  active area equals its `Constant`, so the per-photosite slow path is not reached.)
- **V-3, V-6.** Prose only; no red applies. `just doc-check` builds the new rustdoc link.

**The whole suite.** `just test`, bare, with `IRRADIANCE_CORPUS_DIR` at the Tier-B
directory and the local pin file present: 17/17 present, local-pins present; 1,257 passed,
0 failed, 1 ignored (PATCH-008's 1,253, plus the two README tests and the new allocation
test, counted twice by the debug re-run). `just validate`, `fmt-check`, `lint-ci`,
`doc-check`, `pb-guard`, `gate-audit` and `cost-audit`: exit 0. `just semver-check-offline`
on the branch, with the main checkout's lock copied in: 202 checks, 202 pass, 58 skip,
both feature surfaces.

## Callers checked

- `semver-check-offline` is called by no other recipe or CI job; the release-spec template
  and the PATCH-008/SPEC-125 records name it. The new parameter is positional and second,
  so `just semver-check-offline` and `just semver-check-offline 0.2.7` behave as the
  comment says.
- No `src/` code changed: the one `src/lib.rs` hunk is rustdoc. `DEVELOP_VERSION` stays "9",
  `MONO_MIX_VERSION` "1", no public API and no `Cargo.toml` change.

## What this does NOT fix

- `colour-develop-could-skip-a-malformed-optional-opcode` (a behaviour change, left open for
  the PROJ-006 code review).
- The recipe's default `baseline` stays 0.2.7: 0.3.0 is not in the local registry cache, so
  raising it now would make the recipe refuse; raise it once 0.3.0 is cached (the comment
  says so).
- A committed `Cargo.lock` (see Fix 3).

## Verification (independent — KEPT)

Run in a SEPARATE session/agent from the patch pass (HANDOFF-257).

- Run the project's full gate suite, `just test` with the corpus, `just semver-check-offline`.
- Reproduce each red above in a scratch copy and confirm green on the branch.
- Output: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

- **Branch / PR:** `patch-009-post-0-3-0-signals`, PR 501 (https://github.com/jysf/irradiance/pull/501)
- **Fix summary:** the offline semver check takes the release type and refuses 0 checks or
  a missing lock; a publish-from-fresh-worktree runbook line; the README's Rust examples
  compiled and kept in step by a test; the "9" rustdoc names SPEC-098's colour change; an
  allocation count of the developed mix on the CC0 Leica colour files.
- **New decision emitted:** none.
- **Reflection (1 line):** a check that can pass vacuously (0 checks, an empty scan) should
  fail on vacuity from the day it is written; pb-guard already refuses an empty scan, and
  semver-check-offline now refuses 0 checks.
- **Defect-catch-stage:** `verify` (the SPEC-125 cold verify found all six).

## Verify punch list — fix-up (HANDOFF-257, PR 502)

The verify returned ⚠ PUNCH LIST (approve with fixes at `9dc1fa8`): P-1 to P-3 low, P-4 to P-6 nit. The maintainer asked for P-1, P-2, P-3 and P-6 before the ship. Fixed in a side session on a new branch cut from main at `e79d777` (both PR 501 and PR 502 merged), branch `patch-009-punch-list`, PR 504 (https://github.com/jysf/irradiance/pull/504). No change to `src/`, `Cargo.toml`, `README.md` or `CHANGELOG.md`; no output or API change. P-4 (parser edge cases) and P-5 (no change asked) are left as they are.

- **P-1 (the 0-checks guard).** The guard moved to `scripts/semver-checks-guarded.sh`, which both semver recipes call. Each feature set's run is read with ANSI colour codes stripped and must print a `Checked [...] N checks` line with N above 0, and no such line may report 0. So a coloured zero, a missing or reworded summary line, and a vacuous run on only one feature set all fail. Red-proof: a stub `cargo` first on `PATH` (it never runs the real tool, so nothing touches the network) replays six outputs through the real recipe:
  - `just semver-check-offline` on origin/main: the coloured 0-checks line exits 0 and the missing summary exits 0 (the bypasses the verify found).
  - On the branch, the same two exit 1, and so do the plain 0-checks line on the default set and a good default run followed by a 0-checks `--all-features` run (the message names the `--all-features` run).
  - Controls on the branch: a plain 202-checks run and a coloured 202-checks run exit 0, and both feature sets were run (the stub's log shows two calls, the second with `--all-features`).
- **P-2 (`just semver-check`, the downloading form).** It now takes `release_type="minor"` and runs the same script: the same default, the same refusal of `major` and of anything but `minor` or `patch`, both feature sets, the same guard. It was not run for real, since it downloads its baseline. Proof is the code above plus the stub run through the real recipe: the stub's log shows `semver-checks --release-type minor`, then the same with `--all-features`. `patch` passes through as `--release-type patch`, `major` and `bogus` exit 1 before cargo runs, and the four bad outputs exit 1 here too.
- **P-3 (a deleted README block).** `tests/readme_examples.rs` pins `README_RUST_BLOCKS = 8` and asserts the README's count equals it. The message says to change it with the README and to add or delete the copy. Red-proof in a scratch copy with the second README block (the Bayer develop) deleted, built offline with the main checkout's lock: the fixed test fails ("README.md has 7 rust blocks, README_RUST_BLOCKS says 8"); origin/main's test passes the same copy. The worktree is green.
- **P-6 (the runbook).** The release-spec template's Phase 1 now names `just semver-check-offline baseline="<last published>" release_type="minor"`, why the release type is passed, `patch` for a patch release, the refusal of `major`, the positive-count guard, and the missing-lock refusal. The AGENTS.md command block gains a `semver-check-offline` line, and the `semver-check` line names its `release_type`.

## Ship

- Add a CHANGELOG entry under `[Unreleased] → Fixed`.
- Append cost sessions (patch + verify metered; ship null-with-note), then
  compute `cost.totals`. `just handback-sync PATCH-NNN` transcribes the verify
  handoff's handback into `cost.sessions` and recomputes the totals;
  `just cost-audit` fails if the totals are not the sum of the sessions.
- `just advance-cycle PATCH-NNN ship`, then `just archive-patch PATCH-NNN`.
- **No stage bookkeeping** — a patch attaches to the project, not a stage.
