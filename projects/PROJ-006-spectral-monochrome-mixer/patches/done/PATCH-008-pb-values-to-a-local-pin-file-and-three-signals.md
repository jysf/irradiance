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
  id: PATCH-008
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: ship  # patch | verify | ship  (collapsed from a spec's 5)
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
      tokens_total: 33092833
      estimated_usd: 23.72
      duration_minutes: 240
      recorded_at: 2026-12-08
      notes: "Patch cycle in a side session started by the PROJ-006 orchestrator: the -PB values moved to a generated, gitignored local pin file (scripts/local-pins.py), the test support that merges it and skips without it, the cfg(test) warp geometries and perf_bench figures made synthetic, pb-guard with a red-proof and CI steps, semver-check-offline, the mix CA fuzz seeds red-proved by a planted panic, cost-audit's quoted session_count message, just test three ways (1,253 passed each), PR 490. A FLOOR measured before the cost commit and CI wait from transcript a9c7931c-fa87-477a-a38a-0458288993a1.jsonl (136 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 272 + cache-creation 423,610 (all 1-hour) + cache-read 31,545,753 + output 121,913, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Re-measured at ship over the transcript up to the orchestrator's fix-up message (lines before 1473; 143 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 288 + cache-creation 428,629 (all 1-hour) + cache-read 32,537,323 + output 126,593 = 33,092,833, 23.72 USD at the same rates; the floor was 32,091,548 and 23.06."
    - cycle: patch
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5854522
      estimated_usd: 3.86
      duration_minutes: 30
      recorded_at: 2026-12-08
      notes: "Fix-up of the verify's punch list (HANDOFF-254, PR 491) in the same patch session, on a new branch from main 9c3267c: V-1 test comments, V-2 perf_bench support comments, V-3 pb-guard's exact check for comma-grouped and exponent spellings with red-proof cases 2a and 2b, the value sweep, just test three ways. A FLOOR measured before the cost commit and CI wait over the turn's part of transcript a9c7931c-fa87-477a-a38a-0458288993a1.jsonl from the orchestrator's message (23 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 48 (0.0002 USD) + cache-creation 32,535 all 1-hour (0.33) + cache-read 3,775,759 (1.89) + output 15,652 (0.39), at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Re-measured at ship over the rest of the transcript from the orchestrator's message (line 1473 on; 34 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 70 + cache-creation 40,350 (all 1-hour) + cache-read 5,791,735 + output 22,367 = 5,854,522, 3.86 USD at the same rates; the floor was 3,823,994 and 2.60."
    - cycle: verify
      handoff: HANDOFF-254
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 11804491
      estimated_usd: 8.31
      duration_minutes: 50
      recorded_at: 2026-12-08
      notes: "Verify of PATCH-008 in a side session. FLOOR measured before the commit and CI wait from transcript aefddece-2054-417f-878c-b32000948d00.jsonl (57 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 114 + cache-creation 125,129 (all 1-hour) + cache-read 8,550,075 + output 30,673, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Punch list: three -PB-derived figures left in test comments and two pb-guard blind spots; the package is clean. Re-measured at ship over the whole transcript (73 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 148 + cache-creation 141,737 (all 1-hour) + cache-read 11,619,156 + output 43,450 = 11,804,491, 8.31 USD at the same rates; the floor was 8,705,991 and 6.29."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3326956
      estimated_usd: 2.86
      duration_minutes: 35
      recorded_at: 2026-12-08
      notes: "Ship in a side session started by the PROJ-006 orchestrator: the verify cost synced by handback-sync, the patch, fix-up and verify floors re-measured over their whole transcripts, CHANGELOG Fixed entry, three signals marked done, STAGE-044 backlog ticked, archive, just test with the corpus and pin file (1,253 passed, 0 failed, 1 ignored). A FLOOR measured before the commit, push and CI wait from transcript ed3ab7e0-41d0-46e9-a7fe-3343bf3cc0f0.jsonl (29 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 60 + cache-creation 90,658 (all 1-hour) + cache-read 3,222,562 + output 13,676, at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x."
  totals:
    tokens_total: 54078802
    estimated_usd: 38.75
    session_count: 4
---

# PATCH-008: the -PB values move to a local pin file, and three tooling signals

## Problem

