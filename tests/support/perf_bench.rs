//! The pure logic of `examples/perf-bench.rs` (`SPEC-107`, `DEC-091`): the
//! `/usr/bin/time` parse, best and median, the FNV-1a-64 digest, the child
//! line, the entry list per sensor kind, the results TOML writer and reader,
//! the baseline comparison and the argument parser.
//!
//! Test-support code, shared by `#[path]` with the example and with
//! `tests/perf_bench.rs`, so every rule here is tested without a corpus or
//! `/usr/bin/time`. The example is only the wiring: spawning, the entry calls
//! and printing. The `toml` reader is a dev-dependency (`DEC-010`), which is
//! why this lives under `tests/`, not `src/`.

// Compiled into two crates (the test binary and the example); each uses a
// different subset, as with `tests/support/corpus.rs`.
#![allow(dead_code)]

use std::fmt::Write as _;
use std::path::PathBuf;

// ─────────────────────────────────────────────────────────────────────────────
// Entries
// ─────────────────────────────────────────────────────────────────────────────

/// Every entry id, in the spec's table order.
pub const ENTRIES: [&str; 11] = [
    "unpack",
    "develop",
    "colour_u16",
    "colour_f32",
    "colour_u16_threaded",
    "colour_f32_threaded",
    "srgb_plane_u16",
    "srgb_plane_f32",
    "mix_plane",
    "developed_mix",
    "developed_mix_scratch",
];

/// The entries that run on every file; the rest need a colour filter array.
pub const ANY_SENSOR: [&str; 2] = ["unpack", "develop"];

/// `(entry, applicable)` for a sensor, in table order. A non-CFA file keeps
/// the colour entries as `n/a` rows, never as errors.
pub fn entries_for(cfa: bool) -> Vec<(&'static str, bool)> {
    ENTRIES
        .iter()
        .map(|&e| (e, cfa || ANY_SENSOR.contains(&e)))
        .collect()
}

/// The pairs whose digests must agree on the same body: `(form, partner)`.
/// A threaded form must equal its single-thread form (`DEC-091` item 5), and
/// the scratch mix must equal the allocating mix (`SPEC-107` AC2).
pub const PARTNERS: [(&str, &str); 3] = [
    ("colour_u16_threaded", "colour_u16"),
    ("colour_f32_threaded", "colour_f32"),
    ("developed_mix_scratch", "developed_mix"),
];

// ─────────────────────────────────────────────────────────────────────────────
// `/usr/bin/time`
// ─────────────────────────────────────────────────────────────────────────────

/// The OS peak figures from one `/usr/bin/time` block. `None` when the line
/// is absent, never zero (`DEC-091` item 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OsPeak {
    pub rss: Option<u64>,
    pub footprint: Option<u64>,
}

/// Parse the stderr of BSD `time -l` (bytes) or GNU `time -v` (kbytes, so
/// × 1024). Other lines, including the child's own stderr, are ignored.
pub fn parse_time_output(stderr: &str) -> OsPeak {
    let mut peak = OsPeak::default();
    for line in stderr.lines() {
        let line = line.trim();
        // GNU: "Maximum resident set size (kbytes): 1035360".
        if let Some(rest) = line.strip_prefix("Maximum resident set size (kbytes):") {
            if let Ok(kb) = rest.trim().parse::<u64>() {
                peak.rss = Some(kb * 1024);
            }
            continue;
        }
        // BSD: "  1060208640  maximum resident set size".
        if let Some(n) = line.strip_suffix("maximum resident set size") {
            if let Ok(b) = n.trim().parse::<u64>() {
                peak.rss = Some(b);
            }
            continue;
        }
        if let Some(n) = line.strip_suffix("peak memory footprint") {
            if let Ok(b) = n.trim().parse::<u64>() {
                peak.footprint = Some(b);
            }
        }
    }
    peak
}

// ─────────────────────────────────────────────────────────────────────────────
// Timing and digests
// ─────────────────────────────────────────────────────────────────────────────

/// `(best, median)` of the timed runs. The median is index `len / 2` of the
/// sorted list, the rule of `examples/unpack-timing.rs`. Panics on an empty
/// list; the argument parser rejects `--runs 0`.
pub fn best_and_median(times: &[u64]) -> (u64, u64) {
    let mut sorted = times.to_vec();
    sorted.sort_unstable();
    (sorted[0], sorted[sorted.len() / 2])
}

