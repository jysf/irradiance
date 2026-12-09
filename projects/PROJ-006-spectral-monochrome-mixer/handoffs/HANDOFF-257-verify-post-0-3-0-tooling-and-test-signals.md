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
  id: HANDOFF-257
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5         # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-009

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
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 7378763            # REAL combined count — what cost-audit reads
  estimated_usd: 5.51              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 21
  branch: claude/hungry-kepler-e058d7
  pr: 502
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "FLOOR, measured before the handback commit, the push, the PR and the CI wait, from transcript 9b8d4798-3127-494f-aff7-e30a77f03ce2.jsonl (the session whose scratchpad is s/889071963300): 52 unique message.ids with the largest output_tokens each, all claude-opus-5-5, no subagents: input 112 (0.0006 USD) + cache-creation 126,926 all 1-hour (1.27) + cache-read 7,226,745 (3.61) + output 24,980 (0.62), at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Approve with fixes at 9dc1fa8: V-2 to V-7 reproduce red and green; punch items P-1 to P-3 low, P-4 to P-6 nit."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-257: post-0.3.0 tooling and test signals

## Delegation Summary

`claude-opus-5` (acting as `architect`) hands `PATCH-009` to `claude-opus-5-5`
(acting as `verifier`) for the **`verify`** cycle. You did not write this patch.
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/PATCH-009-post-0-3-0-tooling-and-test-signals.md`
  (Problem, Fix, Failing Tests and the red/green evidence per item, V-2 to V-7).
- **Signals:** `semver-check-release-type-on-a-0x-minor-bump`, `packaged-lock-pins-yanked-serde`,
  `ignored-cargo-lock-breaks-a-fresh-offline-semver-check`, `readme-examples-compiled-nowhere`,
  `develop-version-9-doc-omits-colour-bad-pixel-change` and
  `no-alloc-test-for-the-developed-mix-scratch-develop` in `guidance/signals.yaml`. They came
  from the SPEC-125 cold verify (HANDOFF-256, its V-2 to V-7).
- **Precedent:** `./projects/PROJ-006-spectral-monochrome-mixer/patches/done/PATCH-008-*.md`
  and its verify, HANDOFF-254.
- **Patch lane:** AGENTS.md "The patch lane" and the handoff/handback contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- `DEC-009` — a red-proof runs a control green, then a mutation red.
- `DEC-028` — `DEVELOP_VERSION` is the develop's output epoch; this patch adds a doc
  sentence and leaves it at "9".
- `DEC-060` — the scratch develop allocates nothing; V-7 adds a count.
- `DEC-086` — the colour path's `FixBadPixelsConstant`, the change V-6 documents.

### Constraints that apply

- `oracle-must-be-shown-red` — every new check ships with its red.
- `no-new-top-level-deps-without-decision` — V-5 adds no dependency.
- `cost-captured-per-cycle` — the handback below.

## What it does

1. **V-2.** `just semver-check-offline baseline="0.2.7" release_type="minor"` passes
   `--release-type`, refuses `major` and anything but `minor` or `patch`, and fails a run
   whose summary reports 0 checks.
2. **V-4.** The same recipe refuses up front when there is no `Cargo.lock` (naming the main
   checkout's lock to copy in, when it finds one), before cargo writes a lock, and runs
   `cargo fetch --offline` first so a lock naming an uncached package fails with a clear line.
3. **V-3.** A release-runbook line (release-spec template Phase 2, and AGENTS.md "Publishing
   is the maintainer's"): publish from a fresh worktree of the tagged SHA, or `cargo update`
   first, and `cargo package` must print no `yanked` warning. No committed lock.
4. **V-5.** `tests/readme_examples.rs`: the eight README `rust` blocks, copied verbatim into
   functions that compile and are never called, and a test that each README block appears
   there line for line (whitespace-trimmed). No change to README.md, src or the rendered docs.
5. **V-6.** One paragraph in `DEVELOP_VERSION`'s rustdoc ("9") for SPEC-098's colour
   bad-photosite and malformed-optional-opcode changes.
6. **V-7.** `the_developed_mix_allocates_nothing_on_the_cc0_leica_colour_files` in
   `tests/develop_scratch_alloc.rs` (tier B: the CC0 M10 and Q2).

## What to attack

1. **V-2.** Does `minor` match the project's policy for a 0.x minor bump (no breaking change)?
   Reproduce: origin/main's recipe on the 0.3.0 tree reports 0 checks and exits 0; the
   branch's runs 202 checks both ways. Is the 0-checks grep robust to the tool's output
   (colour codes, a future format)? Would `patch` be the better default for a 0.3.x patch?
2. **V-4.** On a tree with no `Cargo.lock` (a fresh worktree has none), the branch's recipe
   exits 1 and writes no lock; origin/main's fails with an HTTP-request error and leaves a
   lock behind. Does `cargo fetch --offline` ever touch the network or rewrite a full lock?
3. **V-3.** Is a runbook line enough, or does the signal's analysis argue for a committed
   lock? The packages are dev-dependencies (via `toml`); a library consumer never resolves
   them; the lock ships only for `cargo install --features irr`.
4. **V-5.** Do the copies really match the README (break one README line in a scratch copy)?
   Would a block that only differs in whitespace inside a line slip through? Are all eight
   blocks compiled under `--all-features` (the `write` block is `cfg(feature = "write")`)?
   Is anything in the fragments' parameter types papering over a README error?
5. **V-6.** Is the sentence accurate against the CHANGELOG's SPEC-098 release correction?
6. **V-7.** Does the test run, not skip, with the corpus (the Q2 carries `OpcodeList1`;
   the M10 does not)? Red with an allocation planted where the colour path resolves a
   `FixBadPixelsConstant`, in a scratch copy only. Is it in `just test`'s debug re-run?
7. **No output or API change.** `DEVELOP_VERSION` "9", `MONO_MIX_VERSION` "1", no
   `Cargo.toml` change, the only `src/` change a doc comment.

## Out of Scope

- The ship (CHANGELOG, signal status changes, archive). Merging, tagging, publishing.
- `colour-develop-could-skip-a-malformed-optional-opcode` (a behaviour change, left for the
  PROJ-006 code review).
- Raising the recipe's default baseline to 0.3.0 (not in the local cache; fetching it is the
  maintainer's call).
- Anything under PROJ-007 or PROJ-008.

## Return Criteria — how to hand back

1. Gates you ran, pasted: at least `just validate`, `just cost-audit`, `just gate-audit`,
   `just pb-guard`, `just lint-ci`, `just fmt-check`, `just doc-check`,
   `just semver-check-offline` (never the fetching `just semver-check`), and `just test`
   (bare; it already has all features) with `IRRADIANCE_CORPUS_DIR` set.
2. Red before reproduced and green on the branch head, for each item that has a red.
3. Mutate only in disposable copies; use `/usr/bin/git` for anything you report. No
   download, no network `cargo update`. Never commit or quote a value from the local pin
   file.
4. Fill the `handback:` front-matter with a real `tokens_total` measured from your
   transcript (each `message.id` once), priced per `docs/cost-tracking.md` "Pricing", and
   correct `handoff.to_agent` to the model that ran. `notes:` on one physical line.
5. Verdict: ✅ APPROVED (with SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `claude/hungry-kepler-e058d7`, PR 502 (https://github.com/jysf/irradiance/pull/502), based on `patch-009-post-0-3-0-signals` (PR 501 open).
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** Yes for every fix's red and green, with three low gaps
  (P-1 to P-3) where a check still lets a narrower case through.
- **For `verify`:** ⚠ PUNCH LIST (approve with fixes), at `9dc1fa8`. None of the items blocks the
  ship; P-1 and P-3 are small test or recipe changes the patch can take before it ships.

**Gates on `9dc1fa8`, all exit 0:** `just validate`, `cost-audit`, `gate-audit`, `pb-guard`
(with the corpus: 390 tracked files, check 1 0 findings, check 2 84 pin values 0 findings),
`lint-ci`, `fmt-check`, `doc-check` (2 feature surfaces, 0 rustdoc warnings) and
`semver-check-offline` (with the main checkout's lock copied in: 202 checks, 202 pass, 58 skip,
on both feature surfaces).

**`just test`, bare,** with `IRRADIANCE_CORPUS_DIR` at the Tier-B directory and the local pin file
present: rc 0; 1,257 passed, 0 failed, 1 ignored (the patch's count).

**The library.** `git diff origin/main...9dc1fa8 -- src/` is 8 added lines in `src/lib.rs`, every
one a `///` line. No `Cargo.toml`, `CHANGELOG.md` or `README.md` change. `DEVELOP_VERSION` is "9"
and `MONO_MIX_VERSION` "1". The semver check above finds no public API change.