The Photography Blog sample files under the corpus paths containing `-PB` (the Leica Q3,
M11 and SL3 bodies) carry no licence. Values derived from them were committed: the
manifest's three `[[file]]` blocks (sizes, SHA-256s, raw checksums, preview digests), the
Q3 and SL3 `WarpRectilinear` sets and active areas in `src/warp.rs`'s test geometries, the
M11 row of `tests/leica_colour.rs` `PINS`, its Q3 and SL3 rows of `OPCODE_PINS` and
`DEVELOPED_PINS`, the SL3 bad-column counts, the Q3, SL3 and M11 mix scratch lengths, the
Q3 and SL3 rows of `tests/develop_scratch.rs`, and the Q3-measured figures in
`tests/perf_bench.rs`. Measured on a copy of main (`80bc39f`) with the guard this patch
adds: 29 pin-shaped literals beside a `-PB` name, and 126 literals equal to a value of the
pin file (`src/warp.rs` 28, the manifest 23, `develop_scratch.rs` 6, `leica_colour.rs` 61,
`perf_bench.rs` 8).

Three signals were scheduled for the next hygiene patch:

1. `semver-check-recipe-does-not-name-the-offline-baseline`: `just semver-check` fetches its
   baseline from crates.io; under the no-download rule each cycle had to find the cached
   0.2.7 source by itself.
2. `no-fuzz-seed-reaches-the-mix-ca-arm`: no committed seed reaches `mix_strips_shifted`.
3. `cost-audit-misreports-a-quoted-session-count`: a quoted `session_count` is refused, but
   the message says "0 sessions".

## Fix

1. **A local pin file.** `irradiance-local-pins.toml`, TOML, `schema = 1`, by default at the
   corpus root (`$IRRADIANCE_CORPUS_DIR/irradiance-local-pins.toml`), or wherever
   `IRRADIANCE_LOCAL_PINS` points. It holds the three `-PB` `[[file]]` entries, copied
   verbatim from the old manifest, and `[pins."<path>".<section>]` tables (u64 digests as
   hex strings, floats written to round-trip exactly). It is never committed: `.gitignore`
   names it, and the generator refuses an unignored path in a work tree.
   - **Regeneration.** `just local-pins` (`scripts/local-pins.py`) rebuilds it from git
     history: it reads the manifest, `tests/leica_colour.rs` and `tests/develop_scratch.rs`
     at `80bc39f` (the last commit that held them; `--rev` to change) and writes 3 entries
     and 11 pin tables, then parses its own output. `--out` and `--force` as usual. It
     needs no -PB file and no network.
   - **`tests/support/corpus.rs`.** `Manifest::load` merges the pin file's entries when it
     is present; `load_committed` refuses a `-PB` entry in the committed manifest.
     `Manifest::entry` returns `None` (with an eprintln) for a local-only path when there is
     no pin file, so the test skips that body, and panics as before for any other missing
     entry. `LocalPins::section` panics naming the missing table and the generator.
     `holds` and `expected_count` replace hard-coded totals.
   - **Tests.** `leica_colour.rs`, `develop_scratch.rs` read the moved rows from the pin
     file and skip them without it; the committed M10 and Q2 rows are unchanged.
     `corpus_manifest.rs`, `previews.rs`, `ifd_reader.rs`, `plane_oracle.rs`,
     `develop_threaded.rs` and `colour_sdk_stage3.rs` count and look up through the new
     helpers. `perf_bench.rs`'s parser and selection tests use synthetic figures and the
     path `SYNTHETIC-Q3/body.dng`; what they test (parsing and arithmetic) is unchanged.
   - **`src/warp.rs`, the `cfg(test)` module only.** `leica_geometries()` holds the CC0 Q2
     set and a synthetic 9600x6400 geometry with hand-picked coefficients. The bisection
     test uses the Q2 green set; the hostile-magnitude test the Q2. No library code
     changed: `DEVELOP_VERSION` and `MONO_MIX_VERSION` are untouched.
   - **`examples/corpus-status.rs`** says whether the pin file is present.
   - **A guard.** `scripts/pb-guard.py` (`just pb-guard`, CI `cost-data`) scans the tracked
     code (src, tests, examples, fuzz, scripts, Cargo.toml, the justfiles). Check 1, always:
     no pin-shaped literal (hex of 8 or more digits, 32- or 64-character hex strings, floats
     with 8 or more significant digits, integers of 6 or more digits) on a line naming a
     `-PB/` path or the 6 lines after it. Check 2, when the pin file is present: no value of
     the pin file anywhere in scope. It refuses an empty scan. Prose in docs, specs and the
     CHANGELOG is out of scope, as the brief says. `scripts/pb-guard-red-proof.sh`
     (`just pb-guard-red-proof`, CI) runs it on a temp copy with a synthetic pin file and
     plants a `-PB` path beside a hex (check 1) and a pinned hex far from any name (check
     2), checks that docs prose passes and that an empty scan is refused. Why a guard: the
     values reached the tree through ordinary test pins, and a reviewer cannot tell a
     -PB-derived digest from any other; check 1 runs in CI without the file, check 2
     locally where the file exists.
