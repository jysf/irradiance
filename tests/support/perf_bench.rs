//! The pure logic of `examples/perf-bench.rs` (`SPEC-107`, `DEC-091`): the
//! `/usr/bin/time` parse, best and median, the FNV-1a-64 digest, the child
//! line, the entry list per sensor kind, the results TOML writer and reader,
//! the baseline comparison and the argument parser; and the rounds mode
//! (`SPEC-113`): the round plan, the slow-child rule, the replacements, the
//! row statistic, the versus row, the digest check across binaries and the
//! rounds fields of the file.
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
pub const ENTRIES: [&str; 15] = [
    "unpack",
    "develop",
    "develop_threaded",
    "develop_catmull",
    "develop_catmull_threaded",
    "colour_u16",
    "colour_f32",
    "colour_u16_threaded",
    "colour_f32_threaded",
    "srgb_plane_u16",
    "srgb_plane_f32",
    "mix_plane",
    "developed_mix",
    "developed_mix_scratch",
    "developed_mix_threaded",
];

/// The entries that run on every file; the rest need a colour filter array.
pub const ANY_SENSOR: [&str; 5] = [
    "unpack",
    "develop",
    "develop_threaded",
    "develop_catmull",
    "develop_catmull_threaded",
];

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
pub const PARTNERS: [(&str, &str); 6] = [
    ("develop_threaded", "develop"),
    ("develop_catmull_threaded", "develop_catmull"),
    ("developed_mix_threaded", "developed_mix"),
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
        // GNU: "Maximum resident set size (kbytes): 976563".
        if let Some(rest) = line.strip_prefix("Maximum resident set size (kbytes):") {
            if let Ok(kb) = rest.trim().parse::<u64>() {
                peak.rss = Some(kb * 1024);
            }
            continue;
        }
        // BSD: "  1000000512  maximum resident set size".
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
/// A default sweep's file; [`write_rounds_report`] adds the rounds fields.
pub fn write_results(results: &Results) -> String {
    write_with(results, None)
}

/// The writer of both forms. With `rounds` absent the text is exactly a
/// default sweep's (`SPEC-113` AC1): every new key hangs off `rounds`.
fn write_with(results: &Results, rounds: Option<&RoundsData>) -> String {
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
    if let Some(d) = rounds {
        let _ = writeln!(out, "rounds = {}", d.rounds);
        if let Some(a) = &d.against {
            let _ = writeln!(out, "against = {}", quoted(a));
        }
    }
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
        if let Some(c) = rounds.and_then(|d| d.children_of(&r.body, &r.entry)) {
            let _ = writeln!(out, "children = {}", c.child_best_ns.len());
            let _ = writeln!(out, "child_best_ns = {}", int_array(&c.child_best_ns));
            if !c.slow_children.is_empty() {
                let _ = writeln!(out, "slow_children = {}", int_array(&c.slow_children));
            }
        }
    }
    for v in rounds.map(|d| d.versus.as_slice()).unwrap_or(&[]) {
        out.push_str("\n[[versus]]\n");
        let _ = writeln!(out, "body = {}", quoted(&v.body));
        let _ = writeln!(out, "entry = {}", quoted(&v.entry));
        let _ = writeln!(
            out,
            "self_child_best_ns = {}",
            int_array(&v.self_child_best_ns)
        );
        let _ = writeln!(
            out,
            "against_child_best_ns = {}",
            int_array(&v.against_child_best_ns)
        );
        let _ = writeln!(
            out,
            "self_slow_children = {}",
            int_array(&v.self_slow_children)
        );
        let _ = writeln!(
            out,
            "against_slow_children = {}",
            int_array(&v.against_slow_children)
        );
        let _ = writeln!(out, "self_median_ns = {}", v.self_median_ns);
        let _ = writeln!(out, "against_median_ns = {}", v.against_median_ns);
        // `{:?}` always keeps a `.` or an exponent, so TOML reads a float back
        // (`1.0`, never `1`).
        let _ = writeln!(out, "ratio = {:?}", v.ratio);
        let _ = writeln!(out, "disjoint = {}", v.disjoint);
    }
    out
}

