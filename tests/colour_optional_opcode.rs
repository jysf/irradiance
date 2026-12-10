//! `SPEC-126` AC1 to AC10 (`DEC-104`): every colour-family entry skips an
//! optional opcode whose parameter block cannot be read, never reads an
//! optional opcode it does not apply, and still refuses a mandatory malformed
//! one, a broken list and every file the mono develop refuses.
//!
//! **No numeric tolerance anywhere**: every comparison is exact equality of
//! output bits, or of the `Debug` form of an error (pre-registered; a measured
//! difference is a failure, never a bound to widen).
//!
//! The scene is a 24x20 RGGB mosaic, `v(x, y) = 1000 + 37x + 53y +
//! [0, 9000, 9000, 20000][slot]`, with four photosites set to 4000 so a
//! `FixBadPixelsConstant` of 4000 changes the output. Expected values are never
//! made by the code under test: each is the SAME entry's output on a different
//! file, built through the same container read (`base` with no lists,
//! `fbpc4000`, `warp_mand`), or an error's `Debug` form. The mono column of
//! the spec's table was measured at design on `main` at ce79dba, and three of
//! its outputs are pinned below as literals.
//!
//! **Tier A**: synthetic fixtures, no corpus.

#[path = "support/opcode.rs"]
mod opcode_support;
#[path = "support/tiff.rs"]
mod tiff;

use irradiance::color::{
    develop_color_f32_into, develop_color_f32_into_threaded, develop_color_into,
    develop_color_into_threaded, mono_mix_plane_into, mono_mix_plane_rows_into,
    srgb_linear_plane_f32_into, srgb_linear_plane_into, srgb_linear_plane_rows_f32_into,
    srgb_linear_plane_rows_into,
};
use irradiance::develop::{
    develop_into, develop_with_into, develop_with_into_threaded, develop_with_scratch_into,
    output_dimensions, scratch_len, DevelopOptions,
};
use irradiance::ifd::{Container, Rational, Sensor};
use irradiance::opcode::{
    parse_fix_bad_pixels_constant, parse_opcode_list, parse_warp_rectilinear, sensor_geometry_warp,
};
use irradiance::plane::unpack_into;
use irradiance::Error;

use opcode_support::{opcode_list, raw_opcode, warp_rectilinear_params};
use tiff::Order;

const W: u32 = 24;
const H: u32 = 20;
const MANDATORY: u32 = 0;
const OPTIONAL: u32 = 1;
/// Flags words with bit 1 set: bit 0 alone decides optional (`FU-3`).
const FLAGS_OPTIONAL_PLUS_BIT_1: u32 = 3;
const FLAGS_BIT_1_ONLY: u32 = 2;
const VERSION: u32 = 0x0103_0000;
const ID_WARP: u32 = 1;
const ID_FBPC: u32 = 4;
const ID_GAIN_MAP: u32 = 9;

type Lists = [Option<Vec<u8>>; 3];

// ─────────────────────────────────────────────────────────────────────────────
// Fixtures
// ─────────────────────────────────────────────────────────────────────────────

fn mosaic() -> Vec<u16> {
    let mut m: Vec<u16> = (0..H)
        .flat_map(|y| {
            (0..W).map(move |x| {
                let slot = ((y & 1) * 2 + (x & 1)) as usize;
                (1000 + 37 * x + 53 * y + [0, 9000, 9000, 20000][slot]) as u16
            })
        })
        .collect();
    for (x, y) in [(6u32, 6u32), (13, 10), (12, 14), (7, 7)] {
        m[(y * W + x) as usize] = 4000;
    }
    m
}

/// The fixture's bytes with `lists`, through the real container read.
fn file_bytes(lists: &Lists, cfa: bool) -> Vec<u8> {
    let refs = [
        lists[0].as_deref(),
        lists[1].as_deref(),
        lists[2].as_deref(),
    ];
    tiff::dng_16bit_with_opcode_lists(Order::Little, cfa, W, H, &mosaic(), refs)
}

/// Parse `data` and unpack it; a colour file gets the calibration the colour
/// develop needs.
fn sensor_from(data: &[u8], cfa: bool) -> (Sensor, Vec<u16>) {
    let container = Container::parse(data).expect("fixture parses");
    let mut sensor = container.sensor().expect("fixture has a sensor IFD");
    let mut plane = vec![0u16; (W * H) as usize];
    unpack_into(&sensor, container.byte_order(), data, &mut plane).expect("fixture unpacks");
    if cfa {
        sensor.forward_matrix_1 = Some(
            [
                [60000, 30000, 6422],
                [20000, 70000, 10000],
                [10000, 10000, 62521],
            ]
            .iter()
            .flatten()
            .map(|&num| Rational { num, den: 100000 })
            .collect(),
        );
        sensor.as_shot_neutral = Some(vec![
            Rational { num: 1, den: 2 },
            Rational { num: 1, den: 1 },
            Rational { num: 1, den: 2 },
        ]);
    }
    (sensor, plane)
}

fn colour_file(lists: &Lists) -> (Sensor, Vec<u16>) {
    sensor_from(&file_bytes(lists, true), true)
}

fn mono_file(lists: &Lists) -> (Sensor, Vec<u16>) {
    sensor_from(&file_bytes(lists, false), false)
}

fn none() -> Lists {
    [None, None, None]
}
fn l1(ops: &[Vec<u8>]) -> Lists {
    [Some(opcode_list(ops)), None, None]
}
fn l2(ops: &[Vec<u8>]) -> Lists {
    [None, Some(opcode_list(ops)), None]
}
fn l3(ops: &[Vec<u8>]) -> Lists {
    [None, None, Some(opcode_list(ops))]
}

