//! `SPEC-109` AC10 (`DEC-093`): the warped colour develop's largest live
//! allocation is a ring of camera rows, not an `ActiveArea`-sized camera
//! buffer, and no allocation is the size of the `w·h` green plane. `SPEC-111`
//! AC7 (`DEC-094`): no colour entry's largest allocation grows with the
//! plane's height.
//!
//! Its own test binary on purpose (the `tests/develop_scratch_alloc.rs`
//! pattern), with one difference: the threaded entry allocates on the threads
//! it spawns, so the switch and the record are process-wide atomics, not
//! thread-locals. So nothing else may run while a test counts: each
//! `#[test]` here holds [`SERIAL`] for its whole body. `src` and `dst` are
//! built before counting.
//!
//! Run in the debug profile too (`app.just`'s third test command), so
//! opt-level 3 cannot delete an allocation and hide it.
//!
//! **Tier A**: a synthetic 64 × 256 RGGB sensor, no corpus.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

use irradiance::color::{
    develop_color_f32_into, develop_color_f32_into_threaded, develop_color_into,
    develop_color_into_threaded, mono_mix_plane_into, mono_mix_plane_rows_into,
    srgb_linear_plane_f32_into, srgb_linear_plane_into, srgb_linear_plane_rows_f32_into,
    srgb_linear_plane_rows_into,
};
use irradiance::demosaic::demosaic_into_threaded;
use irradiance::develop::output_dimensions;
use irradiance::ifd::{Cfa, Rational, Sensor};

/// Held by each `#[test]` for its whole body: the counters are process-wide,
/// so two tests counting at once would see each other's allocations.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    // A test that panicked while holding it poisons it; the guard is still good.
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

struct Counting;

static COUNTING: AtomicBool = AtomicBool::new(false);
static LARGEST: AtomicUsize = AtomicUsize::new(0);

fn record(size: usize) {
    if COUNTING.load(Ordering::Relaxed) {
        LARGEST.fetch_max(size, Ordering::Relaxed);
    }
}

// The library's `forbid(unsafe_code)` binds the library crate, not this test
// crate. `GlobalAlloc` is an unsafe trait, so implementing it needs
// `unsafe impl`; every method forwards to `System` unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Run `f` with counting on and return the largest single allocation (bytes)
/// any thread made meanwhile.
fn largest_allocation(f: impl FnOnce()) -> usize {
    LARGEST.store(0, Ordering::SeqCst);
    COUNTING.store(true, Ordering::SeqCst);
    f();
    COUNTING.store(false, Ordering::SeqCst);
    LARGEST.load(Ordering::SeqCst)
}

const W: u32 = 64;
const H: u32 = 256;

/// A mandatory `WarpRectilinear` (`N = 3`, red's and blue's sets differ from
/// green's, so the CA step runs) whose reach is well under a row.
fn warp_list() -> Vec<u8> {
    warp_list_with([
        [1.002, -0.001, 0.0, 0.0],
        [1.0, -0.002, 0.0, 0.0],
        [0.998, -0.001, 0.0, 0.0],
    ])
}

/// A mandatory `WarpRectilinear` with the radial sets `sets` (red, green,
/// blue) and the optical centre in the middle.
fn warp_list_with(sets: [[f64; 4]; 3]) -> Vec<u8> {
    let mut params = 3u32.to_be_bytes().to_vec();
    for kr in sets {
        for v in kr.into_iter().chain([0.0, 0.0]) {
            params.extend_from_slice(&v.to_be_bytes());
        }
    }
    for v in [0.5f64, 0.5] {
        params.extend_from_slice(&v.to_be_bytes());
    }
    let mut list = 1u32.to_be_bytes().to_vec();
    let len = u32::try_from(params.len()).expect("params fit a u32");
    for word in [1u32, 0x0103_0000, 0, len] {
        list.extend_from_slice(&word.to_be_bytes());
    }
    list.extend_from_slice(&params);
    list
}

fn warped_sensor() -> Sensor {
    let mut sensor = plain_sensor(H);
    sensor.opcode_list_3 = Some(warp_list());
    sensor.opcode_lists[2] = true;
    sensor
}

