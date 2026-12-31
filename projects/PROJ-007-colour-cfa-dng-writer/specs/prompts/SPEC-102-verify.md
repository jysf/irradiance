# SPEC-102 — verify cycle prompt

You are the **verifier** for SPEC-102 (PROJ-007, STAGE-035), the Bayer CFA plane in the DNG
writer. You run as your own Claude Code session in your own worktree, and you did not see the
build. The build merged in PR 543, as `5a9dde3` on `main`.

Fetch, then check out `verify/spec-102-cfa-plane-core` from `origin`. It holds this prompt and
HANDOFF-271, and was cut from `5a9dde3`. Use `/usr/bin/git` and `gh`, not `rtk git`. Copy in
the main checkout's gitignored `Cargo.lock`, and prefer `--offline`.

Set, for the held files and the SDK oracle (local only, never vendored, committed or in CI):

```bash
export IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images
export IRRADIANCE_DNG_VALIDATE=~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate
```

Read, in order:
1. `projects/PROJ-007-colour-cfa-dng-writer/handoffs/HANDOFF-271-verify-cfa-plane-core-the-cfa-options-value-on-writeoptions-none-is.md`
   (the verify contract: what to attack, and the handback you fill).
2. The spec and `DEC-090`, then `DEC-075` and `DEC-099`. Then the code on `main`:
   `src/dng/write.rs`, `src/write_types.rs`, `tests/dng_write_cfa.rs`,
   `tests/dng_write_cfa_corpus.rs` and the support modules they use.
3. `AGENTS.md` section 15, "During verify". Its checks 9 to 12 are hard requirements.
4. HANDOFF-214's handback, last.

Order of work:
1. **Gates.** Run them yourself:
   - `just test`, with no extra flag;
   - `just lint-ci`, `just lint-no-allow`, `just lint-fuzz`, `just fmt-check`,
     `just doc-check`;
   - `just wasm-check`, `just msrv`, `just semver-check-offline 0.3.2 minor`;
   - `just validate`, `just cost-audit`, `just pb-guard`, `just decisions-index --check`;
   - `just decisions-audit --changed 5a9dde3^`;
   - CI on `5a9dde3` (`gh run list --branch main`), with its x86_64 leg. It was still running
     when this prompt was written.
2. **Attacks.** Make the attacks in HANDOFF-271, each mutant on a scratch copy outside the
   worktree. Start the mutants after `just test` finishes, because both at once is slow.
3. **Findings and verdict.**
   - Record findings as `SB-N` / `FU-N`, then the verdict.
   - Fill the handback with a real `tokens_total` from your own transcript
     (`docs/cost-tracking.md` "Measuring a cycle"; anchor on your session UUID;
     `basis: transcript`).
   - Run `just handback-sync SPEC-102`. It also copies in the build's cost from HANDOFF-214,
     which has not been synced yet.
   - Leave `task.cycle`, `verify_verdict` and `verify_rounds` alone. The ship stamps them.
4. **PR.** Tick the timeline's verify line and commit, with plain-prose message bodies (the
   push ruleset rejects code tokens) and explicit paths. Push, and open the verify PR against
   `main`. Do not merge it.