/// A TOML array of integers.
fn int_array<T: std::fmt::Display>(values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(ToString::to_string).collect();
    format!("[{}]", items.join(", "))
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
// Rounds (`SPEC-113`, `DEC-091` items 7 to 9)
// ─────────────────────────────────────────────────────────────────────────────

/// Which executable a child ran: this one, or the `--against` one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Binary {
    This,
    Against,
}

impl Binary {
    /// The name in the report and the stderr lines.
    pub fn name(self) -> &'static str {
        match self {
            Binary::This => "self",
            Binary::Against => "against",
        }
    }
}

/// One step of a sweep, in spawn order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The body's `load` child (this binary), once, before its first row.
    Load { body: usize },
    /// One child of one row. `round` counts from 1; `row` is the index over
    /// every applicable row of the sweep, body by body.
    Child {
        round: u32,
        row: usize,
        binary: Binary,
    },
}

/// The spawn order (`DEC-091` item 7). `rows_per_body[b]` is the number of
/// applicable rows of body `b`. Rounds are outermost; within a round each row
/// runs one child of each binary back to back, the `--against` binary first
/// in odd rounds and second in even ones. Each body's load child runs once,
/// in round 1, before its first row (and even when it has no row), so one
/// round without `--against` is a default sweep's order exactly.
pub fn round_plan(rows_per_body: &[usize], rounds: u32, against: bool) -> Vec<Step> {
    let mut steps = Vec::new();
    for round in 1..=rounds {
        let order: &[Binary] = match (against, round % 2 == 1) {
            (false, _) => &[Binary::This],
            (true, true) => &[Binary::Against, Binary::This],
            (true, false) => &[Binary::This, Binary::Against],
        };
        let mut row = 0;
        for (body, &n) in rows_per_body.iter().enumerate() {
            if round == 1 {
                steps.push(Step::Load { body });
            }
            for _ in 0..n {
                for &binary in order {
                    steps.push(Step::Child { round, row, binary });
                }
                row += 1;
            }
        }
    }
    steps
}

/// The indices of the slow children among one binary's children of one row
/// (`DEC-091` item 8): `best · 100 > fastest · 120` in `u128`, where
/// `fastest` is the smallest best of the list. Strictly greater, integers
/// only, never against the median or the other binary.
pub fn slow_children(bests: &[u64]) -> Vec<usize> {
    let Some(&fastest) = bests.iter().min() else {
        return Vec::new();
    };
    let limit = u128::from(fastest) * 120;
    bests
        .iter()
        .enumerate()
        .filter(|&(_, &b)| u128::from(b) * 100 > limit)
        .map(|(i, _)| i)
        .collect()
}

/// At most this many replacement children per binary and row.
pub const MAX_REPLACEMENTS: usize = 2;

/// The slow children that get a replacement, in the order they were found:
/// the first [`MAX_REPLACEMENTS`].
pub fn replacements(slow: &[usize]) -> &[usize] {
    &slow[..slow.len().min(MAX_REPLACEMENTS)]
}

/// One binary's statistic for one row: the median of its non-slow children's
/// bests (index `len / 2` of the sorted list, `DEC-091` item 2) and their
/// range, with the slow indices it left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowStat {
    pub median_ns: u64,
    pub min_ns: u64,
    pub max_ns: u64,
    pub slow: Vec<usize>,
}

/// `None` for a row with no child. The fastest child is never slow, so the
/// non-slow list is never empty.
pub fn row_stat(bests: &[u64]) -> Option<RowStat> {
    let slow = slow_children(bests);
    let mut kept: Vec<u64> = bests
        .iter()
        .enumerate()
        .filter(|(i, _)| !slow.contains(i))
        .map(|(_, &b)| b)
        .collect();
    kept.sort_unstable();
    Some(RowStat {
        median_ns: *kept.get(kept.len() / 2)?,
        min_ns: *kept.first()?,
        max_ns: *kept.last()?,
        slow,
    })
}

/// True when the two ranges `(min, max)` do not overlap: one's maximum is
/// below the other's minimum. Touching ranges are not disjoint.
pub fn disjoint(a: (u64, u64), b: (u64, u64)) -> bool {
    a.1 < b.0 || b.1 < a.0
}

