# SPEC-104 — verify cycle prompt

You are the **verifier** for SPEC-104 (PROJ-007, STAGE-035), the raw-image tags in the DNG
writer. You run as your own Claude Code session in your own worktree, and you did not see the
build. The build is PR 558, head `f3a94c29`. It was open, not merged, when this was written.

Switch to the local branch `verify/spec-104-raw-image-tags`. It holds this prompt and
HANDOFF-278, was cut from `f3a94c29`, and is **not pushed yet**. Use `/usr/bin/git` and `gh`,
not `rtk git`. Copy in the main checkout's gitignored `Cargo.lock`, and prefer `--offline`.

Set, for the held files and the SDK oracle (local only, never vendored, committed or in CI):

```bash
export IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images
export IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate
```

Read, in order:
1. `projects/PROJ-007-colour-cfa-dng-writer/handoffs/HANDOFF-278-verify-rendering-and-profile-tags-the-held-files-carry-defaultscale.md`
   (the verify contract: what to attack, and the handback you fill).
2. The spec and `DEC-111`, then `DEC-109`, `DEC-090` item 6 and `DEC-081` §3. Then the code:
   `src/dng/write.rs`, `src/write_types.rs`, `NoiseFunction` in `src/ifd.rs`,
   `tests/dng_write_raw_tags.rs`, `tests/dng_write_raw_tags_corpus.rs` and the support modules
   they use.
3. `AGENTS.md` section 15, "During verify". Its checks 9 to 12 are hard requirements.
4. HANDOFF-277's handback, last.

Order of work:
1. **Gates.** Run them yourself:
   - `just test`, with no extra flag;
   - `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just fmt-check`,
     `just doc-check`;
   - `just wasm-check`, `just msrv`, `just semver-check-offline 0.3.2 minor`;
   - `just validate`, `just cost-audit`, `just pb-guard`, `just decisions-index --check`;
   - `just decisions-audit --changed 7d72d06` (the full audit takes many minutes);
   - CI on `f3a94c29` (`gh pr checks 558`), with its x86_64 leg.
2. **Attacks.** Make the attacks in HANDOFF-278, each mutant on a scratch copy outside the
   worktree. Write your independent builder while `just test` runs. Start the mutants after
   it finishes, because both at once is slow. Then run mutants side by side, at most four at
   a time, each with its own target directory.
3. **Findings and verdict.**
   - Record findings as `SB-N` / `FU-N`, then the verdict.
   - Fill the handback with a real `tokens_total` from your own transcript
     (`docs/cost-tracking.md` "Measuring a cycle"; anchor on your session UUID;
     `basis: transcript`). A context compaction is logged outside the main transcript, in
     `<session-id>/subagents/model-calls/`: count it too.
   - Run `just handback-sync SPEC-104`. It also copies in the build's cost from HANDOFF-277,
     which has not been synced yet.
   - Leave `task.cycle`, `verify_verdict` and `verify_rounds` alone. The ship stamps them.
4. **PR.** Tick the timeline's verify line and commit, with plain-prose message bodies (the
   push ruleset rejects code tokens) and explicit paths. Then fetch, and check PR 558:
   - **merged:** if its squash commit's tree differs from `f3a94c29` in any file PR 558
     touches, say so in the handback. Before your first push, rebase only this branch's own
     commits: `/usr/bin/git rebase --onto origin/main f3a94c29`. Open the PR against `main`.
   - **still open at `f3a94c29`:** push, and open the PR against `feat/spec-104-raw-image-tags`,
     so that its diff shows only the verify's documents. Say first thing in its body that PR
     558 merges first and that this one is then moved to `main`.
   - **open at another head:** your verdict is for `f3a94c29` only. Say so, and report it.

   Do not merge anything.
