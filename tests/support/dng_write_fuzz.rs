//! The `dng_write` fuzz target's input format (`SPEC-061` §8): one byte string
//! decodes to a plane of at most 64×64 and every `WriteOptions` field, plus the
//! pixel budget. Shared by `fuzz/fuzz_targets/dng_write.rs` (which decodes)
//! and `examples/fuzz-seeds.rs` (which encodes the committed seeds), so the
//! two cannot drift.
//!
//! The decoder is total: every byte string, including the empty one, is a
//! case. Short input reads as zeros. Values are deliberately NOT clamped to
//! valid ranges (an active area may lie outside the plane, an orientation may
//! be 200), so the writer's refusals are reached as well as its successes.
//!
//! Layout, in order:
//!
//! | bytes | field |
//! |---|---|
//! | 1 | framing (`% 3`: full sensor, full active area, standard crop) |
//! | 1, 1 | width, height (`% 65`, so 0 reaches `EmptyPlane`) |
//! | 1 | flags: bit 0 active area, 1 crop, 2 repeat dim, 3/4/5 opcode list 1/2/3, 6 model, 7 drop one sample |
//! | 4 | active area top, left, bottom, right (if flagged) |
//! | 4 | crop x, y, width, height (if flagged) |
//! | 1 | orientation |
//! | 2 | repeat dim rows, cols (`% 4`; if flagged) |
//! | 1 + 2n | black level count (`% 5`), then each as `u16` LE |
//! | 2 | white level, `u16` LE |
//! | 1 + 4n | masked-area count (`% 3`), then each as four bytes |
//! | 2 | `max_pixels`, `u16` LE |
//! | 1 + n | each flagged opcode list: length, bytes |
//! | 1 + n | the model (if flagged): length, bytes |
//! | 2 | metadata flags (`SPEC-081`), `u16` LE: bit 0 EXIF block, 1 Exif IFD offset, 2 GPS IFD offset, 3 XMP, 4 to 11 the eight descriptive strings in tag order, 12 to 15 the four hints in tag order |
//! | 1 + n | the EXIF block (if flagged): length, bytes |
//! | 1, 1 | the Exif and GPS IFD offsets inside the block (each if flagged) |
//! | 1 + n | the XMP packet (if flagged): length, bytes |
//! | 1 + n | each flagged descriptive string: length, bytes |
//! | 2 | each flagged hint: numerator, denominator, as `i8` |
//! | 1 | preview flags (`SPEC-082`): bit 0 a preview, 1 gray (else YCbCr), 2 add 65536 to its height; and `SPEC-102`'s: bit 3 a CFA, 4 `ColorMatrix1`, 5 `AsShotNeutral`, 6 exact black levels; and `SPEC-103`'s: bit 7 the colour flags word below |
//! | 1 + n, 2, 2 | the preview (if flagged): JPEG length, bytes; width, height, `u16` LE |
//! | 1 | the CFA selector (if flagged): `% 5`, 0 to 3 the Bayer phases RGGB, BGGR, GRBG, GBRG over the default plane colour, 4 any other shape |
//! | 2, 1 + n, 1 + n | the other shape: repeat dim rows, cols (`% 5`); pattern length, bytes; plane-colour length, bytes |
//! | 1 + 2n | each flagged rational list, in the flags' order: count (`% 17`), then numerator, denominator as `i8` |
//! | 2 | colour flags (`SPEC-103`, if flagged), `u16` LE: bit 0 `ColorMatrix2`, 1/2 `CameraCalibration1/2`, 3 `AnalogBalance`, 4/5 `CalibrationIlluminant1/2`, 6 `CameraCalibrationSignature`, 7 `ProfileCalibrationSignature`, 8/9 `ForwardMatrix1/2` |
//! | 1 + 2n, 2 or 1 + n | each flagged colour tag, in the flags' order: a rational list as above; an illuminant, `u16` LE; a signature's length, bytes |
//! | 2 | raw-tag flags (`SPEC-104`, if the colour flags' bit 10 is set), `u16` LE: bit 0 `LinearizationTable`, 1 `DefaultScale`, 2 `BayerGreenSplit`, 3 `AntiAliasStrength`, 4 `ShadowScale`, 5 `BestQualityScale`, 6 `RawDataUniqueID`, 7 `NoiseProfile`, 8 `DefaultUserCrop` |
//! | 1 + 2n, 4, 4, 2, 2, 2, 16, 1 + 16n, 8 | each flagged raw-image tag, in the flags' order: the table's count, then each as `u16` LE; each rational's numerator, denominator as `i8`; the split, `u32` LE; the ID; the function count (`% 5`), then each scale and offset as `f64` bits, LE |
//! | rest | samples, `u16` LE, repeated to fill the plane |
#![allow(dead_code)]

use irradiance::dng::write::{CfaPattern, ExifBlock, JpegPreview, JpegPreviewColor};
use irradiance::dng::write::{Framing, WriteOptions};
use irradiance::ifd::{ActiveArea, DefaultCropOrigin, DefaultCropSize, NoiseFunction, Rational};

