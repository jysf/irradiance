#!/usr/bin/env python3
"""pb-guard: no value read from or derived from a -PB corpus file in the tree.

PATCH-008. The Photography Blog `-PB` corpus files (the Leica M11, Q3 and SL3)
have no stated licence. Their values (manifest entries, digests, warp sets,
scratch lengths, counts) live only in the local pin file outside the repository
(tests/support/corpus.rs, scripts/local-pins.py). This gate keeps them out of
the committed code and data. It has two checks:

1. Beside a -PB name (always; CI runs it). A tracked line that names a -PB
   path ("-PB/"), and each of the WINDOW lines after it, may hold no
   pin-shaped literal: a hex literal of 8 or more digits, a bare 32- or
   64-character hex string (an md5 or sha256), a decimal with 8 or more
   significant digits, or an integer of 6 or more digits. This is how such a
   value was written before PATCH-008: a path beside its pins. Its limit: a
   pin reached through an alias (a const named Q3, a struct field `path: Q3`)
   is not beside the name, and only check 2 sees it.

2. Exact (where the local pin file is present, which is the only machine that
   holds the files, and so the only place a new -PB value can be measured).
   No pin-shaped value of the local pin file appears in any tracked file in
   scope, compared with underscores removed and in lower case.

Scope: tracked files under src/, tests/, examples/, benches/, fuzz/ and
scripts/, and the root Cargo.toml and *.just files: code and the data it reads.
Out of scope, by the maintainer's rule (STAGE-044 Open Question 1): prose in
docs/, projects/, guidance/, the CHANGELOG and the README, which may quote a
measurement; and this guard and its red-proof, which name -PB to test it.

Usage: python3 scripts/pb-guard.py [--root DIR] [--pins FILE]
  --root  the work tree to scan (default: this repository); its tracked files
          come from `git ls-files`.
  --pins  the local pin file (default: $IRRADIANCE_LOCAL_PINS, else
          $IRRADIANCE_CORPUS_DIR/irradiance-local-pins.toml); absent, check 2
          is skipped and says so.
Exit 0 clean, 1 on any finding (each named file:line), 2 on a usage error.
"""

import argparse
import os
import re
import subprocess
import sys
import tomllib

WINDOW = 6
SCOPE_DIRS = ("src/", "tests/", "examples/", "benches/", "fuzz/", "scripts/")
SCOPE_ROOT_FILES = re.compile(r"^(Cargo\.toml|[^/]+\.just|justfile)$")
SELF = ("scripts/pb-guard.py", "scripts/pb-guard-red-proof.sh")
PB = "-PB/"
PIN_FILE = "irradiance-local-pins.toml"

# Pin-shaped literals, on text with underscores removed.
HEX_LIT = re.compile(r"0x[0-9a-fA-F]{8,}")
HEX_STR = re.compile(r"(?<![0-9a-fA-F])(?:[0-9a-f]{64}|[0-9a-f]{32})(?![0-9a-fA-F])")
FLOAT = re.compile(r"(?<![0-9.])[0-9]+\.[0-9]+(?:[eE][-+]?[0-9]+)?(?![0-9])")
INT = re.compile(r"(?<![0-9.xXa-fA-F])[0-9]{6,}(?![0-9.])")
# Check 2's other spellings (PATCH-008 verify V-3): a comma between digit
# groups, and any number with a decimal point or an exponent.
GROUPED = re.compile(r"(?<=[0-9]),(?=[0-9]{3}(?![0-9]))")
NUMBER = re.compile(
    r"(?<![0-9a-z.])[0-9]+(?:\.[0-9]*)?(?:e[-+]?[0-9]+)?(?![0-9a-z])|"
    r"(?<![0-9a-z.])\.[0-9]+(?:e[-+]?[0-9]+)?(?![0-9a-z])"
)


def significant(f):
    digits = re.sub(r"[eE].*$", "", f).replace(".", "").lstrip("0")
    return len(digits)


def pin_shaped(line):
    """The pin-shaped literals on one line (underscores removed)."""
    text = line.replace("_", "")
    found = HEX_LIT.findall(text) + HEX_STR.findall(text)
    found += [f for f in FLOAT.findall(text) if significant(f) >= 8]
    found += INT.findall(text)
    return found


def tracked(root):
    out = subprocess.run(
        ["git", "-C", root, "ls-files", "-z"], capture_output=True, check=True
    ).stdout.decode()
    files = [f for f in out.split("\0") if f]
    return [
        f
        for f in files
        if (f.startswith(SCOPE_DIRS) or SCOPE_ROOT_FILES.match(f)) and f not in SELF
    ]


def read(root, f):
    try:
        with open(os.path.join(root, f), encoding="utf-8") as fh:
            return fh.read()
    except (UnicodeDecodeError, FileNotFoundError, IsADirectoryError):
        return None  # binary (fuzz seeds) or a deleted-but-staged path


