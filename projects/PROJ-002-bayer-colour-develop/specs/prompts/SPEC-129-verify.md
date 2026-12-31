# SPEC-129 — verify cycle prompt

You are the **verifier** for SPEC-129 (PROJ-002, STAGE-046). You run as your own Claude Code session in your own worktree, and you did
not build it. The build merged in PR 533 as `8327ded` on `main`.

Fetch, and work from `origin/main`. Use `/usr/bin/git` and `gh`. Copy in the main checkout's gitignored `Cargo.lock`, prefer `--offline`, and
set `IRRADIANCE_CORPUS_DIR` for the Tier-B corpus.

Read, in order:
1. `AGENTS.md` section 15, "During verify". Its checks 9 to 12 are hard requirements.
2. The spec and `DEC-106`, then `src/warp.rs`, `src/develop.rs` and `tests/warp_kernel.rs`.
3. `projects/PROJ-002-bayer-colour-develop/handoffs/HANDOFF-269-verify-a-catmull-rom-option-for-the-lens-correction-warp.md` (the contract, and the handback you fill).
4. HANDOFF-267's handback, last.

Order of work:
1. **Gates.** `just test` as one complete run with no extra flag, then every gate HANDOFF-267 lists.
2. **Attacks.** The seven in HANDOFF-269. Mutants go on a scratch copy outside the worktree.
3. **Findings and verdict.** Record `SB-N` / `FU-N` and the verdict. Fill the handback with a real `tokens_total` from your own transcript
   (`docs/cost-tracking.md`, "Measuring a cycle"), then run `just handback-sync SPEC-129`. Leave `task.cycle`, `verify_verdict` and
   `verify_rounds` alone: the ship stamps them.
4. **PR.** Tick the timeline's verify line, commit with plain-prose messages and explicit paths, and open the verify PR against `main`. Do not merge it.

Do not fix library code, re-record a digest, or read the source of any RAW engine or image library.
