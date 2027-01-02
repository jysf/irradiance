//! `irr` — internal dev/oracle binary for `irradiance`.
//!
//! Constraint `library-not-application` (`guidance/constraints.yaml`): this
//! binary is a development tool only, never a shipped product surface, and
//! the library crate must not grow features around it. It is not part of
//! `irradiance`'s public API.
//!
//! The panic-free lints denied in `src/lib.rs` do not apply here — `irr`
//! runs on developer-controlled input, not attacker-influenced RAW bytes
//! (`guidance/toolchain-brief.md`: "`irr` is a dev/oracle binary, not a
//! product surface. `unwrap()` is fine there.").
//!
//! Gated behind the empty `irr` cargo feature (`required-features`, SPEC-055 /
//! DEC-048), so a default build or `cargo install irradiance` does not produce
//! it. Build it with `cargo build --release --features irr`; the
//! `target/release/irr` invocations below assume that. `cargo test
//! --all-features` (`just test`) enables it for `CARGO_BIN_EXE_irr`.
//!
//! # Subcommands
//!
//! - `irr ifd <file>` — walk the container and print every IFD, then the
//!   sensor plane's tags. This is the surface that makes `SPEC-003`'s parsed
//!   fields *visible* (AGENTS.md §11, "ship the reader with the field"): a
//!   tag nothing reports is a tag nobody can check against `exiftool`.
//! - `irr unpack <file>` — locate the strip and unpack it into a linear
//!   `u16` plane (`SPEC-012`, `DEC-008`), then print the first eight samples
//!   and the decoded min/max. This is the surface `SPEC-012` acceptance
//!   criterion 8's peak-RSS measurement runs through:
//!   `/usr/bin/time -l target/release/irr unpack <file>` on macOS reports
//!   "maximum resident set size" for the whole process, caller's buffer
//!   included — see `docs/provenance-ledger.md`'s `src/plane.rs` row for the
//!   measured number.
//! - `irr develop [--format linear-f32|srgb16|srgb8] <file>` — unpack, then
//!   normalize levels and apply the `ActiveArea` -> `DefaultCrop` ->
//!   `Orientation` geometry (`SPEC-014`, `DEC-018`/`DEC-019`), then encode the
//!   developed scene-linear `u16` image into the chosen output representation
//!   (`SPEC-019`, `DEC-025`; default `srgb8`), printing the resolved geometry,
//!   the developed min/max, and the encoded head/min/max. The `--format` flag
//!   is the **reader** that keeps all three `tone` modes from being unread
//!   (AGENTS.md §11, `AC9`). This is also the surface `SPEC-014` acceptance
//!   criterion 7's peak-RSS measurement runs through — see
//!   `docs/provenance-ledger.md`'s `src/develop.rs` row for the measured
//!   number, which is TWO buffers now (the raw plane AND the developed image),
//!   unlike `irr unpack`'s one.
//! - `irr demosaic <file>` — unpack the Bayer mosaic, then bilinear-demosaic it
//!   into camera-space linear RGB (`SPEC-030`, `demosaic_into`), and write a
//!   **P6 PPM** (maxval 65535, big-endian RGB) to **stdout** — the first
//!   multi-channel `irr` output. The stats go to **stderr** so they do not
//!   corrupt the binary image on stdout (unlike `irr develop`, whose stdout
//!   carries no binary payload). The image is honestly uncorrected — no white
//!   balance, no colour matrix, no levels (STAGE-008) — so it reads
//!   greenish/flat.
//!
//! - `irr color <file>` — unpack the Bayer mosaic, then develop it to a
//!   **display-referred sRGB** image (`SPEC-033`, `color::develop_color_into`:
//!   per-channel level-normalize → demosaic → white balance + colour matrix →
//!   linear-sRGB), encode the linear-sRGB through the `tone` sRGB OETF
//!   (`encode_srgb16_into`, `DEC-025`), and write a **P6 PPM** (maxval 65535,
//!   big-endian RGB) to **stdout** — the first recognisable colour picture
//!   (unlike `irr demosaic`'s uncorrected greenish output). Since `SPEC-050`
//!   the image is cropped and oriented like `irr develop`'s (`ActiveArea` →
//!   `DefaultCrop` → `Orientation`, `DEC-043`), so the masked border is gone.
//!   Stats go to **stderr** so they do not corrupt the binary image on stdout.
//!
//! `irr ifd`/`irr unpack`/`irr develop`/`irr demosaic`/`irr color` read a file,
//! which the library never does — the library takes bytes. The I/O is here, on
//! purpose, and stays here.

