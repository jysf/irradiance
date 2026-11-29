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
  id: HANDOFF-215
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-28
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-107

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

# HANDOFF-215: A benchmark harness for the colour, warp and mixer entries with a recorded baseline

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-107` to `claude-opus-5` (acting as
implementer) for the **build** cycle: `examples/perf-bench.rs`, its tested support module,
the `just perf-bench` recipe, and the first baseline run committed with the STAGE-041
summary.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-107-a-benchmark-harness-for-the-colour-warp-and-mixer-entries-wi.md`
  (the "How it works" list, the flag table, the entry table and the failing tests are the
  contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The shape to copy:** `examples/unpack-timing.rs` and its recipe at `app.just:458`.

### Decisions that apply

- `DEC-091` (new, proposed) — the measurement contract: a child per (body, entry), best of 5
  after 1 warm-up, T = 8, the OS peak from `/usr/bin/time`, attribution against a load
  child, the digest gate, and the TOML baseline. Accepted at ship.
- `DEC-010` — dev-only dependencies; `toml` is already one, so no new dependency.
- `DEC-016` — caller-owned buffers. The harness allocates dst and scratch outside the timed
  loop, as a caller would.
- `DEC-088` item 2 — with a mandatory warp the threaded colour forms fall back to the
  single-thread body; expect equal times on the Q2, Q3 and SL3.

### Constraints that apply

- `no-new-top-level-deps-without-decision` — none is added. No `libc`, no criterion.
- `no-copyleft-dependencies` — unchanged graph.
- `library-not-application` — nothing under `src/` changes; the harness is an example.
- `#![forbid(unsafe_code)]` (AGENTS.md §5) holds in spirit for the example too: no `unsafe`,
  no FFI.

### Prior related work

- SPEC-069 / `examples/unpack-timing.rs` — the timing-example shape and its machine lines.
- SPEC-100 (PR 377, 381) — the warped colour develop and its FU-3 and FU-4; the pins in
  `tests/leica_colour.rs:672-705`.
- SPEC-099 — the CA step and FU-8.

### Facts the design probe measured (2026-11-28, release, this machine)

Apple M4 Pro, 14 cores, 48 GiB, macOS 26.6.2. A throwaway example, one run per entry under
`/usr/bin/time -l`. Its source is outside the repo, at
`~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/spec-107-design-probe.rs.txt`.

- Q3, load (read + parse + unpack): 213,057,536 B max RSS. The file is 90,079,744 B and
  `src` is 121 MB.
- Q3 `develop_color_into`: 4.59 s, 1,060,208,640 B RSS, footprint 1,059,800,120 B, digest
  `3a822d1812f19464`.
- Q3 threaded at 8: 4.51 s, the same peak and digest.
- Q3 `srgb_linear_plane_into`: 2.63 s, 698 MB, `c6f67381a8b94593`.
- Q3 `mono_mix_plane_into` (LUMA): 2.45 s, 456 MB, `97329ab81317c5ec`.
- Q3 developed mix: 3.40 s, 576 MB, `e92825ab103f946b`.
- Q2 colour: 3.56 s, 844 MB, `15fde0a3aad3b45e`. Q2 mix: 2.73 s, 467 MB, `0ade89425f876db3`.
- SL3 colour: 4.78 s, 1,048 MB, `1d8d6442e403cd46`. SL3 mix: 3.49 s, 564 MB,
  `bf5fe5e4fe7a7c6c`.
- M11 colour: 1.38 s, 708 MB, `fb382cb038df474b`. M11 mix: 1.21 s, 356 MB.
- Pixel 7 Pro colour: 0.44 s, 128 MB, `21dfc243670b020e`.
- Q2 Monochrom `develop_into`: 0.78 s, 466 MB, `70ee1ab38fe6582a`. Its
  `develop_color_into` returns `NotAColorFilterArray`, and its developed mix errors too, so
  the colour entries are `n/a` on it.
- `develop_into` also runs on every CFA body (it develops the mosaic as mono). For example,
  Q2 0.79 s, `1c1ca269399d11ad`. So `develop` is measured on all six.
- The FNV digest matched every pinned value it was compared with: colour u16 and the
  default mix on the Q2, Q3 and SL3.
- The `/usr/bin/time -l` stderr block has the lines `   <n>  maximum resident set size` and
  `   <n>  peak memory footprint`; use the probe's Q3 colour text as the BSD fixture.

### Watch-outs found at design

- The child's stdout must carry only its one result line; anything else breaks the parse.
- `vec![0; n]` is lazily mapped. Do not pre-touch the buffers.
- Run children one after another, never in parallel.
- A full sweep at the defaults takes about 12 minutes; run it in the background.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests, never a
  file, a crop or an image.
- `reports/` holds only `daily/` and `weekly/` today; `reports/perf/` is new.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags.

## Expected Deliverables

- `examples/perf-bench.rs`, `tests/support/perf_bench.rs`, `tests/perf_bench.rs` (the 12
  failing tests in the spec, passing).
- `app.just` recipe `perf-bench *ARGS`, and one line in AGENTS.md §6.
- `reports/perf/stage-041-baseline.toml` from a full default run on a clean commit of the
  build branch, and a `## Baseline` section in the STAGE-041 file.
- In the handback: the AC3 red-proof output (the mutated copy exits 1, the control exits
  0), the AC4 attribution arithmetic for the Q3 colour row, the AC5 band check, the AC6
  empty-corpus run, and the total wall time of the sweep.
- `just test`, `just lint-ci`, `just fmt-check`, `just doc-check` and `just validate`
  green. A PR against `main` from `feat/spec-107-perf-bench`, referencing HANDOFF-215,
  SPEC-107, STAGE-041, PROJ-006 and DEC-091.

## Out of Scope

- Any change under `src/` or to `Cargo.toml`; any optimisation (the later STAGE-041 specs).
- A CI job that runs the harness, or any time or memory gate.
- Allocation counting, `unsafe`, FFI, new dependencies.
- Bodies beyond the six.
- Reordering the STAGE-041 backlog from the baseline. Report what the baseline suggests in
  the handback; the orchestrator decides.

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