/// One decoded case, owning everything [`Case::options`] borrows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub framing: u8,
    pub width: u32,
    pub height: u32,
    pub samples: Vec<u16>,
    pub active_area: Option<[u8; 4]>,
    pub crop: Option<[u8; 4]>,
    pub orientation: u8,
    pub repeat_dim: Option<[u8; 2]>,
    pub black_level: Vec<u16>,
    pub white_level: u16,
    pub masked: Vec<[u8; 4]>,
    pub max_pixels: u16,
    pub lists: [Option<Vec<u8>>; 3],
    pub model: Option<Vec<u8>>,
    pub drop_one_sample: bool,
    /// The EXIF block's bytes (`SPEC-081`).
    pub exif_block: Option<Vec<u8>>,
    pub exif_ifd: Option<u8>,
    pub gps_ifd: Option<u8>,
    pub xmp: Option<Vec<u8>>,
    /// `Make`, `Model`, `Software`, `DateTime`, `Artist`, `Copyright`,
    /// `LocalizedCameraModel`, `CameraSerialNumber`.
    pub strings: [Option<Vec<u8>>; 8],
    /// `BaselineExposure`, `BaselineNoise`, `BaselineSharpness`,
    /// `LinearResponseLimit`, each as numerator and denominator.
    pub hints: [Option<[i8; 2]>; 4],
    /// The preview's JPEG bytes (`SPEC-082`); `None` writes no preview.
    pub preview: Option<Vec<u8>>,
    pub preview_width: u16,
    pub preview_height: u16,
    pub preview_gray: bool,
    /// Adds 65536 to the height, so the upper bound is reachable.
    pub preview_tall: bool,
    /// The CFA description (`SPEC-102`); `None` writes a mono plane.
    pub cfa: Option<CfaCase>,
    /// `None` and an empty list both leave the option empty.
    pub color_matrix_1: Option<Vec<[i8; 2]>>,
    pub as_shot_neutral: Option<Vec<[i8; 2]>>,
    pub black_level_exact: Option<Vec<[i8; 2]>>,
    /// `SPEC-103`'s ten colour options.
    pub colour: ColourCase,
    /// `SPEC-104`'s nine raw-image options.
    pub raw_tags: RawTagCase,
}

/// `DEC-111` item 2's nine options, owned. In the two lists, `None` and an
/// empty list both leave the option empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawTagCase {
    pub linearization_table: Option<Vec<u16>>,
    pub default_scale: Option<[[i8; 2]; 2]>,
    pub bayer_green_split: Option<u32>,
    /// `AntiAliasStrength`, `ShadowScale`, `BestQualityScale`.
    pub scales: [Option<[i8; 2]>; 3],
    pub raw_data_unique_id: Option<[u8; 16]>,
    /// Scale and offset of each function, as `f64` bits.
    pub noise_profile: Option<Vec<[u64; 2]>>,
    pub default_user_crop: Option<[[i8; 2]; 4]>,
}

/// `DEC-109` item 1's ten options, owned. In the lists, `None` and an empty
/// list both leave the option empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ColourCase {
    pub color_matrix_2: Option<Vec<[i8; 2]>>,
    /// `CameraCalibration1`, `CameraCalibration2`.
    pub calibrations: [Option<Vec<[i8; 2]>>; 2],
    pub analog_balance: Option<Vec<[i8; 2]>>,
    pub illuminants: [Option<u16>; 2],
    /// `CameraCalibrationSignature`, `ProfileCalibrationSignature`.
    pub signatures: [Option<Vec<u8>>; 2],
    pub forward_matrices: [Option<Vec<[i8; 2]>>; 2],
}

/// A `CfaPattern`'s fields, owned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CfaCase {
    /// Rows, cols, each below 5.
    pub repeat_dim: [u8; 2],
    pub pattern: Vec<u8>,
    pub plane_color: Vec<u8>,
}

/// The Bayer phases the CFA selector's values 0 to 3 name.
const PHASES: [[u8; 4]; 4] = [[0, 1, 1, 2], [2, 1, 1, 0], [1, 0, 2, 1], [1, 2, 0, 1]];

/// A 2×2 Bayer phase over the default plane colour.
pub fn bayer(phase: usize) -> CfaCase {
    CfaCase {
        repeat_dim: [2, 2],
        pattern: PHASES[phase].to_vec(),
        plane_color: vec![0, 1, 2],
    }
}

/// What [`Case::options`] borrows from: the widened values.
pub struct Owned {
    pub black_level: Vec<u32>,
    pub masked: Vec<ActiveArea>,
    pub model: Option<String>,
    pub strings: [Option<String>; 8],
    pub color_matrix_1: Vec<Rational>,
    pub as_shot_neutral: Vec<Rational>,
    pub black_level_exact: Vec<Rational>,
    pub color_matrix_2: Vec<Rational>,
    pub calibrations: [Vec<Rational>; 2],
    pub analog_balance: Vec<Rational>,
    pub signatures: [Option<String>; 2],
    pub forward_matrices: [Vec<Rational>; 2],
    pub noise_profile: Vec<NoiseFunction>,
}

