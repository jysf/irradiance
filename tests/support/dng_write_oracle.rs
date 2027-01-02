//! Oracle helpers shared by `tests/dng_write.rs` (tier A) and
//! `tests/dng_write_corpus.rs` (tier B) — `SPEC-061` §7 — and by their CFA
//! siblings `tests/dng_write_cfa.rs` and `tests/dng_write_cfa_corpus.rs`
//! (`SPEC-102`), `tests/dng_write_colour.rs` and its corpus sibling
//! (`SPEC-103`), and `tests/dng_write_raw_tags.rs` and its (`SPEC-104`).
//!
//! Oracle 1 (the round trip) is [`check_round_trip`]: parse the written file
//! with irradiance's own reader, unpack its plane, and compare samples and
//! every `Sensor` field `SPEC-061` §3/§4 fixes against [`Expected`], which is
//! derived from the inputs by the framing table, independently of the writer's
//! code. It returns the mismatches rather than asserting, so the red-proof
//! (oracle 3) can show it turning red.
#![allow(dead_code)]

use irradiance::dng::write::{CfaPattern, Framing, WriteOptions};
use irradiance::ifd::{
    ActiveArea, ByteOrder, Container, DefaultCropOrigin, DefaultCropSize, Ifd, NoiseFunction,
    Rational, Sensor,
};
use irradiance::plane::unpack_into;
use irradiance::Error;

/// Parse the file, pick its sensor, unpack it.
pub fn read_back(file: &[u8]) -> Result<(Sensor, Vec<u16>), Error> {
    let container = Container::parse(file)?;
    let sensor = container.sensor()?;
    let mut plane = vec![0u16; (sensor.width as usize) * (sensor.height as usize)];
    unpack_into(&sensor, container.byte_order(), file, &mut plane)?;
    Ok((sensor, plane))
}

/// The samples inside `area` of a row-major `width`-wide plane.
pub fn cut(samples: &[u16], width: u32, area: ActiveArea) -> Vec<u16> {
    let w = width as usize;
    let mut out = Vec::new();
    for row in area.top as usize..area.bottom as usize {
        let start = row * w;
        out.extend_from_slice(&samples[start + area.left as usize..start + area.right as usize]);
    }
    out
}

/// What the written file must read back as.
#[derive(Debug, Clone, PartialEq)]
pub struct Expected {
    pub width: u32,
    pub height: u32,
    pub samples: Vec<u16>,
    pub black_levels: Vec<u32>,
    pub black_level_repeat_dim: Option<[u32; 2]>,
    pub white_levels: Vec<u32>,
    pub active_area: Option<ActiveArea>,
    pub masked_areas: Vec<ActiveArea>,
    pub crop_origin: DefaultCropOrigin,
    pub crop_size: DefaultCropSize,
    pub orientation: u32,
    pub opcode_lists: [Option<Vec<u8>>; 3],
    /// `SPEC-102`: the CFA description and colour tags, `None`/empty when mono.
    pub color_filter: Option<ExpectedCfa>,
    pub black_levels_exact: Vec<Rational>,
    pub color_matrix_1: Option<Vec<Rational>>,
    pub as_shot_neutral: Option<Vec<Rational>>,
    // `SPEC-103`: DEC-109 item 1's ten tags, `None` when not given. An empty
    // signature is present and empty.
    pub color_matrix_2: Option<Vec<Rational>>,
    pub camera_calibration_1: Option<Vec<Rational>>,
    pub camera_calibration_2: Option<Vec<Rational>>,
    pub analog_balance: Option<Vec<Rational>>,
    pub calibration_illuminant_1: Option<u32>,
    pub calibration_illuminant_2: Option<u32>,
    pub camera_calibration_signature: Option<Vec<u8>>,
    pub profile_calibration_signature: Option<Vec<u8>>,
    pub forward_matrix_1: Option<Vec<Rational>>,
    pub forward_matrix_2: Option<Vec<Rational>>,
    /// `SPEC-104`: DEC-111 item 2's nine tags.
    pub raw_tags: RawTags,
}

