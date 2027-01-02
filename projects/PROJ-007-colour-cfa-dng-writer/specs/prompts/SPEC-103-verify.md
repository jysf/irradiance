# SPEC-103 — verify cycle prompt

You are the **verifier** for SPEC-103 (PROJ-007, STAGE-035), the remaining colour tags in the
DNG writer. You run as your own Claude Code session in your own worktree, and you did not see
the build. The build is PR 553, head `51a92b5`. It was open, not merged, when this was written.

Switch to the local branch `verify/spec-103-colour-tags`. It holds this prompt and
HANDOFF-276, was cut from `51a92b5`, and is **not pushed yet**. Use `/usr/bin/git` and `gh`,
not `rtk git`. Copy in the main checkout's gitignored `Cargo.lock`, and prefer `--offline`.

Set, for the held files and the SDK oracle (local only, never vendored, committed or in CI):

```bash
export IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images
export IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate
```

Read, in order:
1. `projects/PROJ-007-colour-cfa-dng-writer/handoffs/HANDOFF-276-verify-colour-tags-as-typed-options-colormatrix1-2-calibrationillum.md`
   (the verify contract: what to attack, and the handback you fill).
2. The spec and `DEC-109`, then `DEC-090`, `DEC-078` §7 and `DEC-076`. Then the code:
   `src/dng/write.rs`, `src/write_types.rs`, `tests/dng_write_colour.rs`,
   `tests/dng_write_colour_corpus.rs` and the support modules they use.
3. `AGENTS.md` section 15, "During verify". Its checks 9 to 12 are hard requirements.
4. HANDOFF-274's handback, last.

Order of work:
1. **Gates.** Run them yourself:
   - `just test`, with no extra flag;
   - `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just fmt-check`,
     `just doc-check`;
   - `just wasm-check`, `just msrv`, `just semver-check-offline 0.3.2 minor`;
   - `just validate`, `just cost-audit`, `just pb-guard`, `just decisions-index --check`;
   - `just decisions-audit --changed d6b9fd8`;
   - CI on `51a92b5` (`gh pr checks 553`), with its x86_64 leg.
2. **Attacks.** Make the attacks in HANDOFF-276, each mutant on a scratch copy outside the
   worktree. Write your independent builder while `just test` runs. Start the mutants after
   it finishes, because both at once is slow. Then run mutants side by side, at most four at
   a time, each with its own target directory.
3. **Findings and verdict.**
   - Record findings as `SB-N` / `FU-N`, then the verdict.
   - Fill the handback with a real `tokens_total` from your own transcript
     (`docs/cost-tracking.md` "Measuring a cycle"; anchor on your session UUID;
     `basis: transcript`).
   - Run `just handback-sync SPEC-103`. It also copies in the build's cost from HANDOFF-274,
     which has not been synced yet.
   - Leave `task.cycle`, `verify_verdict` and `verify_rounds` alone. The ship stamps them.
4. **PR.** Tick the timeline's verify line and commit, with plain-prose message bodies (the
   push ruleset rejects code tokens) and explicit paths. Then fetch, and check PR 553:
   - **merged:** if its squash commit's tree differs from `51a92b5` in any file PR 553
     touches, say so in the handback. Before your first push, rebase only this branch's own
     commits: `/usr/bin/git rebase --onto origin/main 51a92b5`. Open the PR against `main`.
   - **still open at `51a92b5`:** push, and open the PR against `feat/spec-103-colour-tags`,
     so that its diff shows only the verify's documents. Say first thing in its body that PR
     553 merges first and that this one is then moved to `main`.
   - **open at another head:** your verdict is for `51a92b5` only. Say so, and report it.

   Do not merge anything.
