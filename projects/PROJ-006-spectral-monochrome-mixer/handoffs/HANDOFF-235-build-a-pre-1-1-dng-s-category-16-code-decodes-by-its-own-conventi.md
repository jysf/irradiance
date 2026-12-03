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
  id: HANDOFF-235
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-02
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-117

project:
  id: PROJ-006
  stage: STAGE-042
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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-235: a pre-1.1 DNG's category-16 code decodes by its own convention

## Delegation Summary

`claude-opus-5` (acting as architect) hands `SPEC-117` to `claude-opus-5` (acting as
implementer) for the **build** cycle. A Compression-7 plane in a DNG whose `DNGVersion`
is below 1.1.0.0 reads 16 extra bits after a category-16 code and `EXTEND`s them, as
Adobe's encoder wrote them and Adobe's SDK reads them, in both entropy paths, on strips
and tiles (`DEC-098`). Every other input, a versionless one included, follows T.81 as
today. No public item and no `Error` variant changes. `DEVELOP_VERSION` stays `"9"`.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-006-spectral-monochrome-mixer/brief.md`
- **Stage:** `./projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-042-decoder-correctness-from-the-7f0b584-review.md`.
  Read finding 3 and the Design Notes.
- **Spec:** `./projects/PROJ-006-spectral-monochrome-mixer/specs/SPEC-117-a-pre-1-1-dng-s-category-16-code-decodes-by-its-own-conventi.md`.
  Its Context has the fixtures' bytes and the evidence. The open questions, ACs, Failing
  Tests, site map, rule-clause map and mutants are the contract.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-098`: the two conventions, chosen by IFD0 `DNGVersion` (below 1.1.0.0 is legacy;
  absent or malformed is T.81); decoded, not refused; `SSSS` 16 never a `fast` entry;
  `DEVELOP_VERSION` stays `"9"`. Its status is proposed and is accepted at ship.
- `DEC-065`: the lookahead reader. §2 (a code not wholly buffered falls back having
  consumed nothing) binds the legacy arm. Its "`SSSS` 16 contributes no extra bits"
  bullet (line 94) gains an amended-by-DEC-098 line.
- `DEC-077`: the version tags and where they are read (IFD0).
- `DEC-051`: the `ErrorKind` table. No new variant, so no change, unless the maintainer
  answers Q1 the other way.
- `DEC-096`: STAGE-042's `DEVELOP_VERSION` bump to `"9"`, which this spec rides.

### Constraints that apply

- `no-panics-on-untrusted-input`: the legacy arms use the reader's existing checked
  bit reads; no new index or unchecked arithmetic.
- `oracle-must-be-shown-red`: the hand fixtures are red on `main` where the spec says,
  and each mutant is shown red.
- `test-before-implementation`: the failing tests come first.
- `one-spec-per-pr`.

### Prior related work

- SPEC-036 (the entropy decoder), SPEC-037 (reconstruction), SPEC-070 (the lookahead,
  `DEC-065`), SPEC-086 (the version tags).
- SPEC-115 and SPEC-116 (PRs 427 to 436): this stage's first two specs and the model for
  this one.

### Facts the design probe measured (2026-12-02, `main` ad2e467)

- B-LEGACY in a DNG 1.0 file: `main` gives `Ok`, `0 16383 16388 49156 / 16383 16380 49148
  65531` (expected `0 5 32773 32770 / 32768 100 101 65535`). A-LEGACY:
  `LjpegInvalidHuffmanTable`. X (payloads): `Ok`, `0 32768 0 32768 / 32768 0 32768 0`
  (expected `32769 1 0 4661 / 1 43982 60367 43983`). T (truncated): `Ok`, `0`. The same
  as one 4 × 2 tile.
- Adobe `dng_validate` 1.7.1 stage 1 gives the expected samples for every legacy fixture
  in a DNG 1.0 file, strips and tile. Labelled 1.1 it reads B-LEGACY exactly as `main`
  does. Labelled 1.0 it misreads the T.81 streams (A-T81 starts `5217 5210 17928`). On T
  it pads and returns `65533`. The SDK is local only.
