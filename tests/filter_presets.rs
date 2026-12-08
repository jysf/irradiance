//! `SPEC-123` — the five filter presets as frozen named weight sets
//! (`DEC-103`): `color::FilterPreset`, its `weights()`, `name()` and `ALL`.
//!
//! Tier A only: every fixture is synthetic. No corpus file is read, and no
//! pixel, statistic or digest of a Photography Blog (`-PB`) file is used or
//! may be (STAGE-043, the licence rule).
//!
//! The oracles never run through the presets' own code:
//!
//! - the pins (AC1) are literals written here;
//! - the rule (AC3) is recomputed here in exact rational arithmetic from the
//!   BT.709 luminance row, the three nominal primary bands and each preset's
//!   nominal pass window;
//! - the patch values (AC5, AC6) are exact rationals computed here from the
//!   patch's linear-sRGB colour, compared with what the mixer writes on a
//!   fixture whose camera to linear-sRGB matrix is the identity to 2e-6.
//!
//! Each check is a function returning `Result`, so AC7's red-proof can feed it
//! a perturbed table, rule or weight set and see it fail.

#[path = "support/developed_mix.rs"]
mod developed_mix;
#[path = "support/dng_writer.rs"]
mod dng_writer;
#[path = "support/opcode.rs"]
mod opcode_support;
#[path = "support/tiff.rs"]
mod tiff;

use developed_mix::{developed, mixed_plane, odd_warped, options, oracle_of_mixed};
use dng_writer::{write_dng, DngDescription, DngMeta, IfdLayout, Organisation, Payload, PlaneKind};
use irradiance::color::{
    mono_mix_plane_into, mono_mix_plane_rows_into, mono_mix_row, FilterPreset, MONO_MIX_VERSION,
};
use irradiance::develop::{DevelopOptions, Framing};
use irradiance::ifd::{Container, Rational, Sensor};
use irradiance::plane::unpack_into;
use irradiance::DEVELOP_VERSION;
use tiff::Order;

// ─────────────────────────────────────────────────────────────────────────────
// Exact rationals (i128), independent of the crate
// ─────────────────────────────────────────────────────────────────────────────

/// An exact fraction in lowest terms, positive denominator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Q {
    n: i128,
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Q {
    fn new(n: i128, d: i128) -> Q {
        assert!(d != 0, "zero denominator");
        let g = gcd(n, d).max(1) * d.signum();
        Q { n: n / g, d: d / g }
    }
    fn int(n: i128) -> Q {
        Q::new(n, 1)
    }
    fn of(r: Rational) -> Q {
        Q::new(i128::from(r.num), i128::from(r.den))
    }
    fn add(self, o: Q) -> Q {
        Q::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }
    fn mul(self, o: Q) -> Q {
        Q::new(self.n * o.n, self.d * o.d)
    }
    fn div(self, o: Q) -> Q {
        Q::new(self.n * o.d, self.d * o.n)
    }
    fn lt(self, o: Q) -> bool {
        self.n * o.d < o.n * self.d
    }
    fn is_zero(self) -> bool {
        self.n == 0
    }
}

const fn r(num: i32, den: i32) -> Rational {
    Rational { num, den }
}

// ─────────────────────────────────────────────────────────────────────────────
// The frozen table (AC1): written here, never computed
// ─────────────────────────────────────────────────────────────────────────────

/// `(name, [R, G, B])`, in `FilterPreset::ALL`'s order. Frozen at publication
/// (`DEC-103` item 4): a mismatch is a failure to report, never a value to
/// edit; a correction is a new variant with its own row.
const PINS: [(&str, [Rational; 3]); 5] = [
    ("Yellow", [r(21260, 93141), r(71520, 93141), r(361, 93141)]),
    ("Green", [r(0, 14665), r(14304, 14665), r(361, 14665)]),
    ("Orange", [r(1063, 2851), r(1788, 2851), r(0, 2851)]),
    ("Red", [r(5315, 7103), r(1788, 7103), r(0, 7103)]),
    ("Ortho", [r(0, 1255), r(894, 1255), r(361, 1255)]),
];

