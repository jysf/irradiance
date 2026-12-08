#!/usr/bin/env python3
"""Recreate the local pin file, irradiance-local-pins.toml (PATCH-008).

The Photography Blog `-PB` corpus files (the Leica M11, Q3 and SL3) have no
stated licence. Nothing read from them or derived from them is committed: not
their manifest entries (sha256, size, dnglab checksum, preview pins) and not the
tier-B pins the tests compare their outputs with. Those values live in one local
file beside the corpus, which tests/support/corpus.rs reads when it is present;
every test that names a -PB file skips it, by name, when the file is absent.

This script writes that file. It holds no value itself: it reads them from the
repository's own public history, at the last commit that still carried them in
the tree (REV below, the frame of STAGE-044), so the recreated pins are exactly
the pins each spec registered, never re-measured. A pin that the history does
not hold in the expected shape is an error, never a guess.

Usage (from the repository root):

    IRRADIANCE_CORPUS_DIR=~/path/to/images python3 scripts/local-pins.py
    python3 scripts/local-pins.py --out /some/where/irradiance-local-pins.toml

It writes $IRRADIANCE_CORPUS_DIR/irradiance-local-pins.toml by default, or
--out. It refuses a destination inside the work tree unless git ignores it, and
refuses to replace an existing file without --force. Then run `just test` with
the same IRRADIANCE_CORPUS_DIR (or IRRADIANCE_LOCAL_PINS pointing at --out): the
tier-B tests check every recreated pin against the files themselves.

Python standard library only (tomllib, 3.11 or later, checks the output parses).
"""

import argparse
import os
import re
import subprocess
import sys
import tomllib

# The last commit whose tree held the -PB values (the STAGE-044 frame merge).
REV = "80bc39f"

M11 = "LEICA-M11-PB/leica_m11_01.dng"
Q3 = "LEICA-Q3-PB/leica_q3_01.dng"
SL3 = "LEICA-SL3-PB/leica_sl3_01.dng"
LOCAL_ONLY = [M11, Q3, SL3]
CONST_OF = {M11: "M11", Q3: "Q3", SL3: "SL3"}

FILE_NAME = "irradiance-local-pins.toml"


def die(msg):
    print(f"local-pins: {msg}", file=sys.stderr)
    sys.exit(1)


