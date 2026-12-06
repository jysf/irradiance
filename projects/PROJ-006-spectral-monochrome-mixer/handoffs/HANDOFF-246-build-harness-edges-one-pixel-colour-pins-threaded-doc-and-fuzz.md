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
  status: pending                  # pending | accepted | completed | rejected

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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
