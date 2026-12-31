//! Tier-A tests of `examples/perf-bench.rs`'s logic (`SPEC-107`, `DEC-091`).
//! No corpus and no `/usr/bin/time` needed, so CI runs them.

#[path = "support/perf_bench.rs"]
mod perf_bench;

use perf_bench::*;

/// A macOS `/usr/bin/time -l` stderr in the shape SPEC-107's design probe
/// recorded (2026-11-28), with the child's own line ahead of it. The figures
/// are synthetic (`PATCH-008`: the probe's were measured on a `-PB` file).
const BSD_Q3_COLOUR: &str = "\
        4.50 real         4.30 user         0.20 sys
          1000000512  maximum resident set size
                   0  average shared memory size
                   0  average unshared data size
                   0  average unshared stack size
              250000  page reclaims
                   1  page faults
                   0  swaps
                   0  block input operations
                   0  block output operations
                   0  messages sent
                   0  messages received
                   0  signals received
                   0  voluntary context switches
                 400  involuntary context switches
         50000000000  instructions retired
         15000000000  cycles elapsed
          999999488  peak memory footprint
";

/// A GNU `time -v` block. 976563 kB × 1024 = 1,000,000,512 B, and 976563
/// does not divide the bytes figure, so a missing × 1024 fails.
const GNU_V: &str = "\
\tCommand being timed: \"perf-bench --child x colour_u16 5 8\"
\tUser time (seconds): 4.30
\tSystem time (seconds): 0.20
\tPercent of CPU this job got: 99%
\tElapsed (wall clock) time (h:mm:ss or m:ss): 0:04.50
\tAverage resident set size (kbytes): 0
\tMaximum resident set size (kbytes): 976563
\tMinor (reclaiming a frame) page faults: 250000
\tExit status: 0
";

#[test]
fn parses_bsd_time_l_peak_and_footprint() {
    let p = parse_time_output(BSD_Q3_COLOUR);
    assert_eq!(p.rss, Some(1_000_000_512));
    assert_eq!(p.footprint, Some(999_999_488));
}

#[test]
fn parses_gnu_time_v_kbytes_times_1024() {
    let p = parse_time_output(GNU_V);
    assert_eq!(p.rss, Some(1_000_000_512));
    assert_eq!(p.footprint, None);
}

#[test]
fn no_rss_line_is_none_not_zero() {
    let p = parse_time_output(
        "        4.50 real         4.30 user         0.20 sys\nsome child noise\n",
    );
    assert_eq!(p.rss, None);
    assert_eq!(p.footprint, None);
}

#[test]
fn best_and_median_odd_and_even() {
    assert_eq!(best_and_median(&[5, 1, 3]), (1, 3));
    // Sorted [1, 2, 3, 4]: index len / 2 = 2 is 3; (len − 1) / 2 would be 2.
    assert_eq!(best_and_median(&[4, 1, 3, 2]), (1, 3));
}

/// FNV-1a 64 over bytes, from the constants, independent of the module.
fn reference_fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[test]
fn digest_is_the_pinned_tests_fnv1a() {
    assert_eq!(fnv1a_u16(&[]), 0xcbf2_9ce4_8422_2325);
    // Little-endian: 0x0102 hashes as [0x02, 0x01].
    assert_eq!(fnv1a_u16(&[0x0102]), reference_fnv(&[0x02, 0x01]));
    assert_ne!(fnv1a_u16(&[0x0102]), reference_fnv(&[0x01, 0x02]));
    assert_eq!(fnv1a_bytes(&[0x02, 0x01]), reference_fnv(&[0x02, 0x01]));
}

#[test]
fn f32_digest_hashes_the_bits() {
    assert_ne!(fnv1a_f32(&[-0.0]), fnv1a_f32(&[0.0]));
    assert_eq!(
        fnv1a_f32(&[1.0]),
        reference_fnv(&1.0f32.to_bits().to_le_bytes())
    );
}

#[test]
fn child_line_round_trips() {
    let c = ChildLine {
        entry: "colour_u16".to_owned(),
        best_ns: 4_512_000_123,
        median_ns: 4_600_000_000,
        digest: 0x0123_4567_89ab_cdef,
        dst_bytes: 300_000_000,
        scratch_bytes: 0,
    };
    let line = format_child_line(&c);
    assert!(line.contains("digest=0123456789abcdef"), "{line}");
    assert_eq!(parse_child_line(&line), Ok(c));

    let missing =
        "perf-bench-child entry=develop best_ns=1 median_ns=2 dst_bytes=3 scratch_bytes=0";
    let err = parse_child_line(missing).expect_err("a line without digest= must not parse");
    assert!(err.contains("digest"), "the error names the field: {err}");
}

fn record(body: &str, entry: &str, footprint: Option<u64>, digest: u64) -> Record {
    Record {
        body: body.to_owned(),
        entry: entry.to_owned(),
        applicable: true,
        best_ns: Some(4_512_000_123),
        median_ns: Some(4_600_000_000),
        peak_rss_bytes: Some(1_000_000_512),
        peak_footprint_bytes: footprint,
        load_peak_rss_bytes: Some(200_000_000),
        dst_bytes: Some(300_000_000),
        scratch_bytes: Some(0),
        digest: Some(digest),
    }
}

fn results(records: Vec<Record>) -> Results {
    Results {
        machine: [
            ("model".to_owned(), "Mac16,8".to_owned()),
            ("cpu".to_owned(), "Apple M4 Pro \"quoted\"".to_owned()),
        ]
        .into_iter()
        .collect(),
        settings: Settings {
            runs: 5,
            warm_up: 1,
            threads: 8,
            available_parallelism: Some(14),
            time_tool: "/usr/bin/time -l".to_owned(),
        },
        records,
    }
}

#[test]
fn results_toml_round_trips_and_omits_absent_fields() {
    let with = record(
        "SYNTHETIC-Q3/body.dng",
        "colour_u16",
        Some(999_999_488),
        0x0123_4567_89ab_cdef,
    );
    let without = record(
        "LEICA-Q2/L1000750.DNG",
        "colour_u16",
        None,
        0x15fd_e0a3_aad3_b45e,
    );
    let na = Record {
        body: "LEICA-Q2-MONO/L1021223.DNG".to_owned(),
        entry: "colour_u16".to_owned(),
        ..Record::default()
    };
    let r = results(vec![with, without, na]);
    let text = write_results(&r);
    assert_eq!(parse_results(&text), Ok(r));

    // Through the `toml` crate directly: the None record has no footprint key,
    // and the n/a record has no number at all.
    let doc: toml::Value = text.parse().expect("valid TOML");
    let rows = doc["result"].as_array().expect("[[result]]");
    assert!(rows[0].get("peak_footprint_bytes").is_some());
    assert!(rows[1].get("peak_footprint_bytes").is_none());
    assert_eq!(
        rows[2].as_table().map(|t| t.len()),
        Some(3),
        "{:?}",
        rows[2]
    );
}