const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a 64 over raw bytes.
pub fn fnv1a_bytes(bytes: &[u8]) -> u64 {
    let mut h = FNV_BASIS;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// FNV-1a 64 over `u16` samples as little-endian bytes: the scheme of the
/// pinned digests in `tests/leica_colour.rs`, so the two compare directly.
pub fn fnv1a_u16(samples: &[u16]) -> u64 {
    let mut h = FNV_BASIS;
    for v in samples {
        for b in v.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(FNV_PRIME);
        }
    }
    h
}

/// FNV-1a 64 over `f32` samples, each as its bits in little-endian bytes.
pub fn fnv1a_f32(samples: &[f32]) -> u64 {
    let mut h = FNV_BASIS;
    for v in samples {
        for b in v.to_bits().to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(FNV_PRIME);
        }
    }
    h
}

/// The first timed run whose digest differs from the warm-up's, as
/// `(run index from 1, its digest)`, or `None` when every run agrees.
pub fn first_run_mismatch(warm_up: u64, runs: &[u64]) -> Option<(usize, u64)> {
    runs.iter()
        .enumerate()
        .find(|&(_, &d)| d != warm_up)
        .map(|(i, &d)| (i + 1, d))
}

/// The digest as 16 lower-case hex digits.
pub fn hex(digest: u64) -> String {
    format!("{digest:016x}")
}

fn parse_hex(text: &str) -> Result<u64, String> {
    if text.len() != 16 {
        return Err(format!("digest `{text}` is not 16 hex digits"));
    }
    u64::from_str_radix(text, 16).map_err(|e| format!("digest `{text}`: {e}"))
}

// ─────────────────────────────────────────────────────────────────────────────
// The child line
// ─────────────────────────────────────────────────────────────────────────────

/// The one line a child prints on stdout.
pub const CHILD_PREFIX: &str = "perf-bench-child";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildLine {
    pub entry: String,
    pub best_ns: u64,
    pub median_ns: u64,
    pub digest: u64,
    pub dst_bytes: u64,
    pub scratch_bytes: u64,
}

pub fn format_child_line(c: &ChildLine) -> String {
    format!(
        "{CHILD_PREFIX} entry={} best_ns={} median_ns={} digest={} dst_bytes={} scratch_bytes={}",
        c.entry,
        c.best_ns,
        c.median_ns,
        hex(c.digest),
        c.dst_bytes,
        c.scratch_bytes
    )
}

