//! `SPEC-124` AC6 — the local viewer's pure parts
//! (`tests/support/preset_sheet.rs`, shared with
//! `examples/filter-presets.rs`): the box downscale, the contact sheet, the
//! 8-bit greyscale PNG writer and the out-of-repository guard.
//!
//! Tier A: synthetic planes only. No corpus file is read.
//!
//! The PNG oracle (`decode`) is written here and shares no code with the
//! writer: it checks the signature, every chunk's CRC-32, `IHDR`, the zlib
//! header, every stored block's `LEN`/`NLEN`, the Adler-32 and each row's
//! filter byte, and returns the pixels. `ac6_red_proof` shows it fails on a
//! corrupted file.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

#[path = "support/preset_sheet.rs"]
mod preset_sheet;

use preset_sheet::{downscale, factor_for, guarded_root, out_dir_allowed, png_grey8, sheet};
use std::path::{Path, PathBuf};

/// CRC-32 from a 256-entry table (the writer's is bitwise).
fn crc(data: &[u8]) -> u32 {
    let table: Vec<u32> = (0..256u32)
        .map(|n| {
            (0..8).fold(n, |c, _| {
                if c & 1 == 1 {
                    0xedb8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                }
            })
        })
        .collect();
    !data.iter().fold(0xffff_ffff, |c, &b| {
        table[((c ^ u32::from(b)) & 0xff) as usize] ^ (c >> 8)
    })
}

