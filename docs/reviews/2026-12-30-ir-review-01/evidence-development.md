# Evidence: RAW development engines and monochrome apps

All pages accessed 2026-12-30. Labels: [verified docs] = project/vendor documentation of its own behaviour; [vendor claim] = untested quality claim; [community report]; [inference].
"(direct)" = I read the page text. "(summary)" = read through a fetch tool's summary. "(search)" = search-result snippet/summary only, page not opened; re-check before citing.

## Clean-room statement
- No implementation source was opened, cloned or fetched for any project. GitHub contact: README pages (spektrafilm, ART) and repo/tag/release metadata via the API.
- One search result listed a mirrored RawTherapee AMaZE source file. It was NOT opened. The search tool's summary relayed its copyright header (author, GPLv3+, dates) and no algorithm content.
- The RawPedia capture-sharpening page is user documentation; no code was read.

## 1. darktable
- 5.8.0 IS released: 21 Dec 2026. 5.6.2 was 4 Oct 2026. https://www.darktable.org/news/ ; https://www.darktable.org/2026/12/darktable-5.8.0-released/ [verified docs] (direct for the passages below)
- Film simulation: new tone mapper "based on the spektrafilm project by Andrea Volpato": film exposure, development, optical printing, scanning, grain, halation, diffusion. It replaces filmic/sigmoid/AgX, not an overlay. [verified docs]
  - https://docs.darktable.org/usermanual/development/en/module-reference/processing-modules/spektrafilm/ : needs a separately downloaded, checksum-verified data pack; each edit RECORDS THE PACK it was rendered with; new packs install beside old. Manual says shadows may not reach full black and highlights may not reach pure white. A B&W film with no named paper gets a B&W paper; Kodak Double-X and Print Film 2302 named. [verified docs] (summary)
- spektrafilm project: code GPLv3; JSON profiles and LUTs CC BY-SA 4.0, LUTs also under a custom "commercial use, free share, no resale" licence; "rapid development". https://github.com/andreavolpato/spektrafilm [verified docs] (README summary; API spdx GPL-3.0, latest tag v0.3.3, last push 2026-07-14, direct). Consequence: neither code nor data is usable in an MIT/Apache crate without share-alike obligations [inference, not legal advice]. Its README says data derives mainly from published manufacturer datasheets, which are an independent route.
- Headless/MCP: `darktable-mcp`, "headless sibling to darktable-cli": lists modules and parameter schemas, renders through a given stack, returns preview or per-channel statistics, reads history/styles/metadata. Parameters addressed by name so "a stack stays valid across module versions"; renders on a throwaway duplicate. [verified docs] (direct)
- Pipeline: scene-referred default since 3.6, linear RGB, tone mapping late; selectable v5.0, v3.0 and legacy orders. Raw-domain steps (highlight reconstruction) before demosaic, before input profile. https://docs.darktable.org/usermanual/development/en/darkroom/pixelpipe/the-pixelpipe-and-module-order/ [verified docs] (summary)
- Exposure: scene mid-tones set by the exposure module, tone mapper then pivots on middle grey. 5.8: "The default exposure includes the 'BaselineExposure' of the DNG" (direct). Black-level correction is for negative values, not for deepening blacks. [verified docs]
- Tone mappers [verified docs] (summary, except AgX release text direct):
  - sigmoid: generalised log-logistic curve pivoting on middle grey; per-channel or RGB-ratio modes.
  - AgX (5.4): from Blender's transform; explicit black/white relative exposure, adjustable pivot (default 18%), separate toe/shoulder. Its distinctive part is colour primaries handling.
  - For single-channel data the per-channel vs ratio distinctions vanish; what remains is pivot, contrast, toe, shoulder, black/white exposure [inference].