/// The nine raw-image tags (`DEC-111` item 2) as the numbers in a file, or
/// `None` where it has no such tag. Rationals keep both parts unreduced and a
/// `DOUBLE` is its bits, so equality is exact.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawTags {
    pub linearization_table: Option<Vec<u16>>,
    pub default_scale: Option<Vec<[u32; 2]>>,
    pub bayer_green_split: Option<Vec<u32>>,
    pub anti_alias_strength: Option<Vec<[u32; 2]>>,
    pub shadow_scale: Option<Vec<[u32; 2]>>,
    pub best_quality_scale: Option<Vec<[u32; 2]>>,
    pub raw_data_unique_id: Option<Vec<u8>>,
    /// Scale then offset of each function.
    pub noise_profile: Option<Vec<[u64; 2]>>,
    pub default_user_crop: Option<Vec<[u32; 2]>>,
}

/// `tag`'s values in the first of `ifds` that carries it, as `N`-byte units in
/// little-endian order. An `Err` names a tag of another type than `DEC-111`'s.
fn units<const N: usize>(
    container: &Container<'_>,
    ifds: &[&Ifd],
    tag: u16,
    field_type: u16,
) -> Result<Option<Vec<[u8; N]>>, String> {
    let Some(entry) = ifds.iter().find_map(|ifd| ifd.entry(tag)) else {
        return Ok(None);
    };
    if entry.field_type() != field_type {
        return Err(format!("tag {tag} has type {}", entry.field_type()));
    }
    let bytes = container
        .payload(entry)
        .map_err(|e| format!("tag {tag}: {e}"))?;
    let mut out = bytes.as_chunks::<N>().0.to_vec();
    if container.byte_order() == ByteOrder::Big {
        out.iter_mut().for_each(|unit| unit.reverse());
    }
    Ok(Some(out))
}

/// The nine tags of `container`, each from the first of `ifds` that has it. An
/// `Err` names a tag of the wrong type, or a `NoiseProfile` with half a function.
pub fn read_raw_tags(container: &Container<'_>, ifds: &[&Ifd]) -> Result<RawTags, String> {
    const BYTE: u16 = 1;
    const SHORT: u16 = 3;
    const LONG: u16 = 4;
    const RATIONAL: u16 = 5;
    const DOUBLE: u16 = 12;
    // A RATIONAL is two LONGs, each in the file's byte order.
    let longs = |tag, field_type| -> Result<Option<Vec<u32>>, String> {
        Ok(units::<4>(container, ifds, tag, field_type)?
            .map(|v| v.into_iter().map(u32::from_le_bytes).collect()))
    };
    let rationals = |tag| -> Result<Option<Vec<[u32; 2]>>, String> {
        Ok(longs(tag, RATIONAL)?.map(|v| v.as_chunks::<2>().0.to_vec()))
    };
    let noise_profile = match units::<8>(container, ifds, 51041, DOUBLE)? {
        Some(v) => {
            let bits: Vec<u64> = v.into_iter().map(u64::from_le_bytes).collect();
            let (functions, rest) = bits.as_chunks::<2>();
            if !rest.is_empty() {
                return Err(format!("tag 51041 has an odd count, {}", bits.len()));
            }
            Some(functions.to_vec())
        }
        None => None,
    };
    Ok(RawTags {
        linearization_table: units::<2>(container, ifds, 50712, SHORT)?
            .map(|v| v.into_iter().map(u16::from_le_bytes).collect()),
        default_scale: rationals(50718)?,
        bayer_green_split: longs(50733, LONG)?,
        anti_alias_strength: rationals(50738)?,
        shadow_scale: rationals(50739)?,
        best_quality_scale: rationals(50780)?,
        raw_data_unique_id: units::<1>(container, ifds, 50781, BYTE)?
            .map(|v| v.into_iter().flatten().collect()),
        noise_profile,
        default_user_crop: rationals(51125)?,
    })
}

