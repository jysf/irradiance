# app.just — YOUR project's commands (build, dev, test, deploy, …)
#
# This file is PROJECT-OWNED. The root `justfile` is template-managed and
# imports this one (`import? 'app.just'`), so:
#   - Put every app-specific recipe HERE, not in the root justfile. Template
#     updates then never conflict with your commands.
#   - Everything defined here is a normal `just` recipe: `just build`,
#     `just dev`, `just test`, etc. Run `just --list` to see them alongside
#     the template's workflow commands (`status`, `new-spec`, …).
#   - These should mirror the "Commands (exact)" block in AGENTS.md §6 — that
#     section documents them for humans; these make them runnable.
#
# Filled in by SPEC-001 (crate scaffold). `irradiance` is a Rust library —
# no dev server, no install step beyond the toolchain itself.

# Install dependencies — nothing to install; the toolchain is the dependency
install:
    cargo fetch

# Run the app locally — no dev server; this is a library. Watch-build instead.
dev:
    cargo build

# Build the app / produce the release artifact
build:
    cargo build --release

# Run the app's test suite.
#
# `corpus-status` runs FIRST and prints one line per manifest entry — present,
# or SKIP + the path it looked at. That is the whole point of the ordering:
# measured at SPEC-002 design, an `eprintln!` inside a PASSING test is captured
# (`cargo test` -> 0 SKIP lines; `cargo test -- --nocapture` -> all of them), so
# a skip announced from inside the harness is silent in exactly the case it
# exists for. A silent skip reports green for work it never did — the same
# defect class as an oracle that cannot go red (DEC-003, AGENTS.md §12 bar 4).
#
# Do NOT "fix" this by adding `-- --nocapture` below. That buries the corpus
# signal in full test output instead of surfacing it, and this recipe's
# contract is that `just test 2>&1 | grep SKIP` names any absent file with no
# extra flags.
#
# Both commands run under the `corpus` cargo profile (Cargo.toml, SPEC-072,
# DEC-066): `test` with opt-level 3, so debug assertions and overflow checks
# stay on, every test still runs (none deleted, filtered or ignored), and the
# full corpus suite takes about 2.5 min instead of about 37 in debug. The
# example and the tests share the profile, so the library compiles once. CI
# runs the debug commands (`test-debug` below), not these.
#
# The third command re-runs the three zero-allocation test binaries in the
# DEBUG profile. At opt-level 3 LLVM may delete an allocation whose result is
# unused, so under `corpus` those tests cannot see a dead `vec!` that a debug
# build counts (shown by mutation in the SPEC-072 verify, HANDOFF-152). Running
# them in debug here keeps `just test` from weakening them, including the
# corpus-gated `scratch_develop_allocates_nothing_on_q2m`, which CI (no corpus)
# never runs. Keep this list in step with every `tests/*_alloc.rs` file.
test:
    cargo run --quiet --all-features --profile corpus --example corpus-status
    cargo test --all-features --profile corpus
    cargo test --all-features --test develop_scratch_alloc --test plane_units_alloc --test previews_alloc --test dng_write_alloc --test colour_ring_alloc --test develop_threaded_alloc

# The same suite, unoptimised: the `dev`/`test` profile, exactly what `just
# test` ran before SPEC-072 and what CI's test job runs. For the rare case an
# unoptimised build matters, such as stepping through a test in a debugger.
# With the corpus set it takes about 37 min; run it in the background. Same
# corpus-status-first ordering, for the same reason as `test` above.
test-debug:
    cargo run --quiet --all-features --example corpus-status
    cargo test --all-features

# Run ONLY the live metadata oracle (SPEC-005) — exiftool/dnglab cross-checks
# plus the red-proof. Needs $IRRADIANCE_CORPUS_DIR for the tier-B half and
# exiftool/dnglab on PATH; both halves skip loudly, naming what's missing,
# when absent. The tier-A red-proof (`oracle_is_clean_on_an_unmodified_reading`,
# `oracle_names_the_one_field_that_was_perturbed`) needs neither and is the
# only half CI can run.
oracle-meta:
    cargo test --all-features --test metadata_oracle

# Lint / format check
# ⚠ PATCH-004: `cargo clippy` here is whatever PATH resolves — NOT necessarily a
# rustup toolchain. Measured 2026-09-06: the default toolchain is nightly, nightly
# ships no cargo-clippy, and Homebrew's 0.1.97 answers instead. An unpinned fast
# local check is legitimate; a gate that does not SAY what produced it is the
# defect this repo keeps paying for.
# Lint / format check — UNPINNED, and prints which clippy answered.
lint:
    @printf 'lint: using %s (%s) — unpinned; `just lint-ci` is what CI sees\n' \
        "$(cargo clippy --version 2>&1)" "$(command -v cargo-clippy || echo 'NOT ON PATH')"
    cargo clippy --all-targets --all-features -- -D warnings
    cargo fmt --check

