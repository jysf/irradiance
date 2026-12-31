# Evidence: decoders, DNG spec, Core Image (IR-REVIEW-01)

Access date for every item: 2026-12-30. Labels: [verified docs] primary doc/metadata read directly; [measured] run locally;
[vendor claim]; [community report]; [search summary] only a search-engine summary was seen; [inference].
"New" = not in docs/future-plans.md (2026-10-27, 2026-11-24) or docs/rust-ecosystem-and-semver-decisions.md.

## Method and clean-room log
- No implementation source of a copyleft RAW project, RustDNG or the Adobe SDK was opened.
- Copyleft-project material that was read: READMEs, docs/ pages, changelogs, release notes, issue titles, PR *descriptions*
  (dnglab #879, #892, #894; no diffs), Cargo.toml, directory listings (file names only, incl. rawler camera TOML names;
  no TOML or cameras.xml contents opened). RawSpeed docs/CameraSupport.rst embeds a short script that builds the docs table; seen.
- dnglab PR descriptions and docs/render.md describe algorithms in prose (demosaic order, normalisation). If the ledger
  treats that as exposure, record it.
- DNG spec: local copy, tools/dng_sdk/src/dng_sdk_1_7_1/DNG_Spec_1_7_1_0.pdf (126 pp, September 2023). SDK readmes read, not source.
- Unreachable: helpx.adobe.com (403), developer.apple.com/forums/thread/843445 (429), raw.pixls.us (no response).

## 1. RawSpeed (darktable-org/rawspeed)
- LGPL-2.1. Active: develop f04002f5e6, 2026-12-29; 268 commits in the last year (GitHub search count). No GitHub releases;
  latest tag v3.6 is 2021-06-09, so consumers track a commit. [verified docs] https://github.com/darktable-org/rawspeed
- Scope (README): supplies "unmodified RAW data" with CFA layout, black level, optional 0..1 scaling, optional junk crop. States it
  does NOT read metadata beyond WB, correct colour, demosaic, or supply thumbnails. "first stage decoding". The application
  (darktable) owns everything after. [verified docs]
- cameras.xml (data/README.md): declarative per make/model/mode: supported flag, decoder_version, canonical ID (matches DNG
  UniqueCameraModel), CFA/CFA2, crop (negative = trim), Sensor black/white with ISO ranges, BlackAreas (masked regions; histogram
  median, overrides black), aliases, decoder hints. Values in the file itself override (e.g. DNG).
  Explicitly NOT a stable format: only the same-version file is guaranteed to work. [verified docs]
- Fuzzing: OSS-Fuzz project librawspeed; libFuzzer, AFL, honggfuzz; ASan, UBSan, MSan. [verified docs]
  https://github.com/google/oss-fuzz/tree/master/projects/librawspeed  Open-bug count: unknown.
- Corpus: raw.pixls.us; sha256 manifest plus timestamp; full set and a CC0-only "masterset" (~1/22 disk, ~1/44 samples).
  Per-sample .hash files are regression hashes from a trusted build, not independent truth; docs warn about miscompiled baselines.
  Optional LLVM LNT for performance tracking. [verified docs] docs/IntegrationTesting.rst, ReferenceSampleArchive.rst
  Current sample/camera totals: not retrieved.
