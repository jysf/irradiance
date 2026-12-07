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
  id: HANDOFF-248
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5         # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-006

project:
  id: PROJ-006
  # No `stage:` — a patch attaches to the PROJECT, not a stage (projects/_templates/patch.md).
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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 11100455           # REAL combined count — what cost-audit reads
  estimated_usd: 8.11              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 90
  branch: claude/patch-006-verify-a54a43
  pr: 472
  completed_at: 2026-12-07         # YYYY-MM-DD
  notes: "Independent verify of PATCH-006 at b94658a in a side session started by the PROJ-006 orchestrator, verdict approved with two small fixes (two cost-audit red-proof cases, a DEC-091 paragraph with the measured window sweep). A FLOOR measured over transcript 01c11c3d-d11a-4440-9eef-d4f0e4b2d04f.jsonl just before the handback commit (61 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 128 + cache-creation 168,209 (all 1-hour) + cache-read 10,892,851 + output 39,267, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit, push and CI wait come after." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-248: pre-release hygiene before 0.3.0

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-006` to `claude-opus-5`
(acting as `verifier`) for the **`verify`** cycle. You did not write this patch.
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/PATCH-006-pre-release-hygiene-before-0-3-0.md`
  (Problem, Fix, Failing Tests and the red-proof evidence per item).
- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md` (the
  Next line names this patch).
- **Signals:** `handback-sync-does-not-take-a-patch`,
  `fuzz-targets-without-a-ci-smoke-job`, `spec-cost-totals-not-checked-against-sessions`,
  `worktree-path-length-biases-a-cross-binary-timing`,
  `ljpeg-private-doc-links-break-the-private-items-doc-build` in `guidance/signals.yaml`.
- **SPEC-122 follow-ups F-1 to F-3:** the SPEC-122 verify's evidence is in the
  orchestrator's notes folder, `spec-122-verify-evidence.md`; the signal
  `worktree-path-length-biases-a-cross-binary-timing` quotes the start-path sweep.
- **Patch lane:** AGENTS.md "The patch lane" and the handoff/handback contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `decisions/DEC-091` — perf-bench's rounds. Item 7 (equal-length links) is
  amended by this patch: each round's link folder is padded by a different amount.
- `decisions/DEC-013` — the delegated-cost handback contract `handback-sync` serves.
- `decisions/DEC-003` — the patch lane: no new product command or flag, no
  pixel change.

### Constraints that apply

- `oracle-must-be-shown-red` — each red-proof was run red on main before the fix.
- `no-panics-on-untrusted-input` — the two new CI jobs fuzz it.
- `cost-captured-per-cycle` — cost-audit's new totals check.

## What it does

Six of the seven scoped items; the seventh (the private-items doc links) is
split off, see the patch's "Split off".

1. `scripts/handback-sync.sh` takes `PATCH-NNN`, finds a spec or patch already
   under `done/`, and reads the project directory from the path.
2. CI jobs `fuzz-develop` and `fuzz-demosaic` (60 s smoke, the shape of the
   others) and `just fuzz-demosaic`.
3. `scripts/cost-audit.sh` fails a shipped spec or patch whose `cost.totals` are
   not the sum of its sessions (tokens exactly, USD to the cent).
   `find_all_patches` and `find_all_specs` return success for a project without the
   folder; before, cost-audit's patch loop stopped at PROJ-002 and never audited
   PATCH-005.
4. `examples/perf-bench.rs` with `--against`: each child index starts from a link
   folder padded by `(17 * i) mod 64` characters.
5. `src/develop.rs`: a doc sentence only.
6. `fuzz/fuzz_targets/develop.rs`: the scratch-threaded refusal arm checks dst.

## What to attack

1. **Red on main, green after, by yourself.** Run the three red-proofs
   (`just handback-sync-red-proof`, `just cost-audit-red-proof`,
   `cargo test --test perf_bench patch006`) against main's scripts and support code
   in a disposable copy, then on the branch head.
2. **Do the red-proofs test what they claim?** Mutate the fixes in a disposable copy
   (the patch lists the mutants it ran); look for one that survives.
3. **cost-audit's reach.** Confirm every shipped spec and patch is now visited
   (PATCH-005 included) and that today's tree passes; try a session whose
   `estimated_usd` is null, a totals block with `tokens_total: null`, and an
   active patch at `cycle: ship`.
4. **handback-sync on a real tree.** `just handback-sync PATCH-005` on a copy:
   HANDOFF-239's session is already on the ledger, so it should only stamp
   `synced_at`. Does a `SPIKE-NNN` or a bad id still fail cleanly?
5. **The CI fuzz jobs** run and pass on this PR's CI, and fail on a planted crash
   (the patch shows a local run of each job's command on a scratch copy with a
   panic planted in the library).
6. **The padded links.** Read `link_both` and `Spawn::program`: do both binaries of
   a round share the folder, does a replacement get a padding no round used, is
   the folder removed after the run? If you can, run a rounds row against a copy
   of the same binary on a corpus body and read the per-child times.
7. **No output change.** `DEVELOP_VERSION` 9 and `MONO_MIX_VERSION` 1, the digest
   tests and the corpus suite unchanged.

## Out of Scope

- The private-items doc links (split off), the perf AC wording
  (`perf-rounds-ran-on-a-loaded-machine`), anything under PROJ-007 or PROJ-008.
- CHANGELOG and archiving: the ship cycle's job. Merging.

## Return Criteria — how to hand back

1. Gates you ran, pasted: at least `just validate`, `just cost-audit`,
   `just cost-audit-red-proof`, `just handback-sync-red-proof`, `just gate-audit`,
   `just lint-ci`, and `just test` (bare; it already has all features) with
   `IRRADIANCE_CORPUS_DIR` set.
2. Red on main reproduced and green on the branch head.
3. Mutate only in disposable copies; use `/usr/bin/git` for anything you report.
4. Fill the `handback:` front-matter with a real `tokens_total` measured from your
   transcript (each `message.id` once), priced per `docs/cost-tracking.md`
   "Pricing", and correct `handoff.to_agent` to the model that ran. `notes:` on
   one physical line.
5. Verdict: ✅ APPROVED (with SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/patch-006-verify-a54a43` → https://github.com/jysf/irradiance/pull/472 (base `claude/patch-006-a57160`)
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at b94658a, with two small fixes on the verify branch and the notes below.

