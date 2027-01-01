//! Writing DNG files (`DEC-055`), behind the `write` feature.
//!
//! The [`write` module](crate::dng::write) holds the `u16` writer, for a monochrome
//! plane (`SPEC-061`, `DEC-071` to `DEC-075`) or a 2×2 Bayer one (`SPEC-102`,
//! `DEC-090`).
//! It uses only the container types in [`crate::ifd`] and [`crate::Error`],
//! never develop, colour, warp or plane code, and performs no I/O: the caller
//! owns the buffer and the file.

pub mod write;