**V-2 (semver release type).** Scratch copies of origin/main and the branch, each with the main
checkout's lock, run under `sandbox-exec` with outbound IP denied:
- origin/main's recipe: `v0.2.7 -> v0.3.0 (major change)`, `0 checks: 0 pass, 260 skip`, both
  surfaces, rc 0. This is the red.
- The branch's recipe: `(assume minor change)`, 202 of 202 on both surfaces, rc 0. With `patch`:
  229 of 229 pass, 31 skip, on both. `patch` is a superset of `minor`.
- Refused with rc 1: `major`, `Minor`, and `minor;x`.
- A stub `cargo` replaying the tool's real plain 0-checks output: refused, rc 1. A stub where only
  the `--all-features` run is vacuous: refused, rc 1, because each run is checked on its own.
- The guard misses two cases (P-1). A stub replaying the same run's real coloured output
  (`--color=always`) gets rc 0. The real tool colours through the pipe when
  `CARGO_TERM_COLOR=always` is set: the line reads `Checked` then a reset code, then `[`, so the
  pattern needs a space where the escape sits. A stub with no `Checked` line at all also gets rc 0.
  The explicit `--release-type` remains the main guard, so this is a second line of defence that
  is weaker than its comment says.
- The fetching `just semver-check` still lets the tool infer the release type (P-2).

