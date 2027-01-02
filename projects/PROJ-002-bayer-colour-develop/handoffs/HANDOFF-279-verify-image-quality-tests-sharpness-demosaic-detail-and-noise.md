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
  id: HANDOFF-279
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2027-01-01
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-131

project:
  id: PROJ-002
  stage: STAGE-048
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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-6                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 5573272               # REAL combined count — what cost-audit reads
  estimated_usd: 3.51              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 24
  branch: verify/spec-131-image-quality
  pr: https://github.com/jysf/irradiance/pull/561
  completed_at: 2027-01-01               # YYYY-MM-DD
  notes: "Floor: own transcript summed while the session was live, 27 message ids, no subagents; the handback commit and push come after. Input 54, cache creation 208116 (1-hour), cache read 5325944, output 39158, priced at the claude-opus-5-6 rates HANDOFF-214 records. Verdict approved at 61e3168c with FU-1 and FU-2."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2027-01-01
---

# HANDOFF-279: Verify SPEC-131, image-quality tests

## Delegation Summary

The STAGE-048 orchestrating session (acting as `architect`) hands `SPEC-131` to a cold session (acting as `verifier`) for the **verify** cycle.
The build is PR 559, head `61e3168c8bff95024efca5771f2e131ca66c49e6`, open and not merged; its handback is in HANDOFF-275. The file under review will be the
safety net for the later demosaic fix, so what matters is that it cannot be fooled. The builder's report is a claim, not evidence.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-002-bayer-colour-develop/brief.md`
- **Stage:** `./projects/PROJ-002-bayer-colour-develop/stages/STAGE-048-image-quality-tests-for-the-developed-picture.md`
- **Spec:** `./projects/PROJ-002-bayer-colour-develop/specs/SPEC-131-image-quality-tests-sharpness-demosaic-detail-and-noise.md`
- **Build handback:** HANDOFF-275, read last
- **Verify prompt:** `./projects/PROJ-002-bayer-colour-develop/specs/prompts/SPEC-131-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During verify"

### Decisions that apply

`DEC-024`, `DEC-031`, `DEC-052`, `DEC-084`, `DEC-106`.

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `one-spec-per-pr`, `no-new-top-level-deps-without-decision`.

## Expected Deliverables

- A verdict, with findings labelled `SB-N` (ship-blocking) or `FU-N` (follow-up), in this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-131`.
- A verify PR against `test/spec-131-image-quality` that holds only paperwork. PR 559 merges first.

### The verify contract

1. `just test` with the corpus, and every gate HANDOFF-275 lists, on the final head.
2. AC6 again, with the verifier's own ten faults and the unchanged control. The build edited the file after its own fault run, so this run counts.
3. An independent oracle for the warp figures and a sample of the others.
4. Attacks: an improvement goes red; no test can pass while measuring nothing; every figure the spec names is checked; faults the spec did not list;
   whether the header and the failure messages explain the values.
5. CI's `rust / test` on the verified head, read once.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Any edit to `tests/image_quality.rs` or `src/`, a wider band or a re-recorded value.
- Merging, or starting the ship cycle.
- Coloured pictures, a gap the spec states and accepts.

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

- **Branch / PR:** `verify/spec-131-image-quality`, https://github.com/jysf/irradiance/pull/561
- **Completed at:** 2027-01-01
- **All acceptance criteria met?** yes, AC1 to AC8. Two follow-ups below, none ship-blocking.
- **For `verify`:** ✅ **APPROVED at `61e3168c`** (the head of PR 559), with follow-ups.

#### Gates (run by this session, macOS arm64, all exit 0)

- `just test` with the corpus: one complete run, 1,460 passed, 0 failed, 1 ignored. The only skips were the four optional Adobe SDK cross-checks, which are not set up here.
- `just lint`, `just lint-ci` (clippy 0.1.101), `just lint-no-allow`, `just fmt-check`, `just doc-check`, `just msrv`, `just validate`, `just cost-audit`, `just decisions-index --check`,
  and also `just name-length-check` and `just pb-guard`. `just decisions-audit --changed` is advisory and exits 0.
