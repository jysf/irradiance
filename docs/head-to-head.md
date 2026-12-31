# Head to head: irradiance and the other permissive Rust DNG crates

Measured 2026-12-30 on published crates.io releases, not on `main`. This page backs
the adoption pitch, so the losses are listed as plainly as the wins.

## Short version

- **The original PROJ-007 claim was false.** irradiance is not, and after PROJ-007 would not be,
  "the only permissive pure-Rust crate" that writes a colour raw. `gamut-dng` 2.0.0
  writes colour CFA DNGs today, and Adobe's validator accepts them with the samples
  intact. irradiance 0.3.2 cannot write one at all.
- **The two public writers do not overlap.** irradiance writes monochrome only;
  gamut-dng refuses monochrome.
- **irradiance's wins:** no dependencies, no `unsafe`, every camera DNG in the corpus
  opened and developed, and every mono camera file it re-wrapped passed `dng_validate`
  with no warnings.
- **irradiance's losses:** it opened none of Adobe's 14 sample DNGs (no 3-sample
  LinearRaw, no JPEG XL). It has no colour, compressed or tiled writing. Its colour
  develop was the slowest of the three that have one, narrowly behind flashraw on the
  large files.
- **Not a difference:** plane accuracy on camera files, repeatability, and panics. All
  four did well on all three.

## The crates

| | irradiance 0.3.2 | gamut-dng 2.0.0 | filmcraft-dng 0.9.0 | flashraw 0.7.3 |
|---|---|---|---|---|
| Licence (declared) | MIT OR Apache-2.0 | MIT OR Apache-2.0 | MIT OR Apache-2.0 | MIT OR Apache-2.0 |
| Licence files in the package | yes | no | no; no repository link either | yes |
| Direct runtime dependencies | **0** | 9 | 2 (1 without `threads`) | 7 (4 with no default features) |
| Other crates linked in total | **0** | 26 | 7 (1 without `threads`) | 21 (16 minimal, 41 with `jpegxl`) |
| `unsafe` in the crate itself | none, forbidden | none, forbidden | none, forbidden | 73 blocks, 37 `unsafe` fns/impls (own crate family) |
| `unsafe` in its dependencies | no dependencies | yes | yes | yes |
| MSRV (declared) | 1.90, checked | 1.92, not checked | 1.95, checked | 1.85, not checked |
| Reads DNG | yes | yes | yes | yes, plus about 40 other formats (its claim) |
| Develops to an image | mono and colour | no, by design | mono and colour | mono and colour |
| Writes DNG | **mono only** | **colour only** | through a feature its README calls "tests only" | no |
| Writes a colour CFA DNG | **no** | **yes** | yes, same caveat | no |
| Write compression | none | none, Deflate, lossless JPEG; JPEG XL opt-in (not tested) | none, lossless JPEG | n/a |
| Writes tiles | no | yes | yes | n/a |

"Linked" counts normal dependencies on macOS arm64 without procedural macros and their
build-time dependencies. `unsafe` counts are a text scan of `src/` with comments and
strings removed. They include test and feature-gated code, so read them as a scale.

## Reading camera files

Each crate decoded the stored sensor plane of every Tier-B DNG. Each plane was compared,
sample for sample, with the stage 1 image Adobe's `dng_validate` 1.7.1 writes.

| 16 camera DNGs | irradiance | gamut-dng | filmcraft-dng | flashraw |
|---|---|---|---|---|
| Plane opened | **16** | 14 | **16** | **16** |
| Plane identical to Adobe's | **16** | 14 | **16** | **16** |
| Developed | **16** | n/a | 15 | **16** |
| Panicked | 0 | 0 | 0 | 0 |

The files: Canon 5D III, Nikon D300S, Pixel 3a / 4a / 7 Pro, Leica M10, M11, Q2, Q3,
SL3, Q2 Monochrom (3 files), M Monochrom, M Monochrom Typ 246, Pentax K-3 III Monochrome.

