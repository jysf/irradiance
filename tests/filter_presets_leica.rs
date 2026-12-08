//! `SPEC-124` — the five filter presets (`SPEC-123`, `DEC-103`) judged on the
//! two CC0 colour Leica files, the M10 (`LEICA-M10/f5381888.dng`) and the Q2
//! (`LEICA-Q2/L1000750.DNG`).
//!
//! **Tier B** (`DEC-003`): the files are read in place under
//! `$IRRADIANCE_CORPUS_DIR` and each is skipped by name when absent, so CI
//! skips every check here. `just test` runs them where the corpus is set.
//!
//! **Licence rule (STAGE-043).** Only the CC0 M10 and Q2 are read. No
//! Photography Blog (`-PB`) file is read, listed or needed, and nothing here
//! is derived from one; `ac0_only_cc0_files_are_read` fails if a file whose
//! manifest licence is not `CC0-1.0` is added to [`FILES`].
//!
//! **No digest.** Nothing here freezes current output. Every assertion is a
//! relationship the frozen weights imply, checked on real pixels:
//!
//! - AC1: every mixer entry and the developed mix take every preset, and the
//!   developed mix is the mono develop of the preset's mixed plane (the
//!   `ActiveArea`, green's consumer warp where the file has one, the
//!   `DefaultCrop`, the Orientation), at every sample.
//! - AC2: each preset's mixed plane is its own weights applied to the colour
//!   develop's unclamped linear sRGB (`srgb_linear_plane_f32_into`), within
//!   one code, wherever the pixel is below the highlight fade. The weights
//!   are this file's own literal copy of `DEC-103`'s table.
//! - AC3: a neutral pixel keeps its tone under every preset (the weights sum
//!   to one), within the bound that sum implies.
//! - AC4: on regions the colour develop itself classifies (blue sky, warm
//!   red, foliage green), the five looks order as `DEC-103` item 5 promises,
//!   at every pixel within one code and strictly on the region's mean. Each
//!   class's ordering is implied by its definition and the weights, so it can
//!   only fail if the look is not its weights; the region floors keep the
//!   claim from being vacuous.
//! - AC5: the red-proof, in process, on the M10.
//!
//! Each check is a function returning `Result`, so AC5 can feed it a
//! perturbed belief or plane and see it fail.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::needless_range_loop
)]

#[path = "support/corpus.rs"]
mod corpus;

use corpus::{CorpusRoot, Manifest};
use irradiance::color::{
    mono_mix_plane_into, mono_mix_plane_rows_into, mono_mix_row, srgb_linear_plane_f32_into,
    FilterPreset,
};
use irradiance::develop::{develop_with_into, output_dimensions_with, DevelopOptions};
use irradiance::ifd::{Container, Rational, Sensor};
use irradiance::opcode::sensor_geometry_warp;
use irradiance::plane::unpack_into;
use irradiance::warp::apply_warp_into;
use std::sync::OnceLock;

const M10: &str = "LEICA-M10/f5381888.dng";
const Q2: &str = "LEICA-Q2/L1000750.DNG";

/// The only files this spec reads: both CC0 (`tests/corpus/manifest.toml`).
const FILES: [&str; 2] = [M10, Q2];

/// `DEC-103` item 3, this file's own literal copy (name, numerators, common
/// denominator), in `FilterPreset::ALL`'s order. AC2 computes each look from
/// these, never from `FilterPreset::weights()`, so a moved weight goes red on
/// real pixels too.
const TABLE: [(&str, [i32; 3], i32); 5] = [
    ("Yellow", [21260, 71520, 361], 93141),
    ("Green", [0, 14304, 361], 14665),
    ("Orange", [1063, 1788, 0], 2851),
    ("Red", [5315, 1788, 0], 7103),
    ("Ortho", [0, 894, 361], 1255),
];

/// BT.709 luminance on linear sRGB, the reference look the presets are
/// compared with (not a preset).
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