fn fbpc(constant: u32, flags: u32) -> Vec<u8> {
    let mut p = constant.to_be_bytes().to_vec();
    p.extend_from_slice(&0u32.to_be_bytes());
    raw_opcode(ID_FBPC, VERSION, flags, &p)
}
/// An opcode of `id` whose parameter block is `len` zero bytes.
fn short(id: u32, len: usize, flags: u32) -> Vec<u8> {
    raw_opcode(id, VERSION, flags, &vec![0u8; len])
}
fn unknown(flags: u32) -> Vec<u8> {
    raw_opcode(999, VERSION, flags, &[1, 2, 3])
}
/// A well-formed radial warp, `n` coefficient sets, first coefficient `k1`.
fn warp(k1: f64, kt: [f64; 2], n: u32, flags: u32) -> Vec<u8> {
    raw_opcode(
        ID_WARP,
        VERSION,
        flags,
        &warp_rectilinear_params([k1, 0.0, 0.0, 0.0], kt, 0.5, 0.5, n),
    )
}
fn good_warp(flags: u32) -> Vec<u8> {
    warp(0.02, [0.0, 0.0], 1, flags)
}

// ─────────────────────────────────────────────────────────────────────────────
// Entries
// ─────────────────────────────────────────────────────────────────────────────

/// The colour family: every public entry that resolves `OpcodeList1` or
/// `OpcodeList3` through it. Each is its own door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entry {
    Colour,
    ColourF32,
    ColourThreaded,
    ColourF32Threaded,
    Plane,
    PlaneF32,
    PlaneRows,
    PlaneRowsF32,
    MixPlane,
    MixPlaneRows,
    DevelopedMix,
    DevelopedMixScratch,
    DevelopedMixThreaded,
}

const ENTRIES: [Entry; 13] = [
    Entry::Colour,
    Entry::ColourF32,
    Entry::ColourThreaded,
    Entry::ColourF32Threaded,
    Entry::Plane,
    Entry::PlaneF32,
    Entry::PlaneRows,
    Entry::PlaneRowsF32,
    Entry::MixPlane,
    Entry::MixPlaneRows,
    Entry::DevelopedMix,
    Entry::DevelopedMixScratch,
    Entry::DevelopedMixThreaded,
];

impl Entry {
    /// The entries that apply a developed mix, so apply an optional warp.
    fn is_developed_mix(self) -> bool {
        matches!(
            self,
            Entry::DevelopedMix | Entry::DevelopedMixScratch | Entry::DevelopedMixThreaded
        )
    }
}