/// The nine tags of a written file, whose raw IFD is IFD0.
pub fn read_written_raw_tags(file: &[u8]) -> Result<RawTags, String> {
    let container = Container::parse(file).map_err(|e| e.to_string())?;
    let ifd0 = container.ifd0().ok_or("no IFD0")?;
    read_raw_tags(&container, &[ifd0])
}

impl RawTags {
    /// The names of the tags `self` and `want` do not hold alike.
    pub fn differences(&self, want: &RawTags) -> Vec<&'static str> {
        let mut bad = Vec::new();
        macro_rules! same {
            ($($field:ident),* $(,)?) => {
                $(if self.$field != want.$field {
                    bad.push(stringify!($field));
                })*
            };
        }
        same!(
            linearization_table,
            default_scale,
            bayer_green_split,
            anti_alias_strength,
            shadow_scale,
            best_quality_scale,
            raw_data_unique_id,
            noise_profile,
            default_user_crop,
        );
        bad
    }

    /// The tag numbers present, ascending.
    pub fn present(&self) -> Vec<u16> {
        [
            (50712, self.linearization_table.is_some()),
            (50718, self.default_scale.is_some()),
            (50733, self.bayer_green_split.is_some()),
            (50738, self.anti_alias_strength.is_some()),
            (50739, self.shadow_scale.is_some()),
            (50780, self.best_quality_scale.is_some()),
            (50781, self.raw_data_unique_id.is_some()),
            (51041, self.noise_profile.is_some()),
            (51125, self.default_user_crop.is_some()),
        ]
        .into_iter()
        .filter_map(|(tag, on)| on.then_some(tag))
        .collect()
    }

    /// What the writer must write for these options, by `DEC-111`'s table.
    fn expected(o: &WriteOptions<'_>) -> RawTags {
        let pairs = |v: &[Rational]| -> Vec<[u32; 2]> {
            v.iter().map(|r| [r.num as u32, r.den as u32]).collect()
        };
        let one = |r: Option<Rational>| r.map(|r| pairs(&[r]));
        let user_crop = match o.framing {
            Framing::StandardCrop => o.default_user_crop,
            _ => None,
        };
        RawTags {
            linearization_table: (!o.linearization_table.is_empty())
                .then(|| o.linearization_table.to_vec()),
            default_scale: o.default_scale.map(|v| pairs(&v)),
            bayer_green_split: o.bayer_green_split.map(|v| vec![v]),
            anti_alias_strength: one(o.anti_alias_strength),
            shadow_scale: one(o.shadow_scale),
            best_quality_scale: one(o.best_quality_scale),
            raw_data_unique_id: o.raw_data_unique_id.map(|v| v.to_vec()),
            noise_profile: (!o.noise_profile.is_empty()).then(|| {
                o.noise_profile
                    .iter()
                    .map(|n| [n.scale.to_bits(), n.offset.to_bits()])
                    .collect()
            }),
            default_user_crop: user_crop.map(|v| pairs(&v)),
        }
    }
}

/// What [`RawTags`] becomes as options, owning the slices they borrow.
pub struct OwnedRawTags {
    tags: RawTags,
    noise: Vec<NoiseFunction>,
}

impl OwnedRawTags {
    pub fn new(tags: RawTags) -> Self {
        let noise = tags.noise_profile.iter().flatten();
        let noise = noise
            .map(|&[scale, offset]| NoiseFunction {
                scale: f64::from_bits(scale),
                offset: f64::from_bits(offset),
            })
            .collect();
        OwnedRawTags { tags, noise }
    }

