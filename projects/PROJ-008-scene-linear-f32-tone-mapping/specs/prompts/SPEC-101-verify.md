# SPEC-101 — verify cycle prompt

You are the **verifier** for SPEC-101 (PROJ-008, STAGE-039), running as your own Claude Code
session in your own worktree. You did not see the build. The build merged in PR 524
(`88a97e2` on `main`). Fetch, then check out `verify/spec-101-extended-reinhard-tone-map` from
`origin` (it holds this prompt and HANDOFF-264, cut from `88a97e2`). Use `/usr/bin/git` and
`gh`, not `rtk git`. Copy the main checkout's gitignored `Cargo.lock` in and prefer
`--offline`.

Read, in order:
1. `projects/PROJ-008-scene-linear-f32-tone-mapping/handoffs/HANDOFF-264-verify-extended-reinhard-tone-map-on-scene-linear-f32.md`
   (the verify contract: what to attack, and the handback you fill).
2. The spec and `DEC-089`; then the code on `main`: `src/tone.rs`, the new `Error` variants in
   `src/lib.rs`, `tests/tone_map.rs`, `tests/tone_map_oracle.rs`,
   `tests/support/tone_map_sweep.rs`, `tests/determinism.rs`, `tests/error_kind.rs`.
3. `AGENTS.md` section 15 "During verify" (its checks 9 to 12 are hard).
4. HANDOFF-263's handback last.

Order of work:
1. Run the gates yourself: `just test` (no extra flag), `just lint-ci`, `just lint-no-allow`,
   `just fmt-check`, `just doc-check`, stable 1.101 `cargo doc` with `-D warnings` on
   `--all-features`, `just wasm-check`, `just msrv`, `just validate`, `just cost-audit`,
   `just decisions-audit --changed origin/main~1` (or against `bdb2200`).
2. The attacks in HANDOFF-264, each mutant on a scratch copy outside the worktree.
3. Findings as `SB-N` / `FU-N`, the verdict, the handback with a real `tokens_total` from
   your own transcript (docs/cost-tracking.md "Measuring a cycle"; anchor on your session
   UUID; basis: transcript), `just handback-sync SPEC-101`. Leave `task.cycle` at verify
   and the spec's `verify_verdict` / `verify_rounds` alone: the ship stamps them with
   `just advance-cycle SPEC-101 ship`, from your verdict in the handback.
4. Tick the timeline's verify line, commit (plain-prose message bodies, explicit paths),
   push, and open the verify PR against `main`. Do not merge it.
