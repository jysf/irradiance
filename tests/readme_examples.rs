//! PATCH-009 (signal `readme-examples-compiled-nowhere`): the README's Rust
//! examples, compiled by `cargo test` and so by `just test` and CI.
//!
//! Nothing includes `README.md` into the crate, so `cargo test --doc` never
//! built its examples. Including it as crate docs would change the rendered
//! documentation, and most blocks are fragments (they use a `sensor` or `raw`
//! from the first example) that would need hidden `# ` lines, which GitHub and
//! crates.io render. So each block is copied here, verbatim, into a function
//! whose parameters supply what the fragment uses, and
//! [`every_readme_rust_block_is_compiled_here`] checks the copies against
//! `README.md` line by line (leading and trailing whitespace ignored). Edit an
//! example in the README and that test fails until the copy here matches; then
//! the copy must compile against the current API.
//!
//! The functions are compiled, never called: the first example reads
//! `photo.dng`. `mod blocks` is `rustfmt::skip` so the copies stay verbatim.
//! The `write` example needs the `write` feature, which `just test` and CI
//! enable (`--all-features`).

#[rustfmt::skip]
#[allow(dead_code, unused_variables, unused_mut, clippy::all)]
mod blocks {
    use irradiance::ifd::{Container, Sensor};

    type R = Result<(), Box<dyn std::error::Error>>;

    // README: "End to end".
    mod end_to_end {
    use irradiance::{ifd::Container, plane, develop, tone};

    fn main() -> Result<(), Box<dyn std::error::Error>> {
        // The crate does no I/O — you read the file.
        let bytes = std::fs::read("photo.dng")?;

        // 1. Parse the TIFF/IFD container and read the sensor-plane tags.
        let container = Container::parse(&bytes)?;
        let sensor = container.sensor()?;

        // 2. Preflight BEFORE allocating: `validate` checks the strip or tile layout and
        //    your own pixel budget (here 100 MP; `usize::MAX` = no limit), so a
        //    forged width x height is a typed error, not an out-of-memory abort.
        let n = plane::validate(&sensor, container.byte_order(), &bytes, 100_000_000)?;

        //    Then unpack the raw sensor plane into a u16 buffer of exactly n samples.
        let mut raw = vec![0u16; n];
        plane::unpack_into(&sensor, container.byte_order(), &bytes, &mut raw)?;

        // 3. Develop into a scene-linear image (levels + geometry pipeline).
        let (w, h) = develop::output_dimensions(&sensor)?;
        let mut image = vec![0u16; w as usize * h as usize];
        develop::develop_into(&sensor, &raw, &mut image)?;

        // 4. Optional: display-encode to 8-bit sRGB for viewing.
        let mut srgb = vec![0u8; image.len()];
        tone::encode_srgb8_into(&image, &mut srgb)?;

        Ok(())
    }
    }

    // README: the Bayer develop.
    fn colour(sensor: Sensor, raw: Vec<u16>) -> R {
        let (w, h) = irradiance::develop::output_dimensions(&sensor)?;
        let mut rgb = vec![0u16; w as usize * h as usize * 3];
        irradiance::color::develop_color_into(&sensor, &raw, &mut rgb)?;
        Ok(())
    }

    // README: "Develop options (monochrome)", then the scratch develop that
    // continues it.
    fn options_and_scratch(sensor: Sensor, raw: Vec<u16>) -> R {
        use irradiance::develop::{self, BlackLevels, DevelopOptions, Framing};
        use irradiance::warp::WarpKernel;

        let mut options = DevelopOptions::default();
        options.framing = Framing::FullActiveArea;   // the whole ActiveArea, not DefaultCrop
        options.apply_orientation = false;           // stored pixel order
        options.warp_alpha = 0.5;                    // half the WarpRectilinear correction (0.0..=1.0)
        options.warp_kernel = WarpKernel::CatmullRom; // sharper than the default Bilinear, and slower
        options.black_levels = BlackLevels::PerPosition;

        let (w, h) = develop::output_dimensions_with(&sensor, &options)?;
        let mut image = vec![0u16; w as usize * h as usize];
        develop::develop_with_into(&sensor, &raw, &mut image, &options)?;

        let mut scratch = vec![0u16; develop::scratch_len(&sensor, &options)?];
        develop::develop_with_scratch_into(&sensor, &raw, &mut image, &mut scratch, &options)?;
        Ok(())
    }

