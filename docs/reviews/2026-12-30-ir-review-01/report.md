# IR-REVIEW-01: independent RAW engine research and architectural review

Status: research review, 2026-12-30. **Nothing here is a decision**, and no product code,
API, dependency or decision record was changed. IDs are not minted here.

Follow-ups the same day, after 342 Q2 Monochrom frames became available:
[warp-kernel-plan.md](warp-kernel-plan.md) (R2, now an opt-in choice). Where it differs from this report, it is newer.

Baseline: `a43449e` (main, 0.3.1 plus eight commits). Host: Apple M4 Pro, 14 cores, 48 GB,
macOS 26.6.2, rustc 1.99.1.

Evidence labels: **[code]** read in this repository; **[docs]** published documentation;
**[measured]** run for this review; **[vendor]** a manufacturer or project's own claim;
**[community]** user reports; **[inference]** engineering reasoning; **[hypothesis]** not
yet tested. Links, versions, licences and access dates for external facts are in
[evidence-decoders.md](evidence-decoders.md) (E1), [evidence-development.md](evidence-development.md)
(E2) and [evidence-science.md](evidence-science.md) (E3).

**Clean-room deviation.** The brief asked for competing engines' source to be inspected.
This repository forbids that for copyleft engines (`guidance/constraints.yaml`,
`AGENTS.md`), and the maintainer confirmed the rule during the review. No source from
RawSpeed, LibRaw, dcraw, rawler, rawloader, darktable, RawTherapee, ART, spektrafilm,
RustDNG or the Adobe SDK was opened in this review (see §14 for an earlier case). They were studied through documentation, release notes, issues and
metadata, and LibRaw, `dnglab` (by the existing tests) and `dng_validate` were run as
black boxes. An audit of every repository path fetched in the session found only READMEs,
docs pages, changelogs and build metadata. Two exposures to record: `dnglab` PR prose and
`docs/render.md` describe algorithms in words, and one RawSpeed docs page embeds a short
script that builds its own table. Internals that cannot be known this way are marked unknown.

## 1. Executive assessment

**The direction is sound. Keep it.** irradiance is a small, permissive, dependency-free,
deterministic DNG engine whose decoding agreed with LibRaw on every sample of all 14 held
DNGs. No permissive alternative found claims a dedicated monochrome development path.

The weak spot is not decoding, safety or performance. It is that **nobody has been
measuring photographic quality**. The test suite proves the code does what the project's own
documents say. It cannot notice when the document is the thing that is wrong. That
produced the review's three main findings:

1. **The lens-correction step softens Q2 Monochrom files more than Adobe's or Apple's does.**
   It keeps 67% of fine-grain amplitude at the median, against 86% for Adobe's SDK and
   81% for Apple's decoder on the same synthetic file. The softening varies across the frame.
2. **The demosaic's colour correction term is half the size the cited patent gives.** The spec,
   the provenance ledger and the hand-computed test fixtures all repeat the same formula, so
   every test passes. Correcting it alone makes real scenes *worse*. Correcting it
   together with white balance before demosaic gives mixed results, so this needs study,
   not a quick fix.
3. **`FullActiveArea` can return non-image rows on the Q2 Monochrom.** The last 18 rows
   inside the camera's own declared active area are garbage. The default crop is unaffected.

Direct monochrome demosaic from colour sensors, the most attractive headline idea in the
brief, did not earn its place: see §9.

### Answers to the brief's 25 questions