# Format check only — the `cargo fmt --check` half of `just lint` as its own
# gate. Added because specs, prompts and handoffs across the repo already name
# `just fmt-check` as a gate (it never existed — the formatting check only ever
# lived inside `just lint`). This makes that name runnable without re-running
# clippy. The full local suite is still `just lint` (clippy + fmt); the gate CI
# sees is `just lint-ci` (pinned).
fmt-check:
    cargo fmt --check

# doc-check — rustdoc with warnings denied, on the --all-features and
# --no-default-features surfaces (SPEC-056). 0.2.0 shipped 19 public docs linking
# private items (rendered as plain text on docs.rs) because nothing built the
# docs. Fix by rewording, never by #[allow] or --document-private-items. Prints
# which rustdoc answered (PATCH-004). PATCH-007: then both surfaces again with
# --document-private-items, so a broken link in a private item's doc fails too.
# CI runs it as the `docs` job on @stable.
# Rustdoc gate — `cargo doc` with -D warnings, both feature surfaces.
doc-check:
    ./scripts/doc-check.sh

# SPEC-056's red-proof for `just doc-check` (oracle-must-be-shown-red covers
# gates; DEC-009). Copies the crate to a temp dir, runs the gate on the UNMUTATED
# copy as a negative control (must pass), injects one public doc comment linking
# a private item, and asserts the gate fails with rustdoc's
# private_intra_doc_links error naming the injected item. Working tree untouched.
doc-check-red-proof:
    ./scripts/doc-check-red-proof.sh

# wasm-check — builds the LIBRARY for wasm32-unknown-unknown, default features
# and `--features write` (SPEC-096). The "Anatomy of a RAW" demo
# (jysf/irradiance-demo) runs the published crate compiled to WebAssembly, and
# nothing else compiles for wasm32. A BUILD gate: std calls that compile on
# wasm32 and fail at run time (Instant::now, std::fs) are outside it. ~/.cargo/bin
# goes first on PATH because Homebrew's rust has no wasm32 std; the script names
# that cause if it is hit. CI runs it as the `wasm32` job on @stable.
# Browser-target gate — the library builds for wasm32-unknown-unknown, both surfaces.
wasm-check:
    PATH="$HOME/.cargo/bin:$PATH" ./scripts/wasm-check.sh

# SPEC-096's red-proof for `just wasm-check` (oracle-must-be-shown-red covers
# gates; DEC-009). Temp copy: the gate passes the UNMUTATED copy, then fails on a
# unix-only std API (E0433) and on a 64-bit usize constant behind `write` (E0080),
# each of which still builds natively. Working tree untouched.
wasm-check-red-proof:
    PATH="$HOME/.cargo/bin:$PATH" ./scripts/wasm-check-red-proof.sh

# Type check — Rust has no separate typecheck; `check` is the fast path
typecheck:
    cargo check --all-targets --all-features

# Licences — the permissive-only gate (constraint no-copyleft-dependencies).
#
# ⚠ This covers the LIBRARY's graph ONLY. `fuzz/` is a separate package
# (DEC-011) and cargo-deny evaluates one manifest's graph at a time, so this
# recipe does not see a single one of libfuzzer-sys's dependencies. Run
# `just deny-fuzz` too — see below.
#
# Licences — the permissive-only gate over the LIBRARY's graph.
deny:
    cargo deny check licenses

# The same gate over the FUZZ graph (`irradiance-fuzz`, DEC-011). The tenth gate.
#
# ⚠ Not redundant with `just deny`, and the difference is not cosmetic: the two
# graphs share nothing except this library. DEC-011 originally recorded this as
# a corner cargo-deny could not reach and hand-checked the licences instead;
# SPEC-003's verify cycle ran it and it FAILED on two real defects the
# hand-check had missed (libfuzzer-sys declares `(MIT OR Apache-2.0) AND NCSA`
# — conjunctive — and `irradiance-fuzz` carried no `license` field at all). The
# gate was never absent; it was never invoked.
#
# `--manifest-path` is the whole fix. Keep both recipes green before claiming
# the licence gate passes.
#
# Licences — the same gate over the FUZZ graph.
deny-fuzz:
    cargo deny --manifest-path fuzz/Cargo.toml check licenses