2. **`just semver-check-offline baseline="0.2.7"`** finds `irradiance-<baseline>` in
   `$CARGO_HOME/registry/src/index.crates.io-*`, refuses if it is missing, and runs
   `cargo semver-checks --baseline-root` with `CARGO_NET_OFFLINE=true`, default features
   and then all features. `just semver-check`'s comment says it downloads.
3. **`examples/fuzz-seeds.rs`** gains `colour_ca_seed()`: PATCH-007's colour seed plus an
   `OpcodeList3` with one three-plane `WarpRectilinear` (synthetic coefficients, centre
   0.5). Written as `fuzz/seeds/develop/mono-mix-colour-ca-default.tiff` (option `0x40`),
   `mono-mix-colour-ca-alpha-half.tiff` (`0x48`, alpha 0.5) and
   `fuzz/seeds/demosaic/colour-cfa-calibrated-ca.tiff` (the same 14-byte tail as
   PATCH-007's). Every other seed is byte-identical.
4. **`cost_totals_mismatch`** (`scripts/_lib.sh`) keeps each total as written; a value that
   is not a bare number still compares as 0, and the message quotes it and adds, for
   example, `session_count "4" is not a bare number, read as 0`.

## Failing Tests

- **The guard.** On a copy of main's tree with the generated pin file: check 1, 29
  findings; check 2, 126. On the branch: both clean (386 files; 84 pin values). Red-proof
  green.
- **`tests/corpus_manifest.rs`, six `patch008_*` tier-A tests** on a synthetic path
  (`SYNTHETIC-PB/plant.dng`): the committed manifest holds no local-only entry and a
  planted one is refused; merge adds only local-only entries, once; the pin file may hold
  only local-only entries and must say `schema = 1`; values (including awkward floats)
  read back exactly; a missing table names itself; a missing committed entry still panics.
- **Item 4, `scripts/cost-audit-red-proof.sh`**, a quoted-count case: red on main's
  `_lib.sh` (the message says "and 0 sessions"), green after.
- **Item 3, the fuzz smoke.** A scratch copy with a panic planted as the first statement of
  `mix_strips_shifted`, the CI command, the corpus emptied first: with the branch's seeds,
  `develop` exit 1 and `demosaic` exit 1, both while loading the seeds, at the plant; with
  main's seeds, `develop` exit 0 (1,010,929 runs in 61 s) and `demosaic` exit 0 (1,659,640
  runs in 61 s).
- **Item 2.** `just semver-check-offline` on the branch: both feature surfaces against the
  cached 0.2.7 source, offline, 202 checks, 202 pass, 58 skip, no semver update required;
  `just semver-check-offline 9.9.9` exits 1 naming the directory it looked for.
- **The whole suite, `just test` three ways** (corpus at the Tier-B directory):
  - pin file present: 17/17 present, local-pins present; 1,253 passed, 0 failed, 1 ignored.
  - `IRRADIANCE_LOCAL_PINS=/nonexistent`: 14/14 present, local-pins SKIP; 1,253 passed,
    0 failed, 1 ignored.
  - `IRRADIANCE_CORPUS_DIR` unset: 0/14 present; 1,253 passed, 0 failed, 1 ignored.
- **Gates:** `just validate`, `cost-audit`, `cost-audit-red-proof`, `gate-audit`,
  `pb-guard` (with and without the corpus), `pb-guard-red-proof`, `fmt-check`, `lint-ci`,
  `lint-fuzz`, `doc-check`: all exit 0.

## Callers checked

- `Manifest::load` is called by every tier-B test; `load_committed` only by
  `corpus_manifest.rs`. Every lookup of a `-PB` path goes through `entry`, `holds` or
  `expected_count`.
- Value-by-value audit of the files naming a `-PB` path, and what stays:
  - `tests/metadata_oracle.rs`, `ifd_reader.rs`, `plane_oracle.rs`,
    `colour_sdk_stage3.rs`, `develop_threaded.rs`, `examples/perf-bench.rs`'s body list,
    `scripts/sdk-stage3.sh`: path names only, no values. Their expectations come from the
    manifest entry, now in the pin file, or are generic bounds shared with the CC0 files.
  - The black 512 and white 16383 asserts apply to every no-bad-photosite file, the CC0 Q2
    included.
  - `perf_bench.rs`'s M11 path in the body-selection test: a name, no value.
  - `src/color.rs`'s test width 9536: a bare frame width, not a pixel or digest value;
    changing it would reach beyond the `cfg(test)` helper the brief allows in `src/`.
  - The filter-presets example and tests only assert that no `-PB` path is used.
  - Rustdoc, CHANGELOG and spec prose that quotes figures stays, per the brief.
- CI `cost-data` runs both new guard steps; nothing else calls the scripts.

## What this does NOT fix

- History: the values stay in earlier commits; no rewrite, per the brief.
- Prose figures in rustdoc, specs and the CHANGELOG.

