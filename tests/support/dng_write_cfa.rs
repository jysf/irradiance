//! `SPEC-102`'s synthetic CFA fixtures, shared by `tests/dng_write_cfa.rs`
//! (tier A) and `tests/dng_write_cfa_corpus.rs` (the tool oracles), and the
//! byte patches both red-proofs use; and `SPEC-103`'s, the full colour-tag set
//! and its pins, for `tests/dng_write_colour.rs` and its corpus sibling. All
//! own-work values (`DEC-003`). `SPEC-104`'s raw-image tags and pins are here
//! too, for `tests/dng_write_raw_tags.rs` and its corpus sibling.
#![allow(dead_code)]

use irradiance::dng::write::{write_to_vec, CfaPattern, Framing, WriteOptions};
use irradiance::ifd::{ActiveArea, DefaultCropOrigin, DefaultCropSize, NoiseFunction, Rational};

pub const BUDGET: usize = 1 << 24;
pub const MODEL: &str = "irradiance test mono";
pub const FRAMINGS: [Framing; 3] = [
    Framing::FullSensor,
    Framing::FullActiveArea,
    Framing::StandardCrop,
];

pub const RGGB: [u8; 4] = [0, 1, 1, 2];
pub const BGGR: [u8; 4] = [2, 1, 1, 0];
pub const GRBG: [u8; 4] = [1, 0, 2, 1];
pub const GBRG: [u8; 4] = [1, 2, 0, 1];
pub const PHASES: [[u8; 4]; 4] = [RGGB, BGGR, GRBG, GBRG];

pub const fn r(num: i32, den: i32) -> Rational {
    Rational { num, den }
}

pub const COLOR_MATRIX_1: [Rational; 9] = [
    r(8000, 10000),
    r(-2000, 10000),
    r(-1000, 10000),
    r(-4000, 10000),
    r(12000, 10000),
    r(2000, 10000),
    r(-500, 10000),
    r(1500, 10000),
    r(6000, 10000),
];
pub const AS_SHOT_NEUTRAL: [Rational; 3] = [r(5, 10), r(1, 1), r(6, 10)];

// SPEC-103's made-up colour set (its Implementation Context, "Pre-registered
// bytes"). Every pair differs, so a swapped pair always shows.
pub const COLOR_MATRIX_2: [Rational; 9] =
    per_10000([7000, -1500, -800, -4500, 12800, 1700, -700, 1800, 5200]);
pub const CAMERA_CALIBRATION_1: [Rational; 9] = per_10000([10200, 0, 0, 0, 10000, 0, 0, 0, 9600]);
pub const CAMERA_CALIBRATION_2: [Rational; 9] = per_10000([9900, 0, 0, 0, 10000, 0, 0, 0, 10300]);
pub const FORWARD_MATRIX_1: [Rational; 9] =
    per_10000([4382, 4012, 1249, 2312, 7320, 368, 1145, 6, 7100]);
pub const FORWARD_MATRIX_2: [Rational; 9] =
    per_10000([3811, 4327, 1505, 1819, 7717, 464, 658, 11, 7582]);
pub const ANALOG_BALANCE: [Rational; 3] = [r(11, 10), r(1, 1), r(9, 10)];
pub const SIGNATURE: &str = "com.example";

const fn per_10000(nums: [i32; 9]) -> [Rational; 9] {
    let mut out = [r(0, 10000); 9];
    let mut i = 0;
    while i < 9 {
        out[i].num = nums[i];
        i += 1;
    }
    out
}

pub const BLACK_EXACT: [Rational; 4] = [
    r(262_172, 256),
    r(262_224, 256),
    r(262_223, 256),
    r(262_178, 256),
];
pub const BLACK_LONG: [u32; 4] = [64, 65, 66, 67];

/// The 20×14 plane of the pins (`plane` in `tests/dng_write.rs`).
pub const PLANE_W: u32 = 20;
pub const PLANE_H: u32 = 14;

pub fn plane(width: u32, height: u32) -> Vec<u16> {
    (0..width * height)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 9) as u16 | 1)
        .collect()
}

pub fn area(top: u32, left: u32, bottom: u32, right: u32) -> ActiveArea {
    ActiveArea {
        top,
        left,
        bottom,
        right,
    }
}

/// `margin_area()` in `tests/dng_write.rs`: an odd left origin.
pub fn margin_area() -> ActiveArea {
    area(2, 3, 12, 17)
}

pub fn crop(x: u32, y: u32, width: u32, height: u32) -> (DefaultCropOrigin, DefaultCropSize) {
    (
        DefaultCropOrigin { x, y },
        DefaultCropSize { width, height },
    )
}

/// A valid CFA write: `pattern` with the default plane colour, both colour
/// tags, the model name.
pub fn cfa_options(pattern: &[u8]) -> WriteOptions<'_> {
    let mut o = WriteOptions::default();
    o.unique_camera_model = Some(MODEL);
    o.cfa = Some(CfaPattern::new([2, 2], pattern));
    o.color_matrix_1 = &COLOR_MATRIX_1;
    o.as_shot_neutral = &AS_SHOT_NEUTRAL;
    o
}

