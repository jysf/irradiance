//! `SPEC-132` (`DEC-110`): `Sensor` reports DNG `BaselineExposure` (50730),
//! `BaselineExposureOffset` (51109) and `NoiseProfile` (51041) exactly as the
//! file writes them, and nothing applies them.
//!
//! Every fixture goes through the real container read (`Container::parse →
//! sensor`) from a file written by the test-only DNG writer
//! (`tests/support/dng_writer.rs`), in both byte orders where marked, with the
//! sensor in a SubIFD under `IFD0` unless the case is about the plane being
//! `IFD0`. Every comparison is exact: integers, or `f64::to_bits`.
//!
//! **Tier-A only**: synthetic fixtures, no corpus, no tools. The exiftool
//! oracle is `tests/exposure_noise_oracle.rs`.

#[path = "support/dng_writer.rs"]
mod dng_writer;
#[path = "support/tiff.rs"]
mod tiff;

#[cfg(feature = "write")]
#[path = "support/dng_write_cfa.rs"]
mod cfa;

use irradiance::color::{develop_color_into, srgb_linear_plane_f32_into};
use irradiance::develop::{develop_into, output_dimensions};
use irradiance::ifd::{
    Container, NoiseFunction, NoiseProfile, Rational, Sensor, MAX_TAG_VALUES,
    TAG_BASELINE_EXPOSURE, TAG_BASELINE_EXPOSURE_OFFSET, TAG_NOISE_PROFILE,
};
use irradiance::plane::unpack_into;

use dng_writer::{
    write_dng, DngDescription, DngMeta, IfdLayout, Organisation, Payload, PlaneKind, RawTag, TagIfd,
};
use tiff::{
    doubles_bytes, srationals_bytes, Order, TYPE_DOUBLE, TYPE_RATIONAL, TYPE_SHORT, TYPE_SRATIONAL,
};

const ORDERS: [Order; 2] = [Order::Little, Order::Big];

// ─────────────────────────────────────────────────────────────────────────────
// Probed values (SPEC-132 `## Implementation Context`)
// ─────────────────────────────────────────────────────────────────────────────

/// The Canon 5D III's first `NoiseProfile` value, as its little-endian bytes
/// (`exiftool -v3`): the scale of its one function.
const CANON_SCALE_LE: [u8; 8] = [0x1f, 0x2b, 0x3a, 0x5a, 0x17, 0x7f, 0xfd, 0x3e];

fn canon() -> NoiseFunction {
    NoiseFunction {
        scale: f64::from_le_bytes(CANON_SCALE_LE),
        offset: 2.74918515664704e-07,
    }
}

/// The Pixel 7 Pro's three functions, parsed from exiftool's 15-digit tokens.
fn pixel_7_pro() -> [NoiseFunction; 3] {
    [
        nf(0.000172284315340221, 4.84670295008982e-07),
        nf(9.16690405574627e-05, 2.48301915917182e-07),
        nf(0.000155754649313167, 4.26198596414906e-07),
    ]
}

/// The Pixel 3a's three functions (its profile is in `IFD0` only).
fn pixel_3a() -> [NoiseFunction; 3] {
    [
        nf(4.77774046885315e-05, 1.07678658878285e-07),
        nf(4.54248693131376e-05, 2.29002992568894e-07),
        nf(4.77774046885315e-05, 1.07678658878285e-07),
    ]
}

fn nf(scale: f64, offset: f64) -> NoiseFunction {
    NoiseFunction { scale, offset }
}

fn flat(functions: &[NoiseFunction]) -> Vec<f64> {
    functions.iter().flat_map(|f| [f.scale, f.offset]).collect()
}

// ─────────────────────────────────────────────────────────────────────────────
// Fixtures: an 8×8 16-bit plane, mono (LinearRaw) or 2×2 RGGB
// ─────────────────────────────────────────────────────────────────────────────

const W: u32 = 8;
const H: u32 = 8;

fn samples() -> Vec<u16> {
    (0..W * H).map(|i| 1000 + (i as u16) * 37).collect()
}

/// A CFA kind with `plane_color` as given.
fn cfa_kind(plane_color: Vec<u8>) -> PlaneKind {
    PlaneKind::Cfa {
        repeat_dim: [2, 2],
        pattern: vec![0, 1, 1, 2],
        plane_color,
    }
}

