//! `SPEC-131`: how good the developed picture is, measured on synthetic
//! pictures whose true values are known.
//!
//! The other tests compare the output with pinned values, or with a second copy
//! of the same formula. A formula that was wrong from the start passes those.
//! Here the true picture is known without the library, so the figures say how
//! far the output is from it.
//!
//! **The recorded values describe today's output. They are not targets.** The
//! bands are two-sided on purpose: a figure that *improves* fails too, because a
//! better picture is still a changed picture, and the change should be seen,
//! decided and recorded. A figure outside its band is reported. The band is
//! never widened and the value is never re-recorded just to make a test pass. A
//! failing test prints all of its figures, so a deliberate change can be read at
//! once.
//!
//! The figures, all relative to the true picture:
//!
//! - **error**: the root-mean-square difference from the true pattern over the
//!   pattern's own root-mean-square. 0 is perfect, 1 is as bad as a flat grey;
//! - **kept**: the output's root-mean-square contrast over the true pattern's;
//! - **fringe**: the root-mean-square distance of R, G and B from their own mean,
//!   on the same scale. Neutral input should give 0;
//! - **noise**: the output's standard deviation over the input noise's.
//!
//! Where the expected values come from: the warp's are computed here from the
//! kernels' published weights (`DEC-024`, `DEC-106`). The others were measured by
//! the design's probe (`docs/reviews/2026-12-30-ir-review-01/probe/`).
//!
//! Every picture is neutral. A change that helps neutral detail and harms
//! coloured edges passes this file.
//!
//! **Before changing the demosaic, or the order of demosaic and white balance,
//! extend this file** (`SPEC-131/FU-2`): add coloured pictures, run the developed
//! pictures (mix, fringe and colour warp) on all four Bayer phases and not only
//! RGGB, and add a colour figure that notices a picture shifted by a pixel.
//! `demosaic_into` is not told the light, so a fix made in the developed path is
//! measured by the mix and the fringe alone.

#[path = "support/developed_mix.rs"]
mod developed_mix;
#[path = "support/dng_writer.rs"]
mod dng_writer;
#[path = "support/opcode.rs"]
mod opcode_support;
#[path = "support/tiff.rs"]
mod tiff;

use std::f64::consts::TAU;

use developed_mix::{colour_description, r, read, set_list, warp_list, xorshift32, LUMINANCE};
use irradiance::color::{develop_color_into, FilterPreset};
use irradiance::demosaic::demosaic_into;
use irradiance::develop::{develop_with_into, DevelopOptions};
use irradiance::ifd::{Cfa, Sensor};
use irradiance::opcode::WarpRect;
use irradiance::warp::{apply_warp_with_into, WarpKernel};

// ─────────────────────────────────────────────────────────────────────────────
// The bands (the spec's; never widened here)
// ─────────────────────────────────────────────────────────────────────────────

const WARP_BAND: f64 = 0.005;
const PHASE_BAND: f64 = 0.005;
const BAND: f64 = 0.01;

/// What a failure of either rewrite means.
const REWRITE_DIFFERS: &str = "samples differ between the library and this file's rewrite of it. \
                               If the library was changed on purpose, change the rewrite too";

/// The figures of one test against their bands. Everything is kept, so a
/// failure prints every figure and not only the first bad one.
struct Report {
    lines: Vec<String>,
    outside: usize,
}

impl Report {
    fn new() -> Report {
        Report {
            lines: Vec::new(),
            outside: 0,
        }
    }

    /// Record `got`, which must be within `band` of `want`, above or below.
    fn check(&mut self, name: &str, got: f64, want: f64, band: f64) {
        // Written so that a NaN counts as outside.
        let inside = (got - want).abs() <= band;
        if !inside {
            self.outside += 1;
        }
        let mark = if inside { "  ok   " } else { "OUTSIDE" };
        self.lines.push(format!(
            "{mark} {name}: {got:.5}, expected {want:.5} +/- {band}"
        ));
    }