use std::io::Write;
use std::process::ExitCode;

use irradiance::ifd::{Compression, Container, Sensor};

const USAGE: &str = "\
irr — irradiance's internal dev/oracle binary

usage:
  irr ifd      [--entries] <file>  walk the TIFF/IFD container and report the sensor plane
  irr unpack   <file>              unpack the sensor plane and report samples/min/max
  irr develop  [--format linear-f32|srgb16|srgb8] <file>
                                   unpack, develop, then encode (default srgb8)
  irr demosaic <file>              unpack a Bayer mosaic, bilinear-demosaic it, write a P6 PPM (stdout)
  irr color    <file>              unpack, develop to display sRGB (WB + colour matrix + sRGB OETF), write a P6 PPM (stdout)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();

    match refs.as_slice() {
        ["ifd", rest @ ..] => cmd_ifd(rest),
        ["unpack", rest @ ..] => cmd_unpack(rest),
        ["develop", rest @ ..] => cmd_develop(rest),
        ["demosaic", rest @ ..] => cmd_demosaic(rest),
        ["color", rest @ ..] => cmd_color(rest),
        [] | ["-h"] | ["--help"] => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("irr: unknown command {other:?}\n\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_ifd(args: &[&str]) -> ExitCode {
    let mut entries = false;
    let mut path = None;
    for arg in args {
        match *arg {
            "--entries" => entries = true,
            other => path = Some(other),
        }
    }
    let Some(path) = path else {
        eprintln!("irr ifd: expected a file\n\n{USAGE}");
        return ExitCode::FAILURE;
    };

    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("irr ifd: cannot read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let container = match Container::parse(&data) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("irr ifd: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!("file            {path}");
    println!("bytes           {}", data.len());
    println!("byte_order      {:?}", container.byte_order());
    println!("ifd0_offset     {}", container.ifd0_offset());
    println!("ifds            {}", container.ifds().len());
    for (i, ifd) in container.ifds().iter().enumerate() {
        let parent = match ifd.parent() {
            Some(p) => format!("sub of #{p}"),
            None => "chain".to_string(),
        };
        println!(
            "  #{i} @{} depth {} {} — {} entries, next {}",
            ifd.offset(),
            ifd.depth(),
            parent,
            ifd.entries().len(),
            ifd.next()
        );
        if entries {
            for e in ifd.entries() {
                println!(
                    "      tag {:>5}  type {:>2}  count {:>10}  bytes {:?}",
                    e.tag(),
                    e.field_type(),
                    e.count(),
                    e.byte_len()
                );
            }
        }
    }

    println!("sensor_matches  {:?}", container.sensor_candidates());

    let sensor = match container.sensor() {
        Ok(s) => s,
        Err(e) => {
            println!("sensor          <none: {e}>");
            return ExitCode::FAILURE;
        }
    };

    println!("sensor_ifd      #{}", sensor.ifd_index);
    println!("dimensions      {} x {}", sensor.width, sensor.height);
    println!("bits_per_sample {}", sensor.bits_per_sample);
    println!("samples         {}", sensor.samples_per_pixel);
    println!("photometric     {}", sensor.photometric);
    println!(
        "compression     {} ({})",
        sensor.compression.code(),
        match sensor.compression {
            Compression::Uncompressed => "uncompressed",
            Compression::Jpeg => "JPEG — SOF-3 lossless, decoded (STAGE-011 / SPEC-043)",
            Compression::Other(_) => "vendor/other — not decodable",
        }
    );
    println!("rows_per_strip  {:?}", sensor.rows_per_strip);
    println!("strip_offsets   {:?}", sensor.strip_offsets);
    println!("strip_bytes     {:?}", sensor.strip_byte_counts);
    println!("tile_width      {:?}", sensor.tile_width);
    println!("tile_length     {:?}", sensor.tile_length);
    println!("tile_offsets    {} tile(s)", sensor.tile_offsets.len());
    println!("tile_bytes      {} tile(s)", sensor.tile_byte_counts.len());
    println!("black_level     {:?}", sensor.black_level);
    println!("white_level     {:?}", sensor.white_level);
    println!("black_repeat    {:?}", sensor.black_level_repeat_dim);
    println!("active_area     {:?}", sensor.active_area);
    println!("crop_origin     {:?}", sensor.default_crop_origin);
    println!("crop_size       {:?}", sensor.default_crop_size);
    println!("color_filter    {:?}", sensor.color_filter);
    // SPEC-026 colour metadata — the reader ships with the field (AGENTS.md §11).
    println!("color_matrix1   {:?}", sensor.color_matrix_1);
    println!("color_matrix2   {:?}", sensor.color_matrix_2);
    println!("forward_matrix1 {:?}", sensor.forward_matrix_1);
    println!("forward_matrix2 {:?}", sensor.forward_matrix_2);
    println!("as_shot_neutral {:?}", sensor.as_shot_neutral);
    println!("calib_illum1    {:?}", sensor.calibration_illuminant_1);
    println!("calib_illum2    {:?}", sensor.calibration_illuminant_2);
    println!("camera_calib1   {:?}", sensor.camera_calibration_1);
    println!("camera_calib2   {:?}", sensor.camera_calibration_2);
    println!("analog_balance  {:?}", sensor.analog_balance);
    // SPEC-132 — reported, never applied (DEC-110).
    println!("baseline_exp    {:?}", sensor.baseline_exposure);
    println!("baseline_offset {:?}", sensor.baseline_exposure_offset);
    println!("noise_profile   {:?}", sensor.noise_profile);
    println!(
        "camera_cal_sig  {:?}",
        sensor
            .camera_calibration_signature
            .as_deref()
            .map(String::from_utf8_lossy)
    );
    println!(
        "profile_cal_sig {:?}",
        sensor
            .profile_calibration_signature
            .as_deref()
            .map(String::from_utf8_lossy)
    );
    println!("black_levels    {:?}", sensor.black_levels);
    println!("white_levels    {:?}", sensor.white_levels);
    println!("orientation     {:?}", sensor.orientation);
    println!(
        "opcode_lists    1:{} 2:{} 3:{}",
        sensor.opcode_lists[0], sensor.opcode_lists[1], sensor.opcode_lists[2]
    );
    println!("malformed_tags  {:?}", sensor.malformed_tags);

    // The layer-0 oracle, free and available before any tooling (AGENTS.md
    // §12 bar 3): the strips must account for the plane exactly.
    println!(
        "layer0          {}",
        layer0_report(&sensor, &container, &data)
    );

    // SPEC-043: `unpack_into` now routes `Compression 7` (SOF-3 lossless JPEG)
    // through the decoder, so the uncompressed path is no longer the only
    // unpackable one — report the dispatch set directly rather than via
    // `require_uncompressed` (which is specifically the uncompressed classifier).
    match sensor.compression {
        Compression::Uncompressed => println!("unpackable      yes (uncompressed)"),
        Compression::Jpeg => {
            println!("unpackable      yes (Compression 7 — SOF-3 lossless JPEG)")
        }
        other => println!(
            "unpackable      no — UnsupportedCompression {{ compression: {} }}",
            other.code()
        ),
    }

    ExitCode::SUCCESS
}

/// The layer-0 line's text (`PATCH-010`): whether an uncompressed, stripped
/// plane's `StripByteCounts` close against its rows, by the library's own
/// strip-layout validation ([`irradiance::plane::validate`]) rather than a
/// second copy of the arithmetic. That check pads every row to a whole byte
/// (`DEC-097`: a 12- or 14-bit row that is not whole bytes), walks every strip
/// including a short final one, and so is not the whole plane's unpadded bit
/// count against the first strip. It also reads the file's bounds, so a strip
/// past the end is reported too.
///
/// Compressed planes (a strip's byte count is not a sample count) and tiled
/// planes (no strips) have nothing for it to close against.
fn layer0_report(sensor: &Sensor, container: &Container, file: &[u8]) -> String {
    if sensor.compression != Compression::Uncompressed {
        return "<not applicable: compressed data>".to_string();
    }
    if sensor.tile_width.is_some() || !sensor.tile_offsets.is_empty() {
        return "<not applicable: tiled layout>".to_string();
    }
    let strips = sensor.strip_byte_counts.len();
    let bytes: u64 = sensor.strip_byte_counts.iter().map(|&b| u64::from(b)).sum();
    match irradiance::plane::validate(sensor, container.byte_order(), file, usize::MAX) {
        Ok(_) => format!("{strips} strips, {bytes} bytes, rows padded to whole bytes — CLOSES"),
        Err(e @ irradiance::Error::PackedSizeMismatch { .. }) => {
            format!("{strips} strips, {bytes} bytes — differs ({e})")
        }
        Err(e) => format!("{strips} strips, {bytes} bytes — layout check failed: {e}"),
    }
}

fn cmd_unpack(args: &[&str]) -> ExitCode {
    let Some(path) = args.first().copied() else {
        eprintln!("irr unpack: expected a file\n\n{USAGE}");
        return ExitCode::FAILURE;
    };

    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("irr unpack: cannot read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let container = match Container::parse(&data) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("irr unpack: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let sensor = match container.sensor() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("irr unpack: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!("file            {path}");
    println!("dimensions      {} x {}", sensor.width, sensor.height);
    println!("bits_per_sample {}", sensor.bits_per_sample);

    // `unwrap()` is fine here — this binary runs on developer-controlled
    // input, not attacker-influenced RAW bytes (module doc above). The
    // library itself (`irradiance::plane::unpack_into`) allocates nothing;
    // this `Vec` is the caller-owned buffer DEC-016 puts on US.
    let pixel_count = usize::try_from(u64::from(sensor.width) * u64::from(sensor.height))
        .expect("plane too large for this host");
    let mut plane = vec![0u16; pixel_count];

    match irradiance::plane::unpack_into(&sensor, container.byte_order(), &data, &mut plane) {
        Ok(()) => {}
        Err(e) => {
            eprintln!("irr unpack: {path}: {e}");
            return ExitCode::FAILURE;
        }
    }

    let head: Vec<u16> = plane.iter().take(8).copied().collect();
    let min = plane.iter().min().copied().unwrap_or(0);
    let max = plane.iter().max().copied().unwrap_or(0);
    println!("samples[0..8]   {head:?}");
    println!("min             {min}");
    println!("max             {max}");
    // A sample above WhiteLevel is legal (DEC-029) — print the real relation
    // rather than asserting `<=`, so the Canon 5D-III's above-white clip shows
    // as `15464 > 15000`, not a false `<=`.
    println!(
        "white_level     {:?}",
        sensor.white_level.map(|w| {
            let rel = if u32::from(max) <= w { "<=" } else { ">" };
            format!("{max} {rel} {w}")
        })
    );
    println!("plane_bytes     {}", plane.len() * 2);

    ExitCode::SUCCESS
}

fn cmd_develop(args: &[&str]) -> ExitCode {
    // `--format <mode>` picks the SPEC-019 output encoder; default `srgb8`.
    let mut format = "srgb8";
    let mut path = None;
    let mut rest = args.iter().copied();
    while let Some(arg) = rest.next() {
        match arg {
            "--format" => match rest.next() {
                Some(value) => format = value,
                None => {
                    eprintln!("irr develop: --format needs a value\n\n{USAGE}");
                    return ExitCode::FAILURE;
                }
            },
            other => path = Some(other),
        }
    }
    if !matches!(format, "linear-f32" | "srgb16" | "srgb8") {
        eprintln!(
            "irr develop: unknown --format {format:?} (want linear-f32|srgb16|srgb8)\n\n{USAGE}"
        );
        return ExitCode::FAILURE;
    }
    let Some(path) = path else {
        eprintln!("irr develop: expected a file\n\n{USAGE}");
        return ExitCode::FAILURE;
    };

    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("irr develop: cannot read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let container = match Container::parse(&data) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("irr develop: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let sensor = match container.sensor() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("irr develop: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!("file            {path}");
    println!("raw_dimensions  {} x {}", sensor.width, sensor.height);

    // `unwrap()`/`expect()` are fine here — see the module doc's panic-policy
    // note. Both buffers are the caller-owned allocations `DEC-016`/`DEC-018`
    // put on US; neither `unpack_into` nor `develop_into` allocates.
    let raw_pixel_count = usize::try_from(u64::from(sensor.width) * u64::from(sensor.height))
        .expect("plane too large for this host");
    let mut plane = vec![0u16; raw_pixel_count];
    if let Err(e) =
        irradiance::plane::unpack_into(&sensor, container.byte_order(), &data, &mut plane)
    {
        eprintln!("irr develop: {path}: {e}");
        return ExitCode::FAILURE;
    }

    let (out_width, out_height) = match irradiance::develop::output_dimensions(&sensor) {
        Ok(dims) => dims,
        Err(e) => {
            eprintln!("irr develop: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("out_dimensions  {out_width} x {out_height}");

    let out_pixel_count =
        usize::try_from(u64::from(out_width) * u64::from(out_height)).expect("fits this host");
    let mut developed = vec![0u16; out_pixel_count];
    if let Err(e) = irradiance::develop::develop_into(&sensor, &plane, &mut developed) {
        eprintln!("irr develop: {path}: {e}");
        return ExitCode::FAILURE;
    }

    let head: Vec<u16> = developed.iter().take(8).copied().collect();
    let min = developed.iter().min().copied().unwrap_or(0);
    let max = developed.iter().max().copied().unwrap_or(0);
    println!("samples[0..8]   {head:?}");
    println!("min             {min}");
    println!("max             {max}");
    println!("raw_plane_bytes {}", plane.len() * 2);
    println!("developed_bytes {}", developed.len() * 2);

    // SPEC-019: encode the developed scene-linear `u16` into the chosen output
    // representation and report it, so every `tone` mode has a reader (AC9).
    // The `expect`s are fine here (dev/oracle binary; the buffers are sized to
    // `developed.len()`, so the encoders cannot return a length mismatch).
    println!("format          {format}");
    match format {
        "linear-f32" => {
            let mut out = vec![0f32; developed.len()];
            irradiance::tone::to_linear_f32_into(&developed, &mut out).expect("length matches");
            let head: Vec<f32> = out.iter().take(8).copied().collect();
            let omin = out.iter().copied().fold(f32::INFINITY, f32::min);
            let omax = out.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            println!("encoded[0..8]   {head:?}");
            println!("encoded_min     {omin}");
            println!("encoded_max     {omax}");
            println!("encoded_bytes   {}", out.len() * 4);
        }
        "srgb16" => {
            let mut out = vec![0u16; developed.len()];
            irradiance::tone::encode_srgb16_into(&developed, &mut out).expect("length matches");
            let head: Vec<u16> = out.iter().take(8).copied().collect();
            println!("encoded[0..8]   {head:?}");
            println!("encoded_min     {}", out.iter().min().copied().unwrap_or(0));
            println!("encoded_max     {}", out.iter().max().copied().unwrap_or(0));
            println!("encoded_bytes   {}", out.len() * 2);
        }
        // Validated to be one of the three above; `srgb8` is the remaining case.
        _ => {
            let mut out = vec![0u8; developed.len()];
            irradiance::tone::encode_srgb8_into(&developed, &mut out).expect("length matches");
            let head: Vec<u8> = out.iter().take(8).copied().collect();
            println!("encoded[0..8]   {head:?}");
            println!("encoded_min     {}", out.iter().min().copied().unwrap_or(0));
            println!("encoded_max     {}", out.iter().max().copied().unwrap_or(0));
            println!("encoded_bytes   {}", out.len());
        }
    }

    ExitCode::SUCCESS
}

fn cmd_demosaic(args: &[&str]) -> ExitCode {
    let Some(path) = args.first().copied() else {
        eprintln!("irr demosaic: expected a file\n\n{USAGE}");
        return ExitCode::FAILURE;
    };

    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("irr demosaic: cannot read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let container = match Container::parse(&data) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("irr demosaic: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let sensor = match container.sensor() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("irr demosaic: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    // `unwrap()`/`expect()` are fine here — dev/oracle binary (module doc's
    // panic-policy note). Both buffers are the caller-owned allocations
    // `DEC-016` puts on US; neither `unpack_into` nor `demosaic_into` allocates.
    let pixel_count = usize::try_from(u64::from(sensor.width) * u64::from(sensor.height))
        .expect("plane too large for this host");
    let mut plane = vec![0u16; pixel_count];
    if let Err(e) =
        irradiance::plane::unpack_into(&sensor, container.byte_order(), &data, &mut plane)
    {
        eprintln!("irr demosaic: {path}: {e}");
        return ExitCode::FAILURE;
    }

    let mut rgb = vec![0u16; pixel_count * 3];
    if let Err(e) = irradiance::demosaic::demosaic_into(&sensor, &plane, &mut rgb) {
        eprintln!("irr demosaic: {path}: {e}");
        return ExitCode::FAILURE;
    }

    // Stats to STDERR — stdout carries the binary P6 image, so anything printed
    // there would corrupt it (this is why `cmd_demosaic` does not reuse
    // `cmd_develop`'s `println!` stats, whose stdout has no binary payload).
    let head: Vec<u16> = rgb.iter().take(8).copied().collect();
    eprintln!("file            {path}");
    eprintln!("dimensions      {} x {}", sensor.width, sensor.height);
    eprintln!(
        "cfa_pattern     {:?}",
        sensor.color_filter.as_ref().map(|c| &c.pattern)
    );
    eprintln!("rgb[0..8]       {head:?}");
    eprintln!("min             {}", rgb.iter().min().copied().unwrap_or(0));
    eprintln!("max             {}", rgb.iter().max().copied().unwrap_or(0));
    eprintln!("rgb_bytes       {}", rgb.len() * 2);
    eprintln!(
        "note            uncorrected camera-space linear RGB (no WB/matrix/levels — STAGE-008)"
    );

    // The P6 PPM on STDOUT: `"P6\n{w} {h}\n65535\n"` then big-endian u16 RGB.
    let mut ppm: Vec<u8> = format!("P6\n{} {}\n65535\n", sensor.width, sensor.height).into_bytes();
    ppm.reserve(rgb.len() * 2);
    for sample in &rgb {
        ppm.extend_from_slice(&sample.to_be_bytes());
    }
    let mut stdout = std::io::stdout().lock();
    if let Err(e) = stdout.write_all(&ppm).and_then(|()| stdout.flush()) {
        eprintln!("irr demosaic: writing PPM to stdout: {e}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn cmd_color(args: &[&str]) -> ExitCode {
    let Some(path) = args.first().copied() else {
        eprintln!("irr color: expected a file\n\n{USAGE}");
        return ExitCode::FAILURE;
    };

    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("irr color: cannot read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let container = match Container::parse(&data) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("irr color: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let sensor = match container.sensor() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("irr color: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    // `unwrap()`/`expect()` are fine here — dev/oracle binary (module doc's
    // panic-policy note). The plane, the linear-sRGB RGB and the encoded sRGB
    // are all caller-owned allocations (`DEC-016`); the library allocates none.
    let pixel_count = usize::try_from(u64::from(sensor.width) * u64::from(sensor.height))
        .expect("plane too large for this host");
    let mut plane = vec![0u16; pixel_count];
    if let Err(e) =
        irradiance::plane::unpack_into(&sensor, container.byte_order(), &data, &mut plane)
    {
        eprintln!("irr color: {path}: {e}");
        return ExitCode::FAILURE;
    }

    // The colour develop is cropped and oriented to `develop`'s geometry
    // (`SPEC-050`, `DEC-043`): size the RGB buffers from `output_dimensions`.
    let (out_width, out_height) = match irradiance::develop::output_dimensions(&sensor) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("irr color: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let out_pixels = usize::try_from(u64::from(out_width) * u64::from(out_height))
        .expect("output too large for this host");

    // Develop the mosaic to LINEAR-sRGB (WB + colour matrix), then encode the
    // sRGB OETF — `color` produces linear, `tone` encodes (`DEC-025`).
    let mut linear_srgb = vec![0u16; out_pixels * 3];
    if let Err(e) = irradiance::color::develop_color_into(&sensor, &plane, &mut linear_srgb) {
        eprintln!("irr color: {path}: {e}");
        return ExitCode::FAILURE;
    }
    let mut srgb = vec![0u16; out_pixels * 3];
    if let Err(e) = irradiance::tone::encode_srgb16_into(&linear_srgb, &mut srgb) {
        eprintln!("irr color: {path}: {e}");
        return ExitCode::FAILURE;
    }

    // Stats to STDERR — stdout carries the binary P6 image (see `cmd_demosaic`).
    let head: Vec<u16> = srgb.iter().take(8).copied().collect();
    eprintln!("file            {path}");
    eprintln!(
        "dimensions      {} x {} (plane {} x {})",
        out_width, out_height, sensor.width, sensor.height
    );
    eprintln!(
        "cfa_pattern     {:?}",
        sensor.color_filter.as_ref().map(|c| &c.pattern)
    );
    eprintln!(
        "forward_matrix  {}",
        if sensor.forward_matrix_1.is_some() {
            "present (FM1 path)"
        } else {
            "absent (inv(CM1) path)"
        }
    );
    eprintln!("srgb[0..8]      {head:?}");
    eprintln!(
        "min             {}",
        srgb.iter().min().copied().unwrap_or(0)
    );
    eprintln!(
        "max             {}",
        srgb.iter().max().copied().unwrap_or(0)
    );
    eprintln!("srgb_bytes      {}", srgb.len() * 2);
    eprintln!("note            display-referred sRGB (WB + colour matrix + sRGB OETF — STAGE-008)");

    // The P6 PPM on STDOUT: `"P6\n{w} {h}\n65535\n"` then big-endian u16 RGB.
    let mut ppm: Vec<u8> = format!("P6\n{out_width} {out_height}\n65535\n").into_bytes();
    ppm.reserve(srgb.len() * 2);
    for sample in &srgb {
        ppm.extend_from_slice(&sample.to_be_bytes());
    }
    let mut stdout = std::io::stdout().lock();
    if let Err(e) = stdout.write_all(&ppm).and_then(|()| stdout.flush()) {
        eprintln!("irr color: writing PPM to stdout: {e}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
