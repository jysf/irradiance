//! `SPEC-121` AC6 (`DEC-102` item 5) — the threaded develop's allocations,
//! counted on EVERY thread.
//!
//! Its own test binary, like `tests/develop_scratch_alloc.rs`, but the counter
//! is process-wide (atomics, not thread-locals), because the band threads
//! allocate on their own stacks' behalf and a thread-local counter would never
//! see them. So the tests here take one lock each and count only while they
//! hold it; nothing else in this binary allocates in between. Every `Sensor`,
//! `src`, `dst` and `scratch` is built before counting starts.

#[path = "support/developed_mix.rs"]
mod developed_mix;
#[path = "support/dng_writer.rs"]
mod dng_writer;
#[path = "support/opcode.rs"]
mod opcode_support;
#[path = "support/tiff.rs"]
mod tiff;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

use irradiance::develop::{
    develop_with_into_threaded, develop_with_scratch_into_threaded, output_dimensions_with,
    scratch_len_threaded, DevelopOptions, Framing,
};
use irradiance::ifd::{ActiveArea, DefaultCropOrigin, DefaultCropSize, Sensor};
use irradiance::warp::WarpKernel;

struct Counting;

static COUNTING: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
static LARGEST: AtomicUsize = AtomicUsize::new(0);
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn record(size: usize) {
    if COUNTING.load(Ordering::SeqCst) {
        ALLOCATIONS.fetch_add(1, Ordering::SeqCst);
        BYTES.fetch_add(size, Ordering::SeqCst);
        LARGEST.fetch_max(size, Ordering::SeqCst);
    }
}

// The library's `forbid(unsafe_code)` binds the library crate, not this test
// crate; every method forwards to `System` unchanged.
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

/// `(allocations, bytes, largest single allocation)` made by any thread while
/// `f` runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Counted {
    allocations: usize,
    bytes: usize,
    largest: usize,
}

fn counted<T>(f: impl FnOnce() -> T) -> (T, Counted) {
    ALLOCATIONS.store(0, Ordering::SeqCst);
    BYTES.store(0, Ordering::SeqCst);
    LARGEST.store(0, Ordering::SeqCst);
    COUNTING.store(true, Ordering::SeqCst);
    let out = f();
    COUNTING.store(false, Ordering::SeqCst);
    let c = Counted {
        allocations: ALLOCATIONS.load(Ordering::SeqCst),
        bytes: BYTES.load(Ordering::SeqCst),
        largest: LARGEST.load(Ordering::SeqCst),
    };
    (out, c)
}

/// The band bookkeeping's ceiling, in bytes, for one call: the band queue,
/// the results, the per-band row segments of a transposed output (one slice
/// per output row per band) and the spawned threads' own handles. It scales
/// with the thread count and the output's height, never with its area.
fn bookkeeping_ceiling(threads: usize, out_height: usize) -> usize {
    threads * (16 * out_height + 4096) + 16_384
}

const Q2M_KR: [f64; 4] = [
    0.999_251_106,
    -0.061_376_512_877_263_58,
    -0.093_915_541_393_360_16,
    0.055_882_009_215_291_75,
];

/// A 256 × 192 mono plane, an inset `ActiveArea` and crop, each of the four
/// cases (no opcode, the fix, a warp, both).
fn mono_sensor(fix: bool, warp: bool, orientation: u32) -> Sensor {
    let mut s = Sensor::test_fixture();
    s.width = 256;
    s.height = 192;
    s.bits_per_sample = 16;
    s.black_level = Some(64);
    s.white_level = Some(60_000);
    s.white_levels = vec![60_000];
    s.active_area = Some(ActiveArea {
        top: 4,
        left: 6,
        bottom: 188,
        right: 250,
    });
    s.default_crop_origin = Some(DefaultCropOrigin { x: 5, y: 3 });
    s.default_crop_size = Some(DefaultCropSize {
        width: 230,
        height: 170,
    });
    s.orientation = Some(orientation);
    if fix {
        s.opcode_list_1 = Some(opcode_support::single_fix_bad_pixels_constant_list(0, 0, 0));
        s.opcode_lists[0] = true;
    }
    if warp {
        s.opcode_list_3 = Some(opcode_support::single_warp_rectilinear_list(
            Q2M_KR,
            [0.0, 0.0],
            0.5,
            0.5,
            1,
            0,
        ));
        s.opcode_lists[2] = true;
    }
    s
}

fn mono_plane(s: &Sensor) -> Vec<u16> {
    (0..(s.width * s.height) as usize)
        .map(|i| {
            if i % 7 == 3 {
                0
            } else {
                (200 + (i * 7919) % 50_000) as u16
            }
        })
        .collect()
}