/// One row with `--against`: every child's best of each binary in spawn
/// order (replacements last), the slow indices, the two medians, their ratio
/// `self / against` and whether the non-slow ranges are disjoint.
#[derive(Debug, Clone, PartialEq)]
pub struct VersusRow {
    pub body: String,
    pub entry: String,
    pub self_child_best_ns: Vec<u64>,
    pub against_child_best_ns: Vec<u64>,
    pub self_slow_children: Vec<usize>,
    pub against_slow_children: Vec<usize>,
    pub self_median_ns: u64,
    pub against_median_ns: u64,
    pub ratio: f64,
    pub disjoint: bool,
}

/// The versus row, or `None` when either binary has no child for the row.
pub fn versus_row(
    body: &str,
    entry: &str,
    self_bests: &[u64],
    against_bests: &[u64],
) -> Option<VersusRow> {
    let s = row_stat(self_bests)?;
    let a = row_stat(against_bests)?;
    Some(VersusRow {
        body: body.to_owned(),
        entry: entry.to_owned(),
        self_child_best_ns: self_bests.to_vec(),
        against_child_best_ns: against_bests.to_vec(),
        ratio: s.median_ns as f64 / a.median_ns as f64,
        disjoint: disjoint((s.min_ns, s.max_ns), (a.min_ns, a.max_ns)),
        self_slow_children: s.slow,
        against_slow_children: a.slow,
        self_median_ns: s.median_ns,
        against_median_ns: a.median_ns,
    })
}

/// Where a child ran: its binary, and its round (from 1), or its replacement
/// number (from 1) when it re-ran a slow child after the last round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChildTag {
    pub binary: Binary,
    pub round: u32,
    pub replacement: bool,
}

impl ChildTag {
    /// `self round 3`, `against replacement 1`.
    pub fn label(&self) -> String {
        let when = if self.replacement {
            "replacement"
        } else {
            "round"
        };
        format!("{} {when} {}", self.binary.name(), self.round)
    }
}

/// A child's digest differs from its row's reference (`DEC-091` item 9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildMismatch {
    pub body: String,
    pub entry: String,
    pub child: ChildTag,
    pub expected: u64,
    pub got: u64,
}

impl ChildMismatch {
    pub fn line(&self) -> String {
        format!(
            "perf-bench: DIGEST MISMATCH {} {} expected {} got {} ({})",
            self.body,
            self.entry,
            hex(self.expected),
            hex(self.got),
            self.child.label()
        )
    }
}

/// Every child of one row, of both binaries and replacements included, whose
/// digest differs from the reference: the first child of this binary (the
/// one under test, whose digest the partner and baseline checks see), or the
/// first child when this binary has none.
pub fn child_digest_mismatches(
    body: &str,
    entry: &str,
    children: &[(ChildTag, u64)],
) -> Vec<ChildMismatch> {
    let reference = children
        .iter()
        .find(|(t, _)| t.binary == Binary::This)
        .or(children.first());
    let Some(&(_, expected)) = reference else {
        return Vec::new();
    };
    children
        .iter()
        .filter(|&&(_, d)| d != expected)
        .map(|&(child, got)| ChildMismatch {
            body: body.to_owned(),
            entry: entry.to_owned(),
            child,
            expected,
            got,
        })
        .collect()
}

/// One child's figures, as the parent merges them into a [`Record`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildFigures {
    pub line: ChildLine,
    pub peak: OsPeak,
}