- A scratch prototype (L1 to L6, P1, P2; `spec-117-design-prototype.diff.txt`) decodes
  every legacy fixture right, leaves every T.81 fixture under 1.1 and 1.4 as before, and
  gives `LjpegUnexpectedMarker { marker: 0xD9 }` for T and for A-T81 labelled 1.0. Its
  long-code unit check gave `−65535, +1` (legacy) and `32768, 0` (T.81). Its full suite
  with the corpus is in the spec's "Moved assertions".
- Corpus: one held file is DNG before 1.1 (the M Monochrom, uncompressed, no SOF-3). No
  held SOF-3 table lists `SSSS` 16. No held output changes.
- Notes folder (outside the repo):
  `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`
  - `spec-117-design-handcat16.py.txt`: the fixtures' bit strings, tables and samples.
  - `spec-117-design-wrapdng.py.txt`, `-wraptile.py.txt`: the DNG wrappers used for
    the probe and the SDK (the tests use `tests/support/tiff.rs` instead).
  - `spec-117-design-probe.rs.txt`: the probe.
  - `spec-117-design-prototype.diff.txt`: the prototype (a guide, not the answer: its
    docs are not done, and its unit check was a throwaway).
  - `spec-117-design-probe-output.txt`, `-corpus.txt`, `-prototype-suite.txt`: the
    outputs above.

### Watch-outs found at design

- **The `fast` table answers first.** B-LEGACY's category-16 code is 2 bits, so with
  `16 => (0, 32768)` still in `build_lookahead` the `fast` hit returns 32768 before the
  `lookup` arm sees the convention. L5 is not optional; M5 proves it.
- **A legacy difference does not fit a `fast` entry.** `fast_entry` stores
  `diff + 32767` in 16 bits; `|d|` reaches 65535 under the legacy rule.
- **The bit-at-a-time path is reached two ways:** a code longer than 11 bits (the
  long-code unit test) and a payload not wholly buffered at the scan end (T). Mid-scan,
  `decode_buffered` tops the buffer up to at least 57 bits first, so 18 bits are always
  there.
- **`ReferenceReader` is frozen.** Do not give it the convention. The SPEC-070
  differential test stays T.81; AC8's random check compares the two live paths under the
  legacy convention.
- **`receive` and `extend` already work at 16;** only their docs say `0..=15` and
  `1..=15`.
- **Stuffing.** A-LEGACY, B-LEGACY, X and T contain stuffed `FF 00` pairs; copy the
  bytes exactly.
- **The fuzz targets:** `PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz
  run ljpeg …` and `… plane …` (`guidance/toolchain-brief.md`). Run them in the
  background. `__fuzz_ljpeg` stays T.81, so the `ljpeg` target covers the `fast` change
  and the `plane` target's seeds carry no `DNGVersion`; that is expected.
- **`just test` logs:** redirect into `target/`, not the scratchpad.

## Expected Deliverables

- Code changes implementing SPEC-117's ACs, with every failing test passing.
- The CHANGELOG entry, the `"9"` sentence and DEC-065's amended-by line.
- `DEC-098` left as `proposed` (ship accepts it). Add a build note to it only if the
  build departs from it.
- A PR against `main` from `fix/spec-117-category-16-pre-dng-1-1`, referencing
  HANDOFF-235, SPEC-117, STAGE-042, PROJ-006 and DEC-098. The PR's Oracle line names the
  hand fixtures and the mutants. Its Provenance line reads: "none, no new algorithm; the
  legacy convention's source is Adobe's DNG SDK 1.7.1 behaviour, read and cross-checked
  locally, not copied".

## Out of Scope

- STAGE-042's other findings. Detecting a T.81 stream mislabelled DNG 1.0 (Q4).
  Changing `encode_scan` or any test writer to emit the legacy form. Performance work.
  PROJ-007 and PROJ-008 files.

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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (3 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>