#[test]
fn baseline_mismatch_names_body_and_entry() {
    let base = vec![
        record(
            "LEICA-Q2/L1000750.DNG",
            "colour_u16",
            None,
            0x15fd_e0a3_aad3_b45e,
        ),
        record(
            "LEICA-Q2/L1000750.DNG",
            "developed_mix",
            None,
            0x0ade_8942_5f87_6db3,
        ),
    ];
    let mut run = base.clone();
    run[0].digest = Some(0x15fd_e0a3_aad3_b45f);
    // Time and memory differ wildly too; they never fail a run.
    run[1].best_ns = Some(1);
    run[1].peak_rss_bytes = Some(1);
    let m = baseline_mismatches(&run, &base);
    assert_eq!(
        m,
        vec![Mismatch {
            body: "LEICA-Q2/L1000750.DNG".to_owned(),
            entry: "colour_u16".to_owned(),
            expected: 0x15fd_e0a3_aad3_b45e,
            got: 0x15fd_e0a3_aad3_b45f,
        }]
    );
    assert_eq!(
        m[0].line(),
        "perf-bench: DIGEST MISMATCH LEICA-Q2/L1000750.DNG colour_u16 expected 15fde0a3aad3b45e got 15fde0a3aad3b45f"
    );
}

#[test]
fn row_absent_from_baseline_is_new_not_a_mismatch() {
    let base = vec![record("LEICA-Q2/L1000750.DNG", "colour_u16", None, 1)];
    let run = vec![record("SYNTHETIC-Q3/body.dng", "colour_u16", None, 2)];
    assert_eq!(versus_baseline(&run[0], &base), Versus::New);
    assert!(baseline_mismatches(&run, &base).is_empty());
}