/// Plane indices: the five presets in `ALL`'s order, then luminance.
const YELLOW: usize = 0;
const GREEN: usize = 1;
const ORANGE: usize = 2;
const RED: usize = 3;
const ORTHO: usize = 4;
const LUMA_AT: usize = 5;
const LOOKS: usize = 6;

/// AC2's region: a pixel whose largest linear-sRGB channel is at most this is
/// below the highlight fade on both files (measured at design: no pixel up to
/// 0.875 differs by more than one code; the fade only acts on the camera
/// triple above 57343/65535).
const BELOW_FADE: f64 = 0.75;

/// AC2's tolerance: the row's 2^-24 quantisation, the f32 plane's rounding
/// and the mixer's final half code, together under one code (design bound
/// about 0.52).
const ONE_CODE: f64 = 1.0;

/// AC2's floor: at least this fraction of the plane is in its region, so the
/// check covers most of the image (measured at design: M10 and Q2 both above
/// 0.9; see the spec).
const BELOW_FADE_FLOOR: f64 = 0.5;

/// AC3 and AC4's regions use only pixels with every channel in
/// `(0, BELOW_FADE]` and a channel mean of at least this (out of the deepest
/// shadows, where the ratios are noise).
const MEAN_FLOOR: f64 = 0.02;

/// AC3's neutral class: largest channel at most this times the smallest.
const NEUTRAL_RATIO: f64 = 1.04;

/// AC3's bound: `|(w_P − w_Q)·s| ≤ ‖w_P − w_Q‖₁ · max|s_i − m| ≤ 2 · 0.04·m`,
/// so `0.08·m` in codes, plus two codes of rounding.
const NEUTRAL_SPREAD: f64 = 0.08;

/// AC3 and AC4's floor: each class holds at least this many pixels on each
/// file (measured at design: the smallest is the Q2's neutral class, 130,216).
const CLASS_FLOOR: usize = 100_000;

/// AC4's per-pixel slack, in codes: each side of a comparison is within one
/// code of its exact value (AC2).
const SLACK: i32 = 1;

// ─────────────────────────────────────────────────────────────────────────────
// Loading and measuring (once per file per test binary)
// ─────────────────────────────────────────────────────────────────────────────

/// The file's bytes, or `None` (skip, by name) when it is absent.
fn load(path: &str) -> Option<Vec<u8>> {
    let manifest = Manifest::load().expect("manifest parses");
    let root = CorpusRoot::resolve();
    let entry = manifest
        .get(path)
        .unwrap_or_else(|| panic!("{path} is not a [[file]] manifest entry"));
    let file = entry.require(&root)?;
    Some(std::fs::read(&file).unwrap_or_else(|e| panic!("{path}: read failed: {e}")))
}

/// Parse and unpack the whole mosaic.
fn unpack(path: &str, bytes: &[u8]) -> (Sensor, Vec<u16>) {
    let container = Container::parse(bytes).unwrap_or_else(|e| panic!("{path}: parse: {e}"));
    let sensor = container
        .sensor()
        .unwrap_or_else(|e| panic!("{path}: sensor: {e}"));
    let mut src = vec![0u16; sensor.width as usize * sensor.height as usize];
    unpack_into(&sensor, container.byte_order(), bytes, &mut src)
        .unwrap_or_else(|e| panic!("{path}: unpack_into: {e}"));
    (sensor, src)
}

/// One file's sensor-geometry planes: the unclamped linear sRGB (`s`, three
/// `f32` per pixel, 1.0 is white) and the six mixed planes (the five presets
/// in `ALL`'s order, then luminance).
struct Measured {
    path: &'static str,
    sensor: Sensor,
    src: Vec<u16>,
    s: Vec<f32>,
    mono: Vec<Vec<u16>>,
}

impl Measured {
    fn planes(&self) -> [&[u16]; LOOKS] {
        std::array::from_fn(|k| self.mono[k].as_slice())
    }
}

