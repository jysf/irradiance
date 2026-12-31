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
  id: HANDOFF-267
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-30
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-129

project:
  id: PROJ-002
  stage: STAGE-046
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

# HANDOFF-267: Build SPEC-129, a Catmull-Rom option for the lens-correction warp

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `SPEC-129` to `claude-opus-5` (acting as `implementer`, a separate
Claude Code session in its own worktree) for the **build** cycle. The task is to add `DevelopOptions::warp_kernel`
and `warp::apply_warp_with_into`, in the shape `DEC-106` fixes. With default options, nothing that exists today may change by a bit.

**Start only when both are true:** the design PR (SPEC-129, DEC-106, this file) is merged to `main`, and the 0.3.2 release PR
(531) is merged and tagged. The option ships in the release after 0.3.2.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-002-bayer-colour-develop/brief.md`
- **Stage:** `./projects/PROJ-002-bayer-colour-develop/stages/STAGE-046-an-optional-sharper-lens-correction-kernel.md`
- **Spec:** `./projects/PROJ-002-bayer-colour-develop/specs/SPEC-129-a-catmull-rom-option-for-the-lens-correction-warp.md`. The contract is its design, the probe's expected values, AC1 to AC10, the
  failing tests, the rule-clause map, mutants M1 to M11 and the moved assertions.
- **Decision:** `./decisions/DEC-106-a-sharper-warp-kernel-is-an-opt-in-develop-option-and-bilinear-stays-the-default.md`
  (proposed; it is accepted at ship). The maintainer approved the names on 2026-12-30.
- **Build prompt:** `./projects/PROJ-002-bayer-colour-develop/specs/prompts/SPEC-129-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-106`: the exact arithmetic, where the kernel applies and where it does not.
- `DEC-058`: a default `DevelopOptions` equals `develop_into` forever, and a new field needs no version bump.
- `DEC-059`: `warp_alpha` and the `FullActiveArea` bounds rule, both unchanged.
- `DEC-084`, `DEC-095`, `DEC-101`: the developed mix, its parity rule, and the framed warp all callers share.
- `DEC-087`: the per-plane colour step, which stays bilinear.
- `DEC-102`: the same bytes at every thread count.

### Constraints that apply

- `test-before-implementation`, `oracle-must-be-shown-red`: tests land first against a stub and are seen red.
- `no-panics-on-untrusted-input`: no indexing, no `unwrap`, no unchecked arithmetic in `src/`.
- `provenance-recorded-per-algorithm`: one ledger row, class 1. No RAW engine or image library source may be read.
- `no-new-top-level-deps-without-decision`: `[dependencies]` stays empty.
- `one-spec-per-pr`.

### Prior related work

- `SPEC-064` (`warp_alpha`, the last warp option), `SPEC-112` and `SPEC-120` (the framed warp and its threads).
- `docs/reviews/2026-12-30-ir-review-01/probe/src/bin/kerneldesign.rs`: the design prototype. It is our own code, so it may be
  read. Do not copy it into the test as the reference: AC3 asks for one written from `DEC-106`.

## Expected Deliverables

- Every test in SPEC-129's `## Failing Tests` passes, and only the listed assertions move.
- The enum, the field, `apply_warp_with_into`, the routing, the fuzz bit and its two seeds, the two benchmark entries, and the docs in the spec's §7.
- A PR against `main` from `feat/spec-129-warp-kernel`. Its description lists this handoff, the spec, stage, project and decisions, "new DEC:
  none (DEC-106 was proposed at design)", the provenance row, the red-proof counts and the AC9 table.
- The gates, run and named in the handback:
  - `just test` (it already passes the all-features flag);
  - `just lint`, `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just fmt-check`;
  - `just doc-check`, plus `rustup run stable cargo doc` with warnings denied, because CI's rustdoc is newer;
  - `just wasm-check`, `just msrv`, `just validate`, `just decisions-index --check`;
  - `just semver-check-offline` against the newest released baseline that is cached, `minor`. Name the baseline used. If 0.3.2 is not cached, say so and do not download it;
  - `just fuzz-seeds`, then the develop target for 60 seconds.

## Out of Scope

- Lanczos3, a strength control, or a change of default.
- Options on the colour develop, or any change to the per-plane chromatic-aberration step.
- Onyx, and cutting a release.
- Speed work beyond what AC9 needs. If AC9 fails, stop and report the figures; do not widen the bound.

## Watch-outs (read before the first edit)

- **The argument limit.** `warp_framed_planned` already takes seven arguments, clippy's default maximum. Prefer carrying the kernel with
  the radial plan or map (as `with_stride` does) to an eighth argument and a new `allow`.
  Choose the sampler once, outside the pixel loop.
- **The clamp area.** Clamp the taps to the `ActiveArea`, not to the wider plane `stride` walks. M8 is the only test that sees this, and only with
  the bad-pixel fix, the 65535 border and a crop that reaches the edge.
- **What tests cannot see.** Rows before columns, a fused multiply-add and Horner weights gave no difference on F1 or F2. Write the
  arithmetic exactly as `DEC-106` item 3 does. Verify checks it by reading.
- **The pins come from outside the library.** If a digest or a mutant count differs, stop and report it. Do not re-record it. The same goes for a difference on the x86_64 CI leg.
- **The citation.** Keys 1981 was not opened at design. Confirm it from the paper or its abstract page, or leave it out.
- **AC9 timing.** Measure on an idle machine and record the load. The `main` binary for `--against` does not know the new entries; that is
  expected, since only `develop` and `develop_threaded` are compared with it.
- **Line numbers.** The spec's were read at `a43449e`, and the 0.3.2 release may have moved them. Find the code by name.
- **Corpus files are read only.** Put no path, name or location of a photograph in the repo or the PR.
- Commit bodies are plain prose with no code tokens, or the push is rejected. Use `/usr/bin/git` and stage explicit paths.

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