/// An optional rational list, widened; absent is empty.
fn widen(list: &Option<Vec<[i8; 2]>>) -> Vec<Rational> {
    list.iter().flatten().map(|&v| rational(v)).collect()
}

fn rational([n, d]: [i8; 2]) -> Rational {
    Rational {
        num: i32::from(n),
        den: i32::from(d),
    }
}

fn rect(r: [u8; 4]) -> ActiveArea {
    ActiveArea {
        top: u32::from(r[0]),
        left: u32::from(r[1]),
        bottom: u32::from(r[2]),
        right: u32::from(r[3]),
    }
}

impl Case {
    pub fn framing(&self) -> Framing {
        match self.framing % 3 {
            0 => Framing::FullSensor,
            1 => Framing::FullActiveArea,
            _ => Framing::StandardCrop,
        }
    }

    pub fn owned(&self) -> Owned {
        Owned {
            black_level: self.black_level.iter().map(|&b| u32::from(b)).collect(),
            masked: self.masked.iter().copied().map(rect).collect(),
            model: self
                .model
                .as_ref()
                .map(|m| String::from_utf8_lossy(m).into_owned()),
            strings: self
                .strings
                .clone()
                .map(|s| s.as_ref().map(|b| String::from_utf8_lossy(b).into_owned())),
            color_matrix_1: widen(&self.color_matrix_1),
            as_shot_neutral: widen(&self.as_shot_neutral),
            black_level_exact: widen(&self.black_level_exact),
            color_matrix_2: widen(&self.colour.color_matrix_2),
            calibrations: self.colour.calibrations.each_ref().map(widen),
            analog_balance: widen(&self.colour.analog_balance),
            signatures: self
                .colour
                .signatures
                .each_ref()
                .map(|s| s.as_ref().map(|b| String::from_utf8_lossy(b).into_owned())),
            forward_matrices: self.colour.forward_matrices.each_ref().map(widen),
            noise_profile: self
                .raw_tags
                .noise_profile
                .iter()
                .flatten()
                .map(|&[scale, offset]| NoiseFunction {
                    scale: f64::from_bits(scale),
                    offset: f64::from_bits(offset),
                })
                .collect(),
        }
    }