# SPEC-055's red-proof for BOTH licence invocations above (DEC-048;
# oracle-must-be-shown-red covers gates). Until SPEC-055 the licence check
# evaluated no dev-dependency at all — a GPL dev-dep passed `just deny` and
# `just deny-fuzz` — and `include-dev = true` in deny.toml is the fix. This
# proves it: control green on both graphs with toml/ssimulacra2 evaluated, a
# synthetic GPL-3.0-only dev-dep rejected by name in the root AND the fuzz
# graph, the same mutation passing with include-dev removed (the knob is the
# teeth), and isolation. Temp copy; local path crate, no network; working tree
# untouched. See scripts/deny-red-proof.sh.
deny-red-proof:
    ./scripts/deny-red-proof.sh

# SPEC-055's package-surface check (review finding #6, DEC-048): the internal
# `irr` bin is gated behind the empty `irr` feature, so the default build and
# the packaged crate (what `cargo install irradiance` builds) must produce NO
# executable. Builds and reads cargo's JSON artifact stream; a positive control
# (`--features irr` produces irr) and a red half (required-features stripped in
# a temp copy surfaces irr) prove the detector bites. Build irr by hand with
# `cargo build --release --features irr`. See scripts/package-targets-check.sh.
package-targets-check:
    ./scripts/package-targets-check.sh

# PATCH-005 (STAGE-042 finding 5): proves package-targets-check inspects the
# archive it built. Runs the check over temp copies with CARGO_TARGET_DIR
# outside them — a clean crate passes, a stale bad archive planted under
# target/package is ignored, and an unbuildable package fails despite a stale
# good archive planted there. Working tree untouched. See the script's header.
package-targets-check-red-proof:
    ./scripts/package-targets-check-red-proof.sh

# Prove the LIBRARY's panic-free lint policy actually rejects violating code —
# one violation per policy lint, injected into a temp-dir copy of src/lib.rs,
# so src/lib.rs's own #![deny(...)] is what must reject them. The UNMUTATED
# copy is run first as a negative control and must pass; without that, a red
# proves only that clippy failed, not that the policy rejected anything
# (constraint oracle-must-be-shown-red applied to a gate; SPEC-001 acceptance
# criterion 5; DEC-009, superseding DEC-007).
# See scripts/lint-red-proof.sh.
lint-red-proof:
    ./scripts/lint-red-proof.sh

# PATCH-002's red-proof for the STAGE orchestration-cost half of cost-audit:
# empties a shipped stage's orchestration_cost — template comment and all, so
# the naive `grep tokens_total` implementation is genuinely exercised — and
# asserts the gate rejects it BY NAME with a reason, while the grandfathered
# STAGE-001 stays exempt. Runs entirely in a temp copy. See
# scripts/cost-audit-red-proof.sh's header for why the injection keeps the comment.
cost-audit-red-proof:
    ./scripts/cost-audit-red-proof.sh

# PATCH-006's red-proof for `just handback-sync`: in a temp copy, a patch
# (archived and active) and a spec archived under specs/done/ each get their
# verify handback synced, and a second run changes nothing. Red before
# PATCH-006 ("Unknown argument: PATCH-005", "Spec not found: SPEC-122").
handback-sync-red-proof:
    ./scripts/handback-sync-red-proof.sh

# SPEC-016's red-proof for the front-matter PARSE gate in `just validate`.
# `just validate` reported "valid required front-matter" by GREPPING for keys —
# it never parsed — so front matter no YAML parser could read was reported valid
# (one such artifact shipped and was archived). This proves the parse gate is not
# decorative: a grep-satisfiable, parse-broken fixture is REJECTED by name with
# the parser's OWN message (an exit code alone cannot tell a real parse failure
# from a check that never ran — a wrong parser API fails uniformly), while the
# required-keys half still passes it, and the tree is green again once the
# fixture is removed. Runs entirely in a temp copy. See the script's header.
validate-red-proof:
    ./scripts/validate-red-proof.sh

# SPEC-023's gate OVER the gates. Scans the verdict-bearing scripts/*.sh for the
# mute-death shape — a gate that reports green (or dies) without its check
# running: a process/command substitution that swallows a verdict oracle's exit,
# an unguarded `grep` in a command substitution (a zero-match aborts the gate
# under set -e), or a `success`/green line with no count asserted (§16 rules 2-3,
# signal a-gate-that-fails-mutely-is-a-gate-that-never-ran). It excludes comments
# and asserts its own scan count — a glob that matched nothing is a loud failure,
# not a green pass. shellcheck is NOT the engine (SC2143/2181/2015 miss this
# semantic class). See scripts/gate-audit.sh's header.
gate-audit:
    ./scripts/gate-audit.sh

# SPEC-023's red-proof for `just gate-audit` (oracle-must-be-shown-red covers
# gates, SPEC-003/FU-14): control clean, then each of the three mute-death shapes
# injected into a COPIED gate is caught BY NAME and shape, a shape-shaped COMMENT
# is NOT flagged (the comment-exclusion trap gate-audit itself must survive), and
# the tree is green once the injections are removed. Runs entirely in a temp
# copy; the working tree is never written to. See the script's header.
gate-audit-red-proof:
    ./scripts/gate-audit-red-proof.sh