| # | Question | Answer |
|---|---|---|
| 1 | Is the direction sound? | Yes. |
| 2 | Is the scope appropriate? | Yes. DNG decode, develop to linear, mono mix, tone primitives. Resist growing into looks or editing. |
| 3 | What does it do well? | Exact decoding, typed refusals, no unsafe code, determinism, provenance, speed. |
| 4 | What should be preserved? | Those, plus the caller-owned-buffer API and version constants for output changes. |
| 5 | What should be reconsidered? | Bilinear warp; self-derived test oracles as the only judge of image quality; the demosaic's provenance claim. |
| 6 | Is it reinventing anything? | Lossless JPEG and DNG parsing, knowingly. The mature versions are copyleft or non-Rust, so this is justified. A further camera-support database would not be. |
| 7 | Is an independent engine justified? | Yes, for DNG monochrome with reproducible output. Not as a universal RAW library. |
| 8 | What does pure Rust buy and cost? | Buys safety on hostile files, WebAssembly, simple licensing and builds. Costs camera breadth and the maintainer's time re-deriving known work. |
| 9 | Remain DNG-focused? | Yes. |
| 10 | NEF, ARW, CR3, RAF? | High cost and mostly undocumented; the clean-room rule makes them dearer still. No monochrome body in the target list needs them except by conversion. Defer. |
| 11 | DNG conversion for interop? | Yes, as the documented route for other formats. Conversion quality is the converter's responsibility. |
| 12 | RawSpeed, LibRaw, rawler? | Black-box references. Not backends. |
| 13 | Is mono specialisation credible? | Yes, but "credible" now depends on fixing sharpness and offering noise information, not on more decoding. |
| 14 | Does direct mono measurably improve results? | Not on clean data. A simple adaptive estimator wins at high noise only. |
| 15 | Most valuable missing photographic capability? | For irradiance, a resampler that preserves detail. After that, exposed noise and exposure metadata. |
| 16 | Largest correctness risk? | Shared-mistake oracles: spec, ledger and fixtures derived from one reading. |
| 17 | Largest performance risk? | Lossless JPEG at 60 MP (about 0.25 to 0.29 s, single-threaded) and memory near 0.6 GB on iPad-class devices. The device side is untested. |
| 18 | Largest architectural risk? | The warp living in two places (irradiance and Onyx's GPU viewport) and having to agree. |
| 19 | Spending too much effort on? | Process and bookkeeping relative to image-quality evidence. One performance stage is recorded at $672.77. |
| 20 | Failing to investigate? | Sharpness, noise texture, and comparison with Apple's and Adobe's output. |
| 21 | Remove or simplify? | No feature needs removing. Drop the "536,832 recovered photosites" claim and the optical-black assumption for the Q2M; lighten process for changes that cannot alter pixels. |
| 22 | Two five-day sprints? | §16.4. |
| 23 | What is genuinely exceptional? | Bit-exact, tested determinism with version constants, in a zero-dependency permissive crate. Nothing found in the survey documents the same promise. |
| 24 | Outside thinking worth an assignment? | Joint denoising built on the luminance/chrominance view of a Bayer mosaic (Condat 2010), and film-print modelling from published datasheets (for Onyx). |
| 25 | Would I choose it for Onyx? | Yes for DNG monochrome files, with Apple's RAW decoder as the fallback for everything else, and after the warp finding is addressed. |

## 2. Verified current capabilities

[code] unless noted.

| Area | State |
|---|---|
| Containers | DNG and TIFF-structured files. Vendor formats refused. |
| Compression | Uncompressed (8 to 16 bit) and lossless JPEG (SOF-3), strips and tiles. |
| Refused, with typed errors | JPEG XL (52546), lossy DNG, 3-sample LinearRaw (ProRAW), X-Trans, staggered CFA, tangential warp terms. |
| Opcodes | WarpRectilinear (radial), FixBadPixelsConstant, GainMap, plus parsing of the list structure. WarpRectilinear2 (id 14) has no handling of its own. |
| Mono | Native mono develop: levels, warp, crop, orientation, 16-bit linear output. |
| Colour | Bayer only. Hamilton-Adams demosaic, dual-illuminant matrices, white balance, spectral mono mixer. |
| Tone | sRGB and mono curves; `f32` extended Reinhard and sRGB encoders just merged. Hable planned next, then release. |
| Writing | DNG writer behind the `write` feature. CFA writing is in design. |
| Numerics | Integer demosaic, `f64` warp and matrices, 16-bit boundaries, clamp at black. |
| Safety | `forbid(unsafe_code)`, five panic lints, 8 fuzz targets, typed errors. |
| Dependencies and licence | Zero runtime dependencies. MIT or Apache-2.0. MSRV 1.90. |
| Parallelism | Scoped threads in `_threaded` entry points, identical output. No explicit SIMD. |
| Reproducibility | Output pinned by `DEVELOP_VERSION` 9, `MONO_MIX_VERSION` 1, `TONE_MAP_VERSION` 1. |
| Tests | [measured] 1,331 passed, 0 failed, 1 ignored, with the camera corpus present. |
| Not read | `BaselineExposure` and `NoiseProfile` are not exposed on `Sensor`. A caller can reach them only through raw tag access. |
| CI gap | No real camera file runs in CI, by policy. All camera evidence is from one machine. |

## 3. Architecture and pipeline

```
bytes -> Container (IFD walk) -> Sensor (validated layout, levels, opcodes)
      -> plane::unpack_into (uncompressed | SOF-3)            [u16 sensor plane]
         -> mono:   levels -> warp -> crop -> orientation     [u16 linear]
         -> colour: levels -> gain map -> demosaic -> WB+matrix
                    -> warp -> crop -> orientation            [u16 linear]
         -> mix:    mosaic -> demosaic -> weights -> mono geometry [u16 linear]
      -> tone / encode (u16 curves, or f32 display-linear)
```

The split between container, sensor description, plane and develop is clean, and a caller
can stop at any stage with its own buffer. That is the right shape for Onyx: use the
sensor plane or linear output and do the interpretation in Metal.

## 4. Engine inventory

| Engine | Version seen | Licence | Useful to irradiance as |
|---|---|---|---|
| RawSpeed | `f04002f5e6`, 2026-12-29 | LGPL-2.1 | Model of scope discipline: stops at unmodified sensor data |
| LibRaw | 0.22.3, 2026-10-26 | LGPL-2.1 or CDDL-1.0 | Second plane oracle, and a warning about parser CVEs |
| rawler / dnglab | dnglab 0.9.0, 2026-12-26; crate 0.8.0 | LGPL-2.1 | Reference renders; now applies opcodes |
| rawloader | 0.37.2 | LGPL-2.1 | Little; low activity |
| gamut-dng | 2.0.0, 2026-12-25 | MIT/Apache-2.0 | Closest permissive DNG peer; no demosaic or render |
| FlashRaw | 0.7.3, 2026-12-30 | MIT/Apache-2.0 | Broadest permissive competitor; claims unverified |
| darktable | 5.8.0, 2026-12-21 | GPLv3 | Edit versioning, mono capture sharpening, exposure defaults |
| RawTherapee | 5.13, 2026-07-26 | GPLv3 | Capture sharpening design |
| ART | 1.26.12, 2026-12-12 | Copyleft | Proof that cutting scope keeps one maintainer going |
| AccuRaw Monochrome | 3.3.2 | Commercial | Evidence of a small paid mono niche ($129.99) |
| Iridient Developer | 5.6, 2026-10-05 | Commercial | Ships mono-specific demosaic |
| Adobe DNG SDK / spec | 1.7.1 | Adobe | Reference for opcode output |
| Apple Core Image RAW | decoders 6 to 9 | System | Onyx fallback and comparison target |

## 5. Feature matrix

"-" means not established, not absent. Sources: E1 and E2 sections of the same name.

| | irradiance | LibRaw | RawSpeed | dnglab 0.9 | gamut-dng | FlashRaw | darktable | Apple RAW |
|---|---|---|---|---|---|---|---|---|
| Permissive licence | yes | no | no | no | yes | yes | no | system |
| Vendor formats | no | yes | yes | yes | no | yes [vendor] | yes | yes |
| JPEG XL DNG | no | with Adobe SDK | open PR | yes | - | - | - | - |
| Applies DNG warp | yes | only via SDK | - | opcodes added; warp not confirmed | no | yes [vendor] | - | yes [measured] |
| Dedicated mono develop | yes | mono passes through | n/a | - | no render | none claimed | yes | mono accepted; behaviour undocumented |
| Mono capture sharpening | no | - | - | - | - | - | yes, since 5.4 | not on mono files probed |
| Versioned, bit-exact output promise | yes | - | regression hashes | digests changed in 0.9 | - | - | not guaranteed | decoder versions, no bit-exact promise found |

## 6. Decoder and format compatibility

**Plane agreement (EXP01) [measured].** irradiance's unpacked planes against LibRaw
0.22.3's `unprocessed_raw`: **0 differing samples on all 14 held DNGs**, covering the Q2
Monochrom, M Monochrom, Typ 246, K-3 III Monochrome, Q2, M10, M11, Q3, SL3, Pixel 3a, 4a and
7 Pro, 5D III and D300S. LibRaw is separate from rawler, so this narrows the risk of
relying on one reference. Limits: one or a few files per body, and both could still share a misreading of a file.

**DNG features (assessment, not certification).**

| Feature | Status | Consequence |
|---|---|---|
| Levels, linearisation, active area, crop, orientation | supported | - |
| Uncompressed, lossless JPEG | supported | - |
| Lists 1 to 3, mandatory-opcode refusal | supported | correct policy |
| Black normalisation by the plane's maximum black | supported | dnglab only matched this in 0.9.0 |
| `BaselineExposure` | not exposed | non-zero on the K-3 III Mono (-0.51 EV), M10 (-0.78), Pixels (+0.58, +0.90); 0 on the held Leica monos |
| `NoiseProfile` | not exposed | among held files, only the Pixels carry it |
| `MaskedAreas` | optional for readers | fine to leave |
| JPEG XL, 3-sample LinearRaw | refused | excludes ProRAW and recent phone DNGs |
| Profile gain tables, semantic masks, depth | not supported | optional for readers; correct to skip |

**Camera coverage (EXP04).** Every held native-mono file decodes. The newer M10, M11, Q3 and
Q3 43 Monochroms, GR IV Monochrome and Phase One Achromatic are **untested**: no files held. Apple's
published list names six Leica Monochroms and omits the Q3 43 Monochrom, but Apple's local decoder also
opened the unlisted Pentax, so that list understates support. Whether Apple's RAW 9 covers any
Monochrom is unknown; the host cannot run it.

## 7. Numerical and photographic quality

### 7.1 Lens-correction softening (the main finding)

Method: a synthetic white-noise DNG carrying a real Q2 Monochrom correction, run through
irradiance, Adobe's `dng_validate` and Apple's `CIRAWFilter` set to neutral. The figure is
the noise amplitude that survives, in 32x32 blocks. Control: my bilinear reproduced
irradiance exactly, 0 of 47,263,744 pixels different. Apple with lens correction off scored
1.000. [measured]

| Resampler | Median kept | 10th to 90th percentile |
|---|---|---|
| **irradiance (bilinear)** | **0.665** | 0.606 to 0.717 |
| Catmull-Rom (probe) | 0.813 | 0.761 to 0.864 |
| Apple decoder 8.dng | 0.813 | 0.761 to 0.865 |
| Adobe SDK 1.7.1 | 0.856 | 0.812 to 0.901 |
| Lanczos3 (probe) | 0.893 | 0.853 to 0.933 |

Contrast kept by fine sine patterns, median (cycles per pixel):

| Frequency | Bilinear | Catmull-Rom | Lanczos3 |
|---|---|---|---|
| 0.25 | 0.82 | 0.94 | 1.01 |
| 0.35 | 0.69 | 0.83 | 0.93 |
| 0.45 | 0.59 | 0.72 | 0.75 |

On flat patches of three real Q2 Monochrom frames, fine noise kept was 0.50 to 0.51 with
bilinear and 0.68 with Catmull-Rom. At 3x magnification the difference on a real detailed crop is **visible but
modest**: grain and thin strands are softer. I looked at one crop from one frame. [measured]

![Fine-noise amplitude kept by the current warp across the frame; brighter keeps more](noise_map.png)

Why it was missed: `DEC-024` planned to try a sharper kernel if the comparison score was
poor, but the comparison tool did not apply the correction at all, so the score meant
nothing and the sharpness question was dropped with it. Bilinear remained for simplicity.

Costs of sharper kernels [measured]: worst overshoot on hard edges is 7.4% of the step for
Catmull-Rom and about 10 to 12% for Lanczos3, against none for bilinear. In my unoptimised
probe on 12 threads, Catmull-Rom took 114 ms against 59 ms, and Lanczos3 568 ms.

Limits: noise kept is not the same thing as perceived sharpness, and some users like smoother grain.
Adobe's exact kernel was not identified; it matched none of my three. The Q2, Q3 and SL3
colour bodies use the same warp code and were not measured.

### 7.2 Demosaic correction term

US 5,629,734 divides the colour correction term by 2, by 2 on diagonals and by 4 when both diagonals
are combined; US 5,506,619 agrees. `SPEC-031` and `src/demosaic.rs`
divide by 4, 4 and 8. The green step is right. The hand-computed fixtures use
the same formula, so they cannot detect it. On a balanced neutral grating, red comes back as 0.593 where the
truth is 0.737. [code] [docs] [measured]

It has stayed hidden because the demosaic also runs before white balance, where neutral
detail differs between channels, and the two errors partly cancel. Results are in §9.

### 7.3 Clamping at black

I expected clamping to lift shadows. **It does not matter at the sensitivities tested.** Only
0.007 to 0.04% of Q2 Monochrom pixels fall below black, and the bias is at most about
+0.7 raw units in blocks averaging 8 to 32 units above black. Five frames were ISO 1600 and one ISO 200;
the later survey to ISO 6400 found a median below-black share under 0.2% at every ISO, without re-measuring bias. [measured]

### 7.4 Non-image data in Q2 Monochrom files

- The last **18 rows (5614 to 5631)** of the declared active area are garbage in all three
  held frames, and LibRaw reads the same values. A later survey found them in 311 of 342 further frames. The default crop stops at row 5608, so normal output is clean.
- With `FullActiveArea`, 151,056 output pixels touch them at `warp_alpha` 0, 2,762 at 0.30, none
  from 0.35 upward (one frame's correction, tested in steps of 0.05). The advertised 536,832 "recovered" photosites
  include those 151,056, about 28%.
- The 32 columns to the right of the active area are fill and image spill, **not optical black** as
  `future-plans.md` supposes. The Q2 colour body has 8 constant rows at the bottom; the held Q3 file is clean. [measured]

## 8. Native monochrome (MONO01, 03, 04, 05)

**Verdict: the scientific path is right; the finish is not.** Not demosaicing, applying the spec's
order and staying linear is correct.

- **Separation (MONO01).** Keep "scientific decode", "calibrated develop" and "interpretation" apart.
  irradiance owns the first two. The API already allows this.
- **Profiles (MONO03).** A mono sensor's spectral response is fixed at capture and cannot be
  changed later. Useful per-camera data is noise, exposure and level behaviour, not colour
  matrices. Read what the file states first. Add measured profiles only once flats and dark frames exist.
- **Default development (MONO04).** A linear mono file looks flat without a tone curve. Reports from 2012 to
  2015 say Adobe gave these files none by default, while Apple's defaults apply exposure,
  shadow and boost adjustments. The choice of starting look belongs to Onyx. irradiance should supply `BaselineExposure`.
- **Highlight and shadow intelligence (MONO05).** With one channel there is nothing to
  rebuild a clipped highlight from. A clip map and a noise estimate are honest primitives;
  "recovery" would be invention. Single-frame noise fits were too contaminated by scene content to use (one gave a negative
  read-noise term).
- **Capture sharpening.** darktable since 5.4 and RawTherapee offer it for mono. The basis,
  Richardson-Lucy, is published. Fix the warp first, otherwise sharpening repairs self-inflicted blur.

Community sensor data suggests mono bodies gain about 0.7 to 1.2 stops in low light, and little at base ISO.

## 9. Direct monochrome from colour sensors (MONO02, EXP03)

**Theory [inference].** Any linear demosaic followed by a weighted mix already *is* a
linear direct filter. The best possible estimate of a mix is the mix of the best
estimates. So direct mono has no built-in quality advantage. It can only beat a demosaic that is itself imperfect, or save work.

**Experiment [measured].** Seven colour scenes reduced 4x to make known truth, re-mosaiced,
three noise levels, leave-one-scene-out training. Control: my copy of the current demosaic
matched irradiance with 0 differing samples on all seven. Mean PSNR in dB, higher is better:

| Mono mix | Noise | Current | WB first | Patent term only | **Both** | Linear direct | Adaptive direct |
|---|---|---|---|---|---|---|---|
| Rec.709 | none | **46.64** | 46.23 | 45.66 | 46.50 | 43.57 | 44.42 |
| Rec.709 | ISO 1600-like | **42.60** | 42.20 | 41.71 | 42.13 | 41.62 | 41.96 |
| Rec.709 | ISO 6400-like | 38.74 | 38.32 | 37.96 | 38.15 | 39.17 | **39.41** |
| Red filter | none | 40.26 | 40.49 | 36.31 | **41.79** | 39.03 | 39.54 |
| Red filter | ISO 1600-like | 37.55 | 38.38 | 33.96 | **38.64** | 37.82 | 38.11 |
| Red filter | ISO 6400-like | 34.26 | 35.28 | 31.14 | 35.01 | 36.09 | **36.31** |

Scenes where applying both changes beat the current output, out of 7:

| | Colour | Native luma | Rec.709 | Red filter | Ortho |
|---|---|---|---|---|---|
| No noise | 4 | 3 | 3 | **6** | 1 |
| ISO 1600-like | 4 | 3 | 1 | **6** | 1 |
| ISO 6400-like | 3 | 0 | 1 | **5** | 1 |

What this supports:

- **Never fix the divisor alone.** It is worse in every mean measured.
- Doing both helps the red-filter mix consistently. **Elsewhere it is a wash or slightly
  worse.** The colour average rises 0.73 dB, but that rests on three bodies (Q3, SL3, M11); the other four fall by 0.39 dB on average.
- Direct mono loses on clean data and wins at high noise, where it is really acting as a denoiser.

Limits: reduced scenes, simplified noise, one metric, no viewing test, and no published
adaptive luminance/chrominance method implemented. Public evidence elsewhere is thin: one
simulated comparison (RWMono) also favours demosaic-then-convert. AccuRaw and Iridient
sell mono demosaics, but no measured benefit on intact Bayer files was found. A CEA patent
(US8873847B2, listed active to 2032) needs a claims review before any luma/chroma kernel work.

Keep four cases separate in any product language: native mono; CFA removed; direct mono
from intact Bayer; mono mixed from developed colour.

## 10. Architecture and API (ARCH01 to 06)

| Topic | Assessment |
|---|---|
| ARCH01 separation | Good. No change. |
| ARCH02 precision | 16-bit linear between stages is adequate at the ISOs tested. An `f32` mono develop has no evidence behind it yet. |
| ARCH03 reproducibility | Excellent. Darktable's admission that old edits can shift shows the value. Bump the version when pixels change; keep the old kernel selectable if Onyx has saved edits that depend on it. |
| ARCH04 memory and speed | Good; see §11. |
| ARCH05 stages and intermediates | Good. Callers can stop at the plane. Missing: exposure and noise metadata on `Sensor`. |
| ARCH06 progressive and interactive | Do not add a render graph. Onyx should cache the linear result and work on the GPU. Embedded previews cover the first paint. |

Main architectural hazard: Onyx's viewport performs the warp itself and is checked against
irradiance's export (`DEC-084`). A kernel change made on one side only will break that
check, or make the preview differ from the export.

## 11. Performance and memory

[measured] irradiance develop, best of 5:

| Work | 1 thread | 8 threads | Peak memory |
|---|---|---|---|
| Q2 Monochrom develop | 325 ms | 62 ms | 372 MB |
| M11 colour develop | 1,038 ms | 165 ms | 589 MB |
| Q3 colour develop | 3,266 ms | 540 ms | 592 to 658 MB |

Unpack only, single-threaded, median of 7, same files, each including its own buffer allocation:

| File | Compression | irradiance | LibRaw 0.22.3 | Ratio |
|---|---|---|---|---|
| Q2 Monochrom | packed 14-bit | 10.3 ms | 338 ms | 33x |
| Typ 246 | lossless JPEG | 82.7 ms | 257 ms | 3.1x |
| K-3 III Monochrome | lossless JPEG | 92.9 ms | 288 ms | 3.1x |
| M10 | lossless JPEG | 114 ms | 284 ms | 2.5x |
| M11 | lossless JPEG | 286 ms | 684 ms | 2.4x |
| Q3 | lossless JPEG | 254 ms | 696 ms | 2.7x |

LibRaw is the Homebrew build and does more per file, so do not advertise these ratios. They show that
**decoding speed is not a problem worth more investment**. Apple's full render of a Q2
Monochrom took about 0.23 s typically (0.19 to 0.46), but that is GPU work of a different kind.
iPad-class memory and thermal behaviour (the rest of EXP05) was not tested.

## 12. Testing and robustness

Strong: typed refusals, panic lints, 8 fuzz targets, red-proofs that show each gate can fail, exact
cross-checks, two architectures in CI. LibRaw has about 73 CVE records, 15 of them numbered 2026, including lossless-JPEG and
uncompressed-DNG faults. That supports the memory-safe approach, though a count is not a quality score.

Weak:

1. **Self-derived oracles.** Spec, ledger and fixtures came from one reading of the patent.
2. **No image-quality tests**: no sharpness, noise or neutral-detail measurement.
3. **Reference drift.** Docs name `dnglab` 0.7.2. Version 0.9.0 changed normalisation and now applies opcodes, so it may finally work as a warp reference, and may move existing scores.
4. **Slow full run.** `just test` took 16 min 18 s with other work running, much of it seemingly debug-profile allocation tests.
5. **Camera evidence lives on one machine.**

No fuzzing was run for this review.

## 13. Experimental results and reproduction

| Experiment | Status |
|---|---|
| EXP01 decoder comparison | Done against LibRaw: 14 of 14 exact. rawler and RawSpeed not run by me. |
| EXP02 development comparison | Partial: Adobe SDK and Apple on synthetic input only. No darktable or RawTherapee (not installed). |
| EXP03 mono reconstruction | Done, with the limits in §9. |
| EXP04 camera compatibility | Held files only. |
| EXP05 Apple Silicon | One M4 Pro. No iPad, no energy measurement. |

The probe is a standalone crate in [probe/](probe/), outside the library build and package.
Raw outputs are in [probe/results/](probe/results/). No photograph was modified.

```bash
cd docs/reviews/2026-12-30-ir-review-01/probe && CARGO_TARGET_DIR=/tmp/ir-review cargo run --release --bin mono2
```

Set `IRRADIANCE_CORPUS_DIR` first. `mono2` is §9, `gaps` is timing, row exposure and
overshoot, `levels` is §7.3, `edge2` is §7.4. `warpq` is §7.1 and writes the two noise DNGs to `out/` (create it first).
`cmpwarp` then needs the Adobe stage 3 TIFFs (`dng_validate -3`) and Apple floats (`apple.swift`)
made from them. `parity` needs LibRaw TIFFs from `unprocessed_raw -T`, saved as `lr/1.dng.tiff` onward
in `list.txt` order. `lrt.cpp` is the LibRaw timer.

## 14. Licensing and integration

Engineering reading, not legal advice.

| Source | Position |
|---|---|
| LibRaw, RawSpeed, rawler | Run as external tools only. Linking into a permissive static Rust crate would impose copyleft duties on consumers. |
| darktable, RawTherapee, ART | Ideas from user documentation only. |
| spektrafilm | GPLv3 code and CC BY-SA profiles: neither is usable. Manufacturer datasheets are an independent route. |
| Adobe SDK | Private local reference. Never vendored. |
| Permissive tools worth using outside the crate | MTF Mapper (BSD), sfrmat5 port (BSD-3), SFR_calculation_code (CC0), colour-demosaicing (BSD-3) |
| Patents | Hamilton-Adams expired. Original non-local means listed as lapsed. Avoid BM3D and Google's burst method. Review US8873847B2 first if needed. |

**Past exposure to record.** `DEC-024` states that an earlier session inspected `rawler`'s own source to
confirm it applied no opcodes, and calls that "inspecting for FEATURE PRESENCE". The clean-room rule has no such
exception. The record says no algorithm was read, and I found no sign that one was, but the maintainer should decide
whether the ledger needs a note and whether the wording should stop serving as a precedent.

## 15. Discovery and unexpected findings

| Capability | What exists | Gap | Who and why | Smallest experiment | Belongs in |
|---|---|---|---|---|---|
| Sharpness and noise test bench | MTF Mapper and others | None in this repo | The project itself; prevents another §7.1 | Slanted edge through the develop path | irradiance tests |
| "What this file really contains" report | RawDigger-style tools | Not in mono photo apps | Monochrom owners; clipping, noise, usable stops | Clip map plus noise curve on ten files | Primitives here, report in Onyx |
| Reproducible edits for years | darktable tries, cannot guarantee | No surveyed product promises bit-exact output | Archivists, galleries | Re-render an old edit and compare digests | Both |
| Mono capture sharpening | darktable, RawTherapee | Rare in Apple-native mono apps [hypothesis] | Monochrom owners | Fixed-iteration deconvolution after a kernel fix | Onyx first |
| Film and print modelling | spektrafilm in darktable | Licence blocks reuse | Onyx users | One film curve from a public datasheet | Onyx |
| Headless agent control | darktable-mcp | - | Automation users | None now | Outside |

Unexpected: camera-declared active areas can contain garbage; two demosaic errors were hiding each other;
Apple accepts a Pentax Monochrome it does not list; Monochrome2DNG is by LibRaw LLC, not Sandy McGuffog.

## 16. Recommendations, decisions and research backlog

### 16.1 Prioritised comparison

| Rank | Item | Class | Image benefit | Effort | Confidence |
|---|---|---|---|---|---|
| 1 | R1 Quality test bench | IMPROVE NOW | Indirect, large | Small | High |
| 2 | R2 Sharper warp kernel | IMPROVE NOW | Visible, modest, on every Q2M frame | Medium, two repos | High on the measurement, medium on preference |
| 3 | R3 Guard corrupt rows | IMPROVE NOW | Avoids garbage in one mode | Small | High |
| 4 | R4 Exposure and noise metadata | IMPROVE NOW | Correct starting brightness | Small | High |
| 5 | R5 Demosaic correction with WB | INVESTIGATE | Red filter yes, others unclear | Medium | High on the defect, low on the net gain |
| 6 | R6 Reference refresh | INVESTIGATE | Indirect | Small | High |
| 7 | R7 Capture sharpening | INVESTIGATE | Potentially high | Medium | Medium |
| 8 | R8 Joint denoise for mono from colour | INVESTIGATE | High ISO only | Large | Low to medium |

### 16.2 Recommendations in full

**P1. Keep the current identity. PRESERVE**
- Problem: pressure to widen formats, link a bigger engine or add looks.
- Evidence: exact planes, LibRaw's CVE record, copyleft alternatives, thin permissive mono field.
- Benefit: a small engine Onyx can trust and ship.
- Complexity and maintenance: none added; it caps growth.
- Confidence: high.
- Experiment: none. Revisit if a permissive peer ships tested mono development.
- Acceptance: new scope proposals name a consumer and a held file.
- Owner: maintainer.

**R1. Add a small image-quality bench. IMPROVE NOW**
- Problem: tests confirm the project's own reading and cannot see softness or a wrong formula.
- Evidence: §7.1, §7.2, §12.
- Benefit: catches this whole class of error.
- Complexity: small, synthetic, no corpus, fits CI.
- Maintenance: low; a few thresholds that change only deliberately.
- Confidence: high.
- Experiment: neutral grating, noise kept through the warp, slanted-edge MTF.
- Acceptance: the bench fails on today's half-strength correction term and reports today's bilinear figure; one result is cross-checked with MTF Mapper.
- Owner: irradiance.

**R2. Offer a sharper warp kernel. IMPROVE NOW**
- Problem: the current warp is the softest of the three engines compared.
- Evidence: §7.1.
- Benefit: better detail and more even grain on every corrected frame.
- Complexity: medium. A fixed 4x4 kernel, plus the matching change in Onyx's Metal warp.
- Maintenance: one more pinned output. As an option with the old default it needs no develop version bump.
- Confidence: high on the numbers; medium that photographers will prefer it.
- Experiment: Catmull-Rom first, not Lanczos3, because overshoot and cost are lower. Blind side-by-side on at least ten frames, including hard edges against sky.
- Acceptance: median noise kept at least 0.80; overshoot no more than 8% of a step; develop at most 2.0x the default time at 1 and 8 threads (set in `SPEC-129` after a probe; first guessed at 1.5x); viewport check passes; preferred or equal on most frames.
- Owner: irradiance and Onyx together. A new decision record should supersede `DEC-024`'s kernel choice.

**R3. Stop `FullActiveArea` exposing garbage. IMPROVE NOW**
- Problem and evidence: §7.4.
- Benefit: no corrupt rows in the output of a public option.
- Complexity: small if documented; medium if a per-body limit is added.
- Maintenance: a per-body table is a new kind of burden, so start with documentation.
- Confidence: high for the Q2 Monochrom.
- Experiment: check every held body's edges; ask for a frame from different firmware.
- Acceptance: docs state the hazard; the recovered-photosite and optical-black claims are corrected; Onyx does not offer the mode on the Q2M below `warp_alpha` 0.35.
- Owner: irradiance docs, Onyx for the control.

**R4. Expose `BaselineExposure` and `NoiseProfile`. IMPROVE NOW**
- Problem: the writer can write `BaselineExposure` but `Sensor` does not report it.
- Evidence: non-zero on the Pentax mono, M10 and Pixels.
- Benefit: right starting brightness, and a basis for noise-aware tools.
- Complexity: small, additive. Report values; do not apply them.
- Maintenance: low.
- Confidence: high.
- Experiment: compare with exiftool on all held files.
- Acceptance: exact agreement; malformed values refused; no pixel changes.
- Owner: irradiance reports, Onyx applies.

**R5. Resolve the demosaic correction term. INVESTIGATE**
- Problem: the code differs from its cited source, and the obvious fix makes images worse.
- Evidence: §7.2 and §9.
- Benefit: clearly better red-filter conversions; honest provenance.
- Complexity: medium; changes every colour output and pinned digest.
- Maintenance: a version bump.
- Confidence: high that the discrepancy exists; low on overall benefit.
- Experiment: more scenes, full-resolution viewing, a second metric. Include a published alternative such as LMMSE.
- Acceptance: correct the ledger wording now. Ship only if both changes together win or tie on at least two thirds of scenes for every shipped mix, and neutral gratings are exact. Otherwise keep today's formula and document it as a deliberate variant.
- Owner: irradiance.

**R6. Refresh the references. INVESTIGATE**
- Problem: `dnglab` 0.7.2 is behind 0.9.0, whose rendering changed.
- Evidence: §12.
- Benefit: possibly the first external check of the full warp, plus LibRaw as a second plane check.
- Complexity: small.
- Maintenance: record exact tool versions.
- Confidence: high.
- Experiment: run 0.9.0 beside 0.7.2 on all held files.
- Acceptance: every changed score is explained before the pinned version moves.
- Owner: irradiance.

**R7. Capture sharpening for native mono. INVESTIGATE**
- Problem: mature editors offer it; irradiance and Apple's decoder on the mono files probed do not.
- Evidence: §8.
- Benefit: possibly the most visible quality gain after R2.
- Complexity: medium; halo and noise control are the hard part.
- Maintenance: moderate; tuning invites endless work.
- Confidence: medium.
- Experiment: a few fixed Richardson-Lucy iterations with a noise mask, after R2.
- Acceptance: MTF gain without visible halos or amplified shadow noise at ISO 1600.
- Owner: Onyx prototype; move it here only if it proves deterministic and generally useful.

**R8. Joint denoise for mono from colour. INVESTIGATE**
- Problem: mixes amplify noise, and simple direct estimators help only there.
- Evidence: §9; Condat 2010.
- Benefit: high-ISO colour files converted to mono.
- Complexity: large. Maintenance: high.
- Confidence: low to medium.
- Experiment: offline prototype against the §9 harness.
- Acceptance: at least 1 dB over the current path at both noise levels, no clean-data loss, patent review done.
- Owner: research, not the crate.

### 16.3 Other classifications

| Item | Class | Reason |
|---|---|---|
| Determinism, typed refusals, zero dependencies, clean-room ledger | PRESERVE | The distinctive assets |
| `f32` mono develop that keeps negatives | DEFER | No effect at tested ISOs; retest at ISO 12,500 and up |
| JPEG XL, ProRAW, vendor formats | DEFER | Wait for a named consumer need |
| More decode speed work | DEFER | Already ahead of need |
| Measured per-camera noise profiles | DEFER | Needs flats and dark frames |
| Direct mono demosaic as a headline feature | REJECT | Loses on clean data |
| LibRaw, RawSpeed or rawler as a backend | REJECT | Licence, safety and determinism costs |
| Q2M padding as optical black | REJECT | It is not optical black |
| Auto-tone, looks, film simulation, instruments, C2PA | OUTSIDE IRRADIANCE | Onyx's job |

### 16.4 Two five-day sprints

**Sprint 1: see it and fix it.**
Day 1: R1 bench, shown failing on today's code. Days 2 and 3: R2 behind an option, with overshoot and
timing. Day 4: Onyx Metal match and blind comparison. Day 5: decide; land R3's documentation corrections.

**Sprint 2: tell the truth about the file.**
Day 1: R4. Day 2: R6 comparison of dnglab 0.7.2 and 0.9.0. Days 3 and 4: R5 wider experiment and the
ledger correction. Day 5: decide R5 and frame R7.

The planned Hable curve and release can proceed first. Nothing here blocks them.

### 16.5 Decisions needed from the maintainer

1. Accept an optional sharper warp kernel, default unchanged, and when Onyx can match it.
2. Treat the demosaic variant as provisional until R5 reports.
3. Whether changes that cannot alter pixels may use a lighter process.

### 16.6 Open research

Apple RAW 9 on a Monochrom; high-ISO mono frames; flats and darks from the Q2M; warp softness on
Q2, Q3 and SL3; iPad memory and heat; Q3 43 Monochrom and M11 Monochrom files; Apple against irradiance on real
files; `WarpRectilinear2` behaviour on a real file.