    /// Pass every tag held to the writer. A count the options cannot hold is a
    /// broken source and fails loudly, naming no value.
    pub fn set<'a>(&'a self, o: &mut WriteOptions<'a>) {
        let rational = |&[num, den]: &[u32; 2]| Rational {
            num: i32::try_from(num).expect("a numerator fits an i32"),
            den: i32::try_from(den).expect("a denominator fits an i32"),
        };
        fn exactly<T, const N: usize>(values: Vec<T>) -> [T; N] {
            values.try_into().ok().expect("the tag's count")
        }
        let many = |v: &Option<Vec<[u32; 2]>>| -> Option<Vec<Rational>> {
            v.as_ref().map(|v| v.iter().map(rational).collect())
        };
        let one = |v: &Option<Vec<[u32; 2]>>| many(v).map(|v| exactly::<_, 1>(v)[0]);
        let t = &self.tags;
        o.linearization_table = t.linearization_table.as_deref().unwrap_or(&[]);
        o.default_scale = many(&t.default_scale).map(exactly);
        o.bayer_green_split = t.bayer_green_split.clone().map(|v| exactly::<_, 1>(v)[0]);
        o.anti_alias_strength = one(&t.anti_alias_strength);
        o.shadow_scale = one(&t.shadow_scale);
        o.best_quality_scale = one(&t.best_quality_scale);
        o.raw_data_unique_id = t.raw_data_unique_id.clone().map(exactly);
        o.noise_profile = &self.noise;
        o.default_user_crop = many(&t.default_user_crop).map(exactly);
    }
}

/// The CFA tags a written file must read back as.
#[derive(Debug, Clone, PartialEq)]
pub struct ExpectedCfa {
    pub repeat_dim: [u32; 2],
    pub pattern: Vec<u8>,
    pub plane_color: Vec<u8>,
    pub layout: u32,
}

/// A non-negative rational rounded to the nearest integer, a half up: how the
/// reader fills `black_levels` from a `RATIONAL` tag (`DEC-068` §1).
fn rounded(r: Rational) -> u32 {
    let (n, d) = (i64::from(r.num), i64::from(r.den));
    ((2 * n + d) / (2 * d)) as u32
}

/// A rational list option as the reader reports it: empty writes no tag.
fn given(values: &[Rational]) -> Option<Vec<Rational>> {
    (!values.is_empty()).then(|| values.to_vec())
}

/// [`Expected`] from the writer's inputs, by `SPEC-061` §3's table.
pub fn expected(samples: &[u16], width: u32, height: u32, o: &WriteOptions<'_>) -> Expected {
    let whole = ActiveArea {
        top: 0,
        left: 0,
        bottom: height,
        right: width,
    };
    let aa = o.active_area.unwrap_or(whole);
    let (aw, ah) = (aa.right - aa.left, aa.bottom - aa.top);
    let full_crop = (
        DefaultCropOrigin { x: 0, y: 0 },
        DefaultCropSize {
            width: aw,
            height: ah,
        },
    );
    let (plane, w, h, active, masked) = match o.framing {
        Framing::FullSensor => (
            samples.to_vec(),
            width,
            height,
            o.active_area,
            o.masked_areas.to_vec(),
        ),
        _ => (cut(samples, width, aa), aw, ah, None, Vec::new()),
    };
    let (crop_origin, crop_size) = match o.framing {
        Framing::StandardCrop => o.default_crop.unwrap_or(full_crop),
        _ => full_crop,
    };
    Expected {
        width: w,
        height: h,
        samples: plane,
        black_levels: if o.black_level_exact.is_empty() {
            o.black_level.to_vec()
        } else {
            o.black_level_exact.iter().map(|&r| rounded(r)).collect()
        },
        black_level_repeat_dim: o
            .black_level_repeat_dim
            .map(|[r, c]| [u32::from(r), u32::from(c)]),
        white_levels: vec![o.white_level],
        active_area: active,
        masked_areas: masked,
        crop_origin,
        crop_size,
        orientation: u32::from(o.orientation),
        opcode_lists: [
            o.opcode_list_1.map(<[u8]>::to_vec),
            o.opcode_list_2.map(<[u8]>::to_vec),
            o.opcode_list_3.map(<[u8]>::to_vec),
        ],
        // DEC-090 item 4: the pattern is the caller's at every framing.
        color_filter: o.cfa.map(|p| ExpectedCfa {
            repeat_dim: p.repeat_dim.map(u32::from),
            pattern: p.pattern.to_vec(),
            plane_color: p.plane_color.to_vec(),
            layout: 1,
        }),
        black_levels_exact: o.black_level_exact.to_vec(),
        color_matrix_1: given(o.color_matrix_1),
        as_shot_neutral: given(o.as_shot_neutral),
        color_matrix_2: given(o.color_matrix_2),
        camera_calibration_1: given(o.camera_calibration_1),
        camera_calibration_2: given(o.camera_calibration_2),
        analog_balance: given(o.analog_balance),
        calibration_illuminant_1: o.calibration_illuminant_1.map(u32::from),
        calibration_illuminant_2: o.calibration_illuminant_2.map(u32::from),
        camera_calibration_signature: o
            .camera_calibration_signature
            .map(|s| s.as_bytes().to_vec()),
        profile_calibration_signature: o
            .profile_calibration_signature
            .map(|s| s.as_bytes().to_vec()),
        forward_matrix_1: given(o.forward_matrix_1),
        forward_matrix_2: given(o.forward_matrix_2),
        raw_tags: RawTags::expected(o),
    }
}

