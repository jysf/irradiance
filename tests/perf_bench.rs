//! Tier-A tests of `examples/perf-bench.rs`'s logic (`SPEC-107`, `DEC-091`).
//! No corpus and no `/usr/bin/time` needed, so CI runs them.

#[path = "support/perf_bench.rs"]
mod perf_bench;

use perf_bench::*;

/// The probe's macOS `/usr/bin/time -l` stderr for the Q3 colour develop
/// (SPEC-107 design, 2026-11-28), with the child's own line ahead of it.
const BSD_Q3_COLOUR: &str = "\
        4.62 real         4.41 user         0.20 sys
          1060208640  maximum resident set size
                   0  average shared memory size
                   0  average unshared data size
                   0  average unshared stack size
              258864  page reclaims
                   1  page faults
                   0  swaps
                   0  block input operations
                   0  block output operations
                   0  messages sent
                   0  messages received
                   0  signals received
                   0  voluntary context switches
                 460  involuntary context switches
         58936842531  instructions retired
         15468104373  cycles elapsed
          1059800120  peak memory footprint
";

/// A GNU `time -v` block. 1035360 kB × 1024 = 1,060,208,640 B, and 1035360
/// does not divide the bytes figure, so a missing × 1024 fails.
const GNU_V: &str = "\
\tCommand being timed: \"perf-bench --child x colour_u16 5 8\"
\tUser time (seconds): 4.41
\tSystem time (seconds): 0.20
\tPercent of CPU this job got: 99%
\tElapsed (wall clock) time (h:mm:ss or m:ss): 0:04.62
\tAverage resident set size (kbytes): 0
\tMaximum resident set size (kbytes): 1035360
\tMinor (reclaiming a frame) page faults: 258864
\tExit status: 0
";

#[test]
fn parses_bsd_time_l_peak_and_footprint() {
    let p = parse_time_output(BSD_Q3_COLOUR);
    assert_eq!(p.rss, Some(1_060_208_640));
    assert_eq!(p.footprint, Some(1_059_800_120));
}

#[test]
fn parses_gnu_time_v_kbytes_times_1024() {
    let p = parse_time_output(GNU_V);
    assert_eq!(p.rss, Some(1_060_208_640));
    assert_eq!(p.footprint, None);
}

#[test]
fn no_rss_line_is_none_not_zero() {
    let p = parse_time_output(
        "        4.62 real         4.41 user         0.20 sys\nsome child noise\n",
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
        digest: 0x3a82_2d18_12f1_9464,
        dst_bytes: 362_978_304,
        scratch_bytes: 0,
    };
    let line = format_child_line(&c);
    assert!(line.contains("digest=3a822d1812f19464"), "{line}");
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
        peak_rss_bytes: Some(1_060_208_640),
        peak_footprint_bytes: footprint,
        load_peak_rss_bytes: Some(213_057_536),
        dst_bytes: Some(362_978_304),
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
        "LEICA-Q3-PB/leica_q3_01.dng",
        "colour_u16",
        Some(1_059_800_120),
        0x3a82_2d18_12f1_9464,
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
    let run = vec![record("LEICA-Q3-PB/leica_q3_01.dng", "colour_u16", None, 2)];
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
            "colour_u16",
            "colour_f32",
            "colour_u16_threaded",
            "colour_f32_threaded",
            "srgb_plane_u16",
            "srgb_plane_f32",
            "mix_plane",
            "developed_mix",
            "developed_mix_scratch",
        ]
    );
    let mono = entries_for(false);
    assert_eq!(mono.len(), 11);
    let measured: Vec<&str> = mono.iter().filter(|e| e.1).map(|e| e.0).collect();
    assert_eq!(measured, ["unpack", "develop"]);
    assert_eq!(mono.iter().filter(|e| !e.1).count(), 9);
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
    assert_eq!((o.body, o.entry), (None, None));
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
    let body = "LEICA-Q3-PB/leica_q3_01.dng";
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
            "LEICA-Q3-PB/leica_q3_01.dng",
            "colour_u16_threaded",
            "5",
            "8"
        ])),
        Ok(Command::Child(ChildArgs {
            body: "LEICA-Q3-PB/leica_q3_01.dng".to_owned(),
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
    assert_eq!(o.body.as_deref(), Some("Q3"));
    assert_eq!(o.entry.as_deref(), Some("mix"));
}

#[test]
fn partners_compare_only_on_the_same_body() {
    // Each body agrees with itself; the bodies differ from each other, as
    // they do in every sweep.
    let run = vec![
        record("LEICA-Q2/L1000750.DNG", "colour_u16", None, 10),
        record("LEICA-Q2/L1000750.DNG", "colour_u16_threaded", None, 10),
        record("LEICA-Q3-PB/leica_q3_01.dng", "colour_u16", None, 20),
        record(
            "LEICA-Q3-PB/leica_q3_01.dng",
            "colour_u16_threaded",
            None,
            20,
        ),
    ];
    assert_eq!(partner_mismatches(&run), Vec::<Mismatch>::new());
}

#[test]
fn delta_is_peak_minus_load_and_ratios_are_run_over_baseline() {
    // The probe's Q3 colour row: 1,060,208,640 − 213,057,536.
    let base = record("LEICA-Q3-PB/leica_q3_01.dng", "colour_u16", None, 1);
    assert_eq!(base.delta_bytes(), Some(847_151_104));
    // The unpack row's delta can be negative; it stays signed.
    let mut unpack = base.clone();
    unpack.peak_rss_bytes = Some(213_000_000);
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
