# Evidence: imaging science (IR-REVIEW-01) - gathered 2026-12-30

Labels: [paper] [verified docs] [vendor claim] [community measurement] [inference] [recall] (= from model memory, NOT opened this session).
"Opened" = text actually read. "Abstract only" = search record/abstract only. No copyleft source was opened. Patent notes come from Google Patents status fields, which Google itself calls an assumption; not legal advice.

## 1. Direct luminance from a Bayer CFA

### 1.1 The model (opened)
- [paper] Alleysson, Suesstrunk, Herault 2005, IEEE TIP 14(4):439-449, 10.1109/TIP.2004.841200, https://infoscience.epfl.ch/record/50200 . CFA image = full-resolution luminance sum(p_i C_i), p_i = the CFA's sampling proportions, + modulated chrominance. Luminance "is not subject to interpolation", can be estimated directly, in theory at three-sensor resolution, but is aliased with chrominance.
- Their constraint for a 3x3 kernel giving identical R,G,B weights at every site: 4a=2b, 2b=c, 4a+4b+c=1. [inference: solves to a=1/16, b=1/8, c=1/4, the 1-2-1 binomial; exact weights 1/4,1/2,1/4 but visibly low-pass.]
- CPSNR, 4 Kodak crops 384x256 (lighthouse/sails/statue/window): bilinear 25.44/28.43/28.36/27.96; gradient-based 31.5/34.37/32.78/31.46; frequency selection 33.75/35.72/37.53/34.79; alternating projection (2) 35.26/36.92/37.65/35.40. All RGB CPSNR, not luma.
- Same paper: swapping G with R or B raised CPSNR in all four images, so "more green = more resolution" is not supported there.
- [paper] Dubois 2005, IEEE SPL 12(12):847-850, 10.1109/LSP.2005.859503 (opened). Baseband luma; C1 modulated at (0.5,0.5) c/px; C2 at (0.5,0) and (0,0.5). Strongest crosstalk is luma vs C2. Two C2 copies overlap luma differently, so choose the cleaner one locally. For an achromatic signal both chroma terms are zero. Adaptive version had lowest average MSE of the four tested on 24 Kodak images.
- [paper] Leung, Jeon, Dubois, LSLCD, IEEE TIP (accepted 2010, published 2011) https://www.site.uottawa.ca/~edubois/lslcd/article/TIP-06195-2010.R1_2col.pdf (opened). Average CPSNR on 24 Kodak: LMMSE(Zhang-Wu) 40.102, AHD 37.582, original adaptive 39.626, FDM 39.760, LSLCD 40.692/40.178/40.035 by filter set. 5x5 h1 with 9x3/3x9 h2 near-optimal. K-SVD beats LSLCD by 0.34 dB at far higher cost. Hamilton-Adams is not in the comparison.

### 1.2 The key claim: CONFIRMED, with a precise form
fL=(R+2G+B)/4, fC1=(-R+2G-B)/4, fC2=(-R+B)/4 (white-balanced or not: whatever units the mosaic is in).
R=fL-fC1-2fC2, G=fL+fC1, B=fL-fC1+2fC2. Hence, identity checked numerically here:
  wR R + wG G + wB B = (sum w) fL + (wG-wR-wB) fC1 + 2(wB-wR) fC2.   [inference from paper]
- Only w proportional to (1,2,1) is chroma-free. Everything else needs demodulated chroma.
- Correction to the usual phrasing: "camera space" depends on scaling. Applying WB gains to the mosaic before filtering changes which physical mixture is at baseband and makes neutrals chroma-free. Do it on WB-scaled data.
- Baseband luma is camera-dependent, NOT Rec.709 Y.
- irradiance folded rows from DEC-079 decomposed: Canon 5D3 fC1 +0.771, fC2 -0.670; D300S +0.500/-0.976; Pixels +0.39..0.52/-0.25..-0.37; red-only -1/-2.