#[test]
fn entries_for_cfa_and_mono() {
    let cfa: Vec<&str> = entries_for(true)
        .iter()
        .map(|&(e, applicable)| {
            assert!(applicable, "{e}");
            e
        })
        .collect();
    assert_eq!(
        cfa,
        [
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
        ]
    );
    let mono = entries_for(false);
    assert_eq!(mono.len(), 15);
    let measured: Vec<&str> = mono.iter().filter(|e| e.1).map(|e| e.0).collect();
    assert_eq!(
        measured,
        [
            "unpack",
            "develop",
            "develop_threaded",
            "develop_catmull",
            "develop_catmull_threaded",
        ]
    );
    assert_eq!(mono.iter().filter(|e| !e.1).count(), 10);
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn usage_rejects_zero_and_junk() {
    for bad in [
        &["--runs", "0"][..],
        &["--threads", "0"],
        &["--runs", "x"],
        &["--frobnicate"],
        &["--runs"],
    ] {
        assert!(
            parse_args(&args(bad)).is_err(),
            "{bad:?} must be a usage error"
        );
    }
    let Ok(Command::Run(o)) = parse_args(&[]) else {
        panic!("no arguments is a run");
    };
    assert_eq!(o.runs, 5);
    assert_eq!(o.threads, 8);
    assert_eq!(
        o.out,
        std::path::PathBuf::from("target/perf-bench/latest.toml")
    );
    assert_eq!(o.baseline, BaselineChoice::Default);
    assert!(o.filters.is_empty(), "no filter sweeps every row");
    assert_eq!(parse_args(&args(&["--help"])), Ok(Command::Help));
    assert!(matches!(
        parse_args(&args(&["--no-baseline"])),
        Ok(Command::Run(Options {
            baseline: BaselineChoice::Off,
            ..
        }))
    ));
}

// Beyond the spec's twelve: the other two digest gates (DEC-091 item 5).

#[test]
fn threaded_or_scratch_partner_mismatch_is_named() {
    let body = "SYNTHETIC-Q3/body.dng";
    let mut run = vec![
        record(body, "colour_u16", None, 10),
        record(body, "colour_u16_threaded", None, 10),
        record(body, "colour_f32", None, 20),
        record(body, "colour_f32_threaded", None, 20),
        record(body, "developed_mix", None, 30),
        record(body, "developed_mix_scratch", None, 30),
    ];
    assert!(partner_mismatches(&run).is_empty());
    run[3].digest = Some(21);
    run[5].digest = Some(31);
    let m = partner_mismatches(&run);
    assert_eq!(m.len(), 2, "{m:?}");
    assert_eq!(
        (m[0].entry.as_str(), m[0].expected, m[0].got),
        ("colour_f32_threaded", 20, 21)
    );
    assert_eq!(
        (m[1].entry.as_str(), m[1].expected, m[1].got),
        ("developed_mix_scratch", 30, 31)
    );
}

#[test]
fn a_timed_run_that_differs_from_the_warm_up_is_found() {
    assert_eq!(first_run_mismatch(7, &[7, 7, 7]), None);
    assert_eq!(first_run_mismatch(7, &[7, 8, 9]), Some((2, 8)));
}

// Added at verify: each one kills a hand mutant of the module that the
// fourteen above let through (SPEC-107 verify, HANDOFF-216).

#[test]
fn child_args_are_positional_and_exact() {
    // Distinct runs and threads, so a swap shows.
    assert_eq!(
        parse_args(&args(&[
            "--child",
            "SYNTHETIC-Q3/body.dng",
            "colour_u16_threaded",
            "5",
            "8"
        ])),
        Ok(Command::Child(ChildArgs {
            body: "SYNTHETIC-Q3/body.dng".to_owned(),
            entry: "colour_u16_threaded".to_owned(),
            runs: 5,
            threads: 8,
        }))
    );
    for bad in [
        &["--child", "body", "entry", "5"][..],
        &["--child", "body", "entry", "5", "8", "extra"],
        &["--child", "body", "entry", "0", "8"],
        &["--child", "body", "entry", "5", "0"],
    ] {
        assert!(parse_args(&args(bad)).is_err(), "{bad:?}");
    }
}

#[test]
fn each_flag_value_reaches_its_own_field() {
    let Ok(Command::Run(o)) = parse_args(&args(&[
        "--runs",
        "3",
        "--threads",
        "2",
        "--out",
        "/tmp/out.toml",
        "--baseline",
        "/tmp/base.toml",
        "--body",
        "Q3",
        "--entry",
        "mix",
    ])) else {
        panic!("a valid flag list is a run");
    };
    assert_eq!((o.runs, o.threads), (3, 2));
    assert_eq!(o.out, std::path::PathBuf::from("/tmp/out.toml"));
    assert_eq!(
        o.baseline,
        BaselineChoice::Path(std::path::PathBuf::from("/tmp/base.toml"))
    );
    assert_eq!(o.filters, vec![filter(Some("Q3"), Some("mix"))]);
}

#[test]
fn partners_compare_only_on_the_same_body() {
    // Each body agrees with itself; the bodies differ from each other, as
    // they do in every sweep.
    let run = vec![
        record("LEICA-Q2/L1000750.DNG", "colour_u16", None, 10),
        record("LEICA-Q2/L1000750.DNG", "colour_u16_threaded", None, 10),
        record("SYNTHETIC-Q3/body.dng", "colour_u16", None, 20),
        record("SYNTHETIC-Q3/body.dng", "colour_u16_threaded", None, 20),
    ];
    assert_eq!(partner_mismatches(&run), Vec::<Mismatch>::new());
}

#[test]
fn delta_is_peak_minus_load_and_ratios_are_run_over_baseline() {
    // A synthetic colour row (PATCH-008): 1,000,000,512 − 200,000,000.
    let base = record("SYNTHETIC-Q3/body.dng", "colour_u16", None, 1);
    assert_eq!(base.delta_bytes(), Some(800_000_512));
    // The unpack row's delta can be negative; it stays signed.
    let mut unpack = base.clone();
    unpack.peak_rss_bytes = Some(199_942_464);
    assert_eq!(unpack.delta_bytes(), Some(-57_536));
    unpack.load_peak_rss_bytes = None;
    assert_eq!(unpack.delta_bytes(), None);

    // Twice as slow at three quarters of the peak: the two ratios differ, so
    // a swapped or inverted one shows.
    let mut run = base.clone();
    run.best_ns = base.best_ns.map(|t| t * 2);
    run.peak_rss_bytes = base.peak_rss_bytes.map(|p| p / 4 * 3);
    assert_eq!(
        versus_baseline(&run, &[base]),
        Versus::Same {
            best_ratio: Some(2.0),
            peak_ratio: Some(0.75),
        }
    );
}

#[test]
fn child_line_rejects_a_foreign_prefix_and_a_short_digest() {
    let good = "perf-bench-child entry=develop best_ns=1 median_ns=2 \
digest=00000000000000ab dst_bytes=3 scratch_bytes=0";
    assert!(parse_child_line(good).is_ok());
    let short = good.replace("digest=00000000000000ab", "digest=ab");
    let err = parse_child_line(&short).expect_err("a short digest must not parse");
    assert!(err.contains("digest"), "{err}");
    let foreign = good.replace("perf-bench-child", "perf-bench");
    assert!(parse_child_line(&foreign).is_err());
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-113: rounds, `--against`, slow children (`DEC-091` items 7 to 9)
// ─────────────────────────────────────────────────────────────────────────────

/// Today's `write_results` text for `results(...)` over a full record, one
/// without a footprint and an `n/a` one, taken from `origin/main` 2cf471c's
/// writer (SPEC-113 build, 2026-12-01).
const TODAYS_TOML: &str = r#"# perf-bench results (SPEC-107, DEC-091). Scalars and digests only.

[machine]
cpu = "Apple M4 Pro \"quoted\""
model = "Mac16,8"

[settings]
runs = 5
warm_up = 1
threads = 8
available_parallelism = 14
time_tool = "/usr/bin/time -l"

[[result]]
body = "SYNTHETIC-Q3/body.dng"
entry = "colour_u16"
applicable = true
best_ns = 4512000123
median_ns = 4600000000
peak_rss_bytes = 1000000512
peak_footprint_bytes = 999999488
load_peak_rss_bytes = 200000000
dst_bytes = 300000000
scratch_bytes = 0
digest = "0123456789abcdef"

[[result]]
body = "LEICA-Q2/L1000750.DNG"
entry = "colour_u16"
applicable = true
best_ns = 4512000123
median_ns = 4600000000
peak_rss_bytes = 1000000512
load_peak_rss_bytes = 200000000
dst_bytes = 300000000
scratch_bytes = 0
digest = "15fde0a3aad3b45e"

[[result]]
body = "LEICA-Q2-MONO/L1021223.DNG"
entry = "colour_u16"
applicable = false
"#;

fn todays_results() -> Results {
    let with = record(
        "SYNTHETIC-Q3/body.dng",
        "colour_u16",
        Some(999_999_488),
        0x0123_4567_89ab_cdef,
    );
    let without = record(
        "LEICA-Q2/L1000750.DNG",
        "colour_u16",
        None,
        0x15fd_e0a3_aad3_b45e,
    );
    let na = Record {
        body: "LEICA-Q2-MONO/L1021223.DNG".to_owned(),
        entry: "colour_u16".to_owned(),
        ..Record::default()
    };
    results(vec![with, without, na])
}

#[test]
fn a_default_sweep_writes_todays_toml() {
    let r = todays_results();
    assert_eq!(write_results(&r), TODAYS_TOML);
    // A report without rounds data is the same text: no new key.
    let report = Report {
        results: r,
        rounds: None,
    };
    assert_eq!(write_report(&report), TODAYS_TOML);
    assert_eq!(parse_report(TODAYS_TOML), Ok(report));
    // One child per row merges to exactly the record a default sweep wrote.
    let c = ChildFigures {
        line: ChildLine {
            entry: "colour_u16".to_owned(),
            best_ns: 4_512_000_123,
            median_ns: 4_600_000_000,
            digest: 0x0123_4567_89ab_cdef,
            dst_bytes: 300_000_000,
            scratch_bytes: 0,
        },
        peak: OsPeak {
            rss: Some(1_000_000_512),
            footprint: Some(999_999_488),
        },
    };
    assert_eq!(
        merge_children(
            "SYNTHETIC-Q3/body.dng",
            "colour_u16",
            Some(200_000_000),
            &[c]
        ),
        Some(todays_results().records[0].clone())
    );
    // A default `Options` is not rounds mode.
    assert!(!Options::default().rounds_mode());
}

#[test]
fn every_committed_report_still_parses() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/perf");
    let mut seen = 0;
    for e in std::fs::read_dir(&dir).expect("reports/perf") {
        let path = e.expect("dir entry").path();
        if path.extension().and_then(|x| x.to_str()) != Some("toml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("readable");
        let old = parse_results(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let new = parse_report(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(!old.records.is_empty(), "{}", path.display());
        assert_eq!(new.results, old, "{}", path.display());
        assert_eq!(new.rounds, None, "{}", path.display());
        seen += 1;
    }
    assert!(seen >= 6, "the six committed reports, found {seen}");
}

/// `Child` shorthand: round, row, `'a'` against or `'s'` self.
fn ch(round: u32, row: usize, b: char) -> Step {
    Step::Child {
        round,
        row,
        binary: if b == 'a' {
            Binary::Against
        } else {
            Binary::This
        },
    }
}

fn load(body: usize) -> Step {
    Step::Load { body }
}

#[test]
fn the_round_plan_alternates_the_first_binary() {
    // Three rows over three bodies (2, 0 and 1 rows): the empty body still
    // gets its load child, as a default sweep does.
    let bodies = [2, 0, 1];
    let mut alone = vec![
        load(0),
        ch(1, 0, 's'),
        ch(1, 1, 's'),
        load(1),
        load(2),
        ch(1, 2, 's'),
    ];
    for r in 2..=4 {
        alone.extend([ch(r, 0, 's'), ch(r, 1, 's'), ch(r, 2, 's')]);
    }
    assert_eq!(round_plan(&bodies, 4, false), alone);

    let against = vec![
        load(0),
        ch(1, 0, 'a'),
        ch(1, 0, 's'),
        ch(1, 1, 'a'),
        ch(1, 1, 's'),
        load(1),
        load(2),
        ch(1, 2, 'a'),
        ch(1, 2, 's'),
        ch(2, 0, 's'),
        ch(2, 0, 'a'),
        ch(2, 1, 's'),
        ch(2, 1, 'a'),
        ch(2, 2, 's'),
        ch(2, 2, 'a'),
        ch(3, 0, 'a'),
        ch(3, 0, 's'),
        ch(3, 1, 'a'),
        ch(3, 1, 's'),
        ch(3, 2, 'a'),
        ch(3, 2, 's'),
        ch(4, 0, 's'),
        ch(4, 0, 'a'),
        ch(4, 1, 's'),
        ch(4, 1, 'a'),
        ch(4, 2, 's'),
        ch(4, 2, 'a'),
    ];
    assert_eq!(round_plan(&bodies, 4, true), against);

    // One round alone is a default sweep's order: each load, then its rows.
    assert_eq!(
        round_plan(&bodies, 1, false),
        vec![
            load(0),
            ch(1, 0, 's'),
            ch(1, 1, 's'),
            load(1),
            load(2),
            ch(1, 2, 's')
        ]
    );
}

#[test]
fn a_child_over_1_20x_the_fastest_is_slow() {
    let none: Vec<usize> = Vec::new();
    let cases: [(&[u64], Vec<usize>); 11] = [
        // The largest ratio in the 1,064 children of the by-hand rounds.
        (&[1000, 1127], none.clone()),
        // The boundary is not slow; one past it is.
        (&[1000, 1200], none.clone()),
        (&[1000, 1201], vec![1]),
        // SPEC-110's verify's slow mode, 1.25x to 1.35x.
        (&[1300, 1000, 1010, 1250, 1020], vec![0, 3]),
        (&[1000, 1000], none.clone()),
        // 1.16x: slow only at a 1.15x threshold.
        (&[1000, 1160], none.clone()),
        // No overflow at the top of u64.
        (&[u64::MAX, u64::MAX - 1], none.clone()),
        // 2^55 and a best just over 1.2x of it: f64 rounds the product up
        // past the second value and says no; the integer rule says yes.
        (&[36_028_797_018_963_968, 43_234_556_422_756_762], vec![1]),
        // Against the fastest 1,210 is 1.21x; against the median 1,110 it
        // would be 1.09x.
        (&[1000, 1100, 1110, 1120, 1210], vec![4]),
        // One child, and none: no slow child.
        (&[5000], none.clone()),
        (&[], none.clone()),
    ];
    for (bests, want) in cases {
        assert_eq!(slow_children(bests), want, "{bests:?}");
    }
    // The f64 form really does disagree on the large fixture (the reason it
    // is there).
    let (f, b) = (36_028_797_018_963_968_u64, 43_234_556_422_756_762_u64);
    assert!(b as f64 <= f as f64 * 1.2);
}

#[test]
fn slow_children_get_at_most_two_replacements() {
    for (slow, want) in [
        (&[][..], 0),
        (&[3][..], 1),
        (&[0, 3][..], 2),
        (&[0, 2, 4][..], 2),
    ] {
        assert_eq!(replacements(slow).len(), want, "{slow:?}");
    }
    // In the order found: the first two.
    assert_eq!(replacements(&[0, 2, 4]), &[0, 2]);

    // A replacement that is itself slow: the rule over all the children
    // keeps both the original and the replacement out.
    let mut bests = vec![1000, 1300];
    assert_eq!(replacements(&slow_children(&bests)), &[1]);
    bests.push(1250);
    assert_eq!(slow_children(&bests), vec![1, 2]);
    assert_eq!(row_stat(&bests).map(|s| s.median_ns), Some(1000));

    // A fast replacement can make an earlier child slow: the rule is applied
    // again over every child.
    let bests = [1250, 1100, 1300, 1000];
    assert_eq!(slow_children(&bests), vec![0, 2]);
}

#[test]
fn the_statistic_is_the_median_of_the_non_slow_children() {
    // Five children, one slow: the median of four is index 2 of the sorted
    // four.
    let s = row_stat(&[1000, 1300, 1030, 1010, 1020]).expect("children");
    assert_eq!(
        s,
        RowStat {
            median_ns: 1020,
            min_ns: 1000,
            max_ns: 1030,
            slow: vec![1],
        }
    );
    // Three slow: index 1 of the two non-slow is 1,040; over all five it
    // would be 1,400.
    let s = row_stat(&[1000, 1040, 1400, 1420, 1440]).expect("children");
    assert_eq!(s.median_ns, 1040);
    assert_eq!((s.min_ns, s.max_ns), (1000, 1040));
    assert_eq!(s.slow, vec![2, 3, 4]);
    // An even count with none slow: index len / 2.
    assert_eq!(
        row_stat(&[1004, 1001, 1003, 1002]).map(|s| s.median_ns),
        Some(1003)
    );
    assert_eq!(row_stat(&[]), None);
}

#[test]
fn versus_ratio_ranges_and_disjoint() {
    // Overlapping ranges.
    let v = versus_row("B", "e", &[1000, 1100, 1050], &[1080, 1000, 1200]).expect("rows");
    assert_eq!((v.self_median_ns, v.against_median_ns), (1050, 1080));
    assert!((v.ratio - 1050.0 / 1080.0).abs() < 1e-12);
    assert!(!v.disjoint);
    // Disjoint each way.
    let v = versus_row("B", "e", &[800, 810, 820], &[1000, 1010, 1020]).expect("rows");
    assert!(v.disjoint);
    assert!((v.ratio - 0.8019_8019_8019_802).abs() < 1e-12);
    let v = versus_row("B", "e", &[1000, 1010, 1020], &[800, 810, 820]).expect("rows");
    assert!(v.disjoint);
    // Touching (one's maximum equals the other's minimum): not disjoint.
    assert!(!disjoint((800, 1000), (1000, 1100)));
    assert!(!disjoint((1000, 1100), (800, 1000)));
    assert!(disjoint((800, 999), (1000, 1100)));
    // The slow child is out of the range: against [1000, 1010, 1500] has
    // range 1000-1010, so self 1020-1030 is disjoint.
    let v = versus_row("B", "e", &[1020, 1030], &[1000, 1010, 1500]).expect("rows");
    assert_eq!(v.against_slow_children, vec![2]);
    assert!(v.disjoint);
    assert_eq!(v.against_child_best_ns, vec![1000, 1010, 1500]);
    // No children on a side: no row.
    assert_eq!(versus_row("B", "e", &[1], &[]), None);
}

fn tag(binary: Binary, round: u32, replacement: bool) -> ChildTag {
    ChildTag {
        binary,
        round,
        replacement,
    }
}

#[test]
fn a_differing_child_digest_is_a_named_mismatch() {
    let (a, b) = (0xaaaa, 0xbbbb);
    // One `against` child of four differs.
    let children = [
        (tag(Binary::Against, 1, false), a),
        (tag(Binary::This, 1, false), a),
        (tag(Binary::This, 2, false), a),
        (tag(Binary::Against, 2, false), b),
    ];
    let m = child_digest_mismatches("LEICA-Q2/L1000750.DNG", "develop", &children);
    assert_eq!(
        m,
        vec![ChildMismatch {
            body: "LEICA-Q2/L1000750.DNG".to_owned(),
            entry: "develop".to_owned(),
            child: tag(Binary::Against, 2, false),
            expected: a,
            got: b,
        }]
    );
    assert_eq!(
        m[0].line(),
        "perf-bench: DIGEST MISMATCH LEICA-Q2/L1000750.DNG develop expected \
000000000000aaaa got 000000000000bbbb (against round 2)"
    );
    // Every `against` child agrees with the others of its binary and not
    // with this binary: each is named (a check within one binary finds none).
    let children = [
        (tag(Binary::Against, 1, false), b),
        (tag(Binary::This, 1, false), a),
        (tag(Binary::This, 2, false), a),
        (tag(Binary::Against, 2, false), b),
    ];
    let m = child_digest_mismatches("B", "e", &children);
    let named: Vec<String> = m.iter().map(|x| x.child.label()).collect();
    assert_eq!(named, ["against round 1", "against round 2"]);
    assert!(m.iter().all(|x| x.expected == a && x.got == b));
    // A replacement is checked too.
    let children = [
        (tag(Binary::This, 1, false), a),
        (tag(Binary::This, 1, true), b),
    ];
    let m = child_digest_mismatches("B", "e", &children);
    assert_eq!(m.len(), 1);
    assert!(
        m[0].line().ends_with("(self replacement 1)"),
        "{}",
        m[0].line()
    );
    // All equal: nothing.
    let children = [
        (tag(Binary::Against, 1, false), a),
        (tag(Binary::This, 1, false), a),
    ];
    assert!(child_digest_mismatches("B", "e", &children).is_empty());
}

#[test]
fn rounds_fields_and_versus_tables_round_trip() {
    // The record's builder: best the smallest over the children, its median,
    // the peaks the LARGEST (here not the fastest child's), the first's
    // digest and sizes.
    let child = |best, median, rss, footprint| ChildFigures {
        line: ChildLine {
            entry: "colour_u16".to_owned(),
            best_ns: best,
            median_ns: median,
            digest: 0x0123_4567_89ab_cdef,
            dst_bytes: 300_000_000,
            scratch_bytes: 0,
        },
        peak: OsPeak {
            rss: Some(rss),
            footprint,
        },
    };
    let merged = merge_children(
        "SYNTHETIC-Q3/body.dng",
        "colour_u16",
        Some(200_000_000),
        &[
            child(4_100, 4_200, 1_060_000_000, Some(1_059_000_000)),
            child(4_000, 4_050, 1_050_000_000, None),
            child(5_000, 5_100, 1_061_000_000, Some(1_058_000_000)),
        ],
    )
    .expect("children");
    assert_eq!(merged.best_ns, Some(4_000));
    assert_eq!(merged.median_ns, Some(4_050));
    assert_eq!(merged.peak_rss_bytes, Some(1_061_000_000));
    assert_eq!(merged.peak_footprint_bytes, Some(1_059_000_000));
    assert_eq!(merged.load_peak_rss_bytes, Some(200_000_000));
    assert_eq!(merged.digest, Some(0x0123_4567_89ab_cdef));
    assert_eq!(merge_children("B", "e", None, &[]), None);

    let mut r = todays_results();
    r.records[0] = merged;
    let report = Report {
        results: r,
        rounds: Some(RoundsData {
            rounds: 5,
            against: Some("../main-wt/target/release/examples/perf-bench".to_owned()),
            children: vec![
                RowChildren {
                    body: "SYNTHETIC-Q3/body.dng".to_owned(),
                    entry: "colour_u16".to_owned(),
                    child_best_ns: vec![4_100, 4_000, 5_000],
                    slow_children: vec![2],
                },
                RowChildren {
                    body: "LEICA-Q2/L1000750.DNG".to_owned(),
                    entry: "colour_u16".to_owned(),
                    child_best_ns: vec![4_512_000_123],
                    slow_children: vec![],
                },
            ],
            versus: vec![
                versus_row(
                    "SYNTHETIC-Q3/body.dng",
                    "colour_u16",
                    &[4_100, 4_000, 5_000],
                    &[4_000, 4_100, 4_050],
                )
                .expect("rows"),
                // A ratio of exactly 1 must come back a float.
                versus_row(
                    "LEICA-Q2/L1000750.DNG",
                    "colour_u16",
                    &[4_512_000_123],
                    &[4_512_000_123],
                )
                .expect("rows"),
            ],
        }),
    };
    let text = write_report(&report);
    assert_eq!(parse_report(&text), Ok(report.clone()));
    // Today's reader reads the same `[[result]]` records and ignores the rest.
    assert_eq!(parse_results(&text), Ok(report.results.clone()));

    let doc: toml::Value = text.parse().expect("valid TOML");
    assert_eq!(doc["settings"]["rounds"].as_integer(), Some(5));
    let rows = doc["result"].as_array().expect("[[result]]");
    assert_eq!(rows[0]["children"].as_integer(), Some(3));
    assert!(rows[0].get("slow_children").is_some());
    // No slow child: the key is omitted.
    assert!(rows[1].get("slow_children").is_none());
    assert_eq!(rows[1]["children"].as_integer(), Some(1));
    // The n/a row gains nothing.
    assert_eq!(rows[2].as_table().map(|t| t.len()), Some(3));
    let versus = doc["versus"].as_array().expect("[[versus]]");
    assert_eq!(versus.len(), 2);
    assert_eq!(versus[1]["ratio"].as_float(), Some(1.0));
    assert_eq!(
        versus[0]["self_slow_children"].as_array().map(Vec::len),
        Some(1)
    );
}

#[test]
fn rounds_and_against_arguments() {
    for bad in [
        &["--rounds", "0"][..],
        &["--rounds", "x"],
        &["--rounds"],
        &["--against"],
        &["--rounds", "-1"],
    ] {
        assert!(
            parse_args(&args(bad)).is_err(),
            "{bad:?} must be a usage error"
        );
    }
    let run = |list: &[&str]| match parse_args(&args(list)) {
        Ok(Command::Run(o)) => o,
        other => panic!("{list:?} is a run, got {other:?}"),
    };
    let o = run(&[]);
    assert_eq!((o.rounds, o.against.clone()), (1, None));
    assert!(!o.rounds_mode());
    let o = run(&["--against", "../main/perf-bench"]);
    assert_eq!(o.rounds, 5);
    assert_eq!(
        o.against,
        Some(std::path::PathBuf::from("../main/perf-bench"))
    );
    assert!(o.rounds_mode());
    // An explicit `--rounds` wins, before or after `--against`.
    assert_eq!(run(&["--against", "p", "--rounds", "3"]).rounds, 3);
    assert_eq!(run(&["--rounds", "3", "--against", "p"]).rounds, 3);
    assert_eq!(run(&["--against", "p", "--rounds", "1"]).rounds, 1);
    let o = run(&["--rounds", "2"]);
    assert_eq!((o.rounds, o.against.clone()), (2, None));
    assert!(o.rounds_mode());
    assert!(USAGE.contains("--rounds N") && USAGE.contains("--against PATH"));

    // The example's check, before any child runs: an existing executable
    // file only (`SPEC-122` takes the executable half; see
    // `spec122_an_against_that_is_not_executable_is_a_usage_error`).
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let exe = std::env::current_exe().expect("the test binary's path");
    assert_eq!(check_against(&exe), Ok(()));
    let missing = check_against(&root.join("no-such-perf-bench"));
    assert!(
        missing
            .as_ref()
            .is_err_and(|e| e.contains("no-such-perf-bench")),
        "{missing:?}"
    );
    assert!(check_against(root).is_err(), "a directory is not a binary");
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-113 verify: the rounds rule at its edges
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn the_slow_rule_holds_at_the_exact_boundary_off_round_numbers() {
    // `best · 100 - fastest · 120` is always a multiple of 20, so the
    // boundary is exact only where `fastest` is a multiple of 5: 6 / 5 is
    // 1.20x (not slow), 7 / 5 is 1.40x.
    assert_eq!(slow_children(&[5, 6]), Vec::<usize>::new());
    assert_eq!(slow_children(&[5, 7]), vec![1]);
    // 1,199 / 999 is 1.2002x: slow. 1,201 / 1,001 is 1.1998x: not slow.
    assert_eq!(slow_children(&[999, 1199]), vec![1]);
    assert_eq!(slow_children(&[1001, 1201]), Vec::<usize>::new());
    // At nanosecond scale: 1.2x of 1,234,565 is 1,481,478 exactly.
    assert_eq!(slow_children(&[1_234_565, 1_481_478]), Vec::<usize>::new());
    assert_eq!(slow_children(&[1_234_565, 1_481_479]), vec![1]);
}

#[test]
fn the_fastest_child_is_never_slow_and_never_replaced() {
    // Every list of up to four bests drawn from a spread of values: the
    // smallest best is never flagged, so it is never re-run, and the
    // statistic always has a child.
    let values = [1000_u64, 1150, 1200, 1201, 1300, 2000];
    let mut lists: Vec<Vec<u64>> = vec![Vec::new()];
    for _ in 0..4 {
        let mut next = Vec::new();
        for l in &lists {
            for &v in &values {
                let mut m = l.clone();
                m.push(v);
                next.push(m);
            }
        }
        lists.extend(next);
    }
    for bests in lists.iter().filter(|l| !l.is_empty()) {
        let fastest = *bests.iter().min().expect("a child");
        let slow = slow_children(bests);
        assert!(slow.iter().all(|&i| bests[i] > fastest), "{bests:?}");
        assert!(
            replacements(&slow).iter().all(|&i| bests[i] != fastest),
            "{bests:?}"
        );
        let s = row_stat(bests).expect("a child");
        assert_eq!(s.min_ns, fastest, "{bests:?}");
    }
}

#[test]
fn every_child_slow_but_one_leaves_the_fastest_as_the_statistic() {
    // Five children, four slow: two replacements, the first two found.
    let bests = [1300, 1000, 1250, 1400, 1201];
    let slow = slow_children(&bests);
    assert_eq!(slow, vec![0, 2, 3, 4]);
    assert_eq!(replacements(&slow), &[0, 2]);
    // Both replacements slow again: the row keeps one child, the fastest.
    let all = [1300, 1000, 1250, 1400, 1201, 1260, 1210];
    let s = row_stat(&all).expect("children");
    assert_eq!((s.median_ns, s.min_ns, s.max_ns), (1000, 1000, 1000));
    assert_eq!(s.slow, vec![0, 2, 3, 4, 5, 6]);
    // One replacement fast: the median of two is index 1, the larger.
    let all = [1300, 1000, 1250, 1400, 1201, 1010, 1260];
    let s = row_stat(&all).expect("children");
    assert_eq!((s.median_ns, s.min_ns, s.max_ns), (1010, 1000, 1010));
    // A single-value range touching the other side's single value is not
    // disjoint; one nanosecond apart it is.
    assert!(!disjoint((1000, 1000), (1000, 1000)));
    assert!(disjoint((1000, 1000), (1001, 1001)));
    assert!(disjoint((1001, 1001), (1000, 1000)));
}

#[test]
fn one_round_against_runs_the_against_binary_first() {
    assert_eq!(
        round_plan(&[2, 1], 1, true),
        vec![
            load(0),
            ch(1, 0, 'a'),
            ch(1, 0, 's'),
            ch(1, 1, 'a'),
            ch(1, 1, 's'),
            load(1),
            ch(1, 2, 'a'),
            ch(1, 2, 's'),
        ]
    );
    // It is rounds mode: the report gains the rounds fields.
    let o = match parse_args(&args(&["--against", "p", "--rounds", "1"])) {
        Ok(Command::Run(o)) => o,
        other => panic!("a run, got {other:?}"),
    };
    assert!(o.rounds_mode());
    // The ratio is self over against: a faster self is below 1.
    let v = versus_row("B", "e", &[870], &[1000]).expect("rows");
    assert!((v.ratio - 0.87).abs() < 1e-12);
    assert!(v.disjoint);
}

#[test]
fn a_row_with_children_of_one_binary_only() {
    // No `self` child (it failed): the first `against` child is the
    // reference, and no versus row is written.
    let (a, b) = (0xaaaa, 0xbbbb);
    let children = [
        (tag(Binary::Against, 1, false), a),
        (tag(Binary::Against, 2, false), b),
    ];
    let m = child_digest_mismatches("B", "e", &children);
    assert_eq!(m.len(), 1);
    assert_eq!((m[0].expected, m[0].got), (a, b));
    assert_eq!(versus_row("B", "e", &[], &[1000, 1010]), None);
    assert_eq!(versus_row("B", "e", &[1000, 1010], &[]), None);
}

#[test]
fn a_children_count_that_disagrees_with_the_list_is_refused() {
    let results = todays_results();
    let first = &results.records[0];
    let report = Report {
        rounds: Some(RoundsData {
            rounds: 3,
            against: None,
            children: vec![RowChildren {
                body: first.body.clone(),
                entry: first.entry.clone(),
                child_best_ns: vec![4_100, 4_000, 4_050],
                slow_children: vec![],
            }],
            versus: vec![],
        }),
        results,
    };
    let text = write_report(&report);
    assert_eq!(parse_report(&text), Ok(report.clone()));
    let bad = text.replacen("children = 3", "children = 2", 1);
    assert_ne!(bad, text);
    let e = parse_report(&bad).expect_err("a count that is not the list's length");
    assert!(e.contains("`children`"), "{e}");
}

#[test]
fn both_binaries_start_from_paths_of_the_same_length() {
    // The bias this removes follows the start path's length, so the two link
    // paths must have equal lengths wherever the directory is, and differ.
    for dir in [
        "/tmp",
        "/Users/someone/irradiance/target/release/examples/perf-bench-rounds",
        "relative/dir",
        "",
    ] {
        let (this, that) = spawn_links(std::path::Path::new(dir));
        assert_ne!(this, that, "{dir}");
        assert_eq!(
            this.as_os_str().len(),
            that.as_os_str().len(),
            "{dir}: {} and {}",
            this.display(),
            that.display()
        );
        assert_eq!(this.parent(), that.parent(), "{dir}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-122: the harness's small edges (SPEC-113 FU-1 and FU-2, SPEC-114 F-3)
// ─────────────────────────────────────────────────────────────────────────────

fn filter(body: Option<&str>, entry: Option<&str>) -> RowFilter {
    RowFilter {
        body: body.map(str::to_owned),
        entry: entry.map(str::to_owned),
    }
}

/// FU-1: a file that exists but cannot be executed fails the pre-check, so
/// the run stops with a usage error (exit 2) before any child, instead of
/// spending this binary's children and then failing every `against` one.
#[cfg(unix)]
#[test]
fn spec122_an_against_that_is_not_executable_is_a_usage_error() {
    use std::os::unix::fs::PermissionsExt;
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("spec122-against-{}", std::process::id()));
    std::fs::write(&path, b"#!/bin/sh\nexit 0\n").expect("write the probe file");
    for (mode, executable) in [
        (0o644, false),
        (0o600, false),
        (0o755, true),
        (0o700, true),
        (0o711, true),
        (0o744, true),
        // No owner bit: only the group's or only the other's execute bit, so
        // a mask of any one class alone fails one of these (the build's M2
        // survived 711, which has the owner bit).
        (0o610, true),
        (0o601, true),
    ] {
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))
            .expect("set the probe's mode");
        let got = check_against(&path);
        if executable {
            assert_eq!(got, Ok(()), "mode {mode:o}");
        } else {
            assert!(
                got.as_ref().is_err_and(
                    |e| e.contains("not executable") && e.contains(&*path.to_string_lossy())
                ),
                "mode {mode:o}: {got:?}"
            );
        }
    }
    let _ = std::fs::remove_file(&path);
    // The rule is any execute bit (owner, group or other); whether this user
    // may run it is still the OS's answer at spawn. `Cargo.toml` has none.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = check_against(&root.join("Cargo.toml"));
    assert!(
        manifest
            .as_ref()
            .is_err_and(|e| e.contains("not executable")),
        "{manifest:?}"
    );
}

/// FU-2: a row where only one binary has children names the binary that has
/// none, and leaves the ratio and the disjoint test `n/a`; the other binary's
/// figures are printed as usual.
#[test]
fn spec122_a_rounds_row_names_the_binary_without_children() {
    let s = row_stat(&[412_300_000, 400_100_000, 420_000_000]).unwrap();
    let a = row_stat(&[390_000_000, 410_000_000, 395_000_000]).unwrap();
    // Both binaries: the SPEC-113 row, unchanged.
    assert_eq!(
        rounds_row("Q3", "colour_u16", true, Some((&s, 3)), Some(&a)),
        "| Q3 | colour_u16 | 412.3 | 395.0 | 1.044 | 400.1-420.0 | 390.0-410.0 | false |  |  |"
    );
    // Only this binary: the `against` binary refused the row (an entry it
    // does not know, say).
    assert_eq!(
        rounds_row("Q3", "develop_threaded", true, Some((&s, 3)), None),
        "| Q3 | develop_threaded | 412.3 | no children | n/a | 400.1-420.0 |  | n/a |  |  |"
    );
    // Only the `against` binary.
    assert_eq!(
        rounds_row("Q3", "colour_u16", true, None, Some(&a)),
        "| Q3 | colour_u16 | no children | 395.0 | n/a |  | 390.0-410.0 | n/a |  |  |"
    );
    // Neither.
    assert_eq!(
        rounds_row("Q3", "colour_u16", true, None, None),
        "| Q3 | colour_u16 | no children | no children | n/a |  |  | n/a |  |  |"
    );
    // Without `--against`: the SPEC-113 rows, unchanged.
    assert_eq!(
        rounds_row("Q3", "colour_u16", false, Some((&s, 3)), None),
        "| Q3 | colour_u16 | 412.3 | 400.1-420.0 | 3 |  |"
    );
    assert_eq!(
        rounds_row("Q3", "colour_u16", false, None, None),
        "| Q3 | colour_u16 | no children |  | 0 |  |"
    );
    // A slow child's index is printed in its binary's column.
    let slow = row_stat(&[100_000_000, 101_000_000, 150_000_000]).unwrap();
    assert_eq!(slow.slow, vec![2]);
    let row = rounds_row("M11", "mix_plane", true, Some((&slow, 3)), None);
    assert!(row.ends_with("| 2 |  |"), "{row}");
    // Every row has the header's column count.
    for row in [
        rounds_row("Q3", "e", true, Some((&s, 3)), None),
        rounds_row("Q3", "e", true, None, None),
    ] {
        assert_eq!(row.matches('|').count(), 11, "{row}");
    }
    for row in [
        rounds_row("Q3", "e", false, Some((&s, 3)), None),
        rounds_row("Q3", "e", false, None, None),
    ] {
        assert_eq!(row.matches('|').count(), 7, "{row}");
    }
}

/// F-3: one run takes several `--body` / `--entry` pairs. Each flag fills the
/// last pair's empty slot, else starts a new pair, so one pair reads as before
/// in either order, and `--body A --entry x --body B --entry y` is two pairs.
#[test]
fn spec122_one_run_takes_several_body_entry_pairs() {
    let run = |list: &[&str]| match parse_args(&args(list)) {
        Ok(Command::Run(o)) => o,
        other => panic!("{list:?}: {other:?}"),
    };
    assert_eq!(
        run(&["--body", "Q3", "--entry", "colour_u16"]).filters,
        vec![filter(Some("Q3"), Some("colour_u16"))]
    );
    assert_eq!(
        run(&["--entry", "colour_u16", "--body", "Q3"]).filters,
        vec![filter(Some("Q3"), Some("colour_u16"))],
        "one pair in either order"
    );
    let o = run(&[
        "--rounds",
        "5",
        "--body",
        "Q3",
        "--entry",
        "colour_u16",
        "--body",
        "M11",
        "--entry",
        "mix_plane",
        "--against",
        "p",
    ]);
    assert_eq!(
        o.filters,
        vec![
            filter(Some("Q3"), Some("colour_u16")),
            filter(Some("M11"), Some("mix_plane")),
        ]
    );
    assert_eq!((o.rounds, o.against.is_some()), (5, true));
    assert_eq!(
        run(&["--body", "Q3", "--body", "M11"]).filters,
        vec![filter(Some("Q3"), None), filter(Some("M11"), None)]
    );
    assert_eq!(
        run(&["--entry", "colour_u16", "--entry", "mix_plane"]).filters,
        vec![
            filter(None, Some("colour_u16")),
            filter(None, Some("mix_plane"))
        ]
    );
    assert_eq!(
        run(&["--body", "Q3", "--entry", "a", "--entry", "b"]).filters,
        vec![filter(Some("Q3"), Some("a")), filter(None, Some("b"))],
        "a second entry starts a pair of its own, on every body"
    );
    assert!(parse_args(&args(&["--body", "Q3", "--entry"])).is_err());
    assert!(USAGE.contains("--body S") && USAGE.contains("--entry S"));

    // Which rows a list selects: a row is swept when any pair matches both
    // halves (a substring each, an absent half matching everything).
    let pairs = [
        filter(Some("Q3"), Some("colour_u16")),
        filter(Some("M11"), Some("mix_plane")),
    ];
    let q3 = "SYNTHETIC-Q3/body.dng";
    let m11 = "LEICA-M11-PB/leica_m11_01.dng";
    let pixel = "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng";
    assert!(selects(&pairs, q3, "colour_u16"));
    assert!(selects(&pairs, q3, "colour_u16_threaded"), "a substring");
    assert!(selects(&pairs, m11, "mix_plane"));
    assert!(!selects(&pairs, q3, "mix_plane"), "pairs, not a product");
    assert!(!selects(&pairs, m11, "colour_u16"), "pairs, not a product");
    assert!(!selects(&pairs, pixel, "colour_u16"));
    assert!(selects_body(&pairs, q3) && selects_body(&pairs, m11));
    assert!(!selects_body(&pairs, pixel));
    // No pair: every row, as a run without `--body` / `--entry` always was.
    assert!(selects(&[], pixel, "unpack") && selects_body(&[], pixel));
    // A half left out matches everything.
    let any_entry = [filter(Some("Q3"), None)];
    assert!(selects(&any_entry, q3, "unpack") && !selects(&any_entry, m11, "unpack"));
    let any_body = [filter(None, Some("unpack"))];
    assert!(selects(&any_body, pixel, "unpack") && !selects(&any_body, pixel, "develop"));
    assert!(selects_body(&any_body, pixel));
}

// ─────────────────────────────────────────────────────────────────────────────
// PATCH-006: the link folder is padded differently for each round (SPEC-122/F-1)
// ─────────────────────────────────────────────────────────────────────────────

/// The widest slow window SPEC-122's verify measured in a child's absolute
/// start-path length: M11 `mix_plane` ran about 1.59x at 99 to 107 characters
/// and at speed at 95 and 111, so the window is under 16 characters wide.
const SLOW_WINDOW: usize = 16;

/// Every child of a rounds run starts from a link folder padded by its own
/// amount, the same for both binaries, so no single absolute path length
/// decides a row: a slow window can catch fewer than half of a run's rounds,
/// and the median of the non-slow children stays outside it.
#[test]
fn patch006_each_round_starts_from_a_differently_padded_folder() {
    let base = std::path::Path::new(
        "/Users/someone/irradiance/target/release/examples/perf-bench-rounds-123",
    );
    for rounds in 1..=9u32 {
        let mut lengths = Vec::new();
        let mut replaced = Vec::new();
        for (round, replacement) in (1..=rounds)
            .map(|r| (r, false))
            .chain((1..=MAX_REPLACEMENTS as u32).map(|k| (k, true)))
        {
            // One index per round (and per replacement), not per binary, so
            // both binaries of a round share the padding.
            let child = round_child(rounds, round, replacement);
            let (this, that) = padded_spawn_links(base, child);
            assert_ne!(this, that);
            assert_eq!(
                this.as_os_str().len(),
                that.as_os_str().len(),
                "{}",
                this.display()
            );
            assert_eq!(this.parent(), that.parent());
            assert!(this.starts_with(base), "{}", this.display());
            if replacement {
                replaced.push(this.as_os_str().len());
            } else {
                lengths.push(this.as_os_str().len());
            }
        }
        // A replacement starts from a padding no round of the run used, so a
        // child replaced for being slow is not re-run from the same length.
        for r in &replaced {
            assert!(
                !lengths.contains(r),
                "rounds {rounds}: replacement at {r}, rounds at {lengths:?}"
            );
        }
        // Each round's start path has its own length ...
        let mut distinct = lengths.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(
            distinct.len(),
            lengths.len(),
            "rounds {rounds}: {lengths:?}"
        );
        // ... and from 3 rounds no slow window holds half of them, so the
        // median of the non-slow children is never set inside one.
        if rounds >= 3 {
            let (lo, hi) = (distinct[0], distinct[distinct.len() - 1]);
            for start in lo.saturating_sub(SLOW_WINDOW)..=hi {
                let caught = lengths
                    .iter()
                    .filter(|&&l| (start..start + SLOW_WINDOW).contains(&l))
                    .count();
                assert!(
                    caught <= (rounds as usize - 1) / 2,
                    "rounds {rounds}: {caught} of {lengths:?} in [{start}, {})",
                    start + SLOW_WINDOW
                );
            }
        }
    }
    // The padding spans most of 64 characters, more than any window measured.
    let pads: Vec<usize> = (0..5).map(link_pad).collect();
    assert!(
        pads.iter().max().unwrap() - pads.iter().min().unwrap() >= 48,
        "{pads:?}"
    );
}