The refusals:

- **gamut-dng, Nikon D300S:** "raw image data is truncated". The file, written by dnglab
  0.7.2, stores 12 `RowsPerStrip` values where TIFF allows one.
- **gamut-dng, Pentax K-3 III Mono:** `BlackLevelRepeatDim` has one value, not two. That is
  what the camera writes. filmcraft-dng decodes this plane but fails to develop it
  ("short field").

Both tags are out of spec, so refusing is defensible. The other readers, Adobe's
included, accept them.

On the one non-DNG file, the Pentax PEF, only flashraw succeeded. The other three
returned an error, as DNG readers should.

## Reading Adobe's sample files

The Tier-B corpus is what irradiance was developed against, so it favours irradiance.
The 14 sample DNGs in Adobe's DNG SDK 1.7.1 are a check on that. They favour gamut-dng,
which tests against them. Several are near-copies of each other.

| 14 Adobe samples | irradiance | gamut-dng | filmcraft-dng | flashraw |
|---|---|---|---|---|
| Plane opened | **0** | 12 | 10 | 13 |
| Identical to Adobe's stage 1 | 0 | 10 | 10 | 11 |
| Panicked | 0 | 0 | 0 | 0 |

- **irradiance** refuses 13 because the raw has 3 samples per pixel (`NoSensorIfd`) and
  one because it is JPEG XL (`UnsupportedCompression`). These are typed errors, but
  this is a real gap: Apple ProRAW is reported to use the same 3-sample layout.
- **gamut-dng** and **filmcraft-dng** both refuse the two floating-point files.
  filmcraft-dng also refuses JPEG XL, as its README says.
- **flashraw** needs its optional `jpegxl` feature for the JPEG XL files, and it was on.
  Its 11th match is the uncompressed float file, through its `f32` output.
- **flashraw scrambles one file.** On `03_jxl_bayer_raw_integer.dng` (JPEG XL Bayer with
  2 x 2 row and column interleave) it returned success and no warning, but the plane is
  rearranged and the developed picture is visibly broken into coloured blocks.
  gamut-dng's plane agrees with dnglab 0.7.2 to within 1 on every sample checked.

This `dng_validate` build cannot decode JPEG XL, so the three JPEG XL files have no Adobe
reference. On the other one that opened, `01_jxl_linear_raw_integer.dng`, flashraw equals dnglab and
gamut-dng differs in about 1.3% of samples (mean difference 0.02, largest seen 1,629 of 65,535).
flashraw uses the `jxl-oxide` decoder, and so does dnglab's `rawler` library according to
[the ecosystem survey](rust-ecosystem-and-semver-decisions.md), so their agreement is not
independent. This page does not say which is right.

## Writing

Every written file went through `dng_validate`. Its stage 1 image was compared with the
samples that went in, and the file was read back with all four crates.

**Synthetic 640 x 480 plane, 16-bit:**

| | irradiance | gamut-dng | filmcraft-dng (`writer`) |
|---|---|---|---|
| Mono, uncompressed | clean | refused | clean |
| Mono, lossless JPEG; tiled lossless JPEG | not supported | refused | clean |
| Colour CFA, uncompressed | **not supported** | clean | clean |
| Colour CFA, lossless JPEG; tiled lossless JPEG | **not supported** | clean | clean |
| Colour CFA, Deflate | **not supported** | samples intact, but one validator error | not supported |

"Clean" means no errors or warnings, and samples identical in Adobe's reader. For Deflate on
CFA data the validator prints "ZIP compression is limited to floating point, 32-bit
integer, ..." and still reads the file and exits 0.

**Camera files re-wrapped** (read with the crate, written with the same crate):

- **irradiance:** all 6 mono files written, all samples intact, 0 warnings. The 10
  colour files cannot be written: `WriteOptions` has no CFA or colour fields.
