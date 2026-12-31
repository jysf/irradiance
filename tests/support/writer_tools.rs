//! The external-tool harness the DNG writer's corpus tests share
//! (`tests/dng_write_corpus.rs`, `tests/dng_write_cfa_corpus.rs`): Adobe's
//! `dng_validate` (`DEC-069` §6, env-gated, local only) and dnglab's raw
//! checksum. Temporary files go to the OS temp dir, never the repo.
//!
//! The including test must also declare `mod tools` (`support/tools.rs`).
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::tools;

/// The environment variable naming Adobe's `dng_validate` binary.
pub const DNG_VALIDATE_ENV: &str = "IRRADIANCE_DNG_VALIDATE";

/// Write `bytes` to a fresh file under the OS temp dir. Never in the repo.
pub fn temp_file(bytes: &[u8], label: &str) -> PathBuf {
    let path = temp_path(label, "dng");
    std::fs::write(&path, bytes).expect("write temp DNG");
    path
}

pub fn temp_path(label: &str, ext: &str) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let label: String = label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    std::env::temp_dir().join(format!(
        "irradiance-spec061-{}-{n}-{label}.{ext}",
        std::process::id()
    ))
}

/// The `dng_validate` binary, or `None` with a visible SKIP line naming
/// `test`. Set means must run: a set variable that names nothing runnable
/// fails here.
pub fn dng_validate_for(test: &str) -> Option<PathBuf> {
    match std::env::var_os(DNG_VALIDATE_ENV) {
        Some(p) if !p.is_empty() => {
            let p = PathBuf::from(p);
            assert!(
                p.is_file(),
                "${DNG_VALIDATE_ENV} is set to {} but no such file exists — \
                 unset it to skip {test}",
                p.display()
            );
            Some(p)
        }
        _ => {
            eprintln!("SKIP {test} — ${DNG_VALIDATE_ENV} unset");
            None
        }
    }
}

/// Run `dng_validate [args] file`; its whole output, or a failure. It exits 0
/// even with warnings, so the verdict is read from the text, not the code.
pub fn run_validate(bin: &Path, args: &[String], file: &Path) -> String {
    let (text, status) = run_validate_any(bin, args, file);
    assert!(
        status.success(),
        "dng_validate exited {:?} on {}: {text}",
        status.code(),
        file.display()
    );
    text
}

/// [`run_validate`] for a file expected to fail: an `Error` line comes with a
/// nonzero exit, so the output and the status are both returned.
pub fn run_validate_any(
    bin: &Path,
    args: &[String],
    file: &Path,
) -> (String, std::process::ExitStatus) {
    let out = std::process::Command::new(bin)
        .args(args)
        .arg(file)
        .output()
        .unwrap_or_else(|e| panic!("${DNG_VALIDATE_ENV} {} did not run: {e}", bin.display()));
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (text, out.status)
}

/// The `Warning`/`Error` lines of a `dng_validate` run.
pub fn complaints(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| l.contains("Warning") || l.contains("Error"))
        .collect()
}

/// `dnglab analyze --raw-checksum`, black-box: the one 32-hex token.
pub fn dnglab_raw_checksum(path: &Path) -> Result<String, String> {
    let out = tools::run_tool("dnglab", &["analyze".into(), "--raw-checksum".into()], path)
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() {
        return Err(format!(
            "dnglab exited {:?}: {stdout}{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let hexes: Vec<&str> = stdout
        .split(|c: char| !c.is_ascii_hexdigit())
        .filter(|t| t.len() == 32)
        .collect();
    match hexes.as_slice() {
        [one] => Ok(one.to_ascii_lowercase()),
        _ => Err(format!("no unique 32-hex checksum in {stdout:?}")),
    }
}
