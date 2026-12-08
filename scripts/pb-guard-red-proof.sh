#!/usr/bin/env bash
# scripts/pb-guard-red-proof.sh — PATCH-008. oracle-must-be-shown-red for
# scripts/pb-guard.py: on a temp copy of the tracked tree, with a SYNTHETIC pin
# file (no -PB value is needed or written), the guard
#   control  passes on the honest tree, with no pin file and with the synthetic one;
#   1        fails on a -PB path beside a 64-bit hex literal, naming file and line;
#   2        fails on a pin value planted far from any -PB name (only the exact
#            check sees it), written with Rust underscores, naming file and line;
#   2a       fails on a pin integer written with thousands separators (987,654,321)
#            in a comment (PATCH-008 verify V-3);
#   2b       fails on a pin float written in exponent notation (V-3);
#   3        passes when that value is in prose out of scope (docs/);
#   4        fails, refusing to pass, when the scan finds no file in scope.
# Exit 0 when every case behaves, 1 naming the first that does not.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel)"
GUARD="$ROOT/scripts/pb-guard.py"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

fail() { echo "✗ pb-guard red-proof: $*" >&2; exit 1; }

copy="$WORK/tree"
mkdir -p "$copy"
(cd "$ROOT" && git ls-files -z | xargs -0 tar -cf - 2>/dev/null) | tar -xf - -C "$copy"
git -C "$copy" init -q
git -C "$copy" add -A

pins="$WORK/pins.toml"
cat >"$pins" <<'EOF'
schema = 1

[[file]]
path            = "SYNTHETIC-PB/plant.dng"
tier            = "b"
bytes           = 987654321
sha256          = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0"
licence         = "personal-evaluation-only"
source          = "a red-proof plant"

  [file.oracle]
  raw_checksum  = "00112233445566778899aabbccddeeff"

[pins."SYNTHETIC-PB/plant.dng".colour]
digest = "0x5a5a_1234_9876_fedc"
weight = 0.123456789012
EOF

run() {  # $@ = guard args; sets out and rc
    set +e
    out="$(python3 "$GUARD" --root "$copy" "$@" 2>&1)"
    rc=$?
    set -e
}

# Control: the honest tree passes, with no pin file and with the synthetic one.
run --pins "$WORK/absent.toml"
[ "$rc" -eq 0 ] || fail "control (no pin file): the honest tree was refused: $out"
printf '%s\n' "$out" | grep -q "check 2 (exact) SKIPPED" \
    || fail "control: an absent pin file was not reported as a skipped check: $out"
run --pins "$pins"
[ "$rc" -eq 0 ] || fail "control (synthetic pins): the honest tree was refused: $out"
printf '%s\n' "$out" | grep -q "check 2 (exact): 5 pin values" \
    || fail "control: the synthetic pin file's five values were not all read: $out"

# 1. A -PB path beside a digest: check 1, no pin file needed.
target="tests/develop_scratch.rs"
cp "$copy/$target" "$WORK/saved"
printf '\nconst _PLANT: (&str, u64) = (\n    "LEICA-Q3-PB/leica_q3_01.dng",\n    0x0123_4567_89ab_cdef,\n);\n' >>"$copy/$target"
line=$(($(wc -l <"$copy/$target" | tr -d " ") - 1))
run --pins "$WORK/absent.toml"
cp "$WORK/saved" "$copy/$target"
[ "$rc" -ne 0 ] || fail "1: a -PB path beside a 64-bit digest passed"
printf '%s\n' "$out" | grep -q "$target:$line: 0x0123456789abcdef within" \
    || fail "1: refused, but not naming $target:$line and the literal: $out"

# 2. A pin value far from any -PB name, with Rust underscores: check 2 only.
target="src/lib.rs"
cp "$copy/$target" "$WORK/saved"
printf '\n#[cfg(test)]\nconst _PLANT: u64 = 0x5a5a_1234_9876_fedc;\n' >>"$copy/$target"
line=$(wc -l <"$copy/$target" | tr -d " ")
run --pins "$WORK/absent.toml"
[ "$rc" -eq 0 ] || fail "2: check 1 refused a value with no -PB name near it: $out"
run --pins "$pins"
cp "$WORK/saved" "$copy/$target"
[ "$rc" -ne 0 ] || fail "2: a value of the pin file in src/ passed the exact check"
printf '%s\n' "$out" | grep -q "$target:$line: 5a5a12349876fedc is a value of the local pin file" \
    || fail "2: refused, but not naming $target:$line and the value: $out"

# 2a, 2b (PATCH-008 verify V-3). The same values in other spellings: a pin
# integer with thousands separators in a comment, and a pin float in exponent
# notation. Both are far from any -PB name, so only the exact check sees them.
plant_other_spelling() {  # $1 = case, $2 = the line to plant, $3 = the value named
    local case="$1" plant="$2" named="$3"
    target="src/lib.rs"
    cp "$copy/$target" "$WORK/saved"
    printf '\n%s\n' "$plant" >>"$copy/$target"
    line=$(wc -l <"$copy/$target" | tr -d " ")
    run --pins "$pins"
    cp "$WORK/saved" "$copy/$target"
    [ "$rc" -ne 0 ] || fail "$case: a pin value written as '$plant' passed the exact check"
    printf '%s\n' "$out" | grep -qF "$target:$line: $named" \
        || fail "$case: refused, but not naming $target:$line and $named: $out"
}
plant_other_spelling 2a "// The plant is 987,654,321 bytes." "987654321 is a value of the local pin file"
plant_other_spelling 2b "#[cfg(test)] const _PLANT: f64 = 1.23456789012e-1;" \
    "1.23456789012e-1 is a value of the local pin file (0.123456789012)"

# 3. The same value in prose out of scope passes (the maintainer's rule).
mkdir -p "$copy/docs"
printf 'The plant measured 0x5a5a_1234_9876_fedc beside SYNTHETIC-PB/plant.dng.\n' \
    >"$copy/docs/pb-guard-plant.md"
git -C "$copy" add docs/pb-guard-plant.md
run --pins "$pins"
git -C "$copy" rm -q --cached docs/pb-guard-plant.md
rm "$copy/docs/pb-guard-plant.md"
[ "$rc" -eq 0 ] || fail "3: prose out of scope was refused: $out"

# 4. An empty scan refuses rather than passing.
empty="$WORK/empty"
mkdir -p "$empty"
git -C "$empty" init -q
set +e
out="$(python3 "$GUARD" --root "$empty" --pins "$pins" 2>&1)"
rc=$?
set -e
[ "$rc" -ne 0 ] || fail "4: a scan of no file passed"

printf '✓ pb-guard red-proof: control clean (no pin file, synthetic pins) → a -PB path beside a digest REJECTED by file:line → a pin value far from any -PB name REJECTED by the exact check → the same values with thousands separators and in exponent notation REJECTED → the same value in docs/ prose passes → an empty scan refuses.\n'