/// Oracle 1. `Ok(())` when the file reads back as `want`; otherwise every
/// mismatch, named.
pub fn check_round_trip(file: &[u8], want: &Expected) -> Result<(), Vec<String>> {
    let (sensor, plane) = read_back(file).map_err(|e| vec![format!("read back failed: {e}")])?;
    let mut bad = Vec::new();
    let mut check = |name: &str, ok: bool, detail: String| {
        if !ok {
            bad.push(format!("{name}: {detail}"));
        }
    };
    check(
        "dims",
        (sensor.width, sensor.height) == (want.width, want.height),
        format!(
            "got {}x{}, want {}x{}",
            sensor.width, sensor.height, want.width, want.height
        ),
    );
    check(
        "bits",
        sensor.bits_per_sample == 16,
        format!("got {}", sensor.bits_per_sample),
    );
    if plane != want.samples {
        let first = plane
            .iter()
            .zip(&want.samples)
            .position(|(a, b)| a != b)
            .unwrap_or(plane.len().min(want.samples.len()));
        check(
            "samples",
            false,
            format!(
                "differ from index {first} ({} vs {} samples)",
                plane.len(),
                want.samples.len()
            ),
        );
    }
    check(
        "black_levels",
        sensor.black_levels == want.black_levels,
        format!(
            "got {:?}, want {:?}",
            sensor.black_levels, want.black_levels
        ),
    );
    check(
        "black_level_repeat_dim",
        sensor.black_level_repeat_dim == want.black_level_repeat_dim,
        format!(
            "got {:?}, want {:?}",
            sensor.black_level_repeat_dim, want.black_level_repeat_dim
        ),
    );
    check(
        "white_levels",
        sensor.white_levels == want.white_levels,
        format!(
            "got {:?}, want {:?}",
            sensor.white_levels, want.white_levels
        ),
    );
    check(
        "active_area",
        sensor.active_area == want.active_area,
        format!("got {:?}, want {:?}", sensor.active_area, want.active_area),
    );
    check(
        "masked_areas",
        sensor.masked_areas == want.masked_areas,
        format!(
            "got {:?}, want {:?}",
            sensor.masked_areas, want.masked_areas
        ),
    );
    check(
        "default_crop_origin",
        sensor.default_crop_origin == Some(want.crop_origin),
        format!(
            "got {:?}, want {:?}",
            sensor.default_crop_origin, want.crop_origin
        ),
    );
    check(
        "default_crop_size",
        sensor.default_crop_size == Some(want.crop_size),
        format!(
            "got {:?}, want {:?}",
            sensor.default_crop_size, want.crop_size
        ),
    );
    check(
        "orientation",
        sensor.orientation == Some(want.orientation),
        format!("got {:?}, want {}", sensor.orientation, want.orientation),
    );
    let lists = [
        &sensor.opcode_list_1,
        &sensor.opcode_list_2,
        &sensor.opcode_list_3,
    ];
    for (i, (got, want)) in lists.iter().zip(&want.opcode_lists).enumerate() {
        check(
            &format!("opcode_list_{}", i + 1),
            *got == want,
            format!(
                "got {:?} bytes, want {:?} bytes",
                got.as_ref().map(Vec::len),
                want.as_ref().map(Vec::len)
            ),
        );
    }
    let photometric = if want.color_filter.is_some() {
        32803
    } else {
        34892
    };
    check(
        "photometric",
        sensor.photometric == photometric,
        format!("got {}, want {photometric}", sensor.photometric),
    );
    let color_filter = sensor.color_filter.as_ref().map(|c| ExpectedCfa {
        repeat_dim: c.repeat_dim,
        pattern: c.pattern.clone(),
        plane_color: c.plane_color.clone(),
        layout: c.layout,
    });
    check(
        "color_filter",
        color_filter == want.color_filter,
        format!("got {color_filter:?}, want {:?}", want.color_filter),
    );
    check(
        "black_levels_exact",
        sensor.black_levels_exact == want.black_levels_exact,
        format!(
            "got {:?}, want {:?}",
            sensor.black_levels_exact, want.black_levels_exact
        ),
    );
    check(
        "color_matrix_1",
        sensor.color_matrix_1 == want.color_matrix_1,
        format!(
            "got {:?}, want {:?}",
            sensor.color_matrix_1, want.color_matrix_1
        ),
    );
    check(
        "as_shot_neutral",
        sensor.as_shot_neutral == want.as_shot_neutral,
        format!(
            "got {:?}, want {:?}",
            sensor.as_shot_neutral, want.as_shot_neutral
        ),
    );
    macro_rules! colour_field {
        ($field:ident) => {
            check(
                stringify!($field),
                sensor.$field == want.$field,
                format!("got {:?}, want {:?}", sensor.$field, want.$field),
            );
        };
    }
    colour_field!(color_matrix_2);
    colour_field!(camera_calibration_1);
    colour_field!(camera_calibration_2);
    colour_field!(analog_balance);
    colour_field!(calibration_illuminant_1);
    colour_field!(calibration_illuminant_2);
    colour_field!(camera_calibration_signature);
    colour_field!(profile_calibration_signature);
    colour_field!(forward_matrix_1);
    colour_field!(forward_matrix_2);
    // The reader itself reports only the table; the rest is read here.
    check(
        "linearization_table (Sensor)",
        sensor.linearization_table == want.raw_tags.linearization_table,
        "unlike the options".to_owned(),
    );
    match read_written_raw_tags(file) {
        Ok(got) => {
            let names = got.differences(&want.raw_tags);
            check("raw tags", names.is_empty(), format!("{names:?} differ"));
        }
        Err(e) => check("raw tags", false, e),
    }
    check(
        "malformed_tags",
        sensor.malformed_tags.is_empty(),
        format!("got {:?}", sensor.malformed_tags),
    );
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad)
    }
}