/// ITU-R BT.709 luminance on the IEC 61966-2-1 linear-sRGB primaries.
const LUMINANCE: [Rational; 3] = [r(2126, 10000), r(7152, 10000), r(722, 10000)];

/// The library's table, as `(name, weights)` in `ALL`'s order.
fn library_table() -> Vec<(&'static str, [Rational; 3])> {
    FilterPreset::ALL
        .iter()
        .map(|p| (p.name(), p.weights()))
        .collect()
}

/// AC1: `table` equals [`PINS`] field for field (numerator and denominator,
/// not just value: the frozen form is the common denominator in lowest terms).
fn pins_hold(table: &[(&str, [Rational; 3])]) -> Result<(), String> {
    if table.len() != PINS.len() {
        return Err(format!("{} presets, {} pinned", table.len(), PINS.len()));
    }
    for ((name, w), (pin_name, pin)) in table.iter().zip(&PINS) {
        if name != pin_name || w != pin {
            return Err(format!("{name} {w:?} is not the pin {pin_name} {pin:?}"));
        }
    }
    Ok(())
}

/// AC2: every weight has a positive denominator and a non-negative numerator,
/// the three share one denominator, the numerators sum to it exactly, and the
/// four numbers have no common factor.
fn well_formed(name: &str, w: &[Rational; 3]) -> Result<(), String> {
    let den = w[0].den;
    if w.iter().any(|x| x.den <= 0 || x.num < 0) {
        return Err(format!(
            "{name}: a weight is negative or has a non-positive denominator: {w:?}"
        ));
    }
    if w.iter().any(|x| x.den != den) {
        return Err(format!("{name}: the denominators differ: {w:?}"));
    }
    let sum: i64 = w.iter().map(|x| i64::from(x.num)).sum();
    if sum != i64::from(den) {
        return Err(format!("{name}: the numerators sum to {sum}, not {den}"));
    }
    let g = w
        .iter()
        .fold(i128::from(den), |g, x| gcd(g, i128::from(x.num)));
    if g != 1 {
        return Err(format!("{name}: not in lowest terms (common factor {g})"));
    }
    Ok(())
}

// ─────────────────────────────────────────────────────────────────────────────
// The rule (AC3): DEC-103 item 2, recomputed from its inputs
// ─────────────────────────────────────────────────────────────────────────────

/// An open-ended long-pass window's upper edge, in nm: past every band.
const OPEN: u32 = 10_000;