- **x86_64:** CI's `rust / test` (job 164909298888, ubuntu, x86_64) succeeded on `61e3168c`. Its log shows all eight `image_quality` tests `ok`, with the same bands, in 3.84 s.
- **AC8 time:** 2.5 s in a debug build, 7.7 s on one test thread. The limit is 15 s.
- **AC7:** the build changes one test file, the changelog and its own documents. `src/`, `Cargo.toml` and the existing tests are untouched.
- **`AGENTS.md` checks 10 to 12:** no parser, no new library algorithm and no dependency, so there is no fuzz target, provenance row or licence to check.

#### 1. The library faults (AC6, and check 9)

My own ten, written from the spec's table into scratch copies of `61e3168c` outside the worktree, each replacement checked to match the expected number of times. Cells are figures outside
their band; "-" is a green test.

| Fault | Demosaic (540) | Noise (9) | Mix (72) | Fringe (36) | Colour warp (6) | Warp (32) | Demosaic rewrite | Warp rewrite |
|---|---|---|---|---|---|---|---|---|
| none | - | - | - | - | - | - | - | - |
| P | 294 | 6 | 66 | 36 | 5 | - | red | - |
| P1 | 228 | 6 | 46 | 28 | 2 | - | red | - |
| C0 | 290 | 6 | 70 | 36 | 3 | - | red | - |
| G0 | 206 | 9 | 36 | 16 | - | - | red | - |
| G1 | 218 | 9 | 36 | 16 | 6 | - | red | - |
| G2 | 202 | 9 | 34 | 16 | 4 | - | red | - |
| D1 | 138 | 6 | 30 | 12 | - | - | red | - |
| W1 | - | - | - | - | 6 | 16 | - | red |
| W2 | - | - | - | - | 3 | 4 | - | red |
| W3 | - | - | - | - | - | 16 | - | red |

Compared afterwards, every cell equals the build's table, so the later lint edit changed nothing. I also re-ran the red-first commit `58e46cb1`: all eight tests fail, with the counts the build reports.

#### 2. The independent oracle

Written in Python from `SPEC-031`'s text, the DNG colour model and the kernels' definitions, without the test's helpers or the design probe. I compared all of these figures, not a sample.

| Figures | Compared | Largest gap, the file's measured figure against mine |
|---|---|---|
| Demosaic error, four phases, and the spread over the phases | 540 | 0.00000 (equal as printed) |
| Mix | 72 | 0.0001 |
| Fringe | 36 | 0.0003 |
| Colour develop's warp | 6 | 0.0001 |
| Warp | 32 | 0.0011, against a band of 0.005 |
| Noise, with a different random generator and four seeds | 9 | 0.0034; my seeds differ among themselves by up to 0.003 |

- The warp figures that the test computes from the weights equal mine in all 32 cases, to the five printed decimals.
- On straight lines the demosaic error also has a closed form, `(1 - cos w) |g - 1/2| / (g sqrt 2)`. It gives the spec's red and blue figures to three decimals, except warm blue on the two finer lines, where the spec says black clamps.
- Every expected value in the file's table equals the spec's, and every band is the spec's.

#### 3. Attacks

- **Two-sided: yes.** I balanced the channels before the demosaic and used the patent's divisors, the likely shape of the later fix. Six of the eight tests go red, and figures that improve are among the red ones: balanced red across at
  44/128 goes from 0.550 to 0.000, its fringe from 0.480 to 0.000, and its red-filter mix from 0.599 to 0.000. The counts are 312 of 540, 66 of 72 and 36 of 36, and my oracle predicted each of them.
- **Measuring nothing: not possible in the ways I tried.** An optional warp instead of a mandatory one turns 6 of 6 red, and so does a colour develop that skips the warp. Figures forced to NaN are all counted as outside. An emptied demosaic loop
  fails with "nothing was measured". The rewrite tests assert the number of samples compared. Every report is asserted, and the fault runs need at least one figure outside.
