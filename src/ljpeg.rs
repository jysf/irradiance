//! SOF-3 lossless-JPEG decoder — `SPEC-036` (entropy front-end) +
//! `SPEC-037` (single-component reconstruction) + `SPEC-046` (two-component
//! `Nf=2` column-interleave decode + de-interleave; `DEC-037`); `DEC-035`.
//!
//! A DNG `Compression 7` sensor plane is a lossless-JPEG (SOF-3, ITU-T T.81
//! Annex H) bitstream. This module decodes it in two layers:
//!
//! - **The entropy front-end (`SPEC-036`)** turns the stream, down to the
//!   Huffman-coded scan, into the ordered signed **difference** values (plus
//!   the parsed frame parameters): [`parse_headers`], [`HuffTable`],
//!   [`ScanReader`].
//! - **Reconstruction (`SPEC-037`)** turns those differences into the exact
//!   caller-owned `u16` sample plane: [`reconstruct`] and the one-call
//!   [`decode_into`]. This is the lossless predictor model of ITU-T T.81 Annex
//!   H.1 — predictors 1–7 (Table H.1), the initial prediction `2^(P−Pt−1)`, the
//!   §H.2.1 line/scan/restart boundary rules, the point transform `Pt`, and the
//!   per-restart predictor reset — all in the point-transformed domain, modular
//!   `2^16` via explicit `wrapping_*` (`DEC-018`), writing into the caller's
//!   buffer with no allocation (`DEC-016`).
//!
//! What the front-end does:
//!
//! - [`parse_headers`] walks the marker/segment structure (`SOI → {DHT | DRI |
//!   SOF3 | APPn | COM} → SOS`, ITU-T T.81 Annex B; APPn / COM are skipped by
//!   length, `DEC-039`), returning the [`Frame`]
//!   parameters, the DC [`HuffTable`], and the byte offset where entropy-coded
//!   data begins.
//! - [`HuffTable::build`] turns a DHT `BITS`/`HUFFVAL` segment into a canonical
//!   decode table (Annex C; the `MINCODE`/`MAXCODE`/`VALPTR` form of Annex F
//!   Figure F.15).
//! - [`ScanReader`] reads the entropy-coded bytes MSB-first with `0xFF`
//!   destuffing and marker detection (Annex B), `DECODE`s a Huffman symbol
//!   (Figure F.16), and `RECEIVE`+`EXTEND`s it to a signed difference
//!   (Figure F.17 / §F.2.2.1). [`ScanReader::restart`] byte-aligns and consumes
//!   an `RSTm` marker (`SPEC-037` calls it per restart interval). It buffers
//!   up to 8 whole data bytes and decodes most codes through an 11-bit
//!   lookahead table built with the [`HuffTable`] (`SPEC-070`, `DEC-065`); the
//!   Annex F bit-at-a-time `DECODE` remains the path for long codes, the scan
//!   end and every error, so values and errors are those of the plain
//!   bit-at-a-time reader.
//! - A difference of category `SSSS` 16 has two conventions (`SPEC-117`,
//!   `DEC-098`), the scan's [`Category16`]. ITU-T T.81 H.1.2.2 appends no
//!   extra bits and the difference is 32768. Adobe's encoder before DNG 1.1
//!   appended 16 extra bits anyway, and Adobe's SDK reads them for a file whose
//!   `DNGVersion` is below 1.1.0.0, so such a file's plane reads them too:
//!   `RECEIVE(16)` then `EXTEND`, a difference in `-65535..=65535`. Every other
//!   input, a bare stream or a DNG without a usable version included, follows
//!   T.81. Category 16 is never a lookahead `fast` entry under either.
//!
//! # Panic policy
//!
//! RAW is attacker-influenced binary (`no-panics-on-untrusted-input`). Every
//! marker, length, table and bit read is bounded and returns a typed
//! [`Error`] on malformed input — never a panic, no slice indexing, no
//! unchecked arithmetic. `SPEC-038` fuzzes this surface; it is designed for it
//! now. EOF reuses [`Error::Truncated`].
//!
//! # BitReader relationship
//!
//! [`ScanReader`] **mirrors** `src/plane.rs`'s private `BitReader` — MSB-first,
//! `checked_*`-only arithmetic, the `pow2` helper, [`Error::Truncated`] on EOF
//! — but is a **separate** reader, not a reuse: JPEG entropy coding adds
//! `0xFF`-byte stuffing (`0xFF 0x00` → a literal `0xFF` data byte; `0xFF` +
//! anything else = a marker) that the TIFF packed-bits reader has no concept
//! of.
//!
//! # Provenance
//!
//! ITU-T T.81 (1992): Annex B (marker/segment structure, `0xFF` stuffing),
//! Annex C (`BITS`/`HUFFVAL` → canonical Huffman codes), Annex F §F.2.2 +
//! Figures F.15/F.16/F.17 (`DECODE`/`RECEIVE`/`EXTEND`), Annex H (lossless
//! mode). Implemented **clean-room from the published standard** (`DEC-035`):
//! the permissive cross-reference crates (`oxideav-mjpeg`, `photocraft-raw`)
//! were read for structure only, never copied or linked. SOF-3 lossless Huffman
//! coding is patent-clean (`DEC-035`: the lossy-DCT and arithmetic-coding
//! patents expired and never read on it). See `docs/provenance-ledger.md`.

// As of STAGE-011 / SPEC-043, `plane::unpack_into` routes a DNG `Compression 7`
// plane through [`decode_into`], so this module finally has a real caller. The
// allow stays until SPEC-045 settles the module's public surface (DEC-036): some
// `pub(crate)` surface here is still reached only from this module's own `mod
// tests` or, under the `fuzzing` feature, the `__fuzz_ljpeg` hook in `lib.rs`, so
// `dead_code` would still fire in the default build without it. It is scoped to
// exactly this module.
#![allow(dead_code)]

use crate::Error;

// SPEC-043: `plane`'s own `mod tests` builds its tier-A Compression-7 fixtures
// with the STAGE-009 round-trip encoder, so the one `encode_lj92` helper is
// re-exported crate-wide under `cfg(test)` only. This is test-only glue — it does
// not widen the module's non-test surface (DEC-036); `decode_into` stays the
// single `pub(crate)` entry point.
#[cfg(test)]
pub(crate) use tests::encode_lj92;

// ─────────────────────────────────────────────────────────────────────────────
// Markers (ITU-T T.81 Annex B.1) — the subset this front-end recognises.
// ─────────────────────────────────────────────────────────────────────────────

/// Start of image.
const MARKER_SOI: u8 = 0xD8;
/// End of image.
const MARKER_EOI: u8 = 0xD9;
/// Start of frame, lossless (sequential), Huffman coding — the only process
/// this decoder implements.
const MARKER_SOF3: u8 = 0xC3;
/// Define Huffman table(s).
const MARKER_DHT: u8 = 0xC4;
/// Start of scan.
const MARKER_SOS: u8 = 0xDA;
/// Define restart interval.
const MARKER_DRI: u8 = 0xDD;
/// First restart marker; the eight are `0xD0..=0xD7`.
const MARKER_RST0: u8 = 0xD0;
/// First application segment; the sixteen are `0xE0..=0xEF` (`APP0..APP15`).
const MARKER_APP0: u8 = 0xE0;
/// Last application segment (`APP15`).
const MARKER_APP15: u8 = 0xEF;
/// Comment segment.
const MARKER_COM: u8 = 0xFE;

/// The only supported SOF-3 component sampling byte: `Hi = 1` (high nibble),
/// `Vi = 1` (low nibble). Anything else is [`Error::LjpegUnsupportedSampling`]
/// (`DEC-047`; subsampled components are out of scope per `DEC-037`).
const SAMPLING_H1_V1: u8 = 0x11;

/// `2^n` for `n` in `0..=16`, without the shift/`pow` operators the crate root
/// denies (`clippy::arithmetic_side_effects`). `EXTEND` and the lookahead
/// table's extra-bits mask need `n <= 15`, and the
/// Huffman over-subscription check needs `n <= 16`; the catch-all is never
/// reached and returns `0` so the function has no panicking path at all
/// (mirrors `plane::pow2`'s total-function shape).
fn pow2(n: u32) -> u32 {
    match n {
        0 => 1,
        1 => 2,
        2 => 4,
        3 => 8,
        4 => 16,
        5 => 32,
        6 => 64,
        7 => 128,
        8 => 256,
        9 => 512,
        10 => 1024,
        11 => 2048,
        12 => 4096,
        13 => 8192,
        14 => 16384,
        15 => 32768,
        16 => 65536,
        _ => 0,
    }
}