    // README: "Mixing a colour DNG to monochrome".
    fn mix(sensor: Sensor, raw: Vec<u16>) -> R {
        use irradiance::color::FilterPreset;
        use irradiance::develop::{self, DevelopOptions};

        let mut options = DevelopOptions::default();
        options.mono_mix = Some(FilterPreset::Red.weights());

        let (w, h) = develop::output_dimensions_with(&sensor, &options)?;
        let mut mono = vec![0u16; w as usize * h as usize];
        develop::develop_with_into(&sensor, &raw, &mut mono, &options)?;
        Ok(())
    }

    // README: "Decoding the plane in parallel".
    fn parallel(container: &Container<'_>, sensor: Sensor, bytes: Vec<u8>, n: usize) -> R {
        use std::num::NonZeroU32;
        use irradiance::plane::{units, unpack_unit_into};

        let order = container.byte_order();
        let mut plane = vec![0u16; n];
        std::thread::scope(|scope| -> Result<(), irradiance::Error> {
            let mut rest: &mut [u16] = &mut plane;
            let mut workers = Vec::new();
            for unit in units(&sensor, &bytes, NonZeroU32::new(512).unwrap())? {
                let len = unit.samples(sensor.width).expect("the band fits usize");
                let (band, tail) = rest.split_at_mut(len);
                rest = tail;
                let (sensor, bytes) = (&sensor, &bytes);
                workers.push(scope.spawn(move || unpack_unit_into(sensor, order, bytes, &unit, band)));
            }
            for worker in workers {
                worker.join().expect("a worker panicked")?;
            }
            Ok(())
        })?;
        Ok(())
    }

    // README: "Embedded previews".
    fn previews(container: &Container<'_>) -> R {
        for preview in container.previews() {
            let preview = preview?; // one bad preview is an Err; iteration continues
            println!("{:?} {}x{} {:?}, {} bytes",
                preview.kind, preview.width, preview.height,
                preview.compression, preview.bytes.len());
        }
        Ok(())
    }

    // README: "Writing a DNG (feature `write`)", the monochrome plane.
    #[cfg(feature = "write")]
    fn write(plane: Vec<u16>, sensor: Sensor, max_pixels: usize) -> R {
        use irradiance::dng::write::{write_into, written_len, Framing, WriteOptions};

        let mut options = WriteOptions::default();
        options.framing = Framing::StandardCrop;
        options.active_area = sensor.active_area;
        options.default_crop = sensor.default_crop_origin.zip(sensor.default_crop_size);
        options.black_level = &sensor.black_levels;
        options.white_level = sensor.white_level.unwrap_or(65535);
        options.opcode_list_3 = sensor.opcode_list_3.as_deref();
        options.unique_camera_model = Some("My Monochrome");

        let len = written_len(&plane, sensor.width, sensor.height, &options, max_pixels)?;
        let mut file = vec![0u8; len];
        write_into(&plane, sensor.width, sensor.height, &options, max_pixels, &mut file)?;
        Ok(())
    }

    // README: "Writing a DNG (feature `write`)", the Bayer plane.
    #[cfg(feature = "write")]
    fn write_bayer(
        mosaic: Vec<u16>,
        (width, height): (u32, u32),
        color_matrix: [irradiance::ifd::Rational; 9],
        as_shot_neutral: [irradiance::ifd::Rational; 3],
        color_matrix_2: [irradiance::ifd::Rational; 9],
        max_pixels: usize,
    ) -> R {
        use irradiance::dng::write::{write_to_vec, CfaPattern, Framing, WriteOptions};

        // Red, green / green, blue, counted from the active area's origin.
        let mut options = WriteOptions::default();
        options.framing = Framing::FullSensor;
        options.cfa = Some(CfaPattern::new([2, 2], &[0, 1, 1, 2]));
        options.color_matrix_1 = &color_matrix;      // XYZ to camera, 9 rationals, required
        options.as_shot_neutral = &as_shot_neutral;  // 3 rationals, optional
        options.color_matrix_2 = &color_matrix_2;    // and the rest of the colour tags, optional
        options.calibration_illuminant_1 = Some(17); // standard light A
        options.calibration_illuminant_2 = Some(21); // D65
        options.unique_camera_model = Some("My Bayer Camera");

        let file = write_to_vec(&mosaic, width, height, &options, max_pixels)?;
        Ok(())
    }
}