### 1.3 Does direct reconstruction beat demosaic-then-mix?
- [inference, exact] Any LINEAR demosaic followed by weights is itself a linear direct mono filter. No difference at all.
- [inference, exact] MMSE: E[w.x | y] = w.E[x | y]. Even the optimal nonlinear MMSE estimator of the mix is the mix of the optimal estimates. No theoretical MSE advantage exists. Any gain is from Hamilton-Adams being suboptimal, from a non-MSE target, or from speed/memory.
- [inference] Neutral detail: C1=C2=0, the mosaic itself (after WB) is the mono image. Practical headroom is choosing not to low-pass or mis-steer it.
- [paper] Condat 2010, ICIP, "A simple, fast and efficient approach to denoisaicking"; read the French companion https://lcondat.github.io/publis/condat_icip10_french.pdf . Denoise/estimate chroma first with narrow linear filters, subtract it re-modulated; the residual luma then carries approximately the original white sensor noise, so it can be denoised as one GREYSCALE image. Average CPSNR 24 Kodak: sigma 1: 38.49 (39.42 with re-mosaic variant) vs best other 39.40; sigma 10: 32.56 (32.73) vs 32.17; sigma 20: 29.57 (29.67) vs 28.82. BM3D was the grey denoiser. Paper says NL-means may substitute; Matlab code offered, licence not checked, not opened.
- [paper] Jeon & Dubois, LSLCD for noisy CFA, https://www.site.uottawa.ca/~edubois/lslcd_ne/article/TIP-07924-2011_R1_1col.pdf : same structure; luma by subtraction, then denoised; Poisson+Gaussian source model (skimmed only).
- [community measurement, one author, SYNTHETIC neutral zone plate and simulated mono sensor] RWMono, M. Ristuccia, Aug 2026, https://cameratools.marcoristuccia.com/rwmono/ (article read; repo is GPL-3.0, NOT opened). MTF50 c/px: AHD+BW 0.51, DHT+BW 0.45, green quincunx derotated 0.39, 2x2 bin 0.35. SNR at 18% matched scale: simulated mono 268.1; DHT+BW 157.6; flat 150.3; bin luma 150.3; quincunx 138.8; bin G 133.2. Unmodified WB mosaic is exact on neutral, but channel means spread 76.7% in saturated blue sky -> checkerboard. Author concludes demosaic-then-convert stays the better general default. Page has internal inconsistencies.
- [paper, abstract only] Chaix de Lavarene, Alleysson, Herault 2007, CVIU 107:3-13, LMMSE decomposed into luminance estimator + chrominance projector (HAL and CORE blocked automated access; numbers unknown).
- [paper, abstract only] Hirakawa & Parks 2006, TIP 15(8):2146-2157, joint demosaic/denoise; appears as a baseline in Condat table (32.95/30.06/27.62 dB, his ref [8]).
- Machine vision: Trifan & Neves, ICPRAM 2016 (abstract/search): SIFT/SURF keypoints on CFA-derived grey similar to grey. Zhou et al. arXiv 2004.02429: gradients from Bayer usable for HOG/SIFT. NO paper found that reports PSNR for arbitrary-weight mono from Bayer. That is a gap, not proof of absence.

### 1.4 Noise cost of weights [inference; flat patch, equal per-photosite noise]
Relative low-frequency noise sd = sqrt(4wR^2+2wG^2+4wB^2). (1/4,1/2,1/4)=1.00 (equal to mono photosite at same signal); red-only 2.00 (1.00 stop); DEC-079 Rec.709 rows: Canon 1.35 (0.43 stop), D300S 1.31 (0.39), Pixels 1.10-1.14 (0.14-0.19). Omits that R/B noise is already scaled by WB gain, so real cost differs. Suggests a "minimum-noise/native luma" preset is meaningful.

### 1.5 Limits and failures
Luma/chroma overlap near (0.5,0),(0,0.5),(0.5,0.5): fine coloured texture, fabric moire, saturated edges -> checkerboard/zipper in mono; unrecoverable by linear means. Heavy filter presets lean on fC2, sampled at a quarter density per channel. Clipped channels break the model. Lens CA violates correlation. Gr/Gb imbalance leaks into (0.5,0.5)... [inference]

