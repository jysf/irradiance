//! `SPEC-124` — the pure parts of `examples/filter-presets.rs`, the local
//! viewer that renders the five filter presets for by-eye judging: an integer
//! box downscale, a contact sheet, an 8-bit greyscale PNG writer and the guard
//! that keeps the viewer's output out of the repository.
//!
//! Shared by the example and `tests/preset_sheet.rs` via `#[path]`, as
//! `tests/support/corpus.rs` is. Test and example support only: never
//! compiled into the library, and no dependency (the PNG uses stored deflate
//! blocks, so it needs no compressor).

// Each of the two crates that include this file uses a different subset.
#![allow(dead_code)]

use std::path::{Component, Path, PathBuf};

/// The smallest integer factor `f ≥ 1` with `⌈w/f⌉ ≤ max_side` and
/// `⌈h/f⌉ ≤ max_side`. `max_side` of 0 is treated as 1.
pub fn factor_for(w: usize, h: usize, max_side: usize) -> usize {
    let side = max_side.max(1);
    let longest = w.max(h).max(1);
    longest.div_ceil(side)
}

/// Box-downscale a `w × h` plane by `factor`: output pixel `(x, y)` is the
/// mean of the source block `[x·f, min((x+1)·f, w)) × [y·f, min((y+1)·f, h))`,
/// rounded half up. Returns the plane and its `⌈w/f⌉ × ⌈h/f⌉` size. A
/// `factor` of 0 is treated as 1.
pub fn downscale(src: &[u16], w: usize, h: usize, factor: usize) -> (Vec<u16>, usize, usize) {
    let f = factor.max(1);
    let (ow, oh) = (w.div_ceil(f), h.div_ceil(f));
    let mut out = Vec::with_capacity(ow * oh);
    for oy in 0..oh {
        let (y0, y1) = (oy * f, ((oy + 1) * f).min(h));
        for ox in 0..ow {
            let (x0, x1) = (ox * f, ((ox + 1) * f).min(w));
            let mut sum = 0u64;
            for y in y0..y1 {
                for &v in &src[y * w + x0..y * w + x1] {
                    sum += u64::from(v);
                }
            }
            let count = ((y1 - y0) * (x1 - x0)) as u64;
            out.push(((2 * sum + count) / (2 * count)) as u16);
        }
    }
    (out, ow, oh)
}

/// Lay `tiles` (8-bit planes with their width and height) out row-major in
/// `columns` columns, each cell as large as the largest tile, tiles at their
/// cell's top-left, `gutter` pixels between cells and around the sheet, every
/// uncovered pixel `background`. Returns the sheet and its size.
pub fn sheet(
    tiles: &[(&[u8], usize, usize)],
    columns: usize,
    gutter: usize,
    background: u8,
) -> (Vec<u8>, usize, usize) {
    let columns = columns.max(1);
    let rows = tiles.len().div_ceil(columns);
    let cw = tiles.iter().map(|t| t.1).max().unwrap_or(0);
    let ch = tiles.iter().map(|t| t.2).max().unwrap_or(0);
    let sw = columns * cw + (columns + 1) * gutter;
    let sh = rows * ch + (rows + 1) * gutter;
    let mut out = vec![background; sw * sh];
    for (i, (pixels, w, h)) in tiles.iter().enumerate() {
        let (col, row) = (i % columns, i / columns);
        let (x0, y0) = (gutter + col * (cw + gutter), gutter + row * (ch + gutter));
        for y in 0..*h {
            out[(y0 + y) * sw + x0..][..*w].copy_from_slice(&pixels[y * w..][..*w]);
        }
    }
    (out, sw, sh)
}

/// CRC-32 (ISO-HDLC, as PNG uses), bitwise.
fn crc32(parts: &[&[u8]]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for part in parts {
        for &b in *part {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = if c & 1 != 0 {
                    0xedb8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
        }
    }
    !c
}

/// Adler-32, as zlib uses.
fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &v in data {
        a = (a + u32::from(v)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(&[kind, data]).to_be_bytes());
}

/// An 8-bit greyscale PNG (colour type 0, no interlace) of a `w × h` plane:
/// each row filter 0, the image data one zlib stream of stored (uncompressed)
/// deflate blocks of at most 65535 bytes.
pub fn png_grey8(pixels: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut raw = Vec::with_capacity(h * (w + 1));
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&pixels[y * w..][..w]);
    }
    let mut z = vec![0x78, 0x01];
    let mut blocks = raw.chunks(65535).peekable();
    if blocks.peek().is_none() {
        z.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
    }
    while let Some(block) = blocks.next() {
        z.push(u8::from(blocks.peek().is_none()));
        let len = block.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(block);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 0, 0, 0, 0]);
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// Whether `out` may hold the viewer's images: `false` if it is `repo` or
/// inside it, compared component by component on the paths as given (the
/// caller canonicalises both). Keeps rendered images, of any file, out of
/// the working tree and so out of git.
pub fn out_dir_allowed(repo: &Path, out: &Path) -> bool {
    fn normal(p: &Path) -> Vec<Component<'_>> {
        p.components()
            .filter(|c| !matches!(c, Component::CurDir))
            .collect()
    }
    let (r, o) = (normal(repo), normal(out));
    !(o.len() >= r.len() && o[..r.len()] == r[..])
}

/// The directory the viewer's guard protects, given `CARGO_MANIFEST_DIR`
/// (`SPEC-124` ship, verify note V-2). A Claude Code worktree sits at
/// `<checkout>/.claude/worktrees/<name>`, inside the main checkout, so
/// guarding the worktree alone would let `--out` write into the checkout
/// above it. When `manifest` has a `.claude` component directly followed by
/// `worktrees`, the root is the path before the last such `.claude`; anything
/// else is its own root. Purely lexical; the caller canonicalises.
pub fn guarded_root(manifest: &Path) -> PathBuf {
    let parts: Vec<Component<'_>> = manifest.components().collect();
    let names: Vec<Option<&std::ffi::OsStr>> = parts
        .iter()
        .map(|c| match c {
            Component::Normal(n) => Some(*n),
            _ => None,
        })
        .collect();
    let cut = (0..names.len().saturating_sub(1)).rev().find(|&i| {
        names[i] == Some(std::ffi::OsStr::new(".claude"))
            && names[i + 1] == Some(std::ffi::OsStr::new("worktrees"))
    });
    match cut {
        Some(i) => parts[..i].iter().collect(),
        None => manifest.to_path_buf(),
    }
}
