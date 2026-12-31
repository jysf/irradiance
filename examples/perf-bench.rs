//! `perf-bench`: time and OS peak memory for each colour, warp, mixer,
//! develop and unpack entry on each held body (`SPEC-107`, `DEC-091`). Run it
//! as `just perf-bench`, which builds in release; a debug timing means nothing.
//!
//! The parent runs one child per (body, entry), one at a time, plus one
//! `load` child per body (read, parse, unpack, then exit). A child is this
//! binary under `/usr/bin/time` (`-l` on macOS, `-v` on Linux) with `--child`.
//! It runs one warm-up call and then `runs` timed calls into the same buffers,
//! and prints one line on stdout; the parent reads the OS peak from the
//! time tool's stderr. Without the time tool the child runs bare and the
//! memory fields are absent.
//!
//! The output digest (FNV-1a 64, the pinned tests' scheme) is the only gate:
//! a timed run that differs from its warm-up, a threaded or scratch form that
//! differs from its partner, or a digest that differs from the baseline exits
//! 1 after the sweep. Time and memory never fail a run. A body the manifest
//! resolves as absent prints a SKIP line; a run with no body present exits 0.
//!
//! Rounds (`SPEC-113`, `DEC-091` items 7 to 9): `--rounds N` runs N children
//! per row, and `--against PATH` alternates them with another `perf-bench`
//! executable (say `main`'s), which gets the same `--child` arguments. A
//! child whose best is over 1.20x its row's fastest (same binary) prints a
//! `SLOW-CHILD` line, is left out of the row's median and gets one
//! replacement after the last round (at most two per binary and row). Every
//! child of a row, of both binaries, must give the same digest, or the run
//! exits 1. The table gains a rounds section and the file the rounds fields;
//! without either flag the sweep, its children and its file are as before.
//! An `--against` file that is not executable is a usage error (exit 2)
//! before any child. In the rounds table a binary with no children on a row
//! (an entry the `against` binary does not know, say) reads `no children` in
//! its median column, the ratio and the disjoint column read `n/a`, and the
//! other binary's figures print as usual (`SPEC-122`).
//!
//! Filters (`SPEC-122`): `--body S` and `--entry S` are substrings of the
//! body's manifest path and of the entry's name, and they may repeat. They
//! form pairs: each flag fills the last pair's empty half, else starts a new
//! pair, so `--body A --entry x --body B --entry y` is two pairs and
//! `--body A --entry x --entry y` is `(A, x)` and `(any, y)`. A row is swept
//! when any pair matches it (a missing half matches everything), once, in
//! table order; no pair sweeps every row.
//!
//! The logic is in `tests/support/perf_bench.rs`, tested by
//! `tests/perf_bench.rs`; this file is the wiring.

#[path = "../tests/support/corpus.rs"]
mod corpus;
#[path = "../tests/support/perf_bench.rs"]
mod perf_bench;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use corpus::{CorpusRoot, Manifest};
use irradiance::color::{
    develop_color_f32_into, develop_color_f32_into_threaded, develop_color_into,
    develop_color_into_threaded, mono_mix_plane_into, srgb_linear_plane_f32_into,
    srgb_linear_plane_into,
};
use irradiance::develop::{
    develop_into, develop_with_into, develop_with_into_threaded, develop_with_scratch_into,
    output_dimensions, output_dimensions_with, scratch_len, DevelopOptions,
};
use irradiance::ifd::{Container, Rational, Sensor};
use irradiance::plane::unpack_into;
use irradiance::warp::WarpKernel;
use perf_bench::{
    baseline_mismatches, best_and_median, check_against, child_digest_mismatches, entries_for,
    first_run_mismatch, fnv1a_f32, fnv1a_u16, format_child_line, hex, merge_children,
    padded_spawn_links, parse_args, parse_child_line, parse_results, parse_time_output,
    partner_mismatches, replacements, round_child, round_plan, rounds_row, row_stat, selects,
    selects_body, slow_children, versus_row, write_report, BaselineChoice, Binary, ChildArgs,
    ChildFigures, ChildLine, ChildTag, Machine, Options, OsPeak, Record, Report, Results,
    RoundsData, RowChildren, Settings, Step, Versus, CHILD_PREFIX, DEFAULT_BASELINE, LINK_PAD_SPAN,
    MAX_REPLACEMENTS, USAGE,
};