**V-4 (no lock, uncached lock).**
- This worktree had no `Cargo.lock`. The recipe gave rc 1 with the "no Cargo.lock here" line and a
  `cp` line naming the main checkout's lock, and wrote no lock.
- A scratch lock naming serde_derive 1.0.230, which is not in the cache, under the network-denied
  sandbox: rc 1, "names a package that is not in the local cache", cargo's error indented below
  it. The lock was byte-identical before and after (sha1 unchanged), and nothing reached the
  network.
- A second scratch lock with serde 1.0.230, serde_core 1.0.230 and serde_derive 1.0.230: refused
  the same way, lock unchanged.
- `cargo fetch --offline` on the main lock left it byte-identical (sha1 checked before and after).

**V-3 (runbook).** The line is in the release-spec template's Phase 2, which every release cycle
copies, and in AGENTS.md's "Publishing is the maintainer's", which release builds read. Its claims
hold:
- `Cargo.lock` is gitignored (`.gitignore` line 46).
- A fresh worktree has none (this one had none).
- `git worktree add --detach <dir> <sha>` is the right command.

The case for a runbook line over a committed lock is sound: the yanked packages reach the build
only through `toml`, a dev-dependency.

**V-5 (README examples).** All 8 README `rust` blocks match their copies. Scratch copies only:
- Control: green.
- (a) The end-to-end block edited in the README only: "1 of 8 … not copied verbatim", naming
  the block's first line.
- (b) The copy edited to match: `E0425 develop_intoo`.
- (d) A new rust block added to the README: "1 of 9", naming its first line.
- (e) A double space inside one line of the colour block: red. Only the ends of a line are
  trimmed.
- (f) The `write` block's `write_into` renamed in both: fails to compile with all features, and
  with default features too, since the test build turns the feature on.
- (g) `pub fn scratch_len` renamed in `src/develop.rs`: the library builds, the README test
  binary does not.
- (c) Removed: deleting the previews block from the README leaves its copy compiled and the test
  green (P-3). Drift in that direction is not caught.

The parameter types (`Vec<u16>`, `Vec<u8>`, `&Container`, `Sensor`) match what the README's first
example defines, or coerce to it the same way. None of them hides a README error.

**V-6 (rustdoc).** Checked against the CHANGELOG's SPEC-098 entry and its SPEC-125 release
correction (V-1 of HANDOFF-256), and against `resolve_colour_bad_pixels` in `src/color.rs`:
- An optional first `FixBadPixelsConstant` in `OpcodeList1` is now applied, where 0.2.7 skipped
  it.