Gates, run by the verifier on b94658a plus the verify's fixes: `just test` bare with
`IRRADIANCE_CORPUS_DIR` set, 1,224 passed, 0 failed, 1 ignored, corpus 17/17;
`just validate` (128 artifacts), `just cost-audit`, `just cost-audit-red-proof`,
`just handback-sync-red-proof`, `just gate-audit` (16 scripts), `just lint-ci`,
`cargo fmt --check`, all green. PR 471's CI is green, including both new fuzz jobs
(`develop` 2m43s, `demosaic` 2m30s).

Item by item:

1. **handback-sync.** Red on `origin/main` (f6483cf) reproduced: "Unknown argument:
   PATCH-005" twice and "Spec not found: SPEC-122"; green on the branch. On a copy of
   the real tree, `handback-sync PATCH-005` with the stamp nulled only re-stamps
   HANDOFF-239 ("already on cost.sessions — not appended again"). HANDOFF-239's
   `synced_at: 2026-12-07` is correct: its session (3,044,088 tokens) is on PATCH-005's
   ledger once, and the totals 16,198,644 and 13.53 are the sum of the three sessions.
   Bad ids fail with exit 1 (`SPIKE-001`, `PATCH-999`, `patch-005`). A pending handoff
   exits 1 and names itself. A superseded one is skipped. A second run is
   byte-identical. A note with `"`, `#` and `\` round-trips through the YAML parser.
2. **Fuzz CI jobs.** Step for step the shape of `fuzz-ifd`; `mkdir -p` before the run,
   so no corpus file is needed; green on PR 471. `just fuzz-demosaic 60` works on a
   fresh copy. A dev recipe and a CI job are within the patch guardrail (no product
   command or flag, no output change).
3. **cost-audit totals.** Off by one token or one cent fails; equal passes; 38.040
   equals 38.04. Confirmed the patch-loop bug: with the old `find_all_patches`, a trace
   shows the patch loop visiting only PROJ-001 and PROJ-002, and main's audit passes
   with PATCH-005's verify tokens nulled. The branch names PATCH-005 both as missing
   verify cost and with wrong totals. Every shipped spec and patch on today's tree
   passes.
4. **F-1 padded links.** I swept one perf-bench binary over absolute start-path lengths
   57 to 177, one character at a time, in shuffled order. M11 `mix_plane` ran slow at
   72 to 81 (1.60x), 152 to 161 (1.40x) and from 174 (1.88x), with no slow lengths
   between. That is 27 of 121 lengths, and up to 22 % of any 64-character span.
   LEICA-Q2 `develop` had no window. Replaying the padding and the slow-child rule over
   that map from every base, the median stayed within 1.1 % of the fast reading at 3,
   5 and 7 rounds. At most 3 of 7 rounds landed slow, and those read above item 8's
   1.2x and were left out. So the fix is adequate as it is. It needs neither a wider
   span nor a randomised one (a fixed spread is reproducible). The framing does need
   correcting: the protection is the spread together with item 8, not "a window under
   17 characters". Fix V-2 adds this to DEC-091. `link_both` and `Spawn::program` give
   both binaries of a round one folder. Replacements take indices `rounds + k - 1`. The
   folder goes with `remove_dir_all`, which removes links and does not follow them.
5. **F-2.** The rustdoc-only change is accurate. `run_bands` spawns `1..bands` threads
   and the calling thread drains the same queue.
6. **F-3.** My own mutant writes dst *after* refusing (the patch's mutant wrote before
   anything else). The develop target caught it in 60 s: "develop_with_scratch_into_threaded
   wrote to dst before refusing at 4 threads". Seed behaviour is unchanged: the
   assertion runs only on the refusal arm, with the same 0x5A5A fill.

- **Scope.** The `projects/_templates/patch.md` and AGENTS.md edits only document the
  new handback-sync argument and the new recipes. Both are in scope. `DEVELOP_VERSION` 9
  and `MONO_MIX_VERSION` 1 are untouched, `src/` changes only by the doc sentence, and the
  digest and corpus tests pass. Nothing touches PROJ-007 or PROJ-008.
- **Split-off of the private-item doc links (26).** Sound. Each link needs its target
  looked up, and keeping them fixed needs a `doc-check` gate change, so it is not patch
  work.

Mutants, all in scratch copies:

- Scripts: 11 of my own. Before the verify's cases, 8 died and 3 survived. Two of the
  survivors died once the verify added two cases. The third, HM3 (no stamp for an
  already-recorded handback), is in code from before the patch; I checked that
  behaviour by hand.
- perf-bench padding: 5 of my own (replacement index overlapping the last round,
  step 16, step 3, span 48, unequal link lengths), all killed.
- Example-level sharing of the folder between the two binaries cannot be reached from
  `tests/`. I confirmed it by reading the code.

### Findings

- **V-1 (minor, fixed):** cost-audit-red-proof had no null-totals case and no sub-cent
  three-decimal case. A check that skipped a null total (CM5), and a string compare of
  the USD (CM3), both passed it. Added both cases. Both mutants now die, and the
  red-proof stays red on main.
- **V-2 (minor, fixed):** the DEC-091 amendment's "a window under 17 characters holds
  fewer than half of them" read as the guarantee, but windows recur. Added the measured
  sweep and the real mechanism (spread plus item 8), and what it does not cover: a
  window milder than 1.2x, or a span mostly inside windows. Decisions index regenerated,
  unchanged.
- **V-3 (non-blocking, follow-up):** neither 60 s smoke reaches the developed mix's
  single-thread strip pass from its seeds. A panic planted at the top of
  `developed_mix_strips` survived `just fuzz-demosaic 60` (1,734,516 runs) and
  `just fuzz-develop 60` (1,881,739 runs). A panic at the top of `developed_mix_bands`
  also survived the demosaic smoke, but that function is threaded-only and the demosaic
  target is single-thread, so that result is expected. So the CI jobs run the targets
  that hold the developed mix, but on these seeds they do not reach it. This was there
  before the patch. Suggested follow-up: a seed (or a target arm) that reaches a valid
  mono-mix develop.
- **V-4 (nit):** `handback-sync "PATCH-00*"` exits 0 with "no handoffs found". The
  glob is passed straight to `find -name`. This was there before the patch for `SPEC-*`
  ids too.
- **V-5 (nit):** "a replacement never re-runs from a length a round used" holds while
  `--rounds` is 62 or fewer (64 paddings, 2 replacements). Higher counts are unrealistic.
- **V-6 (nit):** the totals check does not compare `session_count`.

### Cost self-report

- **Tokens (total):** 11,100,455 (a floor; the handback commit, push and CI wait come after)
- **Estimated USD:** 8.11
- **Duration (minutes):** 90
- **Source of the number:** the session transcript, each message.id once, largest output_tokens (basis: transcript)

### Drift and new artifacts

- **New decisions emitted:**
  - none. DEC-091's PATCH-006 amendment gains one paragraph (V-2).
- **Deviations from spec:**
  - none
- **Follow-up work identified:**
  - V-3: get the develop/demosaic fuzz smoke to reach the developed mix's strip pass (a seed or a target arm).

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the handoff. The local `main` ref was one commit behind `origin/main`,
   which inflated the diff until I compared against `origin/main`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-091 item 8 (the 1.2x slow-child rule). It carries most of F-1's protection,
   and the patch framed the fix without it.

3. **If you did this task again, what would you do differently?**
   — Plant fuzz crashes in the deepest code a job claims to cover, not only at its
   entry. A plant at the entry shows the job fails on a crash, but not that it reaches
   what it is said to cover.