# SPEC-074 / DEC-067: fail when any TRACKED path component is longer than 150
# bytes, naming each one. Tools that copy the tree write a temporary file beside
# each file (the file name plus about 45 bytes for `cargo semver-checks`'
# baseline clone), and names over about 210 bytes broke that clone. 150 leaves
# room and is above the longest DEC name (130). CI runs it in the cost-data job.
name-length-check:
    ./scripts/name-length-check.sh

# PATCH-008: no value read from or derived from a Photography Blog (-PB) corpus
# file in the committed code and data (src/, tests/, examples/, fuzz/, scripts/,
# the manifests). Check 1, always and in CI: a -PB path with a pin-shaped literal
# on its line or the 6 after. Check 2, where the local pin file is present (set
# IRRADIANCE_CORPUS_DIR): no value of that file anywhere in scope. Prose in docs/,
# projects/, the CHANGELOG and the README is out of scope. CI runs it in cost-data.
# Fails on a -PB-derived value in the committed tree.
pb-guard:
    python3 scripts/pb-guard.py

# PATCH-008: pb-guard's red-proof, on a temp copy with a synthetic pin file.
pb-guard-red-proof:
    ./scripts/pb-guard-red-proof.sh

# PATCH-008: write the local pin file (the -PB files' manifest entries and
# tier-B pins) into $IRRADIANCE_CORPUS_DIR, recreated from the public git
# history that registered them. Never commit its output. `--force` replaces an
# existing file; `--out FILE` writes elsewhere; see the script's header.
# Recreates the local -PB pin file outside the repository.
local-pins *args:
    python3 scripts/local-pins.py {{args}}

# SPEC-074 / DEC-067: the release semver check, against the crates.io baseline
# (the latest published irradiance), NOT a git baseline. `--baseline-rev` clones
# the whole repo, `projects/` included, and every tag cut before SPEC-074
# (v0.2.2 included) still holds names long enough to crash that clone ("File
# name too long"). The published crate packages no `projects/`. Not a CI gate:
# docs/rust-ecosystem-and-semver-decisions.md §2.4 keeps that open.
# This bare form resolves its baseline from crates.io, so it DOWNLOADS; a cycle
# under the no-download rule uses `semver-check-offline` below instead.
#
# PATCH-009 fix-up (verify punch item P-2): the release type is passed here too,
# with the same default and validation as `semver-check-offline` (see below for
# why `minor`, and why the tool's own guess is wrong for a 0.x minor bump), and
# the same guard: both feature sets run, and each must report a positive number
# of checks. Both recipes share scripts/semver-checks-guarded.sh.
# The release semver check against the crates.io baseline (downloads it).
semver-check release_type="minor":
    bash scripts/semver-checks-guarded.sh run semver-check "{{release_type}}"