/// A row's record from this binary's children (spawn order, replacements
/// last): `best_ns` the smallest best of them all, `median_ns` that child's
/// median, the peaks the largest over the children, and the digest, output
/// and scratch sizes of the first child. With one child this is exactly a
/// default sweep's record. `None` with no child.
pub fn merge_children(
    body: &str,
    entry: &str,
    load_peak_rss_bytes: Option<u64>,
    children: &[ChildFigures],
) -> Option<Record> {
    let first = children.first()?;
    let fastest = children.iter().min_by_key(|c| c.line.best_ns)?;
    let largest = |f: fn(&OsPeak) -> Option<u64>| children.iter().filter_map(|c| f(&c.peak)).max();
    Some(Record {
        body: body.to_owned(),
        entry: entry.to_owned(),
        applicable: true,
        best_ns: Some(fastest.line.best_ns),
        median_ns: Some(fastest.line.median_ns),
        peak_rss_bytes: largest(|p| p.rss),
        peak_footprint_bytes: largest(|p| p.footprint),
        load_peak_rss_bytes,
        dst_bytes: Some(first.line.dst_bytes),
        scratch_bytes: Some(first.line.scratch_bytes),
        digest: Some(first.line.digest),
    })
}

/// A `[[result]]` row's rounds fields: every child's best in spawn order and
/// the slow indices (`children` is the list's length).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowChildren {
    pub body: String,
    pub entry: String,
    pub child_best_ns: Vec<u64>,
    pub slow_children: Vec<usize>,
}

/// What a rounds run adds to the file: `[settings]` `rounds` and `against`,
/// the rows' children, and the `[[versus]]` tables.
#[derive(Debug, Clone, PartialEq)]
pub struct RoundsData {
    pub rounds: u32,
    pub against: Option<String>,
    pub children: Vec<RowChildren>,
    pub versus: Vec<VersusRow>,
}

impl RoundsData {
    fn children_of(&self, body: &str, entry: &str) -> Option<&RowChildren> {
        self.children
            .iter()
            .find(|c| c.body == body && c.entry == entry)
    }
}

/// A results file with what rounds add; `rounds` is `None` for a default
/// sweep's file (every committed report before `SPEC-113`).
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub results: Results,
    pub rounds: Option<RoundsData>,
}

/// Write a report: a default sweep's text when `rounds` is `None`.
pub fn write_report(report: &Report) -> String {
    write_with(&report.results, report.rounds.as_ref())
}

fn u64_list(t: &toml::value::Table, key: &str, what: &str) -> Result<Option<Vec<u64>>, String> {
    let Some(v) = t.get(key) else {
        return Ok(None);
    };
    let items = v
        .as_array()
        .ok_or_else(|| format!("{what}: `{key}` is not an array"))?;
    items
        .iter()
        .map(|i| {
            i.as_integer()
                .and_then(|n| u64::try_from(n).ok())
                .ok_or_else(|| format!("{what}: `{key}` holds a value that is not a u64"))
        })
        .collect::<Result<Vec<u64>, String>>()
        .map(Some)
}

fn index_list(t: &toml::value::Table, key: &str, what: &str) -> Result<Vec<usize>, String> {
    u64_list(t, key, what)?
        .unwrap_or_default()
        .into_iter()
        .map(|n| usize::try_from(n).map_err(|_| format!("{what}: `{key}` index too large")))
        .collect()
}