### 1.6 Patents
- US8873847B2, CEA (Alacoque), priority 2010-09-06, listed ACTIVE, anticipated 2032-07-18. Claim 1 as summarised: apply low-frequency kernel and high-frequency kernels to the raw mosaic, reconstruct luminance from the low coefficients and chrominance from the high, combine to colour. Description uses Y=.25R+.5G+.25B and cites Dubois. A mono-only output may fall outside, and Alleysson/Dubois 2005 is prior art, but it NEEDS a claim review before any luma-chroma kernel demosaic.
- US8761504B2 Harvard (Hirakawa, Wolfe) CFA design: Expired - fee related. Claims not read.
- No patent by Alleysson/Dubois/Condat found; search tool weak, so unknown.
- US20080253652A1 (Aricent) abandoned.

## 2. Mono sensor vs Bayer, same pixel count

- [community measurement] PhotonsToPhotos PDR table, W. Claff, https://www.photonstophotos.net/Charts/PDR.htm , read live 2026-12-30. Columns: max PDR / low-light ISO / low-light EV.
  M9 8.67/806/8.01; M Monochrom 8.59/1430/8.84
  M240 10.05/2428/9.60; M246 10.20/5215/10.70
  M10-R 10.71/4083/10.35; M10M 10.94/9275/11.54; (M10 10.60/4370/10.45)
  Q2 10.82/2404/9.59; Q2M 11.42/4662/10.54
  M11 11.82/4931/10.62; M11M 11.64/8142/11.35
  Low-light gain (computed): +0.83, +1.10, +1.19, +0.95, +0.73 EV. Max-PDR change: -0.08, +0.15, +0.23, +0.60, -0.18.
- [verified docs] PDR low endpoint is SNR 20 at a CoC; Claff's published figure averages all CFA channels, R and B being worse. So it does not measure a finished luma conversion. Sensors in a pair are not proven otherwise identical.
- The popular review claim "Q2M 13 stops vs Q2 11" is not supported by the table (+0.60 max).
- Read noise in electrons: chart exists (RN_e.htm) with M/M10M/M11M/Q2M series, values not exposed as text -> UNKNOWN here. The page warns values are not comparable between models without area adjustment. Colour bodies from DxOMark-derived table: M11 0.9 e-, Q2 2.6, M10 3.8, M9 14.6; no mono rows.
- Resolution: NO controlled same-sensor MTF50 found. [vendor claim] RED ~20% resolution, 1-1.5 stops https://red.com/red-101/color-monochrome-camera-sensors . [community] Popular Photography 2013: Monochrom beat M9 "not by a whole lot" (search extract). [verified docs] Imatest says cases where mono is sharper are limited; under broadband light lateral CA correction can favour colour https://imatest.atlassian.net/wiki/spaces/KB/pages/12979798020/ . [community] Kasson: with a neutral target in the right (magenta) light and algorithm, Bayer MTF matches mono (search extract, blog.kasson.com/?p=5763).
- [inference] Neutral-target MTF hides the Bayer penalty; coloured detail and aliasing show it. Same grid Nyquist (0.5 c/px); R and B sample at 0.25 on H/V.
- Martinec, "Noise, Dynamic Range and Bit Depth in Digital SLRs", 2008/2010, homes.psd.uchicago.edu/~ejmartin/pix/20d/tests/noise/ : pattern noise is more visible than its magnitude suggests; bit depth beyond noise is not useful. No mono/Bayer data found there.

## 3. Native-mono development science