# PATCH-008 (signal semver-check-recipe-does-not-name-the-offline-baseline): the
# same check with no download. The baseline is the published crate as cargo
# already holds it, unpacked in the local registry cache:
#   $CARGO_HOME/registry/src/index.crates.io-*/irradiance-<baseline>/
# and it runs as
#   CARGO_NET_OFFLINE=true cargo semver-checks --baseline-root <that directory> \
#     --release-type <release_type>
# twice: default features, then --all-features. `baseline` is the LAST PUBLISHED
# version the release is checked against (raise it after each publish, once that
# version is in the cache). It refuses, naming the path it looked for, when that
# version is not in the cache (fetching it is the maintainer's call, never this
# recipe's), and never falls back to an older cached version: an older baseline
# would check less than the release breaks. The default is 0.3.0 (published
# 2026-12-08; PATCH-011), moved from 0.2.7, which the recipe still accepts as an
# explicit first argument, `just semver-check-offline 0.2.7`.
#
# PATCH-009 (signal semver-check-release-type-on-a-0x-minor-bump): the release type
# is passed, never inferred. cargo-semver-checks reads a 0.x minor bump (0.2.7 to
# 0.3.0) as a major change, runs 0 checks, and still prints "no semver update
# required" and exits 0. `release_type` defaults to `minor`: check that the release
# breaks nothing, which is this crate's policy for a 0.x minor bump. `patch` also
# runs the minor-level lints. `major` is refused, since it checks nothing. As a
# second guard, each feature set's run must report a positive number of checks
# (PATCH-009 fix-up, verify punch item P-1: colour codes are stripped first, and
# a missing or reworded summary line fails); scripts/semver-checks-guarded.sh.
#
# PATCH-009 (signal ignored-cargo-lock-breaks-a-fresh-offline-semver-check):
# Cargo.lock is gitignored, so a fresh worktree has none, and an offline resolve
# may pick a version that is in the registry index but not downloaded (serde_derive
# 1.0.230 at 0.3.0), then fail with an HTTP request error. The recipe refuses up
# front when there is no Cargo.lock, before cargo writes one, and names the main
# checkout's lock to copy in; with a lock, `cargo fetch --offline` must find every
# locked package in the cache first, or the recipe says which step failed.
# The release semver check offline, against the cached published baseline.
semver-check-offline baseline="0.3.0" release_type="minor":
    #!/usr/bin/env bash
    set -euo pipefail
    bash scripts/semver-checks-guarded.sh validate semver-check-offline "{{release_type}}"
    cargo_home="${CARGO_HOME:-$HOME/.cargo}"
    root=""
    for d in "$cargo_home"/registry/src/index.crates.io-*/irradiance-{{baseline}}; do
        if [ -f "$d/Cargo.toml" ]; then root="$d"; fi
    done
    if [ -z "$root" ]; then
        echo "semver-check-offline: irradiance {{baseline}} is not in the local registry cache" >&2
        echo "  (looked for $cargo_home/registry/src/index.crates.io-*/irradiance-{{baseline}}/Cargo.toml)" >&2
        exit 1
    fi
    if [ ! -f Cargo.lock ]; then
        echo "semver-check-offline: no Cargo.lock here (it is gitignored, so a fresh worktree has none)." >&2
        echo "  An offline resolve can pick a package version that is not downloaded and fail." >&2
        main_lock=""
        common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)"
        if [ -n "$common" ] && [ -f "$(dirname "$common")/Cargo.lock" ]; then
            main_lock="$(dirname "$common")/Cargo.lock"
        fi
        if [ -n "$main_lock" ]; then
            echo "  Copy the main checkout's lock in, then rerun:  cp '$main_lock' ." >&2
        else
            echo "  Copy a Cargo.lock from a checkout that builds offline, then rerun." >&2
        fi
        exit 1
    fi
    if ! CARGO_NET_OFFLINE=true cargo fetch --offline >/dev/null 2>&1; then
        echo "semver-check-offline: Cargo.lock names a package that is not in the local cache;" >&2
        echo "  cargo fetch --offline says:" >&2
        CARGO_NET_OFFLINE=true cargo fetch --offline 2>&1 | sed 's/^/    /' >&2 || true
        echo "  Use a Cargo.lock whose packages are all downloaded (the main checkout's)." >&2
        exit 1
    fi
    echo "semver-check-offline: baseline $root, release type {{release_type}}"
    CARGO_NET_OFFLINE=true bash scripts/semver-checks-guarded.sh run semver-check-offline \
        "{{release_type}}" --baseline-root "$root"

# PATCH-011's red-proof for the "default features" half of the semver guard: on a
# throwaway crate whose `write` feature is not a default feature, an API moved
# behind `write` must fail the guard's `--default-features` run (and not the
# `--all-features` one), the honest crate must pass, and the guard without the
# flag must let the move through. Offline; needs cargo-semver-checks installed,
# so it is a local gate, not a CI job (the semver check itself is not one).
# See scripts/semver-guard-red-proof.sh.
semver-guard-red-proof:
    ./scripts/semver-guard-red-proof.sh

# Close the #[allow] escape hatch on the LIBRARY (SPEC-006).
#
# `just lint-red-proof` pins the crate-root #![deny(...)] policy; it cannot see
# an #[allow] BENEATH that root, and one such attribute on a pub fn shipped two
# panics past seven green gates. `-F` is `--forbid`: a forbidden lint cannot be
# re-allowed in source, and attempting it is compiler error E0453 — so this
# fires on the escape hatch itself, whether or not the code beneath it panics.
# No text matching, which is the point (attribute text lives inside src/lib.rs's
# own module docs).
#
# Scope is `--lib` deliberately: it excludes #[cfg(test)] modules (not compiled
# without cfg(test)) and src/bin/irr.rs (a different target), so the sanctioned
# exceptions need no per-site special-casing. `--all-targets` here exits 101 on
# the honest tree, because the test module legitimately allows.
lint-no-allow:
    cargo clippy --lib --quiet -- \
        -F clippy::unwrap_used -F clippy::expect_used -F clippy::indexing_slicing \
        -F clippy::panic -F clippy::arithmetic_side_effects