/// Parse a child line. A missing or malformed field is an error naming it.
pub fn parse_child_line(line: &str) -> Result<ChildLine, String> {
    let mut words = line.split_whitespace();
    if words.next() != Some(CHILD_PREFIX) {
        return Err(format!("not a `{CHILD_PREFIX}` line: `{line}`"));
    }
    let fields: Vec<(&str, &str)> = words.filter_map(|w| w.split_once('=')).collect();
    let field = |key: &str| -> Result<&str, String> {
        fields
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| *v)
            .ok_or_else(|| format!("child line has no `{key}=` field: `{line}`"))
    };
    let number = |key: &str| -> Result<u64, String> {
        field(key)?
            .parse::<u64>()
            .map_err(|e| format!("child line field `{key}=`: {e}"))
    };
    Ok(ChildLine {
        entry: field("entry")?.to_owned(),
        best_ns: number("best_ns")?,
        median_ns: number("median_ns")?,
        digest: parse_hex(field("digest")?)
            .map_err(|e| format!("child line field `digest=`: {e}"))?,
        dst_bytes: number("dst_bytes")?,
        scratch_bytes: number("scratch_bytes")?,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Results
// ─────────────────────────────────────────────────────────────────────────────

/// One `[[result]]`: a body and an entry. Every `Option` is omitted from the
/// TOML when `None`, never written as zero (`DEC-091` item 3).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Record {
    pub body: String,
    pub entry: String,
    pub applicable: bool,
    pub best_ns: Option<u64>,
    pub median_ns: Option<u64>,
    pub peak_rss_bytes: Option<u64>,
    pub peak_footprint_bytes: Option<u64>,
    pub load_peak_rss_bytes: Option<u64>,
    pub dst_bytes: Option<u64>,
    pub scratch_bytes: Option<u64>,
    pub digest: Option<u64>,
}

impl Record {
    /// `peak − load_peak`, signed: the `unpack` row's output is the load's own
    /// plane, so its delta minus dst is negative by construction.
    pub fn delta_bytes(&self) -> Option<i64> {
        let peak = i64::try_from(self.peak_rss_bytes?).ok()?;
        let load = i64::try_from(self.load_peak_rss_bytes?).ok()?;
        Some(peak - load)
    }
}

/// `[machine]`: string values by key (sorted, as the `toml` reader returns
/// them). A value the platform cannot give is left out.
pub type Machine = std::collections::BTreeMap<String, String>;

/// `[settings]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub runs: u32,
    pub warm_up: u32,
    pub threads: u32,
    pub available_parallelism: Option<u32>,
    /// The memory tool as run, e.g. `/usr/bin/time -l`, or `none`.
    pub time_tool: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Results {
    pub machine: Machine,
    pub settings: Settings,
    pub records: Vec<Record>,
}

/// A TOML basic string.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Write the results file by hand: scalars and digests only, no pixel data.
pub fn write_results(results: &Results) -> String {
    let mut out = String::new();
    out.push_str("# perf-bench results (SPEC-107, DEC-091). Scalars and digests only.\n\n");
    out.push_str("[machine]\n");
    for (k, v) in &results.machine {
        let _ = writeln!(out, "{k} = {}", quoted(v));
    }
    let s = &results.settings;
    out.push_str("\n[settings]\n");
    let _ = writeln!(out, "runs = {}", s.runs);
    let _ = writeln!(out, "warm_up = {}", s.warm_up);
    let _ = writeln!(out, "threads = {}", s.threads);
    if let Some(p) = s.available_parallelism {
        let _ = writeln!(out, "available_parallelism = {p}");
    }
    let _ = writeln!(out, "time_tool = {}", quoted(&s.time_tool));
    for r in &results.records {
        out.push_str("\n[[result]]\n");
        let _ = writeln!(out, "body = {}", quoted(&r.body));
        let _ = writeln!(out, "entry = {}", quoted(&r.entry));
        let _ = writeln!(out, "applicable = {}", r.applicable);
        let numbers = [
            ("best_ns", r.best_ns),
            ("median_ns", r.median_ns),
            ("peak_rss_bytes", r.peak_rss_bytes),
            ("peak_footprint_bytes", r.peak_footprint_bytes),
            ("load_peak_rss_bytes", r.load_peak_rss_bytes),
            ("dst_bytes", r.dst_bytes),
            ("scratch_bytes", r.scratch_bytes),
        ];
        for (k, v) in numbers {
            if let Some(v) = v {
                let _ = writeln!(out, "{k} = {v}");
            }
        }
        if let Some(d) = r.digest {
            let _ = writeln!(out, "digest = {}", quoted(&hex(d)));
        }
    }
    out
}

fn table<'a>(doc: &'a toml::Value, key: &str) -> Result<&'a toml::value::Table, String> {
    match doc.get(key) {
        Some(toml::Value::Table(t)) => Ok(t),
        Some(_) => Err(format!("`{key}` is not a table")),
        None => Err(format!("no `[{key}]` table")),
    }
}

fn opt_u64(t: &toml::value::Table, key: &str, row: usize) -> Result<Option<u64>, String> {
    match t.get(key) {
        None => Ok(None),
        Some(toml::Value::Integer(i)) => u64::try_from(*i)
            .map(Some)
            .map_err(|_| format!("result {row}: `{key}` is negative")),
        Some(_) => Err(format!("result {row}: `{key}` is not an integer")),
    }
}

fn str_field<'a>(t: &'a toml::value::Table, key: &str, row: usize) -> Result<&'a str, String> {
    t.get(key)
        .and_then(toml::Value::as_str)
        .ok_or_else(|| format!("result {row}: no string `{key}`"))
}