/// The writer's options for re-writing a parsed source at `framing`: its own
/// levels, geometry, orientation and opcode lists, and a model name.
pub fn options_from_sensor<'a>(
    sensor: &'a Sensor,
    framing: Framing,
    model: &'a str,
) -> WriteOptions<'a> {
    let mut o = WriteOptions::default();
    o.framing = framing;
    o.active_area = sensor.active_area;
    o.default_crop = sensor.default_crop_origin.zip(sensor.default_crop_size);
    o.orientation = sensor.orientation.map_or(1, |v| v as u16);
    o.black_level = &sensor.black_levels;
    o.black_level_repeat_dim = sensor
        .black_level_repeat_dim
        .map(|[r, c]| [r as u16, c as u16]);
    // A source without WhiteLevel means 2^bits - 1 (DNG); the written file is
    // 16-bit, so that default must become an explicit tag (SPEC-061 §4).
    o.white_level = sensor
        .white_level
        .unwrap_or((1u32 << sensor.bits_per_sample) - 1);
    if matches!(framing, Framing::FullSensor) {
        o.masked_areas = &sensor.masked_areas;
    }
    o.opcode_list_1 = sensor.opcode_list_1.as_deref();
    o.opcode_list_2 = sensor.opcode_list_2.as_deref();
    o.opcode_list_3 = sensor.opcode_list_3.as_deref();
    o.unique_camera_model = Some(model);
    o
}