- Output changes where an `ActiveArea` photosite equals `Constant`.
- A malformed optional `FixBadPixelsConstant`, `GainMap` or `WarpRectilinear`, at any position in
  `OpcodeList1`, is now `MalformedOpcodeParams`.
- Mono output does not change.
- No held file is one.

All accurate. The rustdoc link builds (`doc-check`). The doc leaves out one case, a malformed
mandatory first instance, whose refusal changed from `UnsupportedRequiredOpcode` to
`MalformedOpcodeParams`. That is a change of error variant, not of output, so `DEVELOP_VERSION`'s
doc need not carry it (P-5, no change asked).

**V-7 (allocation count).**
- Both files are CC0-1.0 in the committed manifest. With the corpus, the test passes in 406 s
  (debug profile), so it runs.
- With `IRRADIANCE_CORPUS_DIR` at an empty directory, it passes in 0.01 s: a clean skip.
- Red, scratch copy only: `std::hint::black_box(Box::new(0u8))` planted in
  `resolve_colour_bad_pixels` fails the new test at `LEICA-Q2/L1000750.DNG StandardCrop alpha 0:
  allocated`, and the binary's other 14 tests pass. So no earlier test caught it, as the patch
  says.
- Counting is thread-local, and `develop_with_scratch_into` runs on the calling thread, so the
  count is the call's own.
- The binary is in `just test`'s debug re-run (`app.just` line 60).

**Signals.** The six signals' PATCH-009 notes match what the branch does, and leave the status for
the ship to change. That disposition is right for a patch at verify.

### Punch list

- **P-1 (low), V-2.** The 0-checks guard matches one exact plain-text line, so coloured output, a
  reworded summary or a missing summary all pass. Fix: strip ANSI codes from the tee'd output
  before matching, and require a positive count (`[1-9][0-9]* checks`) on each run rather than
  refusing a zero. Then a missing or reworded line fails too. Add a stub-based red to the recipe's
  record.
- **P-2 (low), V-2.** `just semver-check`, the fetching form, still runs `cargo semver-checks` with
  the release type inferred, so it gives the same 0-checks pass on a 0.x minor bump. Fix: pass
  `--release-type minor` there too, or a line in its comment pointing to the offline recipe's
  reasoning.
- **P-3 (low), V-5.** A block removed from the README leaves its copy compiled and the test green.
  Fix: pin the expected block count, for example a `const README_BLOCKS: usize = 8` asserted equal
  to `count`, with a message to delete the copy. Or mark each copy and require every marked copy to
  match a README block.
- **P-4 (nit), V-5.** The parser sees only backtick fences starting with ```` ```rust ````. A
  `~~~rust` fence is skipped, and a ```` ```rust,ignore ```` block is still required to compile.
  An empty block matches trivially. Pasting a block into a `/* */` comment would satisfy the match
  without compiling it. None of these occurs in the README today; document them in the module doc
  or leave them.
- **P-5 (nit), V-6.** The doc leaves out the malformed mandatory case's variant change (see above).
  No change asked.
- **P-6 (nit), V-3, pre-existing.** The release-spec template never names `semver-check-offline`
  or its release type, and the AGENTS.md command block has no `semver-check-offline` line (since
  PATCH-008). A release cycle learns the release-type argument only from `app.just`'s comment.

### Cost self-report

- **Tokens (total):** 7,378,763 (a FLOOR, measured before the handback commit, the push, the PR
  and the CI wait)
- **Estimated USD:** 5.51 (input 0.0006 + cache-creation 1.27 + cache-read 3.61 + output 0.62)
- **Duration (minutes):** 21 (the transcript's span to the measurement)
- **Source of the number:** harness transcript `9b8d4798-3127-494f-aff7-e30a77f03ce2.jsonl`, the
  one session whose scratchpad is `s/889071963300`. Each `message.id` counted once, with its
  largest `output_tokens`; all claude-opus-5-5; no subagents.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none found. The patch's red and green evidence reproduced as written.
- **Follow-up work identified:**
  - P-1 to P-3 above, for the patch to take before ship or as a follow-up hygiene patch.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The handoff's "is the 0-checks grep robust to colour codes" question pointed
   straight at P-1.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Touch restored files after an rsync reset in a scratch copy. `rsync -a` keeps the older
   mtimes, so cargo kept a stale mutated build and my first V-7 controls had to be rerun.