/// The held bodies, by manifest path. Adding one is one line.
const BODIES: [&str; 6] = [
    "LEICA-Q2/L1000750.DNG",
    "LEICA-Q3-PB/leica_q3_01.dng",
    "LEICA-SL3-PB/leica_sl3_01.dng",
    "LEICA-M11-PB/leica_m11_01.dng",
    "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng",
    "LEICA-Q2-MONO/L1021223.DNG",
];

/// Rec. 709 luma, the weights the pinned mix digests use
/// (`tests/colour_warp.rs`).
const LUMA: [Rational; 3] = [
    Rational {
        num: 2126,
        den: 10000,
    },
    Rational {
        num: 7152,
        den: 10000,
    },
    Rational {
        num: 722,
        den: 10000,
    },
];

const TIME_TOOL: &str = "/usr/bin/time";

/// The output of `program args…` trimmed, or `None` if it did not run cleanly
/// (`examples/unpack-timing.rs`).
fn command_line(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(perf_bench::Command::Help) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(perf_bench::Command::Child(c)) => child(&c),
        Ok(perf_bench::Command::Run(o)) => parent(&o),
        Err(e) => {
            eprintln!("perf-bench: {e}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Child
// ─────────────────────────────────────────────────────────────────────────────

/// A child failure: its message goes to stderr, prefixed so the parent
/// passes it on, and the child exits 1. A digest mismatch already names the
/// body and entry in the spec's fixed form.
fn child_fail(c: &ChildArgs, message: &str) -> ExitCode {
    if message.starts_with("DIGEST MISMATCH") {
        eprintln!("perf-bench: {message}");
    } else {
        eprintln!("perf-bench: ERROR {} {}: {message}", c.body, c.entry);
    }
    ExitCode::FAILURE
}

/// One warm-up then `runs` timed calls of `call` into `dst`. Returns the times
/// in ns and the warm-up digest, or the failure message.
fn measure<T>(
    c: &ChildArgs,
    dst: &mut [T],
    mut call: impl FnMut(&mut [T]) -> Result<(), irradiance::Error>,
    digest: impl Fn(&[T]) -> u64,
) -> Result<(Vec<u64>, u64), String> {
    call(dst).map_err(|e| format!("entry returned Err: {e}"))?;
    let warm_up = digest(dst);
    let mut times = Vec::with_capacity(c.runs as usize);
    let mut digests = Vec::with_capacity(c.runs as usize);
    for _ in 0..c.runs {
        let start = Instant::now();
        let r = call(dst);
        let elapsed = start.elapsed();
        r.map_err(|e| format!("entry returned Err: {e}"))?;
        times.push(u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX));
        digests.push(digest(dst));
    }
    if let Some((run, got)) = first_run_mismatch(warm_up, &digests) {
        return Err(format!(
            "DIGEST MISMATCH {} {} expected {} got {} (timed run {run} against the warm-up)",
            c.body,
            c.entry,
            hex(warm_up),
            hex(got)
        ));
    }
    Ok((times, warm_up))
}

fn bytes_of<T>(n: usize) -> u64 {
    (n * std::mem::size_of::<T>()) as u64
}

fn child(c: &ChildArgs) -> ExitCode {
    let manifest = match Manifest::load() {
        Ok(m) => m,
        Err(e) => return child_fail(c, &format!("manifest unreadable: {e}")),
    };
    let root = CorpusRoot::resolve();
    let Some(path) = manifest.get(&c.body).and_then(|f| f.require(&root)) else {
        return child_fail(c, "body absent");
    };
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => return child_fail(c, &format!("read: {e}")),
    };
    let container = match Container::parse(&bytes) {
        Ok(x) => x,
        Err(e) => return child_fail(c, &format!("parse: {e}")),
    };
    let sensor = match container.sensor() {
        Ok(s) => s,
        Err(e) => return child_fail(c, &format!("sensor: {e}")),
    };
    let order = container.byte_order();
    let n = (sensor.width as usize) * (sensor.height as usize);
    let mut src = vec![0u16; n];

    // `unpack` times the unpack itself, into the plane every other entry reads.
    let result = if c.entry == "unpack" {
        measure(
            c,
            &mut src,
            |dst| unpack_into(&sensor, order, &bytes, dst),
            fnv1a_u16,
        )
        .map(|(t, d)| (t, d, bytes_of::<u16>(n), 0))
    } else {
        let start = Instant::now();
        if let Err(e) = unpack_into(&sensor, order, &bytes, &mut src) {
            return child_fail(c, &format!("unpack: {e}"));
        }
        if c.entry == "load" {
            let t = u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX);
            Ok((vec![t], fnv1a_u16(&src), bytes_of::<u16>(n), 0))
        } else {
            run_entry(c, &sensor, &src)
        }
    };
    match result {
        Ok((times, digest, dst_bytes, scratch_bytes)) => {
            let (best_ns, median_ns) = best_and_median(&times);
            println!(
                "{}",
                format_child_line(&ChildLine {
                    entry: c.entry.clone(),
                    best_ns,
                    median_ns,
                    digest,
                    dst_bytes,
                    scratch_bytes,
                })
            );
            ExitCode::SUCCESS
        }
        Err(message) => child_fail(c, &message),
    }
}

