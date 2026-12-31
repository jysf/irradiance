# SPEC-127 — verify cycle prompt

You are the **verifier** for SPEC-127 (PROJ-008, STAGE-039), Hable as a second tone-map curve.
You run as your own Claude Code session in your own worktree, and you did not see the build.
The build merged in PR 536, as `55b89cd` on `main`.

Fetch, then check out `verify/spec-127-hable` from `origin`. It holds this prompt and
HANDOFF-270, and was cut from `55b89cd`. Use `/usr/bin/git` and `gh`, not `rtk git`. Copy in
the main checkout's gitignored `Cargo.lock`, and prefer `--offline`.

Read, in order:
1. `projects/PROJ-008-scene-linear-f32-tone-mapping/handoffs/HANDOFF-270-verify-hable-as-a-second-tone-map-curve.md`
   (the verify contract: what to attack, and the handback you fill).
2. The spec and `DEC-107`, then `DEC-089`. Then the code on `main`: `src/tone.rs`,
   `tests/tone_map.rs`, `tests/tone_map_oracle.rs` and `tests/determinism.rs`'s tone-map
   section.
3. `AGENTS.md` section 15, "During verify". Its checks 9 to 12 are hard requirements.
4. HANDOFF-268's handback, last.

Order of work:
1. **Gates.** Run them yourself:
   - `just test`, with no extra flag;
   - `just lint-ci`, `just lint-no-allow`, `just fmt-check`;
   - `just doc-check`, and stable `cargo doc` with `-D warnings` and `--all-features`
     (`rustup run stable` works on this machine; `cargo +1.101` does not);
   - `just wasm-check`, `just msrv`, `just validate`, `just cost-audit`;
   - `just decisions-audit --changed 136f9d3`.
2. **Attacks.** Make the attacks in HANDOFF-270, each mutant on a scratch copy outside the
   worktree.
3. **Findings and verdict.**
   - Record findings as `SB-N` / `FU-N`, then the verdict.
   - Fill the handback with a real `tokens_total` from your own transcript
     (`docs/cost-tracking.md` "Measuring a cycle"; anchor on your session UUID;
     `basis: transcript`).
   - Run `just handback-sync SPEC-127`.
   - Leave `task.cycle` at verify, and leave the spec's `verify_verdict` / `verify_rounds`
     alone. The ship stamps them with `just advance-cycle SPEC-127 ship`, from the verdict in
     your handback.
4. **PR.** Tick the timeline's verify line and commit, with plain-prose message bodies and
   explicit paths. Push, and open the verify PR against `main`. Do not merge it.
