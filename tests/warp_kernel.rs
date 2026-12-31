//! `SPEC-129` (`DEC-106`): the lens-correction warp's kernel is an option,
//! `DevelopOptions::warp_kernel`, and `warp::apply_warp_with_into` takes it.
//!
//! Tier A throughout: every fixture is synthetic. The oracles are:
//!
//! - **pins from outside the library**: digests and rows computed by the
//!   design's prototype (`docs/reviews/2026-12-30-ir-review-01/probe/`), some of
//!   them checkable by hand. A pin that misses is reported, never re-recorded;
//! - **a second implementation**, [`reference`], written here from `DEC-106`
//!   item 3, with every tap clamped on its own and no fast path. It shares no
//!   code with the library's sampler, and
//!   [`the_reference_is_red_on_each_mutant`] shows it tells the kernel from
//!   nine wrong ones;
//! - **the bounds** the design set for overshoot and noise before any build.

#[path = "support/developed_mix.rs"]
mod developed_mix;
#[path = "support/dng_writer.rs"]
mod dng_writer;
#[path = "support/opcode.rs"]
mod opcode_support;
#[path = "support/tiff.rs"]
mod tiff;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use developed_mix::{
    ca_list, ca_scenes, developed, mixed_plane, odd_warped, options, oracle_of_mixed,
    oracle_with_list3, set_list, tall_warped, w_list, with_mix, FixtureFn, LUMINANCE,
};
use irradiance::develop::{
    develop_into, develop_with_into, develop_with_into_threaded, develop_with_scratch_into,
    develop_with_scratch_into_threaded, output_dimensions_with, scratch_len, scratch_len_threaded,
    DevelopOptions, Framing,
};
use irradiance::ifd::{ActiveArea, DefaultCropOrigin, DefaultCropSize, Sensor};
use irradiance::opcode::WarpRect;
use irradiance::warp::{apply_warp_into, apply_warp_with_into, WarpKernel};
use irradiance::DEVELOP_VERSION;

// ─────────────────────────────────────────────────────────────────────────────
// Allocation counting (as `tests/develop_scratch_alloc.rs`): thread-local, so
// tests running in parallel do not disturb each other.
// ─────────────────────────────────────────────────────────────────────────────

struct Counting;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    /// The smallest size, in bytes, that counts.
    static AT_LEAST: Cell<usize> = const { Cell::new(0) };
}