/// Read a results file back with the `toml` crate.
pub fn parse_results(text: &str) -> Result<Results, String> {
    let doc: toml::Value = text.parse().map_err(|e| format!("not valid TOML: {e}"))?;
    let machine = table(&doc, "machine")?
        .iter()
        .map(|(k, v)| {
            v.as_str()
                .map(|s| (k.clone(), s.to_owned()))
                .ok_or_else(|| format!("machine `{k}` is not a string"))
        })
        .collect::<Result<Machine, String>>()?;
    let st = table(&doc, "settings")?;
    let int = |key: &str| -> Result<Option<u32>, String> {
        match st.get(key) {
            None => Ok(None),
            Some(toml::Value::Integer(i)) => u32::try_from(*i)
                .map(Some)
                .map_err(|_| format!("settings `{key}` out of range")),
            Some(_) => Err(format!("settings `{key}` is not an integer")),
        }
    };
    let need = |key: &str| -> Result<u32, String> {
        int(key)?.ok_or_else(|| format!("settings has no `{key}`"))
    };
    let settings = Settings {
        runs: need("runs")?,
        warm_up: need("warm_up")?,
        threads: need("threads")?,
        available_parallelism: int("available_parallelism")?,
        time_tool: st
            .get("time_tool")
            .and_then(toml::Value::as_str)
            .unwrap_or("none")
            .to_owned(),
    };
    let rows = match doc.get("result") {
        None => &[][..],
        Some(toml::Value::Array(a)) => &a[..],
        Some(_) => return Err("`result` is not an array of tables".to_owned()),
    };
    let mut records = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        let t = row
            .as_table()
            .ok_or_else(|| format!("result {i} is not a table"))?;
        records.push(Record {
            body: str_field(t, "body", i)?.to_owned(),
            entry: str_field(t, "entry", i)?.to_owned(),
            applicable: t
                .get("applicable")
                .and_then(toml::Value::as_bool)
                .ok_or_else(|| format!("result {i}: no boolean `applicable`"))?,
            best_ns: opt_u64(t, "best_ns", i)?,
            median_ns: opt_u64(t, "median_ns", i)?,
            peak_rss_bytes: opt_u64(t, "peak_rss_bytes", i)?,
            peak_footprint_bytes: opt_u64(t, "peak_footprint_bytes", i)?,
            load_peak_rss_bytes: opt_u64(t, "load_peak_rss_bytes", i)?,
            dst_bytes: opt_u64(t, "dst_bytes", i)?,
            scratch_bytes: opt_u64(t, "scratch_bytes", i)?,
            digest: match t.get("digest") {
                None => None,
                Some(v) => {
                    Some(parse_hex(v.as_str().ok_or_else(|| {
                        format!("result {i}: `digest` is not a string")
                    })?)?)
                }
            },
        });
    }
    Ok(Results {
        machine,
        settings,
        records,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Comparisons
// ─────────────────────────────────────────────────────────────────────────────

/// A digest that differs from what it must equal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    pub body: String,
    pub entry: String,
    pub expected: u64,
    pub got: u64,
}

impl Mismatch {
    /// The line the spec fixes (`SPEC-107` "How it works" item 5).
    pub fn line(&self) -> String {
        format!(
            "perf-bench: DIGEST MISMATCH {} {} expected {} got {}",
            self.body,
            self.entry,
            hex(self.expected),
            hex(self.got)
        )
    }
}

/// One row's comparison with the baseline.
#[derive(Debug, Clone, PartialEq)]
pub enum Versus {
    /// No baseline row for this body and entry; reported, never a failure.
    New,
    /// The digests agree (or the row is `n/a` in both). The ratios are
    /// `run / baseline`, `None` where either side lacks the figure. They are
    /// printed and never gate (`DEC-091` item 5).
    Same {
        best_ratio: Option<f64>,
        peak_ratio: Option<f64>,
    },
    Mismatch(Mismatch),
}

fn ratio(run: Option<u64>, base: Option<u64>) -> Option<f64> {
    match (run, base) {
        (Some(r), Some(b)) if b > 0 => Some(r as f64 / b as f64),
        _ => None,
    }
}

/// Compare one run row with the baseline rows. Only the digest can fail.
pub fn versus_baseline(run: &Record, baseline: &[Record]) -> Versus {
    let Some(base) = baseline
        .iter()
        .find(|b| b.body == run.body && b.entry == run.entry)
    else {
        return Versus::New;
    };
    if let (Some(expected), Some(got)) = (base.digest, run.digest) {
        if expected != got {
            return Versus::Mismatch(Mismatch {
                body: run.body.clone(),
                entry: run.entry.clone(),
                expected,
                got,
            });
        }
    }
    Versus::Same {
        best_ratio: ratio(run.best_ns, base.best_ns),
        peak_ratio: ratio(run.peak_rss_bytes, base.peak_rss_bytes),
    }
}

/// Every baseline digest mismatch in a run.
pub fn baseline_mismatches(run: &[Record], baseline: &[Record]) -> Vec<Mismatch> {
    run.iter()
        .filter_map(|r| match versus_baseline(r, baseline) {
            Versus::Mismatch(m) => Some(m),
            _ => None,
        })
        .collect()
}

/// Every [`PARTNERS`] pair on one body whose digests differ. `expected` is the
/// partner's digest, `got` the form's. A pair with either side unmeasured
/// (filtered out, `n/a`) is not compared.
pub fn partner_mismatches(run: &[Record]) -> Vec<Mismatch> {
    let digest = |body: &str, entry: &str| {
        run.iter()
            .find(|r| r.body == body && r.entry == entry)
            .and_then(|r| r.digest)
    };
    let mut out = Vec::new();
    for r in run {
        for &(form, partner) in &PARTNERS {
            if r.entry != form {
                continue;
            }
            if let (Some(got), Some(expected)) = (r.digest, digest(&r.body, partner)) {
                if got != expected {
                    out.push(Mismatch {
                        body: r.body.clone(),
                        entry: r.entry.clone(),
                        expected,
                        got,
                    });
                }
            }
        }
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────────
// Arguments
// ─────────────────────────────────────────────────────────────────────────────

pub const USAGE: &str = "usage: perf-bench [--runs N] [--threads T] [--out PATH] \
[--baseline PATH | --no-baseline] [--body S] [--entry S] [--help]";

pub const DEFAULT_RUNS: u32 = 5;
pub const DEFAULT_THREADS: u32 = 8;
pub const DEFAULT_OUT: &str = "target/perf-bench/latest.toml";
pub const DEFAULT_BASELINE: &str = "reports/perf/stage-041-baseline.toml";

/// Which baseline to compare against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BaselineChoice {
    /// `DEFAULT_BASELINE` if it exists, else none.
    Default,
    Path(PathBuf),
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub runs: u32,
    pub threads: u32,
    pub out: PathBuf,
    pub baseline: BaselineChoice,
    pub body: Option<String>,
    pub entry: Option<String>,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            runs: DEFAULT_RUNS,
            threads: DEFAULT_THREADS,
            out: PathBuf::from(DEFAULT_OUT),
            baseline: BaselineChoice::Default,
            body: None,
            entry: None,
        }
    }
}