/// Read a report: [`parse_results`] for the default fields, plus the rounds
/// keys and the `[[versus]]` tables when `[settings]` has `rounds`.
pub fn parse_report(text: &str) -> Result<Report, String> {
    let results = parse_results(text)?;
    let doc: toml::Value = text.parse().map_err(|e| format!("not valid TOML: {e}"))?;
    let st = table(&doc, "settings")?;
    let Some(rounds) = st.get("rounds") else {
        return Ok(Report {
            results,
            rounds: None,
        });
    };
    let rounds = rounds
        .as_integer()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("settings `rounds` is not a u32")?;
    let against = match st.get("against") {
        None => None,
        Some(v) => Some(
            v.as_str()
                .ok_or("settings `against` is not a string")?
                .to_owned(),
        ),
    };
    let array = |key: &str| -> Result<&[toml::Value], String> {
        match doc.get(key) {
            None => Ok(&[]),
            Some(toml::Value::Array(a)) => Ok(&a[..]),
            Some(_) => Err(format!("`{key}` is not an array of tables")),
        }
    };
    let mut children = Vec::new();
    for (i, row) in array("result")?.iter().enumerate() {
        let what = format!("result {i}");
        let t = row
            .as_table()
            .ok_or_else(|| format!("{what} is not a table"))?;
        let Some(bests) = u64_list(t, "child_best_ns", &what)? else {
            continue;
        };
        let count = opt_u64(t, "children", i)?;
        if count != Some(bests.len() as u64) {
            return Err(format!(
                "{what}: `children` is not the length of `child_best_ns`"
            ));
        }
        children.push(RowChildren {
            body: str_field(t, "body", i)?.to_owned(),
            entry: str_field(t, "entry", i)?.to_owned(),
            child_best_ns: bests,
            slow_children: index_list(t, "slow_children", &what)?,
        });
    }
    let mut versus = Vec::new();
    for (i, row) in array("versus")?.iter().enumerate() {
        let what = format!("versus {i}");
        let t = row
            .as_table()
            .ok_or_else(|| format!("{what} is not a table"))?;
        let list = |key: &str| -> Result<Vec<u64>, String> {
            u64_list(t, key, &what)?.ok_or_else(|| format!("{what}: no `{key}`"))
        };
        let number = |key: &str| -> Result<u64, String> {
            opt_u64(t, key, i)?.ok_or_else(|| format!("{what}: no `{key}`"))
        };
        versus.push(VersusRow {
            body: str_field(t, "body", i)?.to_owned(),
            entry: str_field(t, "entry", i)?.to_owned(),
            self_child_best_ns: list("self_child_best_ns")?,
            against_child_best_ns: list("against_child_best_ns")?,
            self_slow_children: index_list(t, "self_slow_children", &what)?,
            against_slow_children: index_list(t, "against_slow_children", &what)?,
            self_median_ns: number("self_median_ns")?,
            against_median_ns: number("against_median_ns")?,
            ratio: t
                .get("ratio")
                .and_then(toml::Value::as_float)
                .ok_or_else(|| format!("{what}: no float `ratio`"))?,
            disjoint: t
                .get("disjoint")
                .and_then(toml::Value::as_bool)
                .ok_or_else(|| format!("{what}: no boolean `disjoint`"))?,
        });
    }
    Ok(Report {
        results,
        rounds: Some(RoundsData {
            rounds,
            against,
            children,
            versus,
        }),
    })
}

/// The `--against` path must be an existing file and, on Unix, have an
/// execute bit (`SPEC-122`, `SPEC-113` FU-1), checked before any child runs;
/// `Err` is a usage error (exit 2). Without the execute half, a plain file
/// passed and the run spent this binary's first-row children before every
/// `against` child failed.
pub fn check_against(path: &std::path::Path) -> Result<(), String> {
    if !path.is_file() {
        return Err(format!(
            "--against {} is not an existing file",
            path.display()
        ));
    }
    if !is_executable(path) {
        return Err(format!("--against {} is not executable", path.display()));
    }
    Ok(())
}

/// Any execute bit (owner, group or other); the OS still decides at spawn.
#[cfg(unix)]
fn is_executable(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}

/// Without Unix modes an existing file is taken as runnable.
#[cfg(not(unix))]
fn is_executable(_path: &std::path::Path) -> bool {
    true
}

/// One row of the rounds table (`SPEC-122`, `SPEC-113` FU-2). With
/// `--against`, `this` is this binary's statistic and child count and `that`
/// the `against` binary's; a binary with no child reads `no children` in its
/// median column, and the ratio and the disjoint test read `n/a`, so a row
/// the `against` binary refused (an entry it does not know, say) still shows
/// this binary's figures. Without `--against`, `that` is ignored.
pub fn rounds_row(
    body: &str,
    entry: &str,
    against: bool,
    this: Option<(&RowStat, usize)>,
    that: Option<&RowStat>,
) -> String {
    let ms = |ns: u64| format!("{:.1}", ns as f64 / 1e6);
    let median =
        |s: Option<&RowStat>| s.map_or_else(|| "no children".to_owned(), |s| ms(s.median_ns));
    let range = |s: Option<&RowStat>| {
        s.map_or_else(String::new, |s| {
            format!("{}-{}", ms(s.min_ns), ms(s.max_ns))
        })
    };
    let slow = |s: Option<&RowStat>| {
        s.map_or_else(String::new, |s| {
            let items: Vec<String> = s.slow.iter().map(ToString::to_string).collect();
            items.join(" ")
        })
    };
    let mine = this.map(|(s, _)| s);
    if !against {
        let n = this.map_or(0, |(_, n)| n);
        return format!(
            "| {body} | {entry} | {} | {} | {n} | {} |",
            median(mine),
            range(mine),
            slow(mine)
        );
    }
    let (ratio, apart) = match (mine, that) {
        (Some(s), Some(a)) => (
            format!("{:.3}", s.median_ns as f64 / a.median_ns as f64),
            disjoint((s.min_ns, s.max_ns), (a.min_ns, a.max_ns)).to_string(),
        ),
        _ => ("n/a".to_owned(), "n/a".to_owned()),
    };
    format!(
        "| {body} | {entry} | {} | {} | {ratio} | {} | {} | {apart} | {} | {} |",
        median(mine),
        median(that),
        range(mine),
        range(that),
        slow(mine),
        slow(that)
    )
}