/// The weight sets in plane order: `ALL`, then luminance. Asserts that `ALL`
/// is the five presets in `TABLE`'s order, so plane `k` is `TABLE[k]`.
fn weight_sets() -> [[Rational; 3]; LOOKS] {
    let all = FilterPreset::ALL;
    assert_eq!(all.len(), 5, "FilterPreset::ALL has five presets");
    for (p, (name, _, _)) in all.iter().zip(TABLE) {
        assert_eq!(p.name(), name, "ALL's order is TABLE's");
    }
    std::array::from_fn(|k| if k < 5 { all[k].weights() } else { LUMA })
}

/// The test's own belief about each look's weights, as `f64`: `TABLE` and
/// BT.709.
fn belief() -> [[f64; 3]; LOOKS] {
    std::array::from_fn(|k| {
        if k < 5 {
            let (_, n, d) = TABLE[k];
            n.map(|v| f64::from(v) / f64::from(d))
        } else {
            [0.2126, 0.7152, 0.0722]
        }
    })
}

fn measure(path: &'static str) -> Option<Measured> {
    let bytes = load(path)?;
    let (sensor, src) = unpack(path, &bytes);
    let n = sensor.width as usize * sensor.height as usize;
    let mut s = vec![0f32; n * 3];
    srgb_linear_plane_f32_into(&sensor, &src, &mut s)
        .unwrap_or_else(|e| panic!("{path}: srgb_linear_plane_f32_into: {e}"));
    let mono = weight_sets()
        .iter()
        .map(|w| {
            let mut m = vec![0u16; n];
            mono_mix_plane_into(&sensor, &src, w, &mut m)
                .unwrap_or_else(|e| panic!("{path}: mono_mix_plane_into: {e}"));
            m
        })
        .collect();
    Some(Measured {
        path,
        sensor,
        src,
        s,
        mono,
    })
}

