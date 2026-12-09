//! `filter-presets` — render the five filter presets (`SPEC-123`, `DEC-103`)
//! and BT.709 luminance for by-eye judging (`SPEC-124`). A local development
//! viewer, not a product surface and not an `irr` subcommand.
//!
//! ```text
//! cargo run --release --all-features --example filter-presets -- [--out DIR] [--max-side N] FILE...
//! ```
//!
//! Each `FILE` is a DNG path, or a path relative to `$IRRADIANCE_CORPUS_DIR`
//! (for example `LEICA-M10/f5381888.dng`). For each file it writes, under
//! `DIR/<stem>/`, one 8-bit sRGB-encoded greyscale PNG per look
//! (`luminance.png`, `yellow.png`, `green.png`, `orange.png`, `red.png`,
//! `ortho.png`), box-downscaled so the longest side is at most `N` (default
//! 1600), and `sheet.png`, the six in a 3 × 2 grid in that order (luminance,
//! Yellow, Green on the top row; Orange, Red, Ortho below).
//!
//! The develop is `develop_with_into` with `mono_mix` set to each look's
//! weights (the developed mix: crop, orientation and warp applied), then
//! `tone::encode_srgb8_into`.
//!
//! **The output stays out of git.** `DIR` defaults to
//! `$TMPDIR/irradiance-filter-presets`, and the example refuses a `DIR` that
//! is this repository or inside it (from a `.claude/worktrees/` worktree,
//! the main checkout that holds the worktree). Images of a Photography Blog (`-PB`) file
//! are for looking at only: never commit, copy into the repository, digest or
//! test them, and never tune a weight while looking at them (STAGE-043).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

#[path = "../tests/support/preset_sheet.rs"]
mod preset_sheet;

use irradiance::color::FilterPreset;
use irradiance::develop::{develop_with_into, output_dimensions_with, DevelopOptions};
use irradiance::ifd::{Container, Rational};
use irradiance::plane::unpack_into;
use irradiance::tone::encode_srgb8_into;
use preset_sheet::{downscale, factor_for, guarded_root, out_dir_allowed, png_grey8, sheet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const LUMA: [Rational; 3] = [
    Rational {
        num: 2126,
        den: 10000,
    },
    Rational {
        num: 7152,
        den: 10000,
    },
    Rational {
        num: 722,
        den: 10000,
    },
];

fn usage() -> ExitCode {
    eprintln!("usage: filter-presets [--out DIR] [--max-side N] FILE...");
    ExitCode::from(2)
}

fn resolve(arg: &str) -> Option<PathBuf> {
    let p = PathBuf::from(arg);
    if p.is_file() {
        return Some(p);
    }
    let root = std::env::var_os("IRRADIANCE_CORPUS_DIR")?;
    let q = Path::new(&root).join(arg);
    q.is_file().then_some(q)
}

fn render(path: &Path, out: &Path, max_side: usize) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read: {e}"))?;
    let container = Container::parse(&bytes).map_err(|e| format!("parse: {e}"))?;
    let sensor = container.sensor().map_err(|e| format!("sensor: {e}"))?;
    let mut src = vec![0u16; sensor.width as usize * sensor.height as usize];
    unpack_into(&sensor, container.byte_order(), &bytes, &mut src)
        .map_err(|e| format!("unpack: {e}"))?;
    let stem = path
        .file_stem()
        .map_or_else(|| "file".into(), |s| s.to_string_lossy().into_owned());
    let dir = out.join(&stem);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut looks: Vec<(String, [Rational; 3])> = vec![("luminance".into(), LUMA)];
    looks.extend(
        FilterPreset::ALL
            .iter()
            .map(|p| (p.name().to_lowercase(), p.weights())),
    );
    let mut tiles = Vec::new();
    for (name, w) in &looks {
        let mut options = DevelopOptions::default();
        options.mono_mix = Some(*w);
        let (dw, dh) = output_dimensions_with(&sensor, &options).map_err(|e| format!("{e}"))?;
        let (dw, dh) = (dw as usize, dh as usize);
        let mut mono = vec![0u16; dw * dh];
        develop_with_into(&sensor, &src, &mut mono, &options)
            .map_err(|e| format!("{name}: {e}"))?;
        let (small, sw, sh) = downscale(&mono, dw, dh, factor_for(dw, dh, max_side));
        let mut grey = vec![0u8; sw * sh];
        encode_srgb8_into(&small, &mut grey).map_err(|e| format!("{e}"))?;
        let file = dir.join(format!("{name}.png"));
        std::fs::write(&file, png_grey8(&grey, sw, sh))
            .map_err(|e| format!("{}: {e}", file.display()))?;
        tiles.push((grey, sw, sh));
    }
    let refs: Vec<(&[u8], usize, usize)> = tiles.iter().map(|t| (&t.0[..], t.1, t.2)).collect();
    let (s, sw, sh) = sheet(&refs, 3, 16, 128);
    let file = dir.join("sheet.png");
    std::fs::write(&file, png_grey8(&s, sw, sh)).map_err(|e| format!("{}: {e}", file.display()))?;
    println!("{}: {}", path.display(), dir.display());
    Ok(())
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut out = std::env::temp_dir().join("irradiance-filter-presets");
    let mut max_side = 1600usize;
    let mut files = Vec::new();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" => match args.next() {
                Some(v) => out = PathBuf::from(v),
                None => return usage(),
            },
            "--max-side" => match args.next().and_then(|v| v.parse().ok()) {
                Some(v) => max_side = v,
                None => return usage(),
            },
            _ => files.push(a),
        }
    }
    if files.is_empty() {
        return usage();
    }
    // Resolve the output directory WITHOUT creating it: the nearest existing
    // ancestor canonicalised, then the rest, so a refused path leaves nothing.
    let Ok(abs) = std::path::absolute(&out) else {
        eprintln!("cannot resolve {}", out.display());
        return ExitCode::FAILURE;
    };
    let mut base = abs.as_path();
    let mut rest = Vec::new();
    while !base.exists() {
        let (Some(parent), Some(name)) = (base.parent(), base.file_name()) else {
            break;
        };
        rest.push(name.to_owned());
        base = parent;
    }
    // In a `.claude/worktrees/` worktree, guard the main checkout around it too.
    let repo = guarded_root(Path::new(env!("CARGO_MANIFEST_DIR")));
    let (Ok(repo), Ok(mut canon)) = (repo.canonicalize(), base.canonicalize()) else {
        eprintln!("cannot resolve the output directory");
        return ExitCode::FAILURE;
    };
    canon.extend(rest.iter().rev());
    if !out_dir_allowed(&repo, &canon) {
        eprintln!(
            "refusing {}: inside the repository; images stay out of git",
            canon.display()
        );
        return ExitCode::from(2);
    }
    if let Err(e) = std::fs::create_dir_all(&canon) {
        eprintln!("{}: {e}", canon.display());
        return ExitCode::FAILURE;
    }
    let mut failed = false;
    for f in &files {
        let Some(path) = resolve(f) else {
            eprintln!("{f}: not found (nor under $IRRADIANCE_CORPUS_DIR)");
            failed = true;
            continue;
        };
        if let Err(e) = render(&path, &canon, max_side) {
            eprintln!("{}: {e}", path.display());
            failed = true;
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