## Verification (independent — KEPT)

Run in a SEPARATE session/agent from the patch pass (HANDOFF-254).

- Run the project's full gate suite, `just test` three ways (pins, pins missing, no
  corpus), `just pb-guard` and its red-proof.
- Confirm the failing tests now pass and no existing test regressed.
- Output: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

- **Branch / PR:** `patch/patch-008-pb-values-to-local-pins`, PR 490 (https://github.com/jysf/irradiance/pull/490)
- **Fix summary:** every committed value derived from the -PB files moves to a local,
  generated, gitignored pin file that tier-B tests read when present; a guard keeps them
  out; three tooling signals fixed.
- **New decision emitted:** none.
- **Reflection (1 line):** a guard like pb-guard from the day a no-licence file entered
  the corpus would have kept every pin out of the tree; add the marker check when a corpus
  source is admitted.
- **Defect-catch-stage:** `escaped`

## Verify punch list — fix-up (HANDOFF-254, PR 491)

The verify returned ⚠ PUNCH LIST: three figures derived from the -PB files left in test comments, and two spellings the guard's exact check missed. Fixed in a fix-up turn of the patch session on a new branch cut from main at `9c3267c` (both PR 490 and PR 491 merged), branch `patch/patch-008-fixup-punch-list`, PR 493 (https://github.com/jysf/irradiance/pull/493).

- **V-1.** Test comments no longer carry -PB-derived figures:
  - `tests/leica_colour.rs` AC8 doc (the SL3's bad-photosite counts, column ranges and the crop's last column);
  - the `SPEC-112` verify doc (the Q3 and SL3 scratch lengths and C values);
  - `tests/colour_sdk_stage3.rs`'s module doc (the SL3's bad-column range).

  Each keeps its meaning in words, or points to the local pin file. The Q2's figures (CC0) stay.
- **V-2.** `tests/support/perf_bench.rs`'s two sample-line comments now show the synthetic figures `tests/perf_bench.rs` already uses (976563 kB; 1000000512 bytes), not the Q3-measured peaks.
- **V-3.** `scripts/pb-guard.py`'s exact check now:
  - also searches each line with the commas between digit groups removed (the original form too);
  - parses every number with a decimal point or an exponent and compares it by value, catching a pin float in exponent notation and an integer pin written as an exponent.

  `scripts/pb-guard-red-proof.sh` gains cases 2a (`987,654,321` in a comment) and 2b (`1.23456789012e-1`), both against the synthetic pin file. With main's guard: 2a red ("passed the exact check"), and, with 2a skipped, 2b red. With the fix: every case green.
- **Sweep.** Every value of the local pin file, plus every literal removed by PR 490 from the five files it emptied, was searched over every tracked file, in plain, comma-grouped, underscore-grouped and parsed-number (exponent) forms. With the new guard, the in-scope code tree has 0 findings. The only hits in code are not -PB-derived: the CC0 Q2's own scratch literals in `tests/leica_colour.rs` (they sat on a line PR 490 rewrote), a coincidental entry of the generated table in `src/tone_table.rs`, and the bare frame width in a `src/color.rs` test that the patch pass left (see Callers checked). Spec, handoff, CHANGELOG and decision prose still quotes figures, as the brief allows.
- **Tests.** `just test` bare, three ways, each 1,253 passed, 0 failed, 1 ignored:
  - corpus with the pin file: 17/17 present, local-pins present;
  - the pin file moved aside, then restored byte-identical: 14/14 present, local-pins SKIP;
  - `IRRADIANCE_CORPUS_DIR` unset: 0/14 present.

  `fmt-check`, `lint-ci`, `doc-check`, `gate-audit`, `pb-guard` (with and without the corpus) and `pb-guard-red-proof` all exit 0.

## Ship

- Add a CHANGELOG entry under `[Unreleased] → Fixed`.
- Append cost sessions (patch + verify metered; ship null-with-note), then
  compute `cost.totals`. `just handback-sync PATCH-NNN` transcribes the verify
  handoff's handback into `cost.sessions` and recomputes the totals;
  `just cost-audit` fails if the totals are not the sum of the sessions.
- `just advance-cycle PATCH-NNN ship`, then `just archive-patch PATCH-NNN`.
- **No stage bookkeeping** — a patch attaches to the project, not a stage.

**Shipped 2026-12-08.** The verify (HANDOFF-254) approved after the fix-up (PR 493); V-1 to
V-3 are fixed there and need no further disposition. The ship added the CHANGELOG
`[Unreleased] → Fixed` entry, synced the verify cost, re-measured the patch, fix-up and
verify floors over their whole transcripts, recorded its own cost as a floor, marked the
three signals done, and ticked STAGE-044's backlog (this patch was framed there as item 1).