fn desc(order: Order, kind: PlaneKind, layout: IfdLayout) -> DngDescription {
    let cfa = matches!(kind, PlaneKind::Cfa { .. });
    let mut meta = DngMeta::default();
    if cfa {
        // The colour calibration the colour develop needs (as
        // `tests/unhonoured_tags.rs`).
        meta.forward_matrix_1 = Some(
            [
                [60000, 30000, 6422],
                [20000, 70000, 10000],
                [10000, 10000, 62521],
            ]
            .iter()
            .flatten()
            .map(|&num| (num, 100_000))
            .collect(),
        );
        meta.as_shot_neutral = Some(vec![(1, 2), (1, 1), (1, 2)]);
    }
    DngDescription {
        order,
        layout,
        width: W,
        height: H,
        bits_per_sample: 16,
        kind,
        organisation: Organisation::Strips { rows_per_strip: H },
        payload: Payload::Samples(samples()),
        meta,
        opcode_lists: [None, None, None],
        extra_tags: Vec::new(),
        fault: None,
    }
}

/// An RGGB plane (ColorPlanes 3) one SubIFD down.
fn rggb(order: Order) -> DngDescription {
    desc(
        order,
        cfa_kind(vec![0, 1, 2]),
        IfdLayout::PreviewIfd0WithSensorSubIfd,
    )
}

/// A one-sample `LinearRaw` plane one SubIFD down.
fn mono(order: Order) -> DngDescription {
    desc(
        order,
        PlaneKind::LinearRaw,
        IfdLayout::PreviewIfd0WithSensorSubIfd,
    )
}

fn with(mut d: DngDescription, tags: Vec<RawTag>) -> DngDescription {
    d.extra_tags.extend(tags);
    d
}

fn write(d: &DngDescription) -> Vec<u8> {
    write_dng(d).expect("the fixture writes")
}

fn sensor_of(file: &[u8]) -> Sensor {
    Container::parse(file)
        .expect("the fixture parses")
        .sensor()
        .expect("sensor() stays Ok")
}

fn read(d: &DngDescription) -> Sensor {
    sensor_of(&write(d))
}

fn raw(ifd: TagIfd, tag: u16, field_type: u16, count: u32, bytes: Vec<u8>) -> RawTag {
    RawTag {
        ifd,
        tag,
        field_type,
        count,
        bytes,
    }
}

/// One SRATIONAL `num/den`, count 1.
fn srational(order: Order, ifd: TagIfd, tag: u16, num: i32, den: i32) -> RawTag {
    raw(
        ifd,
        tag,
        TYPE_SRATIONAL,
        1,
        srationals_bytes(order, &[(num, den)]),
    )
}

/// `values` as a DOUBLE `NoiseProfile`, count = `values.len()`.
fn noise(order: Order, ifd: TagIfd, values: &[f64]) -> RawTag {
    raw(
        ifd,
        TAG_NOISE_PROFILE,
        TYPE_DOUBLE,
        values.len() as u32,
        doubles_bytes(order, values),
    )
}

/// `count` values of `field_type` at an offset past the end of the file: four
/// bytes in the entry, which the reader takes as the offset because the
/// payload does not fit inline.
fn past_eof(order: Order, ifd: TagIfd, tag: u16, field_type: u16, count: u32) -> RawTag {
    let offset = match order {
        Order::Little => 0xFFFF_FF00u32.to_le_bytes(),
        Order::Big => 0xFFFF_FF00u32.to_be_bytes(),
    };
    raw(ifd, tag, field_type, count, offset.to_vec())
}

fn r(num: i32, den: i32) -> Rational {
    Rational { num, den }
}

fn times_recorded(s: &Sensor, tag: u16) -> usize {
    s.malformed_tags.iter().filter(|&&t| t == tag).count()
}

/// The profile's values as bits, for exact comparison.
fn bits(profile: &Option<NoiseProfile>) -> Option<Vec<(u64, u64)>> {
    profile.as_ref().map(|p| {
        p.functions
            .iter()
            .map(|f| (f.scale.to_bits(), f.offset.to_bits()))
            .collect()
    })
}