type Measured = Result<(Vec<u64>, u64, u64, u64), String>;

/// Allocate `len` samples of the output (lazily mapped; not pre-touched, so
/// the peak is the entry's own), time the entry, and return
/// `(times, digest, dst_bytes, scratch_bytes)`.
fn run_u16(
    c: &ChildArgs,
    len: usize,
    call: impl FnMut(&mut [u16]) -> Result<(), irradiance::Error>,
) -> Measured {
    let mut dst = vec![0u16; len];
    measure(c, &mut dst, call, fnv1a_u16).map(|(t, d)| (t, d, bytes_of::<u16>(len), 0))
}

fn run_f32(
    c: &ChildArgs,
    len: usize,
    call: impl FnMut(&mut [f32]) -> Result<(), irradiance::Error>,
) -> Measured {
    let mut dst = vec![0f32; len];
    measure(c, &mut dst, call, fnv1a_f32).map(|(t, d)| (t, d, bytes_of::<f32>(len), 0))
}

fn run_entry(c: &ChildArgs, s: &Sensor, src: &[u16]) -> Measured {
    let err = |what: &str, e: irradiance::Error| format!("{what}: {e}");
    let plane = (s.width as usize) * (s.height as usize);
    let out = || -> Result<usize, String> {
        let (w, h) = output_dimensions(s).map_err(|e| err("output_dimensions", e))?;
        Ok((w as usize) * (h as usize))
    };
    let threads = c.threads as usize;
    let mut mix = DevelopOptions::default();
    mix.mono_mix = Some(LUMA);
    let mut catmull = DevelopOptions::default();
    catmull.warp_kernel = WarpKernel::CatmullRom;
    match c.entry.as_str() {
        "develop" => run_u16(c, out()?, |d| develop_into(s, src, d)),
        "develop_threaded" => run_u16(c, out()?, |d| {
            develop_with_into_threaded(s, src, d, &DevelopOptions::default(), threads)
        }),
        "develop_catmull" => run_u16(c, out()?, |d| develop_with_into(s, src, d, &catmull)),
        "develop_catmull_threaded" => run_u16(c, out()?, |d| {
            develop_with_into_threaded(s, src, d, &catmull, threads)
        }),
        "developed_mix_threaded" => {
            let (w, h) =
                output_dimensions_with(s, &mix).map_err(|e| err("output_dimensions_with", e))?;
            run_u16(c, (w as usize) * (h as usize), |d| {
                develop_with_into_threaded(s, src, d, &mix, threads)
            })
        }
        "colour_u16" => run_u16(c, out()? * 3, |d| develop_color_into(s, src, d)),
        "colour_f32" => run_f32(c, out()? * 3, |d| develop_color_f32_into(s, src, d)),
        "colour_u16_threaded" => run_u16(c, out()? * 3, |d| {
            develop_color_into_threaded(s, src, d, threads)
        }),
        "colour_f32_threaded" => run_f32(c, out()? * 3, |d| {
            develop_color_f32_into_threaded(s, src, d, threads)
        }),
        "srgb_plane_u16" => run_u16(c, plane * 3, |d| srgb_linear_plane_into(s, src, d)),
        "srgb_plane_f32" => run_f32(c, plane * 3, |d| srgb_linear_plane_f32_into(s, src, d)),
        "mix_plane" => run_u16(c, plane, |d| mono_mix_plane_into(s, src, &LUMA, d)),
        "developed_mix" | "developed_mix_scratch" => {
            let (w, h) =
                output_dimensions_with(s, &mix).map_err(|e| err("output_dimensions_with", e))?;
            let len = (w as usize) * (h as usize);
            if c.entry == "developed_mix" {
                run_u16(c, len, |d| develop_with_into(s, src, d, &mix))
            } else {
                let scratch_n = scratch_len(s, &mix).map_err(|e| err("scratch_len", e))?;
                let mut scratch = vec![0u16; scratch_n];
                run_u16(c, len, |d| {
                    develop_with_scratch_into(s, src, d, &mut scratch, &mix)
                })
                .map(|(t, d, dst, _)| (t, d, dst, bytes_of::<u16>(scratch_n)))
            }
        }
        other => Err(format!("unknown entry `{other}`")),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Parent
// ─────────────────────────────────────────────────────────────────────────────

/// The time tool's flag for this platform, or `None` to run children bare.
fn time_tool() -> Option<&'static str> {
    if !Path::new(TIME_TOOL).is_file() {
        return None;
    }
    if cfg!(target_os = "macos") || cfg!(target_os = "freebsd") {
        Some("-l")
    } else {
        // GNU time; a busybox or other `time` without `-v` prints no RSS line,
        // and the fields are then absent.
        Some("-v")
    }
}

/// One child's outcome.
struct ChildRun {
    line: Result<ChildLine, String>,
    peak: OsPeak,
}

fn spawn_child(exe: &Path, tool: Option<&str>, body: &str, entry: &str, o: &Options) -> ChildRun {
    let runs = o.runs.to_string();
    let threads = o.threads.to_string();
    let child_args = ["--child", body, entry, runs.as_str(), threads.as_str()];
    let output = match tool {
        Some(flag) => Command::new(TIME_TOOL)
            .arg(flag)
            .arg(exe)
            .args(child_args)
            .output(),
        None => Command::new(exe).args(child_args).output(),
    };
    let output = match output {
        Ok(out) => out,
        Err(e) => {
            return ChildRun {
                line: Err(format!("perf-bench: ERROR {body} {entry}: spawn: {e}")),
                peak: OsPeak::default(),
            }
        }
    };
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let peak = if tool.is_some() {
        parse_time_output(&stderr)
    } else {
        OsPeak::default()
    };
    // The child's own failure lines carry the prefix; pass them on.
    let reported: Vec<&str> = stderr
        .lines()
        .filter(|l| l.starts_with("perf-bench:"))
        .collect();
    let line = if !output.status.success() {
        Err(if reported.is_empty() {
            format!(
                "perf-bench: ERROR {body} {entry}: child exited {} with no message",
                output.status
            )
        } else {
            reported.join("\n")
        })
    } else {
        match stdout.lines().find(|l| l.starts_with(CHILD_PREFIX)) {
            Some(l) => {
                parse_child_line(l).map_err(|e| format!("perf-bench: ERROR {body} {entry}: {e}"))
            }
            None => Err(format!(
                "perf-bench: ERROR {body} {entry}: no child line on stdout"
            )),
        }
    };
    ChildRun { line, peak }
}

fn machine() -> Machine {
    let mut m = Machine::new();
    let mut put = |k: &str, v: Option<String>| {
        if let Some(v) = v {
            m.insert(k.to_owned(), v);
        }
    };
    if cfg!(target_os = "macos") {
        put("model", command_line("sysctl", &["-n", "hw.model"]));
        put(
            "cpu",
            command_line("sysctl", &["-n", "machdep.cpu.brand_string"]),
        );
        put(
            "logical_cores",
            command_line("sysctl", &["-n", "hw.logicalcpu"]),
        );
        put(
            "memory_bytes",
            command_line("sysctl", &["-n", "hw.memsize"]),
        );
        put(
            "os",
            command_line("sw_vers", &["-productVersion"]).map(|v| format!("macOS {v}")),
        );
    } else {
        put("os", command_line("uname", &["-sr"]));
        put("logical_cores", command_line("nproc", &[]));
    }
    put("arch", Some(std::env::consts::ARCH.to_owned()));
    put("rustc", command_line("rustc", &["-V"]));
    put(
        "built_from",
        command_line("git", &["describe", "--always", "--dirty"]),
    );
    put(
        "profile",
        Some(
            if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
            .to_owned(),
        ),
    );
    m
}

fn mb(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1e6)
}

