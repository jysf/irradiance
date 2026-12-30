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
  id: HANDOFF-266
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-29
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-128

project:
  id: PROJ-008
  stage: STAGE-039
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
  tokens_total: 8948735            # REAL combined count — what cost-audit reads
  estimated_usd: 6.70              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 45
  branch: verify/spec-128-srgb-f32-encoders
  pr: 529
  completed_at: 2026-12-29         # YYYY-MM-DD
  notes: "A FLOOR measured over transcript 718b28f5-b4bf-4067-88e7-49e58d54c364.jsonl (the session id in this session's tool-results and tasks paths) before the handback commit: 56 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 112, cache-creation 156,284 (all 1-hour), cache-read 8,761,986, output 30,353, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Verdict APPROVED at 22f9f18 with FU-1 and FU-2." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-29
---

# HANDOFF-266: Verify SPEC-128, sRGB16 and sRGB8 encoders for display-linear f32

## Delegation Summary

The STAGE-039 orchestrating session (acting as `architect`) hands `SPEC-128` to a cold
`claude-opus-5` session (acting as `verifier`) for the **verify** cycle. The build merged in PR
528 (branch `feat/spec-128-srgb-f32-encoders`, merge commit `22f9f18` on `main`), and its
handback is in HANDOFF-265. The verify is independent and non-negotiable (`DEC-003`).
Re-derive every check from the spec, `DEC-105` and the code on `main`. Do not take the
builder's report as evidence.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/SPEC-128-srgb16-and-srgb8-encoders-for-display-linear-f32.md`
  (the rule, the design probe, AC1 to AC10, the rule-clause map, mutants M1 to M10)
- **Decision:** `./decisions/DEC-105-the-display-linear-f32-srgb-encoders-quantise-to-u16-round-half-up-in-f64-clamp-to-0-1-and-refuse-non-finite-input.md`
  (proposed; the ship accepts it)
- **Build handback:** HANDOFF-265. Read it last, after you have formed your own view.
- **Verify prompt:** `./projects/PROJ-008-scene-linear-f32-tone-mapping/specs/prompts/SPEC-128-verify.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, and `AGENTS.md` section 15, "During
  verify".

### Decisions that apply

`DEC-105`, `DEC-018`, `DEC-025`, `DEC-089`, `DEC-009` (negative control), `DEC-021` (the
in-process oracle red-proof shape), `DEC-051` (wildcard-free `kind`), `DEC-016`.

### Constraints that apply

`oracle-must-be-shown-red`, `test-before-implementation`, `no-panics-on-untrusted-input`,
`provenance-recorded-per-algorithm`, `no-new-top-level-deps-without-decision`,
`one-spec-per-pr`, `library-not-application`.

## Expected Deliverables

- A verdict on the SPEC-128 build, with findings labelled `SB-N` (ship-blocking) or `FU-N`
  (follow-up), numbered from 1, written into this handoff's `## Handback`.
- The handback block filled with a real `tokens_total`, then `just handback-sync SPEC-128`.
- A verify PR against `main` from branch `verify/spec-128-srgb-f32-encoders`. It holds only
  this handoff, the spec's verify cost fields and the timeline. Leave the build's code and
  tests unchanged.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold. Attack at least the
following.

1. **The quantiser's exactness claim.** Independently of the spec's probe, re-run rule 2
   over every `f32` bit pattern in `[0, 1]` (1,065,353,217 inputs, a few seconds in a release
   build in scratch). Compare it with your own integer round-half-up oracle written from the
   bits. Confirm 0 differences, that `x = 0.5` is the only tie, and the AC1 anchors. Then
   check the FMA argument: is `f64::from(x) * 65535.0` really exact for every `f32` in range,
   and does `f64::mul_add(x, 65535.0, 0.5)` give the same `q` everywhere?
2. **The oracle and its red-proof.** Run the red-proof in `tests/srgb_f32_encode.rs` and the
   `src/tone.rs` unit tests, and confirm the pre-registered counts (98,303, 98,812 and
   32,768 on 196,605 points). Is the test's oracle written from `DEC-105`'s text, and not
   copied from `src/tone.rs`? Apply M1, M2 and M3 to a **scratch copy** of the library
   (never the worktree) and confirm the tests go red there too, not only in-process.
3. **The refusal order and the dst-untouched rule** (rule 1, AC5). Apply M5 (NaN encoded as
   0), M6 (last bad index), M7 (write as you go) and M8 (non-finite checked before length)
   to a scratch copy, for both encoders. Each must go red.
