//! `SPEC-061` AC10, oracle 10 (and `SPEC-081` AC8, every metadata option set;
//! `SPEC-082` AC9, a preview too; `SPEC-102` AC11, a CFA write too;
//! `SPEC-103` AC10, every colour tag too; `SPEC-104` AC10, every raw-image tag
//! too) — `written_len` and `write_into` perform no heap
//! allocation (`DEC-075` §9, the `DEC-016` promise applied to the writer).
//!
//! Its own test binary on purpose: the counting `#[global_allocator]` below
//! sees every allocation in this process, so no other test may share it. The
//! inputs and the destination are built BEFORE counting starts; only the two
//! calls are counted. `just test` also runs this binary in the debug profile,
//! where LLVM cannot delete a dead allocation (SPEC-072).

#[path = "support/opcode.rs"]
mod opcode;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use irradiance::dng::write::{
    write_into, written_len, CfaPattern, ExifBlock, Framing, JpegPreview, JpegPreviewColor,
    WriteOptions,
};
use irradiance::ifd::{ActiveArea, DefaultCropOrigin, DefaultCropSize, NoiseFunction, Rational};
use opcode::{opcode_list, raw_opcode, single_fix_bad_pixels_constant_list};

struct Counting;

// Thread-local, switch and count both, so each test counts only the
// allocations its OWN THREAD makes between the two switches; the harness's own threads cannot make this flaky. A `const`
// thread-local needs no lazy initialisation, so reading it never allocates.
thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

fn counting() -> bool {
    COUNTING.try_with(Cell::get).unwrap_or(false)
}

fn set_counting(on: bool) {
    COUNTING.with(|c| c.set(on));
}

fn count_one() {
    let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
}

fn allocations_so_far() -> usize {
    ALLOCATIONS.with(Cell::get)
}