    fn assert_all_inside(&self) {
        assert!(!self.lines.is_empty(), "nothing was measured");
        assert!(
            self.outside == 0,
            "{} of {} figures are outside their band. The bands are two-sided: a better figure fails \
             too, because a changed picture needs a recorded decision. Do not widen a band or \
             re-record a value just to pass; see the top of tests/image_quality.rs.\n{}",
            self.outside,
            self.lines.len(),
            self.lines.join("\n")
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// The pictures
// ─────────────────────────────────────────────────────────────────────────────

/// The side of the line pictures, and the length a frequency `k` is counted over.
const SIDE: usize = 128;
const MEAN: f64 = 0.45;
const AMPLITUDE: f64 = 0.35;
const PHASE: f64 = 0.7;

/// The true pattern around [`MEAN`], at any position.
fn pattern(kx: f64, ky: f64, x: f64, y: f64) -> f64 {
    AMPLITUDE * (TAU * (kx * x + ky * y) / SIDE as f64 + PHASE).cos()
}

/// A value in `0..=1` as a 16-bit sample, rounded half up.
fn sample16(v: f64) -> u16 {
    (v * 65535.0 + 0.5) as u16
}

/// The light a picture is taken in: its name and its `AsShotNeutral`, in
/// hundredths.
struct Light {
    name: &'static str,
    neutral: [i32; 3],
}

impl Light {
    fn neutral(&self, channel: usize) -> f64 {
        f64::from(self.neutral[channel]) / 100.0
    }
}

const BALANCED: Light = Light {
    name: "balanced",
    neutral: [100, 100, 100],
};
const DAYLIGHT: Light = Light {
    name: "daylight",
    neutral: [50, 100, 65],
};
const WARM: Light = Light {
    name: "warm",
    neutral: [80, 100, 30],
};
const LIGHTS: [Light; 3] = [BALANCED, DAYLIGHT, WARM];

/// The four Bayer phases, as `CFAPattern` colour codes.
const RGGB: [u8; 4] = [0, 1, 1, 2];
const BAYER_PHASES: [[u8; 4]; 4] = [RGGB, [2, 1, 1, 0], [1, 0, 2, 1], [1, 2, 0, 1]];

/// The channel a photosite samples.
fn channel_at(bayer: [u8; 4], x: usize, y: usize) -> usize {
    usize::from(bayer[(y % 2) * 2 + x % 2])
}

/// The neutral lines of frequency `(kx, ky)` in `light`, as a mosaic.
fn line_mosaic(light: &Light, bayer: [u8; 4], (kx, ky): (f64, f64)) -> Vec<u16> {
    let mut mosaic = Vec::with_capacity(SIDE * SIDE);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let truth = MEAN + pattern(kx, ky, x as f64, y as f64);
            mosaic.push(sample16(truth * light.neutral(channel_at(bayer, x, y))));
        }
    }
    mosaic
}

/// The two directions a table row covers, as multiples of `k` per axis.
const STRAIGHT: [(&str, f64, f64); 2] = [("across", 1.0, 0.0), ("down", 0.0, 1.0)];
const DIAGONAL: [(&str, f64, f64); 2] = [("diagonal", 1.0, 1.0), ("other diagonal", 1.0, -1.0)];

/// The root of the mean of `difference_squared(x, y)` over the middle of a line
/// picture, over the pattern's own root-mean-square.
fn relative_rms(mut difference_squared: impl FnMut(usize, usize) -> f64) -> f64 {
    const MIDDLE: std::ops::Range<usize> = 32..96;
    let mut sum = 0.0;
    for y in MIDDLE {
        for x in MIDDLE {
            sum += difference_squared(x, y);
        }
    }
    let count = (MIDDLE.len() * MIDDLE.len()) as f64;
    (sum / count).sqrt() / (AMPLITUDE / 2f64.sqrt())
}

// ─────────────────────────────────────────────────────────────────────────────
// The recorded values (SPEC-131, Design Probe)
// ─────────────────────────────────────────────────────────────────────────────

/// One row of the spec's table: the figures of the lines of frequency `k` in one
/// light, for both directions of `directions`.
struct Recorded {
    light: Light,
    directions: [(&'static str, f64, f64); 2],
    k: f64,
    /// Red, green and blue error after the demosaic.
    rgb: [f64; 3],
    /// Error of the developed mix: luminance weights, then the red filter.
    mix: [f64; 2],
    /// Fringe of the colour develop.
    fringe: f64,
}

const fn row(
    light: Light,
    directions: [(&'static str, f64, f64); 2],
    k: f64,
    rgb: [f64; 3],
    mix: [f64; 2],
    fringe: f64,
) -> Recorded {
    Recorded {
        light,
        directions,
        k,
        rgb,
        mix,
        fringe,
    }
}

#[rustfmt::skip]
const RECORDED: [Recorded; 18] = [
    row(BALANCED, STRAIGHT, 16.0, [0.104, 0.000, 0.104], [0.023, 0.113], 0.090),
    row(BALANCED, STRAIGHT, 30.0, [0.319, 0.000, 0.319], [0.070, 0.348], 0.278),
    row(BALANCED, STRAIGHT, 44.0, [0.550, 0.000, 0.550], [0.120, 0.599], 0.480),
    row(BALANCED, DIAGONAL, 16.0, [0.155, 0.146, 0.155], [0.113, 0.143], 0.120),
    row(BALANCED, DIAGONAL, 30.0, [0.322, 0.063, 0.322], [0.106, 0.295], 0.184),
    row(BALANCED, DIAGONAL, 44.0, [0.720, 0.611, 0.720], [0.479, 0.661], 0.529),
    row(DAYLIGHT, STRAIGHT, 16.0, [0.000, 0.000, 0.048], [0.005, 0.008], 0.022),
    row(DAYLIGHT, STRAIGHT, 30.0, [0.000, 0.000, 0.147], [0.017, 0.024], 0.069),
    row(DAYLIGHT, STRAIGHT, 44.0, [0.000, 0.000, 0.254], [0.029, 0.041], 0.118),
    row(DAYLIGHT, DIAGONAL, 16.0, [0.043, 0.027, 0.067], [0.026, 0.053], 0.049),
    row(DAYLIGHT, DIAGONAL, 30.0, [0.079, 0.241, 0.145], [0.168, 0.087], 0.185),
    row(DAYLIGHT, DIAGONAL, 44.0, [0.478, 0.820, 0.589], [0.592, 0.419], 0.549),
    row(WARM,     STRAIGHT, 16.0, [0.078, 0.000, 0.138], [0.021, 0.087], 0.086),
    row(WARM,     STRAIGHT, 30.0, [0.239, 0.000, 0.377], [0.062, 0.265], 0.249),
    row(WARM,     STRAIGHT, 44.0, [0.412, 0.000, 0.596], [0.102, 0.455], 0.394),
    row(WARM,     DIAGONAL, 16.0, [0.136, 0.089, 0.314], [0.089, 0.184], 0.204),
    row(WARM,     DIAGONAL, 30.0, [0.281, 0.307, 0.551], [0.242, 0.378], 0.386),
    row(WARM,     DIAGONAL, 44.0, [0.667, 0.840, 0.696], [0.653, 0.713], 0.676),
];

/// Red, green and blue noise kept by the demosaic, in every light.
const NOISE_KEPT: [f64; 3] = [0.838, 0.955, 0.838];

/// The colour develop with a warp: `k`, kept, error.
const COLOUR_WARP: [(f64, f64, f64); 3] = [
    (16.0, 0.944, 0.061),
    (30.0, 0.820, 0.202),
    (44.0, 0.668, 0.405),
];

const CHANNELS: [&str; 3] = ["red", "green", "blue"];

// ─────────────────────────────────────────────────────────────────────────────
// The demosaic
// ─────────────────────────────────────────────────────────────────────────────

/// The library's demosaic of a square mosaic.
fn library_demosaic(bayer: [u8; 4], side: usize, mosaic: &[u16]) -> Vec<u16> {
    // `Sensor` and `Cfa` are `#[non_exhaustive]` (`DEC-052`).
    let mut cfa = Cfa::test_fixture();
    cfa.pattern = bayer.to_vec();
    let mut sensor = Sensor::test_fixture();
    sensor.width = side as u32;
    sensor.height = side as u32;
    sensor.photometric = 32803;
    sensor.color_filter = Some(cfa);
    let mut rgb = vec![0u16; mosaic.len() * 3];
    demosaic_into(&sensor, mosaic, &mut rgb).expect("the demosaic runs");
    rgb
}

/// Red, green and blue error of `demosaic` on one line picture, each channel
/// divided by its neutral first.
fn demosaic_errors(
    light: &Light,
    bayer: [u8; 4],
    (kx, ky): (f64, f64),
    demosaic: impl Fn(&[u16]) -> Vec<u16>,
) -> [f64; 3] {
    let rgb = demosaic(&line_mosaic(light, bayer, (kx, ky)));
    [0, 1, 2].map(|c| {
        relative_rms(|x, y| {
            let value = f64::from(rgb[(y * SIDE + x) * 3 + c]) / 65535.0 / light.neutral(c);
            (value - MEAN - pattern(kx, ky, x as f64, y as f64)).powi(2)
        })
    })
}

/// AC2's figures for `demosaic(bayer, mosaic)` over `phases`.
fn demosaic_report(phases: &[[u8; 4]], demosaic: impl Fn([u8; 4], &[u16]) -> Vec<u16>) -> Report {
    let mut report = Report::new();
    for recorded in &RECORDED {
        let light = &recorded.light;
        for (direction, dx, dy) in recorded.directions {
            let k = (dx * recorded.k, dy * recorded.k);
            let errors: Vec<[f64; 3]> = phases
                .iter()
                .map(|&bayer| demosaic_errors(light, bayer, k, |m| demosaic(bayer, m)))
                .collect();
            for (c, channel) in CHANNELS.iter().enumerate() {
                let name = format!("{} {direction} {} {channel}", light.name, recorded.k);
                let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
                for (bayer, error) in phases.iter().zip(&errors) {
                    let name = format!("{name} {bayer:?}");
                    report.check(&name, error[c], recorded.rgb[c], BAND);
                    low = low.min(error[c]);
                    high = high.max(error[c]);
                }
                let name = format!("{name} spread over the phases");
                report.check(&name, high - low, 0.0, PHASE_BAND);
            }
        }
    }
    report
}

/// AC2.
#[test]
fn neutral_detail_through_the_demosaic() {
    demosaic_report(&BAYER_PHASES, |bayer, mosaic| {
        library_demosaic(bayer, SIDE, mosaic)
    })
    .assert_all_inside();
}

/// AC3: uniform noise on a flat grey.
#[test]
fn noise_through_the_demosaic() {
    const NOISE_SIDE: usize = 512;
    const NOISE_WIDTH: f64 = 0.04;
    // The standard deviation of a uniform distribution of that width.
    let input_deviation = NOISE_WIDTH / 12f64.sqrt();

    let mut report = Report::new();
    for light in &LIGHTS {
        let mut state = 0x1234_5678;
        let mut mosaic = Vec::with_capacity(NOISE_SIDE * NOISE_SIDE);
        for y in 0..NOISE_SIDE {
            for x in 0..NOISE_SIDE {
                // The top 24 bits as a number in -0.5..0.5.
                let unit = f64::from(xorshift32(&mut state) >> 8) / 16_777_216.0 - 0.5;
                let grey = MEAN * light.neutral(channel_at(RGGB, x, y));
                mosaic.push(sample16(grey + NOISE_WIDTH * unit));
            }
        }
        let rgb = library_demosaic(RGGB, NOISE_SIDE, &mosaic);
        for (c, channel) in CHANNELS.iter().enumerate() {
            let plane: Vec<f64> = rgb
                .as_chunks::<3>()
                .0
                .iter()
                .map(|pixel| f64::from(pixel[c]) / 65535.0)
                .collect();
            let count = plane.len() as f64;
            let mean = plane.iter().sum::<f64>() / count;
            let variance = plane.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / count;
            let name = format!("{} {channel}", light.name);
            let kept = variance.sqrt() / input_deviation;
            report.check(&name, kept, NOISE_KEPT[c], BAND);
        }
    }
    report.assert_all_inside();
}

// ─────────────────────────────────────────────────────────────────────────────
// The developed pictures
// ─────────────────────────────────────────────────────────────────────────────

/// A colour sensor for an RGGB line picture in `light`: the developed mix's
/// fixture, uncropped, with black at 0 and white at 65535.
fn colour_sensor(light: &Light) -> Sensor {
    let side = SIDE as u32;
    let all = colour_description(side, side, [0, 0, side, side], [0, 0], [side, side]);
    let (mut sensor, _) = read(&all);
    // The three forms of the black level go together.
    sensor.black_level = Some(0);
    sensor.black_levels = vec![0; 4];
    sensor.black_levels_exact = vec![r(0, 1); 4];
    sensor.white_level = Some(65535);
    sensor.white_levels = vec![65535];
    sensor.as_shot_neutral = Some(light.neutral.iter().map(|&n| r(n, 100)).collect());
    sensor
}

/// AC4, the developed mix.
#[test]
fn neutral_detail_through_the_developed_mix() {
    let mut report = Report::new();
    for recorded in &RECORDED {
        let light = &recorded.light;
        let sensor = colour_sensor(light);
        for (direction, dx, dy) in recorded.directions {
            let (kx, ky) = (dx * recorded.k, dy * recorded.k);
            let mosaic = line_mosaic(light, RGGB, (kx, ky));
            let mixes = [
                ("luminance", LUMINANCE),
                ("red filter", FilterPreset::Red.weights()),
            ];
            for ((mix, weights), want) in mixes.into_iter().zip(recorded.mix) {
                let mut options = DevelopOptions::default();
                options.mono_mix = Some(weights);
                let mut grey = vec![0u16; SIDE * SIDE];
                develop_with_into(&sensor, &mosaic, &mut grey, &options).expect("develops");
                let error = relative_rms(|x, y| {
                    let value = f64::from(grey[y * SIDE + x]) / 65535.0;
                    (value - MEAN - pattern(kx, ky, x as f64, y as f64)).powi(2)
                });
                let name = format!("{} {direction} {} {mix}", light.name, recorded.k);
                report.check(&name, error, want, BAND);
            }
        }
    }
    report.assert_all_inside();
}

/// AC4, the fringe.
#[test]
fn neutral_detail_stays_neutral_in_colour() {
    let mut report = Report::new();
    for recorded in &RECORDED {
        let light = &recorded.light;
        let sensor = colour_sensor(light);
        for (direction, dx, dy) in recorded.directions {
            let mosaic = line_mosaic(light, RGGB, (dx * recorded.k, dy * recorded.k));
            let mut rgb = vec![0u16; SIDE * SIDE * 3];
            develop_color_into(&sensor, &mosaic, &mut rgb).expect("develops");
            let fringe = relative_rms(|x, y| {
                let at = (y * SIDE + x) * 3;
                let pixel = [0, 1, 2].map(|c| f64::from(rgb[at + c]) / 65535.0);
                let mean = pixel.iter().sum::<f64>() / 3.0;
                pixel.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / 3.0
            });
            let name = format!("{} {direction} {} fringe", light.name, recorded.k);
            report.check(&name, fringe, recorded.fringe, BAND);
        }
    }
    report.assert_all_inside();
}

/// AC4, the colour develop's own warp: daylight, lines across, output green.
#[test]
fn the_colour_develop_warp_keeps_its_detail() {
    const INSIDE: std::ops::Range<usize> = 12..116;
    let mut sensor = colour_sensor(&DAYLIGHT);
    // Flags 0 makes the opcode mandatory. The colour develop skips an optional
    // one, and this test would then measure no warp at all.
    let mandatory = warp_list([WARP_SCALE, 0.0, 0.0, 0.0], [0.0, 0.0], 0);
    set_list(&mut sensor, 3, Some(mandatory));

    let mut report = Report::new();
    for (k, want_kept, want_error) in COLOUR_WARP {
        let mosaic = line_mosaic(&DAYLIGHT, RGGB, (k, 0.0));
        let mut rgb = vec![0u16; SIDE * SIDE * 3];
        develop_color_into(&sensor, &mosaic, &mut rgb).expect("develops");
        let mut contrast = Contrast::default();
        for y in INSIDE {
            for x in INSIDE {
                let green = f64::from(rgb[(y * SIDE + x) * 3 + 1]) / 65535.0;
                contrast.add(green - MEAN, pattern(k, 0.0, warped_position(x, SIDE), 0.0));
            }
        }
        report.check(&format!("{k} kept"), contrast.kept(), want_kept, BAND);
        report.check(&format!("{k} error"), contrast.error(), want_error, BAND);
    }
    report.assert_all_inside();
}

// ─────────────────────────────────────────────────────────────────────────────
// The warp
// ─────────────────────────────────────────────────────────────────────────────

/// `kr0`, with every other coefficient zero: the output is the source scaled
/// about its centre, so the sub-pixel positions sweep the whole pixel.
const WARP_SCALE: f64 = 0.93;
const WARP_LONG: usize = 1024;
const WARP_SHORT: usize = 64;
const WARP_FREQUENCIES: [f64; 4] = [8.0, 32.0, 45.0, 58.0];
const KERNELS: [WarpKernel; 2] = [WarpKernel::Bilinear, WarpKernel::CatmullRom];

/// The source position of output position `p` on an axis of `length` samples.
fn warped_position(p: usize, length: usize) -> f64 {
    let centre = (length - 1) as f64 / 2.0;
    centre + WARP_SCALE * (p as f64 - centre)
}

/// Sums for kept and error over pairs of a measured and a true pattern value.
#[derive(Default)]
struct Contrast {
    measured: f64,
    truth: f64,
    difference: f64,
}

impl Contrast {
    fn add(&mut self, measured: f64, truth: f64) {
        self.measured += measured * measured;
        self.truth += truth * truth;
        self.difference += (measured - truth).powi(2);
    }

    fn kept(&self) -> f64 {
        (self.measured / self.truth).sqrt()
    }

    fn error(&self) -> f64 {
        (self.difference / self.truth).sqrt()
    }
}

/// A kernel's taps (as offsets from the floor) and weights at the fraction `t`:
/// bilinear from `DEC-024`, Catmull-Rom from `DEC-106` item 3.
fn kernel_weights(kernel: WarpKernel, t: f64) -> Vec<(i64, f64)> {
    match kernel {
        WarpKernel::Bilinear => vec![(0, 1.0 - t), (1, t)],
        WarpKernel::CatmullRom => {
            let (t2, t3) = (t * t, t * t * t);
            vec![
                (-1, 0.5 * (-t3 + 2.0 * t2 - t)),
                (0, 0.5 * (3.0 * t3 - 5.0 * t2 + 2.0)),
                (1, 0.5 * (-3.0 * t3 + 4.0 * t2 + t)),
                (2, 0.5 * (t3 - t2)),
            ]
        }
        other => panic!("no weights recorded for {other:?}"),
    }
}

/// Kept and error that `kernel`'s weights give lines of `k` cycles per
/// [`SIDE`], over every sub-pixel position. For frequency `f` and position `t`
/// the response is `H(t) = sum of w_i(t) e^(2 pi i f (i - t))`; kept is the
/// root-mean-square of `|H|` and error that of `|H - 1|`.
fn expected_from_weights(kernel: WarpKernel, k: f64) -> (f64, f64) {
    const POSITIONS: usize = 1000;
    let f = k / SIDE as f64;
    let (mut kept, mut error) = (0.0, 0.0);
    for n in 0..POSITIONS {
        let t = (n as f64 + 0.5) / POSITIONS as f64;
        let (mut real, mut imaginary) = (0.0, 0.0);
        for (offset, weight) in kernel_weights(kernel, t) {
            let angle = TAU * f * (offset as f64 - t);
            real += weight * angle.cos();
            imaginary += weight * angle.sin();
        }
        kept += real * real + imaginary * imaginary;
        error += (real - 1.0).powi(2) + imaginary * imaginary;
    }
    let count = POSITIONS as f64;
    ((kept / count).sqrt(), (error / count).sqrt())
}

/// One warp picture: lines along the long side of a plane.
struct WarpPicture {
    width: usize,
    height: usize,
    /// Whether the pattern varies with `x` (else with `y`).
    along_x: bool,
    samples: Vec<u16>,
}

fn warp_picture(along_x: bool, k: f64) -> WarpPicture {
    let (width, height) = if along_x {
        (WARP_LONG, WARP_SHORT)
    } else {
        (WARP_SHORT, WARP_LONG)
    };
    let mut samples = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let p = if along_x { x } else { y };
            samples.push(sample16(MEAN + pattern(k, 0.0, p as f64, 0.0)));
        }
    }
    WarpPicture {
        width,
        height,
        along_x,
        samples,
    }
}

/// The library's warp of `picture`.
fn library_warp(kernel: WarpKernel, picture: &WarpPicture) -> Vec<u16> {
    // `WarpRect` is `#[non_exhaustive]` (`DEC-052`).
    let mut warp = WarpRect::test_fixture();
    warp.kr = [WARP_SCALE, 0.0, 0.0, 0.0];
    warp.kt = [0.0, 0.0];
    warp.cx = 0.5;
    warp.cy = 0.5;
    let mut out = vec![0u16; picture.samples.len()];
    let (w, h) = (picture.width as u32, picture.height as u32);
    apply_warp_with_into(&warp, kernel, w, h, &picture.samples, &mut out).expect("warps");
    out
}

/// AC1's figures for `warp(kernel, picture)`.
fn warp_report(
    kernels: &[WarpKernel],
    warp: impl Fn(WarpKernel, &WarpPicture) -> Vec<u16>,
) -> Report {
    // Clear of the clamped taps at the edges.
    const LONG_INSIDE: std::ops::Range<usize> = 32..992;
    const SHORT_INSIDE: std::ops::Range<usize> = 8..56;
    let mut report = Report::new();
    for &kernel in kernels {
        for k in WARP_FREQUENCIES {
            let (want_kept, want_error) = expected_from_weights(kernel, k);
            for along_x in [true, false] {
                let picture = warp_picture(along_x, k);
                let out = warp(kernel, &picture);
                let mut contrast = Contrast::default();
                for long in LONG_INSIDE {
                    let truth = pattern(k, 0.0, warped_position(long, WARP_LONG), 0.0);
                    for short in SHORT_INSIDE {
                        let (x, y) = if along_x {
                            (long, short)
                        } else {
                            (short, long)
                        };
                        let value = f64::from(out[y * picture.width + x]) / 65535.0;
                        contrast.add(value - MEAN, truth);
                    }
                }
                let axis = if picture.along_x { "x" } else { "y" };
                let name = format!("{kernel:?} along {axis} {k}");
                report.check(
                    &format!("{name} kept"),
                    contrast.kept(),
                    want_kept,
                    WARP_BAND,
                );
                report.check(
                    &format!("{name} error"),
                    contrast.error(),
                    want_error,
                    WARP_BAND,
                );
            }
        }
    }
    report
}

/// AC1.
#[test]
fn the_warp_keeps_what_its_weights_say() {
    warp_report(&KERNELS, library_warp).assert_all_inside();
}

// ─────────────────────────────────────────────────────────────────────────────
// AC5: the demosaic written again, and its faults
// ─────────────────────────────────────────────────────────────────────────────

/// A fault in the demosaic, by the spec's name for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DemosaicFault {
    /// Patent divisors in every colour step: twice the green correction.
    P,
    /// Patent divisors in the diagonal step only.
    P1,
    /// The green correction dropped at green sites.
    C0,
    /// The same-colour correction dropped from green.
    G0,
    /// Green follows the wrong axis.
    G1,
    /// Green always averages both axes.
    G2,
    /// The diagonal step always averages both diagonals.
    D1,
}

const DEMOSAIC_FAULTS: [DemosaicFault; 7] = [
    DemosaicFault::P,
    DemosaicFault::P1,
    DemosaicFault::C0,
    DemosaicFault::G0,
    DemosaicFault::G1,
    DemosaicFault::G2,
    DemosaicFault::D1,
];

/// An index mirrored about the edge pixel, which keeps the Bayer phase.
fn reflect(i: i64, length: i64) -> i64 {
    if i < 0 {
        -i
    } else if i >= length {
        2 * length - 2 - i
    } else {
        i
    }
}

/// `n / d` rounded half up, clamped to a sample.
fn rounded(n: i64, d: i64) -> i64 {
    (n + d / 2).div_euclid(d).clamp(0, 65535)
}

/// The estimate along the axis with the lower gradient, or the average of both on
/// a tie. Each axis is its gradient and its estimate times four.
fn directed(a: (i64, i64), b: (i64, i64)) -> i64 {
    if a.0 < b.0 {
        rounded(a.1, 4)
    } else if b.0 < a.0 {
        rounded(b.1, 4)
    } else {
        rounded(a.1 + b.1, 8)
    }
}

/// The demosaic of a [`SIDE`]-square RGGB mosaic, written from `SPEC-031`'s
/// Design text. It shares no code with the library.
fn rewritten_demosaic(mosaic: &[u16], fault: Option<DemosaicFault>) -> Vec<u16> {
    use DemosaicFault::{C0, D1, G0, G1, G2, P, P1};
    let side = SIDE as i64;
    let index = |x: i64, y: i64| (reflect(y, side) * side + reflect(x, side)) as usize;
    let raw = |x: i64, y: i64| i64::from(mosaic[index(x, y)]);
    // In RGGB the green sites are those with an odd coordinate sum.
    let is_green = |x: i64, y: i64| (x + y) % 2 == 1;

    // Pass 1: green everywhere.
    let mut greens = vec![0i64; mosaic.len()];
    for y in 0..side {
        for x in 0..side {
            greens[index(x, y)] = if is_green(x, y) {
                raw(x, y)
            } else {
                // One axis: its gradient, and its estimate times four.
                let axis = |dx: i64, dy: i64| {
                    let (before, after) = (raw(x - dx, y - dy), raw(x + dx, y + dy));
                    let second =
                        raw(x - 2 * dx, y - 2 * dy) - 2 * raw(x, y) + raw(x + 2 * dx, y + 2 * dy);
                    let correction = if fault == Some(G0) { 0 } else { second };
                    let gradient = (before - after).abs() + second.abs();
                    (gradient, 2 * (before + after) - correction)
                };
                let (across, down) = (axis(1, 0), axis(0, 1));
                match fault {
                    // Swapping the gradients swaps the choice and nothing else.
                    Some(G1) => directed((down.0, across.1), (across.0, down.1)),
                    Some(G2) => rounded(across.1 + down.1, 8),
                    _ => directed(across, down),
                }
            };
        }
    }

    // Pass 2: red and blue from the finished green.
    let green = |x: i64, y: i64| greens[index(x, y)];
    let mut rgb = Vec::with_capacity(mosaic.len() * 3);
    for y in 0..side {
        for x in 0..side {
            // The pair either side of the pixel: its gradient, and its estimate
            // times four with the green correction taken `strength` times.
            let pair = |dx: i64, dy: i64, strength: i64| {
                let (before, after) = (raw(x - dx, y - dy), raw(x + dx, y + dy));
                let second = green(x - dx, y - dy) - 2 * green(x, y) + green(x + dx, y + dy);
                let gradient = (after - before).abs() + second.abs();
                (gradient, 2 * (before + after) - strength * second)
            };
            let (red, blue) = if is_green(x, y) {
                let strength = match fault {
                    Some(P) => 2,
                    Some(C0) => 0,
                    _ => 1,
                };
                let across = rounded(pair(1, 0, strength).1, 4);
                let down = rounded(pair(0, 1, strength).1, 4);
                // On an even row the horizontal neighbours are red.
                if y % 2 == 0 {
                    (across, down)
                } else {
                    (down, across)
                }
            } else {
                let strength = match fault {
                    Some(P | P1) => 2,
                    _ => 1,
                };
                let (falling, rising) = (pair(1, 1, strength), pair(1, -1, strength));
                let other = if fault == Some(D1) {
                    rounded(falling.1 + rising.1, 8)
                } else {
                    directed(falling, rising)
                };
                // Even rows hold the red sites, odd rows the blue ones.
                if y % 2 == 0 {
                    (raw(x, y), other)
                } else {
                    (other, raw(x, y))
                }
            };
            rgb.extend([red, green(x, y), blue].map(|v| v as u16));
        }
    }
    rgb
}

/// AC5, the demosaic: the rewrite is the library on every sample, and each fault
/// put into it breaks AC2's band.
#[test]
fn the_demosaic_rewrite_is_the_library_and_its_faults_are_red() {
    let mut compared = 0;
    for recorded in &RECORDED {
        for (direction, dx, dy) in recorded.directions {
            let k = (dx * recorded.k, dy * recorded.k);
            let mosaic = line_mosaic(&recorded.light, RGGB, k);
            let library = library_demosaic(RGGB, SIDE, &mosaic);
            let rewrite = rewritten_demosaic(&mosaic, None);
            assert_eq!(library.len(), rewrite.len());
            let differing = library.iter().zip(&rewrite).filter(|(a, b)| a != b).count();
            let light = recorded.light.name;
            assert_eq!(
                differing, 0,
                "{light} {direction} {}: {REWRITE_DIFFERS}",
                recorded.k
            );
            compared += library.len();
        }
    }
    // 18 rows of 2 directions, 128 x 128 pixels of 3 channels.
    assert_eq!(compared, 1_769_472);

    let with_fault =
        |fault| demosaic_report(&[RGGB], |_, mosaic| rewritten_demosaic(mosaic, fault));
    with_fault(None).assert_all_inside();
    for fault in DEMOSAIC_FAULTS {
        let report = with_fault(Some(fault));
        println!(
            "{fault:?}: {} of {} outside",
            report.outside,
            report.lines.len()
        );
        assert!(report.outside > 0, "{fault:?} stays inside every band");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC5: the sampler written again, and its faults
// ─────────────────────────────────────────────────────────────────────────────

/// A fault in the warp's sampler, by the spec's name for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WarpFault {
    /// The nearest pixel instead of bilinear.
    W1,
    /// Bilinear read 0.1 pixel to the right.
    W2,
    /// Linear weights instead of the cubic ones.
    W3,
}

/// The whole warp of `picture`, written from `DEC-024` and `DEC-106`: every tap
/// clamped on its own, columns first. It shares no code with the library.
fn rewritten_warp(kernel: WarpKernel, picture: &WarpPicture, fault: Option<WarpFault>) -> Vec<u16> {
    let (last_x, last_y) = (picture.width as i64 - 1, picture.height as i64 - 1);
    let at = |x: i64, y: i64| {
        let (x, y) = (x.clamp(0, last_x), y.clamp(0, last_y));
        f64::from(picture.samples[y as usize * picture.width + x as usize])
    };
    let weights = |t: f64| match fault {
        Some(WarpFault::W1) => vec![(if t < 0.5 { 0 } else { 1 }, 1.0)],
        Some(WarpFault::W3) => kernel_weights(WarpKernel::Bilinear, t),
        _ => kernel_weights(kernel, t),
    };
    let shift = if fault == Some(WarpFault::W2) {
        0.1
    } else {
        0.0
    };

    let columns: Vec<(i64, Vec<(i64, f64)>)> = (0..picture.width)
        .map(|x| {
            let source = (warped_position(x, picture.width) + shift).clamp(0.0, last_x as f64);
            (source.floor() as i64, weights(source - source.floor()))
        })
        .collect();
    let mut out = Vec::with_capacity(picture.samples.len());
    for y in 0..picture.height {
        let source = warped_position(y, picture.height).clamp(0.0, last_y as f64);
        let (y0, down) = (source.floor() as i64, weights(source - source.floor()));
        for (x0, across) in &columns {
            let mut value = 0.0;
            for (dx, wx) in across {
                let column: f64 = down.iter().map(|(dy, wy)| wy * at(x0 + dx, y0 + dy)).sum();
                value += wx * column;
            }
            out.push((value + 0.5).floor().clamp(0.0, 65535.0) as u16);
        }
    }
    out
}

/// AC5, the warp: the unfaulted sampler is the library and is inside AC1's bands,
/// and each fault breaks them.
#[test]
fn the_warp_faults_are_red() {
    let mut compared = 0;
    for kernel in KERNELS {
        for k in WARP_FREQUENCIES {
            for along_x in [true, false] {
                let picture = warp_picture(along_x, k);
                let library = library_warp(kernel, &picture);
                let rewrite = rewritten_warp(kernel, &picture, None);
                assert_eq!(library.len(), rewrite.len());
                let differing = library.iter().zip(&rewrite).filter(|(a, b)| a != b).count();
                assert_eq!(
                    differing, 0,
                    "{kernel:?} {k} along x: {along_x}: {REWRITE_DIFFERS}"
                );
                compared += library.len();
            }
        }
    }
    // 2 kernels, 4 frequencies and 2 axes of 1024 x 64 samples.
    assert_eq!(compared, 1_048_576);

    warp_report(&KERNELS, |kernel, p| rewritten_warp(kernel, p, None)).assert_all_inside();
    for (fault, kernel) in [
        (WarpFault::W1, WarpKernel::Bilinear),
        (WarpFault::W2, WarpKernel::Bilinear),
        (WarpFault::W3, WarpKernel::CatmullRom),
    ] {
        let report = warp_report(&[kernel], |kernel, p| {
            rewritten_warp(kernel, p, Some(fault))
        });
        println!(
            "{fault:?}: {} of {} outside",
            report.outside,
            report.lines.len()
        );
        assert!(report.outside > 0, "{fault:?} stays inside every band");
    }
}