- Tone equalizer: nine zones, -8 to 0 EV, driven by a guided mask; default exposure-independent guided filter (similar smoothing in shadows and highlights). [verified docs] (summary)
- Monochrome paths:
  - Native mono: flagged on import, no demosaic. Since 5.4 mono files still go through the demosaic MODULE so capture sharpening can run. Capture sharpening supports Bayer, X-Trans and monochrome. https://docs.darktable.org/usermanual/5.8/en/module-reference/processing-modules/demosaic/ [verified docs] (direct)
  - The separate monochrome guide still says demosaic is disabled for mono images, so the manual is internally inconsistent; the demosaic page is newer in content.
  - CFA removed: "passthrough (monochrome)", only for sensors whose array was physically removed. [verified docs] (direct)
  - Mono from colour: color calibration grey tab = weighted sum of linear RGB, optional normalisation, negative weights possible; older "monochrome" module works in Lab, and the manual warns of artefacts. [verified docs] (summary)
  - No documented mode that demosaics an INTACT Bayer CFA straight to luminance was found. Absence in docs is not proof of absence.
  - Cameras added: Leica Q3 Monochrom (5.4), Leica M Monochrom and Ricoh GR IV Monochrome (5.6), Leica Q3 43 Monochrom (5.8). (direct)
  - 5.8 also added "a single DNG gain map for all photosites". (direct)
- Demosaic list: PPG, AMaZE, RCD (default), LMMSE (high ISO), VNG4, dual modes, Markesteijn 1/3-pass, passthrough. [verified docs] (summary)
- Noise: profiled denoise measures variance vs luminance per camera and ISO; >300 cameras; interpolates between ISOs; wavelets default, non-local means alternative. 5.8 falls back to the DNG NoiseProfile tag when no measured profile exists (direct). The manual page does not state the statistical model or transform: not determined (clean-room rule).
- CPU/GPU: 5.8 notes claim "far less differences between OpenCL and CPU processing", i.e. not identity. The same notes list edits that "may now look slightly different" and a fix for faint seams on a 112-pixel grid in one demosaic. Tiling can be up to 10x slower and some modules cannot tile. [verified docs] (direct for notes, summary for tiling)
- Edit versioning:
  - Deprecated modules are "never fully removed from darktable (in order to retain old edits)". https://docs.darktable.org/usermanual/5.8/en/darkroom/processing-modules/deprecated/ [verified docs] (direct)
  - Each module has its own version; updates are designed to preserve old edits but this cannot be fully guaranteed (elstoc, 27 Nov 2021). https://discuss.pixls.us/t/darktable-and-backwards-compatibility-when-modules-are-updated/28053 [community report] (summary)
  - 5.8 mask conversion is one-way. It also fixed old edits whose deprecated channel-mixer mono conversion rendered entirely black. (direct)