- **gamut-dng:** 9 of the 10 colour files written, both as strips and as tiles, all samples
  intact, 0 errors. The Nikon file fails at the read step, and mono is refused ("only
  3-colour (RGB) raw images are supported so far").
- **gamut-dng loses the default crop on 4 of those 9** (Canon and the three Pixels), and
  Adobe then prints four padding warnings per file that the originals do not trigger.
  Those cameras store `DefaultCropOrigin` and `DefaultCropSize` as RATIONAL, which DNG
  allows; the files that kept their crop store integers. The decoder returned no crop,
  and the tags were not in its raw or IFD 0 extras either, although its README says
  nothing is silently dropped. The fifth file with a warning, the Leica M10, also has one in its original.
- **gamut-dng resets `Orientation` to 1** in the one rotated file inspected (Leica Q3).
  The original value is available to the caller among the decoder's extras.
- **filmcraft-dng** was tested on synthetic input only, because its writer is documented
  for tests. **flashraw** has no writer.

## Repeatability and hostile input

**Same input, same bytes: yes for all four.** Every plane, develop and written file was
produced twice, in separate processes, and matched. This is one machine and one build. It
says nothing about other CPUs or versions, which irradiance covers separately in
[determinism.md](determinism.md).

**No crate panicked.** 500 seeded mutations (byte changes and truncations) of each of 5
small files, 2,500 per crate, in a release build and again with overflow checks on. A
deliberately faulty decoder run through the same harness was caught, so the check can
fail. This is a smoke test, not a fuzzing campaign. For irradiance only 4 of the 5 files
exercise the decoder, because it refuses the fifth outright.

flashraw decoded more damaged lossless-JPEG files than the others (483 of 500, against 130 to
355). Its documentation explains why: by default it fills corrupt data with zeros and
records a warning instead of failing.

## Speed

**Rough figures only.** Other sessions were running fuzzers and tests throughout. The load
average was 17 to 41 on 14 cores, and high enough to distort the threaded figures. Crates took
turns within each round. Each cell is median ms (fastest ms) of 12 runs, with the file already in
memory.

**Decode the plane**

| File | irradiance | irradiance, 1 thread | gamut-dng | filmcraft-dng | flashraw | flashraw, 1 thread |
|---|---|---|---|---|---|---|
| Leica Q2M, 47 MP, uncompressed | 6 (4) | 17 (13) | 360 (328) | 90 (76) | 8 (5) | 12 (9) |
| Leica Q2, 47 MP, uncompressed | 6 (4) | 14 (13) | 346 (336) | 88 (79) | 6 (5) | 10 (9) |
| Leica SL3, 60 MP, lossless JPEG | 283 (256) | 289 (267) | 795 (741) | 346 (322) | **55 (42)** | 230 (207) |
| Pixel 7 Pro, 11 MP, lossless JPEG | 16 (13) | 66 (61) | 191 (173) | 19 (15) | 13 (8) | 51 (48) |

**Decode and develop**

| File | irradiance | irradiance, 1 thread | filmcraft-dng | flashraw | flashraw, 1 thread |
|---|---|---|---|---|---|
| Leica Q2M, mono | **106 (90)** | 464 (422) | 174 (132) | 347 (289) | 1618 (1521) |
| Leica Q2, colour | 607 (559) | 3467 (3363) | **285 (239)** | 555 (519) | 2961 (2831) |
| Leica SL3, colour | 1248 (991) | 7089 (4951) | **670 (571)** | 1158 (777) | 5566 (4351) |
| Pixel 7 Pro, colour | 113 (90) | 680 (651) | 95 (63) | **70 (59)** | 467 (428) |

How to read these:

- **The develops do different work, so this is not a ranking of equal jobs.** irradiance
  writes linear 16-bit and applies the lens and gain opcodes the files carry.
  filmcraft-dng writes linear `f32` RGBA and, by its own README, ignores opcodes.
  flashraw writes a finished 8-bit picture with its own tone and highlight handling.
  Picture quality was not compared.
- irradiance does not get faster with threads on the SL3 plane. flashraw does, by about 4 times.
- irradiance's plane decode is single-threaded by default. The threaded column uses the
  parallel recipe from its README, run on 14 threads.
- gamut-dng's decode also unpacks previews and metadata, which the others skip. Its figure
  and flashraw's include one extra copy of the plane made by the harness.

## What this means for the pitch

- **Do not use** "the only permissive pure-Rust crate that writes a colour raw". The PROJ-007
  brief said it until this comparison, and has been corrected. gamut-dng 1.0.0 was published on 2026-07-21, four
  months before that brief, though only 2.0.0 was tested here.
- **PROJ-007 still has a case, but a different one:** one crate that writes both mono and colour,
  with no dependencies, and that lets the caller keep a camera file's crop and orientation.
- **Safe to say today:** no dependencies; no `unsafe`; all 16 corpus camera files decoded
  identically to Adobe's SDK; mono files re-wrapped with no validator warnings.
- **Do not say:** panic-free or repeatable as if the others are not; fastest; or broad DNG
  support without naming the 3-sample LinearRaw and JPEG XL gaps.

## Method and limits

- **Machine:** Apple M4 Pro, 14 cores, 48 GB, macOS 26.6.2, rustc 1.99.1, release builds.
- **Versions:** pinned exactly, from crates.io. Features on: irradiance `write`, filmcraft-dng
  `writer`, flashraw `jpegxl`. Everything else at defaults.
- **Not tested:** Lightroom, picture quality, other platforms, memory use, gamut-dng's JPEG XL
  encoder, its separate preserving-rewrite API, or flashraw's GPU path and non-DNG
  formats beyond one PEF.
- **Clean room:** no code or text from the other crates is in this repository. Their
  READMEs, docs, public signatures and, for gamut-dng, parts of the encoder, raw-image and
  profile source were read to call them correctly and check their claims.
- **Adobe's SDK** was used only as a local tool. It is not vendored and not in CI.

## Running it again

The harness depends on the other crates, so it lives outside this repository. It is one Rust
binary and four Python scripts, kept in `head-to-head/` next to the maintainer's
irradiance checkout, beside `images/` and `tools/dng_sdk/`. From the directory that holds
all of them:

```bash
export IRRADIANCE_CORPUS_DIR="$PWD/images"
cd head-to-head/harness
cargo build --release
cargo build --profile checked --target-dir target-checked
cd ..
```

Adobe's reference planes come first, because the scripts compare against them:

```bash
mkdir -p out/stage1 out/tmp out/mut results
SDK=../tools/dng_sdk
find ../images $SDK/src/dng_sdk_1_7_1/sample_files -iname '*.dng' | while read -r f; do
  $SDK/build/dng_validate -1 "out/stage1/$(basename "$f")" "$f"
done
```

Then the runs. Do the timing last and on its own:

```bash
python3 scripts/sweep.py results/sweep.json    # planes and develops, twice each
python3 scripts/write.py                       # writers, dng_validate, read-back

H=harness/target/release/head-to-head
$H synth gamut cfa out/mut/g-cfa-ljpeg.dng ljpeg
$H synth gamut cfa out/mut/g-cfa-tiled.dng tiled
$H synth irradiance mono out/mut/i-mono.dng none
$H synth filmcraft cfa out/mut/f-cfa-none.dng none
cp ../tools/dng_sdk/src/dng_sdk_1_7_1/sample_files/05_PGTM2_unsigned8.dng out/mut/sdk05.dng
$H mutate control out/mut/i-mono.dng 500 20261230    # must report panics
python3 scripts/mutate.py 500

python3 scripts/timing.py
```

Dependency counts come from a probe crate per row, with `cargo tree -e normal,no-proc-macro`.