fn record(size: usize) {
    if COUNTING.try_with(Cell::get).unwrap_or(false)
        && size >= AT_LEAST.try_with(Cell::get).unwrap_or(0)
    {
        let _ = ALLOCATIONS.try_with(|c| c.set(c.get() + 1));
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

/// `f`'s result and the allocations of at least `at_least` bytes this thread
/// made while it ran.
fn counted<T>(at_least: usize, f: impl FnOnce() -> T) -> (T, usize) {
    AT_LEAST.with(|c| c.set(at_least));
    ALLOCATIONS.with(|c| c.set(0));
    COUNTING.with(|c| c.set(true));
    let out = f();
    COUNTING.with(|c| c.set(false));
    (out, ALLOCATIONS.with(Cell::get))
}

// ─────────────────────────────────────────────────────────────────────────────
// The spec's fixtures
// ─────────────────────────────────────────────────────────────────────────────

const F1_KR: [f64; 4] = [
    0.999251106,
    -0.06137651287726358,
    -0.09391554139336016,
    0.05588200921529175,
];
const F2_KR: [f64; 4] = [1.05, 0.0, 0.0, 0.0];
const QUARTER: [f64; 4] = [0.25, 0.0, 0.0, 0.0];
const HUNDREDTH: [f64; 4] = [0.01, 0.0, 0.0, 0.0];

const BOTH: [WarpKernel; 2] = [WarpKernel::Bilinear, WarpKernel::CatmullRom];

/// A `w x h` plane of `f(x, y)`.
fn plane_of(w: u32, h: u32, f: impl Fn(u32, u32) -> u16) -> Vec<u16> {
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| f(x, y))
        .collect()
}

/// F1's and F2's samples, for any plane size.
fn distinct(w: u32, h: u32) -> Vec<u16> {
    plane_of(w, h, |x, y| {
        ((u64::from(x) * 7919 + u64::from(y) * 104_729 + u64::from(x) * u64::from(y) * 31) % 65_536)
            as u16
    })
}

fn warp_at(kr: [f64; 4], cx: f64, cy: f64) -> WarpRect {
    let mut warp = WarpRect::test_fixture();
    warp.kr = kr;
    warp.cx = cx;
    warp.cy = cy;
    warp
}

fn centred(kr: [f64; 4]) -> WarpRect {
    warp_at(kr, 0.5, 0.5)
}

fn warped(warp: &WarpRect, kernel: WarpKernel, w: u32, h: u32, src: &[u16]) -> Vec<u16> {
    let mut dst = vec![0xA5A5u16; src.len()];
    apply_warp_with_into(warp, kernel, w, h, src, &mut dst).expect("the warp applies");
    dst
}

/// FNV-1a 64 over the little-endian samples.
fn fnv(samples: &[u16]) -> u64 {
    samples
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

// ─────────────────────────────────────────────────────────────────────────────
// The reference, from `DEC-106` item 3
// ─────────────────────────────────────────────────────────────────────────────

/// What [`reference`] computes: the kernel, or one of the spec's wrong ones.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Rule {
    Kernel,
    M1Bilinear,
    M2SharperA,
    M3OuterSwapped,
    M4BilinearDown,
    M5Truncated,
    M6OutsideIsZero,
    M7OutsideIsMirrored,
    M9Wrapped,
    M10NoNegatives,
}

fn weights(t: f64, rule: Rule) -> [f64; 4] {
    let t2 = t * t;
    let t3 = t2 * t;
    let w0 = 0.5 * (-t3 + 2.0 * t2 - t);
    let w1 = 0.5 * (3.0 * t3 - 5.0 * t2 + 2.0);
    let w2 = 0.5 * (-3.0 * t3 + 4.0 * t2 + t);
    let w3 = 0.5 * (t3 - t2);
    match rule {
        Rule::M1Bilinear => [0.0, 1.0 - t, t, 0.0],
        Rule::M2SharperA => {
            // The cubic convolution family at a = -0.75 instead of -0.5.
            let a = -0.75;
            [
                a * (t3 - 2.0 * t2 + t),
                (a + 2.0) * t3 - (a + 3.0) * t2 + 1.0,
                -(a + 2.0) * t3 + (2.0 * a + 3.0) * t2 - a * t,
                a * (t2 - t3),
            ]
        }
        Rule::M3OuterSwapped => [w3, w1, w2, w0],
        Rule::M10NoNegatives => [0.0, w1 / (w1 + w2), w2 / (w1 + w2), 0.0],
        _ => [w0, w1, w2, w3],
    }
}

/// The coordinate a tap at `i` reads on an axis of `n` samples; `None` reads 0.
fn tap(i: i64, n: i64, rule: Rule) -> Option<i64> {
    if (0..n).contains(&i) {
        return Some(i);
    }
    match rule {
        Rule::M6OutsideIsZero => None,
        Rule::M7OutsideIsMirrored => {
            let mirrored = if i < 0 { -i } else { 2 * (n - 1) - i };
            Some(mirrored.clamp(0, n - 1))
        }
        _ => Some(i.clamp(0, n - 1)),
    }
}

/// One sample at source position `(x, y)` of a `w x h` image. `read(column,
/// row)` is the value of a tap, whose clamping is `read`'s job.
fn sample(
    (w, h): (u32, u32),
    (x, y): (f64, f64),
    rule: Rule,
    read: impl Fn(i64, i64) -> f64,
) -> u16 {
    let x = x.clamp(0.0, f64::from(w - 1));
    let y = y.clamp(0.0, f64::from(h - 1));
    let (x0, y0) = (x.floor(), y.floor());
    let across = weights(x - x0, rule);
    let down = weights(
        y - y0,
        if rule == Rule::M4BilinearDown {
            Rule::M1Bilinear
        } else {
            rule
        },
    );
    let (x0, y0) = (x0 as i64, y0 as i64);
    // Columns first, each top to bottom; then their sums left to right.
    let mut columns = [0.0f64; 4];
    for (i, column) in columns.iter_mut().enumerate() {
        let v: Vec<f64> = (0..4)
            .map(|j| read(x0 - 1 + i as i64, y0 - 1 + j))
            .collect();
        *column = down[0] * v[0] + down[1] * v[1] + down[2] * v[2] + down[3] * v[3];
    }
    let sum = across[0] * columns[0]
        + across[1] * columns[1]
        + across[2] * columns[2]
        + across[3] * columns[3];
    match rule {
        Rule::M5Truncated => sum.floor().clamp(0.0, 65535.0) as u16,
        // Through a signed integer, because a cast from `f64` saturates.
        Rule::M9Wrapped => (sum + 0.5).floor() as i64 as u16,
        _ => (sum + 0.5).floor().clamp(0.0, 65535.0) as u16,
    }
}

/// The source position of pixel `(x, y)`: the radial map of DNG 1.7.0.0
/// section 6.4.1, as `src/warp.rs`'s module docs state it.
fn source(warp: &WarpRect, w: u32, h: u32, x: u32, y: u32) -> (f64, f64) {
    let (x1, y1) = (f64::from(w - 1), f64::from(h - 1));
    let (cx, cy) = (warp.cx * x1, warp.cy * y1);
    let m = cx
        .abs()
        .max((x1 - cx).abs())
        .hypot(cy.abs().max((y1 - cy).abs()));
    let (fx, fy) = (f64::from(x), f64::from(y));
    if m == 0.0 {
        return (fx, fy);
    }
    let (dx, dy) = ((fx - cx) / m, (fy - cy) / m);
    let r2 = dx * dx + dy * dy;
    let [k0, k1, k2, k3] = warp.kr;
    let f = k0 + k1 * r2 + k2 * r2 * r2 + k3 * r2 * r2 * r2;
    (cx + f * (fx - cx), cy + f * (fy - cy))
}

/// The whole warp of a `w x h` plane by `rule`.
fn reference(warp: &WarpRect, w: u32, h: u32, src: &[u16], rule: Rule) -> Vec<u16> {
    plane_of(w, h, |x, y| {
        sample((w, h), source(warp, w, h, x, y), rule, |c, r| {
            match (tap(c, i64::from(w), rule), tap(r, i64::from(h), rule)) {
                (Some(c), Some(r)) => f64::from(src[(r * i64::from(w) + c) as usize]),
                _ => 0.0,
            }
        })
    })
}

fn differing(a: &[u16], b: &[u16]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(a, b)| a != b).count()
}