/// The body of each fenced `rust` block in `markdown`, in order.
fn rust_blocks(markdown: &str) -> Vec<Vec<&str>> {
    let mut blocks = Vec::new();
    let mut current: Option<Vec<&str>> = None;
    for line in markdown.lines() {
        let fence = line.trim_start();
        match current.take() {
            None => {
                if fence.starts_with("```rust") {
                    current = Some(Vec::new());
                }
            }
            Some(mut body) => {
                if fence.starts_with("```") {
                    blocks.push(body);
                } else {
                    body.push(line);
                    current = Some(body);
                }
            }
        }
    }
    assert!(current.is_none(), "an unclosed rust block in the README");
    blocks
}

/// Lines trimmed of leading and trailing whitespace and joined, framed by
/// newlines so a match is always whole lines.
fn normalised(lines: &[&str]) -> String {
    let mut out = String::from("\n");
    for line in lines {
        out.push_str(line.trim());
        out.push('\n');
    }
    out
}

/// Whether every `rust` block of `readme` appears, as whole lines, in `source`.
/// Returns the first line of each block that does not.
fn missing_blocks(readme: &str, source: &str) -> (usize, Vec<String>) {
    let source_lines: Vec<&str> = source.lines().collect();
    let haystack = normalised(&source_lines);
    let blocks = rust_blocks(readme);
    let missing = blocks
        .iter()
        .filter(|body| !haystack.contains(&normalised(body)))
        .map(|body| {
            body.iter()
                .find(|l| !l.trim().is_empty())
                .unwrap_or(&"")
                .trim()
                .to_string()
        })
        .collect();
    (blocks.len(), missing)
}

/// How many `rust` blocks README.md has. Pinned so a block deleted from the
/// README fails the test instead of leaving its copy compiled here (PATCH-009
/// verify, punch item P-3). Change it together with the README, and add or
/// delete the copy in `mod blocks` to match.
const README_RUST_BLOCKS: usize = 9;

#[test]
fn every_readme_rust_block_is_compiled_here() {
    let readme = include_str!("../README.md");
    let source = include_str!("readme_examples.rs");
    let (count, missing) = missing_blocks(readme, source);
    assert_eq!(
        count, README_RUST_BLOCKS,
        "README.md has {count} rust blocks, README_RUST_BLOCKS says {README_RUST_BLOCKS}: \
         a block was added or deleted. Update README_RUST_BLOCKS alongside the README, and add \
         or delete its copy in tests/readme_examples.rs"
    );
    assert!(
        missing.is_empty(),
        "{} of {count} README rust blocks are not copied verbatim into tests/readme_examples.rs \
         (update the copy so it compiles); first lines: {missing:?}",
        missing.len()
    );
}

/// The check has teeth: a changed line, an added block, and an unclosed fence
/// are each caught.
#[test]
fn the_check_catches_an_edited_block() {
    let source = "fn f() {\n    let a = 1;\n    let b = 2;\n}\n";
    let ok = "text\n```rust\nlet a = 1;\nlet b = 2;\n```\n";
    assert_eq!(missing_blocks(ok, source), (1, vec![]));
    let edited = "```rust\nlet a = 1;\nlet b = 3;\n```\n";
    assert_eq!(
        missing_blocks(edited, source),
        (1, vec!["let a = 1;".into()])
    );
    let partial_line = "```rust\nlet a = 1\n```\n";
    assert_eq!(missing_blocks(partial_line, source).1.len(), 1);
    let added = "```rust\nlet a = 1;\n```\n```rust\nlet c = 3;\n```\n";
    assert_eq!(
        missing_blocks(added, source),
        (2, vec!["let c = 3;".into()])
    );
    let other_language = "```toml\nnot = \"rust\"\n```\n";
    assert_eq!(missing_blocks(other_language, source), (0, vec![]));
    let unclosed = std::panic::catch_unwind(|| rust_blocks("```rust\nlet a = 1;\n"));
    assert!(unclosed.is_err());
}