/// Each file measured once per test binary; `None` when the file is absent.
fn measured(path: &'static str) -> Option<&'static Measured> {
    static CELLS: [OnceLock<Option<Measured>>; 2] = [OnceLock::new(), OnceLock::new()];
    let at = FILES.iter().position(|&p| p == path).expect("a FILES path");
    CELLS[at].get_or_init(|| measure(path)).as_ref()
}

fn rgb(s: &[f32], i: usize) -> [f64; 3] {
    [
        f64::from(s[3 * i]),
        f64::from(s[3 * i + 1]),
        f64::from(s[3 * i + 2]),
    ]
}

// ─────────────────────────────────────────────────────────────────────────────
// The checks (each returns Err with a reason, so AC5 can show it red)
// ─────────────────────────────────────────────────────────────────────────────

/// AC1's composition: the mono develop of a mixed plane, by hand. The
/// `ActiveArea` (the whole plane if none), green's consumer warp over it
/// where the file has a `WarpRectilinear` (`SPEC-100`, `DEC-088`), then the
/// `DefaultCrop` and the Orientation from the TIFF table.
fn composed(sensor: &Sensor, mixed: &[u16]) -> Vec<u16> {
    let width = sensor.width as usize;
    let (top, left, bottom, right) = match sensor.active_area {
        Some(a) => (
            a.top as usize,
            a.left as usize,
            a.bottom as usize,
            a.right as usize,
        ),
        None => (0, 0, sensor.height as usize, width),
    };
    let (aw, ah) = (right - left, bottom - top);
    let mut area = vec![0u16; aw * ah];
    for y in 0..ah {
        area[y * aw..(y + 1) * aw].copy_from_slice(&mixed[(y + top) * width + left..][..aw]);
    }
    let mut warped = area.clone();
    if let Some(sg) = sensor_geometry_warp(sensor).expect("the warp parses") {
        apply_warp_into(sg.consumer(), aw as u32, ah as u32, &area, &mut warped)
            .expect("apply_warp_into");
    }
    let (ox0, oy0, cw, ch) = match (sensor.default_crop_origin, sensor.default_crop_size) {
        (Some(o), Some(s)) => (o.x, o.y, s.width, s.height),
        _ => (0, 0, aw as u32, ah as u32),
    };
    let o = sensor.orientation.unwrap_or(1);
    let (ow, oh) = if o >= 5 { (ch, cw) } else { (cw, ch) };
    let mut out = vec![0u16; (ow * oh) as usize];
    for oy in 0..oh {
        for ox in 0..ow {
            let (cx, cy) = match o {
                1 => (ox, oy),
                2 => (cw - 1 - ox, oy),
                3 => (cw - 1 - ox, ch - 1 - oy),
                4 => (ox, ch - 1 - oy),
                5 => (oy, ox),
                6 => (oy, ch - 1 - ox),
                7 => (cw - 1 - oy, ch - 1 - ox),
                8 => (cw - 1 - oy, ox),
                other => panic!("orientation {other}"),
            };
            out[(oy * ow + ox) as usize] = warped[(oy0 + cy) as usize * aw + (ox0 + cx) as usize];
        }
    }
    out
}

/// AC1: `got` (a developed mix) equals `want` (its composition) at every
/// sample.
fn check_composition(got: &[u16], want: &[u16]) -> Result<(), String> {
    if got.len() != want.len() {
        return Err(format!("size {} != {}", got.len(), want.len()));
    }
    let differ = got.iter().zip(want).filter(|(a, b)| a != b).count();
    if differ == 0 {
        Ok(())
    } else {
        Err(format!("{differ} samples differ from the composition"))
    }
}

/// AC2: wherever the largest channel of `s` is at most [`BELOW_FADE`], each
/// plane is within [`ONE_CODE`] of `clamp(round(65535·w·s))` with `w` from
/// `belief`; and the region covers at least [`BELOW_FADE_FLOOR`] of the plane.
/// Returns the region's size.
fn check_weights(
    s: &[f32],
    planes: &[&[u16]; LOOKS],
    belief: &[[f64; 3]; LOOKS],
) -> Result<usize, String> {
    let n = planes[0].len();
    let mut region = 0usize;
    let mut off = [0usize; LOOKS];
    let mut worst = [0f64; LOOKS];
    for i in 0..n {
        let c = rgb(s, i);
        if c[0].max(c[1]).max(c[2]) > BELOW_FADE {
            continue;
        }
        region += 1;
        for k in 0..LOOKS {
            let w = belief[k];
            let want = (65535.0 * (w[0] * c[0] + w[1] * c[1] + w[2] * c[2]))
                .round()
                .clamp(0.0, 65535.0);
            let d = (f64::from(planes[k][i]) - want).abs();
            if d > ONE_CODE {
                off[k] += 1;
            }
            worst[k] = worst[k].max(d);
        }
    }
    if off.iter().any(|&v| v > 0) {
        return Err(format!(
            "pixels more than one code from the weights, per look (Yellow, Green, Orange, \
             Red, Ortho, luminance): {off:?}, worst {worst:?}"
        ));
    }
    let fraction = region as f64 / n as f64;
    if fraction < BELOW_FADE_FLOOR {
        return Err(format!(
            "region below the fade is {fraction:.3} of the plane"
        ));
    }
    Ok(region)
}

/// The colour develop's own classes, on pixels with every channel in
/// `(0, BELOW_FADE]` and a mean of at least [`MEAN_FLOOR`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    /// Blue above green by a tenth, green above red: a blue sky.
    Sky,
    /// Red at least one and a half times green, green at least blue.
    Warm,
    /// Green a fifth above both red and blue: foliage.
    Foliage,
    /// Largest channel within [`NEUTRAL_RATIO`] of the smallest.
    Neutral,
}

fn classify(c: [f64; 3]) -> Option<Class> {
    let [r, g, b] = c;
    let (lo, hi) = (r.min(g).min(b), r.max(g).max(b));
    if !(lo > 0.0 && hi <= BELOW_FADE) || (r + g + b) / 3.0 < MEAN_FLOOR {
        return None;
    }
    if b >= 1.1 * g && g > r {
        Some(Class::Sky)
    } else if r >= 1.5 * g && g >= b {
        Some(Class::Warm)
    } else if g >= 1.2 * r && g >= 1.2 * b {
        Some(Class::Foliage)
    } else if hi <= NEUTRAL_RATIO * lo {
        Some(Class::Neutral)
    } else {
        None
    }
}