// The library's `forbid(unsafe_code)` binds the library crate, not this test
// crate. `GlobalAlloc` is an unsafe trait, so implementing it needs
// `unsafe impl`; every method forwards to `System` unchanged, which upholds
// `GlobalAlloc`'s contract exactly as `System` does.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if counting() {
            count_one();
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if counting() {
            count_one();
        }
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if counting() {
            count_one();
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn written_len_and_write_into_allocate_nothing() {
    let (w, h) = (256u32, 256u32);
    let samples: Vec<u16> = (0..w * h).map(|i| (i * 7) as u16).collect();
    let list_1 = single_fix_bad_pixels_constant_list(0, 0, 0);
    let list_2 = opcode_list(&[raw_opcode(99, 0x0103_0000, 1, &[1, 2, 3])]);
    let list_3 = opcode_list(&[raw_opcode(1, 0x0104_0000, 0, &[0; 68])]);
    let active = ActiveArea {
        top: 4,
        left: 6,
        bottom: 250,
        right: 252,
    };
    let masked = [
        ActiveArea {
            top: 0,
            left: 0,
            bottom: 4,
            right: 256,
        },
        ActiveArea {
            top: 4,
            left: 0,
            bottom: 250,
            right: 6,
        },
    ];
    let blacks = [60, 61, 62, 63];
    // SPEC-081: an odd-length block (empty Exif IFD at 0, GPS IFD at 6) and
    // an XMP packet.
    let block = [0u8; 13];
    let xmp = b"<x:xmpmeta xmlns:x='adobe:ns:meta/'/>";
    // SPEC-082: an odd-length synthetic JPEG (the writer reads two bytes).
    let jpeg = [0xFF, 0xD8, 1, 2, 3, 0xFF, 0xD9];

    let mut total_calls = 0;
    for framing in [
        Framing::FullSensor,
        Framing::FullActiveArea,
        Framing::StandardCrop,
    ] {
        // Every option set.
        let mut o = WriteOptions::default();
        o.framing = framing;
        o.active_area = Some(active);
        o.default_crop = Some((
            DefaultCropOrigin { x: 2, y: 3 },
            DefaultCropSize {
                width: 200,
                height: 180,
            },
        ));
        o.orientation = 8;
        o.black_level = &blacks;
        o.black_level_repeat_dim = Some([2, 2]);
        o.white_level = 16383;
        if framing == Framing::FullSensor {
            o.masked_areas = &masked;
        }
        o.opcode_list_1 = Some(&list_1);
        o.opcode_list_2 = Some(&list_2);
        o.opcode_list_3 = Some(&list_3);
        o.unique_camera_model = Some("Allocation Monochrome");
        // SPEC-081 AC8: every metadata option set.
        let mut exif = ExifBlock::default();
        exif.bytes = &block;
        exif.exif_ifd = Some(0);
        exif.gps_ifd = Some(6);
        o.exif_block = Some(exif);
        o.xmp = Some(xmp);
        o.make = Some("Allocation");
        o.model = Some("Monochrome");
        o.software = Some("irradiance");
        o.date_time = Some("2026:11:24 10:00:00");
        o.artist = Some("");
        o.copyright = Some("    ");
        o.localized_camera_model = Some("Allocation Monochrome");
        o.camera_serial_number = Some("0001");
        o.baseline_exposure = Some(Rational { num: -1, den: 2 });
        o.baseline_noise = Some(Rational { num: 1, den: 1 });
        o.baseline_sharpness = Some(Rational { num: 3, den: 2 });
        o.linear_response_limit = Some(Rational { num: 1, den: 1 });
        // SPEC-082 AC9: a preview, YCbCr so its BitsPerSample is out of line.
        let mut preview = JpegPreview::default();
        preview.jpeg = &jpeg;
        preview.width = 64;
        preview.height = 48;
        preview.color = JpegPreviewColor::YCbCr;
        o.preview = Some(preview);

        // Sized outside the count, by a first uncounted query.
        let len = written_len(&samples, w, h, &o, 1 << 20).expect("valid input");
        let mut dst = vec![0u8; len];

        set_counting(true);
        let counted_len = written_len(&samples, w, h, &o, 1 << 20);
        let written = write_into(&samples, w, h, &o, 1 << 20, &mut dst);
        // A refusal is part of the contract too: no allocation on Err.
        let refused = written_len(&samples, w, h, &WriteOptions::default(), 1 << 20);
        set_counting(false);
        total_calls += 3;

        assert_eq!(counted_len.ok(), Some(len));
        assert!(written.is_ok(), "{framing:?}: {written:?}");
        assert!(refused.is_err());
        std::hint::black_box(&dst);
    }
    let allocations = allocations_so_far();
    assert_eq!(total_calls, 9);
    assert_eq!(
        allocations, 0,
        "written_len/write_into allocated {allocations} time(s); DEC-075 §9 requires none"
    );

    // Negative control: the counter does count. Without this, a broken
    // allocator hook would make the zero above vacuous.
    set_counting(true);
    let v: Vec<u8> = std::hint::black_box(Vec::with_capacity(64));
    set_counting(false);
    drop(v);
    assert!(
        allocations_so_far() > allocations,
        "the counting allocator missed a Vec allocation"
    );
}

/// `SPEC-102` AC11: a CFA write with rational levels, `AsShotNeutral`, every
/// SPEC-081 field and a preview allocates nothing, and nor does any refusal
/// SPEC-102 added.
#[test]
fn ac11_cfa_write_allocates_nothing() {
    let (w, h) = (64u32, 48u32);
    let samples: Vec<u16> = (0..w * h).map(|i| (i * 7) as u16).collect();
    let r = |num, den| Rational { num, den };
    let matrix = [r(1, 2); 9];
    let neutral = [r(1, 2), r(1, 1), r(2, 3)];
    let exact = [
        r(262_172, 256),
        r(262_224, 256),
        r(262_223, 256),
        r(262_178, 256),
    ];
    let list_1 = single_fix_bad_pixels_constant_list(0, 0, 0);
    let list_3 = opcode_list(&[raw_opcode(1, 0x0104_0000, 0, &[0; 68])]);
    let block = [0u8; 13];
    let xmp = b"<x:xmpmeta xmlns:x='adobe:ns:meta/'/>";
    let jpeg = [0xFF, 0xD8, 1, 2, 3, 0xFF, 0xD9];
    let area = |top, left| ActiveArea {
        top,
        left,
        bottom: 46,
        right: 60,
    };

    let mut good = WriteOptions::default();
    good.unique_camera_model = Some("Allocation Bayer");
    good.active_area = Some(area(2, 4));
    good.cfa = Some(CfaPattern::new([2, 2], &[0, 1, 1, 2]));
    good.color_matrix_1 = &matrix;
    good.as_shot_neutral = &neutral;
    good.black_level_repeat_dim = Some([2, 2]);
    good.black_level_exact = &exact;
    good.opcode_list_1 = Some(&list_1);
    good.opcode_list_3 = Some(&list_3);
    let mut exif = ExifBlock::default();
    exif.bytes = &block;
    exif.exif_ifd = Some(0);
    exif.gps_ifd = Some(6);
    good.exif_block = Some(exif);
    good.xmp = Some(xmp);
    good.make = Some("Allocation");
    good.model = Some("Bayer");
    good.software = Some("irradiance");
    good.date_time = Some("2026:12:31 10:00:00");
    good.artist = Some("");
    good.copyright = Some("    ");
    good.localized_camera_model = Some("Allocation Bayer");
    good.camera_serial_number = Some("0001");
    good.baseline_exposure = Some(r(-1, 2));
    good.baseline_noise = Some(r(1, 1));
    good.baseline_sharpness = Some(r(3, 2));
    good.linear_response_limit = Some(r(1, 1));
    let mut preview = JpegPreview::default();
    preview.jpeg = &jpeg;
    preview.width = 64;
    preview.height = 48;
    preview.color = JpegPreviewColor::YCbCr;
    good.preview = Some(preview);

    // One refusal per reason, each from the good options.
    let with = |f: &dyn Fn(&mut WriteOptions<'_>)| {
        let mut o = good.clone();
        f(&mut o);
        o
    };
    let shape = |repeat_dim, pattern: &'static [u8], plane_color: &'static [u8]| {
        let mut p = CfaPattern::new(repeat_dim, pattern);
        p.plane_color = plane_color;
        Some(p)
    };
    let refusals = [
        with(&|o| o.black_level = &[1, 2, 3, 4]),
        with(&|o| o.black_level_exact = &[]),
        with(&|o| o.black_level_exact = &[Rational { num: -1, den: 1 }; 4]),
        with(&|o| o.cfa = shape([0, 2], &[], &[0, 1, 2])),
        with(&|o| o.cfa = shape([2, 2], &[0], &[0, 1, 2])),
        with(&|o| o.cfa = shape([2, 2], &[0, 1, 1, 2], &[0, 1, 1])),
        with(&|o| o.cfa = shape([2, 2], &[0, 1, 1, 3], &[0, 1, 2])),
        with(&|o| o.cfa = shape([2, 2], &[0, 0, 1, 2], &[0, 1, 2])),
        with(&|o| o.cfa = None),
        with(&|o| o.color_matrix_1 = &[]),
        with(&|o| o.color_matrix_1 = &[Rational { num: 1, den: 1 }; 8]),
        with(&|o| o.color_matrix_1 = &[Rational { num: 1, den: 0 }; 9]),
        with(&|o| o.as_shot_neutral = &[Rational { num: 1, den: 1 }; 2]),
        with(&|o| o.as_shot_neutral = &[Rational { num: 0, den: 1 }; 3]),
        with(&|o| {
            o.active_area = Some(ActiveArea {
                top: 3,
                left: 4,
                bottom: 46,
                right: 60,
            })
        }),
    ];

    for framing in [
        Framing::FullSensor,
        Framing::FullActiveArea,
        Framing::StandardCrop,
    ] {
        let o = with(&|o| o.framing = framing);
        let len = written_len(&samples, w, h, &o, 1 << 20).expect("valid input");
        let mut dst = vec![0u8; len];
        set_counting(true);
        let counted_len = written_len(&samples, w, h, &o, 1 << 20);
        let written = write_into(&samples, w, h, &o, 1 << 20, &mut dst);
        set_counting(false);
        assert_eq!(counted_len.ok(), Some(len));
        assert!(written.is_ok(), "{framing:?}: {written:?}");
        std::hint::black_box(&dst);
    }
    for (i, o) in refusals.iter().enumerate() {
        set_counting(true);
        let refused = written_len(&samples, w, h, o, 1 << 20);
        let refused_write = write_into(&samples, w, h, o, 1 << 20, &mut []);
        set_counting(false);
        assert!(
            refused.is_err() && refused_write.is_err(),
            "refusal {i}: {refused:?}"
        );
    }
    let allocations = allocations_so_far();
    assert_eq!(allocations, 0, "a CFA write or refusal allocated");

    // Negative control: this thread's counter does count.
    set_counting(true);
    let v: Vec<u8> = std::hint::black_box(Vec::with_capacity(64));
    set_counting(false);
    drop(v);
    assert!(allocations_so_far() > allocations);
}

/// `SPEC-103` AC10: a CFA write with every option set, its ten colour tags
/// among them, allocates nothing, and nor does any refusal it added.
#[test]
fn ac10_full_colour_write_allocates_nothing() {
    let (w, h) = (64u32, 48u32);
    let samples: Vec<u16> = (0..w * h).map(|i| (i * 7) as u16).collect();
    let r = |num, den| Rational { num, den };
    let matrix = [r(1, 2); 9];
    let triple = [r(1, 2), r(1, 1), r(2, 3)];
    let list_1 = single_fix_bad_pixels_constant_list(0, 0, 0);
    let list_2 = opcode_list(&[raw_opcode(99, 0x0103_0000, 1, &[1, 2, 3])]);
    let list_3 = opcode_list(&[raw_opcode(1, 0x0104_0000, 0, &[0; 68])]);
    let block = [0u8; 13];
    let jpeg = [0xFF, 0xD8, 1, 2, 3, 0xFF, 0xD9];
    let masked = [ActiveArea {
        top: 0,
        left: 0,
        bottom: 2,
        right: 64,
    }];
    let too_long = "s".repeat(1025);

    let mut good = WriteOptions::default();
    good.active_area = Some(ActiveArea {
        top: 2,
        left: 4,
        bottom: 46,
        right: 60,
    });
    good.default_crop = Some((
        DefaultCropOrigin { x: 2, y: 2 },
        DefaultCropSize {
            width: 40,
            height: 30,
        },
    ));
    good.orientation = 6;
    good.black_level_repeat_dim = Some([2, 2]);
    good.black_level_exact = &[Rational { num: 1, den: 2 }; 4];
    good.white_level = 16383;
    good.opcode_list_1 = Some(&list_1);
    good.opcode_list_2 = Some(&list_2);
    good.opcode_list_3 = Some(&list_3);
    good.unique_camera_model = Some("Allocation Colour");
    let mut exif = ExifBlock::default();
    exif.bytes = &block;
    exif.exif_ifd = Some(0);
    exif.gps_ifd = Some(6);
    good.exif_block = Some(exif);
    good.xmp = Some(b"<x/>");
    good.make = Some("Allocation");
    good.model = Some("Colour");
    good.software = Some("irradiance");
    good.date_time = Some("2026:12:31 10:00:00");
    good.artist = Some("");
    good.copyright = Some("    ");
    good.localized_camera_model = Some("Allocation Colour");
    good.camera_serial_number = Some("0001");
    good.baseline_exposure = Some(r(-1, 2));
    good.baseline_noise = Some(r(1, 1));
    good.baseline_sharpness = Some(r(3, 2));
    good.linear_response_limit = Some(r(1, 1));
    let mut preview = JpegPreview::default();
    preview.jpeg = &jpeg;
    (preview.width, preview.height) = (64, 48);
    good.preview = Some(preview);
    good.cfa = Some(CfaPattern::new([2, 2], &[0, 1, 1, 2]));
    good.color_matrix_1 = &matrix;
    good.color_matrix_2 = &matrix;
    good.camera_calibration_1 = &matrix;
    good.camera_calibration_2 = &matrix;
    good.analog_balance = &triple;
    good.as_shot_neutral = &triple;
    good.calibration_illuminant_1 = Some(17);
    good.calibration_illuminant_2 = Some(21);
    good.camera_calibration_signature = Some("com.example");
    good.profile_calibration_signature = Some("com.example");
    good.forward_matrix_1 = &matrix;
    good.forward_matrix_2 = &matrix;

    let with = |f: &dyn Fn(&mut WriteOptions<'_>)| {
        let mut o = good.clone();
        f(&mut o);
        o
    };
    // No CFA, and nothing but `f`'s tag.
    let mono = |f: &dyn Fn(&mut WriteOptions<'_>)| {
        let mut o = WriteOptions::default();
        o.unique_camera_model = Some("Allocation Mono");
        f(&mut o);
        o
    };
    const SHORT: &[Rational] = &[Rational { num: 1, den: 1 }; 2];
    const ZERO_DEN: &[Rational] = &[Rational { num: 1, den: 0 }; 9];
    let mut refusals = vec![
        with(&|o| o.color_matrix_2 = SHORT),
        with(&|o| o.color_matrix_2 = ZERO_DEN),
        with(&|o| o.camera_calibration_1 = SHORT),
        with(&|o| o.camera_calibration_1 = ZERO_DEN),
        with(&|o| o.camera_calibration_2 = SHORT),
        with(&|o| o.camera_calibration_2 = ZERO_DEN),
        with(&|o| o.analog_balance = SHORT),
        with(&|o| o.analog_balance = &[Rational { num: 0, den: 1 }; 3]),
        with(&|o| o.camera_calibration_signature = Some("\n")),
        with(&|o| o.profile_calibration_signature = Some("\n")),
        with(&|o| o.forward_matrix_1 = SHORT),
        with(&|o| o.forward_matrix_1 = ZERO_DEN),
        with(&|o| o.forward_matrix_2 = SHORT),
        with(&|o| o.forward_matrix_2 = ZERO_DEN),
        mono(&|o| o.color_matrix_2 = SHORT),
        mono(&|o| o.camera_calibration_1 = SHORT),
        mono(&|o| o.camera_calibration_2 = SHORT),
        mono(&|o| o.analog_balance = SHORT),
        mono(&|o| o.calibration_illuminant_1 = Some(0)),
        mono(&|o| o.calibration_illuminant_2 = Some(0)),
        mono(&|o| o.camera_calibration_signature = Some("")),
        mono(&|o| o.profile_calibration_signature = Some("")),
        mono(&|o| o.forward_matrix_1 = SHORT),
        mono(&|o| o.forward_matrix_2 = SHORT),
    ];
    let mut long = good.clone();
    long.profile_calibration_signature = Some(&too_long);
    refusals.push(long);

    for framing in [
        Framing::FullSensor,
        Framing::FullActiveArea,
        Framing::StandardCrop,
    ] {
        let mut o = good.clone();
        o.framing = framing;
        if framing == Framing::FullSensor {
            o.masked_areas = &masked;
        }
        let len = written_len(&samples, w, h, &o, 1 << 20).expect("valid input");
        let mut dst = vec![0u8; len];
        set_counting(true);
        let counted_len = written_len(&samples, w, h, &o, 1 << 20);
        let written = write_into(&samples, w, h, &o, 1 << 20, &mut dst);
        set_counting(false);
        assert_eq!(counted_len.ok(), Some(len));
        assert!(written.is_ok(), "{framing:?}: {written:?}");
        std::hint::black_box(&dst);
    }
    for (i, o) in refusals.iter().enumerate() {
        set_counting(true);
        let refused = written_len(&samples, w, h, o, 1 << 20);
        let refused_write = write_into(&samples, w, h, o, 1 << 20, &mut []);
        set_counting(false);
        assert!(
            refused.is_err() && refused_write.is_err(),
            "refusal {i}: {refused:?}"
        );
    }
    let allocations = allocations_so_far();
    assert_eq!(allocations, 0, "a colour write or refusal allocated");

    // Negative control: this thread's counter does count.
    set_counting(true);
    let v: Vec<u8> = std::hint::black_box(Vec::with_capacity(64));
    set_counting(false);
    drop(v);
    assert!(allocations_so_far() > allocations);
}

/// `SPEC-104` AC10: a write with every option set, the nine raw-image tags
/// among them, allocates nothing, colour or mono, and nor does any refusal it
/// added.
#[test]
fn ac10_raw_tag_write_allocates_nothing() {
    let (w, h) = (64u32, 48u32);
    let samples: Vec<u16> = (0..w * h).map(|i| (i * 7) as u16).collect();
    let r = |num, den| Rational { num, den };
    let matrix = [r(1, 2); 9];
    let triple = [r(1, 2), r(1, 1), r(2, 3)];
    let list_1 = single_fix_bad_pixels_constant_list(0, 0, 0);
    let list_2 = opcode_list(&[raw_opcode(99, 0x0103_0000, 1, &[1, 2, 3])]);
    let list_3 = opcode_list(&[raw_opcode(1, 0x0104_0000, 0, &[0; 68])]);
    let block = [0u8; 13];
    let jpeg = [0xFF, 0xD8, 1, 2, 3, 0xFF, 0xD9];
    let masked = [ActiveArea {
        top: 0,
        left: 0,
        bottom: 2,
        right: 64,
    }];
    let table: Vec<u16> = (0..=65535).collect();
    let too_long = vec![0u16; 65537];

    let mut good = WriteOptions::default();
    good.active_area = Some(ActiveArea {
        top: 2,
        left: 4,
        bottom: 46,
        right: 60,
    });
    good.default_crop = Some((
        DefaultCropOrigin { x: 2, y: 2 },
        DefaultCropSize {
            width: 40,
            height: 30,
        },
    ));
    good.orientation = 6;
    good.black_level_repeat_dim = Some([2, 2]);
    good.black_level_exact = &[Rational { num: 1, den: 2 }; 4];
    good.white_level = 16383;
    good.opcode_list_1 = Some(&list_1);
    good.opcode_list_2 = Some(&list_2);
    good.opcode_list_3 = Some(&list_3);
    good.unique_camera_model = Some("Allocation Raw Tags");
    let mut exif = ExifBlock::default();
    exif.bytes = &block;
    exif.exif_ifd = Some(0);
    exif.gps_ifd = Some(6);
    good.exif_block = Some(exif);
    good.xmp = Some(b"<x/>");
    good.make = Some("Allocation");
    good.model = Some("Raw Tags");
    good.software = Some("irradiance");
    good.date_time = Some("2026:12:31 10:00:00");
    good.artist = Some("");
    good.copyright = Some("    ");
    good.localized_camera_model = Some("Allocation Raw Tags");
    good.camera_serial_number = Some("0001");
    good.baseline_exposure = Some(r(-1, 2));
    good.baseline_noise = Some(r(1, 1));
    good.baseline_sharpness = Some(r(3, 2));
    good.linear_response_limit = Some(r(1, 1));
    let mut preview = JpegPreview::default();
    preview.jpeg = &jpeg;
    (preview.width, preview.height) = (64, 48);
    good.preview = Some(preview);
    good.cfa = Some(CfaPattern::new([2, 2], &[0, 1, 1, 2]));
    good.color_matrix_1 = &matrix;
    good.color_matrix_2 = &matrix;
    good.camera_calibration_1 = &matrix;
    good.camera_calibration_2 = &matrix;
    good.analog_balance = &triple;
    good.as_shot_neutral = &triple;
    good.calibration_illuminant_1 = Some(17);
    good.calibration_illuminant_2 = Some(21);
    good.camera_calibration_signature = Some("com.example");
    good.profile_calibration_signature = Some("com.example");
    good.forward_matrix_1 = &matrix;
    good.forward_matrix_2 = &matrix;

    let noise = |scale, offset| NoiseFunction { scale, offset };
    let functions = [noise(2.5e-4, 1.5e-7), noise(1.25e-4, 0.0), noise(1.0, 1.0)];
    let bad_last = [noise(1.0, 0.0), noise(1.0, 0.0), noise(f64::NAN, 0.0)];
    good.linearization_table = &table;
    good.default_scale = Some([r(3, 2), r(1, 1)]);
    good.bayer_green_split = Some(500);
    good.anti_alias_strength = Some(r(7, 10));
    good.shadow_scale = Some(r(4, 5));
    good.best_quality_scale = Some(r(5, 4));
    good.raw_data_unique_id = Some([0xA5; 16]);
    good.noise_profile = &functions;
    good.default_user_crop = Some([r(1, 4), r(1, 8), r(3, 4), r(7, 8)]);

    // The same write as a mono plane: no CFA and no colour tag.
    let mut mono = good.clone();
    mono.cfa = None;
    mono.color_matrix_1 = &[];
    mono.color_matrix_2 = &[];
    mono.camera_calibration_1 = &[];
    mono.camera_calibration_2 = &[];
    mono.analog_balance = &[];
    mono.as_shot_neutral = &[];
    mono.calibration_illuminant_1 = None;
    mono.calibration_illuminant_2 = None;
    mono.camera_calibration_signature = None;
    mono.profile_calibration_signature = None;
    mono.forward_matrix_1 = &[];
    mono.forward_matrix_2 = &[];
    mono.bayer_green_split = None;
    mono.noise_profile = &functions[..1];

    let mut refusals = Vec::new();
    macro_rules! refuse {
        ($base:ident, $field:ident = $value:expr) => {
            let mut o = $base.clone();
            o.$field = $value;
            refusals.push(o);
        };
    }
    refuse!(mono, bayer_green_split = Some(0));
    refuse!(good, linearization_table = &table[..1]);
    refuse!(good, linearization_table = &too_long);
    refuse!(good, default_scale = Some([r(1, 1), r(1, 0)]));
    refuse!(good, anti_alias_strength = Some(r(1, 0)));
    refuse!(good, shadow_scale = Some(r(-1, 1)));
    refuse!(good, best_quality_scale = Some(r(1, 0)));
    refuse!(good, noise_profile = &functions[..2]);
    refuse!(mono, noise_profile = &functions);
    refuse!(good, noise_profile = &bad_last);
    refuse!(good, default_user_crop = Some([r(1, 0); 4]));
    refuse!(good, default_user_crop = Some([r(1, 2); 4]));

    for framing in [
        Framing::FullSensor,
        Framing::FullActiveArea,
        Framing::StandardCrop,
    ] {
        for base in [&good, &mono] {
            let mut o = base.clone();
            o.framing = framing;
            if framing == Framing::FullSensor {
                o.masked_areas = &masked;
            }
            let len = written_len(&samples, w, h, &o, 1 << 20).expect("valid input");
            let mut dst = vec![0u8; len];
            set_counting(true);
            let counted_len = written_len(&samples, w, h, &o, 1 << 20);
            let written = write_into(&samples, w, h, &o, 1 << 20, &mut dst);
            set_counting(false);
            assert_eq!(counted_len.ok(), Some(len));
            assert!(written.is_ok(), "{framing:?}: {written:?}");
            std::hint::black_box(&dst);
        }
    }
    for (i, o) in refusals.iter().enumerate() {
        set_counting(true);
        let refused = written_len(&samples, w, h, o, 1 << 20);
        let refused_write = write_into(&samples, w, h, o, 1 << 20, &mut []);
        set_counting(false);
        assert!(
            refused.is_err() && refused_write.is_err(),
            "refusal {i}: {refused:?}"
        );
    }
    let allocations = allocations_so_far();
    assert_eq!(allocations, 0, "a raw-tag write or refusal allocated");

    // Negative control: this thread's counter does count.
    set_counting(true);
    let v: Vec<u8> = std::hint::black_box(Vec::with_capacity(64));
    set_counting(false);
    drop(v);
    assert!(allocations_so_far() > allocations);
}