/// Decode an 8-bit greyscale, non-interlaced PNG whose image data is stored
/// deflate blocks with filter 0 on every row; `Err` names the first problem.
fn decode(png: &[u8]) -> Result<(Vec<u8>, usize, usize), String> {
    let sig = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    if png.len() < 8 || png[..8] != sig {
        return Err("signature".into());
    }
    let mut at = 8;
    let mut chunks = Vec::new();
    while at < png.len() {
        if at + 12 > png.len() {
            return Err("truncated chunk".into());
        }
        let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        if at + 12 + len > png.len() {
            return Err("chunk length".into());
        }
        let kind = &png[at + 4..at + 8];
        let data = &png[at + 8..at + 8 + len];
        let want = u32::from_be_bytes(png[at + 8 + len..at + 12 + len].try_into().unwrap());
        if crc(&png[at + 4..at + 8 + len]) != want {
            return Err(format!("CRC of {}", String::from_utf8_lossy(kind)));
        }
        chunks.push((kind.to_vec(), data.to_vec()));
        at += 12 + len;
    }
    let kinds: Vec<&[u8]> = chunks.iter().map(|c| c.0.as_slice()).collect();
    if kinds != [b"IHDR".as_slice(), b"IDAT", b"IEND"] {
        return Err(format!("chunk order {kinds:?}"));
    }
    let ihdr = &chunks[0].1;
    if ihdr.len() != 13 || ihdr[8..] != [8, 0, 0, 0, 0] {
        return Err("IHDR: not 8-bit grey, deflate, filter 0, no interlace".into());
    }
    let w = u32::from_be_bytes(ihdr[0..4].try_into().unwrap()) as usize;
    let h = u32::from_be_bytes(ihdr[4..8].try_into().unwrap()) as usize;
    let z = &chunks[1].1;
    if z.len() < 6 || (u16::from(z[0]) << 8 | u16::from(z[1])) % 31 != 0 || z[0] & 0x0f != 8 {
        return Err("zlib header".into());
    }
    let mut raw = Vec::new();
    let mut p = 2;
    loop {
        if p + 5 > z.len() {
            return Err("stored block header".into());
        }
        let last = z[p] & 1 == 1;
        if z[p] >> 1 != 0 {
            return Err("not a stored block".into());
        }
        let len = u16::from_le_bytes([z[p + 1], z[p + 2]]);
        let nlen = u16::from_le_bytes([z[p + 3], z[p + 4]]);
        if len != !nlen {
            return Err("LEN/NLEN".into());
        }
        p += 5;
        let len = usize::from(len);
        if p + len > z.len() {
            return Err("stored block length".into());
        }
        raw.extend_from_slice(&z[p..p + len]);
        p += len;
        if last {
            break;
        }
    }
    if p + 4 != z.len() {
        return Err("bytes after the last block".into());
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw {
        a = (a + u32::from(v)) % 65521;
        b = (b + a) % 65521;
    }
    if (b << 16 | a).to_be_bytes() != z[p..p + 4] {
        return Err("Adler-32".into());
    }
    if raw.len() != h * (w + 1) {
        return Err(format!("{} bytes of rows, want {}", raw.len(), h * (w + 1)));
    }
    let mut pixels = Vec::with_capacity(w * h);
    for row in raw.chunks(w + 1) {
        if row[0] != 0 {
            return Err("a row filter other than 0".into());
        }
        pixels.extend_from_slice(&row[1..]);
    }
    Ok((pixels, w, h))
}

/// A deterministic 8-bit plane.
fn ramp(w: usize, h: usize) -> Vec<u8> {
    (0..w * h)
        .map(|i| ((i * 37 + i / w * 11) % 256) as u8)
        .collect()
}

/// AC6 (a): the PNG writer round-trips through the test's own decoder, for a
/// tiny plane, a one-pixel plane and a plane whose rows need more than one
/// stored block (more than 65535 bytes).
#[test]
fn ac6_png_round_trips() {
    for (w, h) in [(3, 2), (1, 1), (301, 250)] {
        let pixels = ramp(w, h);
        let png = png_grey8(&pixels, w, h);
        let (got, gw, gh) = decode(&png).unwrap_or_else(|e| panic!("{w}x{h}: {e}"));
        assert_eq!((gw, gh), (w, h), "{w}x{h}: size");
        assert_eq!(got, pixels, "{w}x{h}: pixels");
    }
}

/// AC6 (b): the factor and the box downscale, exact on a hand-computed
/// fixture with partial edge blocks, rounding half up.
#[test]
fn ac6_downscale_is_the_block_mean() {
    assert_eq!(factor_for(5984, 3992, 1200), 5);
    assert_eq!(factor_for(1200, 800, 1200), 1);
    assert_eq!(factor_for(1201, 10, 1200), 2);
    assert_eq!(factor_for(10, 2401, 1200), 3);
    assert_eq!(factor_for(7, 7, 0), 7);

    // 5 × 3, factor 2: blocks 2×2, 1×2 on the right, 2×1 and 1×1 at the bottom.
    let src: Vec<u16> = vec![
        0, 1, 10, 20, 7, //
        2, 4, 30, 41, 8, //
        100, 200, 1000, 3, 65535,
    ];
    let (got, w, h) = downscale(&src, 5, 3, 2);
    assert_eq!((w, h), (3, 2));
    // (0+1+2+4)/4 = 1.75 → 2; (10+20+30+41)/4 = 25.25 → 25; (7+8)/2 = 7.5 → 8;
    // (100+200)/2 = 150; (1000+3)/2 = 501.5 → 502; 65535.
    assert_eq!(got, vec![2, 25, 8, 150, 502, 65535]);
    assert_eq!(downscale(&src, 5, 3, 1).0, src, "factor 1 is the identity");
}

/// AC6 (c): the contact sheet places each tile at its cell's top-left, with
/// gutters around and between cells and the background elsewhere.
#[test]
fn ac6_sheet_lays_out_the_tiles() {
    let a = [1u8, 2, 3, 4]; // 2 × 2
    let b = [5u8, 6, 7]; // 3 × 1
    let c = [8u8]; // 1 × 1
    let (s, w, h) = sheet(&[(&a, 2, 2), (&b, 3, 1), (&c, 1, 1)], 2, 1, 9);
    // Cells 3 × 2, two columns, two rows, gutter 1: 2·3 + 3 = 9 by 2·2 + 3 = 7.
    assert_eq!((w, h), (9, 7));
    #[rustfmt::skip]
    let want: Vec<u8> = vec![
        9, 9, 9, 9, 9, 9, 9, 9, 9,
        9, 1, 2, 9, 9, 5, 6, 7, 9,
        9, 3, 4, 9, 9, 9, 9, 9, 9,
        9, 9, 9, 9, 9, 9, 9, 9, 9,
        9, 8, 9, 9, 9, 9, 9, 9, 9,
        9, 9, 9, 9, 9, 9, 9, 9, 9,
        9, 9, 9, 9, 9, 9, 9, 9, 9,
    ];
    assert_eq!(s, want);
}

/// AC6 (d): the guard refuses the repository and anything inside it, and
/// allows a sibling whose name only starts with the repository's.
#[test]
fn ac6_output_stays_out_of_the_repository() {
    let repo = Path::new("/work/irradiance");
    assert!(!out_dir_allowed(repo, Path::new("/work/irradiance")));
    assert!(!out_dir_allowed(
        repo,
        Path::new("/work/irradiance/target/x")
    ));
    assert!(!out_dir_allowed(repo, Path::new("/work/./irradiance/out")));
    assert!(out_dir_allowed(repo, Path::new("/work/irradiance-out")));
    assert!(out_dir_allowed(
        repo,
        Path::new("/tmp/irradiance-filter-presets")
    ));
    assert!(out_dir_allowed(repo, Path::new("/work")));
}

/// `SPEC-124` ship, verify note V-2: run from a `.claude/worktrees/`
/// worktree, the guard protects the main checkout that holds it, so an
/// `--out` into the checkout (outside the worktree) is refused. The control
/// shows the old guard, the manifest directory alone, allowed that path.
#[test]
fn v2_a_worktree_guards_its_main_checkout() {
    let wt = Path::new("/work/irradiance/.claude/worktrees/spec-x");
    let root = guarded_root(wt);
    assert_eq!(root, PathBuf::from("/work/irradiance"));
    // Control: the manifest directory alone lets the checkout through.
    assert!(out_dir_allowed(wt, Path::new("/work/irradiance/out")));
    // The fix: the checkout, the worktree and anything in either are refused.
    for inside in [
        "/work/irradiance",
        "/work/irradiance/out",
        "/work/irradiance/.claude/worktrees/spec-x/target/y",
        "/work/irradiance/.claude/worktrees/other",
    ] {
        assert!(!out_dir_allowed(&root, Path::new(inside)), "{inside}");
    }
    assert!(out_dir_allowed(&root, Path::new("/work/irradiance-out")));
    assert!(out_dir_allowed(
        &root,
        Path::new("/tmp/irradiance-filter-presets")
    ));
    // A plain checkout is its own root; a `.claude` not followed by
    // `worktrees`, or a trailing one, changes nothing.
    for plain in [
        "/work/irradiance",
        "/work/irradiance/.claude/settings",
        "/work/irradiance/.claude",
    ] {
        assert_eq!(guarded_root(Path::new(plain)), PathBuf::from(plain));
    }
}

/// AC6 (e), `oracle-must-be-shown-red`: the decoder accepts the honest file
/// (control) and rejects a flipped pixel byte (CRC), a flipped `NLEN`, a row
/// filter of 1 with the CRC and Adler-32 recomputed, and a truncated file.
#[test]
fn ac6_red_proof_the_decoder_rejects_a_corrupted_png() {
    let (w, h) = (4, 3);
    let pixels = ramp(w, h);
    let png = png_grey8(&pixels, w, h);
    decode(&png).expect("control");

    // IDAT starts after the signature (8) and IHDR (12 + 13): its data at 41.
    let idat = 8 + 25 + 8;
    let mut flipped = png.clone();
    flipped[idat + 2 + 5 + 3] ^= 1; // a pixel byte of the first row
    assert!(decode(&flipped).unwrap_err().starts_with("CRC"));

    let fix_crc = |b: &mut Vec<u8>| {
        let len = u32::from_be_bytes(b[idat - 8..idat - 4].try_into().unwrap()) as usize;
        let c = crc(&b[idat - 4..idat + len]);
        b[idat + len..idat + len + 4].copy_from_slice(&c.to_be_bytes());
    };
    let mut nlen = png.clone();
    nlen[idat + 2 + 3] ^= 1;
    fix_crc(&mut nlen);
    assert_eq!(decode(&nlen).unwrap_err(), "LEN/NLEN");

    let mut filter = png.clone();
    filter[idat + 2 + 5] = 1;
    let raw_len = h * (w + 1);
    let raw = filter[idat + 7..idat + 7 + raw_len].to_vec();
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw {
        a = (a + u32::from(v)) % 65521;
        b = (b + a) % 65521;
    }
    filter[idat + 7 + raw_len..idat + 11 + raw_len].copy_from_slice(&(b << 16 | a).to_be_bytes());
    fix_crc(&mut filter);
    assert_eq!(decode(&filter).unwrap_err(), "a row filter other than 0");

    assert!(decode(&png[..png.len() - 5]).is_err(), "truncated");
}