- **Every figure is checked.** With the bands shut, the file prints 695 distinct figures: 432 demosaic errors (3 lights, 4 directions, 3 finenesses, 3 channels, 4 phases), 108 spreads, 72 mix, 36 fringe, 9 noise, 6 colour
  warp and 32 warp (2 kernels, 2 axes, 4 finenesses, kept and error). That is all the spec names.
- **Faults the spec did not list.** "File" is this file; "rest" is the other tests, run without the corpus on the faults the file missed.

| Fault in the library | File | Rest |
|---|---|---|
| Output one pixel to the left: `demosaic_into` / the fused path the developed pictures use | red / red | |
| Red and blue swapped: `demosaic_into` / fused | red / red | |
| One Bayer phase wrong: `demosaic_into` | red | |
| One Bayer phase wrong: fused path only | **missed** | red, 8 tests |
| Interior path only: `demosaic_into` / fused | red / red | |
| Border path only: `demosaic_into` | red, by the rewrite | |
| Border path only: fused | **missed** | red, 45 tests |
| Threaded demosaic only | **missed** | red, 3 tests |
| Colour develop, no warp, one pixel to the left | **missed** | red, 29 tests |
| Colour develop, 2% darker | red | |
| Colour develop's warp, nearest pixel: along x / along y | red / **missed** | along y: red, 15 tests |
| Softened by 1% and by 3% in `demosaic_into` | red / red | |
| Cubic with one outer weight 10% stronger; cubic replaced by bilinear; cubic one pixel off; bilinear 0.1 pixel off along y | all red | |

- **A small softening of the developed pictures only.** By my oracle, mixing each pixel with 1% of its four neighbours moves no mix or fringe figure past its band, 1.3% moves 2, and 2% moves 16. That is the resolution of a 0.01 band.
- **What the file tells a reader.** The header says clearly that the values record today's output, are not targets, and must not be re-recorded just to pass. A failure prints every figure of that test. The message itself does not say any of this; see FU-1.

#### Findings

No ship-blocking finding.

- **FU-1 (message).** A failure says only "N of M figures are outside their band". Someone who sees just CI's log is not told that the limits are two-sided, that an improvement fails too, or not to re-record. One sentence in
  `assert_all_inside` would do it. The two rewrite tests stop at the first picture that differs and do not say that a deliberate demosaic change must be made in the rewrite too.
- **FU-2 (coverage, for the demosaic fix's spec).** The mix, fringe and colour warp figures cover RGGB, one thread and the middle of the picture only, and the colour warp lines along x only. That is what the spec asks. It matters for
  the fix because `demosaic_into` is not given the light in this file: a fix that balances the channels in the developed pictures would be measured by the mix and the fringe alone, on one Bayer phase. Other tests catch all five missed faults today, mostly by comparing one path
  with another or with pinned bytes. The fix's spec should add the other three phases and a position-sensitive colour figure along with the coloured pictures it already owes.

### Cost self-report

- **Tokens (total):** 5,573,272 (a floor)
- **Estimated USD:** 3.51
- **Duration (minutes):** about 24
- **Source of the number:** Floor: own transcript summed while the session was live, 27 message ids, no subagents; the handback commit and push come after. Input 54, cache creation 208116 (1-hour), cache read 5325944, output 39158, priced at the claude-opus-5-6 rates HANDOFF-214 records. Verdict approved at 61e3168c with FU-1 and FU-2.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by this verify. The build's one, W2 along x only, is a fair reading: the spec names no axis, and my W2 along x gives the same counts.
- **Follow-up work identified:** FU-1 and FU-2, for the ship to disposition.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The colour warp's "output green" is the developed sRGB green, which carries some of the blue error. My first oracle used the camera's green and was off by up to 0.018.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the full suite alone first. Running the fault copies beside it made both slower.