/// One pre-registered pin: name, options, MD5, length, whether its framing is
/// a whole-area one (four `dng_validate` padding warnings).
pub struct Pin {
    pub name: &'static str,
    pub options: WriteOptions<'static>,
    pub md5: &'static str,
    pub len: usize,
    pub whole_area: bool,
}

/// C1, C2 and C3 (`SPEC-102`, Implementation Context). The MD5s come from an
/// independent builder and are pre-registered: a miss is reported, the pin is
/// never edited.
pub fn pins() -> [Pin; 3] {
    let mut c1 = cfa_options(&RGGB);
    c1.framing = Framing::FullSensor;
    c1.active_area = Some(margin_area());
    c1.black_level_repeat_dim = Some([2, 2]);
    c1.black_level = &BLACK_LONG;
    c1.white_level = 60000;

    let mut c2 = cfa_options(&BGGR);
    c2.framing = Framing::StandardCrop;
    c2.active_area = Some(margin_area());
    c2.default_crop = Some(crop(2, 2, 10, 6));
    c2.black_level_repeat_dim = Some([2, 2]);
    c2.black_level_exact = &BLACK_EXACT;

    let mut c3 = cfa_options(&GBRG);
    c3.framing = Framing::FullActiveArea;
    c3.active_area = Some(margin_area());
    c3.orientation = 6;

    [
        Pin {
            name: "C1",
            options: c1,
            md5: "91840a53f769dd4e9990ca43a74835e5",
            len: 1064,
            whole_area: true,
        },
        Pin {
            name: "C2",
            options: c2,
            md5: "f8ac9a705dc55defa1fccfd4226afbce",
            len: 772,
            whole_area: false,
        },
        Pin {
            name: "C3",
            options: c3,
            md5: "fdb344a1b5b48e059837e338a3f1bc18",
            len: 716,
            whole_area: true,
        },
    ]
}

/// D1's ten colour tags, every one of `DEC-109` item 1's (`SPEC-103`).
pub fn set_full_colour(o: &mut WriteOptions<'_>) {
    o.color_matrix_2 = &COLOR_MATRIX_2;
    o.camera_calibration_1 = &CAMERA_CALIBRATION_1;
    o.camera_calibration_2 = &CAMERA_CALIBRATION_2;
    o.analog_balance = &ANALOG_BALANCE;
    o.calibration_illuminant_1 = Some(17);
    o.calibration_illuminant_2 = Some(21);
    o.camera_calibration_signature = Some(SIGNATURE);
    o.profile_calibration_signature = Some(SIGNATURE);
    o.forward_matrix_1 = &FORWARD_MATRIX_1;
    o.forward_matrix_2 = &FORWARD_MATRIX_2;
}

/// D1, D2 and D3 (`SPEC-103`, Implementation Context): C1, C2 and C3 plus
/// colour tags. Pre-registered from the independent builder, as [`pins`].
pub fn colour_pins() -> [Pin; 3] {
    let [mut d1, mut d2, mut d3] = pins();

    d1.name = "D1";
    set_full_colour(&mut d1.options);
    d1.md5 = "c56b68593fe41b6a9c0eb660c0959aaf";
    d1.len = 1592;

    d2.name = "D2";
    d2.options.color_matrix_2 = &COLOR_MATRIX_2;
    d2.options.calibration_illuminant_1 = Some(17);
    d2.options.calibration_illuminant_2 = Some(21);
    d2.options.camera_calibration_signature = Some("");
    d2.options.profile_calibration_signature = Some("abc");
    d2.md5 = "c5a4771dc0b1a4b1fa93ce5525bfc686";
    d2.len = 904;

    d3.name = "D3";
    d3.options.camera_calibration_1 = &CAMERA_CALIBRATION_1;
    d3.options.analog_balance = &ANALOG_BALANCE;
    d3.options.calibration_illuminant_1 = Some(21);
    d3.options.forward_matrix_1 = &FORWARD_MATRIX_2;
    d3.md5 = "2b9e5549293d80a4dd3e0b83a43acd0a";
    d3.len = 932;

    [d1, d2, d3]
}

// SPEC-104's made-up raw-image tags (its "Pre-registered bytes").
pub const fn noise(scale: f64, offset: f64) -> NoiseFunction {
    NoiseFunction { scale, offset }
}

pub const TABLE: [u16; 5] = [0, 1000, 8000, 30000, 65535];
pub const DEFAULT_SCALE: [Rational; 2] = [r(3, 2), r(1, 1)];
pub const ANTI_ALIAS_STRENGTH: Rational = r(7, 10);
pub const SHADOW_SCALE: Rational = r(4, 5);
pub const BEST_QUALITY_SCALE: Rational = r(5, 4);
/// `A0` to `AF`.
pub const UNIQUE_ID: [u8; 16] = [
    0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE, 0xAF,
];
pub const NOISE_1: [NoiseFunction; 1] = [noise(2.5e-4, 1.5e-7)];
pub const NOISE_3: [NoiseFunction; 3] = [
    noise(2.5e-4, 1.5e-7),
    noise(1.25e-4, 0.0),
    noise(3.75e-4, 2.5e-7),
];
pub const USER_CROP: [Rational; 4] = [r(1, 4), r(1, 8), r(3, 4), r(7, 8)];