# lint-ci — clippy AS CI SEES IT. `cargo clippy` on PATH is Homebrew's 0.1.97;
#   CI uses dtolnay/rust-toolchain@stable, which FLOATS and is 0.1.98 today.
#   Every lint clippy adds is a new CI failure under `-D warnings`, and a green
#   local `just lint` says nothing about it. That gap ran CI red for FOUR
#   shipped specs (PATCH-001) while every verify cycle reported "ten gates
#   green" — locally.
#   ⚠ THE PATH= PREFIX IS LOAD-BEARING and is the FOURTH instance of the
#   `+toolchain` trap family (guidance/toolchain-brief.md). `~/.cargo/bin/cargo
#   +stable clippy` ALONE reports clippy 0.1.97: the outer command resolves via
#   the shim but `cargo-clippy`/`clippy-driver` are then found on PATH, where
#   Homebrew's win. With the prefix it reports 0.1.98. Measured 2026-08-22.
#   Run this before every push. It is the only local command that can see what
#   CI will see.
# PATCH-004 also made this print its clippy: the pin makes the answer predictable,
# it does not make it stated.
# Clippy AS CI SEES IT — pinned to ~/.cargo/bin/cargo +stable, and prints it.
lint-ci:
    @printf 'lint-ci: using %s (pinned: ~/.cargo/bin/cargo +stable)\n' \
        "$(PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +stable clippy --version 2>&1)"
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +stable clippy \
        --all-targets --all-features -- -D warnings

# lint-fuzz — clippy over the FUZZ graph, which the library's clippy never sees
# (SPEC-011, DEC-027).
#
# ⚠ Not redundant with `just lint`/`just lint-ci`, and the difference is not
# cosmetic: DEC-011 keeps `fuzz/` a SEPARATE cargo graph so the library's
# `[dependencies]` stays empty, and clippy — exactly like cargo-deny (`just
# deny` vs `just deny-fuzz`) — evaluates ONE manifest's graph per invocation.
# `cargo clippy` at the repo root (`just lint`/`lint-ci`, the `clippy` CI job)
# compiles not one fuzz target, so the fuzz crate sat outside every `-D warnings`
# gate until this recipe. `--manifest-path fuzz/Cargo.toml` is the whole fix,
# the same one-flag move `deny-fuzz` made for licensing. Scope is clippy's
# DEFAULT lints under `-D warnings`, NOT the library's five panic-free lints —
# fuzz is dev-only glue (DEC-027). Two invocations, both required.
#
# PINNED to `~/.cargo/bin/cargo +stable` with the load-bearing PATH prefix, like
# `just lint-ci` and for the same reason (PATCH-004, the FOURTH `+toolchain`
# trap): CI's `@stable` clippy floats and local Homebrew clippy diverges, which
# cost this repo 17 red runs. This is the local command that sees what CI's
# `rust / clippy — fuzz graph` job sees, and it prints which clippy answered. No
# nightly — `fuzz/` is a plain cargo crate for clippy (only the `cargo fuzz`
# smoke jobs need nightly).
lint-fuzz:
    @printf 'lint-fuzz: using %s (pinned: ~/.cargo/bin/cargo +stable)\n' \
        "$(PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +stable clippy --version 2>&1)"
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +stable clippy \
        --manifest-path fuzz/Cargo.toml --all-targets -- -D warnings

# lint-fuzz-red-proof — proves `just lint-fuzz` actually bites (SPEC-011;
# `oracle-must-be-shown-red` covers gates, SPEC-003/FU-14). Copies the fuzz
# graph to a temp dir, runs the UNMUTATED copy as a negative control (must
# pass), then injects ONE default-clippy violation (`unnecessary_cast`) into a
# COPIED fuzz target and asserts the gate catches it — matched by clippy's
# help-URL fragment, not the bare name — and that `-D warnings` is what gives
# the gate its teeth (the fuzz crate carries no `#![deny]`). Working tree
# untouched. DEC-009 mechanism, one injected fault rather than five. See
# scripts/lint-fuzz-red-proof.sh's header.
lint-fuzz-red-proof:
    ./scripts/lint-fuzz-red-proof.sh

# Run the IFD fuzz target (SPEC-003, AGENTS.md §12 bar 2).
#
# ⚠ The `PATH=` prefix is load-bearing and is NOT redundant with the
# `~/.cargo/bin/cargo` below. `cargo fuzz` shells out to a bare `"cargo"
# "build"`, and that INNER call resolves to Homebrew's stable cargo, which
# rejects `-Zsanitizer=address` ("error: 1 nightly option were parsed").
# Invoking the shim as the OUTER command does not fix the inner one. See
# guidance/toolchain-brief.md, "The SECOND `+toolchain` trap" — measured
# 2026-08-18 and re-confirmed 2026-08-20.
#
# Two corpus dirs on purpose: `fuzz/seeds/ifd` is the committed hand-built
# tier-A seed set (`just fuzz-seeds` regenerates it), `fuzz/corpus/ifd` is
# where libFuzzer writes what it finds and is gitignored, so a run leaves
# `git status` clean.
fuzz seconds="60":
    mkdir -p fuzz/corpus/ifd
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run ifd \
        fuzz/corpus/ifd fuzz/seeds/ifd -- -max_total_time={{seconds}}