// ─────────────────────────────────────────────────────────────────────────────
// AC1 to AC6: the kernel itself
// ─────────────────────────────────────────────────────────────────────────────

/// AC1. Green before the kernel exists: it guards the default.
#[test]
fn default_kernel_is_bilinear_and_unchanged() {
    assert_eq!(WarpKernel::default(), WarpKernel::Bilinear);
    assert_eq!(DevelopOptions::default().warp_kernel, WarpKernel::Bilinear);
    assert_eq!(DEVELOP_VERSION, "9");
    let src = distinct(61, 47);
    for (name, kr, pin) in [
        ("F1", F1_KR, 0xe02b_f862_f533_5bfc_u64),
        ("F2", F2_KR, 0x53a5_1663_625a_43cf),
    ] {
        let warp = centred(kr);
        let mut plain = vec![0u16; src.len()];
        apply_warp_into(&warp, 61, 47, &src, &mut plain).expect("the warp applies");
        assert_eq!(fnv(&plain), pin, "{name} through apply_warp_into");
        let with = warped(&warp, WarpKernel::Bilinear, 61, 47, &src);
        assert_eq!(fnv(&with), pin, "{name} through apply_warp_with_into");
    }
}

/// AC2: the prototype's digests, and two rows that follow by hand from the
/// weights at 1/4, 1/2 and 3/4 (`36375 = 6000 + 54000 * 9/16`,
/// `2625 = 6000 - 54000 / 16`).
#[test]
fn catmull_rom_matches_the_design_pins() {
    let kernel = WarpKernel::CatmullRom;
    let bright = |low, high| plane_of(17, 9, move |x, _| if x == 8 { high } else { low });
    let rows: [(&str, Vec<u16>, [u16; 17]); 2] = [
        (
            "F3",
            bright(6000, 60000),
            [
                6000, 4734, 2625, 2203, 6000, 18234, 36375, 52828, 60000, 52828, 36375, 18234,
                6000, 2203, 2625, 4734, 6000,
            ],
        ),
        (
            "F4",
            bright(0, 65535),
            [
                0, 0, 0, 0, 0, 14848, 36863, 56831, 65535, 56831, 36863, 14848, 0, 0, 0, 0, 0,
            ],
        ),
    ];
    for (name, src, want) in rows {
        let got = warped(&centred(QUARTER), kernel, 17, 9, &src);
        for (y, row) in got.chunks(17).enumerate() {
            assert_eq!(row, want, "{name} row {y}");
        }
    }
    let src = distinct(61, 47);
    for (name, kr, pin) in [
        ("F1", F1_KR, 0x1944_6593_3278_a19c_u64),
        ("F2", F2_KR, 0x2165_a19e_57c5_3af1),
    ] {
        let got = fnv(&warped(&centred(kr), kernel, 61, 47, &src));
        assert_eq!(got, pin, "{name}: got {got:#018x}");
    }
}