/// `a ≤ b` within [`SLACK`].
fn le(a: u16, b: u16) -> bool {
    i32::from(a) <= i32::from(b) + SLACK
}

/// The orderings each class implies (`DEC-103` item 5, exact for the linear
/// values; the derivation is in the spec's AC4). Planes in [`LOOKS`] order.
fn ordered(class: Class, v: [u16; LOOKS]) -> bool {
    match class {
        // Red < Orange < Yellow < luminance < Ortho.
        Class::Sky => {
            le(v[RED], v[ORANGE])
                && le(v[ORANGE], v[YELLOW])
                && le(v[YELLOW], v[LUMA_AT])
                && le(v[LUMA_AT], v[ORTHO])
        }
        // Red > Orange > Yellow; Green and Ortho below luminance.
        Class::Warm => {
            le(v[ORANGE], v[RED])
                && le(v[YELLOW], v[ORANGE])
                && le(v[GREEN], v[LUMA_AT])
                && le(v[ORTHO], v[LUMA_AT])
        }
        // Green > luminance > Red.
        Class::Foliage => le(v[LUMA_AT], v[GREEN]) && le(v[RED], v[LUMA_AT]),
        Class::Neutral => true,
    }
}

/// The strict orderings of a class's means, as `(lower, higher)` plane pairs.
fn mean_order(class: Class) -> &'static [(usize, usize)] {
    match class {
        Class::Sky => &[
            (RED, ORANGE),
            (ORANGE, YELLOW),
            (YELLOW, LUMA_AT),
            (LUMA_AT, ORTHO),
        ],
        Class::Warm => &[
            (YELLOW, ORANGE),
            (ORANGE, RED),
            (GREEN, LUMA_AT),
            (ORTHO, LUMA_AT),
        ],
        Class::Foliage => &[(RED, LUMA_AT), (LUMA_AT, GREEN)],
        Class::Neutral => &[],
    }
}

/// One class's tally.
#[derive(Debug, Default, Clone)]
struct Tally {
    count: usize,
    sums: [f64; LOOKS],
    disordered: usize,
    spread_over: usize,
}

impl Tally {
    fn means(&self) -> [f64; LOOKS] {
        self.sums.map(|v| v / self.count.max(1) as f64)
    }
}

const CLASSES: [Class; 4] = [Class::Sky, Class::Warm, Class::Foliage, Class::Neutral];

/// Classify every pixel and tally each class: its size, its sums, the pixels
/// out of order (AC4) and the neutral pixels over the spread bound (AC3).
fn tally(s: &[f32], planes: &[&[u16]; LOOKS]) -> [Tally; 4] {
    let mut t: [Tally; 4] = Default::default();
    for i in 0..planes[0].len() {
        let c = rgb(s, i);
        let Some(class) = classify(c) else {
            continue;
        };
        let at = CLASSES.iter().position(|&k| k == class).unwrap();
        let v: [u16; LOOKS] = std::array::from_fn(|k| planes[k][i]);
        let e = &mut t[at];
        e.count += 1;
        for k in 0..LOOKS {
            e.sums[k] += f64::from(v[k]);
        }
        if !ordered(class, v) {
            e.disordered += 1;
        }
        if class == Class::Neutral {
            let five = &v[..5];
            let spread = f64::from(*five.iter().max().unwrap() - *five.iter().min().unwrap());
            let mean = (c[0] + c[1] + c[2]) / 3.0;
            if spread > NEUTRAL_SPREAD * 65535.0 * mean + 2.0 {
                e.spread_over += 1;
            }
        }
    }
    t
}

/// AC3: the neutral class holds at least [`CLASS_FLOOR`] pixels and none has
/// a spread across the five presets over the bound.
fn check_neutrals(t: &[Tally; 4]) -> Result<(), String> {
    let n = &t[3];
    if n.count < CLASS_FLOOR {
        return Err(format!("neutral class has {} pixels", n.count));
    }
    if n.spread_over > 0 {
        return Err(format!(
            "{} neutral pixels spread across the presets beyond 0.08 of their tone",
            n.spread_over
        ));
    }
    Ok(())
}

