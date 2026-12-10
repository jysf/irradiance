//! Fuzz target for the `OpcodeList` byte-stream parser, `SPEC-017`'s own
//! side of the shared `src/opcode.rs` module (mirrors `SPEC-018`'s
//! `warp_opcode` target, `fuzz_targets/warp_opcode.rs`).
//!
//! Shipped in the SAME change as this spec's parser branch — AGENTS.md §12
//! bar 2. `OpcodeList1`'s bytes come straight from the IFD
//! (`Sensor::opcode_list_1`), attacker-influenced exactly like every other
//! tag payload. The contract is the same one `fuzz_targets/ifd.rs` states:
//! for every byte string, every entry point below returns, and none of them
//! panics. Any answer is acceptable. An abort is not.
//!
//! `parse_opcode_list` is the same function `warp_opcode` already fuzzes —
//! this target exists as its own named `just fuzz-opcode` recipe with its
//! own seed corpus (the real `OpcodeList1` bytes plus `FixBadPixelsConstant`-
//! shaped adversarial variants) per `SPEC-017`'s handoff, not because the
//! entry point differs.
//!
//! ⚠ Needs the same `+toolchain` handling as `ifd`/`plane`/`develop`/
//! `warp_opcode` — see those files' headers.
//!
//! ```text
//! PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run opcode \
//!     fuzz/corpus/opcode fuzz/seeds/opcode -- -max_total_time=60
//! ```
//!
//! Seeds are hand-built tier-A fixtures written by `cargo run --example
//! fuzz-seeds` (`tests/support/opcode.rs::fix_bad_pixels_fuzz_seed_corpus`,
//! shared with `opcode_parser_fuzz_seeds_do_not_panic` so the committed
//! corpus and that smoke test can never drift apart) — the real 28-byte
//! `OpcodeList1` payload (byte-identical across all three decodable Q2M
//! frames) plus three hand-truncated/adversarial variants.
//!
//! `SPEC-054` extends it over the required-processing check (`DEC-049`): the
//! same bytes go through `__fuzz_required_processing` (the `fuzzing`-feature
//! hook onto the `pub(crate)` check) in every list slot, with two cross-path
//! invariants asserted in `check_required` below.
//!
//! `SPEC-065` adds a differential (`DEC-060` §2): the allocation-free
//! walkers `parse_warp_rectilinear` and `parse_fix_bad_pixels_constant` must
//! return exactly what `parse_opcode_list` followed by `find_map` returns,
//! errors included (compared by `Debug`).
//!
//! `SPEC-059` adds `GainMap` (`DEC-069`): the same bytes, as an
//! `OpcodeList2`, go through `develop::apply_gain_maps` on a small image whose
//! size the input picks, and the seed corpus gains a hostile variant of every
//! `DEC-069` §3 class (`tests/support/opcode.rs::gain_map_fuzz_seed_corpus`).
//! Because the check above runs the bytes in every list slot, `GainMap` IDs
//! reach the required-processing check in all three lists.

#![no_main]

use libfuzzer_sys::fuzz_target;

use irradiance::develop::apply_gain_maps;
use irradiance::opcode::{
    parse_fix_bad_pixels_constant, parse_opcode_list, parse_warp_rectilinear, Opcode,
};
use irradiance::{__fuzz_required_processing, __fuzz_skipping_lookups, __fuzz_warp_planes, Error};

/// `SPEC-054` / `DEC-049`: the required-processing check every public develop
/// entry runs, over the same hostile bytes, in each list slot and in all three
/// at once. Two invariants beyond "never panics":
///
/// 1. The paths form a chain (`SPEC-098`): Colour applies the first
///    `FixBadPixelsConstant` and the `GainMap`s, MonoMix adds a first
///    single-plane `WarpRectilinear`, SensorGeometry any first
///    `WarpRectilinear`, and Mono the same as SensorGeometry. So a list set a
///    path accepts, every path after it in that chain must accept.
/// 2. The check and `parse_opcode_list` share one framing reader, so a list
///    the colour check accepts (every opcode optional, framing intact) must
///    not be one the parser rejects as truncated or as a mandatory unknown.
fn check_required(
    lists: [Option<&[u8]>; 3],
    parsed: &Result<Vec<irradiance::opcode::Opcode>, Error>,
) {
    let [mono_ok, colour_ok, mono_mix_ok, sensor_geometry_ok] = __fuzz_required_processing(lists);
    assert!(
        !colour_ok || mono_mix_ok,
        "colour accepted a list set the developed mix rejected: {lists:?}"
    );
    assert!(
        !mono_mix_ok || sensor_geometry_ok,
        "the developed mix accepted a list set the sensor-geometry path rejected: {lists:?}"
    );
    assert!(
        !sensor_geometry_ok || mono_ok,
        "the sensor-geometry path accepted a list set the mono path rejected: {lists:?}"
    );
    if colour_ok && lists.iter().any(Option::is_some) {
        assert!(
            !matches!(
                parsed,
                Err(Error::Truncated { .. } | Error::UnsupportedMandatoryOpcode { .. })
            ),
            "the check accepted framing the parser rejects: {parsed:?}"
        );
    }
}