    pub fn options<'a>(&'a self, owned: &'a Owned) -> WriteOptions<'a> {
        let mut o = WriteOptions::default();
        o.framing = self.framing();
        o.active_area = self.active_area.map(rect);
        o.default_crop = self.crop.map(|c| {
            (
                DefaultCropOrigin {
                    x: u32::from(c[0]),
                    y: u32::from(c[1]),
                },
                DefaultCropSize {
                    width: u32::from(c[2]),
                    height: u32::from(c[3]),
                },
            )
        });
        o.orientation = u16::from(self.orientation);
        o.black_level_repeat_dim = self
            .repeat_dim
            .map(|[r, c]| [u16::from(r % 4), u16::from(c % 4)]);
        o.black_level = &owned.black_level;
        o.white_level = u32::from(self.white_level);
        o.masked_areas = &owned.masked;
        o.opcode_list_1 = self.lists[0].as_deref();
        o.opcode_list_2 = self.lists[1].as_deref();
        o.opcode_list_3 = self.lists[2].as_deref();
        o.unique_camera_model = owned.model.as_deref();
        o.exif_block = self.exif_block.as_deref().map(|bytes| {
            let mut b = ExifBlock::default();
            b.bytes = bytes;
            b.exif_ifd = self.exif_ifd.map(u32::from);
            b.gps_ifd = self.gps_ifd.map(u32::from);
            b
        });
        o.xmp = self.xmp.as_deref();
        let [make, model, software, date_time, artist, copyright, localized, serial] =
            &owned.strings;
        o.make = make.as_deref();
        o.model = model.as_deref();
        o.software = software.as_deref();
        o.date_time = date_time.as_deref();
        o.artist = artist.as_deref();
        o.copyright = copyright.as_deref();
        o.localized_camera_model = localized.as_deref();
        o.camera_serial_number = serial.as_deref();
        let hint = |h: Option<[i8; 2]>| h.map(rational);
        o.baseline_exposure = hint(self.hints[0]);
        o.baseline_noise = hint(self.hints[1]);
        o.baseline_sharpness = hint(self.hints[2]);
        o.linear_response_limit = hint(self.hints[3]);
        o.preview = self.preview.as_deref().map(|jpeg| {
            let mut p = JpegPreview::default();
            p.jpeg = jpeg;
            p.width = u32::from(self.preview_width);
            p.height = u32::from(self.preview_height) + if self.preview_tall { 65536 } else { 0 };
            p.color = if self.preview_gray {
                JpegPreviewColor::Gray
            } else {
                JpegPreviewColor::YCbCr
            };
            p
        });
        o.cfa = self.cfa.as_ref().map(|c| {
            let mut p = CfaPattern::new(c.repeat_dim.map(u16::from), &c.pattern);
            p.plane_color = &c.plane_color;
            p
        });
        o.color_matrix_1 = &owned.color_matrix_1;
        o.as_shot_neutral = &owned.as_shot_neutral;
        o.black_level_exact = &owned.black_level_exact;
        o.color_matrix_2 = &owned.color_matrix_2;
        o.camera_calibration_1 = &owned.calibrations[0];
        o.camera_calibration_2 = &owned.calibrations[1];
        o.analog_balance = &owned.analog_balance;
        o.calibration_illuminant_1 = self.colour.illuminants[0];
        o.calibration_illuminant_2 = self.colour.illuminants[1];
        o.camera_calibration_signature = owned.signatures[0].as_deref();
        o.profile_calibration_signature = owned.signatures[1].as_deref();
        o.forward_matrix_1 = &owned.forward_matrices[0];
        o.forward_matrix_2 = &owned.forward_matrices[1];
        let raw = &self.raw_tags;
        o.linearization_table = raw.linearization_table.as_deref().unwrap_or(&[]);
        o.default_scale = raw.default_scale.map(|v| v.map(rational));
        o.bayer_green_split = raw.bayer_green_split;
        o.anti_alias_strength = hint(raw.scales[0]);
        o.shadow_scale = hint(raw.scales[1]);
        o.best_quality_scale = hint(raw.scales[2]);
        o.raw_data_unique_id = raw.raw_data_unique_id;
        o.noise_profile = &owned.noise_profile;
        o.default_user_crop = raw.default_user_crop.map(|v| v.map(rational));
        o
    }
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn u8(&mut self) -> u8 {
        let b = self.data.get(self.at).copied().unwrap_or(0);
        self.at = self.at.saturating_add(1);
        b
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.u8(), self.u8()])
    }
    fn four(&mut self) -> [u8; 4] {
        [self.u8(), self.u8(), self.u8(), self.u8()]
    }
    fn bytes(&mut self) -> Vec<u8> {
        let n = usize::from(self.u8());
        (0..n).map(|_| self.u8()).collect()
    }
    fn cfa(&mut self) -> CfaCase {
        match self.u8() % 5 {
            4 => CfaCase {
                repeat_dim: [self.u8() % 5, self.u8() % 5],
                pattern: self.bytes(),
                plane_color: self.bytes(),
            },
            phase => bayer(usize::from(phase)),
        }
    }
    fn rationals(&mut self) -> Vec<[i8; 2]> {
        let n = self.u8() % 17;
        (0..n).map(|_| [self.u8() as i8, self.u8() as i8]).collect()
    }
    fn array<const N: usize>(&mut self) -> [u8; N] {
        core::array::from_fn(|_| self.u8())
    }
    fn i8_pairs<const N: usize>(&mut self) -> [[i8; 2]; N] {
        core::array::from_fn(|_| [self.u8() as i8, self.u8() as i8])
    }
    fn colour(&mut self) -> (ColourCase, RawTagCase) {
        let flags = self.u16();
        let on = |n: u16| flags & (1 << n) != 0;
        let colour = ColourCase {
            color_matrix_2: on(0).then(|| self.rationals()),
            calibrations: [1, 2].map(|n| on(n).then(|| self.rationals())),
            analog_balance: on(3).then(|| self.rationals()),
            illuminants: [4, 5].map(|n| on(n).then(|| self.u16())),
            signatures: [6, 7].map(|n| on(n).then(|| self.bytes())),
            forward_matrices: [8, 9].map(|n| on(n).then(|| self.rationals())),
        };
        // SPEC-104: the word's next spare bit, which no earlier seed sets.
        let raw_tags = if on(10) {
            self.raw_tags()
        } else {
            RawTagCase::default()
        };
        (colour, raw_tags)
    }
    fn raw_tags(&mut self) -> RawTagCase {
        let flags = self.u16();
        let on = |n: u16| flags & (1 << n) != 0;
        RawTagCase {
            linearization_table: on(0).then(|| {
                let n = self.u8();
                (0..n).map(|_| self.u16()).collect()
            }),
            default_scale: on(1).then(|| self.i8_pairs()),
            bayer_green_split: on(2).then(|| u32::from_le_bytes(self.array())),
            scales: [3, 4, 5].map(|n| on(n).then(|| self.i8_pairs::<1>()[0])),
            raw_data_unique_id: on(6).then(|| self.array()),
            noise_profile: on(7).then(|| {
                let n = self.u8() % 5;
                (0..n)
                    .map(|_| [(); 2].map(|()| u64::from_le_bytes(self.array())))
                    .collect()
            }),
            default_user_crop: on(8).then(|| self.i8_pairs()),
        }
    }
    fn rest(&self) -> &[u8] {
        self.data.get(self.at..).unwrap_or(&[])
    }
}