def beside_a_name(root, files):
    findings = []
    for f in files:
        text = read(root, f)
        if text is None or PB not in text:
            continue
        lines = text.split("\n")
        for i, line in enumerate(lines):
            if PB not in line:
                continue
            for j in range(i, min(i + WINDOW + 1, len(lines))):
                for lit in pin_shaped(lines[j]):
                    findings.append(
                        f"{f}:{j + 1}: {lit} within {WINDOW} lines of a -PB name (line {i + 1})"
                    )
    return sorted(set(findings))


def pin_values(doc):
    """Every pin-shaped value in the parsed pin file, normalised."""
    values = set()

    def walk(v):
        if isinstance(v, dict):
            for x in v.values():
                walk(x)
        elif isinstance(v, list):
            for x in v:
                walk(x)
        elif isinstance(v, bool):
            return
        elif isinstance(v, int):
            if v >= 100000:
                values.add(str(v))
        elif isinstance(v, float):
            r = repr(v)
            if significant(r) >= 8:
                values.add(r)
        elif isinstance(v, str):
            s = v.replace("_", "").lower()
            h = s[2:] if s.startswith("0x") else s
            if re.fullmatch(r"[0-9a-f]{8,64}", h) and re.search(r"[0-9]", h):
                values.add(h)

    for f in doc.get("file", []):
        # The provenance prose (source, notes, licence) is not a value.
        walk({k: v for k, v in f.items() if k not in ("source", "notes", "licence", "path")})
    walk(doc.get("pins", {}))
    return values


def exact(root, files, pins_path):
    with open(pins_path, "rb") as fh:
        doc = tomllib.load(fh)
    values = pin_values(doc)
    findings = []
    for f in files:
        text = read(root, f)
        if text is None:
            continue
        for n, line in enumerate(text.split("\n"), 1):
            base = line.replace("_", "").lower()
            # PATCH-008 verify V-3: a value may be written with thousands
            # separators ("1,234,567"), so each line is also searched with the
            # commas between digit groups removed (the original form is kept
            # too, so a list such as [100,200] is not only read joined).
            for norm in {base, GROUPED.sub("", base)}:
                for v in values:
                    if v in norm and re.search(
                        r"(?<![0-9a-f.])" + re.escape(v) + r"(?![0-9a-f])", norm
                    ):
                        findings.append(f"{f}:{n}: {v} is a value of the local pin file")
                # ... and a float may be written in another form, such as
                # exponent notation ("9.96e-1"): every number with a decimal
                # point or an exponent is parsed and compared by value.
                for tok in NUMBER.findall(norm):
                    try:
                        x = float(tok)
                    except ValueError:
                        continue
                    forms = {repr(x)}
                    if "e" in tok and x.is_integer() and abs(x) < 2**64:
                        forms.add(str(int(x)))  # an integer pin as 1.035e6
                    for r in forms & values:
                        if r != tok:
                            findings.append(
                                f"{f}:{n}: {tok} is a value of the local pin file ({r})"
                            )
    return sorted(set(findings)), len(values)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", default=None)
    ap.add_argument("--pins", default=None)
    args = ap.parse_args()

    root = args.root or subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True
    ).stdout.strip()
    if not root:
        print("pb-guard: not in a git work tree (pass --root)", file=sys.stderr)
        sys.exit(2)
    pins = args.pins
    if pins is None:
        env = os.environ.get("IRRADIANCE_LOCAL_PINS", "").strip()
        corpus = os.environ.get("IRRADIANCE_CORPUS_DIR", "").strip()
        if env:
            pins = env
        elif corpus:
            pins = os.path.join(os.path.expanduser(corpus), PIN_FILE)

    files = tracked(root)
    if not files:
        print(f"pb-guard: no tracked file in scope under {root}: refusing to pass an empty scan",
              file=sys.stderr)
        sys.exit(1)
    findings = beside_a_name(root, files)
    print(f"pb-guard: check 1 (beside a -PB name): {len(files)} tracked files, "
          f"{len(findings)} finding(s)")
    if pins and os.path.isfile(pins):
        found, n = exact(root, files, pins)
        print(f"pb-guard: check 2 (exact): {n} pin values from {pins}, {len(found)} finding(s)")
        findings += found
    else:
        print(f"pb-guard: check 2 (exact) SKIPPED: no local pin file "
              f"({pins or 'set IRRADIANCE_CORPUS_DIR or IRRADIANCE_LOCAL_PINS'})")
    for line in findings:
        print(f"  ✗ {line}")
    if findings:
        print("pb-guard: a value read from or derived from a -PB file is in the tree; "
              "move it to the local pin file (scripts/local-pins.py)", file=sys.stderr)
        sys.exit(1)
    print("✓ pb-guard: clean")


if __name__ == "__main__":
    main()