fn opt<T>(v: Option<T>, f: impl Fn(T) -> String) -> String {
    v.map(f).unwrap_or_else(|| "n/a".to_owned())
}

fn load_baseline(o: &Options) -> Result<Option<(PathBuf, Vec<Record>)>, String> {
    let path = match &o.baseline {
        BaselineChoice::Off => return Ok(None),
        BaselineChoice::Path(p) => p.clone(),
        BaselineChoice::Default => {
            let p = corpus::crate_root().join(DEFAULT_BASELINE);
            if !p.is_file() {
                return Ok(None);
            }
            p
        }
    };
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("baseline {}: {e}", path.display()))?;
    let results = parse_results(&text).map_err(|e| format!("baseline {}: {e}", path.display()))?;
    Ok(Some((path, results.records)))
}

/// The rounds section: per row and binary the median of the non-slow
/// children's bests, their range and the slow children; with `--against`
/// the ratio `self / against` and whether the ranges are disjoint.
fn print_rounds(
    o: &Options,
    rows: &[(usize, usize)],
    swept: &[&str],
    records: &[Record],
    children: &[Vec<(ChildTag, ChildFigures)>],
) {
    let stat = |row: usize, binary: Binary| {
        let bests: Vec<u64> = children[row]
            .iter()
            .filter(|(t, _)| t.binary == binary)
            .map(|(_, c)| c.line.best_ns)
            .collect();
        row_stat(&bests).map(|s| (s, bests.len()))
    };
    println!();
    println!(
        "rounds: {}, the median of each binary's non-slow children's bests",
        o.rounds
    );
    println!();
    if let Some(a) = &o.against {
        println!("against: {}", a.display());
        println!();
        println!("| body | entry | self median ms | against median ms | ratio | self range ms | against range ms | disjoint | self slow | against slow |");
        println!("|---|---|---|---|---|---|---|---|---|---|");
    } else {
        println!("| body | entry | median ms | range ms | children | slow |");
        println!("|---|---|---|---|---|---|");
    }
    for (row, &(b, rec)) in rows.iter().enumerate() {
        let (body, entry) = (swept[b], &records[rec].entry);
        let this = stat(row, Binary::This);
        let that = stat(row, Binary::Against);
        println!(
            "{}",
            rounds_row(
                body,
                entry,
                o.against.is_some(),
                this.as_ref().map(|(s, n)| (s, *n)),
                that.as_ref().map(|(s, _)| s)
            )
        );
    }
}