- DNG scope from issues: JPEG XL DNG open since 2023-09 (#516), decompressor PR #971 (2026-06-21) still open. GainMap opcode #267
  (2021) and "opcode level 2" #506 (2023) open. Issue #69 "Improve error handling throughout the library" open since 2017. #1053
  (2026-12-30) reports a 32-bit row-index overflow for >2^31-element images (reporter's claim). [community report]
  Exact DNG compression list and the error model: not determined (clean-room rule).
- NVD: one CVE (CVE-2018-25017). [verified docs]

## 2. LibRaw
- 0.22.3, 2026-10-26 (0.22.2 07-16, 0.22.1 04-06, 0.22.0 2026-01-13). master b2065d21f2, 2026-12-29. Snapshot 202611 dated 2026-11-04.
  [verified docs] https://github.com/LibRaw/LibRaw/releases
- Licence: LGPL-2.1 or CDDL-1.0, chosen by the user. [verified docs]
- Cadence (README): majors every 1.5 to 3 years; snapshots 9-18 months, whose ABI is not frozen and which "should not be used in
  public services" handling unknown files. [verified docs]
- Self-stated scope: rendering inherited from dcraw, further development "not currently planned"; production rendering is out of scope.
  Contributed demosaics/NR were moved out because contributors did not maintain them. ARRI/old RED/C500 support dropped in 0.22.
- CVEs: NVD keyword "libraw" = 75 records; two are other projects (RawSpeed CVE-2018-25017, rawstudio CVE-2014-4978), so about 73.
  By CVE year, all 75: 2013 4, 2014 1, 2015 2, 2017 10, 2018 25, 2020 12, 2021 1, 2023 1, 2025 4, 2026 15.
  CWE: 787 OOB write 18, 125 OOB read 17, 119 11, 190 int overflow 7, 476 null deref 7. [verified docs] services.nvd.nist.gov
  2026 includes lossless_jpeg_load_raw (CVE-2026-21413, 9.8), HuffTable::initval (-20911, 9.8), deflate DNG (-20884) and
  uncompressed FP DNG (-24450): the same codec areas irradiance implements.
  Count is not a quality score: LibRaw publicly calls CVE-2026-111272 a false positive. [verified docs / vendor claim]
- Threads: one object per thread; external sync if moved across threads; separate libraw_r (thread-safe) and libraw builds.
  Memory: instance about 800 KB; raw buffer owned by the instance from unpack() to recycle(); post-process buffer is always
  4 x 16-bit per pixel, whatever the sensor. [verified docs] doc/API-notes.html
- API: open_file, unpack (imgdata.rawdata), then raw2image/dcraw_process. Highlight: 0 clip, 1 unclip, 2 blend, 3-9 rebuild.
- Monochrome: "Full-color and monochrome images": no interpolation, half_size ignored. filters = 0 for full-colour images. A TIFF
  without CFA tags is assumed Bayer by default unless LIBRAW_RAWOPTIONS_ZEROFILTERS_FOR_MONOCHROMETIFFS is set. A changelog entry
  fixes "monochrome DNG files compressed as 2-color component LJPEG". [verified docs]
- DNG: 1.7/JPEG XL only when built with Adobe DNG SDK 1.7.x; opcode lists exposed as raw bytes, applied only through the SDK.
  RawSpeed integration doc still targets old master. [verified docs] README.DNGSDK.txt, README.RawSpeed.txt, Changelog
- Compatibility lesson: the 202611 snapshot adds a caller-ABI check to the constructor (LIBRAW_VERSION_MISMATCH). [verified docs]

## 3. rawler / dnglab, rawloader
- NEW: dnglab v0.9.0, 2026-12-26 (1da3b50034). LGPL-2.1. crates.io rawler is still 0.8.0 (2026-08-30). README: alpha, API not
  stable, "not following SemVer". [verified docs] https://github.com/dnglab/dnglab/releases/tag/v0.9.0
- 0.9.0 adds: DNG 1.7.1 opcodes and processing (#878, empty PR description), BaselineExposure in develop (#879), new plan/execute
  render pipeline (#892), BlackLevelDeltaH/V and spec black model (#894), MaskedAreas (#895), DCP profiles (#947),
  HDR profiles/RGBTables (#948), transparency + semantic masks (#905), FP JXL read (#904), JXL and lossy write (#888/#889), AHD/VNG/RCD
  (#950-952), panics to errors (#944, #953, #963). [verified docs]
- Normalisation changed (#894): before, each 2x2 position was scaled by its own black; now by the maximum black of the plane, as
  the spec defines. DEC-070 already does the latter. #892 changed 2,033 rawdb render digests. So renders from <=0.8.0 and 0.9.0 differ.
- irradiance names 0.7.2 as its dnglab (about 27 mentions); /opt/homebrew/bin/dnglab is 0.7.2. [measured]
- Doc design rules (docs/render.md): scene-referred first; one colour pass; unclipped as long as possible; plan is inspectable.
- Camera data: one TOML per body; Leica set includes every Monochrom plus q3_43_monochrom (names only read).
- Tests: rawdb.dnglab.org, about 100 GiB of samples with snapshots. 27 or so direct deps incl. jxl-oxide, rayon, image, libloading.
  21 reverse deps on crates.io (czkawka_core, rawbit, ...). [verified docs]
- rawloader 0.37.2 (2026-08-15), last push 2026-08-16. LGPL-2.1. Low activity. [verified docs]

## 4. Permissive Rust newcomers
- gamut-dng 2.0.0 (2026-12-25; repo now visualcommons/gamut). MIT/Apache-2.0, forbid(unsafe). Encoder + decoder; differential
  against the Adobe SDK stage 1 and stage 2 (+/-1 of 16 bit); nine CC0 camera files including Leica M Monochrom and M10; typed
  NoiseProfile, PGTM/PGTM2, semantic masks, BigTIFF. No demosaic, render, opcode execution or float samples by design. MSRV 1.92.
  [vendor claim] README, STATUS.md
- FlashRaw 0.7.3 (2026-12-30). MIT/Apache-2.0. Since 11-24: required DNG opcodes applied by default, required-but-unsupported now
  fails; PGTM/PGTM2; highlight reconstruction; camera lens corrections. Reports white balance as not applicable on monochrome.
  Claims 2,008/2,016 raw.pixls.us files. No regular CI. Some audited unsafe. Its table comparing rivals used rawler 0.8.0, so its
  "no opcodes" entry for rawler is stale. [vendor claim]
- photocraft: crates/raw in the app repo (not on crates.io). Now applies WarpRectilinear (2026-12-13) as well as
  GainMap/MapPolynomial. README still says only the latter two. No monochrome claim found. [vendor claim]
  Sister app LightCraft (storytold/lightcraft, created 2026-09-30) has its own raw stack and writes DNG. New.
- filmcraft-dng: still 0.9.0 (2026-10-23). No opcodes named in the part of the README read; no monochrome claim found. [vendor claim]
- No newcomer claims a dedicated monochrome development path. [inference from the pages above]

## 5. DNG specification
- 1.7.1.0 (September 2023) is the newest found. A search summary of Adobe pages reports SDK 1.7.1 build 2611 (2026-06-09) with
  security fixes; not confirmed directly (403). [search summary]
- The spec has no conformance table. "Required" below = the spec says so or DNGBackwardVersion must rise. [inference in grouping]

| Topic | What the spec says | Page |
|---|---|---|
| Ch. 5 order | Linearize, subtract black (BlackLevel + DeltaH + DeltaV), divide by white minus the maximum black of the plane, clip >1. Preserving negatives early is "recommended" | 99 |
| Opcodes | List1 on stored values, List2 after linear reference mapping, List3 after demosaic. In sequence, big-endian. Bit 0 optional, bit 1 skippable for preview. Never run an opcode with a newer version than supported | 58, 105 |
| Opcode clipping | Values are clipped after EACH opcode: 0..1 for List2/3. In tension with the negative-preserving advice on p. 99 | 105 |
| Opcode IDs | 1 WarpRectilinear, 2 WarpFisheye, 3 FixVignetteRadial, 4 FixBadPixelsConstant, 5 FixBadPixelsList, 6 TrimBounds, 7 MapTable, 8 MapPolynomial, 9 GainMap, 10 DeltaPerRow, 11 DeltaPerColumn, 12 ScalePerRow, 13 ScalePerColumn, 14 WarpRectilinear2 | 106-122 |
| Skip rule | After an optional WarpRectilinear2, skip an immediately following WarpRectilinear/WarpFisheye | 105, 121 |
| PGTM | Optional. After BaselineExposure and all opcodes, in RIMM. PGTM2 wins: profile IFD > IFD 0 > PGTM | 71-73, 86-88 |
| Semantic masks, depth, enhanced image | Reading optional | 17-18, 125 |
| NoiseProfile | N(x) = sqrt(S x + O), std dev, x a recorded linear signal in [0,1]. S > 0, O >= 0. One pair, or one per plane. No ISO table: values describe this image. Describes unprocessed data; white noise only. Default from BaselineNoise (1.0 at ISO 100 ~ S 2e-5, O 4.5e-7) | 59-61 |
| BaselineExposure | EV shift of the default rendering zero point, default 0; BaselineExposureOffset adds | 36-37, 63 |
| LinearizationTable | Out-of-range values use the last entry | 27, 99 |
| MaskedAreas | "Not required of DNG readers"; writers must still store black | 44 |
| Float | 16/24/32 bit; raises backward version to 1.4 | 16, 20, 124 |
| Compression | 1, 7; 8 and 34892 (1.4); 52546 JXL (1.7). JXL PhotometricInterpretation list omits CFA (32803); p. 97 suggests row+column interleave to store a mosaic as subimages | 20-22, 97, 124-125 |
| DefaultUserCrop / BestQualityScale | Default full crop / 1.0 | 62 / 30 |
| Monochrome | No monochrome photometric for raw: raw IFD is CFA or LinearRaw, so mono is one-sample LinearRaw [inference]. ColorMatrix1 is required only for non-monochrome files | 22, 32 |

## 6. Core Image CIRAWFilter
Header: MacOSX27.3 SDK (Xcode 27.3, 27C47), CoreImage/CIRAWFilter.h. Host: macOS 26.6.2.
- Look controls in the header: baselineExposure, shadowBias, boostAmount (0 = linear, default 1), boostShadowAmount,
  gamutMappingEnabled (default true), highlightRecoveryEnabled (26.0, default true), localToneMapAmount, luminance/colour NR,
  sharpness, contrast, detail, moire, despeckle (new), lensCorrectionEnabled, exposure, WB, linearSpaceFilter ("applied to the RAW
  image while it is in linear space"), extendedDynamicRangeAmount 0..2 (default 0), scaleFactor 0..1, draftModeEnabled ("minimal loss").
  NR/sharpness/etc. have isXSupported flags and per-image defaults. [verified docs]
- Linear recipe, WWDC21 session 10160: baselineExposure, shadowBias, boostAmount, localToneMapAmount = 0; gamut mapping off.
  The recipe does not mention highlight recovery (added later, default on) or lens correction. [verified docs]
- RAW 9 (OS 27, new): tiled Core ML model joining demosaic and denoise, on the Neural Engine. The session says opt-in; the header
  says new filters default to the newest version: check on 27. colorNoiseReduction, detail and moire no longer apply. Models can
  be on-demand downloads. Session does not mention monochrome or determinism. [verified docs]
  https://developer.apple.com/videos/play/wwdc2026/305/  A beta forum thread reported corrupt version9DNG output. [search summary]
- Camera list, version 27 (support.apple.com/127493, published 2026-12-04): M Monochrom, M Monochrom (Typ 246), M10, M11, Q2 and
  Q3 Monochrom. Not listed: Q3 43 Monochrom, any Pentax, Phase One Achromatic. [verified docs, read through a page summariser]
- Local supportedCameraModels (26.6.2): 944 entries, the same six Monochroms. [measured]
- Local probe of six native-mono DNGs (M9M, Typ 246, three Q2M, Pentax K-3 III Mono): all open, including the unlisted Pentax.
  NR, sharpness, contrast, detail, moire and local tone map all report unsupported. Output is RGB, channel spread < 5e-6 (centre
  256x256). Defaults are NOT neutral: baselineExposure -0.25 to -0.51, shadowBias 5, boost 1, gamut mapping and HR on. [measured]
- With the recipe plus lens correction off, decoders 6.dng/7.dng/8.dng give the same mean and max on the four files tried, and
  repeat runs match. Vendor decoder "6" differs by <= 1e-7. HR was left on. Statistics only, centre crop only, one machine. [measured]
  Whether this equals irradiance's linear plane was not tested. RAW 9 not tested (host is 26).
  (The three probe scripts were session scratch and are not kept; probe/apple.swift is the kept one.)