/// The fixture without a warp, `W × height`.
fn plain_sensor(height: u32) -> Sensor {
    let mut sensor = Sensor::test_fixture();
    sensor.width = W;
    sensor.height = height;
    sensor.photometric = 32803;
    // `Cfa` is `#[non_exhaustive]` (DEC-052): start from the dev-only fixture.
    let mut cfa = Cfa::test_fixture();
    cfa.pattern = vec![0, 1, 1, 2];
    sensor.color_filter = Some(cfa);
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
    sensor.black_level = Some(0);
    sensor.white_level = Some(u32::from(u16::MAX));
    sensor
}

/// AC10: at T = 1 and T = 4 the warped colour develop's largest allocation is
/// at most a quarter of the `3·A` camera buffer, and smaller than the `w·h`
/// green plane. On `main` (the full buffer and plane) it fails.
#[test]
fn the_warped_colour_develop_allocates_rings_not_buffers() {
    let _serial = serial();
    let sensor = warped_sensor();
    let src: Vec<u16> = (0..W * H)
        .map(|i| u16::try_from((i * 7919 + 1234) % 50000 + 3000).expect("fits"))
        .collect();
    let (ow, oh) = output_dimensions(&sensor).expect("fixture geometry is valid");
    let n = usize::try_from(ow * oh * 3).expect("fits");
    let pixels = usize::try_from(W * H).expect("fits");
    let camera_bytes = pixels * 3 * size_of::<u16>();
    let green_bytes = pixels * size_of::<u16>();

    let mut single = vec![0u16; n];
    let mut threaded = vec![0u16; n];
    let largest_single = largest_allocation(|| {
        develop_color_into(&sensor, &src, &mut single).expect("warped develop");
    });
    let largest_threaded = largest_allocation(|| {
        develop_color_into_threaded(&sensor, &src, &mut threaded, 4).expect("threaded develop");
    });
    assert!(single == threaded, "the threaded form gives the same bytes");
    for (threads, largest) in [(1, largest_single), (4, largest_threaded)] {
        assert!(
            largest <= camera_bytes / 4,
            "T = {threads}: largest allocation {largest} B, camera buffer {camera_bytes} B"
        );
        assert!(
            largest < green_bytes,
            "T = {threads}: largest allocation {largest} B, green plane {green_bytes} B"
        );
    }
}

/// A mosaic for a `W × height` plane.
fn source(height: u32) -> Vec<u16> {
    (0..W * height)
        .map(|i| u16::try_from((i * 7919 + 1234) % 50000 + 3000).expect("fits"))
        .collect()
}