/// Decode any byte string into a case.
pub fn decode(data: &[u8]) -> Case {
    let mut r = Reader { data, at: 0 };
    let framing = r.u8() % 3;
    let width = u32::from(r.u8() % 65);
    let height = u32::from(r.u8() % 65);
    let flags = r.u8();
    let bit = |n: u8| flags & (1 << n) != 0;
    let active_area = bit(0).then(|| r.four());
    let crop = bit(1).then(|| r.four());
    let orientation = r.u8();
    let repeat_dim = bit(2).then(|| [r.u8() % 4, r.u8() % 4]);
    let blacks = r.u8() % 5;
    let black_level = (0..blacks).map(|_| r.u16()).collect();
    let white_level = r.u16();
    let masks = r.u8() % 3;
    let masked = (0..masks).map(|_| r.four()).collect();
    let max_pixels = r.u16();
    let lists = [
        bit(3).then(|| r.bytes()),
        bit(4).then(|| r.bytes()),
        bit(5).then(|| r.bytes()),
    ];
    let model = bit(6).then(|| r.bytes());
    let drop_one_sample = bit(7);
    let meta = r.u16();
    let on = |n: u16| meta & (1 << n) != 0;
    let exif_block = on(0).then(|| r.bytes());
    let exif_ifd = on(1).then(|| r.u8());
    let gps_ifd = on(2).then(|| r.u8());
    let xmp = on(3).then(|| r.bytes());
    let strings = core::array::from_fn(|i| on(4 + i as u16).then(|| r.bytes()));
    let hints = core::array::from_fn(|i| on(12 + i as u16).then(|| [r.u8() as i8, r.u8() as i8]));
    let preview_flags = r.u8();
    let preview = (preview_flags & 1 != 0).then(|| r.bytes());
    let (preview_width, preview_height) = if preview.is_some() {
        (r.u16(), r.u16())
    } else {
        (0, 0)
    };
    let preview_gray = preview_flags & 2 != 0;
    let preview_tall = preview_flags & 4 != 0;
    // SPEC-102: the flags byte's spare bits, so every earlier seed decodes as
    // it did.
    let cfa = (preview_flags & 8 != 0).then(|| r.cfa());
    let color_matrix_1 = (preview_flags & 16 != 0).then(|| r.rationals());
    let as_shot_neutral = (preview_flags & 32 != 0).then(|| r.rationals());
    let black_level_exact = (preview_flags & 64 != 0).then(|| r.rationals());
    // SPEC-103: the byte's last spare bit, which no earlier seed sets.
    let (colour, raw_tags) = if preview_flags & 128 != 0 {
        r.colour()
    } else {
        Default::default()
    };

    let pixels = (width * height) as usize;
    let raw: Vec<u16> = r
        .rest()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| u16::from_le_bytes(c))
        .collect();
    let mut samples: Vec<u16> = (0..pixels)
        .map(|i| {
            if raw.is_empty() {
                (i as u16).wrapping_mul(257)
            } else {
                raw[i % raw.len()]
            }
        })
        .collect();
    if drop_one_sample {
        samples.pop();
    }
    Case {
        framing,
        width,
        height,
        samples,
        active_area,
        crop,
        orientation,
        repeat_dim,
        black_level,
        white_level,
        masked,
        max_pixels,
        lists,
        model,
        drop_one_sample,
        exif_block,
        exif_ifd,
        gps_ifd,
        xmp,
        strings,
        hints,
        preview,
        preview_width,
        preview_height,
        preview_gray,
        preview_tall,
        cfa,
        color_matrix_1,
        as_shot_neutral,
        black_level_exact,
        colour,
        raw_tags,
    }
}