/// A SOF marker (`0xC0..=0xCF`) that is **not** SOF3 and not one of the
/// non-SOF markers that share the range (`0xC4` DHT, `0xC8` JPG, `0xCC` DAC).
/// Each such marker selects a JPEG process this decoder does not implement.
fn is_other_sof(marker: u8) -> bool {
    matches!(
        marker,
        0xC0 | 0xC1 | 0xC2 | 0xC5 | 0xC6 | 0xC7 | 0xC9 | 0xCA | 0xCB | 0xCD | 0xCE | 0xCF
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// Header-byte readers (big-endian, as JPEG segments always are).
// ─────────────────────────────────────────────────────────────────────────────

fn read_u8(data: &[u8], pos: &mut usize) -> Result<u8, Error> {
    let b = *data
        .get(*pos)
        .ok_or(Error::Truncated { at: *pos, len: 1 })?;
    *pos = pos
        .checked_add(1)
        .ok_or(Error::Truncated { at: *pos, len: 1 })?;
    Ok(b)
}

fn read_u16_be(data: &[u8], pos: &mut usize) -> Result<u16, Error> {
    let hi = read_u8(data, pos)?;
    let lo = read_u8(data, pos)?;
    Ok(u16::from_be_bytes([hi, lo]))
}

/// Read the next marker: one or more `0xFF` fill bytes followed by a non-zero
/// marker code (ITU-T T.81 B.1.1.3). Advances `pos` past the code.
fn next_marker(data: &[u8], pos: &mut usize) -> Result<u8, Error> {
    if !matches!(data.get(*pos), Some(&0xFF)) {
        // A marker was expected here but the byte is not `0xFF`.
        return Err(Error::LjpegMissingMarker { marker: 0 });
    }
    let mut p = *pos;
    while matches!(data.get(p), Some(&0xFF)) {
        p = p.checked_add(1).ok_or(Error::Truncated { at: p, len: 1 })?;
    }
    let code = *data.get(p).ok_or(Error::Truncated { at: p, len: 1 })?;
    if code == 0x00 {
        // `0xFF 0x00` is entropy byte-stuffing, not a marker — illegal between
        // header segments.
        return Err(Error::LjpegUnexpectedMarker { marker: 0 });
    }
    *pos = p.checked_add(1).ok_or(Error::Truncated { at: p, len: 1 })?;
    Ok(code)
}

// ─────────────────────────────────────────────────────────────────────────────
// Parsed frame/scan parameters
// ─────────────────────────────────────────────────────────────────────────────

/// The SOF-3 frame parameters plus the scan parameters this front-end needs.
/// `SPEC-037` reads these to reconstruct a single-component plane; `SPEC-046`
/// adds the two-component (`Nf=2`) column-interleave case (`DEC-037`).
/// `SPEC-036` only populates them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Frame {
    /// Sample precision `P` (bits per sample), `2..=16` for lossless.
    pub(crate) precision: u8,
    /// Number of lines `Y` (image height).
    pub(crate) lines: u16,
    /// Samples per line `X` (image width) — **per component**. For `Nf=2` the
    /// de-interleaved monochrome plane is `2·X` wide (`SPEC-046`).
    pub(crate) samples_per_line: u16,
    /// Point transform `Pt` (= `Al` from SOS, `0..=15`); the right shift
    /// `SPEC-037` applies during reconstruction.
    pub(crate) point_transform: u8,
    /// Predictor selector `Ss` (`1..=7`); which of the seven lossless
    /// predictors `SPEC-037` applies.
    pub(crate) predictor: u8,
    /// Restart interval `Ri` from DRI (`0` = no restart markers).
    pub(crate) restart_interval: u16,
    /// Number of frame components `Nf` (`1` or `2`). `SPEC-037` decodes the
    /// single-component case; `SPEC-046` decodes the two-component
    /// column-interleave case (both held Compression-7 files — `DEC-037`).
    /// `Nf` outside `{1,2}` is rejected at parse time.
    pub(crate) components: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// DC Huffman decode table (Annex C + Annex F Figure F.15)
// ─────────────────────────────────────────────────────────────────────────────

/// A DC Huffman decode table built from a DHT `BITS`/`HUFFVAL` segment.
///
/// `mincode`/`maxcode`/`valptr` are indexed by `code length − 1` (so index `0`
/// is length 1). `maxcode[i] == -1` marks a length with no codes. This is the
/// `MINCODE`/`MAXCODE`/`VALPTR` decoder-table form of ITU-T T.81 Annex F
/// Figure F.15, built from the canonical codes of Annex C.
#[derive(Debug, Clone)]
pub(crate) struct HuffTable {
    /// Smallest canonical code of each length (index `l-1`).
    mincode: [i32; 16],
    /// Largest canonical code of each length, or `-1` if that length is empty.
    maxcode: [i32; 16],
    /// Index into `huffval` of the first symbol of each length.
    valptr: [usize; 16],
    /// The symbol values in canonical order (the `HUFFVAL` list).
    huffval: Vec<u8>,
    /// The 11-bit lookahead for codes of up to [`LUT_BITS`] bits (`DEC-065`
    /// §2): indexed by the next [`LUT_BITS`] bits of the scan, an entry is the
    /// code length in its high byte and the symbol (`SSSS`) in its low byte,
    /// replicated over every index that starts with that code. `0` is "no
    /// code of up to [`LUT_BITS`] bits starts these bits".
    lookup: [u16; LUT_SIZE],
    /// The same lookahead with the extra bits folded in, for every code
    /// whose length plus extra bits fits in [`LUT_BITS`]: the total bits to
    /// consume in the high half and the final signed difference in the low 16
    /// bits, as [`fast_entry`] packs it. `0` is "no entry".
    fast: [u32; LUT_SIZE],
}

/// The width of the Huffman lookahead (`DEC-065` §2). The probe measured 11
/// and 12 bits within 2% of each other and 10, 13 and 14 slower; 11 keeps the
/// two tables at 12 KiB.
const LUT_BITS: u32 = 11;

/// Entries in each lookahead table, `2^LUT_BITS`.
const LUT_SIZE: usize = match 1usize.checked_shl(LUT_BITS) {
    Some(n) => n,
    None => 0,
};

/// The low [`LUT_BITS`] bits set: a lookahead index from the bit buffer.
const LUT_MASK: u64 = match 1u64.checked_shl(LUT_BITS) {
    Some(n) => n.wrapping_sub(1),
    None => 0,
};

/// The offset that maps a difference of category `1..=15` (`-32767..=32767`)
/// onto `0..=65534`, the low 16 bits of a [`HuffTable::fast`] entry. A `fast`
/// entry never holds a category-16 difference (`DEC-098`): the T.81 value
/// 32768 would fit, but the pre-1.1 DNG convention's `-65535..=65535` would
/// not, and which applies is the scan's, not the table's.
const FAST_DIFF_BIAS: i32 = 32767;

/// Pack a [`HuffTable::fast`] entry: `total` (`1..=LUT_BITS`, so never `0`)
/// in the high half, `diff + FAST_DIFF_BIAS` in the low 16 bits.
fn fast_entry(total: u32, diff: i32) -> u32 {
    let biased = u32::try_from(diff.wrapping_add(FAST_DIFF_BIAS)).unwrap_or(0);
    total.checked_shl(16).unwrap_or(0) | (biased & 0xFFFF)
}

/// The difference a [`fast_entry`] holds.
fn fast_diff(entry: u32) -> i32 {
    i32::try_from(entry & 0xFFFF)
        .unwrap_or(0)
        .wrapping_sub(FAST_DIFF_BIAS)
}

/// Build [`HuffTable::lookup`] and [`HuffTable::fast`] from the
/// `MINCODE`/`MAXCODE`/`VALPTR`/`HUFFVAL` form (`DEC-065` §2).
///
/// A code of length `l <= LUT_BITS` fills the `2^(LUT_BITS − l)` indices that
/// start with it. That entry is exactly what [`ScanReader::decode_symbol`]
/// finds for those bits: canonical codes are prefix-free, so the code is the
/// only one that starts the index, and its length is the first at which the
/// bit-at-a-time search matches. An index no short code starts stays `0`.
fn build_lookahead(
    mincode: &[i32; 16],
    maxcode: &[i32; 16],
    valptr: &[usize; 16],
    huffval: &[u8],
) -> ([u16; LUT_SIZE], [u32; LUT_SIZE]) {
    let mut lookup = [0u16; LUT_SIZE];
    for l in 1..=LUT_BITS {
        let i = usize::try_from(l.wrapping_sub(1)).unwrap_or(usize::MAX);
        let (Some(&minc), Some(&maxc), Some(&vp)) = (mincode.get(i), maxcode.get(i), valptr.get(i))
        else {
            continue;
        };
        let shift = LUT_BITS.wrapping_sub(l);
        let span = 1usize.checked_shl(shift).unwrap_or(0);
        // `l` is at most 11, so the high byte holds it.
        let high = u16::try_from(l).unwrap_or(0).checked_shl(8).unwrap_or(0);
        // `maxc < 0` marks an empty length, and the range is then empty.
        for code in minc..=maxc {
            let symbol = usize::try_from(code.wrapping_sub(minc))
                .ok()
                .and_then(|offset| vp.checked_add(offset))
                .and_then(|h| huffval.get(h));
            let start = usize::try_from(code)
                .ok()
                .and_then(|c| c.checked_shl(shift));
            // `build` checked `sum(BITS) == HUFFVAL.len()` and that every code
            // fits its length, so both are present; a missing one leaves the
            // entries empty and the slow path reports the table.
            if let (Some(&symbol), Some(start)) = (symbol, start) {
                if let Some(slots) = lookup.get_mut(start..start.saturating_add(span)) {
                    slots.fill(high | u16::from(symbol));
                }
            }
        }
    }

    let mut fast = [0u32; LUT_SIZE];
    for (idx, (slot, &entry)) in fast.iter_mut().zip(lookup.iter()).enumerate() {
        if entry == 0 {
            continue;
        }
        let len = u32::from(entry.checked_shr(8).unwrap_or(0));
        let ssss = u32::from(entry & 0xFF);
        let (extra, diff) = match ssss {
            0 => (0, 0),
            // `SSSS` 16 is never a `fast` entry: whether 16 extra bits follow
            // is the scan's [`Category16`] (`DEC-098`), so the `lookup` arm in
            // `decode_buffered` decides. This amends `DEC-065`.
            16 => continue,
            1..=15 => {
                let total = len.saturating_add(ssss);
                let index = u32::try_from(idx).unwrap_or(0);
                // The `ssss` bits right after the code, from the index.
                let v = index
                    .checked_shr(LUT_BITS.saturating_sub(total))
                    .unwrap_or(0)
                    & pow2(ssss).wrapping_sub(1);
                (ssss, extend(v, ssss))
            }
            // Above 16 is the slow path's `LjpegInvalidHuffmanTable`.
            _ => continue,
        };
        let total = len.saturating_add(extra);
        if total <= LUT_BITS {
            *slot = fast_entry(total, diff);
        }
    }
    (lookup, fast)
}

impl HuffTable {
    /// Build a decode table from a DHT segment's 16 `BITS` counts and its
    /// `HUFFVAL` symbol list (ITU-T T.81 Annex C).
    ///
    /// # Errors
    ///
    /// [`Error::LjpegInvalidHuffmanTable`] if `sum(BITS) != HUFFVAL.len()` or
    /// the lengths over-subscribe the 16-bit code space (a canonical code would
    /// need more than its length's bits).
    pub(crate) fn build(bits: &[u8; 16], huffval: Vec<u8>) -> Result<HuffTable, Error> {
        // sum(BITS) must equal the number of symbols.
        let mut total: usize = 0;
        for &count in bits.iter() {
            total = total
                .checked_add(usize::from(count))
                .ok_or(Error::LjpegInvalidHuffmanTable)?;
        }
        if total != huffval.len() {
            return Err(Error::LjpegInvalidHuffmanTable);
        }

        // Generate the canonical MINCODE/MAXCODE/VALPTR tables. `code` is the
        // running canonical code; it is shifted left by one at each length
        // boundary (Annex C). All arithmetic is bounded — `code < 2^16` for a
        // well-formed table and the over-subscription guard below rejects
        // anything larger — but every step is still `checked_*`.
        let mut mincode = [0i32; 16];
        let mut maxcode = [-1i32; 16];
        let mut valptr = [0usize; 16];
        let mut code: i32 = 0;
        let mut k: usize = 0;
        for (i, &count) in bits.iter().enumerate() {
            if count > 0 {
                let count_i = i32::from(count);
                if let Some(slot) = valptr.get_mut(i) {
                    *slot = k;
                }
                if let Some(slot) = mincode.get_mut(i) {
                    *slot = code;
                }
                let next = code
                    .checked_add(count_i)
                    .ok_or(Error::LjpegInvalidHuffmanTable)?;
                let maxc = next.checked_sub(1).ok_or(Error::LjpegInvalidHuffmanTable)?;
                if let Some(slot) = maxcode.get_mut(i) {
                    *slot = maxc;
                }
                // Over-subscription: codes of length `l = i + 1` must fit in
                // `l` bits, i.e. the next free code is `<= 2^l`.
                let l = i.checked_add(1).unwrap_or(16);
                let limit = i32::try_from(pow2(u32::try_from(l).unwrap_or(16))).unwrap_or(i32::MAX);
                if next > limit {
                    return Err(Error::LjpegInvalidHuffmanTable);
                }
                code = next;
                k = k
                    .checked_add(usize::from(count))
                    .ok_or(Error::LjpegInvalidHuffmanTable)?;
            }
            // Shift left for the next code length.
            code = code.checked_mul(2).ok_or(Error::LjpegInvalidHuffmanTable)?;
        }

        let (lookup, fast) = build_lookahead(&mincode, &maxcode, &valptr, &huffval);
        Ok(HuffTable {
            mincode,
            maxcode,
            valptr,
            huffval,
            lookup,
            fast,
        })
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// parse_headers — walk the marker/segment structure (Annex B)
// ─────────────────────────────────────────────────────────────────────────────

/// Parse a one- or two-component SOF-3 header: walk `SOI → {DHT | DRI | SOF3} →
/// SOS` and return the [`Frame`], one DC [`HuffTable`] **per component** (in
/// component order — each component selects its own table by `Td`), and the
/// byte offset into `data` where the entropy-coded scan begins. The returned
/// `Vec` has `frame.components` entries (`SPEC-046`); for `Nf=1` that is one.
///
/// # Errors
///
/// A typed [`Error`] on every malformed input, never a panic:
/// [`Error::LjpegMissingMarker`] (no SOI, a scan with no frame/table, EOI
/// before a scan, or a segment length that does not fit),
/// [`Error::LjpegUnsupportedProcess`] (a SOF that is not SOF3),
/// [`Error::LjpegUnsupportedComponentCount`] (`Nf` outside `{1,2}`, or the
/// scan's `Ns` not equal to the frame's `Nf`),
/// [`Error::LjpegUnsupportedPrecision`] (`P` outside `2..=16`),
/// [`Error::LjpegUnsupportedSampling`] (a component `Hi/Vi` other than `0x11`),
/// [`Error::LjpegUnsupportedPredictor`] (`Ss` outside `1..=7`),
/// [`Error::LjpegInvalidPointTransform`] (`Pt >= P`),
/// [`Error::LjpegRestartIntervalNotWholeRows`] (a nonzero `Ri` that is not a
/// whole multiple of `samples_per_line`, the MCUs per row; `DEC-096`),
/// [`Error::LjpegInvalidHuffmanTable`] (a malformed DHT, including a table
/// class `Tc != 0` or a destination `Th > 3`),
/// [`Error::LjpegUnexpectedMarker`] (a marker where none belongs), and
/// [`Error::Truncated`] (EOF inside a segment).
pub(crate) fn parse_headers(data: &[u8]) -> Result<(Frame, Vec<HuffTable>, usize), Error> {
    // SOI must open the stream.
    if !matches!(data.first(), Some(&0xFF)) || !matches!(data.get(1), Some(&MARKER_SOI)) {
        return Err(Error::LjpegMissingMarker { marker: MARKER_SOI });
    }
    let mut pos: usize = 2;

    let mut precision: Option<u8> = None;
    let mut components: u8 = 1;
    // The frame's component identifiers `Ci`, in frame order (`PATCH-010`).
    let mut frame_ids: [u8; 2] = [0; 2];
    let mut lines: u16 = 0;
    let mut samples_per_line: u16 = 0;
    let mut restart_interval: u16 = 0;
    // DC tables keyed by their destination identifier `Th`.
    let mut dc_tables: Vec<(u8, HuffTable)> = Vec::new();

    loop {
        let marker = next_marker(data, &mut pos)?;
        match marker {
            MARKER_SOF3 => {
                let (p, y, x, nf, ids) = parse_frame_header(data, &mut pos)?;
                precision = Some(p);
                frame_ids = ids;
                lines = y;
                samples_per_line = x;
                components = nf;
            }
            MARKER_DHT => parse_dht(data, &mut pos, &mut dc_tables)?,
            MARKER_DRI => restart_interval = parse_dri(data, &mut pos)?,
            MARKER_SOS => {
                let (predictor, point_transform, scan) = parse_scan_header(data, &mut pos)?;
                let precision = precision.ok_or(Error::LjpegMissingMarker {
                    marker: MARKER_SOF3,
                })?;
                // T.81 H.1.2.1: a lossless scan's point transform must stay
                // below the sample precision (`SPEC-045`). Checked here, where
                // both the frame's `P` and the scan's `Pt` are known.
                if point_transform >= precision {
                    return Err(Error::LjpegInvalidPointTransform {
                        point_transform,
                        precision,
                    });
                }
                // T.81 H.1.1 (applied to decoders by H.2.1; Table B.7 gives
                // `n × MCUR`): a lossless restart interval is a whole multiple
                // of the MCUs in one MCU-row. With `H = V = 1` enforced, that
                // is `samples_per_line` for one and two components. An
                // interval that starts mid-row has no defined prediction, so it
                // is refused here, before any sample is written (`SPEC-115`,
                // `DEC-096`). `checked_rem` keeps a zero width from panicking.
                if restart_interval != 0
                    && restart_interval.checked_rem(samples_per_line) != Some(0)
                {
                    return Err(Error::LjpegRestartIntervalNotWholeRows {
                        restart_interval,
                        mcus_per_row: samples_per_line,
                    });
                }
                // The scan's component count `Ns` must equal the frame's `Nf`.
                if scan.len() != usize::from(components) {
                    return Err(Error::LjpegUnsupportedComponentCount {
                        nf: u8::try_from(scan.len()).unwrap_or(u8::MAX),
                    });
                }
                // T.81 B.2.3: each selector `Csj` names a frame component
                // `Ci`, and none repeats. With `Ns == Nf` that makes the scan
                // a permutation of the frame's components. The interleave
                // writes the scan's first component to the even columns, so a
                // permutation other than the frame's own order is refused
                // rather than silently swapped (`PATCH-010`).
                let declared = frame_ids.get(..usize::from(components)).unwrap_or(&[]);
                for (j, &(cs, _)) in scan.iter().enumerate() {
                    let repeats = scan
                        .get(..j)
                        .is_some_and(|earlier| earlier.iter().any(|&(c, _)| c == cs));
                    if repeats || !declared.contains(&cs) {
                        return Err(Error::LjpegInvalidScanComponent { selector: cs });
                    }
                }
                // Every selector is a distinct declared component: a
                // permutation. Only the frame's own order is supported.
                for (&(cs, _), id) in scan.iter().zip(declared) {
                    if cs != *id {
                        return Err(Error::LjpegUnsupportedScanComponentOrder { selector: cs });
                    }
                }
                // Resolve each component's DC table by its own `Td`. A table is
                // cloned, not removed, so two components may share one
                // destination (both held Compression-7 files reference `Td=0`
                // for both components — `SPEC-046` / `DEC-037`).
                let mut component_tables: Vec<HuffTable> = Vec::with_capacity(scan.len());
                for (_, td) in scan {
                    let table = find_table(&dc_tables, td)
                        .ok_or(Error::LjpegMissingMarker { marker: MARKER_DHT })?;
                    component_tables.push(table.clone());
                }
                let frame = Frame {
                    precision,
                    lines,
                    samples_per_line,
                    point_transform,
                    predictor,
                    restart_interval,
                    components,
                };
                return Ok((frame, component_tables, pos));
            }
            // APPn / COM carry optional metadata (camera-written: the Pentax
            // K-3 III puts an APP0 between DHT and SOS). They are skipped by
            // their declared length, never parsed (`DEC-039`).
            MARKER_APP0..=MARKER_APP15 | MARKER_COM => skip_segment(data, &mut pos)?,
            MARKER_EOI => return Err(Error::LjpegMissingMarker { marker: MARKER_SOS }),
            m if is_other_sof(m) => return Err(Error::LjpegUnsupportedProcess { sof: m }),
            other => return Err(Error::LjpegUnexpectedMarker { marker: other }),
        }
    }
}

/// Return a reference to the DC table with destination `th`, if present. The
/// table is cloned by the caller rather than removed, so two components in a
/// two-component scan may both select one shared destination (`SPEC-046`).
/// Each destination holds at most one entry: [`parse_dht`] overwrites a
/// redefined `Th` in place, so the table found is always the latest one
/// (`SPEC-045`).
fn find_table(tables: &[(u8, HuffTable)], th: u8) -> Option<&HuffTable> {
    tables.iter().find(|(t, _)| *t == th).map(|(_, tbl)| tbl)
}

/// Parse a SOF3 frame header (ITU-T T.81 B.2.2): `Lf P Y X Nf` then `Nf`
/// component specifications. Accepts `Nf ∈ {1, 2}` — the single-component case
/// (`SPEC-037`) and the two-component column-interleave case both held
/// Compression-7 files use (`SPEC-046` / `DEC-037`); `Nf` outside `{1,2}`
/// (Bayer/CFA 3+) is rejected with [`Error::LjpegUnsupportedComponentCount`],
/// and a component whose sampling byte is not `H=V=1` with
/// [`Error::LjpegUnsupportedSampling`] (`DEC-047`).
/// Returns `(precision, lines, samples_per_line, nf, ids)`, `ids` the
/// component identifiers `Ci` in frame order (the second is `0` for `Nf = 1`),
/// which the scan's selectors are checked against (`PATCH-010`).
fn parse_frame_header(data: &[u8], pos: &mut usize) -> Result<(u8, u16, u16, u8, [u8; 2]), Error> {
    let lf = read_u16_be(data, pos)?;
    let precision = read_u8(data, pos)?;
    let y = read_u16_be(data, pos)?;
    let x = read_u16_be(data, pos)?;
    let nf = read_u8(data, pos)?;

    if nf != 1 && nf != 2 {
        return Err(Error::LjpegUnsupportedComponentCount { nf });
    }
    // Lf must equal `8 + 3*Nf` (header fields + Nf 3-byte component specs).
    let expected_lf = 3usize
        .checked_mul(usize::from(nf))
        .and_then(|c| c.checked_add(8))
        .ok_or(Error::LjpegMissingMarker {
            marker: MARKER_SOF3,
        })?;
    if usize::from(lf) != expected_lf {
        return Err(Error::LjpegMissingMarker {
            marker: MARKER_SOF3,
        });
    }
    if !(2..=16).contains(&precision) {
        return Err(Error::LjpegUnsupportedPrecision { precision });
    }

    // Each component's spec: Ci, Hi/Vi, Tqi. The front-end keeps `Ci` only
    // (the scan's selectors are checked against it); `Tqi` is dropped:
    // for lossless there is no quantisation, and both held two-component files
    // are `H=V=1` (the §12 probe / `DEC-037`), so the interleave is one comp0
    // then one comp1 sample per grid position — no subsampling to track.
    // Subsampled `H`/`V`≠1 is out of scope (`DEC-037`), so it is REFUSED here
    // (`DEC-047`): decoding it as `H=V=1` would return a silently garbled
    // plane. This runs for every SOF-3 stream — the single- and two-component
    // paths and the fuzz hook alike.
    let mut ids = [0u8; 2];
    for slot in ids.iter_mut().take(usize::from(nf)) {
        *slot = read_u8(data, pos)?;
        let hv = read_u8(data, pos)?;
        if hv != SAMPLING_H1_V1 {
            return Err(Error::LjpegUnsupportedSampling { factor: hv });
        }
        let _tq = read_u8(data, pos)?;
    }

    Ok((precision, y, x, nf, ids))
}

/// Parse a DHT segment (ITU-T T.81 B.2.4.2): one or more `Tc/Th | BITS[16] |
/// HUFFVAL` tables within the declared length. DC (class 0) tables are built
/// and stored by destination. Lossless (T.81 Annex H) uses only DC tables in
/// destinations `0..=3`, so a table class `Tc != 0` or a destination `Th > 3`
/// is [`Error::LjpegInvalidHuffmanTable`] (`SPEC-045`). A later table for a
/// destination already defined REPLACES the earlier one (T.81 B.2.4.2: a
/// table stays in force until redefined).
fn parse_dht(
    data: &[u8],
    pos: &mut usize,
    dc_tables: &mut Vec<(u8, HuffTable)>,
) -> Result<(), Error> {
    let lh = usize::from(read_u16_be(data, pos)?);
    // Payload is `Lh - 2` bytes, beginning at the current position.
    let payload = lh
        .checked_sub(2)
        .ok_or(Error::LjpegMissingMarker { marker: MARKER_DHT })?;
    let seg_end = pos.checked_add(payload).ok_or(Error::Truncated {
        at: *pos,
        len: payload,
    })?;
    if seg_end > data.len() {
        return Err(Error::Truncated {
            at: *pos,
            len: payload,
        });
    }

    while *pos < seg_end {
        let tc_th = read_u8(data, pos)?;
        let tc = tc_th.checked_div(16).unwrap_or(0); // high nibble: table class
        let th = tc_th.checked_rem(16).unwrap_or(0); // low nibble: destination
                                                     // Lossless uses DC (class 0) tables only, in destinations 0..=3.
        if tc != 0 || th > 3 {
            return Err(Error::LjpegInvalidHuffmanTable);
        }

        let mut bits = [0u8; 16];
        let mut total: usize = 0;
        for slot in bits.iter_mut() {
            let c = read_u8(data, pos)?;
            *slot = c;
            total = total
                .checked_add(usize::from(c))
                .ok_or(Error::LjpegInvalidHuffmanTable)?;
        }

        // The HUFFVAL list must fit within the declared segment — a sum(BITS)
        // that would read past `seg_end` is a length-inconsistent table.
        let huffval_end = pos
            .checked_add(total)
            .ok_or(Error::LjpegInvalidHuffmanTable)?;
        if huffval_end > seg_end {
            return Err(Error::LjpegInvalidHuffmanTable);
        }

        let mut huffval: Vec<u8> = Vec::with_capacity(total);
        for _ in 0..total {
            huffval.push(read_u8(data, pos)?);
        }

        let table = HuffTable::build(&bits, huffval)?;
        // A redefinition of a destination replaces the earlier table, so the
        // scan decodes with the table most recently defined for its `Td`.
        match dc_tables.iter_mut().find(|(t, _)| *t == th) {
            Some(slot) => slot.1 = table,
            None => dc_tables.push((th, table)),
        }
    }

    // The tables must consume the segment exactly.
    if *pos != seg_end {
        return Err(Error::LjpegInvalidHuffmanTable);
    }
    Ok(())
}

/// Skip a length-delimited marker segment the decoder does not interpret —
/// APPn / COM (ITU-T T.81 B.2.4.5–B.2.4.6). The 2-byte length `L` counts
/// itself, so the payload is `L - 2` bytes; `pos` advances past it. Same
/// length-read idiom as [`parse_dht`]. A length below 2, or one that runs past
/// the buffer, is [`Error::Truncated`] — never a panic (`DEC-039`).
fn skip_segment(data: &[u8], pos: &mut usize) -> Result<(), Error> {
    let at = *pos;
    let len = usize::from(read_u16_be(data, pos)?);
    let payload = len.checked_sub(2).ok_or(Error::Truncated { at, len })?;
    let seg_end = pos.checked_add(payload).ok_or(Error::Truncated {
        at: *pos,
        len: payload,
    })?;
    if seg_end > data.len() {
        return Err(Error::Truncated {
            at: *pos,
            len: payload,
        });
    }
    *pos = seg_end;
    Ok(())
}

/// Parse a DRI segment (ITU-T T.81 B.2.4.4): `Lr` (= 4) then the restart
/// interval `Ri`.
fn parse_dri(data: &[u8], pos: &mut usize) -> Result<u16, Error> {
    let lr = read_u16_be(data, pos)?;
    if lr != 4 {
        return Err(Error::LjpegMissingMarker { marker: MARKER_DRI });
    }
    read_u16_be(data, pos)
}

/// Parse a SOS scan header (ITU-T T.81 B.2.3): `Ls Ns {Csj Tdj/Taj} Ss Se
/// Ah/Al`. For lossless, `Ss` is the predictor selector and `Al` is the point
/// transform. Accepts `Ns ∈ {1, 2}` (the caller requires `Ns == Nf`); reads
/// each component's own DC table destination `Td`. `Ss`/`Al` stay scan-level
/// (one predictor and one point transform shared by the interleaved
/// components, as both held files use — `SPEC-046`). Returns `(predictor,
/// point_transform, (Cs, Td) per component)`, in scan order.
/// One scan component: its selector `Csj` and DC table destination `Tdj`.
type ScanComponent = (u8, u8);

/// The scan's components are in scan order.
fn parse_scan_header(data: &[u8], pos: &mut usize) -> Result<(u8, u8, Vec<ScanComponent>), Error> {
    let ls = read_u16_be(data, pos)?;
    let ns = read_u8(data, pos)?;
    if ns != 1 && ns != 2 {
        return Err(Error::LjpegUnsupportedComponentCount { nf: ns });
    }
    // Ls must equal `6 + 2*Ns`.
    let expected_ls = 2usize
        .checked_mul(usize::from(ns))
        .and_then(|c| c.checked_add(6))
        .ok_or(Error::LjpegMissingMarker { marker: MARKER_SOS })?;
    if usize::from(ls) != expected_ls {
        return Err(Error::LjpegMissingMarker { marker: MARKER_SOS });
    }

    // One selector per component: Csj then Tdj/Taj. Each component chooses its
    // own DC table (high nibble of the Td/Ta byte); collect them in component
    // order so `parse_headers` resolves one table per component rather than
    // hard-coding a single shared table.
    let mut tds: Vec<ScanComponent> = Vec::with_capacity(usize::from(ns));
    for _ in 0..ns {
        let cs = read_u8(data, pos)?; // scan component selector
        let td_ta = read_u8(data, pos)?;
        let td = td_ta.checked_div(16).unwrap_or(0); // DC table destination (high nibble)
        tds.push((cs, td));
    }
    let ss = read_u8(data, pos)?; // predictor
    let _se = read_u8(data, pos)?; // 0 in lossless
    let ah_al = read_u8(data, pos)?;
    let al = ah_al.checked_rem(16).unwrap_or(0); // point transform (low nibble)

    if !(1..=7).contains(&ss) {
        return Err(Error::LjpegUnsupportedPredictor { predictor: ss });
    }

    Ok((ss, al, tds))
}

// ─────────────────────────────────────────────────────────────────────────────
// ScanReader — the 0xFF-destuffing, MSB-first entropy reader
// ─────────────────────────────────────────────────────────────────────────────

/// How a scan codes a difference of category `SSSS` 16 (`SPEC-117`, `DEC-098`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Category16 {
    /// ITU-T T.81 H.1.2.2: no extra bits follow the code, and the difference
    /// is 32768. Every input but a DNG before 1.1.
    T81,
    /// A DNG whose `DNGVersion` is below 1.1.0.0: Adobe's encoder wrote 16
    /// extra bits after the code, and they are read with `RECEIVE(16)` and
    /// `EXTEND`, as Adobe's DNG SDK reads them.
    Dng10,
}

impl Category16 {
    /// The convention of a plane whose IFD0 `DNGVersion` is `version`
    /// (`Sensor::dng_version`). Below 1.1.0.0 is [`Category16::Dng10`]: the
    /// four bytes compare as arrays do, so 1.0.255.255 and 0.9.0.0 are below
    /// and 1.1.0.0 is not. `None` (no tag, or a malformed one) is
    /// [`Category16::T81`], the standard (`DEC-098` §2).
    pub(crate) fn for_dng_version(version: Option<[u8; 4]>) -> Category16 {
        match version {
            Some(v) if v < [1, 1, 0, 0] => Category16::Dng10,
            _ => Category16::T81,
        }
    }
}

/// Reads the entropy-coded scan: MSB-first bits with `0xFF` destuffing and
/// marker detection, Huffman `DECODE`, and `RECEIVE`+`EXTEND` to a signed
/// difference.
///
/// Mirrors `plane::BitReader` (checked arithmetic, [`Error::Truncated`] on
/// EOF) and adds JPEG byte-stuffing: `0xFF 0x00` is a literal `0xFF` data
/// byte, and any other `0xFF xx` is a marker that ends the entropy segment.
///
/// **Buffered** (`SPEC-070`, `DEC-065` §1): [`ScanReader::fill`] keeps up to 8
/// whole destuffed data bytes in a `u64` and **stops silently** at a marker,
/// a final lone `0xFF` or EOF. It never fails: an error happens only when a
/// bit is needed and none is buffered, and [`ScanReader::read_bit`] then
/// returns [`ScanReader::fetch_byte`]'s error at that `byte_pos`, which is the
/// point, position and error of a bit-at-a-time reader. Huffman codes decode
/// through the 11-bit [`HuffTable`] lookahead when every bit they need is
/// buffered, and otherwise through the bit-at-a-time path, having consumed
/// nothing.
///
/// It reads a category-16 difference by its [`Category16`] (`DEC-098`):
/// [`ScanReader::new`] gives T.81, and [`open_scan`] sets the scan's own.
pub(crate) struct ScanReader<'a> {
    /// How a difference of category `SSSS` 16 is coded in this scan.
    category16: Category16,
    data: &'a [u8],
    /// The next source byte to fetch from `data`: just past the last byte
    /// buffered. After a [`ScanReader::restart`] it is the next source byte a
    /// bit-at-a-time reader would fetch.
    byte_pos: usize,
    /// Buffered data bits; the next one is bit `nbits − 1`. Bits above
    /// `nbits` are already consumed and are masked off on every read.
    acc: u64,
    /// The count of valid bits in `acc` (`0..=64`).
    nbits: u32,
    /// One flag per buffered byte, the most recent in bit 0: set if that data
    /// byte came from a stuffed `0xFF 0x00` pair (2 source bytes), so
    /// `restart` can give back the right number of source bytes.
    stuffed: u64,
    /// The `m` of the next expected `RSTm` marker (`0..=7`, cycling).
    expected_rst: u8,
}

impl<'a> ScanReader<'a> {
    /// Create a reader over the entropy-coded bytes (the slice beginning at the
    /// offset [`parse_headers`] returns).
    pub(crate) fn new(entropy: &'a [u8]) -> ScanReader<'a> {
        ScanReader {
            category16: Category16::T81,
            data: entropy,
            byte_pos: 0,
            acc: 0,
            nbits: 0,
            stuffed: 0,
            expected_rst: 0,
        }
    }

    /// Buffer whole data bytes while 8 more bits fit (`nbits <= 56`), each
    /// MSB-first below the bits already held. A byte other than `0xFF` is one
    /// source byte; `0xFF 0x00` is a stuffed `0xFF` data byte from two. The
    /// fill **stops silently**, leaving `byte_pos` on it, at EOF, at `0xFF`
    /// followed by anything but `0x00` (a marker), and at a final lone `0xFF`:
    /// exactly where [`ScanReader::fetch_byte`] would fail. So the buffer only
    /// ever holds bytes `fetch_byte` would have returned.
    #[inline]
    fn fill(&mut self) {
        // Eight source bytes with no `0xFF` among them are eight data bytes:
        // take the whole bytes that fit at once. This stops exactly where the
        // byte loop below would, with every stuffed flag clear.
        let word = self
            .data
            .get(self.byte_pos..self.byte_pos.saturating_add(8))
            .and_then(|chunk| <[u8; 8]>::try_from(chunk).ok())
            .map(u64::from_be_bytes);
        if let Some(word) = word {
            // A zero byte of `!word` is an `0xFF` of `word` (the exact
            // "has a zero byte" test: no false positives or negatives).
            let inverted = !word;
            let has_ff =
                inverted.wrapping_sub(0x0101_0101_0101_0101) & !inverted & 0x8080_8080_8080_8080;
            if has_ff == 0 {
                let whole = 64u32.saturating_sub(self.nbits).checked_div(8).unwrap_or(0);
                let bits = whole.saturating_mul(8);
                self.acc = self.acc.checked_shl(bits).unwrap_or(0)
                    | word.checked_shr(64u32.saturating_sub(bits)).unwrap_or(0);
                self.nbits = self.nbits.saturating_add(bits);
                self.stuffed = self.stuffed.checked_shl(whole).unwrap_or(0);
                self.byte_pos = self
                    .byte_pos
                    .saturating_add(usize::try_from(whole).unwrap_or(0));
                return;
            }
        }
        while self.nbits <= 56 {
            let Some(&b) = self.data.get(self.byte_pos) else {
                break;
            };
            let stuffed = if b == 0xFF {
                if self.data.get(self.byte_pos.saturating_add(1)) == Some(&0x00) {
                    true
                } else {
                    break;
                }
            } else {
                false
            };
            let size: usize = if stuffed { 2 } else { 1 };
            let Some(next) = self.byte_pos.checked_add(size) else {
                break;
            };
            self.acc = self.acc.checked_shl(8).unwrap_or(0) | u64::from(b);
            self.nbits = self.nbits.saturating_add(8);
            self.stuffed = self.stuffed.checked_shl(1).unwrap_or(0) | u64::from(stuffed);
            self.byte_pos = next;
        }
    }

    /// Consume and return the next `n` buffered bits, MSB-first. The caller
    /// guarantees `1 <= n <= 32` and `n <= nbits`.
    #[inline]
    fn take(&mut self, n: u32) -> u32 {
        let rest = self.nbits.wrapping_sub(n);
        let mask = 1u64.checked_shl(n).unwrap_or(0).wrapping_sub(1);
        let v = self.acc.checked_shr(rest).unwrap_or(0) & mask;
        self.nbits = rest;
        u32::try_from(v).unwrap_or(0)
    }

    /// The next [`LUT_BITS`] bits as a lookahead index, zero-padded on the
    /// right when fewer are buffered. Consumes nothing.
    #[inline]
    fn peek_index(&self) -> usize {
        let bits = if self.nbits >= LUT_BITS {
            self.acc.checked_shr(self.nbits.wrapping_sub(LUT_BITS))
        } else {
            self.acc.checked_shl(LUT_BITS.wrapping_sub(self.nbits))
        };
        usize::try_from(bits.unwrap_or(0) & LUT_MASK).unwrap_or(0)
    }

    /// Fetch the next entropy **data** byte, applying `0xFF 0x00` destuffing.
    ///
    /// # Errors
    ///
    /// [`Error::LjpegUnexpectedMarker`] if a real marker (`0xFF` + non-zero) is
    /// reached where a data byte was expected; [`Error::Truncated`] at EOF.
    fn fetch_byte(&mut self) -> Result<u8, Error> {
        let b = *self.data.get(self.byte_pos).ok_or(Error::Truncated {
            at: self.byte_pos,
            len: 1,
        })?;
        if b != 0xFF {
            self.byte_pos = self.byte_pos.checked_add(1).ok_or(Error::Truncated {
                at: self.byte_pos,
                len: 1,
            })?;
            return Ok(b);
        }
        // `0xFF`: inspect the following byte.
        let next_pos = self.byte_pos.checked_add(1).ok_or(Error::Truncated {
            at: self.byte_pos,
            len: 1,
        })?;
        let next = *self.data.get(next_pos).ok_or(Error::Truncated {
            at: next_pos,
            len: 1,
        })?;
        if next == 0x00 {
            // Stuffed: `0xFF 0x00` is a literal `0xFF` data byte.
            self.byte_pos = self.byte_pos.checked_add(2).ok_or(Error::Truncated {
                at: self.byte_pos,
                len: 2,
            })?;
            Ok(0xFF)
        } else {
            // A marker where entropy data was expected. `byte_pos` is left at
            // the `0xFF` so `restart` can find the marker.
            Err(Error::LjpegUnexpectedMarker { marker: next })
        }
    }

    /// Read one bit, MSB-first.
    ///
    /// # Errors
    ///
    /// When no bit is buffered and none can be, [`ScanReader::fetch_byte`]'s
    /// error at `byte_pos`: [`Error::LjpegUnexpectedMarker`] or
    /// [`Error::Truncated`], as a bit-at-a-time reader would fail there.
    fn read_bit(&mut self) -> Result<u32, Error> {
        if self.nbits == 0 {
            self.fill();
            if self.nbits == 0 {
                // `fill` stops only where `fetch_byte` fails, so this returns
                // today's error.
                self.fetch_byte()?;
                // Unreachable: had `fetch_byte` succeeded, `fill` would have
                // buffered that byte. Kept so the path stays total.
                return Err(Error::Truncated {
                    at: self.byte_pos,
                    len: 1,
                });
            }
        }
        Ok(self.take(1))
    }

    /// `RECEIVE(count)` (ITU-T T.81 Figure F.17): read `count` bits MSB-first
    /// into an unsigned magnitude. `count` is `0..=15` in use, and 16 for a
    /// category-16 difference under [`Category16::Dng10`] (`DEC-098`); the
    /// accumulator cannot overflow, and `unwrap_or` covers that structurally-unreachable
    /// case without a dead error arm (as `plane::BitReader` does).
    fn receive(&mut self, count: u32) -> Result<u32, Error> {
        let mut value: u32 = 0;
        let mut remaining = count;
        while remaining > 0 {
            let bit = self.read_bit()?;
            value = value
                .checked_mul(2)
                .and_then(|v| v.checked_add(bit))
                .unwrap_or(value);
            remaining = remaining.saturating_sub(1);
        }
        Ok(value)
    }

    /// `DECODE` one Huffman symbol (ITU-T T.81 Figure F.16): read bits until the
    /// accumulated code lies within a code length's `[MINCODE, MAXCODE]`, then
    /// look the symbol up in `HUFFVAL`.
    ///
    /// # Errors
    ///
    /// [`Error::LjpegInvalidHuffmanTable`] if the code does not resolve within
    /// 16 bits; [`Error::LjpegUnexpectedMarker`]/[`Error::Truncated`] from the
    /// underlying bit reads.
    fn decode_symbol(&mut self, table: &HuffTable) -> Result<u8, Error> {
        // `code` accumulates at most 16 bits, so `code < 2^16` and never
        // overflows `i32`; `unwrap_or` covers the unreachable overflow.
        let mut code: i32 = i32::try_from(self.read_bit()?).unwrap_or(0);
        let mut l: usize = 1;
        loop {
            let idx = l.checked_sub(1).ok_or(Error::LjpegInvalidHuffmanTable)?;
            let maxc = *table
                .maxcode
                .get(idx)
                .ok_or(Error::LjpegInvalidHuffmanTable)?;
            if maxc >= 0 && code <= maxc {
                let minc = *table
                    .mincode
                    .get(idx)
                    .ok_or(Error::LjpegInvalidHuffmanTable)?;
                let vp = *table
                    .valptr
                    .get(idx)
                    .ok_or(Error::LjpegInvalidHuffmanTable)?;
                let offset = code
                    .checked_sub(minc)
                    .ok_or(Error::LjpegInvalidHuffmanTable)?;
                let offset =
                    usize::try_from(offset).map_err(|_| Error::LjpegInvalidHuffmanTable)?;
                let hidx = vp
                    .checked_add(offset)
                    .ok_or(Error::LjpegInvalidHuffmanTable)?;
                return table
                    .huffval
                    .get(hidx)
                    .copied()
                    .ok_or(Error::LjpegInvalidHuffmanTable);
            }
            if l >= 16 {
                // No code of any length `1..=16` matched — a corrupt table or
                // bitstream (a code that overruns 16 bits).
                return Err(Error::LjpegInvalidHuffmanTable);
            }
            let bit = i32::try_from(self.read_bit()?).unwrap_or(0);
            code = code
                .checked_mul(2)
                .and_then(|c| c.checked_add(bit))
                .unwrap_or(code);
            l = l.checked_add(1).ok_or(Error::LjpegInvalidHuffmanTable)?;
        }
    }

    /// Given a magnitude category `ssss` (`0..=16`), read and sign-extend the
    /// difference (ITU-T T.81 Annex H.1.2.1): `0 → 0`; `16 → 32768` (no bits
    /// read) under [`Category16::T81`]; otherwise `RECEIVE(ssss)` then
    /// `EXTEND`. Under [`Category16::Dng10`] a category 16 is that too:
    /// `RECEIVE(16)` then `EXTEND(V, 16)`, a difference in `-65535..=65535`
    /// (`DEC-098`).
    ///
    /// # Errors
    ///
    /// [`Error::LjpegInvalidHuffmanTable`] if `ssss > 16`; bit-read errors
    /// otherwise.
    fn receive_and_extend(&mut self, ssss: u32) -> Result<i32, Error> {
        match ssss {
            0 => Ok(0),
            16 => match self.category16 {
                Category16::T81 => Ok(32768),
                Category16::Dng10 => {
                    let v = self.receive(16)?;
                    Ok(extend(v, 16))
                }
            },
            1..=15 => {
                let v = self.receive(ssss)?;
                Ok(extend(v, ssss))
            }
            _ => Err(Error::LjpegInvalidHuffmanTable),
        }
    }

    /// Decode one sample's signed difference: `DECODE` the category, then
    /// `RECEIVE`+`EXTEND` it (ITU-T T.81 §F.2.2.1 / Annex H.1.2.1).
    ///
    /// This is the end of `SPEC-036`'s scope: the *difference*, not the
    /// reconstructed sample. Applying predictors, the initial prediction and
    /// the point transform to turn these into `u16` samples is `SPEC-037`.
    ///
    /// # Errors
    ///
    /// A typed [`Error`] on any malformed table, code, or truncated scan; never
    /// a panic.
    ///
    /// The difference comes from the 11-bit lookahead when every bit it needs
    /// is buffered ([`ScanReader::decode_buffered`]); otherwise from the
    /// bit-at-a-time path, which then starts from the same bit as it would
    /// have without the lookahead, so its value or error is unchanged.
    #[inline(always)]
    pub(crate) fn decode_difference(&mut self, table: &HuffTable) -> Result<i32, Error> {
        match self.decode_buffered(table) {
            Some(diff) => Ok(diff),
            None => self.decode_bit_at_a_time(table),
        }
    }

    /// The lookahead decode (`DEC-065` §2): `Some(difference)` with the code
    /// and its extra bits consumed, or `None` **having consumed nothing**.
    /// Every entry it accepts is determined by real buffered bits only: the
    /// guards keep a zero-padded peek from being trusted.
    ///
    /// 1. Top up the buffer when it holds fewer than 32 bits.
    /// 2. A `fast` entry whose total is buffered: the code and its extra bits.
    /// 3. A `lookup` entry whose code is buffered: `SSSS` 0 has no extra bits,
    ///    nor has 16 under [`Category16::T81`]; `SSSS` 1–15, and 16 under
    ///    [`Category16::Dng10`] (16 extra bits, `DEC-098`), need their extra
    ///    bits buffered too. `SSSS` 16 is never a `fast` entry, so it always
    ///    arrives here.
    /// 4. Anything else (a code longer than 11 bits, no code, `SSSS` above
    ///    16, or bits not yet buffered at the scan end) is `None`.
    #[inline(always)]
    fn decode_buffered(&mut self, table: &HuffTable) -> Option<i32> {
        if self.nbits < 32 {
            self.fill();
        }
        let idx = self.peek_index();
        let fast = table.fast.get(idx).copied()?;
        let total = fast.checked_shr(16).unwrap_or(0);
        if total != 0 && total <= self.nbits {
            self.nbits = self.nbits.wrapping_sub(total);
            return Some(fast_diff(fast));
        }
        let entry = table.lookup.get(idx).copied()?;
        let len = u32::from(entry.checked_shr(8).unwrap_or(0));
        if entry == 0 || len > self.nbits {
            return None;
        }
        let after = self.nbits.wrapping_sub(len);
        let ssss = u32::from(entry & 0xFF);
        match ssss {
            0 => {
                self.nbits = after;
                Some(0)
            }
            16 => match self.category16 {
                Category16::T81 => {
                    self.nbits = after;
                    Some(32768)
                }
                Category16::Dng10 if 16 <= after => {
                    self.nbits = after;
                    let v = self.take(16);
                    Some(extend(v, 16))
                }
                // The 16 extra bits are not all buffered (the scan end):
                // fall back having consumed nothing (`DEC-065` §2).
                Category16::Dng10 => None,
            },
            1..=15 if ssss <= after => {
                self.nbits = after;
                let v = self.take(ssss);
                Some(extend(v, ssss))
            }
            _ => None,
        }
    }

    /// The bit-at-a-time decode: `DECODE` then `RECEIVE`+`EXTEND`, unchanged
    /// from before the lookahead. Rare on real scans, so kept out of line.
    #[cold]
    #[inline(never)]
    fn decode_bit_at_a_time(&mut self, table: &HuffTable) -> Result<i32, Error> {
        let ssss = self.decode_symbol(table)?;
        self.receive_and_extend(u32::from(ssss))
    }

    /// Byte-align and consume the next expected `RSTm` marker (ITU-T T.81
    /// B.2.1 / E.1.1). `SPEC-037` calls this at each restart interval; resetting
    /// the predictor afterwards is `SPEC-037`'s, not this method's.
    ///
    /// # Errors
    ///
    /// [`Error::LjpegUnexpectedMarker`] if the marker is absent or is not the
    /// next `RSTm` in the `D0..D7` cycle; [`Error::Truncated`] at EOF.
    pub(crate) fn restart(&mut self) -> Result<(), Error> {
        // Byte-align. The buffer holds the rest of the current byte
        // (`nbits mod 8` bits), which is discarded, and `nbits / 8` whole bytes
        // a bit-at-a-time reader would not have fetched yet. Give those back:
        // move `byte_pos` over each, the most recent first, by its source size
        // (2 for a stuffed `0xFF 0x00`).
        let whole = self.nbits.checked_div(8).unwrap_or(0);
        for i in 0..whole {
            let was_stuffed = self.stuffed.checked_shr(i).unwrap_or(0) & 1 == 1;
            let size: usize = if was_stuffed { 2 } else { 1 };
            self.byte_pos = self.byte_pos.saturating_sub(size);
        }
        self.acc = 0;
        self.nbits = 0;
        self.stuffed = 0;

        let mut p = self.byte_pos;
        if !matches!(self.data.get(p), Some(&0xFF)) {
            return match self.data.get(p).copied() {
                Some(byte) => Err(Error::LjpegUnexpectedMarker { marker: byte }),
                None => Err(Error::Truncated { at: p, len: 1 }),
            };
        }
        while matches!(self.data.get(p), Some(&0xFF)) {
            p = p.checked_add(1).ok_or(Error::Truncated { at: p, len: 1 })?;
        }
        let code = *self.data.get(p).ok_or(Error::Truncated { at: p, len: 1 })?;
        let expected = MARKER_RST0
            .checked_add(self.expected_rst)
            .ok_or(Error::LjpegUnexpectedMarker { marker: code })?;
        if code != expected {
            return Err(Error::LjpegUnexpectedMarker { marker: code });
        }
        self.byte_pos = p.checked_add(1).ok_or(Error::Truncated { at: p, len: 1 })?;
        // Advance the restart counter, cycling 0..=7.
        self.expected_rst = self
            .expected_rst
            .checked_add(1)
            .unwrap_or(0)
            .checked_rem(8)
            .unwrap_or(0);
        Ok(())
    }
}

/// `EXTEND(V, T)` (ITU-T T.81 Figure F.12 / §F.2.2.1): sign-extend a `T`-bit
/// (`ssss`) magnitude `v` to a signed difference. `ssss` is `1..=15`, or 16
/// under [`Category16::Dng10`] (`DEC-098`), where the result is
/// `-65535..=65535` and still fits `i32` (`0` and the T.81 `16` are handled by
/// the caller). If `v` is below `2^(ssss-1)` the value is negative and
/// `v - 2^ssss + 1` is its signed form.
fn extend(v: u32, ssss: u32) -> i32 {
    let vt = pow2(ssss.saturating_sub(1)); // 2^(ssss-1)
    let v_signed = i32::try_from(v).unwrap_or(0);
    if v < vt {
        let two_pow = i32::try_from(pow2(ssss)).unwrap_or(0); // 2^ssss, fits i32 for ssss<=16
        v_signed.wrapping_sub(two_pow).wrapping_add(1)
    } else {
        v_signed
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Reconstruction (ITU-T T.81 Annex H.1) — SPEC-037
//
// Turns SPEC-036's per-sample signed differences into the caller's `u16` plane:
// predictors 1–7 (Table H.1), the initial prediction `2^(P−Pt−1)`, the §H.2.1
// line/scan/restart boundary rules, the point transform `Pt`, and the
// per-restart predictor reset. All prediction arithmetic is in the
// point-transformed domain, modular `2^16` via explicit `wrapping_*` (`DEC-018`
// — intent, not a silencing cast); the output is caller-owned with no
// allocation (`DEC-016`).
// ─────────────────────────────────────────────────────────────────────────────

/// Floor division by two of a signed working value — the `>> 1` of T.81 Table
/// H.1 predictors 5/6/7, which is an arithmetic (sign-preserving) shift, i.e. a
/// floor toward negative infinity. Done without the `/` or `>>` operators the
/// crate root denies (`clippy::arithmetic_side_effects`): `wrapping_div`/
/// `wrapping_rem` by the constant `2` never panic (the divisor is neither `0`
/// nor the `i32::MIN / -1` overflow case), and the correction turns truncation
/// toward zero into a true floor for negative odd inputs.
fn floor_div2(x: i32) -> i32 {
    let q = x.wrapping_div(2);
    let r = x.wrapping_rem(2);
    if r != 0 && x < 0 {
        q.wrapping_sub(1)
    } else {
        q
    }
}

/// The T.81 Table H.1 lossless predictor `Px` for selector `sel` (`1..=7`),
/// from the point-transformed neighbours `Ra` (left), `Rb` (above) and `Rc`
/// (above-left). Working values are `i32` so predictors 4/5/6 can go negative
/// and the `>> 1` of 5/6/7 floors correctly (T.81 H.1); the final modular
/// `2^16` reduction happens in [`reconstruct`]. `sel` is validated `1..=7` by
/// [`parse_headers`]; the catch-all never panics on an unexpected value, it
/// falls back to `Ra` (predictor 1).
fn predict(sel: u8, ra: i32, rb: i32, rc: i32) -> i32 {
    match sel {
        1 => ra,
        2 => rb,
        3 => rc,
        4 => ra.wrapping_add(rb).wrapping_sub(rc),
        5 => ra.wrapping_add(floor_div2(rb.wrapping_sub(rc))),
        6 => rb.wrapping_add(floor_div2(ra.wrapping_sub(rc))),
        7 => floor_div2(ra.wrapping_add(rb)),
        _ => ra,
    }
}

/// Read a already-reconstructed neighbour `back` samples before linear index
/// `idx` as an `i32`, or `0` when it would be out of range. Callers only read a
/// neighbour where the boundary rules guarantee it exists; the bounded form
/// keeps the function total (no slice indexing, no panicking subtraction) for
/// `no-panics-on-untrusted-input`.
fn neighbour(out: &[u16], idx: usize, back: usize) -> i32 {
    match idx.checked_sub(back) {
        Some(j) => out.get(j).copied().map(i32::from).unwrap_or(0),
        None => 0,
    }
}

/// Where a reconstruction writes: a clipped, strided rectangle of a larger
/// caller-owned plane (`SPEC-058`, `DEC-056`).
///
/// A frame's sample at frame-local `(row, col)` lands at plane index
/// `(y0 + row) · stride + x0 + col` — **if it is visible**: `col <
/// visible_width` and `row < visible_height`. The visible part is always a
/// left-aligned column prefix and a top-aligned row prefix of the frame, which
/// is what makes the window sound: lossless predictors 1–7 (ITU-T T.81 Table
/// H.1) read only the left, above and above-left neighbours, so every visible
/// sample's neighbours are visible too, and the entropy-coded difference
/// (T.81 Annex H.1.2) does not depend on the prediction, so a sample right of
/// the window can have its difference read and dropped without
/// reconstructing it. Rows below the window are never decoded.
///
/// The strip path is the degenerate window [`Window::dense`]: stride = frame
/// width, origin `(0, 0)`, everything visible — byte-identical to the dense
/// decode it replaced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Window {
    /// Samples per plane row (the plane width).
    pub(crate) stride: usize,
    /// Plane column of the frame's first column.
    pub(crate) x0: usize,
    /// Plane row of the frame's first row.
    pub(crate) y0: usize,
    /// Frame columns written (a prefix); the rest are read and discarded.
    pub(crate) visible_width: usize,
    /// Frame rows decoded and written (a prefix); decoding stops after them.
    pub(crate) visible_height: usize,
}

impl Window {
    /// The whole frame, written densely: the strip path's window.
    pub(crate) fn dense(width: usize, height: usize) -> Window {
        Window {
            stride: width,
            x0: 0,
            y0: 0,
            visible_width: width,
            visible_height: height,
        }
    }

    /// Plane index of frame-local `(row, 0)`. `None` only on an overflow
    /// [`check_window`] has already ruled out for every visible row.
    fn row_base(&self, row: usize) -> Option<usize> {
        self.y0
            .checked_add(row)?
            .checked_mul(self.stride)?
            .checked_add(self.x0)
    }

    /// Whether frame column `col` is inside the window. The single clip
    /// decision both reconstruction loops make; everything right of it has
    /// its difference decoded and dropped.
    fn is_visible(&self, col: usize) -> bool {
        col < self.visible_width
    }
}

/// Check `win` against a frame `frame_width × frame_height` (in plane columns:
/// `samples_per_line × components`) and an `out` of `out_len` samples, before
/// anything is written: the visible part is a prefix of the frame, lies within
/// one plane row band (`x0 + visible_width <= stride`), and its last sample is
/// inside `out`. Together these keep every visible sample — and so every
/// neighbour a visible sample reads — in bounds.
///
/// # Errors
///
/// [`Error::LjpegPlaneWrongLength`] when the window does not fit, carrying the
/// plane length the window needs (`usize::MAX` when it is not representable or
/// the window disagrees with the frame itself).
fn check_window(
    win: &Window,
    frame_width: usize,
    frame_height: usize,
    out_len: usize,
) -> Result<(), Error> {
    let misfit = |expected: usize| Error::LjpegPlaneWrongLength {
        expected,
        got: out_len,
    };
    if win.visible_width > frame_width || win.visible_height > frame_height {
        return Err(misfit(usize::MAX));
    }
    let right = win
        .x0
        .checked_add(win.visible_width)
        .ok_or(misfit(usize::MAX))?;
    if right > win.stride {
        return Err(misfit(usize::MAX));
    }
    if win.visible_width == 0 || win.visible_height == 0 {
        return Ok(());
    }
    // One past the last visible sample: `(y0 + vh − 1) · stride + x0 + vw`.
    let needed = win
        .row_base(win.visible_height.saturating_sub(1))
        .and_then(|base| base.checked_add(win.visible_width))
        .ok_or(misfit(usize::MAX))?;
    if needed > out_len {
        return Err(misfit(needed));
    }
    Ok(())
}

/// The initial prediction `2^(P − Pt − 1)`. `P` is `2..=16` and `Pt` is
/// `0..=15` (both from the parsed header); a `Pt >= P` (malformed, since valid
/// streams have `Pt < P`) makes the exponent negative — treated as `0` rather
/// than panicking.
fn initial_prediction(frame: &Frame) -> i32 {
    let exp = i32::from(frame.precision)
        .wrapping_sub(i32::from(frame.point_transform))
        .wrapping_sub(1);
    if exp < 0 {
        0
    } else {
        i32::try_from(pow2(u32::try_from(exp).unwrap_or(0))).unwrap_or(0)
    }
}

/// Point transform over the window: the stored output is `reconstructed <<
/// Pt`, applied once every visible sample is reconstructed (the predictor
/// neighbours are the pre-shift values). Done as a modular `2^16` multiply so a
/// malformed over-range value wraps rather than panics; for honest input
/// `reconstructed < 2^(P−Pt)` so `<< Pt` never overflows 16 bits. Visible
/// samples only; `Pt == 0` (every held file) is a no-op.
fn apply_point_transform(out: &mut [u16], win: &Window, pt: u8) {
    if pt == 0 {
        return;
    }
    let factor = u16::try_from(pow2(u32::from(pt))).unwrap_or(1);
    for row in 0..win.visible_height {
        let Some(base) = win.row_base(row) else {
            return;
        };
        let end = base.saturating_add(win.visible_width);
        if let Some(samples) = out.get_mut(base..end) {
            for slot in samples {
                *slot = slot.wrapping_mul(factor);
            }
        }
    }
}

/// The `out.len() == width · height` precondition of a dense decode.
fn check_dense_length(width: usize, height: usize, out_len: usize) -> Result<(), Error> {
    // `checked_mul` keeps the lint happy and covers the (unreachable on
    // 32/64-bit targets) overflow: a plane larger than `usize::MAX` cannot
    // match any real buffer.
    let expected = width
        .checked_mul(height)
        .ok_or(Error::LjpegPlaneWrongLength {
            expected: usize::MAX,
            got: out_len,
        })?;
    if out_len != expected {
        return Err(Error::LjpegPlaneWrongLength {
            expected,
            got: out_len,
        });
    }
    Ok(())
}

/// Reconstruct a single-component SOF-3 plane from `reader`'s decoded
/// difference stream into the caller-owned `out` (ITU-T T.81 Annex H.1).
///
/// `out` must hold exactly `frame.lines × frame.samples_per_line` samples
/// (else [`Error::LjpegPlaneWrongLength`]); it is then filled **row-major** by
/// decoding one difference per sample ([`ScanReader::decode_difference`]) and
/// adding the prediction. For each sample at `(r, c)`:
///
/// - the first sample of the scan **and** the first sample of each restart
///   interval use the initial prediction `2^(P−Pt−1)`;
/// - the rest of the first row of the scan or of a restart interval uses `Ra`
///   (the left neighbour; T.81 H.1.2.1, `SPEC-115`). [`parse_headers`] accepts
///   only whole-row intervals (`DEC-096`), so that row is the one whose samples
///   are the interval's first `samples_per_line`;
/// - the first column of each other line (`c == 0`) uses `Rb` (the sample
///   above);
/// - every other sample uses the selected predictor ([`predict`]).
///
/// The reconstructed value is `(Px + difference) mod 2^16` (`wrapping_*`,
/// `DEC-018`) computed in the point-transformed domain; the stored output is
/// that value `<< Pt` (applied as a final modular multiply, so the predictor
/// neighbours above are the pre-shift values). When `frame.restart_interval >
/// 0`, [`ScanReader::restart`] is called at each interval boundary and the
/// prediction resets to the scan-start rule for the next sample.
///
/// This is [`reconstruct_window`] over [`Window::dense`]. No allocation occurs
/// (`DEC-016`): the only buffer is the caller's `out`.
///
/// # Errors
///
/// [`Error::LjpegPlaneWrongLength`] if `out` is the wrong length, or any typed
/// [`Error`] surfaced by `reader` (a truncated scan, a bad code, a missing or
/// wrong restart marker). Never a panic on malformed input.
pub(crate) fn reconstruct(
    frame: &Frame,
    table: &HuffTable,
    reader: &mut ScanReader<'_>,
    out: &mut [u16],
) -> Result<(), Error> {
    let width = usize::from(frame.samples_per_line);
    let height = usize::from(frame.lines);
    check_dense_length(width, height, out.len())?;
    reconstruct_window(frame, table, reader, out, Window::dense(width, height))
}

/// [`reconstruct`] through a destination [`Window`] (`SPEC-058`, `DEC-056`):
/// the same prediction, boundary, restart and point-transform rules, with each
/// visible sample written at its window position in `out` and its neighbours
/// read at stride offsets. A sample right of the window has its difference
/// decoded and dropped; decoding returns after the window's last row.
///
/// # Errors
///
/// [`Error::LjpegPlaneWrongLength`] if the window does not fit the frame or
/// `out` ([`check_window`]), or any typed [`Error`] surfaced by `reader`.
pub(crate) fn reconstruct_window(
    frame: &Frame,
    table: &HuffTable,
    reader: &mut ScanReader<'_>,
    out: &mut [u16],
    win: Window,
) -> Result<(), Error> {
    let width = usize::from(frame.samples_per_line);
    check_window(&win, width, usize::from(frame.lines), out.len())?;
    if width == 0 || win.visible_width == 0 || win.visible_height == 0 {
        // Nothing visible: nothing to decode.
        return Ok(());
    }

    let initial = initial_prediction(frame);
    let restart_interval = usize::from(frame.restart_interval);
    let selector = frame.predictor;
    // Same-component neighbours, as distances back from a sample's plane index:
    // left, above, above-left. For the dense window `stride == width`, exactly
    // the offsets the dense decode used.
    let up = win.stride;
    let up_left = win.stride.wrapping_add(1);

    // Samples decoded in the current restart interval (resets to 0 at the scan
    // start and after each restart). `== 0` is exactly the set of samples that
    // take the initial prediction: the first sample of the scan, and the first
    // sample after each restart. `< width` is the first row of the scan or of
    // an interval, because `parse_headers` accepts only whole-row intervals
    // (`DEC-096`); with no restarts it is row 0. Discarded samples count too:
    // the interval is a property of the scan, not of the window.
    let mut count_in_interval: usize = 0;

    for r in 0..win.visible_height {
        let base = win.row_base(r).ok_or(Error::LjpegPlaneWrongLength {
            expected: usize::MAX,
            got: out.len(),
        })?;
        for c in 0..width {
            if restart_interval > 0 && count_in_interval == restart_interval {
                reader.restart()?;
                count_in_interval = 0;
            }

            let diff = reader.decode_difference(table)?;

            if win.is_visible(c) {
                // Neighbours are computed only from visible coordinates: `c`
                // and `r` are inside the prefix, so `c − 1` and `r − 1` are too.
                let idx = base.wrapping_add(c);
                let px: i32 = if count_in_interval == 0 {
                    initial
                } else if count_in_interval < width {
                    // Rest of the first row of the scan or of a restart
                    // interval: Ra (left), T.81 H.1.2.1 (`SPEC-115`).
                    neighbour(out, idx, 1)
                } else if c == 0 {
                    // First column of a later line: Rb (above).
                    neighbour(out, idx, up)
                } else {
                    let ra = neighbour(out, idx, 1);
                    let rb = neighbour(out, idx, up);
                    let rc = neighbour(out, idx, up_left);
                    predict(selector, ra, rb, rc)
                };

                // Sample = (Px + difference) mod 2^16, in the point-transformed
                // domain. `& 0xFFFF` on the two's-complement sum is the modular
                // reduction (a negative sum maps to its 0..=65535 residue).
                let sample = px.wrapping_add(diff) & 0xFFFF;
                if let Some(slot) = out.get_mut(idx) {
                    *slot = u16::try_from(sample).unwrap_or(0);
                }
            }

            count_in_interval = count_in_interval.wrapping_add(1);
        }
    }

    apply_point_transform(out, &win, frame.point_transform);
    Ok(())
}

/// The loop-invariant prediction parameters of a two-component reconstruction:
/// the plane row stride, the shared predictor selector, and the initial
/// prediction `2^(P−Pt−1)`. Grouped so [`predict_component`] stays within the
/// crate's argument-count lint.
#[derive(Clone, Copy)]
struct CompPredict {
    /// The destination plane's row stride — `2 · samples_per_line` for the
    /// dense de-interleaved plane, the plane width for a tile window.
    stride: usize,
    /// The scan's predictor selector `Ss` (shared by both components).
    selector: u8,
    /// The initial prediction `2^(P−Pt−1)`.
    initial: i32,
}

/// The lossless prediction `Px` for one component of a two-component
/// column-interleave scan (`SPEC-046`), applying the §H.2.1 boundary rules
/// **independently per component**. `slot` is the component's own linear index
/// in the destination plane; its same-component neighbours are two output
/// columns back (`Ra`), one plane row back (`Rb`), and one of each (`Rc`). This
/// is the per-component counterpart of the single-sample selection inside
/// [`reconstruct_window`]. Called only for a visible sample, whose neighbours
/// are visible too (`DEC-056`).
///
/// - the first sample of the scan (and of each restart interval, when
///   `is_interval_start`) uses the initial prediction `2^(P−Pt−1)`;
/// - the rest of the first row of the scan or of a restart interval
///   (`first_line`) uses `Ra` (same-component left; T.81 H.1.2.1, `SPEC-115`);
/// - the first column of each other line (`col == 0`) uses `Rb`
///   (same-component above);
/// - every other sample uses the selected predictor ([`predict`]).
fn predict_component(
    out: &[u16],
    cfg: CompPredict,
    slot: usize,
    is_interval_start: bool,
    first_line: bool,
    col: usize,
) -> i32 {
    if is_interval_start {
        cfg.initial
    } else if first_line {
        // Ra: same-component left neighbour, two output columns back.
        neighbour(out, slot, 2)
    } else if col == 0 {
        // Rb: same-component sample directly above, one plane row back.
        neighbour(out, slot, cfg.stride)
    } else {
        let ra = neighbour(out, slot, 2);
        let rb = neighbour(out, slot, cfg.stride);
        let rc = neighbour(out, slot, cfg.stride.wrapping_add(2));
        predict(cfg.selector, ra, rb, rc)
    }
}

/// Reconstruct a two-component (`Nf=2`) column-interleave SOF-3 plane from
/// `reader`'s interleaved difference stream into the caller-owned `out`
/// (`SPEC-046` / `DEC-037`, ITU-T T.81 Annex H.1).
///
/// The two SOF-3 components are the two column phases of one monochrome plane.
/// `out` must hold exactly `2 × frame.samples_per_line × frame.lines` samples
/// (else [`Error::LjpegPlaneWrongLength`]). It is filled MCU by MCU in scan
/// order: at each grid position `(x, y)` component 0 is decoded, then component
/// 1, and written column-interleaved —
/// `out[y·2X + 2x] = comp0`, `out[y·2X + 2x + 1] = comp1`.
///
/// Prediction state is held **per component**: predictor 1's `Ra` is the same
/// component's own left neighbour (two output columns back), and the §H.2.1
/// first-line / first-column / initial-prediction rules apply to each component
/// independently ([`predict_component`]). `tables[k]` is component `k`'s DC
/// Huffman table (both held files share one `Td=0` table, but each component
/// selects its own). The reconstructed value is `(Px + difference) mod 2^16`
/// (`wrapping_*`, `DEC-018`) in the point-transformed domain; the stored output
/// is that value `<< Pt` (both held files use `Pt=0`, a no-op). When
/// `frame.restart_interval > 0`, [`ScanReader::restart`] is called at each
/// interval boundary (counted in MCUs) and both components' prediction resets.
/// This is [`reconstruct_two_component_window`] over [`Window::dense`]. No
/// allocation occurs (`DEC-016`).
///
/// # Errors
///
/// [`Error::LjpegPlaneWrongLength`] if `out` is the wrong length, or any typed
/// [`Error`] surfaced by `reader` (a truncated scan, a bad code, a missing
/// table, a wrong restart marker). Never a panic on malformed input.
fn reconstruct_two_component(
    frame: &Frame,
    tables: &[HuffTable],
    reader: &mut ScanReader<'_>,
    out: &mut [u16],
) -> Result<(), Error> {
    // The de-interleaved plane is `2·X` wide. The length precondition keys on
    // `Nf=2`: `out.len() == 2 · X · Y`.
    let plane_width =
        usize::from(frame.samples_per_line)
            .checked_mul(2)
            .ok_or(Error::LjpegPlaneWrongLength {
                expected: usize::MAX,
                got: out.len(),
            })?;
    let height = usize::from(frame.lines);
    check_dense_length(plane_width, height, out.len())?;
    reconstruct_two_component_window(
        frame,
        tables,
        reader,
        out,
        Window::dense(plane_width, height),
    )
}

/// [`reconstruct_two_component`] through a destination [`Window`]
/// (`SPEC-058`, `DEC-056`). The window is in **plane** columns (`2·X` per
/// frame row): MCU `x` carries plane columns `2x` (component 0) and `2x + 1`
/// (component 1), and each is written only if visible. A component right of
/// the window still has its difference decoded with its own table, in MCU
/// order, and dropped — so an odd visible width keeps component 0 of the last
/// visible MCU and discards component 1. Decoding returns after the window's
/// last row.
///
/// # Errors
///
/// [`Error::LjpegPlaneWrongLength`] if the window does not fit the frame or
/// `out` ([`check_window`]), or any typed [`Error`] surfaced by `reader`.
pub(crate) fn reconstruct_two_component_window(
    frame: &Frame,
    tables: &[HuffTable],
    reader: &mut ScanReader<'_>,
    out: &mut [u16],
    win: Window,
) -> Result<(), Error> {
    let width = usize::from(frame.samples_per_line); // X, per component
    let plane_width = width.checked_mul(2).ok_or(Error::LjpegPlaneWrongLength {
        expected: usize::MAX,
        got: out.len(),
    })?;
    check_window(&win, plane_width, usize::from(frame.lines), out.len())?;
    if width == 0 || win.visible_width == 0 || win.visible_height == 0 {
        return Ok(());
    }

    // One DC table per component (resolved by `Td` in `parse_headers`). A
    // malformed `tables` shorter than two components is a typed error, never an
    // index panic.
    let table0 = tables.first().ok_or(Error::LjpegInvalidHuffmanTable)?;
    let table1 = tables.get(1).ok_or(Error::LjpegInvalidHuffmanTable)?;

    let restart_interval = usize::from(frame.restart_interval);
    let cfg = CompPredict {
        stride: win.stride,
        selector: frame.predictor,
        initial: initial_prediction(frame),
    };

    // `count_in_interval` counts MCUs in the current restart interval; `== 0`
    // marks the MCU whose two components both take the initial prediction (the
    // scan start and each sample after a restart), and `< width` (X MCUs, one
    // MCU-row) marks the first row of the scan or of an interval, since
    // `parse_headers` accepts only whole-row intervals (`DEC-096`).
    let mut count_in_interval: usize = 0;

    for y in 0..win.visible_height {
        let base = win.row_base(y).ok_or(Error::LjpegPlaneWrongLength {
            expected: usize::MAX,
            got: out.len(),
        })?;
        for x in 0..width {
            if restart_interval > 0 && count_in_interval == restart_interval {
                reader.restart()?;
                count_in_interval = 0;
            }
            let is_interval_start = count_in_interval == 0;
            let first_line = count_in_interval < width;
            // Plane columns of this MCU's two components.
            let col0 = x.wrapping_mul(2);
            let col1 = col0.wrapping_add(1);

            // Component 0, then component 1 — the natural MCU order. Each
            // difference is decoded with the component's own table, visible or
            // not; each prediction reads only the component's own neighbours.
            let diff0 = reader.decode_difference(table0)?;
            if win.is_visible(col0) {
                let idx0 = base.wrapping_add(col0);
                let px0 = predict_component(out, cfg, idx0, is_interval_start, first_line, x);
                let sample0 = px0.wrapping_add(diff0) & 0xFFFF;
                if let Some(slot) = out.get_mut(idx0) {
                    *slot = u16::try_from(sample0).unwrap_or(0);
                }
            }

            let diff1 = reader.decode_difference(table1)?;
            if win.is_visible(col1) {
                let idx1 = base.wrapping_add(col1);
                let px1 = predict_component(out, cfg, idx1, is_interval_start, first_line, x);
                let sample1 = px1.wrapping_add(diff1) & 0xFFFF;
                if let Some(slot) = out.get_mut(idx1) {
                    *slot = u16::try_from(sample1).unwrap_or(0);
                }
            }

            count_in_interval = count_in_interval.wrapping_add(1);
        }
    }

    apply_point_transform(out, &win, frame.point_transform);
    Ok(())
}

/// One-call SOF-3 decode: [`parse_headers`] → [`ScanReader`] over the entropy
/// bytes → reconstruction (single-component [`reconstruct`] for `Nf=1`,
/// [`reconstruct_two_component`] for `Nf=2`), returning the parsed [`Frame`].
/// This is the entry point STAGE-011 (SPEC-043) wires `Compression 7` to,
/// through `plane::unpack_into`; `out` is the caller-owned `u16` plane
/// (`DEC-016`), sized `Nf · samples_per_line · lines`. The length check lives
/// in the chosen reconstruction function.
///
/// **EOI is optional** (`DEC-050` §4): the scan is complete once it has
/// decoded exactly `width · height` samples, and the trailing `EOI` marker is
/// never consulted. A stream with no `EOI` decodes `Ok`; a stream that ends
/// before the sample count is reached is [`Error::Truncated`] (the bounded scan
/// reader). Requiring `EOI` would reject valid files for no safety gain.
///
/// # Errors
///
/// Any typed [`Error`] from header parsing, the length check
/// ([`Error::LjpegPlaneWrongLength`]), or reconstruction — never a panic on
/// malformed input.
///
/// A bare stream carries no DNG version, so a category-16 difference follows
/// T.81 ([`Category16::T81`], `DEC-098`).
pub(crate) fn decode_into(data: &[u8], out: &mut [u16]) -> Result<Frame, Error> {
    let (frame, tables, entropy_at) = parse_headers(data)?;
    decode_parsed_into(data, &frame, &tables, entropy_at, out, Category16::T81)?;
    Ok(frame)
}

/// [`decode_into`] through a destination [`Window`] (`SPEC-058`, `DEC-056`):
/// one tile's SOF-3 datastream reconstructed straight into its clipped
/// rectangle of the caller's plane `out`. The window is in plane columns
/// (`samples_per_line × components` per frame row). Nothing is allocated, and
/// the stream's bytes after the window's last row are never read.
///
/// The caller binds the frame's shape to the tile first
/// (`plane::check_tile_shape`, `DEC-047` as kept for tiles by `DEC-100` item
/// 3: the window writes frame line `r` to tile row `r`, so a reshaped tile
/// frame is refused); this checks only that the window fits the frame and
/// `out`.
///
/// # Errors
///
/// As [`decode_into`], with [`Error::LjpegPlaneWrongLength`] for a window that
/// does not fit.
///
/// Like [`decode_into`], it reads a category-16 difference by T.81.
pub(crate) fn decode_window_into(
    data: &[u8],
    out: &mut [u16],
    win: Window,
) -> Result<Frame, Error> {
    let (frame, tables, entropy_at) = parse_headers(data)?;
    decode_parsed_window_into(data, &frame, &tables, entropy_at, out, win, Category16::T81)?;
    Ok(frame)
}

/// The back half of [`decode_into`]: reconstruct `data`'s scan into `out`
/// from a header the caller ALREADY parsed with [`parse_headers`] on the same
/// `data` (`SPEC-074`). `frame`, `tables` and `entropy_at` are that call's
/// result, unchanged.
///
/// `plane` parses each Compression-7 strip's header once, binds its sample
/// count (`DEC-100`, amending `DEC-047`), then decodes through here, so a strip parses its header once,
/// not twice. Errors are identical to [`decode_into`]'s by construction: the
/// one parse is the same function on the same bytes and runs first, the shape
/// check runs second as before, and the scan starts at the same offset.
///
/// `category16` is how the scan codes a category-16 difference: `plane` passes
/// the convention of the file's `DNGVersion` ([`Category16::for_dng_version`],
/// `DEC-098`).
///
/// # Errors
///
/// As [`decode_into`], less the header-parse errors (already returned by the
/// caller's [`parse_headers`]).
pub(crate) fn decode_parsed_into(
    data: &[u8],
    frame: &Frame,
    tables: &[HuffTable],
    entropy_at: usize,
    out: &mut [u16],
    category16: Category16,
) -> Result<(), Error> {
    let mut reader = open_scan(data, entropy_at, category16)?;
    if frame.components == 2 {
        reconstruct_two_component(frame, tables, &mut reader, out)
    } else {
        // `Nf=1`: the single-component path, byte-for-byte unchanged. `tables`
        // holds exactly one entry for a well-formed single-component header.
        let table = tables
            .first()
            .ok_or(Error::LjpegMissingMarker { marker: MARKER_DHT })?;
        reconstruct(frame, table, &mut reader, out)
    }
}

/// The back half of [`decode_window_into`], from an already-parsed header, as
/// [`decode_parsed_into`] is for [`decode_into`] (`SPEC-074`). `plane`'s tile
/// path calls it with the header it parsed for the shape check, and the
/// [`Category16`] of the file's `DNGVersion`, as for a strip (`DEC-098`).
///
/// # Errors
///
/// As [`decode_window_into`], less the header-parse errors.
pub(crate) fn decode_parsed_window_into(
    data: &[u8],
    frame: &Frame,
    tables: &[HuffTable],
    entropy_at: usize,
    out: &mut [u16],
    win: Window,
    category16: Category16,
) -> Result<(), Error> {
    let mut reader = open_scan(data, entropy_at, category16)?;
    if frame.components == 2 {
        reconstruct_two_component_window(frame, tables, &mut reader, out, win)
    } else {
        let table = tables
            .first()
            .ok_or(Error::LjpegMissingMarker { marker: MARKER_DHT })?;
        reconstruct_window(frame, table, &mut reader, out, win)
    }
}

/// Position a [`ScanReader`] at the entropy-coded segment that starts at
/// `entropy_at`, the offset [`parse_headers`] returned for `data`. The one
/// place the slice-and-[`Error::Truncated`] logic lives, shared by the two
/// wrappers ([`decode_into`], [`decode_window_into`]) and the two
/// from-parsed paths `plane` calls. It parses nothing: each caller parsed the
/// header once (`SPEC-074`). The reader codes a category-16 difference by
/// `category16` (`DEC-098`); this is the one place a [`ScanReader`] in
/// production gets its convention.
fn open_scan(
    data: &[u8],
    entropy_at: usize,
    category16: Category16,
) -> Result<ScanReader<'_>, Error> {
    // `entropy_at` is `<= data.len()` (parse_headers only advances through
    // bounds-checked reads), so this slice is always present; the `ok_or`
    // keeps the path total without an index.
    let entropy = data.get(entropy_at..).ok_or(Error::Truncated {
        at: entropy_at,
        len: 0,
    })?;
    let mut reader = ScanReader::new(entropy);
    reader.category16 = category16;
    Ok(reader)
}

#[cfg(test)]
#[allow(
    // Test code is not a parse/decode path on untrusted input — the same five
    // lints are relaxed here as in src/plane.rs's own `mod tests`.
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    // ── Hand-built header assembly helpers ────────────────────────────────
    //
    // These are the seed of SPEC-037's encoder: they assemble a SOF-3 header +
    // scan from parameters so the tests read as data, not byte soup.

    fn sof3_segment(precision: u8, lines: u16, samples: u16) -> Vec<u8> {
        let mut seg = vec![0xFF, MARKER_SOF3];
        seg.extend_from_slice(&11u16.to_be_bytes()); // Lf = 8 + 3*1
        seg.push(precision);
        seg.extend_from_slice(&lines.to_be_bytes());
        seg.extend_from_slice(&samples.to_be_bytes());
        seg.push(1); // Nf
        seg.extend_from_slice(&[0x00, 0x11, 0x00]); // Ci, Hi/Vi, Tqi
        seg
    }

    fn dht_segment(th: u8, bits: &[u8; 16], huffval: &[u8]) -> Vec<u8> {
        let lh = (2 + 1 + 16 + huffval.len()) as u16;
        let mut seg = vec![0xFF, MARKER_DHT];
        seg.extend_from_slice(&lh.to_be_bytes());
        seg.push(th & 0x0F); // Tc = 0 (DC/lossless) in the high nibble, Th = th
        seg.extend_from_slice(bits);
        seg.extend_from_slice(huffval);
        seg
    }

    fn dri_segment(ri: u16) -> Vec<u8> {
        let mut seg = vec![0xFF, MARKER_DRI];
        seg.extend_from_slice(&4u16.to_be_bytes()); // Lr
        seg.extend_from_slice(&ri.to_be_bytes());
        seg
    }

    fn sos_segment(ss: u8, al: u8, td: u8) -> Vec<u8> {
        let mut seg = vec![0xFF, MARKER_SOS];
        seg.extend_from_slice(&8u16.to_be_bytes()); // Ls = 6 + 2*1
        seg.push(1); // Ns
        seg.push(0x00); // Cs
        seg.push(td << 4); // Td (DC table) in the high nibble, Ta = 0
        seg.push(ss); // Ss (predictor)
        seg.push(0x00); // Se
        seg.push(al & 0x0F); // Ah = 0 in the high nibble, Al (point transform) in the low
        seg
    }

    /// Pack `nbits` low bits of `value` MSB-first into bytes, then apply JPEG
    /// `0xFF 0x00` stuffing so the bytes are a legal entropy stream.
    fn stuffed_bits(value: u32, nbits: u32) -> Vec<u8> {
        let mut flat: Vec<u8> = Vec::new();
        for i in (0..nbits).rev() {
            flat.push(((value >> i) & 1) as u8);
        }
        let mut raw: Vec<u8> = Vec::new();
        for chunk in flat.chunks(8) {
            let mut b = 0u8;
            for (j, &bit) in chunk.iter().enumerate() {
                b |= bit << (7 - j);
            }
            raw.push(b);
        }
        let mut out: Vec<u8> = Vec::new();
        for b in raw {
            out.push(b);
            if b == 0xFF {
                out.push(0x00);
            }
        }
        out
    }

    /// A tiny valid DC table: one 1-bit code → symbol 0.
    fn minimal_table_bytes() -> ([u8; 16], Vec<u8>) {
        ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], vec![0x00])
    }

    // ── Acceptance tests ──────────────────────────────────────────────────

    #[test]
    fn parse_headers_reads_a_minimal_sof3_frame() {
        let (bits, huffval) = minimal_table_bytes();
        let mut data = vec![0xFF, MARKER_SOI];
        data.extend(sof3_segment(8, 2, 2));
        data.extend(dht_segment(0, &bits, &huffval));
        data.extend(sos_segment(1, 0, 0)); // predictor 1, Pt 0
        let entropy_offset = data.len();
        data.extend_from_slice(&[0x00, 0xFF, MARKER_EOI]);

        let (frame, _table, offset) = parse_headers(&data).unwrap();
        assert_eq!(frame.precision, 8);
        assert_eq!(frame.lines, 2);
        assert_eq!(frame.samples_per_line, 2);
        assert_eq!(frame.predictor, 1);
        assert_eq!(frame.point_transform, 0);
        assert_eq!(frame.restart_interval, 0);
        assert_eq!(offset, entropy_offset);
    }

    #[test]
    fn parse_headers_reads_precision_dimensions_pt_and_ri() {
        let (bits, huffval) = minimal_table_bytes();
        let mut data = vec![0xFF, MARKER_SOI];
        data.extend(sof3_segment(16, 768, 1024));
        data.extend(dri_segment(2048)); // restart interval: two whole rows (DEC-096)
        data.extend(dht_segment(0, &bits, &huffval));
        data.extend(sos_segment(2, 3, 0)); // predictor 2, Pt 3
        let entropy_offset = data.len();
        data.extend_from_slice(&[0x00, 0xFF, MARKER_EOI]);

        let (frame, _table, offset) = parse_headers(&data).unwrap();
        assert_eq!(frame.precision, 16);
        assert_eq!(frame.lines, 768);
        assert_eq!(frame.samples_per_line, 1024);
        assert_eq!(frame.predictor, 2);
        assert_eq!(frame.point_transform, 3);
        assert_eq!(frame.restart_interval, 2048);
        assert_eq!(offset, entropy_offset);
    }

    #[test]
    fn huffman_table_decodes_canonical_codes() {
        // One 1-bit code (the shortest) and one 16-bit code (the longest),
        // symbols 5 and 10.
        let bits = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        let table = HuffTable::build(&bits, vec![5u8, 10u8]).unwrap();

        // Canonical codes: "0" → 5, "1000000000000000" (16 bits) → 10.
        // Bit stream: 0 | 1 0...(15 zeros) = 0x40 0x00 0x00.
        let entropy = [0x40, 0x00, 0x00];
        let mut r = ScanReader::new(&entropy);
        assert_eq!(r.decode_symbol(&table).unwrap(), 5);
        assert_eq!(r.decode_symbol(&table).unwrap(), 10);
    }

    #[test]
    fn receive_extend_sign_extends_per_annex_f() {
        // (ssss, raw magnitude, expected signed difference).
        let cases: &[(u32, u32, i32)] = &[
            (1, 0b0, -1),
            (1, 0b1, 1),
            (2, 0b00, -3),
            (2, 0b01, -2),
            (2, 0b10, 2),
            (2, 0b11, 3),
            (8, 0, -255),
            (8, 255, 255),
            (15, 0, -32767),
            (15, 0x7FFF, 32767),
        ];
        for &(ssss, raw, expected) in cases {
            let entropy = stuffed_bits(raw, ssss);
            let mut r = ScanReader::new(&entropy);
            let diff = r.receive_and_extend(ssss).unwrap();
            assert_eq!(diff, expected, "ssss={ssss} raw={raw}");
        }
        // The two no-RECEIVE categories.
        assert_eq!(ScanReader::new(&[]).receive_and_extend(0).unwrap(), 0);
        assert_eq!(ScanReader::new(&[]).receive_and_extend(16).unwrap(), 32768);
    }

    #[test]
    fn scan_reader_destuffs_ff00_and_reads_msb_first_across_bytes() {
        // 0xFF 0x00 is a literal 0xFF data byte; 0x3C follows.
        let entropy = [0xFF, 0x00, 0x3C];
        let mut r = ScanReader::new(&entropy);
        assert_eq!(r.receive(4).unwrap(), 0b1111); // top 4 of the literal 0xFF
        assert_eq!(r.receive(8).unwrap(), 0b1111_0011); // low 4 of 0xFF + top 4 of 0x3C
        assert_eq!(r.receive(4).unwrap(), 0b1100); // low 4 of 0x3C
    }

    #[test]
    fn restart_consumes_rstm_and_byte_aligns() {
        // 3 bits of 0x55, then RST0 (0xFF 0xD0), then 0xAA.
        let entropy = [0x55, 0xFF, MARKER_RST0, 0xAA];
        let mut r = ScanReader::new(&entropy);
        let _ = r.receive(3).unwrap();
        r.restart().unwrap();
        assert_eq!(r.byte_pos, 3); // past 0x55, 0xFF, 0xD0
        assert_eq!(r.receive(8).unwrap(), 0xAA);

        // A wrong (non-RST) marker is a typed error.
        let wrong = [0x55, 0xFF, MARKER_DHT, 0xAA];
        let mut r2 = ScanReader::new(&wrong);
        let _ = r2.receive(3).unwrap();
        assert!(matches!(
            r2.restart(),
            Err(Error::LjpegUnexpectedMarker { marker: MARKER_DHT })
        ));

        // The wrong RSTm number (RST1 where RST0 is expected) is also typed.
        let wrong_rst = [0xFF, 0xD1, 0x00];
        let mut r3 = ScanReader::new(&wrong_rst);
        assert!(matches!(
            r3.restart(),
            Err(Error::LjpegUnexpectedMarker { marker: 0xD1 })
        ));
    }

    #[test]
    fn malformed_inputs_are_typed_errors_never_panics() {
        // A non-SOF3 SOF process.
        let mut sof0 = vec![0xFF, MARKER_SOI];
        sof0.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x00, 0x02, 0x00, 0x02, 0x01]);
        assert!(matches!(
            parse_headers(&sof0),
            Err(Error::LjpegUnsupportedProcess { sof: 0xC0 })
        ));

        // Nf = 3.
        let mut nf3 = vec![0xFF, MARKER_SOI];
        nf3.extend_from_slice(&[
            0xFF,
            MARKER_SOF3,
            0x00,
            0x11,
            0x08,
            0x00,
            0x02,
            0x00,
            0x02,
            0x03,
            0x00,
            0x11,
            0x00,
            0x01,
            0x11,
            0x00,
            0x02,
            0x11,
            0x00,
        ]);
        assert!(matches!(
            parse_headers(&nf3),
            Err(Error::LjpegUnsupportedComponentCount { nf: 3 })
        ));

        // Ss = 0 and Ss = 8 (predictor out of range).
        let predictor_header = |ss: u8| -> Vec<u8> {
            let (bits, huffval) = minimal_table_bytes();
            let mut d = vec![0xFF, MARKER_SOI];
            d.extend(sof3_segment(8, 2, 2));
            d.extend(dht_segment(0, &bits, &huffval));
            d.extend(sos_segment(ss, 0, 0));
            d.extend_from_slice(&[0x00, 0xFF, MARKER_EOI]);
            d
        };
        assert!(matches!(
            parse_headers(&predictor_header(0)),
            Err(Error::LjpegUnsupportedPredictor { predictor: 0 })
        ));
        assert!(matches!(
            parse_headers(&predictor_header(8)),
            Err(Error::LjpegUnsupportedPredictor { predictor: 8 })
        ));

        // HUFFVAL length ≠ sum(BITS): Lh leaves room for one HUFFVAL byte but
        // BITS sums to two.
        let mut bad_dht = vec![0xFF, MARKER_SOI];
        bad_dht.extend(sof3_segment(8, 2, 2));
        let mut dht = vec![0xFF, MARKER_DHT, 0x00, 20, 0x00]; // Lh = 20, Tc/Th = 0
        dht.extend_from_slice(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); // sum(BITS) = 2
        dht.push(0x05); // only one HUFFVAL byte fits the declared length
        bad_dht.extend(dht);
        bad_dht.extend(sos_segment(1, 0, 0));
        bad_dht.extend_from_slice(&[0x00, 0xFF, MARKER_EOI]);
        assert!(matches!(
            parse_headers(&bad_dht),
            Err(Error::LjpegInvalidHuffmanTable)
        ));

        // A header cut mid-segment (SOF3 ends after the Y field).
        let cut = vec![
            0xFF,
            MARKER_SOI,
            0xFF,
            MARKER_SOF3,
            0x00,
            0x0B,
            0x08,
            0x00,
            0x02,
        ];
        assert!(matches!(parse_headers(&cut), Err(Error::Truncated { .. })));

        // A scan that ends mid-code: the 16-bit code is started but the stream
        // ends before it resolves.
        let bits = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        let table = HuffTable::build(&bits, vec![5u8, 10u8]).unwrap();
        let mut truncated = ScanReader::new(&[0x80]); // starts "1000...", then EOF
        assert!(matches!(
            truncated.decode_difference(&table),
            Err(Error::Truncated { .. })
        ));

        // A marker (0xFF 0xC4) where a code was expected.
        let mut marker_stream = ScanReader::new(&[0xFF, MARKER_DHT, 0x00]);
        assert!(matches!(
            marker_stream.decode_difference(&table),
            Err(Error::LjpegUnexpectedMarker { marker: MARKER_DHT })
        ));
    }

    // ── Unit coverage for the helpers ─────────────────────────────────────

    #[test]
    fn pow2_matches_the_naive_definition() {
        for n in 0..=16u32 {
            assert_eq!(pow2(n), 2u32.pow(n));
        }
    }

    #[test]
    fn missing_soi_is_a_typed_error() {
        assert!(matches!(
            parse_headers(&[0x00, 0x01, 0x02]),
            Err(Error::LjpegMissingMarker { marker: MARKER_SOI })
        ));
        assert!(matches!(
            parse_headers(&[]),
            Err(Error::LjpegMissingMarker { marker: MARKER_SOI })
        ));
    }

    #[test]
    fn oversubscribed_huffman_table_is_rejected() {
        // Three 1-bit codes cannot exist (only two 1-bit codes fit): the code
        // space over-subscribes at length 1.
        let bits = [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert!(matches!(
            HuffTable::build(&bits, vec![1, 2, 3]),
            Err(Error::LjpegInvalidHuffmanTable)
        ));
    }

    #[test]
    fn selects_the_dc_table_the_scan_names() {
        // Two DC tables (destinations 0 and 1); the scan selects destination 1,
        // whose single 1-bit code maps to symbol 0, so decoding "0" yields a
        // zero difference.
        let (bits, _huffval) = minimal_table_bytes();
        let mut data = vec![0xFF, MARKER_SOI];
        data.extend(sof3_segment(8, 1, 1));
        data.extend(dht_segment(0, &bits, &[0x07])); // dest 0 → symbol 7
        data.extend(dht_segment(1, &bits, &[0x00])); // dest 1 → symbol 0
        data.extend(sos_segment(1, 0, 1)); // Td = 1
        let offset = data.len();
        data.extend_from_slice(&[0x00, 0xFF, MARKER_EOI]);

        let (_frame, tables, off) = parse_headers(&data).unwrap();
        assert_eq!(off, offset);
        // One table for the single component; it is the scan-selected Td=1.
        let table = &tables[0];
        let mut r = ScanReader::new(&data[off..]);
        // Code "0" → symbol 0 → category 0 → difference 0.
        assert_eq!(r.decode_difference(table).unwrap(), 0);
    }

    // ══ SPEC-037: reconstruction ══════════════════════════════════════════
    //
    // The in-harness LJ92 **encoder** below is the stage's corpus-free oracle.
    // It is the inverse of the decoder: given the final `u16` samples it emits
    // a complete SOF-3 stream (SOI / SOF3 / DHT / optional DRI / SOS / a
    // Huffman-coded + EXTENDed + 0xFF-stuffed scan + RSTm / EOI) that
    // `decode_into` must reconstruct bit-for-bit. It is also the seed generator
    // for SPEC-038's fuzz target, so it is kept clean and parameterised.
    //
    // It uses a flat 17-symbol / 5-bit DC Huffman table (symbols = categories
    // `0..=16`): canonical code of symbol `s` is the 5-bit value `s`, so the
    // encoder emits `s` directly and `HuffTable::build` decodes it back. A
    // realistic variable-length table is SPEC-036's ground already; here a flat
    // table keeps the encoder a trivially-correct inverse.

    const SYMBOL_BITS: u32 = 5;

    /// The flat DC table's `BITS`/`HUFFVAL`: 17 codes all of length 5, symbols
    /// `0..=16` in order.
    fn flat_table_bytes() -> ([u8; 16], Vec<u8>) {
        let mut bits = [0u8; 16];
        bits[4] = 17; // 17 codes of length 5 (index 4 == length 5)
        let huffval: Vec<u8> = (0u8..=16).collect();
        (bits, huffval)
    }

    /// MSB-first bit sink with JPEG `0xFF 0x00` byte-stuffing and 1-bit pad to a
    /// byte boundary — the encoder's counterpart to `ScanReader`.
    struct BitWriter {
        bytes: Vec<u8>,
        acc: u32,
        nbits: u32,
    }

    impl BitWriter {
        fn new() -> BitWriter {
            BitWriter {
                bytes: Vec::new(),
                acc: 0,
                nbits: 0,
            }
        }

        fn put_bits(&mut self, value: u32, count: u32) {
            let mut i = count;
            while i > 0 {
                i -= 1;
                let bit = (value >> i) & 1;
                self.acc = (self.acc << 1) | bit;
                self.nbits += 1;
                if self.nbits == 8 {
                    self.emit_acc();
                }
            }
        }

        fn emit_acc(&mut self) {
            let b = (self.acc & 0xFF) as u8;
            self.bytes.push(b);
            if b == 0xFF {
                self.bytes.push(0x00); // stuff a literal 0xFF data byte
            }
            self.acc = 0;
            self.nbits = 0;
        }

        /// Pad the partial byte with 1-bits and flush, so a marker can follow.
        fn flush_to_byte(&mut self) {
            if self.nbits > 0 {
                let pad = 8 - self.nbits;
                self.acc = (self.acc << pad) | ((1u32 << pad) - 1);
                self.nbits = 8;
                self.emit_acc();
            }
        }

        /// Emit `0xFF <code>` (caller must have flushed to a byte boundary).
        fn emit_marker(&mut self, code: u8) {
            self.bytes.push(0xFF);
            self.bytes.push(code);
        }
    }

    /// Inverse of `RECEIVE`+`EXTEND` (ITU-T T.81 §F.1.2.1 / Annex H.1.2.1):
    /// map a signed difference `d` (already reduced to `[-32768, 32767]`) to its
    /// category `SSSS` and the `SSSS`-bit value to append. `d == 0` → category
    /// 0, no bits; `d == -32768` → category 16, no bits; otherwise category =
    /// bit-length of `|d|`, value = low `SSSS` bits of `d` (of `d-1` when `d`
    /// is negative).
    fn encode_diff(d: i32) -> (u32, u32) {
        if d == 0 {
            return (0, 0);
        }
        if d == -32768 {
            return (16, 0);
        }
        let mag = d.unsigned_abs(); // 1..=32767
        let ssss = 32 - mag.leading_zeros(); // bit length, 1..=15
        let mask = (1u32 << ssss) - 1;
        let raw = if d > 0 { d as u32 } else { (d - 1) as u32 };
        (ssss, raw & mask)
    }

    /// Encode an ordered difference list into a Huffman-coded, `0xFF`-stuffed
    /// entropy scan, inserting an `RSTm` marker before every `restart_interval`
    /// samples (cycling `D0..D7`), byte-aligning first — exactly where
    /// `reconstruct` calls `ScanReader::restart`.
    fn encode_scan(diffs: &[i32], restart_interval: usize) -> Vec<u8> {
        let mut w = BitWriter::new();
        let mut rst: u8 = 0;
        for (i, &d) in diffs.iter().enumerate() {
            if restart_interval > 0 && i > 0 && i % restart_interval == 0 {
                w.flush_to_byte();
                w.emit_marker(MARKER_RST0 + rst);
                rst = (rst + 1) % 8;
            }
            let (ssss, value) = encode_diff(d);
            w.put_bits(ssss, SYMBOL_BITS); // flat table: code == symbol
            if (1..=15).contains(&ssss) {
                w.put_bits(value, ssss);
            }
        }
        w.flush_to_byte();
        w.bytes
    }

    /// The ordered difference list of a single-component SOF-3 scan of the
    /// final `u16` samples (row-major, `cols * rows`): each sample minus its
    /// T.81 H.1.2.1 prediction, in the point-transformed domain, reduced to the
    /// signed `-32768..=32767` range (`SPEC-115` splits it out of
    /// [`encode_lj92`] so `lj92_differences_match_t81_by_hand` can pin it).
    fn lj92_differences(
        samples: &[u16],
        cols: usize,
        rows: usize,
        precision: u8,
        predictor: u8,
        point_transform: u8,
        restart_interval: usize,
    ) -> Vec<i32> {
        assert_eq!(samples.len(), cols * rows, "samples must be cols*rows");
        assert!(
            restart_interval.is_multiple_of(cols),
            "T.81 H.1.1: a restart interval is whole rows (DEC-096)"
        );
        let pt = point_transform;
        // Pre-shift reconstructed values (the point-transformed domain).
        let v: Vec<i32> = samples.iter().map(|&s| i32::from(s >> pt)).collect();
        let initial = {
            let e = i32::from(precision) - i32::from(pt) - 1;
            if e < 0 {
                0
            } else {
                1i32 << e
            }
        };
        let mut diffs: Vec<i32> = Vec::with_capacity(samples.len());
        let mut idx = 0usize;
        let mut count = 0usize;
        for _row in 0..rows {
            for c in 0..cols {
                if restart_interval > 0 && count == restart_interval {
                    count = 0;
                }
                // T.81 H.1.2.1: the first row of the scan or of a restart
                // interval predicts from the left.
                let px = if count == 0 {
                    initial
                } else if count < cols {
                    v[idx - 1]
                } else if c == 0 {
                    v[idx - cols]
                } else {
                    predict(predictor, v[idx - 1], v[idx - cols], v[idx - cols - 1])
                };
                let raw = (v[idx] - px).rem_euclid(65536);
                let d = if raw >= 32768 { raw - 65536 } else { raw };
                diffs.push(d);
                idx += 1;
                count += 1;
            }
        }
        diffs
    }

    /// The in-harness LJ92 encoder — the round-trip oracle. Given the final
    /// `u16` samples (row-major, `cols * rows`) it produces a complete
    /// single-component SOF-3 stream that `decode_into` reconstructs
    /// bit-for-bit. Its differences are [`lj92_differences`]: prediction
    /// mirrors `reconstruct` (it shares the production `predict`), computed in
    /// the point-transformed domain.
    pub(crate) fn encode_lj92(
        samples: &[u16],
        cols: usize,
        rows: usize,
        precision: u8,
        predictor: u8,
        point_transform: u8,
        restart_interval: usize,
    ) -> Vec<u8> {
        let diffs = lj92_differences(
            samples,
            cols,
            rows,
            precision,
            predictor,
            point_transform,
            restart_interval,
        );
        let entropy = encode_scan(&diffs, restart_interval);
        let (bits, huffval) = flat_table_bytes();
        let mut data = vec![0xFF, MARKER_SOI];
        data.extend(sof3_segment(precision, rows as u16, cols as u16));
        if restart_interval > 0 {
            data.extend(dri_segment(restart_interval as u16));
        }
        data.extend(dht_segment(0, &bits, &huffval));
        data.extend(sos_segment(predictor, point_transform, 0));
        data.extend(entropy);
        data.extend_from_slice(&[0xFF, MARKER_EOI]);
        data
    }

    // ══ SPEC-046: two-component (Nf=2) column-interleave encode ════════════
    //
    // The two-component counterpart of the helpers above, so the analytic
    // round-trip covers Nf=2. A two-component SOF-3 frame carries two 3-byte
    // component specs (Lf = 8 + 3·2 = 14) and the SOS two selectors
    // (Ls = 6 + 2·2 = 10), both H=V=1, both referencing their own Td. The
    // entropy scan is the single-component `encode_scan` over an MCU-interleaved
    // difference list (comp0 diff then comp1 diff per MCU), which is exactly
    // what `reconstruct_two_component` decodes.

    /// A two-component SOF3 frame segment: Nf=2, both components H=V=1, Tq=0.
    fn sof3_segment_nf2(precision: u8, lines: u16, samples: u16) -> Vec<u8> {
        let mut seg = vec![0xFF, MARKER_SOF3];
        seg.extend_from_slice(&14u16.to_be_bytes()); // Lf = 8 + 3*2
        seg.push(precision);
        seg.extend_from_slice(&lines.to_be_bytes());
        seg.extend_from_slice(&samples.to_be_bytes()); // X, per component
        seg.push(2); // Nf
        seg.extend_from_slice(&[0x00, 0x11, 0x00]); // comp0: Ci=0, Hi/Vi=1/1, Tqi=0
        seg.extend_from_slice(&[0x01, 0x11, 0x00]); // comp1: Ci=1, Hi/Vi=1/1, Tqi=0
        seg
    }

    /// A two-component SOS scan segment: Ns=2, one predictor (`ss`) and one
    /// point transform (`al`) shared by both components, each selecting its own
    /// DC table destination (`td0` / `td1`).
    fn sos_segment_nf2(ss: u8, al: u8, td0: u8, td1: u8) -> Vec<u8> {
        let mut seg = vec![0xFF, MARKER_SOS];
        seg.extend_from_slice(&10u16.to_be_bytes()); // Ls = 6 + 2*2
        seg.push(2); // Ns
        seg.push(0x00); // Cs0
        seg.push(td0 << 4); // Td0 (high nibble), Ta0 = 0
        seg.push(0x01); // Cs1
        seg.push(td1 << 4); // Td1 (high nibble), Ta1 = 0
        seg.push(ss); // Ss (predictor)
        seg.push(0x00); // Se
        seg.push(al & 0x0F); // Ah = 0 (high nibble), Al (point transform, low)
        seg
    }

    /// The two-component in-harness LJ92 encoder (`SPEC-046`). Given the final
    /// `2·X`-wide monochrome plane (`samples`, row-major, `2·x_per_comp · rows`)
    /// it produces a complete two-component SOF-3 stream that `decode_into`
    /// reconstructs bit-for-bit. Component 0 is the even columns, component 1
    /// the odd; prediction mirrors `reconstruct_two_component` exactly (shared
    /// production `predict`), computing each component's differences in the
    /// point-transformed domain from its own two-columns-back / one-row-back
    /// neighbours, interleaved one comp0 then one comp1 per MCU. Restart (if
    /// `restart_interval > 0`) is counted in MCUs: `encode_scan` with interval
    /// `restart_interval·2` inserts an `RSTm` after exactly that many MCUs, where
    /// `reconstruct_two_component` resets prediction.
    pub(crate) fn encode_lj92_two_component(
        samples: &[u16],
        x_per_comp: usize,
        rows: usize,
        precision: u8,
        predictor: u8,
        point_transform: u8,
        restart_interval: usize,
    ) -> Vec<u8> {
        let diffs = lj92_two_component_differences(
            samples,
            x_per_comp,
            rows,
            precision,
            predictor,
            point_transform,
            restart_interval,
        );
        // Restart interval is per-MCU; each MCU is two diffs, so an RSTm every
        // `restart_interval` MCUs is every `restart_interval*2` diffs.
        let entropy = encode_scan(&diffs, restart_interval * 2);
        let (bits, huffval) = flat_table_bytes();
        let mut data = vec![0xFF, MARKER_SOI];
        data.extend(sof3_segment_nf2(precision, rows as u16, x_per_comp as u16));
        if restart_interval > 0 {
            data.extend(dri_segment(restart_interval as u16));
        }
        data.extend(dht_segment(0, &bits, &huffval));
        data.extend(sos_segment_nf2(predictor, point_transform, 0, 0));
        data.extend(entropy);
        data.extend_from_slice(&[0xFF, MARKER_EOI]);
        data
    }

    /// The MCU-ordered difference list of a two-component column-interleave
    /// scan (component 0's difference, then component 1's, per MCU) of the
    /// final `2·x_per_comp`-wide plane: each component's sample minus its own
    /// T.81 H.1.2.1 prediction, in the point-transformed domain (`SPEC-115`
    /// splits it out of [`encode_lj92_two_component`]).
    fn lj92_two_component_differences(
        samples: &[u16],
        x_per_comp: usize,
        rows: usize,
        precision: u8,
        predictor: u8,
        point_transform: u8,
        restart_interval: usize,
    ) -> Vec<i32> {
        let plane_width = x_per_comp * 2;
        assert_eq!(
            samples.len(),
            plane_width * rows,
            "samples must be 2*x_per_comp*rows"
        );
        assert!(
            restart_interval.is_multiple_of(x_per_comp),
            "T.81 H.1.1: a restart interval is whole MCU-rows (DEC-096)"
        );
        let pt = point_transform;
        // Pre-shift reconstructed values (the point-transformed domain).
        let v: Vec<i32> = samples.iter().map(|&s| i32::from(s >> pt)).collect();
        let initial = {
            let e = i32::from(precision) - i32::from(pt) - 1;
            if e < 0 {
                0
            } else {
                1i32 << e
            }
        };
        // Same-component neighbour in the pre-shift domain, or 0 out of range.
        let nb = |slot: usize, back: usize| -> i32 {
            match slot.checked_sub(back) {
                Some(j) => v.get(j).copied().unwrap_or(0),
                None => 0,
            }
        };

        let mut diffs: Vec<i32> = Vec::with_capacity(samples.len());
        let mut idx = 0usize; // comp0 slot of the current MCU
        let mut count = 0usize; // MCUs since the scan start / last restart
        for _row in 0..rows {
            for xcol in 0..x_per_comp {
                if restart_interval > 0 && count == restart_interval {
                    count = 0;
                }
                let is_interval_start = count == 0;
                for k in 0..2 {
                    let slot = idx + k;
                    // The first row of the scan or of an interval: Ra.
                    let px = if is_interval_start {
                        initial
                    } else if count < x_per_comp {
                        nb(slot, 2)
                    } else if xcol == 0 {
                        nb(slot, plane_width)
                    } else {
                        predict(
                            predictor,
                            nb(slot, 2),
                            nb(slot, plane_width),
                            nb(slot, plane_width + 2),
                        )
                    };
                    let raw = (v[slot] - px).rem_euclid(65536);
                    let d = if raw >= 32768 { raw - 65536 } else { raw };
                    diffs.push(d);
                }
                idx += 2;
                count += 1;
            }
        }
        diffs
    }

    /// An INDEPENDENT re-implementation of the lossless predictor set (using the
    /// native `>>` arithmetic shift rather than production's `floor_div2`), for
    /// the red-proof's reference decoder. A match here cross-checks production's
    /// `predict`/`floor_div2`; a deliberate mutation of it drives the RED.
    fn honest_predict(sel: u8, ra: i32, rb: i32, rc: i32) -> i32 {
        match sel {
            1 => ra,
            2 => rb,
            3 => rc,
            4 => ra + rb - rc,
            5 => ra + ((rb - rc) >> 1),
            6 => rb + ((ra - rc) >> 1),
            7 => (ra + rb) >> 1,
            _ => ra,
        }
    }

    /// An INDEPENDENT reconstruction driver (its own boundary/restart/point-
    /// transform loop, not production's) parameterised by a predictor function.
    /// With `honest_predict` it must agree with `decode_into`; with a perturbed
    /// predictor it must diverge — that divergence is the red-proof.
    fn reference_decode(
        data: &[u8],
        out: &mut [u16],
        predict_fn: &dyn Fn(u8, i32, i32, i32) -> i32,
    ) {
        let (frame, tables, offset) = parse_headers(data).unwrap();
        let table = &tables[0];
        let mut reader = ScanReader::new(&data[offset..]);
        let width = frame.samples_per_line as usize;
        let height = frame.lines as usize;
        assert_eq!(out.len(), width * height);
        let pt = frame.point_transform;
        let initial = {
            let e = frame.precision as i32 - pt as i32 - 1;
            if e < 0 {
                0
            } else {
                1i32 << e
            }
        };
        let ri = frame.restart_interval as usize;
        let sel = frame.predictor;
        let mut idx = 0usize;
        let mut count = 0usize;
        for _row in 0..height {
            for c in 0..width {
                if ri > 0 && count == ri {
                    reader.restart().unwrap();
                    count = 0;
                }
                let diff = reader.decode_difference(table).unwrap();
                // The first row of the scan or of an interval: Ra.
                let px = if count == 0 {
                    initial
                } else if count < width {
                    out[idx - 1] as i32
                } else if c == 0 {
                    out[idx - width] as i32
                } else {
                    predict_fn(
                        sel,
                        out[idx - 1] as i32,
                        out[idx - width] as i32,
                        out[idx - width - 1] as i32,
                    )
                };
                out[idx] = ((px + diff) & 0xFFFF) as u16;
                idx += 1;
                count += 1;
            }
        }
        if pt > 0 {
            let factor = 1u16 << pt;
            for s in out.iter_mut() {
                *s = s.wrapping_mul(factor);
            }
        }
    }

    // ── Acceptance tests (SPEC-037 `## Failing Tests`) ─────────────────────

    #[test]
    fn reconstruct_applies_each_predictor_1_through_7() {
        // 2x2 grid, P=8, Pt=0 → initial = 2^7 = 128. Differences are chosen so
        // the interior sample (1,1) has neighbours Ra=120, Rb=110, Rc=100; the
        // expected value is hand-computed per T.81 Table H.1, independent of
        // `predict`.
        let (bits, huffval) = flat_table_bytes();
        let table = HuffTable::build(&bits, huffval).unwrap();
        // s0=(0,0)=128+(-28)=100; s1=(0,1)=Ra(100)+10=110; s2=(1,0)=Rb(100)+20=120.
        let diffs = [-28i32, 10, 20, 5];
        let hand_interior = |sel: u8| -> u16 {
            let px = match sel {
                1 => 120,
                2 => 110,
                3 => 100,
                4 => 120 + 110 - 100,
                5 => 120 + ((110 - 100) >> 1),
                6 => 110 + ((120 - 100) >> 1),
                7 => (120 + 110) >> 1,
                _ => unreachable!(),
            };
            (px + 5) as u16
        };
        for sel in 1u8..=7 {
            let frame = Frame {
                precision: 8,
                lines: 2,
                samples_per_line: 2,
                point_transform: 0,
                predictor: sel,
                restart_interval: 0,
                components: 1,
            };
            let entropy = encode_scan(&diffs, 0);
            let mut reader = ScanReader::new(&entropy);
            let mut out = [0u16; 4];
            reconstruct(&frame, &table, &mut reader, &mut out).unwrap();
            assert_eq!(out[0], 100, "sel={sel}: first sample (initial+d)");
            assert_eq!(out[1], 110, "sel={sel}: first-line Ra");
            assert_eq!(out[2], 120, "sel={sel}: first-column Rb");
            assert_eq!(out[3], hand_interior(sel), "sel={sel}: interior predictor");
        }
    }

    #[test]
    fn reconstruct_floors_negative_odd_predictor_intermediate() {
        // SPEC-037 verify punch-list (HANDOFF-088, item 1): pin `floor_div2`'s
        // floor-toward-negative-infinity on a NEGATIVE ODD `>> 1` intermediate
        // (predictor 5's `Rb - Rc`, T.81 H.1). The round-trip oracle cannot catch
        // a truncate-toward-zero regression here — it shares `predict`→`floor_div2`
        // so the error cancels in encode→decode — and the positive neighbours of
        // `reconstruct_applies_each_predictor_1_through_7` never reach the negative
        // branch. So this asserts a hand-computed value directly.
        //
        // 2x2, P=8, Pt=0, predictor 5, initial = 128.
        //   s0=(0,0)=128-28=100; s1=(0,1)=Ra(100)-3=97; s2=(1,0)=Rb(100)+20=120.
        //   interior (1,1): Ra=120, Rb=97, Rc=100 → Rb-Rc = -3 (negative, odd).
        //   px = 120 + floor_div2(-3) = 120 + (-2) = 118   (truncate-to-zero → 119)
        //   out[3] = px + 5 = 123                            (truncate-to-zero → 124)
        let (bits, huffval) = flat_table_bytes();
        let table = HuffTable::build(&bits, huffval).unwrap();
        let diffs = [-28i32, -3, 20, 5];
        let frame = Frame {
            precision: 8,
            lines: 2,
            samples_per_line: 2,
            point_transform: 0,
            predictor: 5,
            restart_interval: 0,
            components: 1,
        };
        let entropy = encode_scan(&diffs, 0);
        let mut reader = ScanReader::new(&entropy);
        let mut out = [0u16; 4];
        reconstruct(&frame, &table, &mut reader, &mut out).unwrap();
        assert_eq!(
            out[3], 123,
            "predictor 5: floor_div2(-3) must floor to -2, not truncate to -1"
        );
    }

    #[test]
    fn reconstruct_honours_the_h21_boundary_rules() {
        // 3x2 grid, P=8, Pt=0, selected predictor = 2 (Rb) — so the first-line
        // and first-column rules must OVERRIDE the selected predictor.
        // idx: 0=(0,0) 1=(0,1) 2=(1,0) 3=(1,1) 4=(2,0) 5=(2,1).
        // (0,0) initial 128 + 0        = 128
        // (0,1) Ra=128 + 5             = 133   (first line uses Ra, not pred 2)
        // (1,0) Rb=out[0]=128 + 10     = 138
        // (1,1) pred2 = Rb=out[1]=133  = 133
        // (2,0) Rb=out[2]=138 + (-8)   = 130   (first col uses Rb=above, not initial)
        // (2,1) pred2 = Rb=out[3]=133  = 133
        let (bits, huffval) = flat_table_bytes();
        let table = HuffTable::build(&bits, huffval).unwrap();
        let diffs = [0i32, 5, 10, 0, -8, 0];
        let frame = Frame {
            precision: 8,
            lines: 3,
            samples_per_line: 2,
            point_transform: 0,
            predictor: 2,
            restart_interval: 0,
            components: 1,
        };
        let entropy = encode_scan(&diffs, 0);
        let mut reader = ScanReader::new(&entropy);
        let mut out = [0u16; 6];
        reconstruct(&frame, &table, &mut reader, &mut out).unwrap();
        assert_eq!(out[0], 128, "first sample of scan = 2^(P-Pt-1)");
        assert_eq!(out[1], 133, "rest of first line uses Ra (not predictor 2)");
        assert_eq!(out[2], 138, "first column of a later line uses Rb");
        assert_eq!(
            out[4], 130,
            "first column uses Rb=above(138), not initial(128)"
        );
    }

    #[test]
    fn reconstruct_applies_the_point_transform() {
        // 2x2, P=12, Pt=2 → initial = 2^(12-2-1) = 2^9 = 512. Prediction is in
        // the pre-shift domain; the stored output is reconstructed << 2.
        // recon: (0,0)=512, (0,1)=Ra512+3=515, (1,0)=Rb512-12=500, (1,1)=Ra500+4=504.
        let (bits, huffval) = flat_table_bytes();
        let table = HuffTable::build(&bits, huffval).unwrap();
        let diffs = [0i32, 3, -12, 4];
        let frame = Frame {
            precision: 12,
            lines: 2,
            samples_per_line: 2,
            point_transform: 2,
            predictor: 1,
            restart_interval: 0,
            components: 1,
        };
        let entropy = encode_scan(&diffs, 0);
        let mut reader = ScanReader::new(&entropy);
        let mut out = [0u16; 4];
        reconstruct(&frame, &table, &mut reader, &mut out).unwrap();
        // reconstructed = [512, 515, 500, 504]; stored = reconstructed << 2.
        assert_eq!(out, [2048, 2060, 2000, 2016]);
        // out[1] == 2060 proves Ra was 512 (pre-shift), not 2048 (post-shift):
        // a post-shift prediction would give (2048+3)<<2 = 8204.
    }

    #[test]
    fn reconstruct_resets_prediction_at_each_restart() {
        // 2x2, P=8, Pt=0, restart_interval = 2 (one RST0 between the two rows).
        // (0,0) initial 128 + 20 = 148
        // (0,1) Ra=148 + (-10)   = 138
        //   -- RST0; prediction resets --
        // (1,0) initial 128 + 5  = 133   (NOT Rb=out[0]=148, which would give 153)
        // (1,1) pred1 Ra=133 + 0 = 133
        let (bits, huffval) = flat_table_bytes();
        let table = HuffTable::build(&bits, huffval).unwrap();
        let diffs = [20i32, -10, 5, 0];
        let frame = Frame {
            precision: 8,
            lines: 2,
            samples_per_line: 2,
            point_transform: 0,
            predictor: 1,
            restart_interval: 2,
            components: 1,
        };
        let entropy = encode_scan(&diffs, 2);
        let mut reader = ScanReader::new(&entropy);
        let mut out = [0u16; 4];
        reconstruct(&frame, &table, &mut reader, &mut out).unwrap();
        assert_eq!(out[0], 148);
        assert_eq!(out[1], 138);
        assert_eq!(
            out[2], 133,
            "first sample after a restart uses the initial prediction"
        );
        assert_eq!(out[3], 133);
    }

    #[test]
    fn round_trip_is_bit_identical_across_predictors_precisions_and_pt() {
        // The analytic encode→decode oracle over the full matrix: predictors
        // 1..=7 × precision {8,12,16} × Pt {0,2} × restart {off, 1, 2 and 3
        // rows}. Restarts are whole rows (DEC-096); 15 on 5 x 4 leaves a
        // short final interval (T.81 E.2.4 NOTE).
        let width = 5usize;
        let height = 4usize;
        for &precision in &[8u8, 12, 16] {
            for &pt in &[0u8, 2] {
                for predictor in 1u8..=7 {
                    for &ri in &[0usize, 5, 10, 15] {
                        let shift_bits = precision - pt; // P - Pt (6..=16)
                        let modulo: u32 = 1u32 << shift_bits; // 2^(P-Pt)
                        let mut state = 0x1357u32
                            ^ (u32::from(precision) << 1)
                            ^ (u32::from(pt) << 8)
                            ^ (u32::from(predictor) << 12)
                            ^ (ri as u32);
                        let mut samples = vec![0u16; width * height];
                        for s in samples.iter_mut() {
                            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                            let recon = (state >> 8) % modulo; // 0 .. 2^(P-Pt)-1
                            *s = (recon << pt) as u16; // stored value
                        }
                        let stream =
                            encode_lj92(&samples, width, height, precision, predictor, pt, ri);
                        let mut out = vec![0u16; width * height];
                        let frame = decode_into(&stream, &mut out).unwrap_or_else(|e| {
                            panic!("decode P={precision} Pt={pt} pred={predictor} ri={ri}: {e}")
                        });
                        assert_eq!(
                            out, samples,
                            "round-trip P={precision} Pt={pt} pred={predictor} ri={ri}"
                        );
                        assert_eq!(frame.predictor, predictor);
                        assert_eq!(frame.point_transform, pt);
                        assert_eq!(frame.restart_interval as usize, ri);
                    }
                }
            }
        }
    }

    #[test]
    fn round_trip_red_proof_a_perturbed_predictor_breaks_the_round_trip() {
        // oracle-must-be-shown-red: a decoder with ONE predictor formula altered
        // (predictor 4: Ra+Rb-Rc → Ra+Rb+Rc) must break the round-trip, with the
        // honest control green. Samples are in [1, 2^P) so every Rc is non-zero
        // and the perturbation provably moves the first interior sample.
        let cols = 4usize;
        let rows = 3usize;
        let precision = 12u8;
        let pt = 0u8;
        let predictor = 4u8;
        let max: u32 = 1u32 << precision; // Pt == 0, so stored == reconstructed
        let mut state = 0xABCDu32;
        let mut samples = vec![0u16; cols * rows];
        for s in samples.iter_mut() {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            *s = (((state >> 13) % (max - 1)) + 1) as u16; // 1 ..= 2^P - 1
        }
        let stream = encode_lj92(&samples, cols, rows, precision, predictor, pt, 0);

        // Honest control: the real decoder round-trips bit-exactly.
        let mut honest = vec![0u16; cols * rows];
        let frame = decode_into(&stream, &mut honest).unwrap();
        assert_eq!(honest, samples, "honest control must round-trip");
        assert_eq!(frame.predictor, 4);

        // The independent reference with the SAME predictor agrees — this ties
        // the reference driver to production so the RED below is the mutation.
        let mut reference = vec![0u16; cols * rows];
        reference_decode(&stream, &mut reference, &honest_predict);
        assert_eq!(
            reference, samples,
            "independent honest reference must agree"
        );

        // RED: perturb predictor 4 to Ra+Rb+Rc. The round-trip now FAILS.
        let mutant = |sel: u8, ra: i32, rb: i32, rc: i32| -> i32 {
            if sel == 4 {
                ra + rb + rc
            } else {
                honest_predict(sel, ra, rb, rc)
            }
        };
        let mut mutated = vec![0u16; cols * rows];
        reference_decode(&stream, &mut mutated, &mutant);
        assert_ne!(
            mutated, samples,
            "a perturbed predictor MUST break the round-trip (oracle-must-be-shown-red)"
        );
    }

    #[test]
    fn wrong_out_length_is_a_typed_error() {
        let samples = [10u16, 20, 30, 40, 50, 60]; // 3x2
        let stream = encode_lj92(&samples, 3, 2, 8, 1, 0, 0);

        let mut too_short = [0u16; 5];
        assert!(matches!(
            decode_into(&stream, &mut too_short),
            Err(Error::LjpegPlaneWrongLength {
                expected: 6,
                got: 5
            })
        ));

        let mut too_long = [0u16; 7];
        assert!(matches!(
            decode_into(&stream, &mut too_long),
            Err(Error::LjpegPlaneWrongLength {
                expected: 6,
                got: 7
            })
        ));

        // The exact length decodes cleanly.
        let mut exact = [0u16; 6];
        assert!(decode_into(&stream, &mut exact).is_ok());
        assert_eq!(exact, samples);

        // reconstruct itself refuses a mismatched buffer without reading the
        // scan — a typed error, never a panic.
        let frame = Frame {
            precision: 8,
            lines: 2,
            samples_per_line: 3,
            point_transform: 0,
            predictor: 1,
            restart_interval: 0,
            components: 1,
        };
        let (bits, huffval) = flat_table_bytes();
        let table = HuffTable::build(&bits, huffval).unwrap();
        let entropy = encode_scan(&[0, 0, 0, 0, 0, 0], 0);
        let mut reader = ScanReader::new(&entropy);
        let mut wrong = [0u16; 1];
        assert!(matches!(
            reconstruct(&frame, &table, &mut reader, &mut wrong),
            Err(Error::LjpegPlaneWrongLength {
                expected: 6,
                got: 1
            })
        ));
    }

    // ══ SPEC-038: panic-free replay over the fuzz surface ═════════════════════
    //
    // The libFuzzer run itself is manual (`cargo +nightly fuzz run ljpeg`, see
    // DEC-036 and the target's header); `just test` carries the panic-free
    // guarantee as these two in-crate UNIT tests. They reach `pub(crate)
    // decode_into` directly — NOT through the `fuzzing`-feature `__fuzz_ljpeg`
    // entry — so the guarantee holds regardless of that feature.

    /// Decode a seed into a dimension-bounded destination, mirroring
    /// `__fuzz_ljpeg` (`src/lib.rs`): parse the header to learn the plane size,
    /// cap it, allocate, and decode. A rejected header is itself a typed error
    /// — a "return", which is all the guarantee asks.
    fn decode_seed_bounded(data: &[u8]) -> Result<(), Error> {
        const MAX_PIXELS: usize = 4_000_000;
        let (frame, _table, _offset) = parse_headers(data)?;
        // Size the plane by `Nf · X · Y` so a two-component seed reaches the
        // decode path rather than tripping the length check (SPEC-046).
        let pixels = usize::from(frame.components)
            * usize::from(frame.lines)
            * usize::from(frame.samples_per_line);
        let len = pixels.min(MAX_PIXELS);
        let mut out = vec![0u16; len];
        decode_into(data, &mut out).map(|_| ())
    }

    #[test]
    fn fuzz_seed_corpus_decodes_without_panic() {
        use std::path::PathBuf;

        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fuzz")
            .join("seeds")
            .join("ljpeg");
        let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| {
            panic!(
                "read {}: {e} — run `cargo run --example fuzz-seeds`",
                dir.display()
            )
        });

        let mut count = 0usize;
        let mut refused_seen = false;
        for entry in entries {
            let path = entry.unwrap().path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !path.is_file() || name.starts_with('.') {
                continue;
            }
            let bytes = std::fs::read(&path).unwrap();
            // The guarantee is "returns, never panics" — a panic here fails the
            // test. Valid seeds decode to `Ok`, hostile ones to a typed `Error`.
            let result = decode_seed_bounded(&bytes);
            // SPEC-115: every `valid-*` seed decodes, and the mid-row restart
            // seed is refused with its own variant (DEC-096).
            if name.starts_with("valid-") {
                assert!(result.is_ok(), "{name}: {result:?}");
            }
            if name.starts_with("restart-not-whole-rows") {
                refused_seen = true;
                assert!(
                    matches!(
                        result,
                        Err(Error::LjpegRestartIntervalNotWholeRows {
                            restart_interval: 6,
                            mcus_per_row: 4,
                        })
                    ),
                    "{name}: {result:?}"
                );
            }
            count += 1;
        }
        assert!(
            refused_seen,
            "restart-not-whole-rows is missing — run `cargo run --example fuzz-seeds`"
        );

        assert!(
            count > 0,
            "no seeds in {} — run `cargo run --example fuzz-seeds` (the seed-gen must have run)",
            dir.display()
        );
    }

    #[test]
    fn hostile_bitstreams_are_typed_errors_not_panics() {
        // A table of crafted inputs, each asserted to be a typed Error through
        // the full `decode_into` pipeline — never a panic (a panic fails the
        // test). Where the dimensions parse, the destination is the exact
        // length, so the error is the hostile shape's own, not a length
        // mismatch.

        // Empty input — no SOI.
        let mut out = [0u16; 1];
        assert!(matches!(
            decode_into(&[], &mut out),
            Err(Error::LjpegMissingMarker { marker: MARKER_SOI })
        ));

        // A valid header then a truncated scan — the 16-sample scan runs out
        // after one entropy byte.
        let (bits, huffval) = flat_table_bytes();
        let mut truncated = vec![0xFF, MARKER_SOI];
        truncated.extend(sof3_segment(8, 4, 4));
        truncated.extend(dht_segment(0, &bits, &huffval));
        truncated.extend(sos_segment(1, 0, 0));
        truncated.push(0x00);
        let mut out_trunc = [0u16; 16];
        assert!(matches!(
            decode_into(&truncated, &mut out_trunc),
            Err(Error::Truncated { .. })
        ));

        // A SOF3 frame with Nf = 3.
        let mut nf3 = vec![0xFF, MARKER_SOI, 0xFF, MARKER_SOF3];
        nf3.extend_from_slice(&17u16.to_be_bytes()); // Lf = 8 + 3*3
        nf3.push(0x08);
        nf3.extend_from_slice(&2u16.to_be_bytes());
        nf3.extend_from_slice(&2u16.to_be_bytes());
        nf3.push(0x03); // Nf = 3
        nf3.extend_from_slice(&[0x00, 0x11, 0x00, 0x01, 0x11, 0x00, 0x02, 0x11, 0x00]);
        let mut out_nf3 = [0u16; 1];
        assert!(matches!(
            decode_into(&nf3, &mut out_nf3),
            Err(Error::LjpegUnsupportedComponentCount { nf: 3 })
        ));

        // A DHT whose BITS over-subscribe the code space — three 1-bit codes.
        let mut oversub = vec![0xFF, MARKER_SOI];
        oversub.extend(sof3_segment(8, 2, 2));
        let oversub_bits = [3u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        oversub.extend(dht_segment(0, &oversub_bits, &[1u8, 2, 3]));
        let mut out_ov = [0u16; 1];
        assert!(matches!(
            decode_into(&oversub, &mut out_ov),
            Err(Error::LjpegInvalidHuffmanTable)
        ));

        // A forged 65535 x 65535 frame — the dimensions parse, but reconstruct
        // refuses the length against a real buffer before reading the scan
        // (nothing allocates the forged plane).
        let mut huge = vec![0xFF, MARKER_SOI];
        huge.extend(sof3_segment(8, 65535, 65535));
        huge.extend(dht_segment(0, &bits, &huffval));
        huge.extend(sos_segment(1, 0, 0));
        huge.push(0x00);
        let mut out_small = [0u16; 4];
        assert!(matches!(
            decode_into(&huge, &mut out_small),
            Err(Error::LjpegPlaneWrongLength { .. })
        ));

        // A wrong RSTm — a valid restart stream whose RST0 marker is bumped to
        // RST1. The only `FF D0` in the stream is the restart marker (the header
        // markers are D8/C3/C4/DD/DA, EOI is FF D9; entropy `FF` bytes are always
        // stuffed `FF 00`), so this rewrite hits exactly it.
        let samples = [10u16, 20, 30, 40]; // 2x2
        let mut wrong_rst = encode_lj92(&samples, 2, 2, 8, 1, 0, 2);
        for i in 0..wrong_rst.len().saturating_sub(1) {
            if wrong_rst[i] == 0xFF && wrong_rst[i + 1] == MARKER_RST0 {
                wrong_rst[i + 1] = 0xD1;
                break;
            }
        }
        let mut out_rst = [0u16; 4];
        assert!(matches!(
            decode_into(&wrong_rst, &mut out_rst),
            Err(Error::LjpegUnexpectedMarker { .. })
        ));
    }

    // ══ SPEC-046: two-component (Nf=2) column-interleave decode ════════════
    //
    // Tier-A only (hand-built two-component SOF-3 via `encode_lj92_two_component`;
    // no corpus). The analytic round-trip proves the decode is self-consistent
    // and per-component prediction is correct, but it CANNOT confirm the
    // real-file column-interleave MAPPING — encode and decode share the
    // convention (`shared-path-oracle-tautology`). SPEC-044's `dnglab
    // --raw-checksum` oracle pins the exact component order + column phase on
    // the two real files.

    /// An INDEPENDENT two-component reconstruction driver (its own MCU loop, not
    /// production's), parameterised by a predictor function and a
    /// `swap_components` flag. With `honest_predict` and `swap=false` it must
    /// agree with `decode_into`; a perturbed predictor, or writing the two
    /// components to swapped column phases, makes it diverge — those are the
    /// red-proof. Each component predicts only from its own stored-column
    /// neighbours (two output columns back, one plane row back), so swapping the
    /// write phase is a pure relabelling that yields the per-MCU-swapped plane.
    fn reference_decode_two_component(
        data: &[u8],
        out: &mut [u16],
        predict_fn: &dyn Fn(u8, i32, i32, i32) -> i32,
        swap_components: bool,
    ) {
        let (frame, tables, offset) = parse_headers(data).unwrap();
        assert_eq!(frame.components, 2);
        let table0 = &tables[0];
        let table1 = &tables[1];
        let mut reader = ScanReader::new(&data[offset..]);
        let x = frame.samples_per_line as usize;
        let height = frame.lines as usize;
        let plane_width = x * 2;
        assert_eq!(out.len(), plane_width * height);
        let pt = frame.point_transform;
        let initial = {
            let e = frame.precision as i32 - pt as i32 - 1;
            if e < 0 {
                0
            } else {
                1i32 << e
            }
        };
        let ri = frame.restart_interval as usize;
        let sel = frame.predictor;

        let nb = |out: &[u16], slot: usize, back: usize| -> i32 {
            match slot.checked_sub(back) {
                Some(j) => out[j] as i32,
                None => 0,
            }
        };
        // `first_line`: the first row of the scan or of an interval (Ra).
        let px_of =
            |out: &[u16], slot: usize, is_start: bool, first_line: bool, xcol: usize| -> i32 {
                if is_start {
                    initial
                } else if first_line {
                    nb(out, slot, 2)
                } else if xcol == 0 {
                    nb(out, slot, plane_width)
                } else {
                    predict_fn(
                        sel,
                        nb(out, slot, 2),
                        nb(out, slot, plane_width),
                        nb(out, slot, plane_width + 2),
                    )
                }
            };

        let mut idx = 0usize;
        let mut count = 0usize;
        for _row in 0..height {
            for xcol in 0..x {
                if ri > 0 && count == ri {
                    reader.restart().unwrap();
                    count = 0;
                }
                let is_start = count == 0;
                let first_line = count < x;
                // Scan order is always comp0 then comp1; only the WRITE phase
                // and the neighbour reads swap.
                let d0 = reader.decode_difference(table0).unwrap();
                let d1 = reader.decode_difference(table1).unwrap();
                let pos0 = idx + usize::from(swap_components);
                let pos1 = idx + usize::from(!swap_components);
                let px0 = px_of(out, pos0, is_start, first_line, xcol);
                out[pos0] = ((px0 + d0) & 0xFFFF) as u16;
                let px1 = px_of(out, pos1, is_start, first_line, xcol);
                out[pos1] = ((px1 + d1) & 0xFFFF) as u16;
                idx += 2;
                count += 1;
            }
        }
        if pt > 0 {
            let factor = 1u16 << pt;
            for s in out.iter_mut() {
                *s = s.wrapping_mul(factor);
            }
        }
    }

    #[test]
    fn two_component_interleaved_decodes_bit_exact() {
        // A known 2·X × Y monochrome plane (comp0 = even columns, comp1 = odd)
        // encoded as a two-component interleaved SOF-3 scan, decoded, and
        // compared bit-for-bit. At P=12 (Leica Typ246) and P=14 (Pentax K3III);
        // predictor 1 (both held files) plus two interior predictors (4, 6) to
        // exercise the per-component Ra/Rb/Rc neighbour math; with and without a
        // per-MCU restart interval.
        let x = 3usize; // per component
        let rows = 3usize;
        let plane_width = x * 2;
        for &precision in &[12u8, 14] {
            let modulo: u32 = 1u32 << precision;
            for &predictor in &[1u8, 4, 6] {
                for &ri in &[0usize, x] {
                    let mut state = 0x2468u32
                        ^ (u32::from(precision) << 3)
                        ^ (u32::from(predictor) << 10)
                        ^ (ri as u32);
                    let mut samples = vec![0u16; plane_width * rows];
                    for s in samples.iter_mut() {
                        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                        *s = ((state >> 9) % modulo) as u16;
                    }
                    let stream =
                        encode_lj92_two_component(&samples, x, rows, precision, predictor, 0, ri);
                    let mut out = vec![0u16; plane_width * rows];
                    let frame = decode_into(&stream, &mut out).unwrap_or_else(|e| {
                        panic!("decode Nf=2 P={precision} pred={predictor} ri={ri}: {e}")
                    });
                    assert_eq!(
                        frame.components, 2,
                        "P={precision} pred={predictor} ri={ri}"
                    );
                    assert_eq!(frame.precision, precision);
                    assert_eq!(frame.samples_per_line as usize, x);
                    assert_eq!(frame.lines as usize, rows);
                    assert_eq!(frame.restart_interval as usize, ri);
                    assert_eq!(
                        out, samples,
                        "two-component round-trip must be bit-exact (P={precision} pred={predictor} ri={ri})"
                    );
                }
            }
        }
    }

    #[test]
    fn two_component_round_trip_red_on_perturbed_predictor() {
        // oracle-must-be-shown-red for the two-component path. Three mutations
        // each break the round-trip while the honest control stays green:
        //   (a) a perturbed predictor, (b) swapping which column phase each
        //   component is written to, (c) a mutated DC Huffman table.
        let x = 3usize;
        let rows = 3usize;
        let plane_width = x * 2;
        let precision = 12u8;
        let max: u32 = 1u32 << precision;
        // Values in [1, 2^P) so every Rc is non-zero and the predictor
        // perturbation provably moves an interior sample.
        let mut state = 0xBEEFu32;
        let mut samples = vec![0u16; plane_width * rows];
        for s in samples.iter_mut() {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            *s = (((state >> 11) % (max - 1)) + 1) as u16;
        }
        let stream = encode_lj92_two_component(&samples, x, rows, precision, 4, 0, 0);

        // Honest control: production decodes bit-exactly.
        let mut honest = vec![0u16; plane_width * rows];
        let frame = decode_into(&stream, &mut honest).unwrap();
        assert_eq!(frame.components, 2);
        assert_eq!(honest, samples, "honest control must round-trip");

        // The independent reference (honest predictor, no swap) agrees — ties
        // the reference driver to production so the REDs below are the mutations.
        let mut reference = vec![0u16; plane_width * rows];
        reference_decode_two_component(&stream, &mut reference, &honest_predict, false);
        assert_eq!(
            reference, samples,
            "independent honest reference must agree"
        );

        // (a) RED — perturb predictor 4 to Ra+Rb+Rc.
        let mutant = |sel: u8, ra: i32, rb: i32, rc: i32| -> i32 {
            if sel == 4 {
                ra + rb + rc
            } else {
                honest_predict(sel, ra, rb, rc)
            }
        };
        let mut mutated = vec![0u16; plane_width * rows];
        reference_decode_two_component(&stream, &mut mutated, &mutant, false);
        assert_ne!(
            mutated, samples,
            "a perturbed predictor MUST break the round-trip"
        );

        // (b) RED — swap the two components' column phases. The result is the
        // per-MCU-swapped plane, which differs from the original.
        let mut swapped_expected = vec![0u16; plane_width * rows];
        for mcu in 0..(x * rows) {
            swapped_expected[mcu * 2] = samples[mcu * 2 + 1];
            swapped_expected[mcu * 2 + 1] = samples[mcu * 2];
        }
        assert_ne!(
            swapped_expected, samples,
            "test premise: comp0 and comp1 differ somewhere"
        );
        let mut swapped = vec![0u16; plane_width * rows];
        reference_decode_two_component(&stream, &mut swapped, &honest_predict, true);
        assert_eq!(
            swapped, swapped_expected,
            "swapping the write phase yields the swapped plane"
        );
        assert_ne!(
            swapped, samples,
            "swapping component order MUST break the round-trip"
        );

        // (c) RED — mutate the DC Huffman table so categories 1 and 2 are
        // swapped. A deterministic X=2, Y=1 probe whose diffs are [0,0,1,2]
        // (comp0: initial 2048 then Ra+1; comp1: initial 2048 then Ra+2).
        let probe = [2048u16, 2048, 2049, 2050]; // out[0..4]: c0_0 c1_0 c0_1 c1_1
        let probe_stream = encode_lj92_two_component(&probe, 2, 1, 12, 1, 0, 0);
        let mut probe_out = [0u16; 4];
        assert_eq!(
            decode_into(&probe_stream, &mut probe_out)
                .unwrap()
                .components,
            2
        );
        assert_eq!(probe_out, probe, "probe honest control");
        let mut mutated_table = probe_stream.clone();
        let dht = mutated_table
            .windows(2)
            .position(|w| w == [0xFF, MARKER_DHT])
            .unwrap();
        // DHT: FF C4 | Lh(2) | Tc/Th(1) | BITS(16) | HUFFVAL... — symbols start
        // at dht + 2 + 2 + 1 + 16 = dht + 21.
        let huffval = dht + 21;
        mutated_table.swap(huffval + 1, huffval + 2); // symbols 1 <-> 2
        let mut mut_out = [0u16; 4];
        let diverged = match decode_into(&mutated_table, &mut mut_out) {
            Ok(_) => mut_out != probe,
            Err(_) => true,
        };
        assert!(
            diverged,
            "a mutated Huffman table MUST break the round-trip"
        );
    }

    #[test]
    fn single_component_decode_unchanged() {
        // Characterization: the Nf=1 path still decodes identically after the
        // two-component extension. A fixed plane encoded with the unchanged
        // single-component encoder decodes to exactly those samples, and the
        // frame reports one component.
        let samples = [100u16, 110, 120, 130]; // 2x2, P=8, predictor 1
        let stream = encode_lj92(&samples, 2, 2, 8, 1, 0, 0);
        let mut out = [0u16; 4];
        let frame = decode_into(&stream, &mut out).unwrap();
        assert_eq!(frame.components, 1, "Nf=1 header must report one component");
        assert_eq!(out, samples, "single-component decode must be unchanged");

        // A wider spot check through the same dispatch (P=12, predictor 2).
        let wider = [10u16, 4095, 2000, 7, 1234, 4094]; // 3x2
        let s2 = encode_lj92(&wider, 3, 2, 12, 2, 0, 0);
        let mut o2 = [0u16; 6];
        let f2 = decode_into(&s2, &mut o2).unwrap();
        assert_eq!(f2.components, 1);
        assert_eq!(o2, wider);
    }

    #[test]
    fn nf_three_still_unsupported() {
        // A SOF3 frame with Nf=3 (Bayer/CFA colour) stays rejected (DEC-037).
        let mut data = vec![0xFF, MARKER_SOI, 0xFF, MARKER_SOF3];
        data.extend_from_slice(&17u16.to_be_bytes()); // Lf = 8 + 3*3
        data.push(0x08); // P
        data.extend_from_slice(&2u16.to_be_bytes()); // Y
        data.extend_from_slice(&2u16.to_be_bytes()); // X
        data.push(0x03); // Nf = 3
        data.extend_from_slice(&[0x00, 0x11, 0x00, 0x01, 0x11, 0x00, 0x02, 0x11, 0x00]);
        assert!(matches!(
            parse_headers(&data),
            Err(Error::LjpegUnsupportedComponentCount { nf: 3 })
        ));
        let mut out = [0u16; 4];
        assert!(matches!(
            decode_into(&data, &mut out),
            Err(Error::LjpegUnsupportedComponentCount { nf: 3 })
        ));
    }

    #[test]
    fn two_component_wrong_out_length_is_typed_error() {
        // X=2, Y=2, Nf=2 → the de-interleaved plane is 2·2·2 = 8 samples.
        let samples = [10u16, 20, 30, 40, 50, 60, 70, 80];
        let stream = encode_lj92_two_component(&samples, 2, 2, 8, 1, 0, 0);

        let mut too_short = [0u16; 7];
        assert!(matches!(
            decode_into(&stream, &mut too_short),
            Err(Error::LjpegPlaneWrongLength {
                expected: 8,
                got: 7
            })
        ));
        let mut too_long = [0u16; 9];
        assert!(matches!(
            decode_into(&stream, &mut too_long),
            Err(Error::LjpegPlaneWrongLength {
                expected: 8,
                got: 9
            })
        ));
        // The exact `Nf · X · Y` length decodes cleanly.
        let mut exact = [0u16; 8];
        let frame = decode_into(&stream, &mut exact).unwrap();
        assert_eq!(frame.components, 2);
        assert_eq!(exact, samples);
    }

    #[test]
    fn two_component_truncated_scan_is_typed_error() {
        // A single-MCU two-component scan (X=1, Y=1). comp0's difference fills
        // exactly one entropy byte; truncating the scan to that one byte leaves
        // the decoder mid-second-component (comp1), which must return a typed
        // error, not panic. P=12, Pt=0, predictor 1 → both components use the
        // initial prediction 2048. comp0 = 2053 (diff 5, category 3 → one byte);
        // comp1 = 2055 (diff 7) begins in the next byte.
        let samples = [2053u16, 2055]; // out[0]=comp0, out[1]=comp1
        let stream = encode_lj92_two_component(&samples, 1, 1, 12, 1, 0, 0);
        let (_f, _t, offset) = parse_headers(&stream).unwrap();
        assert!(
            stream.len() > offset + 1,
            "the full scan has >1 entropy byte"
        );
        let truncated = &stream[..offset + 1]; // headers + exactly one entropy byte
        let mut out = [0u16; 2];
        let result = decode_into(truncated, &mut out);
        assert!(
            matches!(result, Err(Error::Truncated { .. })),
            "a scan truncated mid-second-component must be a typed error, got {result:?}"
        );
    }

    // ══ SPEC-044 / DEC-039: APPn / COM header segments are skipped ═════════
    //
    // Tier-A (hand-built, no corpus). The real Pentax K-3 III stream is
    // `SOI → SOF3 → DHT → APP0(len 60) → SOS`; these fixtures put the same
    // shape around the SPEC-046 two-component encoder. The real-file proof is
    // the tier-B `dnglab --raw-checksum` oracle in `tests/plane_oracle.rs`.

    /// A length-delimited marker segment `0xFF code | L | payload`, with
    /// `L = payload.len() + 2` (the length counts itself).
    fn marker_segment(code: u8, payload: &[u8]) -> Vec<u8> {
        let mut seg = vec![0xFF, code];
        seg.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
        seg.extend_from_slice(payload);
        seg
    }

    /// `stream` with `segment` spliced in immediately before its SOS marker —
    /// i.e. between DHT and SOS, where K3III carries its APP0. The SOS is found
    /// before the splice, so a payload containing `0xFF 0xDA` cannot confuse it.
    fn insert_before_sos(stream: &[u8], segment: &[u8]) -> Vec<u8> {
        let sos = stream
            .windows(2)
            .position(|w| w == [0xFF, MARKER_SOS])
            .expect("stream has an SOS marker");
        let mut out = stream[..sos].to_vec();
        out.extend_from_slice(segment);
        out.extend_from_slice(&stream[sos..]);
        out
    }

    /// A deterministic 2·X × Y plane at precision `p` for the APPn fixtures.
    fn appn_fixture_plane(x: usize, rows: usize, precision: u8) -> Vec<u16> {
        let modulo = 1u32 << precision;
        let mut state = 0x044u32;
        (0..x * 2 * rows)
            .map(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                ((state >> 9) % modulo) as u16
            })
            .collect()
    }

    /// Decode `stream` (two-component, `2·x·rows` samples) to a fresh plane.
    fn decode_plane(stream: &[u8], len: usize) -> Result<Vec<u16>, Error> {
        let mut out = vec![0u16; len];
        decode_into(stream, &mut out)?;
        Ok(out)
    }

    #[test]
    fn appn_segment_between_dht_and_sos_is_skipped() {
        // K3III's shape: P=14, predictor 1, Pt 0, two components, an APP0
        // between DHT and SOS. The payload deliberately contains `0xFF 0xDA`
        // (an SOS lookalike) and `0xFF 0x00`: a skip by declared length must
        // step over them, never interpret them.
        let (x, rows, precision) = (4usize, 3usize, 14u8);
        let samples = appn_fixture_plane(x, rows, precision);
        let clean = encode_lj92_two_component(&samples, x, rows, precision, 1, 0, 0);
        let mut payload = b"PENTAX \0".to_vec();
        payload.extend_from_slice(&[0xFF, MARKER_SOS, 0xFF, 0x00, 0x12]);
        payload.resize(58, 0xAB); // 58 + 2 = L 60, as on the real file
        let with_app0 = insert_before_sos(&clean, &marker_segment(MARKER_APP0, &payload));

        let len = samples.len();
        let base = decode_plane(&clean, len).unwrap();
        assert_eq!(base, samples, "segment-free frame decodes bit-exact");
        let got = decode_plane(&with_app0, len).unwrap();
        assert_eq!(got, base, "an APP0 between DHT and SOS must be skipped");

        // Every APPn (APP0..APP15), stacked, and an empty-payload one (L = 2).
        let mut stacked = clean.clone();
        for code in MARKER_APP0..=MARKER_APP15 {
            stacked = insert_before_sos(&stacked, &marker_segment(code, &[code, 0xFF]));
        }
        stacked = insert_before_sos(&stacked, &marker_segment(MARKER_APP0 + 1, &[]));
        assert_eq!(decode_plane(&stacked, len).unwrap(), base);

        // The returned entropy offset moves by exactly the segment length.
        let (_, _, off_clean) = parse_headers(&clean).unwrap();
        let (_, _, off_app) = parse_headers(&with_app0).unwrap();
        assert_eq!(off_app, off_clean + 2 + 60);
    }

    #[test]
    fn com_segment_is_skipped() {
        let (x, rows, precision) = (3usize, 2usize, 12u8);
        let samples = appn_fixture_plane(x, rows, precision);
        let clean = encode_lj92_two_component(&samples, x, rows, precision, 1, 0, 0);
        let com = marker_segment(MARKER_COM, b"irradiance SPEC-044 \xFF\xD9 comment");
        let with_com = insert_before_sos(&clean, &com);
        let len = samples.len();
        assert_eq!(decode_plane(&with_com, len).unwrap(), samples);

        // A COM right after SOI (before SOF3) is skipped too: the arm is
        // position-independent within the header marker sequence.
        let mut early = vec![0xFF, MARKER_SOI];
        early.extend_from_slice(&com);
        early.extend_from_slice(&clean[2..]);
        assert_eq!(decode_plane(&early, len).unwrap(), samples);
    }

    #[test]
    fn truncated_appn_length_is_a_typed_error_not_a_panic() {
        let samples = appn_fixture_plane(2, 2, 12);
        let clean = encode_lj92_two_component(&samples, 2, 2, 12, 1, 0, 0);
        let sos = clean
            .windows(2)
            .position(|w| w == [0xFF, MARKER_SOS])
            .unwrap();
        let head = &clean[..sos]; // SOI, SOF3, DHT

        // A declared length that runs past the end of the buffer.
        let mut past_end = head.to_vec();
        past_end.extend_from_slice(&[0xFF, MARKER_APP0, 0x00, 0xC8, 1, 2, 3]);
        assert!(matches!(
            parse_headers(&past_end),
            Err(Error::Truncated { .. })
        ));
        // The same, mid-stream in a full frame (L = 0xFFFF swallows the rest).
        let mut huge = head.to_vec();
        huge.extend_from_slice(&[0xFF, MARKER_COM, 0xFF, 0xFF]);
        huge.extend_from_slice(&clean[sos..]);
        let mut out = vec![0u16; samples.len()];
        assert!(matches!(
            decode_into(&huge, &mut out),
            Err(Error::Truncated { .. })
        ));
        // A length below 2 (it must count its own two bytes).
        for bad_len in [0u8, 1] {
            let mut short = head.to_vec();
            short.extend_from_slice(&[0xFF, MARKER_APP0 + 5, 0x00, bad_len]);
            short.extend_from_slice(&clean[sos..]);
            assert!(matches!(
                parse_headers(&short),
                Err(Error::Truncated { .. })
            ));
        }
        // The length field itself cut off after one byte, and absent.
        let mut half = head.to_vec();
        half.extend_from_slice(&[0xFF, MARKER_APP0, 0x00]);
        assert!(matches!(parse_headers(&half), Err(Error::Truncated { .. })));
        let mut none = head.to_vec();
        none.extend_from_slice(&[0xFF, MARKER_COM]);
        assert!(matches!(parse_headers(&none), Err(Error::Truncated { .. })));
        // A segment that ends exactly at EOF parses, then the missing SOS is
        // the typed error.
        let mut exact = head.to_vec();
        exact.extend_from_slice(&marker_segment(MARKER_APP0, &[9, 9]));
        assert!(parse_headers(&exact).is_err());
    }

    #[test]
    fn single_component_decode_unchanged_by_appn_arm() {
        // Characterization: a segment-free Nf=1 scan decodes exactly as shipped
        // (fixed plane, fixed stream), and its entropy offset is unchanged.
        let samples = [10u16, 4095, 2000, 7, 1234, 4094]; // 3x2, P=12
        let stream = encode_lj92(&samples, 3, 2, 12, 1, 0, 0);
        let (frame, _, offset) = parse_headers(&stream).unwrap();
        assert_eq!(frame.components, 1);
        // SOI(2) + SOF3 Nf=1 (2+11) + DHT (2+2+1+16+HUFFVAL) + SOS (2+8).
        let (_bits, huffval) = flat_table_bytes();
        assert_eq!(offset, 2 + 13 + (2 + 2 + 1 + 16 + huffval.len()) + 10);
        let mut out = [0u16; 6];
        decode_into(&stream, &mut out).unwrap();
        assert_eq!(out, samples);

        // And an APP0 in an Nf=1 stream is skipped to the same plane.
        let with_app = insert_before_sos(&stream, &marker_segment(MARKER_APP0, b"JFIF\0"));
        let mut out2 = [0u16; 6];
        decode_into(&with_app, &mut out2).unwrap();
        assert_eq!(out2, samples);
    }

    // ══ SPEC-045: header hardening (external 0.2.0 review §2.1 / §2.4) ═════
    //
    // Three T.81 conformance guards at parse level, each a typed error and
    // never a panic: `Pt < P` (H.1.2.1), DC-only tables in destinations 0..=3
    // (Annex H uses class-0 tables; B.2.4.2 bounds `Th`), and a redefined table
    // replacing the earlier one (B.2.4.2).

    /// A DHT segment with a caller-chosen raw `Tc/Th` byte, so a test can name
    /// a class or destination the normal helper would mask off.
    fn dht_segment_raw(tc_th: u8, bits: &[u8; 16], huffval: &[u8]) -> Vec<u8> {
        let lh = (2 + 1 + 16 + huffval.len()) as u16;
        let mut seg = vec![0xFF, MARKER_DHT];
        seg.extend_from_slice(&lh.to_be_bytes());
        seg.push(tc_th);
        seg.extend_from_slice(bits);
        seg.extend_from_slice(huffval);
        seg
    }

    /// SOI + SOF3 (P, 1x1) + one DHT (Th=0) + SOS with the given `Al`, then a
    /// one-byte scan and EOI.
    fn stream_with_point_transform(precision: u8, al: u8) -> Vec<u8> {
        let (bits, huffval) = minimal_table_bytes();
        let mut data = vec![0xFF, MARKER_SOI];
        data.extend(sof3_segment(precision, 1, 1));
        data.extend(dht_segment(0, &bits, &huffval));
        data.extend(sos_segment(1, al, 0));
        data.extend_from_slice(&[0x00, 0xFF, MARKER_EOI]);
        data
    }

    #[test]
    fn point_transform_at_or_above_precision_is_a_typed_error() {
        // Pt == P and Pt > P (up to the 4-bit field's maximum) are rejected at
        // parse time, by both parse_headers and the decode entry point.
        for &(precision, al) in &[(8u8, 8u8), (8, 15), (2, 2), (12, 12), (12, 13)] {
            let data = stream_with_point_transform(precision, al);
            let is_expected = |e: &Error| {
                matches!(
                    e,
                    Error::LjpegInvalidPointTransform { point_transform, precision: p }
                        if *point_transform == al && *p == precision
                )
            };
            let err = parse_headers(&data).err().unwrap();
            assert!(is_expected(&err), "P={precision} Pt={al}: got {err:?}");
            let mut out = [0u16; 1];
            let err = decode_into(&data, &mut out).err().unwrap();
            assert!(is_expected(&err), "P={precision} Pt={al}: got {err:?}");
        }
        // The boundary Pt = P - 1 is legal and still parses.
        for &(precision, al) in &[(8u8, 7u8), (2, 1), (16, 15)] {
            let data = stream_with_point_transform(precision, al);
            let (frame, _, _) = parse_headers(&data).unwrap();
            assert_eq!(frame.point_transform, al);
        }
        // And the shipped point-transform round-trip is untouched.
        let samples = [4u16, 8, 12, 4092]; // 2x2, P=12, Pt=2 (multiples of 4)
        let stream = encode_lj92(&samples, 2, 2, 12, 1, 2, 0);
        let mut out = [0u16; 4];
        decode_into(&stream, &mut out).unwrap();
        assert_eq!(out, samples);
    }

    #[test]
    fn dht_with_nonzero_class_or_bad_destination_is_a_typed_error() {
        let (bits, huffval) = minimal_table_bytes();
        // 0x10: AC class, Th 0. 0x13: AC class, Th 3. 0x04 / 0x0F: DC class,
        // destination past 3. 0xF0: a class beyond AC.
        for &tc_th in &[0x10u8, 0x13, 0x04, 0x0F, 0xF0] {
            let mut data = vec![0xFF, MARKER_SOI];
            data.extend(sof3_segment(8, 1, 1));
            data.extend(dht_segment_raw(tc_th, &bits, &huffval));
            data.extend(sos_segment(1, 0, 0));
            data.extend_from_slice(&[0x00, 0xFF, MARKER_EOI]);
            assert!(
                matches!(parse_headers(&data), Err(Error::LjpegInvalidHuffmanTable)),
                "Tc/Th byte {tc_th:#04x} must be rejected"
            );
        }
        // A rejected table in the middle of a multi-table segment is still
        // caught (the guard runs per table, not per segment).
        let mut data = vec![0xFF, MARKER_SOI];
        data.extend(sof3_segment(8, 1, 1));
        let mut seg = vec![0xFF, MARKER_DHT];
        let lh = (2 + 2 * (1 + 16 + huffval.len())) as u16;
        seg.extend_from_slice(&lh.to_be_bytes());
        seg.push(0x00);
        seg.extend_from_slice(&bits);
        seg.extend_from_slice(&huffval);
        seg.push(0x11);
        seg.extend_from_slice(&bits);
        seg.extend_from_slice(&huffval);
        data.extend(seg);
        assert!(matches!(
            parse_headers(&data),
            Err(Error::LjpegInvalidHuffmanTable)
        ));
        // Destination 3 is the highest legal one and still parses.
        let mut ok = vec![0xFF, MARKER_SOI];
        ok.extend(sof3_segment(8, 1, 1));
        ok.extend(dht_segment_raw(0x03, &bits, &huffval));
        ok.extend(sos_segment(1, 0, 3));
        ok.extend_from_slice(&[0x00, 0xFF, MARKER_EOI]);
        assert!(parse_headers(&ok).is_ok());
    }

    #[test]
    fn a_later_dht_with_the_same_th_replaces_the_earlier() {
        // A real stream from the encoder, with a BOGUS Th=0 table inserted
        // right after SOI — before the encoder's own (valid) Th=0 table. The
        // scan must decode with the later, valid table. With first-wins
        // resolution the bogus one-symbol table is used and the plane either
        // misdecodes or errors, which turns this test red.
        let samples = [100u16, 140, 90, 255, 0, 17]; // 3x2, P=8
        let stream = encode_lj92(&samples, 3, 2, 8, 1, 0, 0);
        let (bits, _) = minimal_table_bytes();
        let bogus = dht_segment(0, &bits, &[0x07]); // one 1-bit code -> category 7
        let mut data = stream[..2].to_vec(); // SOI
        data.extend(bogus);
        data.extend_from_slice(&stream[2..]);

        let mut out = [0u16; 6];
        decode_into(&data, &mut out).unwrap();
        assert_eq!(out, samples, "the later Th=0 table must win");

        // Repeated redefinitions keep only one table per destination.
        let (_frame, tables, _) = parse_headers(&data).unwrap();
        assert_eq!(tables.len(), 1);
    }

    #[test]
    fn single_table_and_shared_td_two_component_decode_unchanged() {
        // Characterization: the shipped single-table Nf=1 decode and the
        // shared-Td (both components select Td=0) Nf=2 decode are bit-exact
        // after the SPEC-045 header guards.
        let one = [10u16, 4095, 2000, 7, 1234, 4094]; // 3x2, P=12
        for &predictor in &[1u8, 2, 7] {
            let stream = encode_lj92(&one, 3, 2, 12, predictor, 0, 0);
            let mut out = [0u16; 6];
            let frame = decode_into(&stream, &mut out).unwrap();
            assert_eq!(frame.components, 1);
            assert_eq!(out, one, "Nf=1 predictor {predictor}");
        }

        // Nf=2, both components on Td=0 (the held files' shape), with and
        // without a restart interval.
        let x = 3usize;
        let rows = 2usize;
        let two: Vec<u16> = (0..(2 * x * rows) as u16)
            .map(|i| i.wrapping_mul(977) % 16384)
            .collect();
        for &ri in &[0usize, x] {
            let stream = encode_lj92_two_component(&two, x, rows, 14, 1, 0, ri);
            let mut out = vec![0u16; two.len()];
            let frame = decode_into(&stream, &mut out).unwrap();
            assert_eq!(frame.components, 2);
            assert_eq!(out, two, "Nf=2 shared Td=0, ri={ri}");
        }
    }

    #[test]
    fn two_component_restart_is_pinned() {
        // External review §2.3 (restart must reset BOTH components) is already
        // implemented by `reconstruct_two_component` (SPEC-046) and covered by
        // the `ri = x` case of `two_component_interleaved_decodes_bit_exact`.
        // This pins it at one and two MCU-rows with a predictor where left and
        // above differ, counting the RSTm markers, so a reset of only one
        // component, or a reset at the wrong MCU, breaks the round-trip. An
        // interval inside a row (1, 2 or 3 MCUs on x = 4) is refused
        // (SPEC-115, DEC-096).
        let x = 4usize;
        let rows = 3usize;
        let samples: Vec<u16> = (0..(2 * x * rows) as u32)
            .map(|i| (i.wrapping_mul(2_654_435_761) >> 18) as u16 % 4096)
            .collect();
        for &(ri, rst_want) in &[(4usize, 2usize), (8, 1)] {
            for predictor in [1u8, 7] {
                let stream = encode_lj92_two_component(&samples, x, rows, 12, predictor, 0, ri);
                let rst_count = stream
                    .windows(2)
                    .filter(|w| w[0] == 0xFF && (0xD0..=0xD7).contains(&w[1]))
                    .count();
                assert_eq!(rst_count, rst_want, "ri={ri}: RSTm markers");
                let mut out = vec![0u16; samples.len()];
                let frame = decode_into(&stream, &mut out).unwrap();
                assert_eq!(frame.restart_interval as usize, ri);
                assert_eq!(
                    out, samples,
                    "two-component restart at ri={ri} MCUs, predictor {predictor}"
                );
            }
        }
        // The same frame with a DRI inside a row: refused before any write.
        let stream = encode_lj92_two_component(&samples, x, rows, 12, 1, 0, x);
        let dri_at = stream
            .windows(2)
            .position(|w| w[0] == 0xFF && w[1] == MARKER_DRI)
            .expect("the stream has a DRI");
        for ri in [1u8, 2, 3] {
            let mut patched = stream.clone();
            patched[dri_at + 5] = ri;
            let mut out = vec![0xA5A5u16; samples.len()];
            let got = decode_into(&patched, &mut out);
            assert!(
                matches!(
                    got,
                    Err(Error::LjpegRestartIntervalNotWholeRows {
                        restart_interval,
                        mcus_per_row: 4,
                    }) if restart_interval == u16::from(ri)
                ),
                "ri={ri}: {got:?}"
            );
            assert!(out.iter().all(|&s| s == 0xA5A5), "ri={ri}: out written");
        }
    }

    // ── SPEC-058: the destination window (DEC-056) ────────────────────────
    //
    // The tile path reconstructs through a clipped, strided window; the strip
    // path through the dense window. These pin both against the dense decode
    // over every predictor, a point transform, restart intervals, and both
    // component counts — the parameters the writer-built tile fixtures (which
    // use predictor 1, Pt 0, no restarts) cannot reach.

    /// A [`WindowCase`] for every predictor,
    /// `Pt` in {0, 2}, restart interval of 0, one and two rows (`Nf = 1`: 0, 6,
    /// 12; `Nf = 2`, three MCUs per row: 0, 3, 6; `DEC-096`), `Nf` in {1, 2}. A 6 x 5 plane
    /// (Nf=2: three samples per component per line), 12-bit, with the low `Pt`
    /// bits clear so the round trip is exact.
    /// One window test case: `(stream, plane_width, height, samples, label)`.
    type WindowCase = (Vec<u8>, usize, usize, Vec<u16>, String);

    fn window_cases() -> Vec<WindowCase> {
        let (w, h, precision) = (6usize, 5usize, 12u8);
        let mut cases = Vec::new();
        for nf in [1u8, 2] {
            for predictor in 1u8..=7 {
                for pt in [0u8, 2] {
                    let restarts = if nf == 1 {
                        [0usize, 6, 12]
                    } else {
                        [0usize, 3, 6]
                    };
                    for restart in restarts {
                        let mask = !((1u16 << pt) - 1);
                        let samples: Vec<u16> = (0..w * h)
                            .map(|i| {
                                (((i as u32).wrapping_mul(2_654_435_761) >> 9) & 0x0FFF) as u16
                                    & mask
                            })
                            .collect();
                        let stream = if nf == 1 {
                            encode_lj92(&samples, w, h, precision, predictor, pt, restart)
                        } else {
                            encode_lj92_two_component(
                                &samples,
                                w / 2,
                                h,
                                precision,
                                predictor,
                                pt,
                                restart,
                            )
                        };
                        cases.push((
                            stream,
                            w,
                            h,
                            samples,
                            format!("Nf={nf} predictor {predictor} Pt={pt} restart {restart}"),
                        ));
                    }
                }
            }
        }
        cases
    }

    #[test]
    fn full_window_is_byte_identical_to_dense_decode() {
        for (stream, w, h, samples, label) in window_cases() {
            let mut dense = vec![0u16; w * h];
            decode_into(&stream, &mut dense).unwrap();
            assert_eq!(dense, samples, "{label}: dense round trip");

            let mut windowed = vec![0u16; w * h];
            decode_window_into(&stream, &mut windowed, Window::dense(w, h)).unwrap();
            assert_eq!(
                windowed, dense,
                "{label}: the dense window must equal the dense decode"
            );
        }
    }

    #[test]
    fn clipped_window_matches_dense_decode_prefix() {
        // Every visible width and height, at the origin and offset into a wider
        // plane: the window holds exactly the dense decode's top-left
        // `vw x vh` prefix, and not one other sample of `out` is touched.
        const SENTINEL: u16 = 0xFFFF; // above every 12-bit sample
        for (stream, w, h, samples, label) in window_cases() {
            for (x0, y0, extra) in [(0usize, 0usize, 0usize), (3, 2, 4)] {
                let stride = x0 + w + extra;
                let rows = y0 + h + 1;
                for vw in 1..=w {
                    for vh in 1..=h {
                        let mut out = vec![SENTINEL; stride * rows];
                        let win = Window {
                            stride,
                            x0,
                            y0,
                            visible_width: vw,
                            visible_height: vh,
                        };
                        decode_window_into(&stream, &mut out, win)
                            .unwrap_or_else(|e| panic!("{label} {vw}x{vh}@({x0},{y0}): {e}"));
                        for y in 0..rows {
                            for x in 0..stride {
                                let got = out[y * stride + x];
                                let inside = x >= x0 && x < x0 + vw && y >= y0 && y < y0 + vh;
                                let want = if inside {
                                    samples[(y - y0) * w + (x - x0)]
                                } else {
                                    SENTINEL
                                };
                                assert_eq!(
                                    got, want,
                                    "{label} window {vw}x{vh}@({x0},{y0}) stride {stride}: \
                                     plane ({x},{y})"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn clipped_window_stops_after_the_last_visible_row() {
        // The window decodes only its visible rows: a stream cut short right
        // after them still decodes, while the dense decode of the same bytes
        // is a typed truncation. Predictor 1, Nf=1, 8 x 6, 16-bit; the cut is
        // found by shortening the stream until the full decode fails but a
        // two-row window still succeeds.
        let (w, h) = (8usize, 6usize);
        let samples: Vec<u16> = (0..w * h).map(|i| (i as u16).wrapping_mul(9_973)).collect();
        let stream = encode_lj92(&samples, w, h, 16, 1, 0, 0);
        let win = Window {
            stride: w,
            x0: 0,
            y0: 0,
            visible_width: w,
            visible_height: 2,
        };
        let mut found = false;
        for cut in (0..stream.len()).rev() {
            let short = &stream[..cut];
            let mut dense = vec![0u16; w * h];
            let mut windowed = vec![0u16; w * h];
            if decode_into(short, &mut dense).is_err()
                && decode_window_into(short, &mut windowed, win).is_ok()
            {
                assert_eq!(&windowed[..2 * w], &samples[..2 * w]);
                found = true;
                break;
            }
        }
        assert!(
            found,
            "no cut decoded the visible rows but not the whole frame"
        );
    }

    #[test]
    fn a_window_that_does_not_fit_is_a_typed_error() {
        let (stream, w, h, _, _) = window_cases().remove(0);
        let ok = Window::dense(w, h);
        for (win, len, what) in [
            (
                Window {
                    visible_width: w + 1,
                    stride: w + 1,
                    ..ok
                },
                (w + 1) * h,
                "wider than the frame",
            ),
            (
                Window {
                    visible_height: h + 1,
                    ..ok
                },
                w * (h + 1),
                "taller than the frame",
            ),
            (
                Window { x0: 1, ..ok },
                w * h + 1,
                "right edge past the stride",
            ),
            (ok, w * h - 1, "last sample past out"),
            (
                Window {
                    y0: usize::MAX,
                    ..ok
                },
                w * h,
                "row index overflow",
            ),
        ] {
            let mut out = vec![0u16; len];
            let err = decode_window_into(&stream, &mut out, win).unwrap_err();
            assert!(
                matches!(err, Error::LjpegPlaneWrongLength { .. }),
                "{what}: got {err:?}"
            );
        }
    }

    // ══ SPEC-070: the buffered reader against today's bit-at-a-time reader ══
    //
    // DEC-065 replaces the one-byte, bit-at-a-time `ScanReader` with a buffered
    // reader and an 11-bit lookahead. The hard criterion is that every value
    // and every error is today's. No held file has a restart, a code longer
    // than 11 bits or `SSSS` 16, so these tests drive synthetic tables and
    // streams that do, and compare against `ReferenceReader`: today's reader
    // (main at 4e48521), copied verbatim below. It is the old-behaviour
    // reference, not a value oracle; it reads the same `HuffTable`'s
    // `mincode` / `maxcode` / `valptr` / `huffval`.

    /// Today's `ScanReader` (4e48521), verbatim apart from its name and
    /// visibility. Do not edit it to match a change in `ScanReader`: it is the
    /// behaviour the buffered reader must reproduce.
    struct ReferenceReader<'a> {
        data: &'a [u8],
        /// Next byte to fetch from `data`.
        byte_pos: usize,
        /// The current data byte (post-destuffing) being consumed.
        bit_buffer: u32,
        /// Bits still unconsumed in `bit_buffer`, from the MSB side (`0..=8`).
        bits_left: u32,
        /// The `m` of the next expected `RSTm` marker (`0..=7`, cycling).
        expected_rst: u8,
    }

    impl<'a> ReferenceReader<'a> {
        /// Create a reader over the entropy-coded bytes (the slice beginning at the
        /// offset [`parse_headers`] returns).
        fn new(entropy: &'a [u8]) -> ReferenceReader<'a> {
            ReferenceReader {
                data: entropy,
                byte_pos: 0,
                bit_buffer: 0,
                bits_left: 0,
                expected_rst: 0,
            }
        }

        /// Fetch the next entropy **data** byte, applying `0xFF 0x00` destuffing.
        ///
        /// # Errors
        ///
        /// [`Error::LjpegUnexpectedMarker`] if a real marker (`0xFF` + non-zero) is
        /// reached where a data byte was expected; [`Error::Truncated`] at EOF.
        fn fetch_byte(&mut self) -> Result<u8, Error> {
            let b = *self.data.get(self.byte_pos).ok_or(Error::Truncated {
                at: self.byte_pos,
                len: 1,
            })?;
            if b != 0xFF {
                self.byte_pos = self.byte_pos.checked_add(1).ok_or(Error::Truncated {
                    at: self.byte_pos,
                    len: 1,
                })?;
                return Ok(b);
            }
            // `0xFF`: inspect the following byte.
            let next_pos = self.byte_pos.checked_add(1).ok_or(Error::Truncated {
                at: self.byte_pos,
                len: 1,
            })?;
            let next = *self.data.get(next_pos).ok_or(Error::Truncated {
                at: next_pos,
                len: 1,
            })?;
            if next == 0x00 {
                // Stuffed: `0xFF 0x00` is a literal `0xFF` data byte.
                self.byte_pos = self.byte_pos.checked_add(2).ok_or(Error::Truncated {
                    at: self.byte_pos,
                    len: 2,
                })?;
                Ok(0xFF)
            } else {
                // A marker where entropy data was expected. `byte_pos` is left at
                // the `0xFF` so `restart` can find the marker.
                Err(Error::LjpegUnexpectedMarker { marker: next })
            }
        }

        /// Read one bit, MSB-first.
        fn read_bit(&mut self) -> Result<u32, Error> {
            if self.bits_left == 0 {
                self.bit_buffer = u32::from(self.fetch_byte()?);
                self.bits_left = 8;
            }
            // The next unconsumed bit is bit `bits_left - 1` (MSB-first).
            let shift = self.bits_left.checked_sub(1).ok_or(Error::Truncated {
                at: self.byte_pos,
                len: 1,
            })?;
            let bit = self
                .bit_buffer
                .checked_div(pow2(shift))
                .unwrap_or(0)
                .checked_rem(2)
                .unwrap_or(0);
            self.bits_left = shift;
            Ok(bit)
        }

        /// `RECEIVE(count)` (ITU-T T.81 Figure F.17): read `count` bits MSB-first
        /// into an unsigned magnitude. `count` is `0..=15` in use; the accumulator
        /// cannot overflow, and `unwrap_or` covers that structurally-unreachable
        /// case without a dead error arm (as `plane::BitReader` does).
        fn receive(&mut self, count: u32) -> Result<u32, Error> {
            let mut value: u32 = 0;
            let mut remaining = count;
            while remaining > 0 {
                let bit = self.read_bit()?;
                value = value
                    .checked_mul(2)
                    .and_then(|v| v.checked_add(bit))
                    .unwrap_or(value);
                remaining = remaining.saturating_sub(1);
            }
            Ok(value)
        }

        /// `DECODE` one Huffman symbol (ITU-T T.81 Figure F.16): read bits until the
        /// accumulated code lies within a code length's `[MINCODE, MAXCODE]`, then
        /// look the symbol up in `HUFFVAL`.
        ///
        /// # Errors
        ///
        /// [`Error::LjpegInvalidHuffmanTable`] if the code does not resolve within
        /// 16 bits; [`Error::LjpegUnexpectedMarker`]/[`Error::Truncated`] from the
        /// underlying bit reads.
        fn decode_symbol(&mut self, table: &HuffTable) -> Result<u8, Error> {
            // `code` accumulates at most 16 bits, so `code < 2^16` and never
            // overflows `i32`; `unwrap_or` covers the unreachable overflow.
            let mut code: i32 = i32::try_from(self.read_bit()?).unwrap_or(0);
            let mut l: usize = 1;
            loop {
                let idx = l.checked_sub(1).ok_or(Error::LjpegInvalidHuffmanTable)?;
                let maxc = *table
                    .maxcode
                    .get(idx)
                    .ok_or(Error::LjpegInvalidHuffmanTable)?;
                if maxc >= 0 && code <= maxc {
                    let minc = *table
                        .mincode
                        .get(idx)
                        .ok_or(Error::LjpegInvalidHuffmanTable)?;
                    let vp = *table
                        .valptr
                        .get(idx)
                        .ok_or(Error::LjpegInvalidHuffmanTable)?;
                    let offset = code
                        .checked_sub(minc)
                        .ok_or(Error::LjpegInvalidHuffmanTable)?;
                    let offset =
                        usize::try_from(offset).map_err(|_| Error::LjpegInvalidHuffmanTable)?;
                    let hidx = vp
                        .checked_add(offset)
                        .ok_or(Error::LjpegInvalidHuffmanTable)?;
                    return table
                        .huffval
                        .get(hidx)
                        .copied()
                        .ok_or(Error::LjpegInvalidHuffmanTable);
                }
                if l >= 16 {
                    // No code of any length `1..=16` matched — a corrupt table or
                    // bitstream (a code that overruns 16 bits).
                    return Err(Error::LjpegInvalidHuffmanTable);
                }
                let bit = i32::try_from(self.read_bit()?).unwrap_or(0);
                code = code
                    .checked_mul(2)
                    .and_then(|c| c.checked_add(bit))
                    .unwrap_or(code);
                l = l.checked_add(1).ok_or(Error::LjpegInvalidHuffmanTable)?;
            }
        }

        /// Given a magnitude category `ssss` (`0..=16`), read and sign-extend the
        /// difference (ITU-T T.81 Annex H.1.2.1): `0 → 0`; `16 → 32768` (no bits
        /// read); otherwise `RECEIVE(ssss)` then `EXTEND`.
        ///
        /// # Errors
        ///
        /// [`Error::LjpegInvalidHuffmanTable`] if `ssss > 16`; bit-read errors
        /// otherwise.
        fn receive_and_extend(&mut self, ssss: u32) -> Result<i32, Error> {
            match ssss {
                0 => Ok(0),
                16 => Ok(32768),
                1..=15 => {
                    let v = self.receive(ssss)?;
                    Ok(extend(v, ssss))
                }
                _ => Err(Error::LjpegInvalidHuffmanTable),
            }
        }

        /// Decode one sample's signed difference: `DECODE` the category, then
        /// `RECEIVE`+`EXTEND` it (ITU-T T.81 §F.2.2.1 / Annex H.1.2.1).
        ///
        /// This is the end of `SPEC-036`'s scope: the *difference*, not the
        /// reconstructed sample. Applying predictors, the initial prediction and
        /// the point transform to turn these into `u16` samples is `SPEC-037`.
        ///
        /// # Errors
        ///
        /// A typed [`Error`] on any malformed table, code, or truncated scan; never
        /// a panic.
        fn decode_difference(&mut self, table: &HuffTable) -> Result<i32, Error> {
            let ssss = self.decode_symbol(table)?;
            self.receive_and_extend(u32::from(ssss))
        }

        /// Byte-align and consume the next expected `RSTm` marker (ITU-T T.81
        /// B.2.1 / E.1.1). `SPEC-037` calls this at each restart interval; resetting
        /// the predictor afterwards is `SPEC-037`'s, not this method's.
        ///
        /// # Errors
        ///
        /// [`Error::LjpegUnexpectedMarker`] if the marker is absent or is not the
        /// next `RSTm` in the `D0..D7` cycle; [`Error::Truncated`] at EOF.
        fn restart(&mut self) -> Result<(), Error> {
            // Byte-align: discard any unconsumed bits of the current byte.
            self.bits_left = 0;

            let mut p = self.byte_pos;
            if !matches!(self.data.get(p), Some(&0xFF)) {
                return match self.data.get(p).copied() {
                    Some(byte) => Err(Error::LjpegUnexpectedMarker { marker: byte }),
                    None => Err(Error::Truncated { at: p, len: 1 }),
                };
            }
            while matches!(self.data.get(p), Some(&0xFF)) {
                p = p.checked_add(1).ok_or(Error::Truncated { at: p, len: 1 })?;
            }
            let code = *self.data.get(p).ok_or(Error::Truncated { at: p, len: 1 })?;
            let expected = MARKER_RST0
                .checked_add(self.expected_rst)
                .ok_or(Error::LjpegUnexpectedMarker { marker: code })?;
            if code != expected {
                return Err(Error::LjpegUnexpectedMarker { marker: code });
            }
            self.byte_pos = p.checked_add(1).ok_or(Error::Truncated { at: p, len: 1 })?;
            // Advance the restart counter, cycling 0..=7.
            self.expected_rst = self
                .expected_rst
                .checked_add(1)
                .unwrap_or(0)
                .checked_rem(8)
                .unwrap_or(0);
            Ok(())
        }
    }

    /// A small seeded PRNG (SplitMix64), so the differential is reproducible.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        /// Uniform in `0..n` (`n > 0`).
        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }

        fn chance(&mut self, one_in: u64) -> bool {
            self.below(one_in) == 0
        }
    }

    /// A random valid canonical DC table: `BITS` over lengths `1..=max_len`
    /// that never over-subscribe the code space, and a `HUFFVAL` drawn mostly
    /// from `0..=16` with about one symbol in twenty above 16 (valid in the
    /// table; decoding it is the error case). A quarter of the tables have
    /// codes of length exactly 16, and another quarter top out at 12–15, so the
    /// slow path sees codes longer than the 11-bit lookahead.
    fn random_table(rng: &mut Rng) -> ([u8; 16], Vec<u8>) {
        let max_len = match rng.below(4) {
            0 => 16,
            1 => 12 + rng.below(4),
            _ => 1 + rng.below(16),
        } as usize;
        let mut bits = [0u8; 16];
        // Codes still free at the current length.
        let mut avail: u64 = 2;
        let mut total: u64 = 0;
        for l in 1..=max_len {
            let cap = avail.min(if l == max_len { 12 } else { 4 });
            let mut take = rng.below(cap + 1);
            if l == max_len && take == 0 && avail > 0 {
                take = 1;
            }
            take = take.min(40 - total);
            bits[l - 1] = take as u8;
            total += take;
            avail = (avail - take) * 2;
        }
        if total == 0 {
            bits[0] = 1;
            total = 1;
        }
        let huffval = (0..total)
            .map(|_| {
                if rng.chance(20) {
                    17 + rng.below(239) as u8
                } else {
                    rng.below(17) as u8
                }
            })
            .collect();
        (bits, huffval)
    }

    /// The canonical `(code, length)` of each `HUFFVAL` index (Annex C).
    fn canonical_codes(bits: &[u8; 16]) -> Vec<(u32, u32)> {
        let mut codes = Vec::new();
        let mut code = 0u32;
        for (i, &count) in bits.iter().enumerate() {
            for _ in 0..count {
                codes.push((code, i as u32 + 1));
                code += 1;
            }
            code <<= 1;
        }
        codes
    }

    /// Encode `n` random symbols of the table `(bits, huffval)`: each code,
    /// then `SSSS` random extra bits for `SSSS` 1–15 (none for 0 and 16, and
    /// none for a symbol above 16, which ends a decode), `0xFF`-stuffed, with
    /// an `RSTm` marker every `ri` symbols. A symbol above 16 is chosen only
    /// rarely so most streams run to their end.
    ///
    /// With `junk`, some intervals also carry whole data bytes after their
    /// last symbol and before the marker, including a stuffed `0xFF 0x00`
    /// pair: `[x, FF, 00]`, `[FF, 00]` or `[FF, 00, x]`. The decoder has not
    /// read them when it restarts, so they are exactly the whole buffered
    /// bytes `restart` must give back, a stuffed pair as two source bytes. The
    /// marker check then fails on them with the error today's reader gives,
    /// whose `marker` field names the byte `restart` landed on.
    fn encode_random_stream(
        rng: &mut Rng,
        bits: &[u8; 16],
        huffval: &[u8],
        n: usize,
        ri: usize,
        junk: bool,
    ) -> Vec<u8> {
        let codes = canonical_codes(bits);
        let mut w = BitWriter::new();
        let mut rst: u8 = 0;
        for i in 0..n {
            if ri > 0 && i > 0 && i % ri == 0 {
                w.flush_to_byte();
                if junk && rng.chance(3) {
                    let x = rng.below(0xFF) as u8; // never 0xFF
                    match rng.below(3) {
                        0 => w.bytes.extend_from_slice(&[x, 0xFF, 0x00]),
                        1 => w.bytes.extend_from_slice(&[0xFF, 0x00]),
                        _ => w.bytes.extend_from_slice(&[0xFF, 0x00, x]),
                    }
                }
                w.emit_marker(MARKER_RST0 + rst);
                rst = (rst + 1) % 8;
            }
            let mut k = rng.below(huffval.len() as u64) as usize;
            if huffval[k] > 16 && !rng.chance(20) {
                // Prefer a decodable symbol when the table has one.
                if let Some(j) = huffval.iter().position(|&s| s <= 16) {
                    k = j;
                }
            }
            let (code, len) = codes[k];
            w.put_bits(code, len);
            let ssss = u32::from(huffval[k]);
            if (1..=15).contains(&ssss) {
                w.put_bits(rng.below(1 << ssss) as u32, ssss);
            }
        }
        w.flush_to_byte();
        w.bytes
    }

    /// Corrupted copies of `clean`, mutating only bytes at or after `from`:
    /// truncation (at every byte when the stream is short), single bit flips,
    /// an injected `0xFF`, an injected `RSTm` or other marker, a deleted
    /// marker, a trailing lone `0xFF`, and deleted bytes.
    fn corruptions(rng: &mut Rng, clean: &[u8], from: usize) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        let len = clean.len();
        let span = len - from;
        if span == 0 {
            out.push(clean.to_vec());
            return out;
        }
        let pos = |rng: &mut Rng| from + rng.below(span as u64) as usize;
        if span <= 40 {
            for cut in from..len {
                out.push(clean[..cut].to_vec());
            }
        } else {
            for _ in 0..8 {
                let cut = pos(rng);
                out.push(clean[..cut].to_vec());
            }
        }
        for _ in 0..4 {
            let mut c = clean.to_vec();
            let p = pos(rng);
            c[p] ^= 1 << rng.below(8);
            out.push(c);
        }
        for _ in 0..2 {
            let mut c = clean.to_vec();
            c.insert(pos(rng), 0xFF);
            out.push(c);
        }
        for _ in 0..2 {
            let mut c = clean.to_vec();
            let code = if rng.chance(2) {
                MARKER_RST0 + rng.below(8) as u8
            } else {
                1 + rng.below(0xFE) as u8
            };
            let p = pos(rng);
            c.splice(p..p, [0xFF, code]);
            out.push(c);
        }
        // Delete one marker (an `0xFF` followed by a non-zero, non-`0xFF` byte).
        let markers: Vec<usize> = (from..len.saturating_sub(1))
            .filter(|&i| clean[i] == 0xFF && clean[i + 1] != 0x00 && clean[i + 1] != 0xFF)
            .collect();
        if !markers.is_empty() {
            let m = markers[rng.below(markers.len() as u64) as usize];
            let mut c = clean.to_vec();
            c.drain(m..m + 2);
            out.push(c);
        }
        let mut c = clean.to_vec();
        c.push(0xFF);
        out.push(c);
        for _ in 0..2 {
            let mut c = clean.to_vec();
            let p = pos(rng);
            let n = (1 + rng.below(3) as usize).min(c.len() - p);
            c.drain(p..p + n);
            out.push(c);
        }
        out
    }

    /// The variant name of a `Result`'s error, or `Ok`, for the outcome counts.
    fn outcome<T>(r: &Result<T, Error>) -> String {
        match r {
            Ok(_) => "Ok".to_owned(),
            Err(e) => format!("{e:?}")
                .split([' ', '{', '('])
                .next()
                .unwrap_or("")
                .to_owned(),
        }
    }

    /// Drive the buffered `ScanReader` and the `ReferenceReader` over `data`
    /// with the same calls (`decode_difference` per symbol, `restart` every
    /// `ri` symbols), `steps` symbols in all, stopping at the first `Err`.
    /// Asserts each `Ok` value equal, the first `Err` equal (variant and
    /// fields, by `Debug`; `Error` has no `PartialEq`), and `byte_pos` equal
    /// after every successful `restart`. Returns the outcome.
    fn drive_both(table: &HuffTable, data: &[u8], ri: usize, steps: usize, what: &str) -> String {
        let mut new = ScanReader::new(data);
        let mut old = ReferenceReader::new(data);
        for i in 0..steps {
            if ri > 0 && i > 0 && i % ri == 0 {
                let a = new.restart();
                let b = old.restart();
                assert_eq!(
                    format!("{a:?}"),
                    format!("{b:?}"),
                    "{what}: restart before symbol {i}"
                );
                if a.is_err() {
                    return outcome(&a);
                }
                assert_eq!(
                    new.byte_pos, old.byte_pos,
                    "{what}: byte_pos after the restart before symbol {i}"
                );
            }
            let a = new.decode_difference(table);
            let b = old.decode_difference(table);
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "{what}: symbol {i}");
            if a.is_err() {
                return outcome(&a);
            }
        }
        "Ok".to_owned()
    }

    fn print_outcomes(
        test: &str,
        cases: usize,
        counts: &std::collections::BTreeMap<String, usize>,
    ) {
        println!("{test}: {cases} cases");
        for (k, v) in counts {
            println!("  {k}: {v}");
        }
    }

    /// AC2 (SPEC-070): on random canonical tables (codes up to 16 bits,
    /// `SSSS` 0–16 and above) and random streams with restart intervals 0, 1,
    /// 2, 3 and 7, clean and corrupted, the buffered reader returns every value
    /// and the first error exactly as today's bit-at-a-time reader does, and
    /// lands on the same `byte_pos` after every restart.
    #[test]
    fn buffered_reader_matches_the_bit_at_a_time_reader() {
        let mut rng = Rng(0x5EC0_0700_DEC0_0065);
        let mut counts = std::collections::BTreeMap::<String, usize>::new();
        let mut cases = 0usize;
        for t in 0..300 {
            let (bits, huffval) = random_table(&mut rng);
            let table = HuffTable::build(&bits, huffval.clone()).unwrap();
            for ri in [0usize, 1, 2, 3, 7] {
                let n = 1 + rng.below(24) as usize;
                let junk = rng.chance(2);
                let clean = encode_random_stream(&mut rng, &bits, &huffval, n, ri, junk);
                // Half the streams are driven for exactly their symbols, half
                // for three more, which reach the end-of-scan errors.
                let steps = if rng.chance(2) { n } else { n + 3 };
                let mut streams = vec![clean.clone()];
                streams.extend(corruptions(&mut rng, &clean, 0));
                for (s, data) in streams.iter().enumerate() {
                    let what = format!(
                        "table {t} ({bits:?}, {huffval:?}), ri {ri}, stream {s}: {data:02X?}"
                    );
                    let o = drive_both(&table, data, ri, steps, &what);
                    *counts.entry(o).or_default() += 1;
                    cases += 1;
                }
            }
        }
        print_outcomes(
            "buffered_reader_matches_the_bit_at_a_time_reader",
            cases,
            &counts,
        );
        assert!(cases >= 20_000, "only {cases} cases");
        for class in [
            "Ok",
            "Truncated",
            "LjpegUnexpectedMarker",
            "LjpegInvalidHuffmanTable",
        ] {
            assert!(
                counts.get(class).copied().unwrap_or(0) > 0,
                "outcome class {class} never reached: {counts:?}"
            );
        }
    }

    /// `decode_into`, but with the `ReferenceReader` in place of `ScanReader`:
    /// a test-local copy of `decode_into` → `reconstruct` → the dense
    /// `reconstruct_window` for a single-component frame, calling the same
    /// production `check_dense_length`, `check_window`, `initial_prediction`,
    /// `neighbour`, `predict` and `apply_point_transform`. Only the reader
    /// differs, so a difference in the `Result` or in `out` is the reader's.
    fn reference_reader_decode_into(data: &[u8], out: &mut [u16]) -> Result<Frame, Error> {
        let (frame, tables, offset) = parse_headers(data)?;
        let entropy = data
            .get(offset..)
            .ok_or(Error::Truncated { at: offset, len: 0 })?;
        let mut reader = ReferenceReader::new(entropy);
        assert_eq!(frame.components, 1, "the AC3 streams are single-component");
        let table = tables
            .first()
            .ok_or(Error::LjpegMissingMarker { marker: MARKER_DHT })?;
        let width = usize::from(frame.samples_per_line);
        let height = usize::from(frame.lines);
        check_dense_length(width, height, out.len())?;
        let win = Window::dense(width, height);
        check_window(&win, width, height, out.len())?;
        if width == 0 || height == 0 {
            return Ok(frame);
        }
        let initial = initial_prediction(&frame);
        let ri = usize::from(frame.restart_interval);
        let mut count = 0usize;
        for r in 0..height {
            for c in 0..width {
                if ri > 0 && count == ri {
                    reader.restart()?;
                    count = 0;
                }
                let diff = reader.decode_difference(table)?;
                let idx = r * width + c;
                // The first row of the scan or of an interval: Ra.
                let px = if count == 0 {
                    initial
                } else if count < width {
                    neighbour(out, idx, 1)
                } else if c == 0 {
                    neighbour(out, idx, width)
                } else {
                    let ra = neighbour(out, idx, 1);
                    let rb = neighbour(out, idx, width);
                    let rc = neighbour(out, idx, width + 1);
                    predict(frame.predictor, ra, rb, rc)
                };
                out[idx] = u16::try_from(px.wrapping_add(diff) & 0xFFFF).unwrap();
                count += 1;
            }
        }
        apply_point_transform(out, &win, frame.point_transform);
        Ok(frame)
    }

    /// AC3 (SPEC-070): `encode_lj92` streams over restart intervals of 0, 1, 2
    /// and 3 rows (`k × cols`, whole rows per SPEC-115 / `DEC-096`), precisions 2, 8, 12, 14 and 16, predictors 1–7, point
    /// transforms 0–2 and sizes from 1×1 up. The clean stream round-trips to
    /// its samples, and every corrupted copy (corrupted after the headers)
    /// gives the same `Result` and the same `out` contents as the same decode
    /// through the `ReferenceReader`.
    #[test]
    fn decode_into_is_unchanged_on_lj92_streams_with_restarts() {
        let mut rng = Rng(0xDEC0_0065_5EC0_0070);
        let mut counts = std::collections::BTreeMap::<String, usize>::new();
        let mut cases = 0usize;
        for k in [0usize, 1, 2, 3] {
            for precision in [2u8, 8, 12, 14, 16] {
                for predictor in 1u8..=7 {
                    for pt in 0u8..=2 {
                        if pt >= precision {
                            continue;
                        }
                        let cols = 1 + rng.below(9) as usize;
                        let rows = 1 + rng.below(7) as usize;
                        let ri = k * cols;
                        let range = 1u64 << (precision - pt);
                        let samples: Vec<u16> = (0..cols * rows)
                            .map(|_| (rng.below(range) as u16) << pt)
                            .collect();
                        let clean = encode_lj92(&samples, cols, rows, precision, predictor, pt, ri);
                        let mut out = vec![0u16; cols * rows];
                        decode_into(&clean, &mut out).unwrap();
                        assert_eq!(
                            out, samples,
                            "round trip: ri {ri}, P {precision}, Ss {predictor}, Pt {pt}"
                        );
                        let (_, _, offset) = parse_headers(&clean).unwrap();
                        for (s, data) in corruptions(&mut rng, &clean, offset).iter().enumerate() {
                            let mut a_out = vec![0xA5A5u16; cols * rows];
                            let mut b_out = a_out.clone();
                            let a = decode_into(data, &mut a_out);
                            let b = reference_reader_decode_into(data, &mut b_out);
                            let what = format!(
                                "ri {ri}, P {precision}, Ss {predictor}, Pt {pt}, \
                                 {cols}x{rows}, corruption {s}: {data:02X?}"
                            );
                            assert_eq!(format!("{a:?}"), format!("{b:?}"), "{what}");
                            assert_eq!(a_out, b_out, "{what}: out");
                            *counts.entry(outcome(&a)).or_default() += 1;
                            cases += 1;
                        }
                    }
                }
            }
        }
        print_outcomes(
            "decode_into_is_unchanged_on_lj92_streams_with_restarts",
            cases,
            &counts,
        );
        for class in ["Ok", "Truncated", "LjpegUnexpectedMarker"] {
            assert!(
                counts.get(class).copied().unwrap_or(0) > 0,
                "outcome class {class} never reached: {counts:?}"
            );
        }
    }

    // ══ SPEC-115: a restart interval's first row predicts from the left ════
    //
    // T.81 H.1.2.1: `Ra` "is used for the first line of samples at the start
    // of the scan and at the beginning of each restart interval". H.1.1: a
    // lossless restart interval "shall be an integer multiple of the number of
    // MCU in an MCU-row" (`DEC-096`). The two fixtures below were encoded BY
    // HAND from T.81 at SPEC-115's design (their own DHT tables per Annex C,
    // categories and magnitude bits per F.1.2.1 / Table F.1, 1-bit padding per
    // F.1.2.3, `RST0` between the intervals). No encoder in this crate built
    // them, and their expected samples were chosen first, with the differences
    // worked from them. Adobe `dng_validate` 1.7.1 decoded both to the expected
    // samples at design (a local cross-check only, never a test). Predictor 1
    // cannot see the rule (both readings use `Ra`), so both use 2 or 7.

    /// Fixture S: `Nf = 1`, 3 × 4, `P = 8`, predictor 2 (`Rb`), `Ri = 6` (two
    /// rows). DHT `BITS` 1,1,1,1, `HUFFVAL` 4,5,7,8: codes `0`→4, `10`→5,
    /// `110`→7, `1110`→8.
    ///
    /// - Interval 1 (rows 0–1), differences −28 +10 +10 −10 −15 +10:
    ///   `10 00011 | 0 1010 | 0 1010 | 0 0101 | 0 0000 | 0 1010`, 32 bits,
    ///   `86 A5 14 0A`, no pad.
    /// - Interval 2 (rows 2–3), differences −78 +10 +10 −10 −15 +130:
    ///   `110 0110001 | 0 1010 | 0 1010 | 0 0101 | 0 0000 | 1110 10000010`,
    ///   42 bits plus six 1-bits, `CC 54 A2 83 A0 BF`.
    const SPEC115_S: [u8; 70] = [
        0xFF, 0xD8, // SOI
        0xFF, 0xC3, 0x00, 0x0B, 0x08, 0x00, 0x04, 0x00, 0x03, 0x01, 0x01, 0x11, 0x00, // SOF3
        0xFF, 0xC4, 0x00, 0x17, 0x00, // DHT, Tc/Th 0
        0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, // BITS
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, //
        0x04, 0x05, 0x07, 0x08, // HUFFVAL
        0xFF, 0xDD, 0x00, 0x04, 0x00, 0x06, // DRI, Ri = 6
        0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x02, 0x00, 0x00, // SOS, Ss = 2
        0x86, 0xA5, 0x14, 0x0A, // interval 1
        0xFF, 0xD0, // RST0
        0xCC, 0x54, 0xA2, 0x83, 0xA0, 0xBF, // interval 2
        0xFF, 0xD9, // EOI
    ];
    /// Fixture S's samples, worked first; its differences follow from them.
    const SPEC115_S_SAMPLES: [u16; 12] = [100, 110, 120, 90, 95, 130, 50, 60, 70, 40, 45, 200];
    /// Fixture S's differences per T.81, by hand.
    const SPEC115_S_DIFFS: [i32; 12] = [-28, 10, 10, -10, -15, 10, -78, 10, 10, -10, -15, 130];
    /// Byte offset of the low byte of fixture S's `Ri` (the DRI segment).
    const SPEC115_S_RI_AT: usize = 45;

    /// Fixture T: `Nf = 2`, 2 MCUs × 4 rows (a 4 × 4 column-interleaved
    /// plane), `P = 8`, predictor 7, `Ri = 4` MCUs (two rows). Both components
    /// use `Td = 0`: `BITS` 1,1,1,1 and an unsorted `HUFFVAL` 4,5,3,7, codes
    /// `0`→4, `10`→5, `110`→3, `1110`→7.
    ///
    /// - Interval 1, differences (comp 0, comp 1 per MCU) −28 +72, +4 −10,
    ///   +20 −20, +18 −15: `10 00011 | 1110 1001000 | 110 100 | 0 0101 |
    ///   10 10100 | 10 01011 | 10 10010 | 0 0000`, `87 D2 34 2D 49 74 81`.
    /// - Interval 2, differences −68 +92, +10 −10, +4 −4, +13 −13:
    ///   `1110 0111011 | 1110 1011100 | 0 1010 | 0 0101 | 110 100 | 110 011 |
    ///   0 1101 | 0 0010`, `E7 7D 71 45 D3 36 8B`.
    const SPEC115_T: [u8; 79] = [
        0xFF, 0xD8, // SOI
        0xFF, 0xC3, 0x00, 0x0E, 0x08, 0x00, 0x04, 0x00, 0x02, 0x02, // SOF3, Nf = 2
        0x01, 0x11, 0x00, 0x02, 0x11, 0x00, //
        0xFF, 0xC4, 0x00, 0x17, 0x00, // DHT, Tc/Th 0
        0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, // BITS
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, //
        0x04, 0x05, 0x03, 0x07, // HUFFVAL
        0xFF, 0xDD, 0x00, 0x04, 0x00, 0x04, // DRI, Ri = 4
        0xFF, 0xDA, 0x00, 0x0A, 0x02, 0x01, 0x00, 0x02, 0x00, 0x07, 0x00, 0x00, // SOS, Ss = 7
        0x87, 0xD2, 0x34, 0x2D, 0x49, 0x74, 0x81, // interval 1
        0xFF, 0xD0, // RST0
        0xE7, 0x7D, 0x71, 0x45, 0xD3, 0x36, 0x8B, // interval 2
        0xFF, 0xD9, // EOI
    ];
    /// Fixture T's plane, worked first.
    const SPEC115_T_SAMPLES: [u16; 16] = [
        100, 200, 104, 190, //
        120, 180, 130, 170, //
        60, 220, 70, 210, //
        64, 216, 80, 200,
    ];
    /// Fixture T's differences in MCU order, by hand.
    const SPEC115_T_DIFFS: [i32; 16] = [
        -28, 72, 4, -10, 20, -20, 18, -15, //
        -68, 92, 10, -10, 4, -4, 13, -13,
    ];
    /// Byte offset of the low byte of fixture T's `Ri` (the DRI segment).
    const SPEC115_T_RI_AT: usize = 48;

    /// A 3 × 2 predictor-2 stream with `Ri = 2`, an interval that ends mid-row
    /// (T.81 forbids it). DHT `BITS` 0,3,1, `HUFFVAL` 1,2,3,4: `00`→1, `01`→2,
    /// `10`→3, `110`→4. Differences +10 +1 | +2 +3 | +4 +5:
    /// `110 1010 00 1` + pad (`D4 7F`), `01 10 01 11` (`67`),
    /// `10 100 10 101` + pad (`A5 7F`). Hand-encoded at design.
    const SPEC115_MID_ROW: [u8; 67] = [
        0xFF, 0xD8, // SOI
        0xFF, 0xC3, 0x00, 0x0B, 0x08, 0x00, 0x02, 0x00, 0x03, 0x01, 0x01, 0x11, 0x00, // SOF3
        0xFF, 0xC4, 0x00, 0x17, 0x00, // DHT
        0x00, 0x03, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, // BITS
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, //
        0x01, 0x02, 0x03, 0x04, // HUFFVAL
        0xFF, 0xDD, 0x00, 0x04, 0x00, 0x02, // DRI, Ri = 2
        0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x02, 0x00, 0x00, // SOS, Ss = 2
        0xD4, 0x7F, 0xFF, 0xD0, 0x67, 0xFF, 0xD1, 0xA5, 0x7F, // intervals, RST0, RST1
        0xFF, 0xD9, // EOI
    ];

    /// `want` equal to `got`, naming the first index that differs.
    fn spec115_assert_samples(got: &[u16], want: &[u16], label: &str) {
        assert_eq!(got.len(), want.len(), "{label}: length");
        if let Some(i) = (0..want.len()).find(|&i| got[i] != want[i]) {
            panic!(
                "{label}: index {i} is {} but T.81 gives {}; got {got:?}",
                got[i], want[i]
            );
        }
    }

    /// `data` with its `Ri` low byte at `at` replaced by `ri`.
    fn spec115_patch_ri(data: &[u8], at: usize, ri: u8) -> Vec<u8> {
        let mut patched = data.to_vec();
        assert_eq!(patched[at - 4], MARKER_DRI, "the patch must hit the DRI");
        patched[at] = ri;
        patched
    }

    #[test]
    fn restart_interval_first_row_predicts_from_the_left_one_component() {
        let mut out = [0u16; 12];
        let frame = decode_into(&SPEC115_S, &mut out).unwrap();
        assert_eq!(frame.restart_interval, 6);
        assert_eq!(frame.predictor, 2);
        spec115_assert_samples(&out, &SPEC115_S_SAMPLES, "fixture S, dense");
    }

    #[test]
    fn restart_interval_first_row_predicts_from_the_left_two_components() {
        let mut out = [0u16; 16];
        let frame = decode_into(&SPEC115_T, &mut out).unwrap();
        assert_eq!(frame.restart_interval, 4);
        assert_eq!(frame.components, 2);
        assert_eq!(frame.predictor, 7);
        spec115_assert_samples(&out, &SPEC115_T_SAMPLES, "fixture T, dense");
    }

    /// One window case: (stream, frame plane width, plane stride, plane rows,
    /// window, expected frame samples, fixture name).
    type Spec115WindowCase<'a> = (&'a [u8], usize, usize, usize, Window, &'a [u16], &'a str);

    #[test]
    fn restart_interval_first_row_through_a_window() {
        const SENTINEL: u16 = 0xFFFF;
        let cases: [Spec115WindowCase<'_>; 2] = [
            (
                &SPEC115_S,
                3,
                5,
                6,
                Window {
                    stride: 5,
                    x0: 1,
                    y0: 1,
                    visible_width: 2,
                    visible_height: 4,
                },
                &SPEC115_S_SAMPLES,
                "S",
            ),
            (
                // Visible width 3 drops component 1 of MCU 1; visible height 3
                // never decodes row 3.
                &SPEC115_T,
                4,
                6,
                5,
                Window {
                    stride: 6,
                    x0: 2,
                    y0: 1,
                    visible_width: 3,
                    visible_height: 3,
                },
                &SPEC115_T_SAMPLES,
                "T",
            ),
        ];
        for (stream, frame_w, stride, rows, win, samples, name) in cases {
            let mut out = vec![SENTINEL; stride * rows];
            decode_window_into(stream, &mut out, win).unwrap();
            for y in 0..rows {
                for x in 0..stride {
                    let inside = x >= win.x0
                        && x < win.x0 + win.visible_width
                        && y >= win.y0
                        && y < win.y0 + win.visible_height;
                    let want = if inside {
                        samples[(y - win.y0) * frame_w + (x - win.x0)]
                    } else {
                        SENTINEL
                    };
                    assert_eq!(
                        out[y * stride + x],
                        want,
                        "fixture {name} window: plane ({x},{y}), frame row {}",
                        y.wrapping_sub(win.y0)
                    );
                }
            }
        }
    }

    /// `data` is refused with `{ri, mcus_per_row}` by `parse_headers`,
    /// `decode_into` and `decode_window_into`, and a sentinel `out` comes back
    /// unchanged: the refusal comes before any write.
    fn spec115_assert_refused(data: &[u8], out_len: usize, ri: u16, mcus: u16, label: &str) {
        let refused = |r: &Result<Frame, Error>| {
            matches!(
                r,
                Err(Error::LjpegRestartIntervalNotWholeRows {
                    restart_interval,
                    mcus_per_row,
                }) if *restart_interval == ri && *mcus_per_row == mcus
            )
        };
        let parsed = parse_headers(data).map(|(frame, _, _)| frame);
        assert!(refused(&parsed), "{label}: parse_headers gave {parsed:?}");
        let mut out = vec![0xA5A5u16; out_len];
        let dense = decode_into(data, &mut out);
        assert!(refused(&dense), "{label}: decode_into gave {dense:?}");
        assert!(out.iter().all(|&s| s == 0xA5A5), "{label}: out was written");
        let win = Window {
            stride: out_len,
            x0: 0,
            y0: 0,
            visible_width: 1,
            visible_height: 1,
        };
        let windowed = decode_window_into(data, &mut out, win);
        assert!(
            refused(&windowed),
            "{label}: decode_window_into gave {windowed:?}"
        );
        assert!(
            out.iter().all(|&s| s == 0xA5A5),
            "{label}: window out was written"
        );
    }

    #[test]
    fn restart_interval_not_whole_rows_is_refused() {
        // Refused: an interval that ends mid-row (T.81 H.1.1, DEC-096).
        spec115_assert_refused(&SPEC115_MID_ROW, 6, 2, 3, "3 x 2 with Ri 2");
        for ri in [1u8, 3] {
            let t = spec115_patch_ri(&SPEC115_T, SPEC115_T_RI_AT, ri);
            // Nf = 2: the MCU-row is X = 2 MCUs, not the plane width 4.
            spec115_assert_refused(&t, 16, u16::from(ri), 2, &format!("T with Ri {ri}"));
        }
        let s = spec115_patch_ri(&SPEC115_S, SPEC115_S_RI_AT, 4);
        spec115_assert_refused(&s, 12, 4, 3, "S with Ri 4");

        // Accepted, on the other side of the line. `Ri = 0` has no DRI.
        let (frame, _, _) = parse_headers(&spec115_patch_ri(&SPEC115_S, SPEC115_S_RI_AT, 0))
            .expect("Ri 0 is accepted");
        assert_eq!(frame.restart_interval, 0);
        // Nf = 1: Ri = samples_per_line, 2 x samples_per_line, and a final
        // interval shorter than Ri (E.2.4 NOTE: 5 x 4 with Ri 15).
        for (cols, rows, ri) in [(3usize, 4usize, 3usize), (3, 4, 6), (5, 4, 15)] {
            let samples: Vec<u16> = (0..cols * rows).map(|i| (i * 37 % 256) as u16).collect();
            let stream = encode_lj92(&samples, cols, rows, 8, 2, 0, ri);
            let mut out = vec![0u16; cols * rows];
            let frame = decode_into(&stream, &mut out)
                .unwrap_or_else(|e| panic!("Nf=1 {cols}x{rows} Ri {ri}: {e}"));
            assert_eq!(frame.restart_interval as usize, ri);
            assert_eq!(out, samples, "Nf=1 {cols}x{rows} Ri {ri}");
        }
        // Nf = 2: Ri = X (one row) and 2X.
        for ri in [3usize, 6] {
            let samples: Vec<u16> = (0..6 * 4).map(|i| (i * 53 % 256) as u16).collect();
            let stream = encode_lj92_two_component(&samples, 3, 4, 8, 7, 0, ri);
            let mut out = vec![0u16; 24];
            let frame =
                decode_into(&stream, &mut out).unwrap_or_else(|e| panic!("Nf=2 Ri {ri}: {e}"));
            assert_eq!(frame.restart_interval as usize, ri);
            assert_eq!(out, samples, "Nf=2 Ri {ri}");
        }
    }

    /// A zero-width frame (`X = 0`, which `parse_frame_header` accepts) has no
    /// whole multiple of its zero MCUs per row, so any nonzero `Ri` is refused
    /// with `mcus_per_row: 0`, where `main` before `SPEC-115` returned an empty
    /// `Ok`; `Ri = 0` still parses. Pinned at the SPEC-115 ship (verify F-1,
    /// mutant V3: drop the `Ri != 0` guard), recorded in `DEC-096`.
    #[test]
    fn restart_interval_on_a_zero_width_frame() {
        // Fixture S with its SOF3 `X` (bytes 9 and 10) patched to zero.
        let mut zero_width = SPEC115_S;
        assert_eq!(&zero_width[2..4], &[0xFF, 0xC3], "the patch must hit SOF3");
        zero_width[9] = 0;
        zero_width[10] = 0;
        let refused = parse_headers(&zero_width).map(|(frame, _, _)| frame);
        assert!(
            matches!(
                refused,
                Err(Error::LjpegRestartIntervalNotWholeRows {
                    restart_interval: 6,
                    mcus_per_row: 0,
                })
            ),
            "X = 0 with Ri 6 gave {refused:?}"
        );
        let mut out = [0xA5A5u16; 4];
        let dense = decode_into(&zero_width, &mut out);
        assert!(
            matches!(
                dense,
                Err(Error::LjpegRestartIntervalNotWholeRows {
                    restart_interval: 6,
                    mcus_per_row: 0,
                })
            ),
            "decode_into gave {dense:?}"
        );
        assert!(out.iter().all(|&s| s == 0xA5A5), "out was written");

        let (frame, _, _) = parse_headers(&spec115_patch_ri(&zero_width, SPEC115_S_RI_AT, 0))
            .expect("X = 0 with Ri 0 is accepted");
        assert_eq!((frame.samples_per_line, frame.restart_interval), (0, 0));
    }

    /// The test-local reference decoders carry the first-row rule too, but
    /// every other test drives them at `Ri = 0`. Fixtures S and T (restarts,
    /// predictors 2 and 7, worked by hand from T.81) make a regression there
    /// visible. Added at the SPEC-115 ship (verify F-2, mutants V11 and V12).
    #[test]
    fn reference_decoders_follow_the_first_row_rule_on_restarts() {
        let mut s = [0u16; 12];
        reference_decode(&SPEC115_S, &mut s, &honest_predict);
        assert_eq!(s, SPEC115_S_SAMPLES, "reference_decode on fixture S");
        let mut t = [0u16; 16];
        reference_decode_two_component(&SPEC115_T, &mut t, &honest_predict, false);
        assert_eq!(
            t, SPEC115_T_SAMPLES,
            "reference_decode_two_component on fixture T"
        );
    }

    #[test]
    fn restart_interval_error_surface() {
        let e = Error::LjpegRestartIntervalNotWholeRows {
            restart_interval: 1234,
            mcus_per_row: 567,
        };
        assert_eq!(e.kind(), crate::ErrorKind::Corrupt);
        let msg = e.to_string();
        assert!(msg.contains("1234") && msg.contains("567"), "{msg}");
        // The variant's doc names its spec and decision.
        let lib = include_str!("lib.rs");
        let at = lib
            .find("    LjpegRestartIntervalNotWholeRows {")
            .expect("the variant is declared");
        let doc_start = lib[..at].rfind("\n\n").expect("a doc block precedes it");
        let doc = &lib[doc_start..at];
        assert!(doc.contains("SPEC-115") && doc.contains("DEC-096"), "{doc}");
    }

    #[test]
    fn lj92_differences_match_t81_by_hand() {
        let s = lj92_differences(&SPEC115_S_SAMPLES, 3, 4, 8, 2, 0, 6);
        assert_eq!(s, SPEC115_S_DIFFS, "fixture S's differences");
        let t = lj92_two_component_differences(&SPEC115_T_SAMPLES, 2, 4, 8, 7, 0, 4);
        assert_eq!(t, SPEC115_T_DIFFS, "fixture T's differences");
    }

    // ══ SPEC-117: a pre-1.1 DNG's category-16 code (DEC-098) ══
    //
    // The expected values are worked by hand from `EXTEND(V, 16)` (T.81 F.2.2.1:
    // `V < 0x8000` gives `V − 65535`), never from an encoder in this crate.

    /// A reader under the pre-1.1 DNG convention.
    fn dng10_reader(data: &[u8]) -> ScanReader<'_> {
        let mut r = ScanReader::new(data);
        r.category16 = Category16::Dng10;
        r
    }

    /// AC8 (SPEC-117): under [`Category16::Dng10`], `receive_and_extend(16)`
    /// reads exactly 16 extra bits and `EXTEND`s them. Each payload is followed
    /// by the byte `0x80`, so the next bit after the payload is a 1 and the
    /// seven after it 0s: a reader that took more or fewer than 16 would see
    /// otherwise. Under T.81 it reads nothing (the `receive_and_extend` test
    /// above).
    #[test]
    fn legacy_receive_and_extend_reads_16_bits() {
        let cases: [(&[u8], i32); 4] = [
            (&[0x00, 0x00, 0x80], -65535),            // V 0x0000
            (&[0x7F, 0xFF, 0x00, 0x80], -32768),      // V 0x7FFF, the FF stuffed
            (&[0x80, 0x00, 0x80], 32768),             // V 0x8000
            (&[0xFF, 0x00, 0xFF, 0x00, 0x80], 65535), // V 0xFFFF
        ];
        for (data, expected) in cases {
            let mut r = dng10_reader(data);
            assert_eq!(r.receive_and_extend(16).unwrap(), expected, "{data:02X?}");
            assert_eq!(r.receive(8).unwrap(), 0x80, "{data:02X?}: bits after");
        }
        assert_eq!(Category16::for_dng_version(None), Category16::T81);
        assert_eq!(ScanReader::new(&[]).category16, Category16::T81);
    }

    /// AC8 (SPEC-117), the bit-at-a-time path: category 16's code is
    /// `111111111110`, 12 bits, beyond the 11-bit lookahead, so it decodes
    /// through `decode_bit_at_a_time` and `receive_and_extend`.
    ///
    /// `BITS` = twelve 1s then four 0s; `HUFFVAL` `0 1 … 10 16`. Canonical
    /// codes: `0 → 0`, `1 → 10`, `2 → 110`, …, `10 → 11111111110`,
    /// `16 → 111111111110`. The bytes `FF 00 E0 00 0B` destuff to
    /// `11111111 11100000 00000000 00001011`:
    ///
    /// - legacy: `111111111110` (16) + `0000000000000000` (V 0, −65535), then
    ///   `10` (`SSSS` 1) + `1` (+1), then one pad bit;
    /// - T.81: `111111111110` (16, 32768), then `0` (`SSSS` 0, 0).
    #[test]
    fn a_long_category16_code_takes_the_convention_on_the_bit_at_a_time_path() {
        let mut bits = [0u8; 16];
        for b in bits.iter_mut().take(12) {
            *b = 1;
        }
        let huffval = vec![0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 16];
        let table = HuffTable::build(&bits, huffval).unwrap();
        let data = [0xFF, 0x00, 0xE0, 0x00, 0x0B];

        let mut legacy = dng10_reader(&data);
        assert_eq!(legacy.decode_difference(&table).unwrap(), -65535);
        assert_eq!(legacy.decode_difference(&table).unwrap(), 1);

        let mut t81 = ScanReader::new(&data);
        assert_eq!(t81.decode_difference(&table).unwrap(), 32768);
        assert_eq!(t81.decode_difference(&table).unwrap(), 0);
    }

    /// Encode `n` random symbols of `(bits, huffval)` by the pre-1.1 DNG
    /// convention: each code, then `SSSS` random extra bits for `SSSS` 1–15
    /// and 16 random extra bits for `SSSS` 16, `0xFF`-stuffed, no restarts.
    /// Only for the internal agreement check below: it is not a value oracle.
    fn encode_random_legacy_stream(
        rng: &mut Rng,
        bits: &[u8; 16],
        huffval: &[u8],
        n: usize,
    ) -> Vec<u8> {
        let codes = canonical_codes(bits);
        let mut w = BitWriter::new();
        for _ in 0..n {
            let mut k = rng.below(huffval.len() as u64) as usize;
            if huffval[k] > 16 && !rng.chance(20) {
                if let Some(j) = huffval.iter().position(|&s| s <= 16) {
                    k = j;
                }
            }
            let (code, len) = codes[k];
            w.put_bits(code, len);
            let ssss = u32::from(huffval[k]);
            if (1..=16).contains(&ssss) {
                w.put_bits(rng.below(1 << ssss) as u32, ssss);
            }
        }
        w.flush_to_byte();
        w.bytes
    }

    /// AC8 (SPEC-117), random consistency: on random canonical tables that
    /// list `SSSS` 16 and random legacy streams, clean and corrupted, the
    /// lookahead path (`decode_difference`) and the bit-at-a-time path
    /// (`decode_bit_at_a_time`), each on its own reader under
    /// [`Category16::Dng10`], return the same values and the same first error.
    /// An internal check between the two live paths, not a value oracle
    /// (`ReferenceReader` stays T.81, as its doc requires).
    #[test]
    fn buffered_and_bit_at_a_time_agree_on_legacy_category16() {
        let mut rng = Rng(0x5EC0_0117_DEC0_0098);
        let mut counts = std::collections::BTreeMap::<String, usize>::new();
        let mut cases = 0usize;
        let mut sixteens = 0usize;
        for t in 0..300 {
            let (bits, mut huffval) = random_table(&mut rng);
            if !huffval.contains(&16) {
                let k = rng.below(huffval.len() as u64) as usize;
                huffval[k] = 16;
            }
            sixteens += huffval.iter().filter(|&&s| s == 16).count();
            let table = HuffTable::build(&bits, huffval.clone()).unwrap();
            let n = 1 + rng.below(24) as usize;
            let clean = encode_random_legacy_stream(&mut rng, &bits, &huffval, n);
            let steps = if rng.chance(2) { n } else { n + 3 };
            let mut streams = vec![clean.clone()];
            streams.extend(corruptions(&mut rng, &clean, 0));
            for (s, data) in streams.iter().enumerate() {
                let mut fast = dng10_reader(data);
                let mut slow = dng10_reader(data);
                let mut o = "Ok".to_owned();
                for i in 0..steps {
                    let a = fast.decode_difference(&table);
                    let b = slow.decode_bit_at_a_time(&table);
                    assert_eq!(
                        format!("{a:?}"),
                        format!("{b:?}"),
                        "table {t} ({bits:?}, {huffval:?}), stream {s}: {data:02X?}, symbol {i}"
                    );
                    if a.is_err() {
                        o = outcome(&a);
                        break;
                    }
                }
                *counts.entry(o).or_default() += 1;
                cases += 1;
            }
        }
        print_outcomes(
            "buffered_and_bit_at_a_time_agree_on_legacy_category16",
            cases,
            &counts,
        );
        assert!(cases >= 5_000, "only {cases} cases");
        assert!(sixteens >= 300, "every table lists SSSS 16");
        for class in ["Ok", "Truncated", "LjpegUnexpectedMarker"] {
            assert!(
                counts.get(class).copied().unwrap_or(0) > 0,
                "outcome class {class} never reached: {counts:?}"
            );
        }
    }
    // ── PATCH-010 finding 3: scan component selectors name frame components ─

    /// Rewrite the component identifiers of a stream built by this module's
    /// encoders: `frame_ids` into the SOF3's `Ci` bytes and `scan_ids` into
    /// the SOS's `Cs` bytes. Walks the header's segments by length, so no byte
    /// of a table can be mistaken for a marker.
    fn with_component_ids(stream: &[u8], frame_ids: &[u8], scan_ids: &[u8]) -> Vec<u8> {
        let mut out = stream.to_vec();
        let mut pos = 2; // past SOI
        loop {
            assert_eq!(out[pos], 0xFF);
            let marker = out[pos + 1];
            let len = usize::from(u16::from_be_bytes([out[pos + 2], out[pos + 3]]));
            match marker {
                MARKER_SOF3 => {
                    for (i, id) in frame_ids.iter().enumerate() {
                        out[pos + 2 + 8 + 3 * i] = *id; // Lf P Y X Nf (8 bytes), then Ci
                    }
                }
                MARKER_SOS => {
                    for (i, id) in scan_ids.iter().enumerate() {
                        out[pos + 2 + 3 + 2 * i] = *id; // Ls Ns, then Cs
                    }
                    return out;
                }
                _ => {}
            }
            pos += 2 + len;
        }
    }

    /// A 2·3 × 2 plane whose even columns (component 0) and odd columns
    /// (component 1) are far apart, so a swapped interleave is visible.
    fn distinct_two_component_plane() -> (Vec<u16>, Vec<u8>) {
        let samples: Vec<u16> = vec![
            100, 3000, 101, 3001, 102, 3002, //
            103, 3003, 104, 3004, 105, 3005,
        ];
        let stream = encode_lj92_two_component(&samples, 3, 2, 12, 1, 0, 0);
        (samples, stream)
    }

    #[test]
    fn valid_two_component_frame_with_other_ids_decodes_in_frame_order() {
        let (samples, stream) = distinct_two_component_plane();
        // The encoder's own ids (0, 1), and ids that are neither 0 nor 1.
        for ids in [[0u8, 1], [1, 2], [7, 200]] {
            let stream = with_component_ids(&stream, &ids, &ids);
            let mut out = vec![0u16; samples.len()];
            decode_into(&stream, &mut out).unwrap_or_else(|e| panic!("ids {ids:?}: {e}"));
            assert_eq!(out, samples, "ids {ids:?}: component 0 is the even columns");
        }
    }

    #[test]
    fn scan_selector_naming_no_frame_component_is_refused() {
        let (samples, stream) = distinct_two_component_plane();
        let stream = with_component_ids(&stream, &[1, 2], &[1, 9]);
        let mut out = vec![0u16; samples.len()];
        assert!(matches!(
            decode_into(&stream, &mut out),
            Err(Error::LjpegInvalidScanComponent { selector: 9 })
        ));
        // Single component: frame id 0, scan names 5.
        let mut single = Vec::from([0xFF, MARKER_SOI]);
        single.extend(sof3_segment(8, 1, 2));
        single.extend(dht_segment(
            0,
            &[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            &[0],
        ));
        let mut sos = sos_segment(1, 0, 0);
        sos[5] = 5; // Cs
        single.extend(sos);
        assert!(matches!(
            parse_headers(&single),
            Err(Error::LjpegInvalidScanComponent { selector: 5 })
        ));
    }

    #[test]
    fn scan_selector_repeated_is_refused() {
        let (samples, stream) = distinct_two_component_plane();
        let stream = with_component_ids(&stream, &[1, 2], &[2, 2]);
        let mut out = vec![0u16; samples.len()];
        assert!(matches!(
            decode_into(&stream, &mut out),
            Err(Error::LjpegInvalidScanComponent { selector: 2 })
        ));
    }

    #[test]
    fn scan_listing_components_out_of_frame_order_is_refused_not_swapped() {
        // The reconstruction writes the scan's first component to the even
        // columns, so a scan ordered [2, 1] over a frame [1, 2] would decode
        // with its columns swapped against the frame's order. Refused.
        let (samples, stream) = distinct_two_component_plane();
        let stream = with_component_ids(&stream, &[1, 2], &[2, 1]);
        let mut out = vec![0u16; samples.len()];
        assert!(matches!(
            decode_into(&stream, &mut out),
            Err(Error::LjpegUnsupportedScanComponentOrder { selector: 2 })
        ));
    }
}