/// AC3: the library equals the reference on every sample of F1 and F2, and of
/// every plane from 1x1 to 6x6, where most taps are clamped.
#[test]
fn catmull_rom_equals_the_reference() {
    let mut compared = 0usize;
    let mut check = |warp: &WarpRect, w: u32, h: u32| {
        let src = distinct(w, h);
        let got = warped(warp, WarpKernel::CatmullRom, w, h, &src);
        let want = reference(warp, w, h, &src, Rule::Kernel);
        assert_eq!(got, want, "{w}x{h} {warp:?}");
        compared += want.len();
    };
    for kr in [F1_KR, F2_KR] {
        check(&centred(kr), 61, 47);
    }
    let small = [
        centred(F1_KR),
        centred(F2_KR),
        centred(QUARTER),
        centred([0.7, 0.0, 0.0, 0.0]),
        warp_at([1.0, -0.35, 0.12, -0.04], 0.3, 0.8),
    ];
    for warp in &small {
        for h in 1..=6 {
            for w in 1..=6 {
                check(warp, w, h);
            }
        }
    }
    // The planes from 1x1 to 6x6 hold (1 + .. + 6)^2 = 441 samples.
    assert_eq!(compared, 2 * 61 * 47 + small.len() * 441);
}

/// AC3's red-proof: each wrong kernel differs from the library on its fixture,
/// at exactly the number of samples the design's prototype counted; the right
/// one (the negative control) at none.
#[test]
fn the_reference_is_red_on_each_mutant() {
    let src = distinct(61, 47);
    let cases = [
        ("F1", F1_KR, Rule::Kernel, 0),
        ("F2", F2_KR, Rule::Kernel, 0),
        ("F1", F1_KR, Rule::M1Bilinear, 2816),
        ("F1", F1_KR, Rule::M2SharperA, 2835),
        ("F1", F1_KR, Rule::M3OuterSwapped, 2852),
        ("F1", F1_KR, Rule::M4BilinearDown, 2789),
        ("F1", F1_KR, Rule::M5Truncated, 1411),
        ("F2", F2_KR, Rule::M6OutsideIsZero, 205),
        ("F2", F2_KR, Rule::M7OutsideIsMirrored, 209),
        ("F1", F1_KR, Rule::M9Wrapped, 30),
        ("F1", F1_KR, Rule::M10NoNegatives, 2866),
    ];
    let mut misses = Vec::new();
    for (name, kr, rule, want) in cases {
        let warp = centred(kr);
        let library = warped(&warp, WarpKernel::CatmullRom, 61, 47, &src);
        let mutant = reference(&warp, 61, 47, &src, rule);
        let got = differing(&library, &mutant);
        eprintln!("{rule:?} on {name}: {got} of {} differ", src.len());
        if got != want {
            misses.push(format!("{rule:?} on {name}: {got} differ, not {want}"));
        }
        if rule == Rule::M5Truncated {
            let largest = library
                .iter()
                .zip(&mutant)
                .map(|(a, b)| a.abs_diff(*b))
                .max();
            assert!(largest <= Some(1), "M5 is off by one at most: {largest:?}");
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}

/// AC4, first half: the weights sum to one, so a flat plane of any value stays
/// flat. (The second half is `src/warp.rs`'s
/// `catmull_rom_at_integers_is_the_source`.)
#[test]
fn constant_planes_are_unchanged() {
    let warp = centred([0.7, 0.0, 0.0, 0.0]);
    for value in 0..=u16::MAX {
        let src = [value; 16];
        for kernel in BOTH {
            let mut dst = [!value; 16];
            apply_warp_with_into(&warp, kernel, 4, 4, &src, &mut dst).expect("the warp applies");
            assert_eq!(dst, src, "{kernel:?} at {value}");
        }
    }
}

/// AC5: how far a step from 20000 to 40000 overshoots, at a straight edge (F5)
/// and at a corner (F6).
#[test]
fn overshoot_is_inside_its_bounds() {
    let edge = plane_of(256, 9, |x, _| if x < 128 { 20000 } else { 40000 });
    let corner = plane_of(
        256,
        256,
        |x, y| {
            if x >= 128 && y >= 128 {
                40000
            } else {
                20000
            }
        },
    );
    let over = |kernel, h, src: &[u16]| {
        let out = warped(&centred(HUNDREDTH), kernel, 256, h, src);
        i32::from(*out.iter().max().expect("samples")) - 40000
    };
    assert_eq!(over(WarpKernel::Bilinear, 9, &edge), 0);
    assert_eq!(over(WarpKernel::Bilinear, 256, &corner), 0);
    let (f5, f6) = (
        over(WarpKernel::CatmullRom, 9, &edge),
        over(WarpKernel::CatmullRom, 256, &corner),
    );
    eprintln!("overshoot of a 20000 step: edge {f5}, corner {f6}");
    assert!((1400..=1500).contains(&f5), "F5: {f5}");
    assert!(f5 < f6 && f6 <= 3100, "F6: {f6}");
}

/// SPEC-129/FU-2: the larger overshoots the kernel's docs state, for a step of
/// 20000: a two-pixel line, a two-by-two dot, and the worst pattern there is,
/// bright exactly where the kernel's weight is positive. Halfway between
/// pixels the weights on one axis are -1/16, 9/16, 9/16, -1/16, so the bounds
/// are 1/8, 17/64 and 9/32 of the step.
#[test]
fn small_details_overshoot_by_the_documented_amounts() {
    let inner = |v: u32| v == 127 || v == 128;
    let outer = |v: u32| v == 126 || v == 129;
    let level = |bright: bool| if bright { 40000 } else { 20000 };
    let line = plane_of(256, 256, |x, _| level(inner(x)));
    let dot = plane_of(256, 256, |x, y| level(inner(x) && inner(y)));
    let worst = plane_of(256, 256, |x, y| {
        level((inner(x) && inner(y)) || (outer(x) && outer(y)))
    });
    for (name, src, bound) in [
        ("line", &line, 2500),
        ("dot", &dot, 5312),
        ("worst", &worst, 5625),
    ] {
        let over = |kernel| {
            let out = warped(&centred(HUNDREDTH), kernel, 256, 256, src);
            i32::from(*out.iter().max().expect("samples")) - 40000
        };
        assert_eq!(over(WarpKernel::Bilinear), 0, "{name}");
        let got = over(WarpKernel::CatmullRom);
        eprintln!("overshoot of a 20000 step: {name} {got}");
        // The nearest position is 0.005 of a pixel from halfway.
        assert!((bound - 5..=bound).contains(&got), "{name}: {got}");
    }
}

/// AC6: how much of white noise's standard deviation each kernel keeps, away
/// from the outer 32 pixels.
#[test]
fn noise_kept_is_inside_its_bounds() {
    const N: u32 = 1024;
    // xorshift32, fixed seed; the high bits, uniform over 24000..=40383.
    let mut state = 0x1234_5678u32;
    let src: Vec<u16> = (0..N * N)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            24_000 + (state >> 18) as u16
        })
        .collect();
    let deviation = |p: &[u16]| {
        let inner: Vec<f64> = (32..N - 32)
            .flat_map(|y| (32..N - 32).map(move |x| (y * N + x) as usize))
            .map(|i| f64::from(p[i]))
            .collect();
        let mean = inner.iter().sum::<f64>() / inner.len() as f64;
        (inner.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / inner.len() as f64).sqrt()
    };
    let warp = centred([0.999251106, -0.107, 0.0, 0.0]);
    let base = deviation(&src);
    for (kernel, want) in [(WarpKernel::Bilinear, 0.67), (WarpKernel::CatmullRom, 0.82)] {
        let kept = deviation(&warped(&warp, kernel, N, N, &src)) / base;
        eprintln!("{kernel:?} keeps {kept:.4} of white noise");
        assert!((kept - want).abs() <= 0.02, "{kernel:?} keeps {kept:.4}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC7 and AC8: the kernel reaches every path of the develop
// ─────────────────────────────────────────────────────────────────────────────

/// The mono fixture: a 47x36 plane whose `ActiveArea` is 40x30, inset on every
/// side, with 65535 everywhere outside it, and a `DefaultCrop` that reaches the
/// area's right and bottom edges.
const RAW: (u32, u32) = (47, 36);
const LEFT: u32 = 3;
const TOP: u32 = 2;
const ACTIVE: (u32, u32) = (40, 30);
/// `(x, y, width, height)` inside the `ActiveArea`.
const CROP: (u32, u32, u32, u32) = (5, 4, 35, 26);
/// Keeps the outer taps of the border pixels outside the `ActiveArea` (M8).
const NEAR_ONE: [f64; 4] = [0.99, 0.0, 0.0, 0.0];

fn mono_sensor(kr: Option<[f64; 4]>, fix: bool, orientation: u32) -> Sensor {
    let mut s = Sensor::test_fixture();
    (s.width, s.height) = RAW;
    s.bits_per_sample = 16;
    s.black_level = Some(64);
    s.white_level = Some(60_000);
    s.white_levels = vec![60_000];
    s.active_area = Some(ActiveArea {
        top: TOP,
        left: LEFT,
        bottom: TOP + ACTIVE.1,
        right: LEFT + ACTIVE.0,
    });
    let (x, y, width, height) = CROP;
    s.default_crop_origin = Some(DefaultCropOrigin { x, y });
    s.default_crop_size = Some(DefaultCropSize { width, height });
    s.orientation = Some(orientation);
    if fix {
        s.opcode_list_1 = Some(opcode_support::single_fix_bad_pixels_constant_list(0, 0, 0));
        s.opcode_lists[0] = true;
    }
    if let Some(kr) = kr {
        s.opcode_list_3 = Some(opcode_support::single_warp_rectilinear_list(
            kr,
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

/// Distinct samples in the `ActiveArea`, every seventh 0 (the fix's constant),
/// and 65535 in the masked border.
fn mono_plane() -> Vec<u16> {
    plane_of(RAW.0, RAW.1, |x, y| {
        let inside = (LEFT..LEFT + ACTIVE.0).contains(&x) && (TOP..TOP + ACTIVE.1).contains(&y);
        let i = y * RAW.0 + x;
        match (inside, i % 7) {
            (false, _) => 65535,
            (true, 3) => 0,
            (true, _) => (200 + i * 7919 % 50_000) as u16,
        }
    })
}

fn develop(s: &Sensor, src: &[u16], o: &DevelopOptions) -> Vec<u16> {
    let (w, h) = output_dimensions_with(s, o).expect("dimensions");
    let mut dst = vec![0xD5D5u16; (w * h) as usize];
    develop_with_into(s, src, &mut dst, o).expect("develops");
    dst
}

/// `o` with `kernel`.
fn under(o: &DevelopOptions, kernel: WarpKernel) -> DevelopOptions {
    let mut o = *o;
    o.warp_kernel = kernel;
    o
}

/// The rectangle `(x, y, w, h)` of an `ActiveArea` plane, then TIFF's
/// `Orientation`, written out here.
fn crop_and_orient(area: &[u16], (x0, y0, w, h): (u32, u32, u32, u32), o: u32) -> Vec<u16> {
    let at = |x: u32, y: u32| area[((y0 + y) * ACTIVE.0 + x0 + x) as usize];
    let (ow, oh) = if o <= 4 { (w, h) } else { (h, w) };
    plane_of(ow, oh, |x, y| match o {
        1 => at(x, y),
        2 => at(w - 1 - x, y),
        3 => at(w - 1 - x, h - 1 - y),
        4 => at(x, h - 1 - y),
        5 => at(y, x),
        6 => at(y, h - 1 - x),
        7 => at(w - 1 - y, h - 1 - x),
        _ => at(w - 1 - y, x),
    })
}

/// AC7, first half: the mono develop is normalise, then `apply_warp_with_into`
/// over the `ActiveArea`, then the crop and orientation, on both raw paths.
///
/// The normalised `ActiveArea` is the develop at `warp_alpha` 0, which applies
/// no warp and so no kernel.
#[test]
fn mono_develop_honours_the_kernel() {
    let src = mono_plane();
    let mut cases = 0;
    for fix in [false, true] {
        let mut flat = options(Framing::FullActiveArea, false, 0.0);
        flat.warp_kernel = WarpKernel::CatmullRom;
        let area = develop(&mono_sensor(None, fix, 1), &src, &flat);
        assert_eq!(area.len(), (ACTIVE.0 * ACTIVE.1) as usize);
        for kr in [F1_KR, NEAR_ONE] {
            for alpha in [0.5, 1.0] {
                let warp = centred(kr).lerp(alpha);
                let want = warped(&warp, WarpKernel::CatmullRom, ACTIVE.0, ACTIVE.1, &area);
                for (framing, rect) in [
                    (Framing::StandardCrop, CROP),
                    (Framing::FullActiveArea, (0, 0, ACTIVE.0, ACTIVE.1)),
                ] {
                    for orientation in 1..=8 {
                        for apply in [true, false] {
                            let s = mono_sensor(Some(kr), fix, orientation);
                            let o = options(framing, apply, alpha);
                            let label = format!("fix {fix} {kr:?} o{orientation} {o:?}");
                            let got = develop(&s, &src, &under(&o, WarpKernel::CatmullRom));
                            let turned = if apply { orientation } else { 1 };
                            assert_eq!(got, crop_and_orient(&want, rect, turned), "{label}");
                            let bilinear = develop(&s, &src, &under(&o, WarpKernel::Bilinear));
                            assert_ne!(got, bilinear, "{label}: the kernel changed nothing");
                            cases += 1;
                        }
                    }
                }
            }
        }
        // M8: with the fix the warp reads a window of the raw plane. Clamping
        // the taps to that plane instead of the `ActiveArea` pulls the 65535
        // border into every pixel of the area's perimeter, 2 * 40 + 2 * 28.
        if fix {
            let warp = centred(NEAR_ONE);
            let plane_clamped = plane_of(ACTIVE.0, ACTIVE.1, |x, y| {
                let at = source(&warp, ACTIVE.0, ACTIVE.1, x, y);
                sample(ACTIVE, at, Rule::Kernel, |c, r| {
                    let inside = (0..i64::from(ACTIVE.0)).contains(&c)
                        && (0..i64::from(ACTIVE.1)).contains(&r);
                    if inside {
                        f64::from(area[(r * i64::from(ACTIVE.0) + c) as usize])
                    } else {
                        65535.0
                    }
                })
            });
            let o = under(
                &options(Framing::FullActiveArea, false, 1.0),
                WarpKernel::CatmullRom,
            );
            let got = develop(&mono_sensor(Some(NEAR_ONE), true, 1), &src, &o);
            let n = differing(&got, &plane_clamped);
            eprintln!("M8: {n} of {} differ", got.len());
            assert_eq!((n, got.len()), (136, 1200), "M8");
        }
    }
    assert_eq!(cases, 2 * 2 * 2 * 2 * 8 * 2);
}

/// AC7, second half (`DEC-106` item 6): the developed mix equals the mono
/// develop of the mixed plane under the same kernel, and the kernel changes it
/// (M11). On a one-set warp, and on a per-plane one, whose red and blue step
/// stays bilinear: the oracle's mixed plane has it applied already.
#[test]
fn developed_mix_honours_the_kernel() {
    let grid = || {
        (1..=8u32).flat_map(|orientation| {
            [Framing::StandardCrop, Framing::FullActiveArea]
                .into_iter()
                .flat_map(move |f| [0.5, 1.0].map(|alpha| (orientation, options(f, true, alpha))))
        })
    };
    let mut cases = 0;
    for (name, fixture) in [
        ("odd, warped", odd_warped as FixtureFn),
        ("tall, warped", tall_warped),
    ] {
        let (mut s, src) = fixture();
        let mixed = mixed_plane(&s, &src, &LUMINANCE);
        for (orientation, o) in grid() {
            s.orientation = Some(orientation);
            let [bilinear, cubic] = BOTH.map(|kernel| {
                let o = under(&o, kernel);
                let got = developed(&s, &src, LUMINANCE, &o).expect("develops");
                let want = oracle_of_mixed(&s, &mixed, &o).expect("the oracle develops");
                assert_eq!(got, want, "{name} o{orientation} {o:?}");
                got
            });
            assert_ne!(bilinear, cubic, "{name} o{orientation} {o:?}");
            cases += 1;
        }
    }
    for (name, mut s, src, cx, cy) in ca_scenes() {
        set_list(&mut s, 3, Some(ca_list(cx, cy, 1)));
        let mixed = mixed_plane(&s, &src, &LUMINANCE);
        for (orientation, o) in grid() {
            s.orientation = Some(orientation);
            let [bilinear, cubic] = BOTH.map(|kernel| {
                let o = under(&o, kernel);
                let got = developed(&s, &src, LUMINANCE, &o).expect("develops");
                let want = oracle_with_list3(&s, &mixed, &o, Some(w_list(cx, cy)))
                    .expect("the oracle develops");
                assert_eq!(got, want, "CA {name} o{orientation} {o:?}");
                got
            });
            assert_ne!(bilinear, cubic, "CA {name} o{orientation} {o:?}");
            cases += 1;
        }
    }
    assert_eq!(cases, (2 + 3) * 8 * 2 * 2);
}

/// AC8: one output at 1, 2, 3 and 8 threads through both the allocating and the
/// scratch entries, with `Bilinear`'s scratch length and allocation count.
#[test]
fn threads_and_scratch_agree() {
    let mono = mono_plane();
    let (mut mix, mix_src) = odd_warped();
    mix.orientation = Some(6);
    let mut scenes: Vec<(&str, Sensor, &[u16], DevelopOptions)> = Vec::new();
    for framing in [Framing::StandardCrop, Framing::FullActiveArea] {
        let o = options(framing, true, 1.0);
        for orientation in [1, 6] {
            for (name, fix) in [("mono", false), ("mono, fixed", true)] {
                let s = mono_sensor(Some(F1_KR), fix, orientation);
                scenes.push((name, s, &mono, o));
            }
        }
        scenes.push(("mix", mix.clone(), &mix_src, with_mix(&o, LUMINANCE)));
    }
    for (name, s, src, o) in &scenes {
        let [bilinear, cubic] = BOTH.map(|kernel| {
            let o = under(o, kernel);
            let label = format!("{name} {o:?}");
            let want = develop(s, src, &o);
            let mut counts = Vec::new();

            let mut dst = vec![0u16; want.len()];
            let (r, n) = counted(0, || develop_with_into(s, src, &mut dst, &o));
            r.expect("develops");
            let len = scratch_len(s, &o).expect("a scratch length");
            counts.push((len, n));

            let mut scratch = vec![0xA5A5u16; len];
            dst.fill(0);
            let (r, n) = counted(0, || {
                develop_with_scratch_into(s, src, &mut dst, &mut scratch, &o)
            });
            r.expect("develops");
            assert_eq!(dst, want, "{label}: scratch");
            assert_eq!(n, 0, "{label}: the scratch form allocates nothing");

            for threads in [1, 2, 3, 8] {
                let len = scratch_len_threaded(s, &o, threads).expect("a scratch length");
                dst.fill(0);
                develop_with_into_threaded(s, src, &mut dst, &o, threads).expect("develops");
                assert_eq!(dst, want, "{label}: {threads} threads");
                // One buffer, the scratch, as for `Bilinear`. Spawning threads also
                // makes small allocations whose number varies from run to
                // run, so with threads only buffers of that size are counted.
                let at_least = if threads == 1 { 0 } else { len * 2 };
                let (r, n) = counted(at_least, || {
                    develop_with_into_threaded(s, src, &mut dst, &o, threads)
                });
                r.expect("develops");
                assert_eq!(n, 1, "{label}: {threads} threads allocate the scratch");
                counts.push((len, n));

                let mut scratch = vec![0xA5A5u16; len];
                dst.fill(0);
                develop_with_scratch_into_threaded(s, src, &mut dst, &mut scratch, &o, threads)
                    .expect("develops");
                assert_eq!(dst, want, "{label}: {threads} threads, scratch");
            }
            (want, counts)
        });
        assert_eq!(bilinear.1, cubic.1, "{name}: scratch lengths, allocations");
        assert_ne!(bilinear.0, cubic.0, "{name}: the kernel changed nothing");
    }
    assert_eq!(scenes.len(), 10);
}

/// AC8, last sentence (`DEC-106` item 4): with no warp, an identity warp or
/// `warp_alpha` 0 the option does nothing, on the develop, the mix and
/// `apply_warp_with_into`.
#[test]
fn kernel_has_no_effect_without_a_warp() {
    let src = mono_plane();
    let identity = [1.0, 0.0, 0.0, 0.0];
    for fix in [false, true] {
        for (name, kr, alpha) in [
            ("no warp", None, 1.0),
            ("identity", Some(identity), 1.0),
            ("alpha 0", Some(F1_KR), 0.0),
        ] {
            let s = mono_sensor(kr, fix, 6);
            for framing in [Framing::StandardCrop, Framing::FullActiveArea] {
                let o = options(framing, true, alpha);
                let [a, b] = BOTH.map(|k| develop(&s, &src, &under(&o, k)));
                assert_eq!(a, b, "{name}, fix {fix}, {framing:?}");
            }
        }
        // And the default options are still `develop_into`.
        let s = mono_sensor(Some(F1_KR), fix, 1);
        let want = develop(&s, &src, &DevelopOptions::default());
        let mut plain = vec![0u16; want.len()];
        develop_into(&s, &src, &mut plain).expect("develops");
        assert_eq!(plain, want);
    }
    let (s, mix_src) = odd_warped();
    let o = options(Framing::StandardCrop, true, 0.0);
    let [a, b] = BOTH.map(|k| developed(&s, &mix_src, LUMINANCE, &under(&o, k)).expect("develops"));
    assert_eq!(a, b, "the mix at alpha 0");

    let plane = distinct(61, 47);
    for kernel in BOTH {
        assert_eq!(
            warped(&centred(identity), kernel, 61, 47, &plane),
            plane,
            "{kernel:?} identity"
        );
    }
}