## 2. RawTherapee
- Current: 5.13, 26 Jul 2026. https://www.rawtherapee.com/downloads/5.13/ [verified docs] (summary). LibRaw decoding since 5.11 with dcraw fallback; LibRaw to become mandatory. 5.13 adds presharpening denoise to Capture Sharpening.
- Demosaic (RawPedia, now https://rawpedia.pixls.us/demosaicing/): AMaZE (default), RCD, DCB, LMMSE, IGV, AHD, EAHD, HPHD, VNG4, Fast, pixel shift, dual modes (AMaZE/RCD/DCB + VNG4), X-Trans variants, Mono, None. [verified docs] (summary)
- Mono: a file reporting one channel with a neutral matrix skips demosaic. A CFA-removed camera still reporting Bayer needs method "Mono" AND "No profile". [verified docs] (summary)
- Capture sharpening: https://rawpedia.pixls.us/capture_sharpening/ (direct). Runs immediately after demosaic, on linear data, before white balance and working profile; aimed at Gaussian-type blur; auto radius, auto contrast threshold (noise mask), corner radius boost, iteration limit; needs a correct white level. Designed by Ingo Weyrich (page spells "Weirich") c. 2018. [verified docs]
  - Underlying published method is Richardson-Lucy deconvolution, per forum discussion https://discuss.pixls.us/t/quick-question-on-rt-richardson-lucy-implementation/13614 [community report] (search). No published paper for the auto-radius estimator found: not determined (clean-room rule).
- B&W tool: desaturation (Rec.601-style weights 0.299/0.587/0.114), hue-based luminance equaliser, channel mixer with film-type presets, colour filters, per-channel gamma, before/after curves. https://rawpedia.pixls.us/black-and-white/ [verified docs] (summary)
- Dark frame: matches on make, model, ISO, shutter, then nearest date; averages identical frames; extracts hot pixels. https://rawpedia.pixls.us/dark-frame/ (direct). Flat field: linear raw data at pipeline start, blurred flat. https://rawpedia.pixls.us/flat-field/ (direct) [verified docs]
- Papers vs code only:
  - LMMSE: Zhang & Wu, IEEE TIP 14(12) 2005, plus IPOL 2011 reproducible article (Getreuer) https://www.ipol.im/pub/art/2011/g_zwld/ (search). IPOL article text is usable; its accompanying code licence was not checked.
  - AMaZE: Emil Martinec; no paper found in one targeted search; known via GPLv3+ code (search).
  - RCD: no paper found; its GitHub was not opened. Licence unknown here.
  - IGV, DCB, Markesteijn: publication status not established.

## 3. ART
- Host: https://github.com/artraweditor/ART (moved from Bitbucket agriggio/ART). Active: 1.26.12 on 12 Dec 2026, last push 29 Dec 2026 (API, direct). The API gives licence "NOASSERTION"; treat as copyleft because it derives from RawTherapee [inference].
- https://discuss.pixls.us/t/my-take-on-rawtherapee/13885 (4 Sep 2019) (summary) [verified docs, developer statement]: forked because staying compatible with the main branch blocked experiments. Removed all "Advanced" tools and batch editing; significantly reworked pipeline; new profile extension .arp; added parametric local masks, log encoding, tone equaliser, grain, auto perspective. LibRaw and OpenColorIO support (search).
- Lesson [inference]: one maintainer has kept a full raw editor alive for 7+ years by cutting tools and compatibility promises, reusing decoders, and not competing on option count.

## 4. AccuRaw Monochrome and Sandy McGuffog
- App Store https://apps.apple.com/us/app/accuraw-monochrome/id862370057 (summary): v3.3.2, listed "Jun 5" (year not shown; follows 3.3.1 of 10/06/2025, so 2026 by inference). $129.99. Too few ratings for a score.
- Claim check:
  | Claim | Status |
  |---|---|
  | Mono-specific demosaic for ordinary CFA cameras | Confirmed as documented; quality is [vendor claim] |
  | Linear floating point | [vendor claim]; developer shows a +3 EV round trip in EXR, 2017 |
  | Leica DNG | Listed; developer states Typ 246 DNG worked "out of the box" (2015) |
  | Converted sensors | Confirmed: separate settings for CFA removed and for IR/UV |
  | EXR | Confirmed (16/32-bit float per vendor page) |
  | Batch | Confirmed (presets and batch) |
  | Noise reduction / lens correction | Explicitly none |
- Product site https://www.mcguffogco.com/accurawmonochromemac (summary): goes directly to mono rather than demosaic-then-desaturate; user control from maximum resolution to maximum artefact suppression; says it keeps overlapping channel sensitivity [vendor claim]. The comparison shown is a CFA-REMOVED D800 vs Lightroom 5.3, so it does NOT evidence a gain on intact Bayer files.
- Support articles returned 404 to my fetches; snippets (search) say its main focus is unmodified cameras and that the IR/UV setting costs some resolution.
- Developer writing (https://chromasoft.blogspot.com, 143 posts, latest 2020-12-23) (direct):
  - 2013-12-03 "AccuRaw Monochrome and true monochrome processing": primary target is unmodified cameras; the demo is a D800M (CFA removed). On it, conventional demosaic leaves artefacts and loses micro-contrast; at reduced size there is no discernible difference. No algorithm description and no numeric gain.
  - 2012-05-17 and 2015-05-03: M Monochrom and Typ 246 DNGs are PhotometricInterpretation LinearRaw, 1 sample. M Monochrom: black 43, white 16383, BaselineExposure -0.50. Typ 246: 12-bit packed, white 3750, no opcodes.
  - Same posts: ACR/Lightroom apply a default tone curve to CFA raws but NOT to LinearRaw, which he links to complaints that Monochrom files look flat. (Behaviour as of 2012-2015.)
  - 2012-05-28: tone-curve-compressed data shows banding more readily on mono because there is no demosaic interpolation to smooth it (his reasoning).
  - 2012-05-15/25: spectral response is fixed at capture and cannot be adjusted in post on a mono sensor.
  - No published derivation of direct luminance extraction or measured resolution gain was found.
- Monochrome2DNG is NOT his. Publisher is LibRaw, LLC (FastRawViewer). v1.7.1.73, copyright 2013-2026; converts CFA-removed files to mono DNG with mosaic-pattern suppression. https://www.fastrawviewer.com/node/536 [verified docs] (summary)
- dcpTool, CornerFix, PhotoRaw, AccuRaw EXR and pcdMagic ARE his (blog, direct).

### The four cases must stay separate
1. Native mono sensor: LinearRaw, no demosaic. Default tone and noise matter most.
2. CFA-removed: file still claims Bayer. Needs an explicit override, no colour matrix, and per-channel gain equalisation or a grid pattern appears (fastrawviewer page: in-camera R/B multipliers).
3. Mono direct from intact CFA: AccuRaw Monochrome, Iridient.
4. Mono from developed colour: channel mix / filter presets (irradiance 0.3.0's mixer is here).

### Best public measurement found for case 3 vs 4
- RWMono v1.0, 4 Aug 2026 https://cameratools.marcoristuccia.com/rwmono/ (summary) [community report, single author, SIMULATED sensor]. No-interpolation methods vs DHT demosaic then B&W:
  - MTF50 cy/px: demosaic+BW 0.45; green-lattice derotated 0.39; 2x2 bin 0.35.
  - SNR at 18% grey, matched scale: simulated mono 268.1; demosaic+BW 157.6; flat 150.3; green lattice 138.8; bin G 133.2. Author puts mono sensors 1.5-2 stops ahead.
  - Author's conclusion: demosaic then convert remains the better general default.
  - Scope: tests simple non-interpolating methods, not a luminance-optimised demosaic such as AccuRaw's or Iridient's.

## 5. Commercial and specialised
- Iridient Developer https://iridient.com/products/rawdeveloper_history.html [verified docs for features, vendor claim for quality] (direct)
  - 5.6 (5 Oct 2026): new "Legato" monochrome raw process (lower noise, fewer artefacts; also for mono-modified sensors); "None" (pass CFA through) and "NonePlus" for modified sensors.
  - 5.5 (3 Jun 2026): Ricoh GR IV Monochrome, Leica Q3 Monochrom. Automatic lateral CA correction is now DISABLED under mono demosaic because it introduced fringing.
  - 5.0 (18 Sep 2025): "HiFi" Bayer demosaic in colour AND monochrome variants, plus colour filter options for mono demosaic. 3.0 beta 3 (2014) already had 3 mono raw processes; 2.1.0 (2013) had a raw channel mixer.
  - Mono camera support back to Leica M Monochrom (2012) and Phase One Achromatic+ (2011).
- Capture One [verified docs / community, mostly (search); site returned 403, not opened]
  - 16.7.2 added Leica Q3 Monochrom with tethering. https://support.captureone.com/hc/en-us/articles/32384987653277
  - M10 Monochrom support in 20 (13.1.0) per forum. M11 Monochrom official entry not confirmed. Achromatic backs: Phase One IQ4 embeds Capture One; achromatic-specific behaviour undocumented in what I found.
  - Users: several prefer it for Monochrom tonality and its linear curve/Structure tool; Q2 Monochrom in-camera crop not applied on import. [community report]
- Adobe [site returned 403, search only]
  - Raw Details: mono raw files (Leica M Monochrom) UNSUPPORTED. Denoise: help page lists them as SUPPORTED. https://helpx.adobe.com/lightroom-classic/help/enhance-details.html
  - May 2023 staff reply: only mosaiced raws. https://community.adobe.com/questions-680/denoise-unsupported-for-leica-m11-monochrom-927301 (summary). Users date mono Denoise to the Oct 2024 update; users reported a regression in Classic 14.3.1 (May 2025). [community report]
  - Adaptive profile: help text says the default version does not support Monochrome raw files, the Monochrome version does. https://helpx.adobe.com/ca/camera-raw/desktop/edit-and-enhance-images/tone-and-color/adjust-color-rendering-camera-camera.html
  - Mechanism: a 128x96 grid (12,288) of tone curves stored as a DNG ProfileGainTableMap. https://blog.adobe.com/en/publish/2024/10/14/the-adobe-adaptive-profile [verified docs] (summary)
- DxO PhotoLab/PureRAW: no evidence of Leica Monochrom support. Users in 2025-26 (PhotoLab 8-10) report mono bodies unsupported while colour siblings are. No first-hand DxO staff statement found; "never"/"not on roadmap" quotes are second-hand. The "colour-array dependent" explanation is user speculation. https://forum.dxo.com/t/leica-monochrom-support/51120 (summary), https://forum.dxo.com/t/any-eta-for-pentax-k3-monochrome-or-leica-q2m-monochrom-support/52210 (summary), pentaxforums PhotoLab 10 thread (search; 403) [community report]
- Apple RAW / Nitro
  - Nitro is built on Apple's RAW engine plus extra formats. https://www.gentlemencoders.com/nitro-for-macos/ [verified docs] (summary)
  - Apple's OS 27 list (published 4 Dec 2026) includes six Leica Monochroms: M Monochrom, Typ 246, M10, M11, Q2, Q3. No Pentax/Ricoh Monochrome or Phase One Achromatic. https://support.apple.com/127493 [verified docs] (summary)
  - RAW 9 is a single tiled Core ML model doing demosaic + denoise, opt-in through decoderVersion; colour NR, detail and moire controls do nothing in it. https://developer.apple.com/videos/play/wwdc2026/305/ [verified docs] (summary)
  - Gentlemen Coders' RAW 9 list (updated 19 Dec 2026) contains NO Leica Monochrom, while its general system list has all six; it says RAW 9 does not work with linearised DNG. https://www.gentlemencoders.com/extended-raw/raw9.html (direct) [verified docs, third party]
  - So Leica Monochroms, being LinearRaw, probably fall back to an older Apple decoder [inference]. Test directly: CIRAWFilter.supportedDecoderVersions on a Monochrom DNG. A developer thread says the API's RAW 9 model list is unreliable: https://developer.apple.com/forums/thread/856323 (search).
- Phocus: other-brand raw support claimed since 2010; nothing found on mono bodies. Silver Efex: raw/TIFF input behaviour for Monochroms not established.
- New body: Leica Q3 43 Monochrom, 3 Dec 2026, 60 MP. https://petapixel.com/2026/12/03/the-leica-q3-43-monochrom-has-a-black-and-white-60mp-sensor-and-43mm-f-2-lens/ (search). Not in Apple's 4 Dec list.

## Unknown or not verified
- l-camera-forum, Adobe help, Capture One support and pentaxforums refused fetches (403), so Leica users' outcomes are snippet-level only.
- No controlled, independent comparison of engines on the same native Monochrom DNG was found.
- Whether Iridient's or AccuRaw's direct mono demosaic beats a good colour demosaic plus mix on real files: no measurement found.