const MIX: [Rational; 3] = [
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

fn mix_options() -> DevelopOptions {
    let mut options = DevelopOptions::default();
    options.mono_mix = Some(MIX);
    options
}

fn developed_len(sensor: &Sensor, channels: usize) -> usize {
    let (w, h) = output_dimensions(sensor).expect("fixture geometry is valid");
    w as usize * h as usize * channels
}

/// Run `entry`; its output as `u32`s (an `f32` as its bits).
fn run(entry: Entry, sensor: &Sensor, src: &[u16]) -> Result<Vec<u32>, Error> {
    let plane = (W * H) as usize;
    let widen = |v: Vec<u16>| v.into_iter().map(u32::from).collect();
    let bits = |v: Vec<f32>| v.into_iter().map(f32::to_bits).collect();
    match entry {
        Entry::Colour => {
            let mut dst = vec![0u16; developed_len(sensor, 3)];
            develop_color_into(sensor, src, &mut dst).map(|()| widen(dst))
        }
        Entry::ColourF32 => {
            let mut dst = vec![0f32; developed_len(sensor, 3)];
            develop_color_f32_into(sensor, src, &mut dst).map(|()| bits(dst))
        }
        Entry::ColourThreaded => {
            let mut dst = vec![0u16; developed_len(sensor, 3)];
            develop_color_into_threaded(sensor, src, &mut dst, 3).map(|()| widen(dst))
        }
        Entry::ColourF32Threaded => {
            let mut dst = vec![0f32; developed_len(sensor, 3)];
            develop_color_f32_into_threaded(sensor, src, &mut dst, 3).map(|()| bits(dst))
        }
        Entry::Plane => {
            let mut dst = vec![0u16; plane * 3];
            srgb_linear_plane_into(sensor, src, &mut dst).map(|()| widen(dst))
        }
        Entry::PlaneF32 => {
            let mut dst = vec![0f32; plane * 3];
            srgb_linear_plane_f32_into(sensor, src, &mut dst).map(|()| bits(dst))
        }
        Entry::PlaneRows => {
            let mut dst = vec![0u16; plane * 3];
            srgb_linear_plane_rows_into(sensor, src, 0..H, &mut dst).map(|()| widen(dst))
        }
        Entry::PlaneRowsF32 => {
            let mut dst = vec![0f32; plane * 3];
            srgb_linear_plane_rows_f32_into(sensor, src, 0..H, &mut dst).map(|()| bits(dst))
        }
        Entry::MixPlane => {
            let mut dst = vec![0u16; plane];
            mono_mix_plane_into(sensor, src, &MIX, &mut dst).map(|()| widen(dst))
        }
        Entry::MixPlaneRows => {
            let mut dst = vec![0u16; plane];
            mono_mix_plane_rows_into(sensor, src, &MIX, 0..H, &mut dst).map(|()| widen(dst))
        }
        Entry::DevelopedMix => {
            let mut dst = vec![0u16; developed_len(sensor, 1)];
            develop_with_into(sensor, src, &mut dst, &mix_options()).map(|()| widen(dst))
        }
        Entry::DevelopedMixScratch => {
            let options = mix_options();
            let mut scratch = vec![0u16; scratch_len(sensor, &options)?];
            let mut dst = vec![0u16; developed_len(sensor, 1)];
            develop_with_scratch_into(sensor, src, &mut dst, &mut scratch, &options)
                .map(|()| widen(dst))
        }
        Entry::DevelopedMixThreaded => {
            let mut dst = vec![0u16; developed_len(sensor, 1)];
            develop_with_into_threaded(sensor, src, &mut dst, &mix_options(), 3)
                .map(|()| widen(dst))
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Expectations
// ─────────────────────────────────────────────────────────────────────────────

/// What a colour-family entry must return for a list.
#[derive(Debug, Clone, Copy)]
enum Want {
    /// The same entry's output on the file with no lists.
    Base,
    /// ... on the file whose `OpcodeList1` is one mandatory `Constant` 4000.
    Fbpc4000,
    /// ... on the file whose `OpcodeList3` is one mandatory good warp.
    WarpMand,
    /// An error whose `Debug` form starts with this text.
    Err(&'static str),
}

/// What the mono develop must return for the `LinearRaw` build of a list.
#[derive(Debug, Clone, Copy)]
enum Mono {
    Base,
    Fbpc4000,
    Warp,
    Err(&'static str),
}

struct Case {
    name: &'static str,
    lists: Lists,
    colour: Want,
    mono: Mono,
}

const MALFORMED_4: &str = "MalformedOpcodeParams { id: 4,";
const MALFORMED_9: &str = "MalformedOpcodeParams { id: 9,";
const MALFORMED_1: &str = "MalformedOpcodeParams { id: 1,";
const REQUIRED_1_4: &str = "UnsupportedRequiredOpcode { list: 1, id: 4 }";
const REQUIRED_1_9: &str = "UnsupportedRequiredOpcode { list: 1, id: 9 }";
const REQUIRED_1_1: &str = "UnsupportedRequiredOpcode { list: 1, id: 1 }";
const REQUIRED_3_1: &str = "UnsupportedRequiredOpcode { list: 3, id: 1 }";

fn case(name: &'static str, lists: Lists, colour: Want, mono: Mono) -> Case {
    Case {
        name,
        lists,
        colour,
        mono,
    }
}

/// `AC1`: an optional opcode nothing can read, alone in `OpcodeList1`.
fn ac1_cases() -> Vec<Case> {
    let nan_warp = || warp(f64::NAN, [0.0, 0.0], 1, OPTIONAL);
    vec![
        case(
            "l1 optional fbpc 7 bytes",
            l1(&[short(ID_FBPC, 7, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_4),
        ),
        case(
            "l1 optional fbpc 0 bytes",
            l1(&[short(ID_FBPC, 0, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_4),
        ),
        case(
            "l1 optional gain map 4 bytes",
            l1(&[short(ID_GAIN_MAP, 4, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_9),
        ),
        case(
            "l1 optional gain map zero pitch",
            l1(&[short(ID_GAIN_MAP, 76, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_9),
        ),
        case(
            "l1 optional warp 4 bytes",
            l1(&[short(ID_WARP, 4, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_1),
        ),
        case(
            "l1 optional warp NaN K1",
            l1(&[nan_warp()]),
            Want::Base,
            Mono::Err(MALFORMED_1),
        ),
        case(
            "l1 optional unknown id",
            l1(&[unknown(OPTIONAL)]),
            Want::Base,
            Mono::Base,
        ),
        // Only bit 0 of the flags word says optional; a word with bit 1 set as
        // well (3) is still optional (`FLAGS_OPTIONAL_PLUS_BIT_1`).
        case(
            "l1 optional fbpc 7 bytes, flags 3",
            l1(&[short(ID_FBPC, 7, FLAGS_OPTIONAL_PLUS_BIT_1)]),
            Want::Base,
            Mono::Err(MALFORMED_4),
        ),
        case(
            "l1 optional warp NaN K1, flags 3",
            l1(&[warp(f64::NAN, [0.0, 0.0], 1, FLAGS_OPTIONAL_PLUS_BIT_1)]),
            Want::Base,
            Mono::Err(MALFORMED_1),
        ),
        case(
            "l1 optional unknown id, flags 3",
            l1(&[unknown(FLAGS_OPTIONAL_PLUS_BIT_1)]),
            Want::Base,
            Mono::Base,
        ),
        case(
            "l1 optional fbpc 7 bytes at a newer DNG version",
            l1(&[raw_opcode(ID_FBPC, 0x0200_0000, OPTIONAL, &[0u8; 7])]),
            Want::Base,
            Mono::Base,
        ),
    ]
}

/// `AC2`: which instance is the first, and what is applied.
fn ac2_cases() -> Vec<Case> {
    vec![
        case(
            "l1 optional bad then optional good 4000",
            l1(&[short(ID_FBPC, 7, OPTIONAL), fbpc(4000, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_4),
        ),
        case(
            "l1 optional good 4000 then optional bad",
            l1(&[fbpc(4000, OPTIONAL), short(ID_FBPC, 7, OPTIONAL)]),
            Want::Fbpc4000,
            Mono::Err(MALFORMED_4),
        ),
        case(
            "l1 mandatory good 4000 then optional bad",
            l1(&[fbpc(4000, MANDATORY), short(ID_FBPC, 7, OPTIONAL)]),
            Want::Fbpc4000,
            Mono::Err(MALFORMED_4),
        ),
        case(
            "l1 optional bad then mandatory good",
            l1(&[short(ID_FBPC, 7, OPTIONAL), fbpc(4000, MANDATORY)]),
            Want::Err(REQUIRED_1_4),
            Mono::Err(REQUIRED_1_4),
        ),
        case(
            "l1 optional bad then mandatory bad",
            l1(&[short(ID_FBPC, 7, OPTIONAL), short(ID_FBPC, 7, MANDATORY)]),
            Want::Err(REQUIRED_1_4),
            Mono::Err(REQUIRED_1_4),
        ),
        case(
            "l1 optional good 4000",
            l1(&[fbpc(4000, OPTIONAL)]),
            Want::Fbpc4000,
            Mono::Fbpc4000,
        ),
        case(
            "l1 mandatory good 4000",
            l1(&[fbpc(4000, MANDATORY)]),
            Want::Fbpc4000,
            Mono::Fbpc4000,
        ),
    ]
}

/// `AC3`: a mandatory opcode is never skipped.
fn ac3_cases() -> Vec<Case> {
    vec![
        case(
            "l1 mandatory fbpc 7 bytes",
            l1(&[short(ID_FBPC, 7, MANDATORY)]),
            Want::Err(MALFORMED_4),
            Mono::Err(MALFORMED_4),
        ),
        case(
            "l1 mandatory gain map 4 bytes",
            l1(&[short(ID_GAIN_MAP, 4, MANDATORY)]),
            Want::Err(REQUIRED_1_9),
            Mono::Err(REQUIRED_1_9),
        ),
        case(
            "l1 mandatory warp 4 bytes",
            l1(&[short(ID_WARP, 4, MANDATORY)]),
            Want::Err(REQUIRED_1_1),
            Mono::Err(REQUIRED_1_1),
        ),
        // Bit 1 set and bit 0 clear (2) is mandatory, not optional.
        case(
            "l1 mandatory fbpc 7 bytes, flags 2",
            l1(&[short(ID_FBPC, 7, FLAGS_BIT_1_ONLY)]),
            Want::Err(MALFORMED_4),
            Mono::Err(MALFORMED_4),
        ),
    ]
}

/// A list of one optional 7-byte `FixBadPixelsConstant` cut off 3 bytes short.
fn cut_off_list() -> Vec<u8> {
    let mut bytes = opcode_list(&[short(ID_FBPC, 7, OPTIONAL)]);
    bytes.truncate(bytes.len() - 3);
    bytes
}

/// `AC4`: broken structure is never skipped.
fn ac4_cases() -> Vec<Case> {
    let mut count_past_entries = opcode_list(&[fbpc(4000, OPTIONAL)]);
    count_past_entries[3] = 2;
    let mut size_past_end = opcode_list(&[short(ID_FBPC, 7, OPTIONAL)]);
    size_past_end[16..20].copy_from_slice(&1000u32.to_be_bytes());
    vec![
        case(
            "l1 optional opcode cut off by the end of the list",
            [Some(cut_off_list()), None, None],
            Want::Err("Truncated"),
            Mono::Err("Truncated"),
        ),
        case(
            "l1 count past the entries after a good first fbpc",
            [Some(count_past_entries), None, None],
            Want::Err("Truncated"),
            Mono::Err("Truncated"),
        ),
        case(
            "l1 declared size past the end",
            [Some(size_past_end), None, None],
            Want::Err("Truncated"),
            Mono::Err("Truncated"),
        ),
        case(
            "l1 six-byte list",
            [Some(vec![0, 0, 0, 1, 0, 0]), None, None],
            Want::Err("Truncated"),
            Mono::Err("Truncated"),
        ),
        case(
            "l1 good optional fbpc then mandatory unknown id",
            l1(&[fbpc(4000, OPTIONAL), unknown(MANDATORY)]),
            Want::Err("UnsupportedMandatoryOpcode { id: 999 }"),
            Mono::Err("UnsupportedMandatoryOpcode { id: 999 }"),
        ),
    ]
}

/// `AC5`: `OpcodeList2` is unchanged.
fn ac5_cases() -> Vec<Case> {
    vec![
        case(
            "l2 optional gain map 4 bytes",
            l2(&[short(ID_GAIN_MAP, 4, OPTIONAL)]),
            Want::Err(MALFORMED_9),
            Mono::Err(MALFORMED_9),
        ),
        case(
            "l2 optional gain map zero pitch",
            l2(&[short(ID_GAIN_MAP, 76, OPTIONAL)]),
            Want::Err(MALFORMED_9),
            Mono::Err(MALFORMED_9),
        ),
        case(
            "l2 mandatory gain map 4 bytes",
            l2(&[short(ID_GAIN_MAP, 4, MANDATORY)]),
            Want::Err(MALFORMED_9),
            Mono::Err(MALFORMED_9),
        ),
        case(
            "l2 optional fbpc 7 bytes",
            l2(&[short(ID_FBPC, 7, OPTIONAL)]),
            Want::Base,
            Mono::Base,
        ),
        case(
            "l2 optional warp 4 bytes",
            l2(&[short(ID_WARP, 4, OPTIONAL)]),
            Want::Base,
            Mono::Base,
        ),
    ]
}

/// `AC6`: `OpcodeList3`.
fn ac6_cases() -> Vec<Case> {
    vec![
        case(
            "l3 optional warp 4 bytes",
            l3(&[short(ID_WARP, 4, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_1),
        ),
        case(
            "l3 optional warp NaN K1",
            l3(&[warp(f64::NAN, [0.0, 0.0], 1, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_1),
        ),
        case(
            "l3 optional warp N = 2 well sized",
            l3(&[warp(0.02, [0.0, 0.0], 2, OPTIONAL)]),
            Want::Base,
            Mono::Warp,
        ),
        case(
            "l3 optional bad warp then optional good warp",
            l3(&[short(ID_WARP, 4, OPTIONAL), good_warp(OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_1),
        ),
        case(
            "l3 optional fbpc 7 bytes",
            l3(&[short(ID_FBPC, 7, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_4),
        ),
        case(
            "l3 optional gain map 4 bytes",
            l3(&[short(ID_GAIN_MAP, 4, OPTIONAL)]),
            Want::Base,
            Mono::Err(MALFORMED_9),
        ),
        case(
            "l3 mandatory good warp",
            l3(&[good_warp(MANDATORY)]),
            Want::WarpMand,
            Mono::Warp,
        ),
        case(
            "l3 mandatory good warp then optional fbpc 7 bytes",
            l3(&[good_warp(MANDATORY), short(ID_FBPC, 7, OPTIONAL)]),
            Want::WarpMand,
            Mono::Err(MALFORMED_4),
        ),
        case(
            "l3 mandatory good warp then optional gain map 4 bytes",
            l3(&[good_warp(MANDATORY), short(ID_GAIN_MAP, 4, OPTIONAL)]),
            Want::WarpMand,
            Mono::Err(MALFORMED_9),
        ),
        case(
            "l3 mandatory good warp then optional bad warp",
            l3(&[good_warp(MANDATORY), short(ID_WARP, 4, OPTIONAL)]),
            Want::WarpMand,
            Mono::Err(MALFORMED_1),
        ),
        case(
            "l3 mandatory warp 4 bytes",
            l3(&[short(ID_WARP, 4, MANDATORY)]),
            Want::Err(MALFORMED_1),
            Mono::Err(MALFORMED_1),
        ),
        case(
            "l3 optional bad warp then mandatory good warp",
            l3(&[short(ID_WARP, 4, OPTIONAL), good_warp(MANDATORY)]),
            Want::Err(REQUIRED_3_1),
            Mono::Err(REQUIRED_3_1),
        ),
    ]
}

fn base_case() -> Case {
    case("no lists", none(), Want::Base, Mono::Base)
}

/// Every list the acceptance set is asserted over (`AC10`). The optional
/// well-formed warp with `kt` not 0 is left to `AC7`: the developed mix
/// refuses it where the other entries do not, exactly as at 0.3.0.
fn all_cases() -> Vec<Case> {
    let mut all = vec![base_case()];
    all.extend(ac1_cases());
    all.extend(ac2_cases());
    all.extend(ac3_cases());
    all.extend(ac4_cases());
    all.extend(ac5_cases());
    all.extend(ac6_cases());
    all
}

/// The same entry on the three reference files: no lists, a mandatory
/// `Constant` 4000, a mandatory good warp.
struct References {
    base: Vec<u32>,
    fbpc4000: Vec<u32>,
    warp_mand: Vec<u32>,
}

fn references(entry: Entry) -> References {
    let of = |lists: Lists| {
        let (sensor, src) = colour_file(&lists);
        run(entry, &sensor, &src).unwrap_or_else(|e| panic!("{entry:?} reference: {e:?}"))
    };
    References {
        base: of(none()),
        fbpc4000: of(l1(&[fbpc(4000, MANDATORY)])),
        warp_mand: of(l3(&[good_warp(MANDATORY)])),
    }
}

#[track_caller]
fn assert_entry(entry: Entry, name: &str, got: Result<Vec<u32>, Error>, want: Want) {
    let refs = references(entry);
    match want {
        Want::Err(prefix) => {
            let text = match &got {
                Ok(v) => format!("Ok({} samples)", v.len()),
                Err(e) => format!("{e:?}"),
            };
            assert!(
                got.is_err() && text.starts_with(prefix),
                "{entry:?} on `{name}`: expected an error starting `{prefix}`, got {text}"
            );
        }
        Want::Base | Want::Fbpc4000 | Want::WarpMand => {
            let reference = match want {
                Want::Base => &refs.base,
                Want::Fbpc4000 => &refs.fbpc4000,
                _ => &refs.warp_mand,
            };
            match got {
                Ok(out) => assert!(
                    &out == reference,
                    "{entry:?} on `{name}`: output differs from the {want:?} reference at {} samples",
                    out.iter().zip(reference).filter(|(a, b)| a != b).count()
                ),
                Err(e) => panic!("{entry:?} on `{name}`: expected the {want:?} output, got {e:?}"),
            }
        }
    }
}

fn check_colour(cases: &[Case]) {
    for c in cases {
        let (sensor, src) = colour_file(&c.lists);
        for entry in ENTRIES {
            assert_entry(entry, c.name, run(entry, &sensor, &src), c.colour);
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Reference sanity: the references differ, so equality to one means something
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn the_references_differ_so_each_comparison_can_fail() {
    for entry in ENTRIES {
        let r = references(entry);
        assert!(
            r.base != r.fbpc4000,
            "{entry:?}: Constant 4000 changed nothing"
        );
        // Only the entries that apply a warp see `warp_mand` differ from base.
        let applies_warp = matches!(
            entry,
            Entry::Colour | Entry::ColourF32 | Entry::ColourThreaded | Entry::ColourF32Threaded
        ) || entry.is_developed_mix();
        assert_eq!(
            r.base != r.warp_mand,
            applies_warp,
            "{entry:?}: the mandatory warp's effect is not what the table says"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC1 to AC6
// ─────────────────────────────────────────────────────────────────────────────

/// AC1: an optional opcode no reader can read is skipped in `OpcodeList1` on
/// every colour-family entry. Red before the fix: `MalformedOpcodeParams`.
#[test]
fn ac1_an_optional_opcode_that_cannot_be_read_is_skipped_in_list_1() {
    check_colour(&ac1_cases());
}

/// AC2: position decides which instance is the first. A skipped first instance
/// applies nothing and the next well-formed one does not take over; a later
/// malformed one is never read.
#[test]
fn ac2_a_skipped_instance_is_still_the_first() {
    check_colour(&ac2_cases());
    for entry in ENTRIES {
        let r = references(entry);
        // The fixtures distinguish the two readings (the 4000 scatter changes
        // the output), so "the next instance takes over" cannot pass as Base.
        assert!(r.base != r.fbpc4000, "{entry:?}");
        // And `[mandatory good, optional bad]` differs from base, so a lookup
        // that skips the whole list cannot pass as Fbpc4000.
        let (sensor, src) = colour_file(&l1(&[fbpc(4000, MANDATORY), short(ID_FBPC, 7, OPTIONAL)]));
        let got = run(entry, &sensor, &src);
        assert!(got.is_ok_and(|v| v != r.base), "{entry:?}");
    }
}

/// AC3: a mandatory opcode is never skipped, and a mandatory malformed
/// `FixBadPixelsConstant` still ranks before the CFA check.
#[test]
fn ac3_a_mandatory_malformed_opcode_is_still_refused_and_ranks_before_the_cfa() {
    check_colour(&ac3_cases());
    let (mut sensor, src) = colour_file(&l1(&[short(ID_FBPC, 7, MANDATORY)]));
    sensor.color_filter = None;
    for entry in ENTRIES {
        assert_entry(
            entry,
            "l1 mandatory fbpc 7 bytes, no CFA",
            run(entry, &sensor, &src),
            Want::Err(MALFORMED_4),
        );
    }
}

/// AC3 (`DEC-104` item 8): the skip produces no error at its rank, so an
/// optional malformed `FixBadPixelsConstant` on a sensor with no CFA reaches
/// the CFA check. Red before the fix: `MalformedOpcodeParams` ranked first.
#[test]
fn ac3_an_optional_malformed_opcode_with_no_cfa_reaches_the_cfa_check() {
    let (mut sensor, src) = colour_file(&l1(&[short(ID_FBPC, 7, OPTIONAL)]));
    sensor.color_filter = None;
    for entry in ENTRIES {
        assert_entry(
            entry,
            "l1 optional fbpc 7 bytes, no CFA",
            run(entry, &sensor, &src),
            Want::Err("NotAColorFilterArray"),
        );
    }
}

/// AC4: broken framing, an unreadable list and an unknown mandatory id are
/// never skipped. The cut-off opcode is optional and malformed, so skipping on
/// any error (rather than on `MalformedOpcodeParams`) is distinguished.
#[test]
fn ac4_broken_framing_an_unreadable_list_and_an_unknown_mandatory_are_still_refused() {
    check_colour(&ac4_cases());

    // A list tag that is present but unreadable: `UnreadableOpcodeList`.
    let lists = l1(&[short(ID_FBPC, 7, OPTIONAL)]);
    let mut data = file_bytes(&lists, true);
    let count = usize::from(u16::from_le_bytes([data[8], data[9]]));
    let mut patched = 0;
    for i in 0..count {
        let at = 10 + i * 12;
        if u16::from_le_bytes([data[at], data[at + 1]]) == 51008 {
            data[at + 8..at + 12].copy_from_slice(&0xFFFF_FF00u32.to_le_bytes());
            patched += 1;
        }
    }
    assert_eq!(patched, 1, "OpcodeList1's entry must exist exactly once");
    let (sensor, src) = sensor_from(&data, true);
    assert!(sensor.opcode_list_1.is_none() && sensor.malformed_tags.contains(&51008));
    for entry in ENTRIES {
        assert_entry(
            entry,
            "l1 unreadable",
            run(entry, &sensor, &src),
            Want::Err("UnreadableOpcodeList { list: 1 }"),
        );
    }
}

/// AC5: a `GainMap` in `OpcodeList2` is parsed and refused whatever its flags;
/// an optional `FixBadPixelsConstant` or warp there is skipped, as before.
#[test]
fn ac5_list_2_gain_maps_are_unchanged() {
    check_colour(&ac5_cases());
}

/// AC6: `OpcodeList3` on every colour-family entry. Red before the fix on the
/// sensor-geometry plane entries, the mixed planes and the developed mix.
#[test]
fn ac6_list_3_skips_what_it_does_not_apply_and_cannot_read() {
    let cases: Vec<Case> = ac6_cases()
        .into_iter()
        .filter(|c| !c.name.contains("bad warp then mandatory"))
        .collect();
    check_colour(&cases);
}

/// AC6: an optional malformed warp before a mandatory good one: the mandatory
/// one is not the first, so it is not applied, so it is refused.
#[test]
fn ac6_a_mandatory_bad_warp_and_a_later_good_one() {
    let wanted = [
        "l3 mandatory warp 4 bytes",
        "l3 optional bad warp then mandatory good warp",
    ];
    let cases: Vec<Case> = ac6_cases()
        .into_iter()
        .filter(|c| wanted.contains(&c.name))
        .collect();
    assert_eq!(cases.len(), 2);
    check_colour(&cases);
}

// ─────────────────────────────────────────────────────────────────────────────
// AC7: a warp that was read is applied or refused, never skipped
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac7_a_warp_that_was_read_is_applied_or_refused_not_skipped() {
    // Optional, well formed, `kt` not 0: the colour develop and the planes do
    // not apply it (base); the developed mix reads it and refuses it.
    let kt = l3(&[warp(0.02, [0.01, 0.0], 1, OPTIONAL)]);
    let (sensor, src) = colour_file(&kt);
    for entry in ENTRIES {
        let want = if entry.is_developed_mix() {
            Want::Err("UnsupportedWarpTangentialTerms")
        } else {
            Want::Base
        };
        assert_entry(
            entry,
            "l3 optional warp kt not 0",
            run(entry, &sensor, &src),
            want,
        );
    }

    // Optional, well formed, N = 1 and N = 3: applied on the developed mix,
    // and equal to the same warp mandatory's output there; base elsewhere.
    for (label, n) in [("N = 1", 1u32), ("N = 3", 3)] {
        let optional = l3(&[warp(0.02, [0.0, 0.0], n, OPTIONAL)]);
        let (sensor, src) = colour_file(&optional);
        let (mand_sensor, mand_src) = colour_file(&l3(&[good_warp(MANDATORY)]));
        for entry in ENTRIES {
            let got = run(entry, &sensor, &src);
            if entry.is_developed_mix() {
                let want = run(entry, &mand_sensor, &mand_src).expect("mandatory warp develops");
                let base = references(entry).base;
                assert!(want != base, "{entry:?}: the warp changed nothing");
                assert!(
                    got.as_ref().is_ok_and(|v| *v == want),
                    "{entry:?} on an optional good warp {label}: not applied like the mandatory one"
                );
            } else {
                assert_entry(entry, label, got, Want::Base);
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC8: the accessor follows the entries, the public parsers do not
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac8_the_accessor_follows_the_entries_and_the_public_parsers_do_not() {
    let n2 = |flags| warp(0.02, [0.0, 0.0], 2, flags);
    let nan = |flags| warp(f64::NAN, [0.0, 0.0], 1, flags);
    let skipped: Vec<(&str, Vec<Vec<u8>>)> = vec![
        ("4 bytes", vec![short(ID_WARP, 4, OPTIONAL)]),
        ("NaN K1", vec![nan(OPTIONAL)]),
        ("N = 2", vec![n2(OPTIONAL)]),
        (
            "bad then good",
            vec![short(ID_WARP, 4, OPTIONAL), good_warp(OPTIONAL)],
        ),
    ];
    let refused: Vec<(&str, Vec<Vec<u8>>)> = vec![
        ("4 bytes", vec![short(ID_WARP, 4, MANDATORY)]),
        ("NaN K1", vec![nan(MANDATORY)]),
        ("N = 2", vec![n2(MANDATORY)]),
        (
            "mandatory bad then optional good",
            vec![short(ID_WARP, 4, MANDATORY), good_warp(OPTIONAL)],
        ),
    ];
    for (name, ops) in &skipped {
        let (sensor, _) = colour_file(&l3(ops));
        assert!(
            matches!(sensor_geometry_warp(&sensor), Ok(None)),
            "optional first warp, {name}: the accessor must answer Ok(None), got {:?}",
            sensor_geometry_warp(&sensor).map(|w| w.is_some())
        );
    }
    for (name, ops) in &refused {
        let (sensor, _) = colour_file(&l3(ops));
        assert!(
            matches!(
                sensor_geometry_warp(&sensor),
                Err(Error::MalformedOpcodeParams { id: ID_WARP, .. })
            ),
            "mandatory first warp, {name}: the accessor must refuse it"
        );
    }
    for flags in [MANDATORY, OPTIONAL] {
        let (sensor, _) = colour_file(&l3(&[good_warp(flags)]));
        assert!(
            matches!(sensor_geometry_warp(&sensor), Ok(Some(_))),
            "a well-formed warp (flags {flags}) is described"
        );
    }

    // The public parsers are unchanged: each of these lists is still refused
    // by every one of them, optional or not.
    let strict = [
        opcode_list(&[short(ID_WARP, 4, OPTIONAL)]),
        opcode_list(&[short(ID_FBPC, 7, OPTIONAL)]),
        opcode_list(&[short(ID_GAIN_MAP, 4, OPTIONAL)]),
        opcode_list(&[short(ID_FBPC, 7, OPTIONAL), fbpc(4000, OPTIONAL)]),
        opcode_list(&[fbpc(4000, OPTIONAL), short(ID_FBPC, 7, OPTIONAL)]),
    ];
    for bytes in &strict {
        assert!(matches!(
            parse_opcode_list(bytes),
            Err(Error::MalformedOpcodeParams { .. })
        ));
        assert!(matches!(
            parse_warp_rectilinear(bytes),
            Err(Error::MalformedOpcodeParams { .. })
        ));
        assert!(matches!(
            parse_fix_bad_pixels_constant(bytes),
            Err(Error::MalformedOpcodeParams { .. })
        ));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC9: the mono develop is unchanged
// ─────────────────────────────────────────────────────────────────────────────

fn fnv(samples: &[u16]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for s in samples {
        for b in s.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

fn mono_out(lists: &Lists) -> Result<Vec<u16>, Error> {
    let (sensor, src) = mono_file(lists);
    let (w, h) = output_dimensions(&sensor).expect("fixture geometry is valid");
    let mut dst = vec![0u16; w as usize * h as usize];
    develop_into(&sensor, &src, &mut dst).map(|()| dst)
}

/// The mono develop returns exactly the mono column of the table, and the
/// pre-change digests pinned here (taken at design from `main` at ce79dba, and
/// re-derived at the build before this test was written) still hold.
#[test]
fn ac9_the_mono_develop_is_unchanged() {
    let base = mono_out(&none()).expect("base develops");
    let fbpc = mono_out(&l1(&[fbpc(4000, MANDATORY)])).expect("fbpc develops");
    let warp_ref = mono_out(&l3(&[good_warp(MANDATORY)])).expect("warp develops");
    assert_eq!(fnv(&base), 0x942c_9728_ac49_2c19, "mono base digest");
    assert_eq!(
        fnv(&fbpc),
        0xa852_8cf5_cf16_d806,
        "mono Constant 4000 digest"
    );
    assert_eq!(fnv(&warp_ref), 0xb8c3_9927_26c7_183f, "mono warp digest");
    let unknown_only = mono_out(&l1(&[unknown(OPTIONAL)])).expect("optional unknown develops");
    assert_eq!(fnv(&unknown_only), 0x942c_9728_ac49_2c19);

    for c in all_cases() {
        let got = mono_out(&c.lists);
        match (c.mono, got) {
            (Mono::Err(prefix), Err(e)) => assert!(
                format!("{e:?}").starts_with(prefix),
                "mono on `{}`: expected `{prefix}`, got {e:?}",
                c.name
            ),
            (Mono::Base, Ok(out)) => assert!(out == base, "mono on `{}`", c.name),
            (Mono::Fbpc4000, Ok(out)) => assert!(out == fbpc, "mono on `{}`", c.name),
            (Mono::Warp, Ok(out)) => assert!(out == warp_ref, "mono on `{}`", c.name),
            (want, got) => panic!(
                "mono on `{}`: expected {want:?}, got {:?}",
                c.name,
                got.map(|v| v.len())
            ),
        }
    }

    // An optional well-formed warp with kt not 0 is refused by the mono
    // develop, as at 0.3.0.
    let kt = mono_out(&l3(&[warp(0.02, [0.01, 0.0], 1, OPTIONAL)]));
    assert!(matches!(
        kt,
        Err(Error::UnsupportedWarpTangentialTerms { .. })
    ));

    // The mono develop with the developed-mix options absent is the same entry
    // as `develop_with_into` on default options.
    let (sensor, src) = mono_file(&l1(&[short(ID_FBPC, 7, OPTIONAL)]));
    let mut dst = vec![0u16; (W * H) as usize];
    assert!(matches!(
        develop_with_into(&sensor, &src, &mut dst, &DevelopOptions::default()),
        Err(Error::MalformedOpcodeParams { id: ID_FBPC, .. })
    ));
}

// ─────────────────────────────────────────────────────────────────────────────
// AC10: one acceptance set
// ─────────────────────────────────────────────────────────────────────────────

fn verdict(r: &Result<Vec<u32>, Error>) -> String {
    match r {
        Ok(_) => "accepted".to_owned(),
        Err(e) => format!("{e:?}"),
    }
}

#[test]
fn ac10_every_colour_entry_gives_the_same_answer_on_every_list_in_the_table() {
    for c in all_cases() {
        let (sensor, src) = colour_file(&c.lists);
        let answers: Vec<(Entry, String)> = ENTRIES
            .iter()
            .map(|&entry| (entry, verdict(&run(entry, &sensor, &src))))
            .collect();
        let first = &answers[0].1;
        for (entry, answer) in &answers {
            assert_eq!(
                answer, first,
                "`{}`: {entry:?} answers differently from {:?}",
                c.name, answers[0].0
            );
        }
    }
}

#[test]
fn ac10_scratch_len_agrees_with_the_develop_on_a_skipped_warp() {
    let options = mix_options();
    let (base_sensor, _) = colour_file(&none());
    let base_len = scratch_len(&base_sensor, &options).expect("base sizes");
    for (name, ops) in [
        ("4 bytes", vec![short(ID_WARP, 4, OPTIONAL)]),
        ("NaN K1", vec![warp(f64::NAN, [0.0, 0.0], 1, OPTIONAL)]),
        ("N = 2", vec![warp(0.02, [0.0, 0.0], 2, OPTIONAL)]),
    ] {
        let (sensor, src) = colour_file(&l3(&ops));
        let len = scratch_len(&sensor, &options)
            .unwrap_or_else(|e| panic!("scratch_len on an optional warp, {name}: {e:?}"));
        assert_eq!(len, base_len, "a skipped warp sizes as no warp ({name})");
        let mut scratch = vec![0u16; len];
        let mut dst = vec![0u16; developed_len(&sensor, 1)];
        develop_with_scratch_into(&sensor, &src, &mut dst, &mut scratch, &options)
            .unwrap_or_else(|e| panic!("develop on an optional warp, {name}: {e:?}"));
    }
}
