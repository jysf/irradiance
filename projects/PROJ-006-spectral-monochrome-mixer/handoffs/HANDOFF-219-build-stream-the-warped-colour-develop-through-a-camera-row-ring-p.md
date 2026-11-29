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
  id: HANDOFF-219
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-11-29
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-109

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

# HANDOFF-219: Stream the warped colour develop through a camera-row ring per band, output-identical

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-109` to `claude-opus-5` (acting as
implementer) for the **build** cycle: the warped colour develop holds, per band of crop
rows, a ring of the camera rows its gather reads and a four-row green ring instead of the
full camera buffer and green plane (`DEC-093`), one body for every thread count and
orientation, with every output unchanged and the sweep measured against the SPEC-107
baseline and SPEC-108's verify.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
  (its Design Notes are binding: output-identical is the gate)
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-109-stream-the-warped-colour-develop-through-a-camera-row-ring-p.md`
  ("The design", the acceptance criteria, the failing tests and the eight mutants are the
  contract)
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The design probe:**
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/spec-109-design-probe.rs.txt`
  and `spec-109-design-probe-output.txt` (outside the repo; a scratch crate against the
  public API, no source patched; raw arithmetic, a measurement aid only)

### Decisions that apply

- `DEC-093` (new, proposed) — the band driver: row bounds of `W`, crop-row bands with the
  hostile cap, `dst` by segments, the streamed band with a camera ring and a green ring, the
  miss count. Accepted at ship.
- `DEC-092` — the threading invariance, the CA halo `H = ⌈B⌉ + 1` (its `H − 1` mutant is
  equivalent) and the `u128` band edges, all kept; its two phases are what this replaces.
- `DEC-088` item 2 — the warped colour develop; `DEC-087` item 4 — the CA delay and its rows
  form; `DEC-044` — the band traversal equals the whole plane; `DEC-042` — the fused kernel
  whose green storage becomes a parameter.
- `DEC-091` — the measurement rule; AC5 to AC7 are against named rows.
- `DEC-009` — the panic-free lints: checked or saturating arithmetic, no indexing.

### Constraints that apply

- `no-panics-on-untrusted-input` — the bound, the plan and the ring must be total on any `W`
  (non-finite values, a zero-height plane, `threads = usize::MAX`).
- `no-new-top-level-deps-without-decision` and `no-copyleft-dependencies` — no new
  dependency; `std::thread::scope` only.
- `#![forbid(unsafe_code)]` — the segments come from `split_at_mut_checked`.

### Prior related work

- SPEC-108 (PRs 390, 391, 392, 396) and HANDOFF-218 — the banded warped body this replaces,
  the AC1 report it extends, and the narrow two-column strong-CA case this spec carries.
- SPEC-099 (`srgb_linear_plane_rows_shifted`) — the CA rows form the band develop repeats.
- SPEC-093 (`develop_rows_banded_in`, caller-owned work) — the band traversal to give a green
  ring.
- SPEC-107 — `just perf-bench` and `reports/perf/stage-041-baseline.toml`.

### Facts the design probe measured (2026-11-29, this machine)

Mac16,8, M4 Pro, 14 logical cores, release; every pixel of each `ActiveArea`.

- Q2 orientation 1, Q3 and SL3 orientation 8. Reach `max |sy − y|`: 256.7, 290.6, 24.2 rows.
  One row reads at most 193, 218 and 24 rows. The per-row low and high read rows are
  monotone in `y` on all three.
- Ring per band at 16-row tiles: Q2 206 rows (10.4 MB), Q3 230 (13.2 MB), SL3 38 (2.2 MB).
  Over 8 bands: 53.6, 67.4, 12.1 MB. At 64-row tiles: 70.9, 86.7, 33.9 MB.
- Camera rows developed across bands at T = 8: Q2 1.096×, Q3 1.093×, SL3 1.023× the
  `ActiveArea` height; the busiest band 1.165×, 1.161×, 1.029× an even share. At T = 1 the
  Q2 and Q3 develop 0.978×: the warps pull inward, so the edge rows are never read.
- A chunked develop (no kernel change) costs about twice the memory and three times the
  re-developed rows (the spec's Context); that is why the green ring is in scope.

### Watch-outs found at design

- **Pins first.** Compute AC2's tier-A digests on `main` before any change and commit them;
  the old body goes, so nothing else in tier A can say the bytes did not move.
- **Kernel change alone, first.** The green indexing as a type parameter with the plane
  everywhere; gates and the unwarped perf rows unchanged before the ring is built on it.
  The plane form must stay today's code (compute row offsets once per row).
- **The bound is the risk.** It must contain every read row for every radial `W`, including a
  cubic `f` with both critical points inside the crop. `row_bounds_contain_every_read`
  brute-forces it; a non-finite or out-of-argument case takes the whole `ActiveArea`.
- **Row completion.** Gather a tile only after the last `ActiveArea` column of its last
  needed row is in the ring; the CA delay hands a row on pixel by pixel.
- **Hostile cap.** Halve the bands while the rings sum past `A_h`; the cap bounds the rings,
  not the CA halo (SPEC-100 FU-2 stands).
- **Time is tight at T = 8.** The projection is about +8 % against SPEC-108 on the Q2 and Q3
  (ceiling +10 %). If it misses, report it with the band timings; do not widen AC6.
- The full sweep takes about 12 minutes. Run it in the background from a clean commit, on a
  quiet machine, and say in the handback what else was running.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.
- Commit-message bodies must be plain prose with no code tokens. The push ruleset rejects
  backticks, arrows and flags; reword rather than retry.

## Expected Deliverables

- The `src/color.rs`, `src/demosaic.rs` and `src/warp.rs` change implementing `DEC-093`, with
  the doc text the spec lists moved.
- The failing tests in the spec passing (the `main` pins, the AC1 report test, the overlap,
  hostile-cap and bound tests, the green-ring equality, `tests/colour_ring_alloc.rs`), and
  each of the eight pre-registered mutants shown red by a temporary patch (or argued
  equivalent, mutant 2), with the failing test named in the handback.
- `reports/perf/spec-109.toml`: the full `just perf-bench` sweep at the defaults from a clean
  commit of the build branch, exiting 0 against the committed baseline; the main-versus-branch
  corpus sweep's line count.
- In the handback: the AC5 to AC7 rows (peak and time, as ratios and in MB and ms), AC8 rows
  outside the noise band if any, the chosen `K`, and the sweep's wall time.
- One `CHANGELOG.md` `[Unreleased]` line.
- `just test`, `just lint-ci`, `just fmt-check`, `just doc-check`, `just lint-no-allow`,
  `just wasm-check` and `just validate` green. A PR against `main` from
  `feat/spec-109-camera-ring`, referencing HANDOFF-219, SPEC-109, STAGE-041, PROJ-006 and
  DEC-093.

## Out of Scope

- The green ring for any other colour caller (SPEC-109 FU-1, a stage candidate line).
- The unwarped colour develop's orientations 5 to 8, the sensor-geometry planes, the mixer,
  the developed mix and the CA step's own speed (SPEC-099 FU-8).
- Any output change, a public API change, a new dependency, `unsafe`, or a CI time gate.
- Replacing `reports/perf/stage-041-baseline.toml`.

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