/// A source's illuminant code as the option's type. `CalibrationIlluminant` is
/// a `SHORT`, so a wider value is a broken fixture and fails loudly.
fn illuminant(code: Option<u32>) -> Option<u16> {
    code.map(|c| u16::try_from(c).expect("a CalibrationIlluminant fits a SHORT"))
}

/// A source's signature as the option's type; one that is not text fails
/// loudly rather than being dropped, which could change the develop.
fn signature(bytes: &Option<Vec<u8>>) -> Option<&str> {
    bytes
        .as_deref()
        .map(|b| std::str::from_utf8(b).expect("a calibration signature is text"))
}

/// [`options_from_sensor`] for a colour (CFA) source (`SPEC-102` AC8): also its
/// CFA, every colour tag it carries (`SPEC-103`), and its exact `BlackLevel` in
/// place of the rounded one when the tag is `RATIONAL`. A test helper, not a public
/// builder (that is SPEC-105's).
pub fn cfa_options_from_sensor<'a>(
    sensor: &'a Sensor,
    framing: Framing,
    model: &'a str,
) -> WriteOptions<'a> {
    let mut o = options_from_sensor(sensor, framing, model);
    o.cfa = sensor.color_filter.as_ref().map(|c| {
        let mut p = CfaPattern::new(c.repeat_dim.map(|d| d as u16), &c.pattern);
        p.plane_color = &c.plane_color;
        p
    });
    o.color_matrix_1 = sensor.color_matrix_1.as_deref().unwrap_or(&[]);
    o.as_shot_neutral = sensor.as_shot_neutral.as_deref().unwrap_or(&[]);
    o.color_matrix_2 = sensor.color_matrix_2.as_deref().unwrap_or(&[]);
    o.camera_calibration_1 = sensor.camera_calibration_1.as_deref().unwrap_or(&[]);
    o.camera_calibration_2 = sensor.camera_calibration_2.as_deref().unwrap_or(&[]);
    o.analog_balance = sensor.analog_balance.as_deref().unwrap_or(&[]);
    o.calibration_illuminant_1 = illuminant(sensor.calibration_illuminant_1);
    o.calibration_illuminant_2 = illuminant(sensor.calibration_illuminant_2);
    o.camera_calibration_signature = signature(&sensor.camera_calibration_signature);
    o.profile_calibration_signature = signature(&sensor.profile_calibration_signature);
    o.forward_matrix_1 = sensor.forward_matrix_1.as_deref().unwrap_or(&[]);
    o.forward_matrix_2 = sensor.forward_matrix_2.as_deref().unwrap_or(&[]);
    if !sensor.black_levels_exact.is_empty() {
        o.black_level = &[];
        o.black_level_exact = &sensor.black_levels_exact;
    }
    o
}