/// Every call the AC covers: the four mono cases and the mix without and with
/// the warp and with the CA step, each in a non-transposing and a transposing
/// orientation and under both warp kernels (`SPEC-129`/FU-1), prepared before
/// counting.
fn calls() -> Vec<(String, Sensor, Vec<u16>, DevelopOptions)> {
    let mut out = Vec::new();
    for orientation in [1, 6] {
        for (fix, warp) in [(false, false), (true, false), (false, true), (true, true)] {
            let s = mono_sensor(fix, warp, orientation);
            let src = mono_plane(&s);
            out.push((
                format!("mono fix {fix} warp {warp} orientation {orientation}"),
                s,
                src,
                DevelopOptions::default(),
            ));
        }
        let d = developed_mix::colour_description(256, 192, [4, 6, 188, 250], [5, 3], [230, 170]);
        let (s, src) = developed_mix::read(&d);
        let mix = developed_mix::with_mix(&DevelopOptions::default(), developed_mix::LUMINANCE);
        let mut plain = s.clone();
        plain.orientation = Some(orientation);
        out.push((
            format!("mix orientation {orientation}"),
            plain,
            src.clone(),
            mix,
        ));
        let mut warped = s.clone();
        warped.orientation = Some(orientation);
        developed_mix::set_list(&mut warped, 3, Some(developed_mix::radial_warp(1)));
        out.push((
            format!("mix warped orientation {orientation}"),
            warped,
            src.clone(),
            mix,
        ));
        let mut ca = s;
        ca.orientation = Some(orientation);
        developed_mix::set_list(&mut ca, 3, Some(developed_mix::ca_list(0.5, 0.5, 0)));
        let mut full = mix;
        full.framing = Framing::StandardCrop;
        out.push((format!("mix CA orientation {orientation}"), ca, src, full));
    }
    let cubic: Vec<_> = out
        .iter()
        .map(|(label, s, src, o)| {
            let mut o = *o;
            o.warp_kernel = WarpKernel::CatmullRom;
            (format!("{label} CatmullRom"), s.clone(), src.clone(), o)
        })
        .collect();
    out.extend(cubic);
    out
}

fn out_len(s: &Sensor, o: &DevelopOptions) -> (usize, usize) {
    let (w, h) = output_dimensions_with(s, o).expect("dimensions");
    ((w as usize) * (h as usize), h as usize)
}

/// AC6: at 0 or 1 thread the threaded scratch form is the single-thread form
/// and allocates nothing on any thread (`DEC-060` §2); at 2 or more it
/// allocates no buffer of samples, only band bookkeeping under
/// [`bookkeeping_ceiling`].
#[test]
fn the_threaded_scratch_form_allocates_only_band_bookkeeping() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    for (label, s, src, o) in calls() {
        let (n, out_height) = out_len(&s, &o);
        for threads in [0usize, 1, 2, 8] {
            let mut dst = vec![0u16; n];
            let mut scratch = vec![0xA5A5u16; scratch_len_threaded(&s, &o, threads).unwrap()];
            let (r, c) = counted(|| {
                develop_with_scratch_into_threaded(&s, &src, &mut dst, &mut scratch, &o, threads)
            });
            assert!(r.is_ok(), "{label} t{threads}: {r:?}");
            if threads <= 1 {
                assert_eq!(c.allocations, 0, "{label} t{threads}: allocated {c:?}");
            } else {
                assert!(
                    c.bytes <= bookkeeping_ceiling(threads, out_height),
                    "{label} t{threads}: {c:?} over {}",
                    bookkeeping_ceiling(threads, out_height)
                );
                // No single allocation the size of a band of output samples.
                assert!(c.largest < 2 * n / threads, "{label} t{threads}: {c:?}");
            }
        }
    }
}

/// AC6: the allocating threaded entry makes one allocation of exactly
/// `scratch_len_threaded` samples (none when it is 0), and otherwise only the
/// scratch form's bookkeeping.
#[test]
fn the_allocating_threaded_entry_allocates_its_scratch_once() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    for (label, s, src, o) in calls() {
        let (n, out_height) = out_len(&s, &o);
        for threads in [1usize, 2, 8] {
            let len = scratch_len_threaded(&s, &o, threads).unwrap();
            let mut dst = vec![0u16; n];
            let (r, c) = counted(|| develop_with_into_threaded(&s, &src, &mut dst, &o, threads));
            assert!(r.is_ok(), "{label} t{threads}: {r:?}");
            if threads == 1 {
                let want = if len == 0 { (0, 0) } else { (1, 2 * len) };
                assert_eq!((c.allocations, c.bytes), want, "{label} t1");
            } else {
                assert!(
                    len == 0 || c.largest == 2 * len,
                    "{label} t{threads}: {c:?}, scratch {len}"
                );
                assert!(
                    c.bytes <= 2 * len + bookkeeping_ceiling(threads, out_height),
                    "{label} t{threads}: {c:?}"
                );
            }
        }
    }
}