- [paper, abstract] Foi, Trimeche, Katkovnik, Egiazarian 2008, TIP 17(10):1737-1754, 10.1109/TIP.2008.2001399: Poisson-Gaussian raw model fitted from ONE image, with clipping. var = a*x + b.
- [paper, abstract] Makitalo & Foi 2013, TIP 22(1):91-103, 10.1109/TIP.2012.2202675: exact unbiased inverse of generalised Anscombe plus closed-form approximation; algebraic inverse is biased at low signal. Earlier Poisson version 10.1109/TIP.2010.2056693. Patent status not found. Software licence on tuni.fi not checked.
- DNG NoiseProfile (51041) stores S,O per plane, variance = S*x + O [secondary docs; spec PDF not opened]. Reports that reference ISO is ambiguous across vendors. Repo grep: no "NoiseProfile" in src, docs, README or decisions.
- [verified docs] EMVA 1288 R4.0 (16 June 2021), https://www.emva.org/wp-content/uploads/EMVA1288Linear_4.0Release.pdf : PTC, DSNU, PRNU. Reference Python implementation is LGPL-3.0: run as a tool, do not read.
- PRNU/FPN: multiplicative, needs a user flat; not derivable from one image. Row/column noise: docs/future-plans.md already flags that a ~32 column masked-pixel median may inject row noise. [inference] median-of-32 standard error ~1.25/sqrt(32)=0.22 sigma, per row and perfectly correlated along the row, so visible: needs measurement, smoothing or a significance test.
- Hot pixels: mono makes detection simpler (8 same-class neighbours) and more visible [inference]. Test against k*sqrt(S*x+O) rather than a fixed threshold.
- Capture sharpening: Richardson 1972 JOSA 62:55; Lucy 1974 AJ 79:745. [paper] Liu, Panezai, Wang, Stallinga 2025 Nat Commun 10.1038/s41467-025-56241-x: RL amplifies noise and is necessarily ill-convergent near the diffraction limit. -> few fixed iterations, damping, noise-aware mask. Native mono is a clean fit: no demosaic-correlated noise.
- Denoisers:
  - NLM (Buades, Coll, Morel 2005). FR2870071B1 lapsed; US8253825B2 and US8427559B2 both "Expired - Fee Related"; EP withdrawn; JP expired-fee-related (Google Patents, FR page). Follow-on variants by others may be live. IPOL code is GPL/patent-noted: do not read.
  - BayesShrink wavelet (Chang, Yu, Vetterli 2000) [recall; not searched, patent unchecked]. Cheap, deterministic, good first candidate.
  - BM3D (Dabov et al. 2007): Tampere software non-profit only, https://webpages.tuni.fi/foi/GCF-BM3D . Inventor patent not found = unknown. MediaTek US9123103B2 covers a BM3D method variant. Avoid by default.
- Deterministic note [inference]: all need careful f64/integer and exp/log/sqrt; sqrt is IEEE-exact, exp is not. Anscombe needs only sqrt.

## 4. Exposure and tone

- [paper] Reinhard, Stark, Shirley, Ferwerda 2002 (SIGGRAPH), opened: log-average luminance as scene key; scale by a/Lavg with a=0.18 normal, 0.09/0.045 to 0.36/0.72 for low/high key; Lwhite defaults to scene max; dodge-and-burn local operator, 8 scales x1.6.
- [paper, abstract] Reinhard 2002, "Parameter estimation for photographic tone reproduction", JGT 7(1):45-51, 10.1080/10867651.2002.10487554: automatic a and Lwhite. [recall, UNVERIFIED] a=0.18*4^((2log2Lavg-log2Lmin-log2Lmax)/(log2Lmax-log2Lmin)), Lwhite=1.5*2^(log2Lmax-log2Lmin-5). Verify before use; trim percentiles for outliers. Best fit to irradiance's shipped extended Reinhard. Patent status not found.
- [paper, abstract] Exposure fusion, Mertens, Kautz, Van Reeth 2007/2009: Laplacian blend of brackets; single-raw use needs synthetic exposures. Patent unknown.
- [paper, abstract] Local Laplacian, Paris, Hasinoff, Kautz 2011, 10.1145/2010324.1964963; fast version Aubry et al. 2014. First author Adobe; patent NOT found but search weak -> unknown, get a search before building.
- Guided filter, He, Sun, Tang 2010/2013: O(N), box filters, no exp, deterministic-friendly. Patent not found = unknown.
- Fast bilateral US7146059B1 (MIT): Expired - Lifetime (2025-02-08). Integrated bilateral grid US8731320B2: lapsed for fees 2022. Base bilateral grid (Chen, Paris, Durand 2007) patent unknown.
- No quantitative photo-preference evidence for any auto-tone default was gathered. For native mono, BaselineExposure + percentile-anchored key is a hypothesis.