/// The names the rounds mode spawns the two binaries through with
/// `--against` (`SPEC-113` verify): symlinks in one directory, so both
/// children start from paths of the same length. A child's start path sits on
/// its initial stack (`argv[0]` and the kernel's executable path), and its
/// length alone moved Pixel `colour_f32` about 5 % between byte-identical
/// copies (0.942x to 0.958x, disjoint, on every repeat); equal lengths gave
/// 0.998x to 1.001x. Alternation cannot cancel that bias: it follows the
/// binary, not the spawn position.
pub const SPAWN_LINKS: [&str; 2] = ["this-perf-bench", "that-perf-bench"];

/// The two link paths in `dir`: (this binary's, the `--against` one's).
/// Their lengths are equal for any `dir`.
pub fn spawn_links(dir: &std::path::Path) -> (PathBuf, PathBuf) {
    (dir.join(SPAWN_LINKS[0]), dir.join(SPAWN_LINKS[1]))
}

/// How far apart, in characters, the link folders of consecutive children are
/// padded, and the span the padding cycles through (`PATCH-006`,
/// `SPEC-122`/F-1). Equal-length links remove the difference between the two
/// binaries' start paths, but both still share one absolute length, and a
/// sensitive row has a narrow slow window in that length: SPEC-122's verify
/// read M11 `mix_plane` at about 1.59x at 99 to 107 characters and at speed at
/// 95 and 111, at a different place for each binary. Padding each round's
/// folder by a different amount spreads a run's rounds over most of the span,
/// so a window under [`LINK_PAD_STEP`] characters wide holds fewer than half
/// of them from 3 rounds, and the median is not set inside it. 17 is coprime
/// to 64, so 64 consecutive children get 64 different paddings.
pub const LINK_PAD_STEP: usize = 17;
pub const LINK_PAD_SPAN: usize = 64;

/// The padding, in characters, of child `child`'s link folder.
pub fn link_pad(child: u32) -> usize {
    (child as usize).wrapping_mul(LINK_PAD_STEP) % LINK_PAD_SPAN
}

/// A child's index for its padding: round `r` (from 1) is `r - 1`, and
/// replacement `k` (from 1) follows the `rounds` rounds, so it starts from
/// a padding no round of the run used. Both binaries share each index.
pub fn round_child(rounds: u32, round: u32, replacement: bool) -> u32 {
    let base = if replacement { rounds } else { 0 };
    base.saturating_add(round.saturating_sub(1))
}

/// [`spawn_links`] in `dir`'s sub-folder for child `child`: a name of
/// [`link_pad`]`(child) + 1` characters, so the two link paths keep equal
/// lengths and their length moves by the padding.
pub fn padded_spawn_links(dir: &std::path::Path, child: u32) -> (PathBuf, PathBuf) {
    let folder = format!("p{}", "_".repeat(link_pad(child)));
    spawn_links(&dir.join(folder))
}

// ─────────────────────────────────────────────────────────────────────────────
// Arguments
// ─────────────────────────────────────────────────────────────────────────────