/// The child's arguments: `--child <manifest path> <entry> <runs> <threads>`.
/// The entry may be `load` (read, parse, unpack, then exit).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildArgs {
    pub body: String,
    pub entry: String,
    pub runs: u32,
    pub threads: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Run(Options),
    Child(ChildArgs),
}

fn at_least_one(flag: &str, value: Option<&String>) -> Result<u32, String> {
    let value = value.ok_or_else(|| format!("{flag} needs a value"))?;
    match value.parse::<u32>() {
        Ok(n) if n >= 1 => Ok(n),
        _ => Err(format!("{flag} must be an integer >= 1, got `{value}`")),
    }
}

/// Parse the arguments after the program name. `Err` is a usage error (exit 2).
pub fn parse_args(args: &[String]) -> Result<Command, String> {
    if args.first().map(String::as_str) == Some("--child") {
        let [_, body, entry, runs, threads] = args else {
            return Err("--child takes <manifest path> <entry> <runs> <threads>".to_owned());
        };
        return Ok(Command::Child(ChildArgs {
            body: body.clone(),
            entry: entry.clone(),
            runs: at_least_one("--child runs", Some(runs))?,
            threads: at_least_one("--child threads", Some(threads))?,
        }));
    }
    let mut o = Options::default();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--runs" => o.runs = at_least_one(flag, it.next())?,
            "--threads" => o.threads = at_least_one(flag, it.next())?,
            "--out" => {
                o.out = PathBuf::from(it.next().ok_or("--out needs a path")?);
            }
            "--baseline" => {
                o.baseline = BaselineChoice::Path(PathBuf::from(
                    it.next().ok_or("--baseline needs a path")?,
                ));
            }
            "--no-baseline" => o.baseline = BaselineChoice::Off,
            "--body" => o.body = Some(it.next().ok_or("--body needs a value")?.clone()),
            "--entry" => o.entry = Some(it.next().ok_or("--entry needs a value")?.clone()),
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    Ok(Command::Run(o))
}