/// AC4: each of sky, warm and foliage holds at least [`CLASS_FLOOR`] pixels,
/// none out of order beyond [`SLACK`], and its means in strict order.
fn check_regions(t: &[Tally; 4]) -> Result<(), String> {
    for (class, e) in CLASSES.iter().zip(t).take(3) {
        if e.count < CLASS_FLOOR {
            return Err(format!("{class:?} has {} pixels", e.count));
        }
        if e.disordered > 0 {
            return Err(format!("{class:?}: {} pixels out of order", e.disordered));
        }
        let m = e.means();
        for &(lo, hi) in mean_order(*class) {
            if m[lo] >= m[hi] {
                return Err(format!(
                    "{class:?}: mean of look {lo} ({:.1}) not below look {hi} ({:.1})",
                    m[lo], m[hi]
                ));
            }
        }
    }
    Ok(())
}

// ─────────────────────────────────────────────────────────────────────────────
// The tests
// ─────────────────────────────────────────────────────────────────────────────

/// AC0: every file read here is CC0 in the manifest, and none is a `-PB` file.
#[test]
fn ac0_only_cc0_files_are_read() {
    let manifest = Manifest::load().expect("manifest parses");
    for path in FILES {
        assert!(!path.contains("-PB"), "{path}: a Photography Blog file");
        let entry = manifest.get(path).expect("a manifest entry");
        assert_eq!(entry.licence, "CC0-1.0", "{path}: licence");
    }
}

/// AC1: on each file, every preset is taken by `mono_mix_row`,
/// `mono_mix_plane_into`, `mono_mix_plane_rows_into` (a 64-row band, equal to
/// the whole plane's rows bit for bit) and `develop_with_into` with
/// `mono_mix`, whose output is the composition of the mixed plane at every
/// sample.
#[test]
fn ac1_every_entry_takes_every_preset_on_the_cc0_leicas() {
    let mut ran = 0;
    for path in FILES {
        let Some(m) = measured(path) else {
            continue;
        };
        let (sensor, src) = (&m.sensor, &m.src);
        let width = sensor.width as usize;
        for (k, preset) in FilterPreset::ALL.iter().enumerate() {
            let w = preset.weights();
            let name = preset.name();
            mono_mix_row(sensor, &w).unwrap_or_else(|e| panic!("{path} {name}: row: {e}"));
            let (a, b) = (1000u32, 1064u32);
            let mut band = vec![0u16; (b - a) as usize * width];
            mono_mix_plane_rows_into(sensor, src, &w, a..b, &mut band)
                .unwrap_or_else(|e| panic!("{path} {name}: rows: {e}"));
            assert!(
                band[..] == m.mono[k][a as usize * width..b as usize * width],
                "{path} {name}: the band differs from the plane"
            );
            let mut options = DevelopOptions::default();
            options.mono_mix = Some(w);
            let (dw, dh) = output_dimensions_with(sensor, &options)
                .unwrap_or_else(|e| panic!("{path} {name}: {e}"));
            let mut developed = vec![0u16; dw as usize * dh as usize];
            develop_with_into(sensor, src, &mut developed, &options)
                .unwrap_or_else(|e| panic!("{path} {name}: develop_with_into: {e}"));
            check_composition(&developed, &composed(sensor, &m.mono[k]))
                .unwrap_or_else(|e| panic!("{path} {name}: {e}"));
        }
        ran += 1;
    }
    eprintln!("ac1: {ran}/{} CC0 file(s) present", FILES.len());
}

/// AC2: each look is its weights on the colour develop's linear sRGB.
#[test]
fn ac2_each_look_is_its_weights_on_the_colour_develop() {
    for path in FILES {
        let Some(m) = measured(path) else {
            continue;
        };
        let region = check_weights(&m.s, &m.planes(), &belief())
            .unwrap_or_else(|e| panic!("{}: {e}", m.path));
        eprintln!(
            "ac2 {path}: {region} pixels below the fade ({:.3})",
            region as f64 / m.mono[0].len() as f64
        );
    }
}