/// The largest single allocation (bytes) of every entry `SPEC-111` moves onto
/// the green ring, run on `sensor` (`W × height`), by name.
fn largest_by_entry(sensor: &Sensor, height: u32) -> Vec<(&'static str, usize)> {
    let src = source(height);
    let (ow, oh) = output_dimensions(sensor).expect("fixture geometry is valid");
    let colour_len = usize::try_from(ow * oh * 3).expect("fits");
    let pixels = usize::try_from(W * height).expect("fits");
    let band = 100..164u32;
    let band_pixels = usize::try_from(W * (band.end - band.start)).expect("fits");
    let weights = [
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
    let mut out = Vec::new();
    let mut u16s = vec![0u16; colour_len.max(pixels * 3)];
    let mut f32s = vec![0f32; colour_len.max(pixels * 3)];
    let mut run = |name: &'static str, f: &mut dyn FnMut(&mut [u16], &mut [f32])| {
        let largest = largest_allocation(|| f(&mut u16s, &mut f32s));
        out.push((name, largest));
    };
    // The unwarped colour develop and its threaded form. With a mandatory
    // warp these are `SPEC-109`'s warped colour develop instead, already on
    // the ring (the test above); its per-crop-row bounds table (16 bytes a
    // row) is not green and not this spec's, so it is left out here.
    let warped = sensor.opcode_list_3.is_some();
    if !warped {
        run("develop_color_into", &mut |u, _| {
            develop_color_into(sensor, &src, &mut u[..colour_len]).expect("develop");
        });
        run("develop_color_f32_into", &mut |_, f| {
            develop_color_f32_into(sensor, &src, &mut f[..colour_len]).expect("develop");
        });
        run("develop_color_into_threaded T=4", &mut |u, _| {
            develop_color_into_threaded(sensor, &src, &mut u[..colour_len], 4).expect("develop");
        });
        run("develop_color_f32_into_threaded T=4", &mut |_, f| {
            develop_color_f32_into_threaded(sensor, &src, &mut f[..colour_len], 4)
                .expect("develop");
        });
    }
    run("srgb_linear_plane_into", &mut |u, _| {
        srgb_linear_plane_into(sensor, &src, &mut u[..pixels * 3]).expect("plane");
    });
    run("srgb_linear_plane_f32_into", &mut |_, f| {
        srgb_linear_plane_f32_into(sensor, &src, &mut f[..pixels * 3]).expect("plane");
    });
    run("mono_mix_plane_into", &mut |u, _| {
        mono_mix_plane_into(sensor, &src, &weights, &mut u[..pixels]).expect("mix");
    });
    // Over the whole height, then over rows 100 to 164.
    for (rows, n) in [(0..height, pixels), (band, band_pixels)] {
        let r = rows.clone();
        run("srgb_linear_plane_rows_into", &mut |u, _| {
            srgb_linear_plane_rows_into(sensor, &src, r.clone(), &mut u[..n * 3]).expect("rows");
        });
        let r = rows.clone();
        run("srgb_linear_plane_rows_f32_into", &mut |_, f| {
            srgb_linear_plane_rows_f32_into(sensor, &src, r.clone(), &mut f[..n * 3])
                .expect("rows");
        });
        let r = rows.clone();
        run("mono_mix_plane_rows_into", &mut |u, _| {
            mono_mix_plane_rows_into(sensor, &src, &weights, r.clone(), &mut u[..n]).expect("rows");
        });
    }
    // `demosaic_into` refuses a mandatory warp, so the plain fixture only.
    if !warped {
        run("demosaic_into_threaded T=4", &mut |u, _| {
            demosaic_into_threaded(sensor, &src, &mut u[..pixels * 3], 4).expect("demosaic");
        });
    }
    out
}

/// A CA warp whose reach stays under one pixel at both heights: red's and
/// blue's sets still differ from green's, so the CA step runs, but the CA
/// halo `H` and the warped develop's camera-row ring (both sized by the warp's
/// reach in pixels, which grows with the frame) are the same at 256 and 1,024
/// rows. [`warp_list`]'s reach grows from `H = 2` to `H = 3` between them,
/// which is the warp's, not green's.
fn short_reach_warp_list() -> Vec<u8> {
    warp_list_with([
        [1.000_02, 0.0, 0.0, 0.0],
        [1.0, -0.000_01, 0.0, 0.0],
        [0.999_98, 0.0, 0.0, 0.0],
    ])
}

/// SPEC-111 AC7 (`DEC-094`): on the fixture at heights 256 and 1,024 (width
/// 64), plain and with a CA warp, every colour entry's largest single
/// allocation is the same at both heights and under 64 rows of green
/// (`W·64·2` bytes): the unwarped colour develop and its threaded form, the
/// three sensor-geometry planes, their `_rows_` forms over the whole height
/// and over rows 100 to 164, and `demosaic_into_threaded`. Before SPEC-111 the
/// whole-plane and whole-height entries allocated the `w·h` green plane.
#[test]
fn no_colour_entry_allocates_by_the_plane_height() {
    let _serial = serial();
    let bound = usize::try_from(W).expect("fits") * 64 * size_of::<u16>();
    for warped in [false, true] {
        let at = |height: u32| {
            let mut sensor = plain_sensor(height);
            if warped {
                sensor.opcode_list_3 = Some(short_reach_warp_list());
                sensor.opcode_lists[2] = true;
            }
            largest_by_entry(&sensor, height)
        };
        let short = at(256);
        let tall = at(1024);
        assert_eq!(short.len(), tall.len());
        for ((name, small), (_, large)) in short.iter().zip(&tall) {
            assert!(
                small == large,
                "warp {warped}: {name} allocates {small} B at h = 256, {large} B at h = 1024"
            );
            assert!(
                *large < bound,
                "warp {warped}: {name} allocates {large} B, 64 rows of green are {bound} B"
            );
        }
    }
}