## 5. Discovery (licences via GitHub API 2026-12-30 unless noted; push date = status)

| Project | Licence | Status | Unlocks | Smallest experiment |
|---|---|---|---|---|
| MTF Mapper (F. van den Bergh) sourceforge.net/projects/mtfmapper | BSD (SourceForge) | updated 2026-12-06 | slanted-edge MTF incl. raw Bayer planes; no MTF test in repo today | run as external tool on synthetic slanted edges: true mono vs HA+mix vs luma residual; report MTF50 + aliasing |
| t-kuha/sfrmat5 | BSD-3 | 2026-06 | readable ISO 12233-style SFR | second opinion to cross-check |
| carlasplund/SFR_calculation_code | CC0-1.0 | 2026-01 | curved-edge SFR and edge generator | generate test edges |
| colour-science/colour-demosaicing | BSD-3 | 2026-12-21 | permissive reference demosaics (incl. Menon 2007 DDFAPD) [recall for method list] | score HA vs alternatives on mono-mix PSNR, offline |
| cruxopen/openISP; 10x-Engineers/Infinite-ISP | MIT; Apache-2.0 | 2026-11 | readable permissive ISP stages | desk comparison only |
| AcademySoftwareFoundation/rawtoaces | Apache-2.0 (docs mention LibRaw dependency) | 2026-12 | spectral-sensitivity route to colour/filter weights | derive filter preset weights from measured SSF for one held body, compare DEC-103 |
| Jiang et al. 2013 camspec, zenodo 3245883 | CC BY-NC-SA 4.0 | static | 28 camera SSFs; NON-COMMERCIAL, so analysis only, never ship | same |
| arXiv 2304.11549 | code licence unknown | 2023 | estimates SSF for 1000+ cameras from DNG matrices | check licence, then compare one body |
| HDR+ dataset hdrplusdata.org | CC BY-SA 4.0 | static | 3640 raw DNG bursts; curated 153 bursts ~37 GiB | temporal-noise ground truth: average a static burst; differential decode test |
| c2pa-rs | MIT/Apache files present (API: NOASSERTION) | 2026-12-29 | Content Credentials; Leica M11-P signs DNG | check irradiance reports, and writer does not silently copy, a manifest. App-side dependency only |
| timothybrooks/hdr-plus | MIT | 2026-01 | burst merge reference | outside scope |
| JuliaHCI/PhotonTransferCurves.jl | MIT | 2022 | PTC models | fit S,O from Q2M flats; compare with file NoiseProfile |
| NS-SFR (OlivervZ11) | none stated | 2022 | SFR from natural scenes | paper only |
| CFALD (ShaunisaGit) | MIT | 2025-26 | CFA luma for astro stacks | claim of 1.5-1.8x SNR has no method/data; do not cite as evidence |

Avoid/copyleft: emva1288 Python LGPL-3.0, NegPy GPL-3.0, rawproc GPL-2.0, hdr-plus-swift GPL-3.0, rwmono GPL-3.0. fast-openISP has no licence.
Multi-frame: Wronski et al. 2019 arXiv 1905.03277 removes demosaicing via hand-motion bursts, but Google US12182967B2 is listed active to 2040-12-02. Avoid.
DCamProf, PixInsight, NIST, imatrix: not established this session.

## 6. Suggested experiment (highest value)
On known-truth linear RGB, mosaic + Poisson-Gaussian noise. Compare for w = fL, folded Rec.709, red, blue presets: (a) current HA then mix; (b) Dubois adaptive luma-chroma mix; (c) bilinear chroma + luma residual; (d) oracle. Metrics: PSNR of the MIX, MTF50 on neutral AND coloured edges, noise power spectrum. Kodak images alone are weak: already processed 8-bit data.
Adopt only if (b) or (c) beats (a) on coloured edges or noise by a pre-registered margin.