/// A valid mono write: the mono pin's options (`tests/dng_write.rs`, oracle 2's
/// first output).
pub fn mono_options() -> WriteOptions<'static> {
    let mut o = WriteOptions::default();
    o.unique_camera_model = Some(MODEL);
    o.active_area = Some(margin_area());
    o
}

/// All nine of `DEC-111`'s options but `BayerGreenSplit`, which needs a CFA.
pub fn set_raw_tags(o: &mut WriteOptions<'_>) {
    o.linearization_table = &TABLE;
    o.default_scale = Some(DEFAULT_SCALE);
    o.anti_alias_strength = Some(ANTI_ALIAS_STRENGTH);
    o.shadow_scale = Some(SHADOW_SCALE);
    o.best_quality_scale = Some(BEST_QUALITY_SCALE);
    o.raw_data_unique_id = Some(UNIQUE_ID);
    o.noise_profile = &NOISE_1;
    o.default_user_crop = Some(USER_CROP);
}

/// E1, E2 and E3 (`SPEC-104`, Implementation Context): D1, C2 and the mono pin
/// plus raw-image tags. Pre-registered from the independent builder, as
/// [`pins`].
pub fn raw_tag_pins() -> [Pin; 3] {
    let [mut e1, ..] = colour_pins();
    e1.name = "E1";
    set_raw_tags(&mut e1.options);
    e1.options.linearization_table = &[];
    e1.options.bayer_green_split = Some(500);
    e1.options.noise_profile = &NOISE_3;
    // E1 is FullSensor, so its DefaultUserCrop must not be written.
    e1.md5 = "f96e19ae60246c61dd20c3ff2b8abd39";
    e1.len = 1780;

    let [_, mut e2, _] = pins();
    e2.name = "E2";
    e2.options.linearization_table = &TABLE;
    e2.options.bayer_green_split = Some(0);
    e2.options.noise_profile = &NOISE_1;
    e2.options.default_user_crop = Some(USER_CROP);
    e2.md5 = "f20526eaf79c93419efb62d00c95c033";
    e2.len = 878;

    let mut o = mono_options();
    set_raw_tags(&mut o);
    o.linearization_table = &[0, 65535];
    o.anti_alias_strength = Some(r(0, 1));
    o.default_user_crop = Some([r(0, 1), r(0, 1), r(1, 1), r(1, 1)]);
    let e3 = Pin {
        name: "E3",
        options: o,
        md5: "341df5aca582bb8f7536c24a3b435730",
        len: 748,
        whole_area: false,
    };
    [e1, e2, e3]
}

pub fn write_pin(pin: &Pin) -> Vec<u8> {
    write_to_vec(
        &plane(PLANE_W, PLANE_H),
        PLANE_W,
        PLANE_H,
        &pin.options,
        BUDGET,
    )
    .unwrap_or_else(|e| panic!("{}: {e}", pin.name))
}

// ─────────────────────────────────────────────────────────────────────────────
// Patching a written little-endian file, by its bytes alone
// ─────────────────────────────────────────────────────────────────────────────

fn le16(file: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes([file[at], file[at + 1]]))
}

fn le32(file: &[u8], at: usize) -> usize {
    u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize
}

/// The byte offset of `tag`'s 12-byte entry in IFD0.
fn entry_at(file: &[u8], tag: u16) -> usize {
    let ifd = le32(file, 4);
    (0..le16(file, ifd))
        .map(|i| ifd + 2 + i * 12)
        .find(|&at| le16(file, at) == usize::from(tag))
        .unwrap_or_else(|| panic!("tag {tag} is in IFD0"))
}

/// `file` with `tag`'s entry taken out of IFD0. Every offset stays valid: the
/// later entries and the next-IFD word move down 12 bytes inside the IFD and
/// the freed bytes become 0.
pub fn without_tag(file: &[u8], tag: u16) -> Vec<u8> {
    let mut out = file.to_vec();
    let ifd = le32(file, 4);
    let count = le16(file, ifd);
    let at = entry_at(file, tag);
    let end = ifd + 2 + count * 12 + 4;
    out.copy_within(at + 12..end, at);
    out[end - 12..end].fill(0);
    out[ifd..ifd + 2].copy_from_slice(&(count as u16 - 1).to_le_bytes());
    out
}

/// `file` with `tag`'s value bytes replaced, inline or out of line.
pub fn with_value(file: &[u8], tag: u16, value: &[u8]) -> Vec<u8> {
    let mut out = file.to_vec();
    let at = entry_at(file, tag) + 8;
    let at = if value.len() > 4 { le32(file, at) } else { at };
    out[at..at + value.len()].copy_from_slice(value);
    out
}