/// With `--against`, link both binaries into one directory under names of
/// equal length and return that directory. A child's start path is on its
/// initial stack, and its length alone biased a row by about 5 % between
/// byte-identical copies (`spawn_links`). Each child index of the run (every
/// round, then every replacement) gets its own sub-folder, padded by
/// `link_pad`, so the rounds of a row start from different absolute lengths
/// and a narrow slow window in that length cannot set the median (`PATCH-006`,
/// `SPEC-122`/F-1). Both binaries of a round share its folder.
#[cfg(unix)]
fn link_both(exe: &Path, against: &Path, rounds: u32) -> Result<Spawn, String> {
    let dir = exe
        .parent()
        .ok_or("the executable has no parent directory")?
        // Per process, so two runs from one build never relink each other's.
        .join(format!("perf-bench-rounds-{}", std::process::id()));
    let targets = [exe, against]
        .map(|t| std::fs::canonicalize(t).map_err(|e| format!("{}: {e}", t.display())));
    let [exe, against] = targets;
    let (exe, against) = (exe?, against?);
    let children = rounds.saturating_add(MAX_REPLACEMENTS as u32);
    for child in 0..children {
        let (this, that) = padded_spawn_links(&dir, child);
        if let Some(folder) = this.parent() {
            std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
        for (link, target) in [(&this, &exe), (&that, &against)] {
            // A link left by an earlier run may point elsewhere.
            let _ = std::fs::remove_file(link);
            std::os::unix::fs::symlink(target, link)
                .map_err(|e| format!("{}: {e}", link.display()))?;
        }
    }
    eprintln!(
        "perf-bench: the rounds start from links under {}, the folder padded by 0 to {} characters, a different amount each round",
        dir.display(),
        LINK_PAD_SPAN - 1
    );
    Ok(Spawn::Links(dir))
}

/// Without symlinks the binaries run from their own paths.
#[cfg(not(unix))]
fn link_both(exe: &Path, against: &Path, _rounds: u32) -> Result<Spawn, String> {
    Ok(Spawn::Direct(exe.to_path_buf(), against.to_path_buf()))
}

/// Where `--against`'s children start from: the padded links under one
/// folder, or (without symlinks) each binary's own path.
enum Spawn {
    #[cfg_attr(not(unix), allow(dead_code))]
    Links(PathBuf),
    #[cfg_attr(unix, allow(dead_code))]
    Direct(PathBuf, PathBuf),
}

impl Spawn {
    fn program(&self, rounds: u32, tag: ChildTag) -> PathBuf {
        let (this, that) = match self {
            Spawn::Links(dir) => {
                padded_spawn_links(dir, round_child(rounds, tag.round, tag.replacement))
            }
            Spawn::Direct(this, that) => (this.clone(), that.clone()),
        };
        match tag.binary {
            Binary::This => this,
            Binary::Against => that,
        }
    }
}

fn parent(o: &Options) -> ExitCode {
    // Before any child runs (`SPEC-113` AC8).
    if let Some(Err(e)) = o.against.as_deref().map(check_against) {
        eprintln!("perf-bench: {e}");
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let baseline = match load_baseline(o) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("perf-bench: {e}");
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let manifest = match Manifest::load() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("perf-bench: MANIFEST UNREADABLE: {e}");
            return ExitCode::FAILURE;
        }
    };
    let root = CorpusRoot::resolve();
    let bodies: Vec<&str> = BODIES
        .iter()
        .copied()
        .filter(|b| selects_body(&o.filters, b))
        .collect();
    let mut present = Vec::new();
    for body in bodies {
        match manifest.get(body).and_then(|f| f.require(&root)) {
            Some(p) => present.push((body, p)),
            None => println!("perf-bench: SKIP {body} absent"),
        }
    }
    if present.is_empty() {
        return ExitCode::SUCCESS;
    }

    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("perf-bench: current_exe: {e}");
            return ExitCode::FAILURE;
        }
    };
    // With `--against`, both binaries' children start from equal-length
    // paths; the load children and a sweep without `--against` use `exe`.
    let spawn = match o.against.as_deref().map(|a| link_both(&exe, a, o.rounds)) {
        None => None,
        Some(Ok(spawn)) => Some(spawn),
        Some(Err(e)) => {
            eprintln!("perf-bench: linking the rounds binaries: {e}");
            return ExitCode::FAILURE;
        }
    };
    let tool = time_tool();
    if tool.is_none() {
        eprintln!("perf-bench: {TIME_TOOL} absent; memory fields are n/a");
    }
    // Recorded before the sweep, so `built_from` is the commit that ran.
    let m = machine();
    let sweep_start = Instant::now();
    let mut records = Vec::new();
    let mut failures: Vec<String> = Vec::new();

    // The rows: every (body, entry) as a record, `n/a` ones included, and the
    // applicable ones as `(body index, record index)` in table order.
    let mut swept: Vec<&str> = Vec::new();
    let mut rows: Vec<(usize, usize)> = Vec::new();
    let mut rows_per_body: Vec<usize> = Vec::new();
    for (body, path) in &present {
        // Whether the body has a colour filter array decides which entries
        // apply. The parent's own memory is never measured.
        let cfa = match std::fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|b| {
                let c = Container::parse(&b).map_err(|e| e.to_string())?;
                c.sensor().map_err(|e| e.to_string())
            }) {
            Ok(s) => s.color_filter.is_some(),
            Err(e) => {
                failures.push(format!("perf-bench: ERROR {body}: {e}"));
                continue;
            }
        };
        let b = swept.len();
        swept.push(body);
        let mut n = 0;
        for (entry, applicable) in entries_for(cfa) {
            if !selects(&o.filters, body, entry) {
                continue;
            }
            if applicable {
                rows.push((b, records.len()));
                n += 1;
            }
            records.push(Record {
                body: (*body).to_owned(),
                entry: entry.to_owned(),
                applicable,
                ..Record::default()
            });
        }
        rows_per_body.push(n);
    }

    // The children, in the plan's order (`DEC-091` item 7). One round
    // without `--against` is a default sweep: the load child, then one child
    // per row, body by body.
    let rounds_mode = o.rounds_mode();
    let mut load_peaks: Vec<Option<u64>> = vec![None; swept.len()];
    let mut children: Vec<Vec<(ChildTag, ChildFigures)>> = vec![Vec::new(); rows.len()];
    let run_one = |row: usize, tag: ChildTag, failures: &mut Vec<String>| {
        let (b, rec) = rows[row];
        let (body, entry) = (swept[b], records[rec].entry.as_str());
        let program = match &spawn {
            Some(spawn) => spawn.program(o.rounds, tag),
            None => exe.clone(),
        };
        let run = spawn_child(&program, tool, body, entry, o);
        match run.line {
            Ok(l) => {
                let suffix = if rounds_mode {
                    format!(" ({})", tag.label())
                } else {
                    String::new()
                };
                eprintln!(
                    "perf-bench: {body} {entry} best {:.1} ms peak {}{suffix}",
                    l.best_ns as f64 / 1e6,
                    opt(run.peak.rss, |b| format!("{} MB", mb(b)))
                );
                Some(ChildFigures {
                    line: l,
                    peak: run.peak,
                })
            }
            Err(e) => {
                eprintln!("{e}");
                failures.push(e);
                None
            }
        }
    };
    for step in round_plan(&rows_per_body, o.rounds, o.against.is_some()) {
        match step {
            Step::Load { body: b } => {
                let body = swept[b];
                let load = spawn_child(&exe, tool, body, "load", o);
                if let Err(e) = &load.line {
                    failures.push(e.clone());
                }
                load_peaks[b] = load.peak.rss;
                eprintln!(
                    "perf-bench: {body} load peak {}",
                    opt(load_peaks[b], |b| format!("{} MB", mb(b)))
                );
            }
            Step::Child { round, row, binary } => {
                let tag = ChildTag {
                    binary,
                    round,
                    replacement: false,
                };
                if let Some(c) = run_one(row, tag, &mut failures) {
                    children[row].push((tag, c));
                }
            }
        }
    }

    // Slow children (`DEC-091` item 8): after the last round, one replacement
    // per slow child, at most two per binary and row, in the order found.
    // The rule is applied again over all of a row's children below.
    let bests_of = |list: &[(ChildTag, ChildFigures)], binary: Binary| -> Vec<u64> {
        list.iter()
            .filter(|(t, _)| t.binary == binary)
            .map(|(_, c)| c.line.best_ns)
            .collect()
    };
    let binaries: &[Binary] = if o.against.is_some() {
        &[Binary::This, Binary::Against]
    } else {
        &[Binary::This]
    };
    if rounds_mode {
        for (row, list) in children.iter_mut().enumerate() {
            for &binary in binaries {
                let slow = slow_children(&bests_of(list, binary));
                for (k, _) in replacements(&slow).iter().enumerate() {
                    let tag = ChildTag {
                        binary,
                        round: k as u32 + 1,
                        replacement: true,
                    };
                    if let Some(c) = run_one(row, tag, &mut failures) {
                        list.push((tag, c));
                    }
                }
            }
        }
    }

    // Every child has run: the links go (best effort; they are only links).
    // `remove_dir_all` removes the links themselves, never what they point at.
    if let Some(Spawn::Links(dir)) = &spawn {
        let _ = std::fs::remove_dir_all(dir);
    }

    // Per row: the digest gate across every child of both binaries
    // (`DEC-091` item 9), the SLOW-CHILD lines, the record and the rounds
    // fields.
    let mut child_mismatches = Vec::new();
    let mut row_children = Vec::new();
    let mut versus = Vec::new();
    for (row, &(b, rec)) in rows.iter().enumerate() {
        let list = &children[row];
        let (body, entry) = (swept[b], records[rec].entry.clone());
        let digests: Vec<(ChildTag, u64)> = list.iter().map(|(t, c)| (*t, c.line.digest)).collect();
        child_mismatches.extend(child_digest_mismatches(body, &entry, &digests));
        let mine: Vec<ChildFigures> = list
            .iter()
            .filter(|(t, _)| t.binary == Binary::This)
            .map(|(_, c)| c.clone())
            .collect();
        if let Some(r) = merge_children(body, &entry, load_peaks[b], &mine) {
            records[rec] = r;
        }
        if !rounds_mode {
            continue;
        }
        for &binary in binaries {
            let tags: Vec<ChildTag> = list
                .iter()
                .filter(|(t, _)| t.binary == binary)
                .map(|(t, _)| *t)
                .collect();
            let bests = bests_of(list, binary);
            let fastest = bests.iter().copied().min().unwrap_or(0);
            for i in slow_children(&bests) {
                eprintln!(
                    "perf-bench: SLOW-CHILD {body} {entry} {} {:.3}x the fastest ({:.1} ms against {:.1} ms)",
                    tags[i].label(),
                    bests[i] as f64 / fastest as f64,
                    bests[i] as f64 / 1e6,
                    fastest as f64 / 1e6
                );
            }
        }
        let self_bests = bests_of(list, Binary::This);
        if !self_bests.is_empty() {
            row_children.push(RowChildren {
                body: body.to_owned(),
                entry: entry.clone(),
                slow_children: slow_children(&self_bests),
                child_best_ns: self_bests.clone(),
            });
        }
        if o.against.is_some() {
            let against_bests = bests_of(list, Binary::Against);
            if let Some(v) = versus_row(body, &entry, &self_bests, &against_bests) {
                versus.push(v);
            }
        }
    }

    let mut mismatches = partner_mismatches(&records);
    let base_rows = baseline
        .as_ref()
        .map(|(_, rows)| rows.as_slice())
        .unwrap_or(&[]);
    if baseline.is_some() {
        mismatches.extend(baseline_mismatches(&records, base_rows));
    }

    // The table.
    let get = |k: &str| m.get(k).cloned().unwrap_or_else(|| "unknown".to_owned());
    println!();
    println!(
        "machine: {}, {} ({}), {} logical cores, {} bytes, {}",
        get("model"),
        get("arch"),
        get("cpu"),
        get("logical_cores"),
        get("memory_bytes"),
        get("os")
    );
    println!("built from: {} ({})", get("built_from"), get("rustc"));
    println!(
        "{}, 1 warm-up + best and median of {} runs, threaded forms at T = {}, memory from {}",
        get("profile"),
        o.runs,
        o.threads,
        tool.map(|f| format!("{TIME_TOOL} {f}"))
            .unwrap_or_else(|| "none".to_owned())
    );
    match &baseline {
        Some((p, _)) => println!("baseline: {}", p.display()),
        None => println!("baseline: none"),
    }
    println!();
    println!("| body | entry | best ms | median ms | peak MB | footprint MB | delta MB | dst MB | digest | vs baseline |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for r in &records {
        if !r.applicable {
            println!("| {} | {} | n/a | | | | | | | |", r.body, r.entry);
            continue;
        }
        let versus = if baseline.is_none() {
            String::new()
        } else {
            match perf_bench::versus_baseline(r, base_rows) {
                Versus::New => "new".to_owned(),
                Versus::Mismatch(_) => "DIGEST MISMATCH".to_owned(),
                Versus::Same {
                    best_ratio,
                    peak_ratio,
                } => format!(
                    "time {} peak {}",
                    opt(best_ratio, |x| format!("{x:.2}x")),
                    opt(peak_ratio, |x| format!("{x:.2}x"))
                ),
            }
        };
        println!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            r.body,
            r.entry,
            opt(r.best_ns, |n| format!("{:.1}", n as f64 / 1e6)),
            opt(r.median_ns, |n| format!("{:.1}", n as f64 / 1e6)),
            opt(r.peak_rss_bytes, mb),
            opt(r.peak_footprint_bytes, mb),
            opt(r.delta_bytes(), |d| format!("{:.1}", d as f64 / 1e6)),
            opt(r.dst_bytes, mb),
            opt(r.digest, hex),
            versus
        );
    }
    if rounds_mode {
        print_rounds(o, &rows, &swept, &records, &children);
    }
    println!();
    println!(
        "sweep wall time: {:.1} s",
        sweep_start.elapsed().as_secs_f64()
    );

    let results = Results {
        machine: m,
        settings: Settings {
            runs: o.runs,
            warm_up: 1,
            threads: o.threads,
            available_parallelism: std::thread::available_parallelism()
                .ok()
                .and_then(|n| u32::try_from(n.get()).ok()),
            time_tool: tool
                .map(|f| format!("{TIME_TOOL} {f}"))
                .unwrap_or_else(|| "none".to_owned()),
        },
        records,
    };
    let report = Report {
        results,
        rounds: rounds_mode.then(|| RoundsData {
            rounds: o.rounds,
            against: o.against.as_ref().map(|p| p.display().to_string()),
            children: row_children,
            versus,
        }),
    };
    let out = if o.out.is_absolute() {
        o.out.clone()
    } else {
        std::env::current_dir()
            .map(|d| d.join(&o.out))
            .unwrap_or_else(|_| o.out.clone())
    };
    if let Some(dir) = out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match std::fs::write(&out, write_report(&report)) {
        Ok(()) => println!("results: {}", out.display()),
        Err(e) => failures.push(format!("perf-bench: ERROR writing {}: {e}", out.display())),
    }

    for m in &mismatches {
        eprintln!("{}", m.line());
    }
    for m in &child_mismatches {
        eprintln!("{}", m.line());
    }
    for f in &failures {
        eprintln!("{f}");
    }
    if mismatches.is_empty() && child_mismatches.is_empty() && failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