# Run the PLANE fuzz target (SPEC-012, AGENTS.md §12 bar 2) — the sensor-plane
# unpacker's new input surface over attacker-controlled `bits`, `width`,
# `height` and strip bounds. Same `+toolchain` trap as `just fuzz` above;
# same two-corpus-dirs reasoning (`fuzz/seeds/plane` committed, `fuzz/corpus/plane`
# gitignored).
fuzz-plane seconds="60":
    mkdir -p fuzz/corpus/plane
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run plane \
        fuzz/corpus/plane fuzz/seeds/plane -- -max_total_time={{seconds}}

# Run the DEVELOP fuzz target (SPEC-014, AGENTS.md §12 bar 2) — levels
# normalization and the ActiveArea -> DefaultCrop -> Orientation geometry's
# new input surface over attacker-controlled crop origin, crop size,
# ActiveArea and orientation. Same `+toolchain` trap and two-corpus-dirs
# reasoning as `just fuzz`/`just fuzz-plane` above.
fuzz-develop seconds="60":
    mkdir -p fuzz/corpus/develop
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run develop \
        fuzz/corpus/develop fuzz/seeds/develop -- -max_total_time={{seconds}}

# Run the DEMOSAIC fuzz target (SPEC-032; recipe PATCH-006): parse, unpack,
# demosaic, the colour develop whole and by row band, the mono mixer and the
# developed mix. Same `+toolchain` trap and two-corpus-dirs reasoning as `just
# fuzz`/`just fuzz-plane` above; the `mkdir -p` matters because
# `fuzz/corpus/demosaic` is gitignored and absent on a fresh checkout.
fuzz-demosaic seconds="60":
    mkdir -p fuzz/corpus/demosaic
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run demosaic \
        fuzz/corpus/demosaic fuzz/seeds/demosaic -- -max_total_time={{seconds}}

# Run the WARP_OPCODE fuzz target (SPEC-018, AGENTS.md §12 bar 2) — the
# OpcodeList byte-stream parser's own new input surface (real OpcodeList3
# bytes are attacker-influenced exactly like every other IFD tag payload).
# Same `+toolchain` trap and two-corpus-dirs reasoning as `just fuzz`/
# `just fuzz-plane`/`just fuzz-develop` above.
fuzz-warp seconds="60":
    mkdir -p fuzz/corpus/warp_opcode
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run warp_opcode \
        fuzz/corpus/warp_opcode fuzz/seeds/warp_opcode -- -max_total_time={{seconds}}

# Run the OPCODE fuzz target (SPEC-017, AGENTS.md §12 bar 2) — OpcodeList1's
# own new input surface (FixBadPixelsConstant bytes are attacker-influenced
# exactly like every other IFD tag payload; shares parse_opcode_list with
# `warp_opcode` above but ships its own recipe + seed corpus per this spec's
# handoff). Same `+toolchain` trap and two-corpus-dirs reasoning as `just
# fuzz`/`just fuzz-plane`/`just fuzz-develop`/`just fuzz-warp` above.
fuzz-opcode seconds="60":
    mkdir -p fuzz/corpus/opcode
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run opcode \
        fuzz/corpus/opcode fuzz/seeds/opcode -- -max_total_time={{seconds}}

# Run the LJPEG fuzz target (SPEC-038, AGENTS.md §12 bar 2) — the SOF-3
# lossless-JPEG decoder behind DNG Compression 7. Same `+toolchain` trap and
# two-corpus-dirs reasoning as `just fuzz`/`just fuzz-plane` above. The
# `mkdir -p` is load-bearing (SPEC-071): `fuzz/corpus/ljpeg` is gitignored, so
# a fresh checkout has none, and the bare command in fuzz_targets/ljpeg.rs's
# header failed there (found by the SPEC-070 build).
fuzz-ljpeg seconds="60":
    mkdir -p fuzz/corpus/ljpeg
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run ljpeg \
        fuzz/corpus/ljpeg fuzz/seeds/ljpeg -- -max_total_time={{seconds}}

# Run the DNG writer fuzz target (SPEC-061 §8, AGENTS.md §12 bar 2): decoded
# planes of at most 64x64 with every WriteOptions field, checking that nothing
# panics, that written_len and write_into agree, and that every Ok output
# reads back. Same `+toolchain` trap and corpus/seed split as the others; the
# seeds are tests/support/dng_write_fuzz.rs cases written by `just fuzz-seeds`.
fuzz-dng-write seconds="60":
    mkdir -p fuzz/corpus/dng_write
    PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run dng_write \
        fuzz/corpus/dng_write fuzz/seeds/dng_write -- -max_total_time={{seconds}}