/// AC3: neutrals keep their tone under every preset.
#[test]
fn ac3_neutrals_keep_their_tone_under_every_preset() {
    for path in FILES {
        let Some(m) = measured(path) else {
            continue;
        };
        check_neutrals(&tally(&m.s, &m.planes())).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}

/// AC4: the looks order on the measured regions. Prints each class's size and
/// means (the judging record's CC0 figures).
#[test]
fn ac4_the_looks_order_on_measured_regions() {
    for path in FILES {
        let Some(m) = measured(path) else {
            continue;
        };
        let t = tally(&m.s, &m.planes());
        let n = m.mono[0].len() as f64;
        for (class, e) in CLASSES.iter().zip(&t) {
            let means = e.means().map(|v| v.round());
            eprintln!(
                "ac4 {path} {class:?}: {} pixels ({:.2}%), means (Yellow, Green, Orange, Red, \
                 Ortho, luminance) {means:?}",
                e.count,
                100.0 * e.count as f64 / n
            );
        }
        check_regions(&t).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}

/// AC5 (`oracle-must-be-shown-red`): on the M10, the honest data passes every
/// check (the control), and each perturbation fails the check it targets.
#[test]
fn ac5_red_proof_each_check_fails_on_a_perturbation() {
    let Some(m) = measured(M10) else {
        return;
    };
    let honest = m.planes();
    let t = tally(&m.s, &honest);

    // The control.
    check_weights(&m.s, &honest, &belief()).expect("control: weights");
    check_neutrals(&t).expect("control: neutrals");
    check_regions(&t).expect("control: regions");

    // (a) Red's red numerator moved by one in the belief: AC2 fails.
    let mut moved = belief();
    moved[RED][0] = 5316.0 / 7103.0;
    moved[RED][1] = 1787.0 / 7103.0;
    assert!(
        check_weights(&m.s, &honest, &moved).is_err(),
        "(a) moved weight"
    );

    // (b) Orange's and Red's planes exchanged: AC2 and AC4 fail.
    let mut swapped = honest;
    swapped.swap(ORANGE, RED);
    assert!(check_weights(&m.s, &swapped, &belief()).is_err(), "(b) AC2");
    assert!(check_regions(&tally(&m.s, &swapped)).is_err(), "(b) AC4");

    // (c) Green replaced by luminance: foliage's strict mean order fails.
    let mut flat = honest;
    flat[GREEN] = honest[LUMA_AT];
    assert!(check_regions(&tally(&m.s, &flat)).is_err(), "(c) AC4");

    // (d) Yellow's plane brightened by a tenth: the neutral spread fails.
    let bright: Vec<u16> = honest[YELLOW]
        .iter()
        .map(|&v| (f64::from(v) * 1.1).round().min(65535.0) as u16)
        .collect();
    let mut lifted = honest;
    lifted[YELLOW] = &bright;
    assert!(check_neutrals(&tally(&m.s, &lifted)).is_err(), "(d) AC3");

    // (e) A class definition that selects nothing trips the floor.
    let mut empty = t.clone();
    empty[2].count = CLASS_FLOOR - 1;
    assert!(check_regions(&empty).is_err(), "(e) floor");

    // (f) The composition of Red's plane is not Orange's developed mix.
    let sensor = &m.sensor;
    let mut options = DevelopOptions::default();
    options.mono_mix = Some(FilterPreset::Orange.weights());
    let (dw, dh) = output_dimensions_with(sensor, &options).unwrap();
    let mut developed = vec![0u16; dw as usize * dh as usize];
    develop_with_into(sensor, &m.src, &mut developed, &options).unwrap();
    check_composition(&developed, &composed(sensor, honest[ORANGE])).expect("control: AC1");
    assert!(
        check_composition(&developed, &composed(sensor, honest[RED])).is_err(),
        "(f) AC1"
    );
}