/// `SPEC-126` AC12: one skipping lookup against its strict walk.
fn differential(
    name: &str,
    lookup: Result<Option<u32>, &Error>,
    strict: Result<Option<u32>, &Error>,
) {
    match (lookup, strict) {
        (Ok(got), Ok(want)) => {
            assert_eq!(got, want, "{name}: the lookup differs from the strict walk")
        }
        (Err(e), Ok(_)) => {
            panic!("{name}: the lookup refused ({e:?}) what the strict walk accepts")
        }
        (Ok(_), Err(e)) => assert!(
            matches!(e, Error::MalformedOpcodeParams { .. }),
            "{name}: the lookup swallowed {e:?}"
        ),
        (Err(_), Err(_)) => {}
    }
}

fuzz_target!(|data: &[u8]| {
    // A rejected input is a SUCCESS for this target: the parser said no
    // with a typed error instead of panicking.
    let parsed = parse_opcode_list(data);

    // SPEC-065: the walkers against the typed parse plus `find_map`.
    let reference_fbp = parsed.as_ref().map(|opcodes| {
        opcodes.iter().find_map(|op| match op {
            Opcode::FixBadPixelsConstant { constant, .. } => Some(*constant),
            _ => None,
        })
    });
    assert_eq!(
        format!("{:?}", parse_fix_bad_pixels_constant(data)),
        format!("{reference_fbp:?}"),
        "parse_fix_bad_pixels_constant differs from parse_opcode_list + find_map"
    );
    let reference_warp = parsed.as_ref().map(|opcodes| {
        opcodes.iter().find_map(|op| match op {
            Opcode::WarpRectilinear {
                kr,
                kt,
                cx,
                cy,
                planes,
            } => Some((*kr, *kt, *cx, *cy, *planes)),
            _ => None,
        })
    });
    let walked_warp =
        parse_warp_rectilinear(data).map(|found| found.map(|w| (w.kr, w.kt, w.cx, w.cy, w.planes)));
    assert_eq!(
        format!("{walked_warp:?}"),
        format!("{reference_warp:?}"),
        "parse_warp_rectilinear differs from parse_opcode_list + find_map"
    );

    // SPEC-126 (DEC-104, AC12): the colour family's skipping lookups against
    // the strict walks. (a) Where the strict walk answers `Ok(x)` the lookup
    // answers `Ok(x)`; (b) where the lookup refuses, the strict walk refuses
    // too (a framing error or an unsupported mandatory is never swallowed);
    // (c) where the strict walk refuses and the lookup accepts, the strict
    // error is `MalformedOpcodeParams` (only that error is ever skipped).
    let skipping = __fuzz_skipping_lookups(data);
    // The strict walks: the Constant, and (per-plane, `N` 1 or 3) whether a
    // warp was found. The warp is compared by presence only.
    let strict_fbp = parse_fix_bad_pixels_constant(data);
    let strict_warp = __fuzz_warp_planes(data, None);
    differential(
        "FixBadPixelsConstant",
        skipping[0].as_ref().map(|found| *found),
        strict_fbp.as_ref().map(|found| *found),
    );
    differential(
        "WarpRectilinear",
        skipping[1].as_ref().map(|found| found.map(|_| 0)),
        strict_warp.as_ref().map(|found| found.as_ref().map(|_| 0)),
    );

    // SPEC-059: the GainMap applier on a 1..=16 × 1..=16 image. Whenever the
    // typed parse succeeds, the applier must too (or refuse only the 17th+
    // map) and report exactly the parsed GainMap count; the output stays in
    // range by its type, so the only other check is "no panic".
    let width = 1 + u32::from(data.first().copied().unwrap_or(0) % 16);
    let height = 1 + u32::from(data.last().copied().unwrap_or(0) % 16);
    let mut image: Vec<u16> = (0..width * height).map(|i| (i * 4099) as u16).collect();
    let applied = apply_gain_maps(&mut image, width, height, data);
    if let Ok(opcodes) = &parsed {
        let maps = opcodes
            .iter()
            .filter(|op| matches!(op, Opcode::GainMap { .. }))
            .count();
        match applied {
            Ok(n) => assert_eq!(n, maps, "apply_gain_maps count differs from the parse"),
            Err(Error::TooManyGainMaps { count }) => {
                assert!(
                    maps > 16 && count as usize == maps,
                    "cap: {count} vs {maps}"
                )
            }
            Err(e) => panic!("the parse accepted a list apply_gain_maps refused: {e:?}"),
        }
    }

    for slot in 0..3 {
        let mut lists: [Option<&[u8]>; 3] = [None; 3];
        lists[slot] = Some(data);
        check_required(lists, &parsed);
    }
    check_required([Some(data); 3], &parsed);
});
