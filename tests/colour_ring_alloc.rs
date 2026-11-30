//! `SPEC-109` AC10 (`DEC-093`): the warped colour develop's largest live
//! allocation is a ring of camera rows, not an `ActiveArea`-sized camera
//! buffer, and no allocation is the size of the `w·h` green plane.
//!
//! Its own test binary on purpose (the `tests/develop_scratch_alloc.rs`
//! pattern), with one difference: the threaded entry allocates on the threads
//! it spawns, so the switch and the record are process-wide atomics, not
//! thread-locals. That is why this binary holds a single `#[test]`: nothing
//! else can run while it counts. `src` and `dst` are built before counting.
//!
//! Run in the debug profile too (`app.just`'s third test command), so
//! opt-level 3 cannot delete an allocation and hide it.
//!
//! **Tier A**: a synthetic 64 × 256 RGGB sensor, no corpus.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use irradiance::color::{develop_color_into, develop_color_into_threaded};
use irradiance::develop::output_dimensions;
use irradiance::ifd::{Cfa, Rational, Sensor};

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
    let sets: [[f64; 4]; 3] = [
        [1.002, -0.001, 0.0, 0.0],
        [1.0, -0.002, 0.0, 0.0],
        [0.998, -0.001, 0.0, 0.0],
    ];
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
    let mut sensor = Sensor::test_fixture();
    sensor.width = W;
    sensor.height = H;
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
    sensor.opcode_list_3 = Some(warp_list());
    sensor.opcode_lists[2] = true;
    sensor
}

/// AC10: at T = 1 and T = 4 the warped colour develop's largest allocation is
/// at most a quarter of the `3·A` camera buffer, and smaller than the `w·h`
/// green plane. On `main` (the full buffer and plane) it fails.
#[test]
fn the_warped_colour_develop_allocates_rings_not_buffers() {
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