4. **The 8-bit path.** Confirm `encode_srgb8_from_f32_into` goes through the 16-bit `q`.
   Apply M9 (a direct 8-bit quantise) in scratch and confirm AC2's 8-bit half goes red.
5. **The determinism hashes** (AC7). Confirm the four constants were recorded once on arm64,
   that the x86_64 CI leg passed on `22f9f18` (`gh run list --branch main`), and that no
   existing hash constant changed. Run the red-proof, and apply M10 (state across samples)
   in scratch to see the slice tests move.
6. **AC9 and AC10.** Check AC9 (nothing else moves: tables, `tests/tone_oracle.rs`, the
   existing encoders, `tone_map_f32_into`, the source scan's token list, `[dependencies]`).
   For AC10, read the rustdoc itself, not only the test: does it state anything numeric it
   did not measure? Also check the provenance row's class and the CHANGELOG entry.
7. **The builder's deviation.** AC8's slice test on input (a) moved to `tests/determinism.rs`
   as `srgb_f32_encode_is_slice_invariant_on_the_hash_input`. Is it equivalent to what AC8
   asks? Also check the no-panic sweep fix noted in commit `4136c33`.

Mutants must be crash-safe: copy the crate to a scratch directory, mutate there, run there,
and delete it. Never leave a mutant in the worktree. At the end, `git status` must show no
`src/` or `tests/` changes.

Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST / REJECTED.

## Out of Scope

- Fixing anything you find: report a finding, don't fix it.
- Merging, tagging or publishing.
- Touching PROJ-007 files.
- `SPEC-127` (Hable) and `SPEC-101/FU-2`, `FU-3`.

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

- **Branch / PR:** `verify/spec-128-srgb-f32-encoders`, PR https://github.com/jysf/irradiance/pull/529
- **Completed at:** 2026-12-29
- **All acceptance criteria met?** yes. AC1 to AC10 are met and tested; two follow-ups below, neither ship-blocking.
- **For `verify`:** ✅ **APPROVED at `22f9f18`** (the PR 528 merge on `main`).

#### Gates (run by this session, macOS arm64, all exit 0)

- `just test`: 1,330 passed, 0 failed, 1 ignored (the default root, so the Tier-B corpus files were SKIP; SPEC-128 is Tier A only). Re-run with `IRRADIANCE_CORPUS_DIR` set: 1,330 passed, 0 failed, 1 ignored, 0 corpus SKIP lines, exit 0.
- `just lint-ci`, `just lint-no-allow`, `just fmt-check`, `just doc-check`; stable 1.101.0 `cargo doc --no-deps --all-features` with `RUSTDOCFLAGS="-D warnings"` (via `rustup run stable`).
- `just wasm-check`, `just msrv`, `just validate`, `just cost-audit`.
- `just decisions-audit --changed c0c6ee2`: advisory list. The records that govern this change (DEC-105, DEC-018, DEC-025, DEC-089, DEC-051, DEC-016, DEC-009, DEC-021) were re-read against the code and are consistent. The rest are flagged only because `src/lib.rs` was touched.
- CI on `22f9f18` (run 52677226467): every job green. The `determinism (ubuntu-latest, x86_64)` log shows `uname -m: x86_64`, `host: x86_64-unknown-linux-gnu` and `srgb_f32_encode_hash_matches_committed ... ok`.

#### Attack 1: the quantiser's exactness, re-measured from scratch

A scratch release binary, outside the repo, ran rule 2 over all 1,065,353,217 bit patterns `0x0000_0000..=0x3f80_0000`. It was compared with my own oracle, written independently of both test copies: `x = n / 2^s` from the bits, and `q = floor((2·n·65535 + 2^s) / 2^(s+1))` in `u128`. It took 6.7 s.

| Measured | Result |
|---|---|
| rule 2 vs my oracle | **0** differences |
| `f64::mul_add(x, 65535.0, 0.5)` vs my oracle | **0** differences (hardware FMA on arm64) |
| `f64::from(x) * 65535.0` vs the exact product (`n·65535`, then an exact power-of-two scale) | **0** inexact products |
| exact ties | one, `0x3f00_0000` (`x = 0.5`) |
| non-decreasing | yes, 0 decreasing steps |
| largest `x` with `q = 0` | `0x3700_0080`; `0x3700_0081` gives `q = 1` |
| `v / 65535.0` as `f32` round trip, all 65,536 `v` | 0 failures |
| mutants over `[0, 1]`: the rule in `f32` / truncation / scale by 65536 / round half to even | 32,768 / 75,496,896 / 12,615,551 / 0 |

Every number in the spec's probe table and `DEC-105`'s mutant table reproduces exactly. The FMA argument holds: the product has at most 24 + 16 = 40 significant bits, so it is exact in `f64`, and I also observed that directly.

#### Attack 2: the oracle and its red-proof

- I watched the in-process red-proof print `M1 98303, M2 98812, M3 32768` on the 196,605-point sweep, and all its asserts pass, including the negative control (0) and the one-moved-element case (1). My own oracle gives the same three counts on the same sweep. The sweep holds all 32,768 inputs where the `f32` mutant differs over the whole domain, so the spec's claim is confirmed.
- The test's `integer_oracle` is written from the bits (`m · 65535` plus a half-up shift in `u128`) and not from `quantise_unit_f32`. The integration copy is a verbatim copy of the unit-test copy, as the spec asks, and both landed in the tests-first commit `78a7a39`, before the helper had a body. Its `shift > 41` cut-off is correct, because `p < 2^40`.
- **Mutants on a scratch copy of the crate (`git archive` of HEAD, outside the worktree).** Each was applied to `src/tone.rs` there, then `cargo test --lib --test srgb_f32_encode --test determinism` ran, and the file was restored. The unmutated control was green.

| Mutant | Went red (tests that failed) |
|---|---|
| M1 truncation | both unit tests, `anchors…`, `encoders_match_the_integer_oracle`, `every_sign_and_exponent_never_panics`, `to_linear_f32_output…`, `srgb_f32_encode_hash_matches_committed`, `srgb_f32_encode_determinism_red_proof` |
| M2 `· 65536` clamped | the same eight |
| M3 rule in `f32` | both unit tests, `anchors…`, `encoders_match_the_integer_oracle` (**not** AC2 and **not** the four hashes; see the note below) |
| M5 NaN encoded, no scan | `non_finite_input_names_the_lowest_bad_index`, `nothing_is_written_on_any_refusal`, `refusals_come_in_rule_order`, `every_sign_and_exponent_never_panics`, `slices_give_bit_identical_output` |
| M6 `rposition` (last bad index) | `non_finite_input_names_the_lowest_bad_index` |
| M7 check and write as you go | `nothing_is_written_on_any_refusal` |
| M8 non-finite checked before length | `refusals_come_in_rule_order` |
| M9 direct 8-bit quantise (`round(x · 255) · 257`, then `SRGB_ENCODE_8`) | `to_linear_f32_output…` (its 8-bit half; the 16-bit encoder was untouched), `anchors…`, `encoders_match…`, the no-panic sweep, both hash tests |
| M10 running max of `q` within a call | `slices_give_bit_identical_output`, `srgb_f32_encode_is_slice_invariant_on_the_hash_input`, both hash tests, `anchors…`, `encoders_match…` |

M5 to M8 change the shared private helper, so one mutant covers both encoders, and every refusal test asserts on both. The worktree's `src/` and `tests/` were never written to.

#### Attack 3: refusal order and dst-untouched

These are covered by M5 to M8 above. Rule 1 in the code is `require_matching_length` first, then `position(!is_finite)`, then the write loop, which matches `DEC-105` exactly.

#### Attack 4: the 8-bit path

`encode_srgb8_from_f32_into` calls the same generic helper with `&SRGB_ENCODE_8`, so it uses the same `quantise_unit_f32` `q`. M9 is caught by AC2's 8-bit half.

#### Attack 5: determinism hashes

- `git log -G` on the constant shows exactly two commits: `78a7a39` (placeholders) and `853ce3f` (the recorded values, arm64). No later re-recording.
- No existing hash constant changed: no removed `0x…` line in `tests/determinism.rs` across `18d0a71..22f9f18`.
- The red-proof's control reproduces the constants. I observed 307 and 462 differing samples for the truncation mutant on inputs (a) and (b), matching `docs/determinism.md`'s build-time figures.
- In scratch, M1, M2, M9 and M10 each moved the committed hashes.

#### Attack 6: AC9 and AC10

- **AC9.** `src/tone_table.rs`, `tests/tone_oracle.rs`, `tests/support/`, `Cargo.toml` and the source scan's token list are 0 lines changed. The three `u16` encoders and `tone_map_f32_into` are unchanged; the only removed lines in `src/tone.rs` are module or `TONE_MAP_VERSION` doc text and the test `use` list. The scan reads the whole shipped part of `src/tone.rs`, so it covers the new code.
- **AC10: numbers in the docs.** Every number in the new rustdoc, `docs/determinism.md`, the provenance row and the CHANGELOG entry was either measured by me (1,065,353,217; 98,303 / 98,812 / 32,768; 307 / 462), asserted by a test (196,605; 4,608; 65,536) or exact by analysis (40 significant bits). The two `pub fn` rustdocs state no tolerance at all. **No unmeasured figure found.**
- **Provenance and CHANGELOG.** The provenance row is class 1, our own arithmetic, with no implementation read, which is honest (check 11). The CHANGELOG entry is accurate. There is no new dependency (check 12), and no parser, so check 10 (fuzz) does not apply: `DEC-089` §6's sweep stands in.

#### Attack 7: the builder's deviation

- `srgb_f32_encode_is_slice_invariant_on_the_hash_input` encodes `tone_map_input()` itself, which is AC7's input (a). It splits at every 4,096th index and every index of the first 64, for both encoders, so it is exactly AC8.
- The relative-index refusal fixture (NaN at 10, split at 8, index 2) stays in `tests/srgb_f32_encode.rs`. It is equivalent, and M10 is caught by both slice tests.
- The `4136c33` sweep fix is sound. The oracle underflows on an exponent field of 255 (`150 - 255` in `u32`), so it must run only on finite input. The test still asserts `index: 0` for every non-finite case and the 4,608 count per encoder.

#### Findings

- **FU-1 (doc, stale claim).** `src/tone.rs:58-62`, the module docs' "Caller-owned buffers", says "The one thing an encoder can check before writing is the length". The private `require_matching_length` doc at `:69` says the same ("the one precondition the encoders can verify without writing"). Both are now false for `encode_srgb16_from_f32_into` / `encode_srgb8_from_f32_into`, which also scan for and refuse non-finite input before writing. Doc-only: it misleads a reader and fails no consumer.
- **FU-2 (red-proof gap, 8-bit hashes).** `srgb_f32_encode_determinism_red_proof` moves only the two 16-bit hashes. The two 8-bit hashes and the new `hash_u8` helper have no committed red-proof, so a `hash_u8` that ignored its input would still match its committed constant. The spec asked only for 16-bit, so this is not a build deviation. In scratch, M1, M2, M9 and M10 did move the 8-bit hashes, but no committed test shows that.
- **Note (not a finding).** The four hashes are blind to M3 (the rule in `f32`): it differs on only 32,768 inputs in `[0, 1]`, and none of them is in the hash inputs. That regression class is caught exactly by the oracle and the anchors, which is where `DEC-105` puts the guarantee. The hashes are a cross-arch check, not the exactness proof.
- **Nit (not a finding).** The lookup uses `.unwrap_or_default()` where `DEC-105` rule 3 and the spec say `.unwrap_or(0)`. It is the same value for `u16` and `u8`, needed by the generic helper, and unreachable anyway.

### Cost self-report

- **Tokens (total):** 8,948,735 (a floor)
- **Estimated USD:** 6.70
- **Duration (minutes):** about 45
- **Source of the number:** this session's transcript `718b28f5-b4bf-4067-88e7-49e58d54c364.jsonl` (the UUID in this session's tool-results and tasks paths), measured per `docs/cost-tracking.md` "Measuring a cycle": each `message.id` counted once at its largest `output_tokens`, no subagents, all `claude-opus-5-5`. It was taken before the handback commit and push, so it is a floor.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by this verify. The build's one deviation (AC8 on input (a) moved to `tests/determinism.rs`) is equivalent; see attack 7.
- **Follow-up work identified:** FU-1 and FU-2 above, for the ship to disposition.

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The spec's probe table and mutant fixtures made every claim checkable. The one gap: the determinism red-proof shape names only the 16-bit hashes, which is how FU-2 slipped through design.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `just test` at the default root skips the Tier-B corpus silently, apart from SKIP lines. The verify prompt could say whether the corpus is expected for a Tier-A spec.

3. **If you did this task again, what would you do differently?**
   — I would start the scratch crate copy and the mutant loop first, before reading the docs, because the nine rebuilds were the long pole, not the full-domain probe (7 s).