/// Encode a case so that [`decode`] gives it back. `samples` are written once;
/// the decoder repeats them to fill the plane, so a seed can carry a short
/// pattern. Lists and the model are capped at 255 bytes.
pub fn encode(c: &Case) -> Vec<u8> {
    let mut out = vec![c.framing % 3, (c.width % 65) as u8, (c.height % 65) as u8];
    let mut flags = 0u8;
    for (n, on) in [
        c.active_area.is_some(),
        c.crop.is_some(),
        c.repeat_dim.is_some(),
        c.lists[0].is_some(),
        c.lists[1].is_some(),
        c.lists[2].is_some(),
        c.model.is_some(),
        c.drop_one_sample,
    ]
    .into_iter()
    .enumerate()
    {
        if on {
            flags |= 1 << n;
        }
    }
    out.push(flags);
    if let Some(a) = c.active_area {
        out.extend_from_slice(&a);
    }
    if let Some(a) = c.crop {
        out.extend_from_slice(&a);
    }
    out.push(c.orientation);
    if let Some(d) = c.repeat_dim {
        out.extend_from_slice(&d);
    }
    out.push(c.black_level.len() as u8);
    for b in &c.black_level {
        out.extend_from_slice(&b.to_le_bytes());
    }
    out.extend_from_slice(&c.white_level.to_le_bytes());
    out.push(c.masked.len() as u8);
    for m in &c.masked {
        out.extend_from_slice(m);
    }
    out.extend_from_slice(&c.max_pixels.to_le_bytes());
    for list in c.lists.iter().flatten() {
        out.push(list.len().min(255) as u8);
        out.extend_from_slice(&list[..list.len().min(255)]);
    }
    if let Some(m) = &c.model {
        out.push(m.len().min(255) as u8);
        out.extend_from_slice(&m[..m.len().min(255)]);
    }
    let mut meta = 0u16;
    let present = [
        c.exif_block.is_some(),
        c.exif_ifd.is_some(),
        c.gps_ifd.is_some(),
        c.xmp.is_some(),
    ]
    .into_iter()
    .chain(c.strings.iter().map(Option::is_some))
    .chain(c.hints.iter().map(Option::is_some));
    for (n, on) in present.enumerate() {
        if on {
            meta |= 1 << n;
        }
    }
    out.extend_from_slice(&meta.to_le_bytes());
    if let Some(b) = &c.exif_block {
        push_bytes(&mut out, b);
    }
    if let Some(o) = c.exif_ifd {
        out.push(o);
    }
    if let Some(o) = c.gps_ifd {
        out.push(o);
    }
    if let Some(x) = &c.xmp {
        push_bytes(&mut out, x);
    }
    for s in c.strings.iter().flatten() {
        push_bytes(&mut out, s);
    }
    for [n, d] in c.hints.iter().flatten() {
        out.push(*n as u8);
        out.push(*d as u8);
    }
    let has_colour_word = c.colour != ColourCase::default() || c.raw_tags != RawTagCase::default();
    let mut preview_flags = 0u8;
    for (n, on) in [
        c.preview.is_some(),
        c.preview_gray,
        c.preview_tall,
        c.cfa.is_some(),
        c.color_matrix_1.is_some(),
        c.as_shot_neutral.is_some(),
        c.black_level_exact.is_some(),
        has_colour_word,
    ]
    .into_iter()
    .enumerate()
    {
        if on {
            preview_flags |= 1 << n;
        }
    }
    out.push(preview_flags);
    if let Some(jpeg) = &c.preview {
        push_bytes(&mut out, jpeg);
        out.extend_from_slice(&c.preview_width.to_le_bytes());
        out.extend_from_slice(&c.preview_height.to_le_bytes());
    }
    if let Some(cfa) = &c.cfa {
        match (0..4u8).find(|&p| *cfa == bayer(usize::from(p))) {
            Some(phase) => out.push(phase),
            None => {
                out.push(4);
                out.extend_from_slice(&cfa.repeat_dim);
                push_bytes(&mut out, &cfa.pattern);
                push_bytes(&mut out, &cfa.plane_color);
            }
        }
    }
    for list in [&c.color_matrix_1, &c.as_shot_neutral, &c.black_level_exact]
        .into_iter()
        .flatten()
    {
        push_rationals(&mut out, list);
    }
    if has_colour_word {
        push_colour(&mut out, &c.colour, &c.raw_tags);
    }
    for s in &c.samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// A count byte (capped at 16) then that many numerator and denominator pairs.
fn push_rationals(out: &mut Vec<u8>, list: &[[i8; 2]]) {
    let kept = &list[..list.len().min(16)];
    out.push(kept.len() as u8);
    out.extend(kept.iter().flatten().map(|&v| v as u8));
}

/// The colour flags word and the flagged tags, as `Reader::colour` reads them.
fn push_colour(out: &mut Vec<u8>, c: &ColourCase, raw: &RawTagCase) {
    let present = [
        c.color_matrix_2.is_some(),
        c.calibrations[0].is_some(),
        c.calibrations[1].is_some(),
        c.analog_balance.is_some(),
        c.illuminants[0].is_some(),
        c.illuminants[1].is_some(),
        c.signatures[0].is_some(),
        c.signatures[1].is_some(),
        c.forward_matrices[0].is_some(),
        c.forward_matrices[1].is_some(),
        *raw != RawTagCase::default(),
    ];
    push_flags(out, &present);
    let before = [&c.color_matrix_2, &c.calibrations[0], &c.calibrations[1]];
    for list in before.into_iter().chain([&c.analog_balance]).flatten() {
        push_rationals(out, list);
    }
    for code in c.illuminants.iter().flatten() {
        out.extend_from_slice(&code.to_le_bytes());
    }
    for text in c.signatures.iter().flatten() {
        push_bytes(out, text);
    }
    for list in c.forward_matrices.iter().flatten() {
        push_rationals(out, list);
    }
    if *raw != RawTagCase::default() {
        push_raw_tags(out, raw);
    }
}

/// A `u16` LE flags word, the first of `present` in bit 0.
fn push_flags(out: &mut Vec<u8>, present: &[bool]) {
    let flags = (0u16..)
        .zip(present)
        .filter(|&(_, on)| *on)
        .fold(0u16, |flags, (n, _)| flags | 1 << n);
    out.extend_from_slice(&flags.to_le_bytes());
}

/// The raw-tag flags word and the flagged tags, as `Reader::raw_tags` reads
/// them. The table is capped at 255 entries and the noise profile at 4.
fn push_raw_tags(out: &mut Vec<u8>, c: &RawTagCase) {
    let present = [
        c.linearization_table.is_some(),
        c.default_scale.is_some(),
        c.bayer_green_split.is_some(),
        c.scales[0].is_some(),
        c.scales[1].is_some(),
        c.scales[2].is_some(),
        c.raw_data_unique_id.is_some(),
        c.noise_profile.is_some(),
        c.default_user_crop.is_some(),
    ];
    push_flags(out, &present);
    if let Some(table) = &c.linearization_table {
        let kept = &table[..table.len().min(255)];
        out.push(kept.len() as u8);
        out.extend(kept.iter().flat_map(|v| v.to_le_bytes()));
    }
    let bytes = |v: &[[i8; 2]]| -> Vec<u8> { v.iter().flatten().map(|&b| b as u8).collect() };
    if let Some(v) = &c.default_scale {
        out.extend(bytes(v));
    }
    if let Some(v) = c.bayer_green_split {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for v in c.scales.iter().flatten() {
        out.extend(bytes(&[*v]));
    }
    if let Some(id) = &c.raw_data_unique_id {
        out.extend_from_slice(id);
    }
    if let Some(functions) = &c.noise_profile {
        let kept = &functions[..functions.len().min(4)];
        out.push(kept.len() as u8);
        out.extend(kept.iter().flatten().flat_map(|v| v.to_le_bytes()));
    }
    if let Some(v) = &c.default_user_crop {
        out.extend(bytes(v));
    }
}

/// A length byte (capped at 255) then that many bytes.
fn push_bytes(out: &mut Vec<u8>, b: &[u8]) {
    out.push(b.len().min(255) as u8);
    out.extend_from_slice(&b[..b.len().min(255)]);
}

/// A valid baseline: a 16×12 plane with an active area and a crop, standard
/// crop, every level set, a model, a generous budget.
pub fn baseline() -> Case {
    Case {
        framing: 2,
        width: 16,
        height: 12,
        samples: (0..16u16).map(|i| i * 4099 + 7).collect(),
        active_area: Some([1, 2, 11, 14]),
        crop: Some([1, 1, 8, 6]),
        orientation: 1,
        repeat_dim: None,
        black_level: vec![64],
        white_level: 60000,
        masked: Vec::new(),
        max_pixels: 4096,
        lists: [None, None, None],
        model: Some(b"fuzz mono".to_vec()),
        drop_one_sample: false,
        exif_block: None,
        exif_ifd: None,
        gps_ifd: None,
        xmp: None,
        strings: Default::default(),
        hints: [None; 4],
        preview: None,
        preview_width: 0,
        preview_height: 0,
        preview_gray: false,
        preview_tall: false,
        cfa: None,
        color_matrix_1: None,
        as_shot_neutral: None,
        black_level_exact: None,
        colour: ColourCase::default(),
        raw_tags: RawTagCase::default(),
    }
}

/// [`baseline`] with every `SPEC-081` field set and valid: a 12-byte block
/// with an empty Exif IFD at 0 and an empty GPS IFD at 6 (count 0, next 0),
/// an XMP packet, the eight strings, the four hints.
pub fn with_all_metadata() -> Case {
    let mut c = baseline();
    c.exif_block = Some(vec![0; 12]);
    c.exif_ifd = Some(0);
    c.gps_ifd = Some(6);
    c.xmp = Some(b"<x:xmpmeta xmlns:x='adobe:ns:meta/'/>".to_vec());
    c.strings = [
        Some(b"Fuzz".to_vec()),
        Some(b"Mono".to_vec()),
        Some(b"irradiance".to_vec()),
        Some(b"2026:11:24 10:00:00".to_vec()),
        Some(Vec::new()),
        Some(b"    ".to_vec()),
        Some(b"Fuzz Mono".to_vec()),
        Some(b"0042".to_vec()),
    ];
    c.hints = [Some([-1, 2]), Some([3, 4]), Some([1, 1]), Some([9, 10])];
    c
}

/// [`with_all_metadata`] with a valid YCbCr preview (`SPEC-082`): a short
/// odd-length synthetic JPEG (`FF D8` … `FF D9`) declared 40×30.
pub fn with_preview() -> Case {
    let mut c = with_all_metadata();
    c.preview = Some(vec![0xFF, 0xD8, 1, 2, 3, 0xFF, 0xD9]);
    c.preview_width = 40;
    c.preview_height = 30;
    c
}

/// [`baseline`] as an RGGB plane with both colour tags (`SPEC-102`). The
/// baseline's active area starts at row 1, an odd origin.
pub fn with_cfa() -> Case {
    let mut c = baseline();
    c.cfa = Some(bayer(0));
    c.color_matrix_1 = Some(vec![
        [80, 100],
        [-20, 100],
        [-10, 100],
        [-40, 100],
        [120, 100],
        [20, 100],
        [-5, 100],
        [15, 100],
        [60, 100],
    ]);
    c.as_shot_neutral = Some(vec![[1, 2], [1, 1], [3, 5]]);
    c
}

/// [`with_cfa`] with all ten of `SPEC-103`'s colour tags, each pair's two
/// values different and one signature empty.
pub fn with_full_colour() -> Case {
    let diagonal = |a: i8, b: i8| {
        let (on, off) = ([1, 1], [0, 1]);
        vec![[a, 100], off, off, off, on, off, off, off, [b, 100]]
    };
    let rows = |v: [i8; 9]| v.map(|n| [n, 100]).to_vec();
    let mut c = with_cfa();
    c.colour = ColourCase {
        color_matrix_2: Some(rows([70, -15, -8, -45, 127, 17, -7, 18, 52])),
        calibrations: [Some(diagonal(102, 96)), Some(diagonal(99, 103))],
        analog_balance: Some(vec![[11, 10], [1, 1], [9, 10]]),
        illuminants: [Some(17), Some(21)],
        signatures: [Some(b"com.example".to_vec()), Some(Vec::new())],
        forward_matrices: [
            Some(rows([44, 40, 12, 23, 73, 4, 11, 0, 71])),
            Some(rows([38, 43, 15, 18, 77, 5, 7, 0, 76])),
        ],
    };
    c
}

/// [`with_cfa`] with all nine of `SPEC-104`'s raw-image tags, one noise
/// function per colour plane and no two values alike.
pub fn with_raw_tags() -> Case {
    let mut c = with_cfa();
    c.raw_tags = RawTagCase {
        linearization_table: Some(vec![0, 1000, 8000, 30000, 65535]),
        default_scale: Some([[3, 2], [1, 1]]),
        bayer_green_split: Some(500),
        scales: [Some([7, 10]), Some([4, 5]), Some([5, 4])],
        raw_data_unique_id: Some(core::array::from_fn(|i| 0xA0 + i as u8)),
        noise_profile: Some(
            [[2.5e-4, 1.5e-7], [1.25e-4, -0.0], [3.75e-4, 2.5e-7]]
                .map(|f: [f64; 2]| f.map(f64::to_bits))
                .to_vec(),
        ),
        default_user_crop: Some([[1, 4], [1, 8], [3, 4], [7, 8]]),
    };
    c
}

/// The two version tags `DEC-099` gives a write carrying `lists`, from a walk
/// of the opcode headers written here independently of the writer's (for the
/// `dng_write` target's property 5, `SPEC-118`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionRule {
    /// `DNGVersion`: the higher of 1.4.0.0 and `backward`.
    pub dng_version: [u8; 4],
    /// `DNGBackwardVersion`: the highest of 1.1.0.0, 1.3.0.0 with any list,
    /// and every mandatory opcode's version.
    pub backward: [u8; 4],
    /// Some mandatory opcode declares a version above 1.7.1.0.
    pub too_new: bool,
}

/// [`VersionRule`] for these lists, or `None` when a list's headers do not
/// add up to its length (DNG 1.7.1.0 ch. 7: a big-endian count, then per
/// opcode an id, version, flags and parameter size, and the parameters).
pub fn version_rule(lists: [Option<&[u8]>; 3]) -> Option<VersionRule> {
    const NEWEST_KNOWN: [u8; 4] = [1, 7, 1, 0];
    let mut backward = [1u8, 1, 0, 0];
    let mut too_new = false;
    for list in lists.into_iter().flatten() {
        backward = backward.max([1, 3, 0, 0]);
        let (count, mut rest) = list.split_first_chunk::<4>()?;
        for _ in 0..u32::from_be_bytes(*count) {
            let (header, after) = rest.split_first_chunk::<16>()?;
            let version: [u8; 4] = header[4..8].try_into().ok()?;
            let optional = header[11] & 1 == 1;
            let size = usize::try_from(u32::from_be_bytes(header[12..16].try_into().ok()?)).ok()?;
            rest = after.get(size..)?;
            // Arrays of bytes compare lexicographically, which is the
            // version order, tier by tier.
            if !optional {
                backward = backward.max(version);
                too_new |= version > NEWEST_KNOWN;
            }
        }
        if !rest.is_empty() {
            return None;
        }
    }
    Some(VersionRule {
        dng_version: backward.max([1, 4, 0, 0]),
        backward,
        too_new,
    })
}