fn bits_of(functions: &[NoiseFunction]) -> Option<Vec<(u64, u64)>> {
    Some(
        functions
            .iter()
            .map(|f| (f.scale.to_bits(), f.offset.to_bits()))
            .collect(),
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// AC1 — the exposures, verbatim, from IFD0
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn exposure_reads_verbatim_from_ifd0() {
    for order in ORDERS {
        for (num, den) in [
            (25, 100),
            (0, 1000),
            (-33177, 65536),
            (-78, -100),
            (i32::MIN, 1),
        ] {
            let s = read(&with(
                mono(order),
                vec![srational(
                    order,
                    TagIfd::Ifd0,
                    TAG_BASELINE_EXPOSURE,
                    num,
                    den,
                )],
            ));
            assert_eq!(
                s.baseline_exposure,
                Some(r(num, den)),
                "{order:?}: BaselineExposure {num}/{den} must read as written"
            );
            assert_eq!(s.baseline_exposure_offset, None, "{order:?}");
            assert!(
                s.malformed_tags.is_empty(),
                "{order:?}: {:?}",
                s.malformed_tags
            );
        }
    }
}

#[test]
fn exposure_offset_reads_verbatim_from_ifd0() {
    for order in ORDERS {
        for (num, den) in [(1, 2), (-3, 10)] {
            let s = read(&with(
                rggb(order),
                vec![srational(
                    order,
                    TagIfd::Ifd0,
                    TAG_BASELINE_EXPOSURE_OFFSET,
                    num,
                    den,
                )],
            ));
            assert_eq!(
                s.baseline_exposure_offset,
                Some(r(num, den)),
                "{order:?}: BaselineExposureOffset {num}/{den} must read as written"
            );
            assert_eq!(s.baseline_exposure, None, "{order:?}");
            assert!(
                s.malformed_tags.is_empty(),
                "{order:?}: {:?}",
                s.malformed_tags
            );
        }
    }
}

#[test]
fn exposure_rational_type_is_accepted() {
    let order = Order::Little;
    let s = read(&with(
        mono(order),
        vec![
            raw(
                TagIfd::Ifd0,
                TAG_BASELINE_EXPOSURE,
                TYPE_RATIONAL,
                1,
                srationals_bytes(order, &[(25, 100)]),
            ),
            raw(
                TagIfd::Ifd0,
                TAG_BASELINE_EXPOSURE_OFFSET,
                TYPE_RATIONAL,
                1,
                srationals_bytes(order, &[(1, 2)]),
            ),
        ],
    ));
    assert_eq!(s.baseline_exposure, Some(r(25, 100)));
    assert_eq!(s.baseline_exposure_offset, Some(r(1, 2)));
    assert!(s.malformed_tags.is_empty(), "{:?}", s.malformed_tags);
}

// ─────────────────────────────────────────────────────────────────────────────
// AC2 — the exposures are read from IFD0 only
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn exposure_in_sensor_ifd_only_is_absent() {
    let order = Order::Little;
    let s = read(&with(
        rggb(order),
        vec![
            srational(order, TagIfd::Sensor, TAG_BASELINE_EXPOSURE, 25, 100),
            srational(order, TagIfd::Sensor, TAG_BASELINE_EXPOSURE_OFFSET, 1, 2),
        ],
    ));
    assert_eq!(s.baseline_exposure, None);
    assert_eq!(s.baseline_exposure_offset, None);
    assert_eq!(times_recorded(&s, TAG_BASELINE_EXPOSURE), 0);
    assert_eq!(times_recorded(&s, TAG_BASELINE_EXPOSURE_OFFSET), 0);
}

// ─────────────────────────────────────────────────────────────────────────────
// AC3 — a malformed exposure costs its field alone
// ─────────────────────────────────────────────────────────────────────────────

/// Every malformed shape of AC3 for `tag`, named.
fn malformed_exposures(order: Order, tag: u16) -> Vec<(&'static str, RawTag)> {
    let ifd = TagIfd::Ifd0;
    vec![
        ("count 0", raw(ifd, tag, TYPE_SRATIONAL, 0, Vec::new())),
        (
            "count 2",
            raw(
                ifd,
                tag,
                TYPE_SRATIONAL,
                2,
                srationals_bytes(order, &[(1, 2), (1, 2)]),
            ),
        ),
        ("zero denominator", srational(order, ifd, tag, 1, 0)),
        (
            "type SHORT",
            raw(
                ifd,
                tag,
                TYPE_SHORT,
                1,
                match order {
                    Order::Little => 1u16.to_le_bytes().to_vec(),
                    Order::Big => 1u16.to_be_bytes().to_vec(),
                },
            ),
        ),
        (
            "type DOUBLE",
            raw(ifd, tag, TYPE_DOUBLE, 1, doubles_bytes(order, &[0.25])),
        ),
        (
            "payload past end of file",
            past_eof(order, ifd, tag, TYPE_SRATIONAL, 1),
        ),
    ]
}

#[test]
fn exposure_malformed_shapes_cost_the_field() {
    for order in ORDERS {
        for tag in [TAG_BASELINE_EXPOSURE, TAG_BASELINE_EXPOSURE_OFFSET] {
            for (shape, entry) in malformed_exposures(order, tag) {
                let s = read(&with(mono(order), vec![entry]));
                let field = if tag == TAG_BASELINE_EXPOSURE {
                    s.baseline_exposure
                } else {
                    s.baseline_exposure_offset
                };
                assert_eq!(
                    field, None,
                    "{order:?} tag {tag} {shape}: field must be None"
                );
                assert_eq!(
                    times_recorded(&s, tag),
                    1,
                    "{order:?} tag {tag} {shape}: recorded exactly once, got {:?}",
                    s.malformed_tags
                );
            }
        }
    }
}

#[test]
fn malformed_exposure_does_not_touch_the_offset() {
    let order = Order::Little;
    for (shape, bad) in malformed_exposures(order, TAG_BASELINE_EXPOSURE) {
        let good = srational(order, TagIfd::Ifd0, TAG_BASELINE_EXPOSURE_OFFSET, -3, 10);
        let s = read(&with(mono(order), vec![bad, good]));
        assert_eq!(s.baseline_exposure, None, "{shape}");
        assert_eq!(s.baseline_exposure_offset, Some(r(-3, 10)), "{shape}");
        assert_eq!(s.malformed_tags, vec![TAG_BASELINE_EXPOSURE], "{shape}");
    }
    for (shape, bad) in malformed_exposures(order, TAG_BASELINE_EXPOSURE_OFFSET) {
        let good = srational(order, TagIfd::Ifd0, TAG_BASELINE_EXPOSURE, -33177, 65536);
        let s = read(&with(mono(order), vec![good, bad]));
        assert_eq!(s.baseline_exposure, Some(r(-33177, 65536)), "{shape}");
        assert_eq!(s.baseline_exposure_offset, None, "{shape}");
        assert_eq!(
            s.malformed_tags,
            vec![TAG_BASELINE_EXPOSURE_OFFSET],
            "{shape}"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC4 — NoiseProfile, bit for bit
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn noise_profile_reads_bits_exactly() {
    let subnormal = f64::from_bits(1);
    let cases: Vec<(&str, Vec<NoiseFunction>)> = vec![
        ("Canon, one function", vec![canon()]),
        ("Pixel 7 Pro, three functions", pixel_7_pro().to_vec()),
        (
            "a subnormal scale and a -0.0 offset",
            vec![nf(subnormal, -0.0), canon(), nf(1.0, 0.0)],
        ),
    ];
    for order in ORDERS {
        for (name, functions) in &cases {
            let s = read(&with(
                rggb(order),
                vec![noise(order, TagIfd::Sensor, &flat(functions))],
            ));
            assert_eq!(
                bits(&s.noise_profile),
                bits_of(functions),
                "{order:?} {name}: every f64 must be the written bits"
            );
            assert!(
                s.malformed_tags.is_empty(),
                "{order:?} {name}: {:?}",
                s.malformed_tags
            );
        }
    }
    // DEC-110 item 3: when the plane IS IFD0 there is one entry and one read,
    // so a malformed profile is recorded once, not twice.
    let mut d = desc(
        Order::Little,
        cfa_kind(vec![0, 1, 2]),
        IfdLayout::SensorInIfd0,
    );
    d.extra_tags
        .push(noise(Order::Little, TagIfd::Sensor, &[f64::NAN, 1.0e-7]));
    let s = read(&d);
    assert_eq!(s.noise_profile, None);
    assert_eq!(
        times_recorded(&s, TAG_NOISE_PROFILE),
        1,
        "{:?}",
        s.malformed_tags
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// AC5 — sensor IFD first, IFD0 as the fallback, DEC-015's recording rule
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn noise_profile_falls_back_to_ifd0() {
    for order in ORDERS {
        let s = read(&with(
            rggb(order),
            vec![noise(order, TagIfd::Ifd0, &flat(&pixel_3a()))],
        ));
        assert_eq!(bits(&s.noise_profile), bits_of(&pixel_3a()), "{order:?}");
        assert!(
            s.malformed_tags.is_empty(),
            "{order:?}: {:?}",
            s.malformed_tags
        );
    }
}

#[test]
fn noise_profile_sensor_ifd_wins() {
    let order = Order::Little;
    let s = read(&with(
        rggb(order),
        vec![
            noise(order, TagIfd::Sensor, &flat(&[canon()])),
            noise(order, TagIfd::Ifd0, &flat(&pixel_3a())),
        ],
    ));
    assert_eq!(bits(&s.noise_profile), bits_of(&[canon()]));
    assert!(s.malformed_tags.is_empty(), "{:?}", s.malformed_tags);
}

#[test]
fn noise_profile_recovered_from_ifd0_is_not_recorded() {
    let order = Order::Little;
    let s = read(&with(
        rggb(order),
        vec![
            noise(order, TagIfd::Sensor, &[f64::NAN, 1.0e-7]),
            noise(order, TagIfd::Ifd0, &flat(&pixel_3a())),
        ],
    ));
    assert_eq!(bits(&s.noise_profile), bits_of(&pixel_3a()));
    assert_eq!(
        times_recorded(&s, TAG_NOISE_PROFILE),
        0,
        "recovered from IFD0, so not lost: {:?}",
        s.malformed_tags
    );
}

#[test]
fn noise_profile_both_malformed_recorded_once() {
    let order = Order::Little;
    let bad_sensor = || noise(order, TagIfd::Sensor, &[f64::NAN, 1.0e-7]);
    let bad_ifd0 = || noise(order, TagIfd::Ifd0, &[1.0e-5, 1.0e-7, 1.0e-5]);
    for (name, tags) in [
        ("both malformed", vec![bad_sensor(), bad_ifd0()]),
        ("only the sensor IFD's, malformed", vec![bad_sensor()]),
        ("only IFD0's, malformed", vec![bad_ifd0()]),
    ] {
        let s = read(&with(rggb(order), tags));
        assert_eq!(s.noise_profile, None, "{name}");
        assert_eq!(
            times_recorded(&s, TAG_NOISE_PROFILE),
            1,
            "{name}: {:?}",
            s.malformed_tags
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC6 — every malformed NoiseProfile shape costs the field
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn noise_profile_malformed_shapes_cost_the_field() {
    let s_ = TagIfd::Sensor;
    for order in ORDERS {
        let cases: Vec<(&str, DngDescription)> = vec![
            (
                "type RATIONAL",
                with(
                    rggb(order),
                    vec![raw(
                        s_,
                        TAG_NOISE_PROFILE,
                        TYPE_RATIONAL,
                        2,
                        srationals_bytes(order, &[(1, 10000), (1, 1000000)]),
                    )],
                ),
            ),
            (
                "count 0",
                with(
                    rggb(order),
                    vec![raw(s_, TAG_NOISE_PROFILE, TYPE_DOUBLE, 0, Vec::new())],
                ),
            ),
            (
                "count 4 on a 3-plane CFA",
                with(
                    rggb(order),
                    vec![noise(order, s_, &[1.0e-5, 1.0e-7, 1.0e-5, 1.0e-7])],
                ),
            ),
            (
                "count 6 on a 1-sample LinearRaw plane",
                with(mono(order), vec![noise(order, s_, &flat(&pixel_3a()))]),
            ),
            (
                "count 3",
                with(
                    rggb(order),
                    vec![noise(order, s_, &[1.0e-5, 1.0e-7, 1.0e-5])],
                ),
            ),
            (
                "a NaN scale",
                with(rggb(order), vec![noise(order, s_, &[f64::NAN, 1.0e-7])]),
            ),
            (
                "a +inf scale",
                with(
                    rggb(order),
                    vec![noise(order, s_, &[f64::INFINITY, 1.0e-7])],
                ),
            ),
            (
                "a +inf offset",
                with(
                    rggb(order),
                    vec![noise(order, s_, &[1.0e-5, f64::INFINITY])],
                ),
            ),
            (
                "a -inf offset",
                with(
                    rggb(order),
                    vec![noise(order, s_, &[1.0e-5, f64::NEG_INFINITY])],
                ),
            ),
            (
                "scale == 0.0",
                with(rggb(order), vec![noise(order, s_, &[0.0, 1.0e-7])]),
            ),
            (
                "scale < 0",
                with(rggb(order), vec![noise(order, s_, &[-1.0e-5, 1.0e-7])]),
            ),
            (
                "offset < 0",
                with(rggb(order), vec![noise(order, s_, &[1.0e-5, -1.0e-7])]),
            ),
            (
                "a count above MAX_TAG_VALUES",
                with(
                    rggb(order),
                    vec![past_eof(
                        order,
                        s_,
                        TAG_NOISE_PROFILE,
                        TYPE_DOUBLE,
                        (MAX_TAG_VALUES as u32) + 2,
                    )],
                ),
            ),
            (
                "a payload past end of file",
                with(
                    rggb(order),
                    vec![past_eof(order, s_, TAG_NOISE_PROFILE, TYPE_DOUBLE, 2)],
                ),
            ),
        ];
        for (shape, d) in cases {
            let s = read(&d);
            assert_eq!(
                s.noise_profile, None,
                "{order:?} {shape}: field must be None"
            );
            assert_eq!(
                times_recorded(&s, TAG_NOISE_PROFILE),
                1,
                "{order:?} {shape}: recorded exactly once, got {:?}",
                s.malformed_tags
            );
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC7 — the count follows ColorPlanes
// ─────────────────────────────────────────────────────────────────────────────

/// A CFA file with IFD0 as the plane and no `CFAPlaneColor`, so ColorPlanes
/// is the default 3, carrying `values` as its `NoiseProfile`. Built from the
/// raw TIFF builder because the DNG writer always writes `CFAPlaneColor`.
fn cfa_without_plane_color(values: &[f64]) -> Vec<u8> {
    let order = Order::Little;
    const NOISE_AT: u32 = 600;
    let mut entries = tiff::without_tag(tiff::cfa_sensor_entries(order), tiff::CFA_PLANE_COLOR);
    entries.push(tiff::at_offset(
        tiff::NOISE_PROFILE,
        TYPE_DOUBLE,
        values.len() as u32,
        NOISE_AT,
    ));
    let mut data = tiff::tiff(order, 8, &[tiff::Ifd::new(8, entries, 0)]);
    tiff::place(&mut data, NOISE_AT, &doubles_bytes(order, values));
    data
}

#[test]
fn noise_profile_count_follows_color_planes() {
    let order = Order::Little;
    let s_ = TagIfd::Sensor;
    let four_planes = || cfa_kind(vec![0, 1, 2, 3]);
    let layout = IfdLayout::PreviewIfd0WithSensorSubIfd;
    let eight = [
        1.0e-5, 1.0e-7, 2.0e-5, 2.0e-7, 3.0e-5, 3.0e-7, 4.0e-5, 4.0e-7,
    ];
    let six = flat(&pixel_3a());

    // A CFA plane with four plane colours: 8 values, not 6.
    let s = read(&with(
        desc(order, four_planes(), layout),
        vec![noise(order, s_, &eight)],
    ));
    assert_eq!(
        s.noise_profile.as_ref().map(|p| p.functions.len()),
        Some(4),
        "four plane colours accept count 8"
    );
    let s = read(&with(
        desc(order, four_planes(), layout),
        vec![noise(order, s_, &six)],
    ));
    assert_eq!(s.noise_profile, None, "four plane colours refuse count 6");
    assert_eq!(times_recorded(&s, TAG_NOISE_PROFILE), 1);

    // A CFA plane without CFAPlaneColor: ColorPlanes 3, so 6.
    let s = sensor_of(&cfa_without_plane_color(&six));
    assert_eq!(
        bits(&s.noise_profile),
        bits_of(&pixel_3a()),
        "no CFAPlaneColor accepts 6"
    );
    let s = sensor_of(&cfa_without_plane_color(&eight));
    assert_eq!(s.noise_profile, None, "no CFAPlaneColor refuses 8");

    // LinearRaw with SamplesPerPixel 1: 2 only.
    let s = read(&with(
        mono(order),
        vec![noise(order, s_, &flat(&[canon()]))],
    ));
    assert_eq!(
        bits(&s.noise_profile),
        bits_of(&[canon()]),
        "mono accepts count 2"
    );
    let s = read(&with(
        mono(order),
        vec![noise(order, s_, &[1.0e-5, 1.0e-7, 2.0e-5, 2.0e-7])],
    ));
    assert_eq!(s.noise_profile, None, "mono refuses count 4");
}

// ─────────────────────────────────────────────────────────────────────────────
// AC8 — for_plane
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn for_plane_broadcasts_one_and_indexes_many() {
    let one = NoiseProfile::test_fixture(vec![canon()]);
    for plane in [0, 1, 2, 1_000_000] {
        assert_eq!(one.for_plane(plane), Some(canon()), "plane {plane}");
    }
    let functions = pixel_7_pro();
    let three = NoiseProfile::test_fixture(functions.to_vec());
    for (plane, expected) in functions.iter().enumerate() {
        assert_eq!(three.for_plane(plane), Some(*expected), "plane {plane}");
    }
    assert_eq!(three.for_plane(3), None);
}

// ─────────────────────────────────────────────────────────────────────────────
// AC9 — baseline_exposure_ev
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn baseline_exposure_ev_is_exact() {
    let ev = |exposure: Option<Rational>, offset: Option<Rational>| {
        let mut s = Sensor::test_fixture();
        s.baseline_exposure = exposure;
        s.baseline_exposure_offset = offset;
        s.baseline_exposure_ev()
    };
    // The expression DEC-110 item 7 fixes, computed here.
    let term = |x: Rational| f64::from(x.num) / f64::from(x.den);

    assert_eq!(ev(None, None).to_bits(), 0.0f64.to_bits(), "neither");
    assert_eq!(
        ev(Some(r(-33177, 65536)), None).to_bits(),
        (-0.5062408447265625f64).to_bits(),
        "the K-3 III"
    );
    assert_eq!(
        ev(Some(r(-33177, 65536)), None).to_bits(),
        term(r(-33177, 65536)).to_bits()
    );
    assert_eq!(
        ev(Some(r(1, 3)), None).to_bits(),
        (1.0f64 / 3.0).to_bits(),
        "1/3 in f64"
    );
    assert_eq!(
        ev(Some(r(-1, 2)), Some(r(1, 2))).to_bits(),
        (term(r(-1, 2)) + term(r(1, 2))).to_bits(),
        "-1/2 plus the offset 1/2"
    );
    assert_eq!(
        ev(Some(r(-1, 2)), Some(r(1, 2))).to_bits(),
        0.0f64.to_bits()
    );

    // A malformed offset reads as None, so it counts 0.0: read through a real
    // file, not set by hand.
    let order = Order::Little;
    let s = read(&with(
        mono(order),
        vec![
            srational(order, TagIfd::Ifd0, TAG_BASELINE_EXPOSURE, -1, 2),
            srational(order, TagIfd::Ifd0, TAG_BASELINE_EXPOSURE_OFFSET, 1, 0),
        ],
    ));
    assert_eq!(s.baseline_exposure_offset, None);
    assert_eq!(
        s.baseline_exposure_ev().to_bits(),
        term(r(-1, 2)).to_bits(),
        "-1/2 with a malformed offset"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// AC10 — nothing applies the new fields
// ─────────────────────────────────────────────────────────────────────────────

/// Every output of the three develop entries for one file, with each result.
fn develop_all(file: &[u8]) -> Vec<String> {
    let container = Container::parse(file).expect("parses");
    let sensor = container.sensor().expect("sensor");
    let mut plane = vec![0u16; (W * H) as usize];
    unpack_into(&sensor, container.byte_order(), file, &mut plane).expect("unpacks");
    let out = output_dimensions(&sensor)
        .map(|(w, h)| w as usize * h as usize)
        .unwrap_or(0);
    let mut mono_dst = vec![0u16; out];
    let mono = develop_into(&sensor, &plane, &mut mono_dst);
    let mut colour_dst = vec![0u16; out * 3];
    let colour = develop_color_into(&sensor, &plane, &mut colour_dst);
    let mut linear_dst = vec![0f32; (W * H * 3) as usize];
    let linear = srgb_linear_plane_f32_into(&sensor, &plane, &mut linear_dst);
    let linear_bits: Vec<u32> = linear_dst.iter().map(|v| v.to_bits()).collect();
    vec![
        format!("develop_into {mono:?} {mono_dst:?}"),
        format!("develop_color_into {colour:?} {colour_dst:?}"),
        format!("srgb_linear_plane_f32_into {linear:?} {linear_bits:?}"),
    ]
}

#[test]
fn new_tags_change_no_develop_output() {
    let order = Order::Little;
    for (name, base, profile) in [
        ("mono", mono(order), flat(&[canon()])),
        ("RGGB", rggb(order), flat(&pixel_7_pro())),
    ] {
        let well_formed = vec![
            srational(order, TagIfd::Ifd0, TAG_BASELINE_EXPOSURE, -33177, 65536),
            srational(order, TagIfd::Ifd0, TAG_BASELINE_EXPOSURE_OFFSET, 1, 2),
            noise(order, TagIfd::Sensor, &profile),
        ];
        let malformed = vec![
            srational(order, TagIfd::Ifd0, TAG_BASELINE_EXPOSURE, 1, 0),
            raw(
                TagIfd::Ifd0,
                TAG_BASELINE_EXPOSURE_OFFSET,
                TYPE_DOUBLE,
                1,
                doubles_bytes(order, &[0.5]),
            ),
            noise(order, TagIfd::Sensor, &[f64::NAN, 1.0e-7]),
        ];
        let without = develop_all(&write(&base));
        let with_good_file = write(&with(base.clone(), well_formed));
        let s = sensor_of(&with_good_file);
        assert!(
            s.baseline_exposure.is_some() && s.noise_profile.is_some(),
            "{name}: the well-formed fixture must carry the tags"
        );
        assert_eq!(
            develop_all(&with_good_file),
            without,
            "{name}: well-formed tags changed an output"
        );
        assert_eq!(
            develop_all(&write(&with(base.clone(), malformed))),
            without,
            "{name}: malformed tags changed an output"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC15 — what the writer writes reads back
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "write")]
#[test]
fn written_baseline_exposure_reads_back() {
    use irradiance::dng::write::write_to_vec;
    let (w, h) = (cfa::PLANE_W, cfa::PLANE_H);
    for exposure in [Some(r(-33177, 65536)), None] {
        let mut o = cfa::mono_options();
        o.baseline_exposure = exposure;
        let file = write_to_vec(&cfa::plane(w, h), w, h, &o, cfa::BUDGET).expect("writes");
        let s = sensor_of(&file);
        assert_eq!(s.baseline_exposure, exposure);
        assert_eq!(s.baseline_exposure_offset, None);
        assert!(s.malformed_tags.is_empty(), "{:?}", s.malformed_tags);
    }
}

#[cfg(feature = "write")]
#[test]
fn written_noise_profile_reads_back() {
    use irradiance::dng::write::write_to_vec;
    let (w, h) = (cfa::PLANE_W, cfa::PLANE_H);
    let one = [canon()];
    let three = pixel_7_pro();
    for functions in [&one[..], &three[..], &[][..]] {
        let mut o = cfa::cfa_options(&cfa::RGGB);
        o.noise_profile = functions;
        let file = write_to_vec(&cfa::plane(w, h), w, h, &o, cfa::BUDGET).expect("writes");
        let s = sensor_of(&file);
        let expected = if functions.is_empty() {
            None
        } else {
            bits_of(functions)
        };
        assert_eq!(
            bits(&s.noise_profile),
            expected,
            "{} function(s)",
            functions.len()
        );
        assert!(s.malformed_tags.is_empty(), "{:?}", s.malformed_tags);
    }
}