pub const USAGE: &str = "usage: perf-bench [--runs N] [--threads T] [--out PATH] \
[--baseline PATH | --no-baseline] [[--body S] [--entry S]]... [--rounds N] [--against PATH] [--help]";

pub const DEFAULT_RUNS: u32 = 5;
pub const DEFAULT_THREADS: u32 = 8;
pub const DEFAULT_OUT: &str = "target/perf-bench/latest.toml";
pub const DEFAULT_BASELINE: &str = "reports/perf/stage-041-baseline.toml";
/// `--rounds` without `--against`, and with it.
pub const DEFAULT_ROUNDS: u32 = 1;
pub const DEFAULT_ROUNDS_AGAINST: u32 = 5;

/// Which baseline to compare against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BaselineChoice {
    /// `DEFAULT_BASELINE` if it exists, else none.
    Default,
    Path(PathBuf),
    Off,
}

/// One `--body` / `--entry` pair (`SPEC-122`, `SPEC-114` F-3): a substring of
/// the body's manifest path and of the entry's name; an absent half matches
/// everything.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RowFilter {
    pub body: Option<String>,
    pub entry: Option<String>,
}

/// Whether any pair selects the body (`None` entry halves aside): no pair
/// selects every body.
pub fn selects_body(filters: &[RowFilter], body: &str) -> bool {
    filters.is_empty()
        || filters
            .iter()
            .any(|f| f.body.as_deref().is_none_or(|b| body.contains(b)))
}

/// Whether any pair selects the row `(body, entry)`: both halves match the
/// same pair. No pair selects every row.
pub fn selects(filters: &[RowFilter], body: &str, entry: &str) -> bool {
    filters.is_empty()
        || filters.iter().any(|f| {
            f.body.as_deref().is_none_or(|b| body.contains(b))
                && f.entry.as_deref().is_none_or(|e| entry.contains(e))
        })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub runs: u32,
    pub threads: u32,
    pub out: PathBuf,
    pub baseline: BaselineChoice,
    /// The `--body` / `--entry` pairs (`SPEC-122`); empty sweeps every row.
    pub filters: Vec<RowFilter>,
    /// Children per applicable row per binary (`DEC-091` item 7).
    pub rounds: u32,
    /// Another `perf-bench` executable whose children alternate with this
    /// one's.
    pub against: Option<PathBuf>,
}

impl Options {
    /// More than one round or `--against`: the report gains the rounds
    /// fields. Otherwise the sweep is a default one, byte for byte.
    pub fn rounds_mode(&self) -> bool {
        self.rounds > 1 || self.against.is_some()
    }
}

impl Default for Options {
    fn default() -> Options {
        Options {
            runs: DEFAULT_RUNS,
            threads: DEFAULT_THREADS,
            out: PathBuf::from(DEFAULT_OUT),
            baseline: BaselineChoice::Default,
            filters: Vec::new(),
            rounds: DEFAULT_ROUNDS,
            against: None,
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
    let mut rounds = None;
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
            // Each half fills the last pair's empty slot, else starts a pair.
            "--body" => {
                let v = it.next().ok_or("--body needs a value")?.clone();
                match o.filters.last_mut() {
                    Some(f) if f.body.is_none() => f.body = Some(v),
                    _ => o.filters.push(RowFilter {
                        body: Some(v),
                        entry: None,
                    }),
                }
            }
            "--entry" => {
                let v = it.next().ok_or("--entry needs a value")?.clone();
                match o.filters.last_mut() {
                    Some(f) if f.entry.is_none() => f.entry = Some(v),
                    _ => o.filters.push(RowFilter {
                        body: None,
                        entry: Some(v),
                    }),
                }
            }
            "--rounds" => rounds = Some(at_least_one(flag, it.next())?),
            "--against" => {
                o.against = Some(PathBuf::from(it.next().ok_or("--against needs a path")?));
            }
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    // An explicit `--rounds` wins; else 5 with `--against`, 1 without.
    o.rounds = rounds.unwrap_or(if o.against.is_some() {
        DEFAULT_ROUNDS_AGAINST
    } else {
        DEFAULT_ROUNDS
    });
    Ok(Command::Run(o))
}