def show(rev, path):
    try:
        return subprocess.run(
            ["git", "show", f"{rev}:{path}"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout
    except subprocess.CalledProcessError as e:
        die(f"git show {rev}:{path} failed: {e.stderr.strip()}")


# ── the manifest entries: copied verbatim ────────────────────────────────────


def manifest_blocks(text):
    """Each -PB [[file]] block, verbatim, up to the next top-level item."""
    lines = text.split("\n")
    blocks = {}
    i = 0
    while i < len(lines):
        if lines[i].startswith("[[file]]"):
            j = i + 1
            while j < len(lines) and not (
                lines[j].startswith("[[file]]")
                or lines[j].startswith("[[available]]")
                or lines[j].startswith("# ─")
            ):
                j += 1
            block = lines[i:j]
            m = re.search(r'^path\s*=\s*"([^"]+)"', "\n".join(block), re.M)
            if m and m.group(1) in LOCAL_ONLY:
                while block and block[-1].strip() == "":
                    block.pop()
                blocks[m.group(1)] = "\n".join(block)
            i = j
        else:
            i += 1
    missing = [p for p in LOCAL_ONLY if p not in blocks]
    if missing:
        die(f"manifest at {REV}: no [[file]] entry for {missing}")
    return blocks


# ── the Rust pins: a field reader for the struct literals ────────────────────


def struct_block(text, array, path_const):
    """The `Name { path: CONST, ... }` literal for path_const in `array`."""
    start = text.find(f"const {array}:")
    if start < 0:
        die(f"no const {array}")
    m = re.compile(r"path:\s*" + re.escape(path_const) + r",").search(text, start)
    if not m:
        die(f"{array}: no entry for {path_const}")
    # Back to the opening brace, forward to its match.
    open_at = text.rfind("{", start, m.start())
    depth = 0
    for k in range(open_at, len(text)):
        if text[k] == "{":
            depth += 1
        elif text[k] == "}":
            depth -= 1
            if depth == 0:
                return text[open_at + 1 : k]
    die(f"{array}: unbalanced braces at {path_const}")


def fields(body):
    """`name: expr,` pairs, the expressions split at top-level commas."""
    out = {}
    k = 0
    while k < len(body):
        m = re.compile(r"\s*(\w+):\s*").match(body, k)
        if not m:
            break
        k = m.end()
        depth = 0
        e = k
        while e < len(body):
            c = body[e]
            if c in "[(":
                depth += 1
            elif c in "])":
                depth -= 1
            elif c == "," and depth == 0:
                break
            e += 1
        out[m.group(1)] = body[k:e].strip()
        k = e + 1
    return out


HEX = re.compile(r"^0x[0-9a-f_]+$")
INT = re.compile(r"^[0-9_]+$")
FLOAT = re.compile(r"^-?[0-9]+\.[0-9]+(e-?[0-9]+)?$")


def hex_lit(s, what):
    s = s.strip()
    if not HEX.match(s):
        die(f"{what}: not a hex literal: {s!r}")
    return '"' + s + '"'


def int_lit(s, what):
    s = s.strip()
    if not INT.match(s):
        die(f"{what}: not an integer literal: {s!r}")
    return str(int(s.replace("_", "")))


def items(s, what):
    s = s.strip()
    if not (s.startswith("[") or s.startswith("(")):
        die(f"{what}: not a list: {s!r}")
    inner = s[1:-1]
    out, depth, cur = [], 0, ""
    for c in inner:
        if c in "[(":
            depth += 1
        elif c in "])":
            depth -= 1
        if c == "," and depth == 0:
            if cur.strip():
                out.append(cur.strip())
            cur = ""
        else:
            cur += c
    if cur.strip():
        out.append(cur.strip())
    return out


def float_lit(s, what):
    s = s.strip()
    if not FLOAT.match(s):
        die(f"{what}: not a float literal: {s!r}")
    return s


def sets_lit(s, what):
    rows = items(s, what)
    if len(rows) != 3:
        die(f"{what}: {len(rows)} sets, not 3")
    out = []
    for r in rows:
        vals = [float_lit(v, what) for v in items(r, what)]
        if len(vals) != 4:
            die(f"{what}: a set of {len(vals)}, not 4")
        out.append("[" + ", ".join(vals) + "]")
    return "[\n    " + ",\n    ".join(out) + ",\n]"


def leica_colour(text):
    pins = {}
    # PINS: the M11's row.
    f = fields(struct_block(text, "PINS", "M11"))
    w, h = items(f["developed"], "PINS developed")
    pins[(M11, "colour")] = {
        "developed": f"[{int_lit(w, 'w')}, {int_lit(h, 'h')}]",
        "develop_color": hex_lit(f["develop_color"], "develop_color"),
        "srgb_linear": hex_lit(f["srgb_linear"], "srgb_linear"),
        "mono_mix_plane": hex_lit(f["mono_mix_plane"], "mono_mix_plane"),
        "developed_mix": hex_lit(f["developed_mix"], "developed_mix"),
    }
    for path in (Q3, SL3):
        c = CONST_OF[path]
        f = fields(struct_block(text, "OPCODE_PINS", c))
        if f["no_bad_photosite"] not in ("true", "false"):
            die(f"OPCODE_PINS {c}: no_bad_photosite {f['no_bad_photosite']!r}")
        pins[(path, "opcode")] = {
            "bayer_phase": int_lit(f["bayer_phase"], "bayer_phase"),
            "sets": sets_lit(f["sets"], f"OPCODE_PINS {c} sets"),
            "srgb_linear": hex_lit(f["srgb_linear"], "srgb_linear"),
            "srgb_linear_f32": hex_lit(f["srgb_linear_f32"], "srgb_linear_f32"),
            "mono_mix_plane": hex_lit(f["mono_mix_plane"], "mono_mix_plane"),
            "spec098": "["
            + ", ".join(hex_lit(v, "spec098") for v in items(f["spec098"], "spec098"))
            + "]",
            "mono_develop": hex_lit(f["mono_develop"], "mono_develop"),
            "no_bad_photosite": f["no_bad_photosite"],
        }
        f = fields(struct_block(text, "DEVELOPED_PINS", c))
        mix = [hex_lit(v, "mix") for v in items(f["mix"], "mix")]
        if len(mix) != 5:
            die(f"DEVELOPED_PINS {c}: {len(mix)} mix digests, not 5")
        pins[(path, "developed")] = {
            "colour": hex_lit(f["colour"], "colour"),
            "colour_f32": hex_lit(f["colour_f32"], "colour_f32"),
            "mix": "[" + ", ".join(mix) + "]",
        }
    # The developed mix's scratch literals (SPEC-112 verify).
    fn = text.find("fn verify_the_developed_mix_scratch_literals_on_the_held_leicas")
    if fn < 0:
        die("no verify_the_developed_mix_scratch_literals_on_the_held_leicas")
    for path in (Q3, SL3, M11):
        c = CONST_OF[path]
        m = re.compile(
            r"\(" + c + r",\s*\[([0-9_]+)(?:usize)?,\s*([0-9_]+)(?:usize)?\]\)"
        ).search(text, fn)
        if not m:
            die(f"scratch literals: no row for {c}")
        pins[(path, "mix_scratch")] = {
            "warped": int_lit(m.group(1), "warped"),
            "flat": int_lit(m.group(2), "flat"),
        }
    # The SL3's bad columns (SPEC-098 AC8).
    a = text.find("fn ac8_the_sl3_bad_columns_are_fixed")
    b = text.find("\n}\n", a)
    if a < 0 or b < 0:
        die("no ac8_the_sl3_bad_columns_are_fixed")
    body = text[a:b]

    def one(pattern, what):
        m = re.search(pattern, body, re.S)
        if not m:
            die(f"ac8: {what} not found")
        return m

    bad = one(r"bad\.len\(\),\s*([0-9_]+),", "bad.len()")
    cols = one(r"\(([0-9_]+)\.\.=([0-9_]+)\)\.contains\(&x\)", "bad columns")
    fix = one(r"\(fixable, bad\.len\(\) - fixable\),\s*\(([0-9_]+),\s*([0-9_]+)\)", "fixable")
    changed = one(r"changed\.len\(\),\s*([0-9_]+),", "changed.len()")
    ccols = one(r"\(([0-9_]+)\.\.=([0-9_]+)\)\.contains\(x\)", "changed columns")
    last = one(r"size\.width - 1,\s*([0-9_]+),", "crop's last column")
    pins[(SL3, "bad_columns")] = {
        "photosites": int_lit(bad.group(1), "photosites"),
        "columns": f"[{int_lit(cols.group(1), 'c0')}, {int_lit(cols.group(2), 'c1')}]",
        "fixable": int_lit(fix.group(1), "fixable"),
        "unfixable": int_lit(fix.group(2), "unfixable"),
        "changed": int_lit(changed.group(1), "changed"),
        "changed_columns": f"[{int_lit(ccols.group(1), 'c0')}, {int_lit(ccols.group(2), 'c1')}]",
        "crop_last_column": int_lit(last.group(1), "crop_last_column"),
    }
    return pins


def develop_scratch(text):
    pins = {}
    for path in (Q3, SL3):
        m = re.compile(
            r'\(\s*"' + re.escape(path) + r'",\s*([0-9_]+),\s*([0-9_]+),\s*([0-9_]+),?\s*\)'
        ).search(text)
        if not m:
            die(f"develop_scratch.rs: no row for {path}")
        pins[(path, "mono_scratch")] = {
            "default_options": int_lit(m.group(1), "default_options"),
            "warp_alpha_zero": int_lit(m.group(2), "warp_alpha_zero"),
            "before_spec120": int_lit(m.group(3), "before_spec120"),
        }
    return pins


HEADER = """\
# irradiance-local-pins.toml — LOCAL ONLY. NEVER COMMIT, COPY OR PUBLISH THIS FILE.
#
# Every value here was read from, or derived from, a Photography Blog (-PB)
# corpus file with no stated licence (PATCH-008). The committed tree names those
# files and nothing else; tests/support/corpus.rs merges this file's [[file]]
# entries into the manifest and the tier-B tests read their pins from the
# [pins."<corpus path>".<section>] tables. Without this file every such test
# skips the -PB files by name.
#
# Recreated by scripts/local-pins.py from git history at {rev}. 64-bit digests
# are hex strings (TOML integers stop at i64::MAX).

schema = 1
"""

SOURCE = {
    "colour": "tests/leica_colour.rs PINS",
    "opcode": "tests/leica_colour.rs OPCODE_PINS",
    "developed": "tests/leica_colour.rs DEVELOPED_PINS",
    "mix_scratch": "tests/leica_colour.rs verify_the_developed_mix_scratch_literals_on_the_held_leicas",
    "bad_columns": "tests/leica_colour.rs ac8_the_sl3_bad_columns_are_fixed",
    "mono_scratch": "tests/develop_scratch.rs (SPEC-120's warped rows)",
}


def render(rev, blocks, pins):
    out = [HEADER.format(rev=rev)]
    for path in LOCAL_ONLY:
        out.append(blocks[path])
        out.append("")
    for (path, section), kv in pins.items():
        out.append(f"# {SOURCE[section]}")
        out.append(f'[pins."{path}".{section}]')
        for k, v in kv.items():
            out.append(f"{k} = {v}")
        out.append("")
    return "\n".join(out)


def inside_work_tree_and_tracked_or_unignored(path):
    top = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True
    ).stdout.strip()
    if not top:
        return False
    real = os.path.realpath(path)
    if not real.startswith(os.path.realpath(top) + os.sep):
        return False
    ignored = subprocess.run(["git", "check-ignore", "-q", real]).returncode == 0
    return not ignored


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--out", help="where to write (default: the corpus root)")
    ap.add_argument("--rev", default=REV, help=f"the history commit to read (default {REV})")
    ap.add_argument("--force", action="store_true", help="replace an existing file")
    args = ap.parse_args()

    out = args.out
    if not out:
        corpus = os.environ.get("IRRADIANCE_CORPUS_DIR", "").strip()
        if not corpus:
            die("set IRRADIANCE_CORPUS_DIR (the file goes in the corpus root) or pass --out")
        out = os.path.join(os.path.expanduser(corpus), FILE_NAME)
    if inside_work_tree_and_tracked_or_unignored(out):
        die(f"{out} is inside the work tree and not ignored by git: refusing")
    if os.path.exists(out) and not args.force:
        die(f"{out} exists; pass --force to replace it")

    blocks = manifest_blocks(show(args.rev, "tests/corpus/manifest.toml"))
    pins = leica_colour(show(args.rev, "tests/leica_colour.rs"))
    pins.update(develop_scratch(show(args.rev, "tests/develop_scratch.rs")))
    text = render(args.rev, blocks, pins)

    doc = tomllib.loads(text)
    if [f["path"] for f in doc["file"]] != LOCAL_ONLY:
        die("the rendered file's [[file]] entries are not the three -PB files")
    count = sum(len(v) for v in doc["pins"].values())

    with open(out, "w") as fh:
        fh.write(text)
    print(f"local-pins: wrote {out}: {len(doc['file'])} manifest entries, {count} pin tables (from {args.rev})")


if __name__ == "__main__":
    main()