/// The rule's inputs (`DEC-103` item 2): the luminance row, the nominal band of
/// each primary `[lo, hi)` in nm (R, G, B), and each preset's ideal pass window
/// `[lo, hi)` in nm.
#[derive(Debug, Clone)]
struct Rule {
    luminance: [Rational; 3],
    bands: [(u32, u32); 3],
    windows: [(&'static str, u32, u32); 5],
}

/// `DEC-103`'s rule as decided: BT.709 luminance; blue 400 to 500, green 500
/// to 600, red 600 to 700; Yellow long-pass at 495, Green 480 to 580 (centre
/// 530, half-width 50), Orange long-pass at 550, Red long-pass at 590, Ortho
/// 420 to 520 (centre 470, half-width 50).
fn decided_rule() -> Rule {
    Rule {
        luminance: LUMINANCE,
        bands: [(600, 700), (500, 600), (400, 500)],
        windows: [
            ("Yellow", 495, OPEN),
            ("Green", 530 - 50, 530 + 50),
            ("Orange", 550, OPEN),
            ("Red", 590, OPEN),
            ("Ortho", 470 - 50, 470 + 50),
        ],
    }
}

/// The fraction of band `[lo, hi)` the window `[a, b)` passes, exactly.
fn passed(band: (u32, u32), a: u32, b: u32) -> Q {
    let (lo, hi) = band;
    let overlap = i128::from(hi.min(b)) - i128::from(lo.max(a));
    Q::new(overlap.max(0), i128::from(hi - lo))
}

/// The table the rule produces: `w_i = Y_i·t_i / Σ_j Y_j·t_j`, written over
/// the common denominator in lowest terms (`DEC-103` item 3).
fn rule_table(rule: &Rule) -> Vec<(&'static str, [Rational; 3])> {
    rule.windows
        .iter()
        .map(|&(name, a, b)| {
            let scaled: Vec<Q> = (0..3)
                .map(|i| Q::of(rule.luminance[i]).mul(passed(rule.bands[i], a, b)))
                .collect();
            let total = scaled.iter().fold(Q::int(0), |s, &x| s.add(x));
            let w: Vec<Q> = scaled.iter().map(|&x| x.div(total)).collect();
            let den = w.iter().fold(1i128, |l, x| l / gcd(l, x.d) * x.d);
            let nums: Vec<i128> = w.iter().map(|x| x.n * (den / x.d)).collect();
            let narrow = |v: i128| i32::try_from(v).expect("the rule's numbers fit an i32");
            (
                name,
                [
                    r(narrow(nums[0]), narrow(den)),
                    r(narrow(nums[1]), narrow(den)),
                    r(narrow(nums[2]), narrow(den)),
                ],
            )
        })
        .collect()
}

fn rule_holds(table: &[(&str, [Rational; 3])], rule: &Rule) -> Result<(), String> {
    let derived = rule_table(rule);
    if derived.as_slice() != table {
        return Err(format!(
            "the rule gives {derived:?}, the table is {table:?}"
        ));
    }
    Ok(())
}

// ─────────────────────────────────────────────────────────────────────────────
// The ordering (AC4): the claims DEC-103 item 5 makes
// ─────────────────────────────────────────────────────────────────────────────

fn weights_of(table: &[(&str, [Rational; 3])], name: &str) -> [Q; 3] {
    let (_, w) = table
        .iter()
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("no preset {name}"));
    w.map(Q::of)
}

/// The weight-level ordering claims, O1 to O7 of SPEC-123 AC4.
fn ordering_holds(table: &[(&str, [Rational; 3])]) -> Result<(), String> {
    let [y, g, o, rd, t] =
        ["Yellow", "Green", "Orange", "Red", "Ortho"].map(|n| weights_of(table, n));
    let lum = LUMINANCE.map(Q::of);
    let all = [
        ("Yellow", y),
        ("Green", g),
        ("Orange", o),
        ("Red", rd),
        ("Ortho", t),
    ];
    let (red, green, blue) = (0, 1, 2);
    let mut failed = Vec::new();
    let mut claim = |ok: bool, what: &str| {
        if !ok {
            failed.push(what.to_string());
        }
    };
    // O1: red rises strictly through Yellow, Orange, Red, each above luminance.
    claim(lum[red].lt(y[red]), "O1: Yellow's red is above luminance's");
    claim(y[red].lt(o[red]), "O1: Orange's red is above Yellow's");
    claim(o[red].lt(rd[red]), "O1: Red's red is above Orange's");
    // O2: blue falls from Yellow (below luminance) to zero at Orange and Red.
    claim(
        y[blue].lt(lum[blue]),
        "O2: Yellow's blue is below luminance's",
    );
    claim(Q::int(0).lt(y[blue]), "O2: Yellow keeps some blue");
    claim(
        o[blue].is_zero() && rd[blue].is_zero(),
        "O2: Orange and Red have no blue",
    );
    // O3: Green has the largest green of the five, above luminance; Red the
    // smallest, below luminance.
    claim(
        lum[green].lt(g[green]),
        "O3: Green's green is above luminance's",
    );
    claim(
        all.iter()
            .all(|(n, w)| *n == "Green" || w[green].lt(g[green])),
        "O3: Green has the largest green",
    );
    claim(
        rd[green].lt(lum[green]),
        "O3: Red's green is below luminance's",
    );
    claim(
        all.iter()
            .all(|(n, w)| *n == "Red" || rd[green].lt(w[green])),
        "O3: Red has the smallest green",
    );
    // O4: Ortho has the largest blue of the five, above luminance, and no red.
    claim(
        lum[blue].lt(t[blue]),
        "O4: Ortho's blue is above luminance's",
    );
    claim(
        all.iter()
            .all(|(n, w)| *n == "Ortho" || w[blue].lt(t[blue])),
        "O4: Ortho has the largest blue",
    );
    claim(t[red].is_zero(), "O4: Ortho has no red");
    // O5: Red has the largest red of the five.
    claim(
        all.iter().all(|(n, w)| *n == "Red" || w[red].lt(rd[red])),
        "O5: Red has the largest red",
    );
    // O6: Green has no red and less blue than luminance.
    claim(g[red].is_zero(), "O6: Green has no red");
    claim(
        g[blue].lt(lum[blue]),
        "O6: Green's blue is below luminance's",
    );
    // O7: five distinct sets, none of them luminance.
    for (i, (a, wa)) in all.iter().enumerate() {
        claim(*wa != lum, &format!("O7: {a} is not luminance"));
        for (b, wb) in &all[i + 1..] {
            claim(wa != wb, &format!("O7: {a} and {b} differ"));
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("; "))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// The patch fixture (AC5, AC6): flat linear-sRGB patches on an identity camera
// ─────────────────────────────────────────────────────────────────────────────

/// Patch edge, in photosites; the centre is well inside, so Hamilton-Adams
/// sees only the patch's own colour there.
const PATCH: u32 = 12;

/// The patches' linear-sRGB colours, as fractions of white. Every value times
/// 65535 is an integer (65535 = 3·5·17·257), and every value is at most 4/5, so
/// no camera channel reaches the fade band (`MONO_MIX_FADE_START = 57343`).
const PATCHES: [(&str, [(i128, i128); 3]); 7] = [
    ("grey", [(3, 5), (3, 5), (3, 5)]),
    ("red", [(3, 5), (0, 1), (0, 1)]),
    ("green", [(0, 1), (3, 5), (0, 1)]),
    ("blue", [(0, 1), (0, 1), (3, 5)]),
    ("sky", [(1, 5), (1, 3), (4, 5)]),
    ("foliage", [(1, 15), (4, 15), (1, 15)]),
    ("skin", [(3, 5), (2, 5), (1, 3)]),
];

/// The patch's camera value per channel: `65535·t`, exact.
fn patch_camera(t: [(i128, i128); 3]) -> [u16; 3] {
    t.map(|(n, d)| {
        assert_eq!(65535 * n % d, 0, "65535·{n}/{d} is an integer");
        u16::try_from(65535 * n / d).expect("in range")
    })
}

/// `ForwardMatrix1` = `(S·B)⁻¹` to six decimals, `S` the IEC 61966-2-1
/// XYZ(D65) to linear-sRGB matrix and `B` the Bradford D50 to D65 adaptation,
/// with `AsShotNeutral` (1, 1, 1): the camera to linear-sRGB matrix is then the
/// identity to within 2e-6 per entry (measured at design: largest 1.8e-6).
fn identity_forward_matrix() -> Vec<(i32, i32)> {
    [
        [436_075, 385_065, 143_080],
        [222_504, 716_879, 60_617],
        [13_932, 97_105, 714_173],
    ]
    .iter()
    .flatten()
    .map(|&v| (v, 1_000_000))
    .collect()
}

/// One row of `PATCHES.len()` flat patches, RGGB, 16 bits, no black level, no
/// `WhiteLevel` (the level normaliser is the identity), no `ActiveArea`, no
/// crop, Orientation 1.
fn patch_description() -> DngDescription {
    let width = PATCH * PATCHES.len() as u32;
    let mut samples = Vec::with_capacity((width * PATCH) as usize);
    for y in 0..PATCH {
        for x in 0..width {
            let channel = match (y % 2, x % 2) {
                (0, 0) => 0,
                (1, 1) => 2,
                _ => 1,
            };
            let (_, t) = PATCHES[(x / PATCH) as usize];
            samples.push(patch_camera(t)[channel]);
        }
    }
    DngDescription {
        order: Order::Little,
        layout: IfdLayout::SensorInIfd0,
        width,
        height: PATCH,
        bits_per_sample: 16,
        kind: PlaneKind::Cfa {
            repeat_dim: [2, 2],
            pattern: vec![0, 1, 1, 2],
            plane_color: vec![0, 1, 2],
        },
        organisation: Organisation::Strips {
            rows_per_strip: PATCH,
        },
        payload: Payload::Samples(samples),
        meta: DngMeta {
            orientation: Some(1),
            forward_matrix_1: Some(identity_forward_matrix()),
            as_shot_neutral: Some(vec![(1, 1), (1, 1), (1, 1)]),
            ..DngMeta::default()
        },
        opcode_lists: [None, None, None],
        extra_tags: Vec::new(),
        fault: None,
    }
}

fn patch_fixture() -> (Sensor, Vec<u16>) {
    let file = write_dng(&patch_description()).expect("the fixture writes");
    let container = Container::parse(&file).expect("the fixture parses");
    let sensor = container.sensor().expect("the fixture has a sensor");
    let mut plane = vec![0u16; (sensor.width * sensor.height) as usize];
    unpack_into(&sensor, container.byte_order(), &file, &mut plane).expect("unpacks");
    (sensor, plane)
}

/// The index of patch `k`'s centre in a plane of the fixture's geometry.
fn centre(width: u32, k: usize) -> usize {
    (PATCH / 2 * width + k as u32 * PATCH + PATCH / 2) as usize
}

/// The exact mono of a patch under `w`: `Σ w_i·65535·t_i`.
fn exact_mono(w: &[Rational; 3], t: [(i128, i128); 3]) -> Q {
    (0..3).fold(Q::int(0), |s, i| {
        let (n, d) = t[i];
        s.add(Q::of(w[i]).mul(Q::new(65535 * n, d)))
    })
}

/// The patch tolerance (pre-registered): a written value is within one code
/// of the exact mono. The design's bound is 0.82 (the matrix's 2e-6 off the
/// identity, the row's 2^-24 quantisation, the final half-code rounding).
fn within_one(value: u16, exact: Q) -> bool {
    let v = i128::from(value);
    // |v − n/d| ≤ 1  ⇔  |v·d − n| ≤ d.
    (v * exact.d - exact.n).abs() <= exact.d
}

/// AC5's analytic check on a mono plane of the patch fixture: every patch
/// centre is within one code of the exact mono for `w`.
fn patches_hold(name: &str, w: &[Rational; 3], plane: &[u16], width: u32) -> Result<(), String> {
    let mut failed = Vec::new();
    for (k, (patch, t)) in PATCHES.iter().enumerate() {
        let value = plane[centre(width, k)];
        let exact = exact_mono(w, *t);
        if !within_one(value, exact) {
            failed.push(format!(
                "{name} on {patch}: wrote {value}, exact {:.3}",
                exact.n as f64 / exact.d as f64
            ));
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("; "))
    }
}

/// The patch-level ordering claims, P1 to P6 of SPEC-123 AC5, on measured
/// centres: `mono[preset][patch]`, presets in `ALL`'s order.
fn patch_ordering_holds(mono: &[[u16; 7]; 5]) -> Result<(), String> {
    let at = |preset: usize, patch: &str| {
        let k = PATCHES
            .iter()
            .position(|(n, _)| *n == patch)
            .expect("patch");
        i64::from(mono[preset][k])
    };
    let lum = |patch: &str| {
        let (_, t) = PATCHES.iter().find(|(n, _)| *n == patch).expect("patch");
        let q = exact_mono(&LUMINANCE, *t);
        q.n as f64 / q.d as f64
    };
    let (yellow, green, orange, red, ortho) = (0, 1, 2, 3, 4);
    let mut failed = Vec::new();
    let mut claim = |ok: bool, what: &str| {
        if !ok {
            failed.push(what.to_string());
        }
    };
    // P1: grey is the same under every preset, within one code of 39321.
    claim(
        (0..5).all(|p| (at(p, "grey") - 39321).abs() <= 1),
        "P1: grey is 39321 under every preset",
    );
    // P2: the red patch brightens strictly Yellow < Orange < Red, and Green and
    // Ortho leave it black.
    claim(
        at(yellow, "red") < at(orange, "red"),
        "P2: red under Orange > Yellow",
    );
    claim(
        at(orange, "red") < at(red, "red"),
        "P2: red under Red > Orange",
    );
    claim(
        at(green, "red") <= 1 && at(ortho, "red") <= 1,
        "P2: Green and Ortho leave red black",
    );
    // P3: the blue patch is brightest under Ortho; Orange and Red leave it black.
    claim(
        (0..4).all(|p| at(p, "blue") < at(ortho, "blue")),
        "P3: blue is brightest under Ortho",
    );
    claim(
        at(orange, "blue") <= 1 && at(red, "blue") <= 1,
        "P3: Orange and Red leave blue black",
    );
    // P4: the green patch is brightest under Green.
    claim(
        [yellow, orange, red, ortho]
            .iter()
            .all(|&p| at(p, "green") < at(green, "green")),
        "P4: green is brightest under Green",
    );
    // P5: the sky darkens Ortho > luminance > Yellow > Orange > Red.
    claim(
        lum("sky") < at(ortho, "sky") as f64,
        "P5: Ortho lightens the sky",
    );
    claim(
        (at(yellow, "sky") as f64) < lum("sky"),
        "P5: Yellow darkens the sky",
    );
    claim(
        at(orange, "sky") < at(yellow, "sky"),
        "P5: Orange darkens the sky more",
    );
    claim(
        at(red, "sky") < at(orange, "sky"),
        "P5: Red darkens the sky most",
    );
    // P6: Green lightens foliage against luminance and Red darkens it.
    claim(
        lum("foliage") < at(green, "foliage") as f64,
        "P6: Green lightens foliage",
    );
    claim(
        (at(red, "foliage") as f64) < lum("foliage"),
        "P6: Red darkens foliage",
    );
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("; "))
    }
}

fn mono(sensor: &Sensor, src: &[u16], w: &[Rational; 3]) -> Vec<u16> {
    let mut dst = vec![0xA5A5; src.len()];
    mono_mix_plane_into(sensor, src, w, &mut dst).expect("the preset mixes");
    dst
}

/// Each preset's centre values on the patch fixture, through `mix`.
fn centres(width: u32, mix: impl Fn(&[Rational; 3]) -> Vec<u16>) -> [[u16; 7]; 5] {
    let mut out = [[0u16; 7]; 5];
    for (p, preset) in FilterPreset::ALL.iter().enumerate() {
        let plane = mix(&preset.weights());
        for k in 0..PATCHES.len() {
            out[p][k] = plane[centre(width, k)];
        }
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────────
// The tests
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac1_the_table_is_pinned_exactly() {
    let table = library_table();
    pins_hold(&table).unwrap();
    assert_eq!(
        FilterPreset::ALL,
        &[
            FilterPreset::Yellow,
            FilterPreset::Green,
            FilterPreset::Orange,
            FilterPreset::Red,
            FilterPreset::Ortho,
        ],
        "ALL lists the five in the frozen order"
    );
    // `weights` and `name` are const: usable in a const context.
    const RED: [Rational; 3] = FilterPreset::Red.weights();
    const NAME: &str = FilterPreset::Ortho.name();
    assert_eq!(RED, PINS[3].1);
    assert_eq!(NAME, "Ortho");
}

#[test]
fn ac2_every_preset_is_well_formed_and_every_entry_takes_it() {
    let (sensor, src) = patch_fixture();
    let width = sensor.width;
    for preset in FilterPreset::ALL {
        let w = preset.weights();
        well_formed(preset.name(), &w).unwrap();
        // The row exists, with no negative entry on an identity camera matrix
        // beyond the matrix's own 2e-6 (|q| ≤ 64 for a zero weight).
        let q = mono_mix_row(&sensor, &w).expect("mono_mix_row takes the preset");
        for (i, (&qi, wi)) in q.iter().zip(&w).enumerate() {
            if wi.num == 0 {
                assert!(
                    qi.abs() <= 64,
                    "{}: zero weight {i} gives row entry {qi}",
                    preset.name()
                );
            }
        }
        // The band entry equals the whole plane on its rows.
        let plane = mono(&sensor, &src, &w);
        let rows = 3..9;
        let mut band = vec![0xA5A5; (rows.end - rows.start) as usize * width as usize];
        mono_mix_plane_rows_into(&sensor, &src, &w, rows.clone(), &mut band)
            .expect("mono_mix_plane_rows_into takes the preset");
        let start = rows.start as usize * width as usize;
        assert_eq!(
            band,
            plane[start..start + band.len()],
            "{}: the band",
            preset.name()
        );
        // The developed mix takes it.
        let mut o = DevelopOptions::default();
        o.mono_mix = Some(w);
        developed(&sensor, &src, w, &o).expect("the developed mix takes the preset");
    }
}

#[test]
fn ac3_the_rule_recomputes_the_table() {
    let rule = decided_rule();
    rule_holds(&library_table(), &rule).unwrap();
    // And the rule's own intermediate: the passed fractions are the ones the
    // spec states (R, G, B).
    let expected = [
        ("Yellow", [(1, 1), (1, 1), (1, 20)]),
        ("Green", [(0, 1), (4, 5), (1, 5)]),
        ("Orange", [(1, 1), (1, 2), (0, 1)]),
        ("Red", [(1, 1), (1, 10), (0, 1)]),
        ("Ortho", [(0, 1), (1, 5), (4, 5)]),
    ];
    for ((name, a, b), (expected_name, fractions)) in rule.windows.iter().zip(expected) {
        assert_eq!(*name, expected_name);
        for (i, (n, d)) in fractions.into_iter().enumerate() {
            assert_eq!(
                passed(rule.bands[i], *a, *b),
                Q::new(n, d),
                "{name} channel {i}"
            );
        }
    }
}

#[test]
fn ac4_the_weights_keep_their_ordering() {
    ordering_holds(&library_table()).unwrap();
}

#[test]
fn ac5_patches_through_the_sensor_geometry_mix() {
    let (sensor, src) = patch_fixture();
    let width = sensor.width;
    for preset in FilterPreset::ALL {
        let w = preset.weights();
        patches_hold(preset.name(), &w, &mono(&sensor, &src, &w), width).unwrap();
    }
    let measured = centres(width, |w| mono(&sensor, &src, w));
    eprintln!("AC5 centres (Yellow, Green, Orange, Red, Ortho) x {PATCHES:?}: {measured:?}");
    patch_ordering_holds(&measured).unwrap();
}

#[test]
fn ac6_patches_through_the_developed_mix() {
    let (sensor, src) = patch_fixture();
    let width = sensor.width;
    let o = DevelopOptions::default();
    // No ActiveArea, no crop, Orientation 1 and no warp: the developed mix is
    // the mixed plane, pixel for pixel, so the same analytic values hold.
    for preset in FilterPreset::ALL {
        let w = preset.weights();
        let out = developed(&sensor, &src, w, &o).expect("develops");
        assert_eq!(
            out,
            mono(&sensor, &src, &w),
            "{}: developed = mixed",
            preset.name()
        );
        patches_hold(preset.name(), &w, &out, width).unwrap();
    }
    let measured = centres(width, |w| {
        developed(&sensor, &src, *w, &o).expect("develops")
    });
    patch_ordering_holds(&measured).unwrap();
    // On a warped, cropped, rotated fixture, every preset's developed mix is
    // the mono develop of its mixed plane (SPEC-093's oracle).
    let (warped, wsrc) = odd_warped();
    for orientation in [1, 6] {
        let mut s = warped.clone();
        s.orientation = Some(orientation);
        for framing in [Framing::StandardCrop, Framing::FullActiveArea] {
            let o = options(framing, true, 1.0);
            for preset in FilterPreset::ALL {
                let w = preset.weights();
                let expected = oracle_of_mixed(&s, &mixed_plane(&s, &wsrc, &w), &o);
                let actual = developed(&s, &wsrc, w, &o);
                assert_eq!(
                    format!("{actual:?}"),
                    format!("{expected:?}"),
                    "{} orientation {orientation} {framing:?}",
                    preset.name()
                );
                assert!(actual.is_ok());
            }
        }
    }
}

#[test]
fn ac7_red_proof_each_check_fails_on_a_perturbation() {
    let good = library_table();
    // Controls: the honest table passes every check.
    pins_hold(&good).unwrap();
    rule_holds(&good, &decided_rule()).unwrap();
    ordering_holds(&good).unwrap();
    for (name, w) in &good {
        well_formed(name, w).unwrap();
    }

    // (a) A value moved by one: the pin fails, and the sum fails.
    let mut moved = good.clone();
    moved[3].1[0].num += 1;
    assert!(
        pins_hold(&moved).is_err(),
        "a moved numerator passes the pins"
    );
    assert!(
        well_formed("Red", &moved[3].1).is_err(),
        "a moved numerator still sums to one"
    );
    assert!(
        rule_holds(&moved, &decided_rule()).is_err(),
        "a moved numerator matches the rule"
    );

    // (b) The same values in another form (not lowest terms): the frozen form
    // is pinned, not only the value.
    let mut scaled = good.clone();
    scaled[2].1 = scaled[2].1.map(|x| r(x.num * 2, x.den * 2));
    assert!(
        pins_hold(&scaled).is_err(),
        "a rescaled form passes the pins"
    );
    assert!(
        well_formed("Orange", &scaled[2].1).is_err(),
        "a rescaled form is lowest terms"
    );

    // (c) A negative weight (still summing to one).
    let negative = [r(-1, 10), r(8, 10), r(3, 10)];
    assert!(
        well_formed("negative", &negative).is_err(),
        "a negative weight passes"
    );

    // (d) Two presets swapped: the pins and the ordering fail.
    let mut swapped = good.clone();
    let (orange, red) = (swapped[2].1, swapped[3].1);
    swapped[2].1 = red;
    swapped[3].1 = orange;
    assert!(
        pins_hold(&swapped).is_err(),
        "swapped presets pass the pins"
    );
    assert!(
        ordering_holds(&swapped).is_err(),
        "swapped presets keep the ordering"
    );

    // (e) The rule perturbed: a cut-on moved, a band edge moved, the luminance
    // row replaced. Each derives a different table.
    let mut cut_on = decided_rule();
    cut_on.windows[0].1 = 500;
    assert!(
        rule_holds(&good, &cut_on).is_err(),
        "Yellow at 500 nm derives the same table"
    );
    // (No window ends inside the red band, so its lower edge alone cannot
    // move the table; the green band's can.)
    let mut edge = decided_rule();
    edge.bands[1].0 = 510;
    assert!(
        rule_holds(&good, &edge).is_err(),
        "a green band from 510 nm derives the same table"
    );
    let mut flat = decided_rule();
    flat.luminance = [r(1, 3), r(1, 3), r(1, 3)];
    assert!(
        rule_holds(&good, &flat).is_err(),
        "an equal-weight row derives the same table"
    );

    // (f) The patch oracle: a weight set that sums to one but is not the
    // preset (Red's red and green exchanged) fails the analytic patches, and
    // the measured ordering fails when Orange and Red trade places.
    let (sensor, src) = patch_fixture();
    let width = sensor.width;
    let red_w = FilterPreset::Red.weights();
    let wrong = [red_w[1], red_w[0], red_w[2]];
    patches_hold("Red", &red_w, &mono(&sensor, &src, &red_w), width).unwrap();
    assert!(
        patches_hold("Red", &red_w, &mono(&sensor, &src, &wrong), width).is_err(),
        "the analytic patches accept another weight set"
    );
    let mut measured = centres(width, |w| mono(&sensor, &src, w));
    patch_ordering_holds(&measured).unwrap();
    measured.swap(2, 3);
    assert!(
        patch_ordering_holds(&measured).is_err(),
        "the patch ordering survives a swap"
    );
}

#[test]
fn ac8_no_existing_output_moves() {
    // The presets are values passed through the shipped mixer: neither epoch
    // moves (DEC-103 item 6).
    assert_eq!(MONO_MIX_VERSION, "1");
    assert_eq!(DEVELOP_VERSION, "9");
}