# Regenerate the committed fuzz seed corpus from tests/support/tiff.rs (`ifd`
# target), examples/fuzz-seeds.rs's own plane/develop fixtures,
# tests/opcode.rs's fuzz_seed_corpus() (`warp_opcode` target), and
# tests/support/opcode.rs's fix_bad_pixels_fuzz_seed_corpus() (`opcode`
# target) and tests/support/dng_write_fuzz.rs's cases (`dng_write` target,
# SPEC-061), so a fixture added to any hostile-input lane lands in its fuzz
# lane too.
fuzz-seeds:
    cargo run --quiet --all-features --example fuzz-seeds

# Regenerate the committed sRGB OETF encode tables (src/tone_table.rs) from the
# sRGB OETF (IEC 61966-2-1), SPEC-019. Mirrors `fuzz-seeds`: an example + a
# recipe regenerate committed data from its source of truth. `powf` runs HERE
# only; the library is table-driven and calls no transcendental on the encode
# path (AC4). Each array is `#[rustfmt::skip]`, so the generator's 16-per-line
# layout is the format of record and `cargo fmt --check` leaves it alone.
# `git diff --exit-code` is the AC7 "reproduces with no diff" proof, on the
# maintainer's machine; cross-platform byte-identity is pinned by the committed
# const data + the anchor test, NOT by re-running powf in CI (powf can differ in
# the last bit — the analytic oracle's ±1 tolerance in tests/tone_oracle.rs
# absorbs that).
gen-tone-table:
    cargo run --quiet --all-features --example gen-tone-table
    git diff --exit-code -- src/tone_table.rs

# Time the mono develop at each Orientation, warp-free and post-warp, on the
# held L1021223 (SPEC-067, DEC-062 §3). Release build: a debug timing means
# nothing. A measurement, not a gate; prints a SKIP line when the file is
# absent.
orient-timing:
    cargo run --release --all-features --example orient-timing

# Time the sensor-plane unpack of the held L1021223: unpack_into on one thread,
# and 8 SPEC-068 units on 8 scoped threads (SPEC-069, DEC-064 §3). Release
# build: a debug timing means nothing. A measurement, not a gate; prints a SKIP
# line when the file is absent.
unpack-timing:
    cargo run --release --all-features --example unpack-timing

# Time and OS peak memory for each colour, warp, mixer, develop and unpack
# entry on the six held bodies, each in its own child under /usr/bin/time, best
# of 5 after 1 warm-up, threaded forms at 8 (SPEC-107, DEC-091). Release build:
# a debug timing means nothing. Gates only on output digests (against
# reports/perf/stage-041-baseline.toml, the warm-up and the threaded partner);
# time and memory never fail. Prints a SKIP line per absent body. Local only:
# the -PB bodies never reach CI. About 12 minutes at the defaults.
perf-bench *ARGS:
    cargo run --release --all-features --example perf-bench -- {{ARGS}}

# Time the single-threaded Compression 7 (lossless-JPEG) decode, unpack_into,
# on the held K-3 III Mono, M Typ 246 and Pixel 4a (SPEC-070, DEC-065 §4).
# Release build: a debug timing means nothing. A measurement, not a gate;
# prints a SKIP line per absent file.
ljpeg-timing:
    cargo run --release --all-features --example ljpeg-timing

# The MSRV gate (rust-version = "1.90" in Cargo.toml).
#
# ⚠ The `~/.cargo/bin/` prefix is load-bearing — this is the THIRD instance of
# the `+toolchain` trap and the reason this recipe exists at all. A bare
# `cargo +1.90.0 check` fails with `error: no such command: +1.90.0`, because
# `cargo` on PATH is Homebrew's real cargo, which does not understand
# `+toolchain` syntax at all. Only the rustup shim does. See
# guidance/toolchain-brief.md, "The THIRD `+toolchain` trap".
#
# Until SPEC-003's punch-list round this was the ONE gate of the ten with no
# recipe, so it was the one that handed you the raw failing command — measured
# twice, by two different agents, each losing a loop to it.
#
# A pin, not a floor: `rust-version` is only meaningful if something compiles
# against EXACTLY that toolchain. Do not swap this for `+stable`, and do not
# bump the pin without compiling against an actually-older toolchain first
# (SPEC-001 acceptance criterion 2).
#
# MSRV — compile the whole target set against exactly 1.90.0.
msrv:
    ~/.cargo/bin/cargo +1.90.0 check --all-targets --all-features
