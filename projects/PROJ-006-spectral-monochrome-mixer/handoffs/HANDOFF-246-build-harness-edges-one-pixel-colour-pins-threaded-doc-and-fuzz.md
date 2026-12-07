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
  id: HANDOFF-246
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-06
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-122

project:
  id: PROJ-006
  stage: STAGE-041
repo:
  id: irradiance

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 9918678            # REAL combined count — what cost-audit reads
  estimated_usd: 7.31              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 34
  branch: feat/spec-122-harness-edges
  pr: 466
  completed_at: 2026-12-06         # YYYY-MM-DD
  notes: "FLOOR, measured live before the CI wait from this session's transcript 92d2e413-14df-4ac8-816e-b6e82ff9776e.jsonl (62 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 124 + cache-creation 154,796 (all 1-hour) + cache-read 9,727,820 + output 35,938 = 9,918,678, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Re-sum at the ship. Duration is the transcript first-to-last timestamp before the CI wait."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-246: Harness edges, one-pixel colour pins, threaded doc and fuzz

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-122` to `claude-opus-5` (acting as
implementer) for the **build** cycle: STAGE-041's last candidate. The perf harness refuses
a non-executable `--against` up front (exit 2), names the binary without children in a
rounds row, and takes several `--body` / `--entry` pairs per run; two colour tests pin a
1 x 1 and a one-pixel-wide `ActiveArea` on the warped colour path; the threaded develop's
rustdoc says to pass about the core count; the `develop` fuzz target checks the threaded
entries against the single-thread develop. No output and no measured number moves.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (the [XS] line this spec takes; SPEC-121's shipped line with FU-1 and FU-2)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-122-harness-edges-one-pixel-colour-pins-threaded-doc-and-fuzz.md`
  (the flag rule, the table wording, the ACs, the failing tests, the moved assertions,
  the mutants and their distinguishing fixtures are the contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe**, outside the repo, in
  `/Users/jyashinsky/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`:
  - **`spec-122-design-failing-tests.diff.txt`**: apply it first (`git apply`) on `main`
    (`add09b7` or later); rustfmt-clean and clippy-clean with the prototype.
  - `spec-122-design-prototype.diff.txt`: the rest of the change, lint-clean
    (`lint-ci`, `lint-no-allow`, `lint-fuzz`, `doc-check` exit 0 on it). It may be applied
    as it stands; check it against the spec rather than trusting it.
  - `spec-122-design-rounds-output.txt`: the two-pair rounds run against SPEC-120's binary.
  - `spec-122-design-fuzz.txt`: the prototype target's run and mutant M7's crash.
  - `spec-122-design-findings.md`: the probe in one page.

### Decisions that apply

- `DEC-091` items 7 to 9: the rounds mode, the slow-child rule, the digest gate. Unchanged;
  the harness is a dev tool, not a library surface.
- `DEC-102`: the threaded entries; rule 4 (the mix's scratch `A1 + B·(T + R + C)`, `B` up
  to the strip pass's rows) is what the new rustdoc paragraph explains. No rule changes.
- `DEC-095` item 1 and `DEC-093`: the map and the ring the colour fixtures pin.
- `DEC-060`: exact scratch (the fuzz block's scratch form).
- No new DEC (the spec's Non-Goals say why).

### Constraints that apply

- `test-before-implementation`: apply the diff, record the reds (37 compile errors in
  `tests/perf_bench.rs`; the two colour tests are guards and pass on `main`).
- `oracle-must-be-shown-red`: M1 to M5 red in a scratch copy with the failing test named;
  M6 and M7 were shown at design, re-run them if cheap.
- `no-panics-on-untrusted-input`: the fuzz block indexes nothing (`get`, `first`).
- `no-new-top-level-deps-without-decision`: none.

### Prior related work

- SPEC-113 (PRs 417 to 421): the rounds mode, `check_against`, `spawn_links`; its verify's
  FU-1 and FU-2.
- SPEC-114 (PRs 417, 423, 424, 426): `RadialMap`, the ring pins; its verify's V6, F-1 and
  F-3 (HANDOFF-230).
- SPEC-121 (PRs 460 to 464): the threaded entries; its verify's FU-1, FU-2 and the scratch
  fuzz copy `spec-121-verify-fuzz-develop-threaded.rs.txt` the new block follows.

### The design's probe, in brief

Mac16,8, M4 Pro, 14 cores, `main` `add09b7`.

- Red on `main`: `tests/perf_bench.rs` does not compile. Green on the prototype: 39 tests.
- V6 (M6) in a scratch copy: both colour tests red; `warped_colour_is_main_s_bytes`,
  `warped_colour_runs_the_ring_and_never_misses`, `a_cropped_warped_colour_is_main_s_bytes`
  green (the gap closed).
- `perf-bench --against Cargo.toml`: `is not executable`, usage, exit 2, no child.
- One rounds run with two pairs against SPEC-120's binary: exactly the two rows; the
  refused `develop_threaded` row prints this binary's 73.6 ms and `no children` for the
  other; M11 `mix_plane` 1.000.
- Fuzz: the prototype target 7,636,141 inputs in 301 s, no crash; M7 crashed it while the
  seeds loaded (`develop_with_into_threaded's output differs at 8 threads`).

### Watch-outs

- **The moved assertions are three, all in `tests/perf_bench.rs`** (spec "Moved
  assertions"); nothing else may move. If a colour pin disagrees on your branch, `src/`
  moved: stop and report, never re-pin.
- **`src/develop.rs` is doc comments only.** AC7 checks every changed line starts with
  `///`; keep the rustdoc's numbers as the spec words them (they are SPEC-121's verify
  measurements, not yours to re-measure).
- **The pairing rule has one surprise**, by design: `--body A --entry x --entry y` gives
  `(A, x)` and `(any, y)`. It is documented in the spec and the module doc; do not make
  the second `--entry` inherit `A`.
- **AC4 compares rows, not times.** Build `main`'s `perf-bench` in a scratch worktree, run
  each binary once at `--runs 1 --no-baseline --out <file>` and compare the `[[result]]`
  `body`, `entry` and `digest` keys in order.
- **Fuzz needs nightly through the shim:**
  `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run develop …`
  (`just fuzz-develop 600`). Its corpus directory is local; do not commit it.
- **Commit-message bodies are plain prose** (no backticks, arrows, flags, attributes);
  the push ruleset rejects code tokens. Reword, do not retry.

## Expected Deliverables

- The failing-tests diff applied and passing; the harness change, the rustdoc and the
  fuzz block per the spec's Outputs; the module docs of `examples/perf-bench.rs` and
  `fuzz/fuzz_targets/develop.rs` naming the new behaviour.
- The handback with AC1 to AC10's evidence: the reds, each mutant's failing test, the
  exit-2 line, the two-pair rounds table, AC4's row comparison, the fuzz run's last lines.
- A PR against `main` from `feat/spec-122-harness-edges`, its description per AGENTS.md
  §13: this handoff, SPEC-122, STAGE-041, PROJ-006, `DEC-091`, `DEC-102`, `DEC-095`;
  provenance "none — no new algorithm"; oracle: the identity on a 1 x 1 area and `main`'s
  pins, shown red by V6.

## Out of Scope

- Any change to library behaviour, `DEVELOP_VERSION`, `MONO_MIX_VERSION`, a pinned digest,
  or a threaded entry's scratch or threads (no cap: FU-1 is documentation only).
- An exact-match `--entry`, a `--row` flag, globbing; the filters in the results file.
- New fuzz targets or seeds; fuzz in CI; any `reports/perf/` file.
- PROJ-007 and PROJ-008 files; the STAGE-041 close (the ship and the orchestrator do that).

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `feat/spec-122-harness-edges`, [PR 466](https://github.com/jysf/irradiance/pull/466)
- **Completed at:** 2026-12-06
- **All acceptance criteria met?** yes, with one test strengthened (M2, below) and two
  run observations recorded (AC3's row count, the M11 `mix_plane` start-path artefact).
  Every probe's output is in the notes folder as `spec-122-build-evidence.md`.

**Reds first.** The failing-tests diff applied cleanly on `b5af2b3`:
`tests/perf_bench.rs` did not compile (37 errors, as at design); the two colour tests
passed on the base (guards, as designed). The prototype diff then applied cleanly.

**Changes beyond the prototype.** (1) The fuzz module doc said the thread byte was `1` for
a one-byte input; the code (and the spec) use `0`, so one thread; reworded, and the doc
now says why the seeds need no change. (2) `scratch_len_threaded`'s new sentence was one
over-long doc line; rewrapped. (3) `examples/perf-bench.rs`'s module doc now names the
pairing rule, the refused `--against` and the `no children` row (the prototype had not
touched it). (4) `spec122_an_against_that_is_not_executable_is_a_usage_error` gains modes
610 and 601 (see M2).

**AC by AC.**

- **AC1:** test green (modes 644, 600 refused with `not executable` and the path; 755, 700,
  711, 744, 610, 601 pass; `Cargo.toml` refused); the moved `rounds_and_against_arguments`
  assertion green. By hand: `perf-bench --against Cargo.toml --body Q3` printed
  `perf-bench: --against Cargo.toml is not executable` and the usage, exit 2, no `load
  peak` line.
- **AC2:** `spec122_a_rounds_row_names_the_binary_without_children` green. Real run,
  `--rounds 2 --runs 2 --against <SPEC-120's perf-bench, 79477a6> --body Q3 --entry
  develop_threaded --body M11 --entry mix_plane`: the old binary refused
  `develop_threaded` (`unknown entry`), and the row read
  `| LEICA-Q3-PB/leica_q3_01.dng | develop_threaded | 76.2 | no children | n/a | 73.4-76.2 |  | n/a |  |  |`;
  exit 1 for the refused children (unchanged rule). `main`'s binary now knows
  `develop_threaded`, so the refusal needs the older binary, as at design.
- **AC3:** `spec122_one_run_takes_several_body_entry_pairs`,
  `each_flag_value_reaches_its_own_field` and `usage_rejects_zero_and_junk` green. One
  `--rounds 2 --runs 2 --against <main's binary> --body Q3 --entry colour_u16 --body M11
  --entry mix_plane` run swept Q3 `colour_u16`, Q3 `colour_u16_threaded` and M11
  `mix_plane`: three rows, not two, because `--entry` is a substring (the maintainer kept
  substring matching) and `colour_u16` is in `colour_u16_threaded`. No product row
  (Q3 `mix_plane`, M11 `colour_u16`) was swept, which is what the AC guards. The AC2 run
  above, whose entries are not substrings of others, swept exactly its two rows.
- **AC4:** default `--runs 1 --no-baseline` sweep of the branch binary and of `main`'s
  (`b5af2b3`, built in a scratch worktree): 78 `[[result]]` rows each, `body`, `entry`
  and `digest` identical in order. One pair in reversed order (`--entry mix --body M11`
  on the branch, `--body M11 --entry mix` on `main`): the same 4 rows and digests.
- **AC5:** both tests green on the base and on the branch (corpus `just test`).
- **AC6:** M6 (V6) in a scratch worktree: both AC5 tests red;
  `warped_colour_is_main_s_bytes`, `warped_colour_runs_the_ring_and_never_misses` and
  `a_cropped_warped_colour_is_main_s_bytes` green. M5 red (below).
- **AC7:** the three entries carry the advice and the Q3 figures (122 MB, 884 MB,
  4.96 GB); `just doc-check` exit 0; every changed line of `src/develop.rs` starts with
  `///`.
- **AC8:** `just fuzz-develop 600`: `Done 15321823 runs in 601 second(s)`, exit 0, no
  crash; `just lint-fuzz` exit 0. M7 in a scratch worktree (the threaded entry flips the
  first output sample when `Ok` at two threads or more) crashed it with
  `develop_with_into_threaded's output differs at 8 threads` while the 38 seeds loaded,
  before `INITED`.
- **AC9:** `DEVELOP_VERSION` `"9"`, `MONO_MIX_VERSION` `"1"` untouched; under `src/` only
  the `src/color.rs` tests module and `src/develop.rs` doc comments change; every pin
  passes.
- **AC10:** `just test` (corpus set) 1,223 passed, 0 failed, 1 ignored, and the
  `lint-ci`, `fmt-check`, `doc-check`, `lint-no-allow`, `lint-fuzz`, `wasm-check`,
  `validate`, `cost-audit`, `decisions-audit` gates all exit 0. The four SKIP lines are
  the optional SDK and `dng_validate` cross-checks, whose environment variables are unset
  as usual.

**Mutants** (each in a scratch worktree, `src/` of this tree never touched):

- M1 (`check_against` back to `is_file` only): red on `spec122_an_against…`.
- M2 (mask `0o100`, owner only): **survived** the design's test, whose passing modes
  (755, 700, 711, 744) all carry the owner bit; the spec's "711 has execute for group and
  other but not only owner" does not distinguish an owner-only mask. With modes 610 and 601
  added, M2 is red, and so are a group-only (`0o010`) and an other-only (`0o001`) mask, all
  on `spec122_an_against…`.
- M3 (the old whole-row `no children` when either side is missing): red on
  `spec122_a_rounds_row…`.
- M4 (every flag, `--body` and `--entry` both, pushes a new pair): red on
  `spec122_one_run…` and `each_flag_value_reaches_its_own_field`. (A first run mutated the
  `--body` arm only; that half-mutant is red on `spec122_one_run…` alone, since a
  body-first flag list fills the pair either way.)
- M5 (`selects` as a product): red on `spec122_one_run…`.
- M6: above (AC6). M7: above (AC8).

### Cost self-report

- **Tokens (total):** 9,918,678 (a floor, measured live before the CI wait)
- **Estimated USD:** 7.31 (input 124, 1-hour cache writes 154,796, cache reads 9,727,820, output 35,938)
- **Duration (minutes):** 34, before the CI wait
- **Source of the number:** this session's transcript (`92d2e413-14df-4ac8-816e-b6e82ff9776e.jsonl`),
  per `docs/cost-tracking.md` "Measuring a cycle", priced per component per "Pricing".

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - Two passing modes (610, 601) added to the new `check_against` test, because the
    pre-registered M2 survived the design's fixture. A strengthening of a new test, not a
    moved assertion.
  - The prototype's fuzz doc said `1` for a one-byte input; corrected to the spec's `0`.
- **Follow-up work identified:**
  - **Start-path artefact in rounds (harness, not code).** With the branch's parent run
    from this worktree's long path, M11 `mix_plane` read self 1,412.9 to 1,434.2 ms against
    `main`'s 1,019.6 to 1,034.7 (1.390, disjoint), on three runs. The same branch bytes,
    copied to a path the length of `main`'s scratch tree, read 1.000; run as the `against`
    child of `main`'s parent, 1.001. The default sweep showed it the other way round
    (`main`'s binary 1,638 ms from its own path, the branch 1,038 ms). `link_both` puts the
    equal-length links under the parent's own build directory, so the link length still
    follows where the parent was built, and two binaries that differ in bytes can react
    differently to the same start offset. A ratio from a worktree with a long path can
    therefore move by up to 1.6x on this row with no code change. Worth a signal or an
    [XS] harness line (links under a fixed short directory, or a warning), not this spec.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the contract; the M2 fixture claim (711) was wrong, which the mutant
   showed at once. AC3's "exactly those two rows" did not allow for `--entry colour_u16`
   also matching `colour_u16_threaded`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The `SPEC-113` start-path finding (`spawn_links`' doc) matters to anyone reading a
   rounds ratio from a worktree; it was not in the watch-outs, and it cost one probe.

3. **If you did this task again, what would you do differently?**
   — Run the parent from a short scratch path for any rounds figure, and pick pair entries
   that are not substrings of other entries.
