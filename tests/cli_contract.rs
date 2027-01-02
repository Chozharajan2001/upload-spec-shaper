mod common;

use std::path::{Path, PathBuf};

use common::{decode, gradient_png};
use upload_spec_shaper::cli::run_args;

fn temp_dir(tag: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("specshape-cli-test-{}-{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_input(dir: &Path) -> PathBuf {
    let p = dir.join("vacation.png");
    std::fs::write(&p, gradient_png(320, 240)).unwrap();
    p
}

fn args(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| s.to_string()).collect()
}

#[test]
fn success_to_text_end_to_end() {
    let dir = temp_dir("success-to");
    let input = write_input(&dir);
    let before = std::fs::read(&input).unwrap();
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG under 100KB 200x230px",
    ]));
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert!(
        out.stdout.contains("vacation_compliant.jpg"),
        "stdout: {}",
        out.stdout
    );
    assert!(out.stdout.contains("✓"), "stdout: {}", out.stdout);
    assert!(out.stdout.contains("Dimensions"), "stdout: {}", out.stdout);
    let produced = dir.join("vacation_compliant.jpg");
    let bytes = std::fs::read(&produced).unwrap();
    assert!(bytes.len() <= 102400);
    let img = decode(&bytes);
    assert_eq!((img.width(), img.height()), (200, 230));
    assert_eq!(
        std::fs::read(&input).unwrap(),
        before,
        "input must be untouched"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn success_spec_file() {
    let dir = temp_dir("success-spec");
    let input = write_input(&dir);
    let spec_path = dir.join("spec.json");
    std::fs::write(
        &spec_path,
        r#"{"schema_version":1,"format":"png","max_bytes":1000000}"#,
    )
    .unwrap();
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--spec",
        spec_path.to_str().unwrap(),
    ]));
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert!(dir.join("vacation_compliant.png").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn usage_errors_exit_1() {
    let dir = temp_dir("usage");
    let input = write_input(&dir);
    let both = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG",
        "--spec",
        "x.json",
    ]));
    assert_eq!(both.code, 1, "stderr: {}", both.stderr);
    let unknown = run_args(args(&[input.to_str().unwrap(), "--to", "JPEG", "--bogus"]));
    assert_eq!(unknown.code, 1);
    let no_source = run_args(args(&[input.to_str().unwrap()]));
    assert_eq!(no_source.code, 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn missing_input_exit_2() {
    let dir = temp_dir("missing");
    let missing = dir.join("nope.png");
    let out = run_args(args(&[
        missing.to_str().unwrap(),
        "--to",
        "JPEG under 100KB",
    ]));
    assert_eq!(out.code, 2, "stderr: {}", out.stderr);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unparsable_text_exit_3() {
    let dir = temp_dir("unparsed");
    let input = write_input(&dir);
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "photo 200x230, size 100KB tall",
    ]));
    assert_eq!(out.code, 3, "stderr: {}", out.stderr);
    assert!(
        out.stderr.contains("UnparsedClause"),
        "stderr: {}",
        out.stderr
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn impossible_exact_tiny_exit_3() {
    let dir = temp_dir("impossible");
    let input = write_input(&dir);
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG under 100 bytes 200x230px",
    ]));
    assert_eq!(out.code, 3, "stderr: {}", out.stderr);
    assert!(
        out.stderr.contains("ImpossibleConstraint"),
        "stderr: {}",
        out.stderr
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn explicit_output_exists_exit_2_and_untouched() {
    let dir = temp_dir("exists");
    let input = write_input(&dir);
    let existing = dir.join("out.jpg");
    std::fs::write(&existing, b"keep me").unwrap();
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG under 100KB",
        "--output",
        existing.to_str().unwrap(),
    ]));
    assert_eq!(out.code, 2, "stderr: {}", out.stderr);
    assert_eq!(std::fs::read(&existing).unwrap(), b"keep me");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn output_is_input_exit_2() {
    let dir = temp_dir("isinput");
    let input = write_input(&dir);
    let before = std::fs::read(&input).unwrap();
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG under 100KB",
        "--output",
        input.to_str().unwrap(),
    ]));
    assert_eq!(out.code, 2, "stderr: {}", out.stderr);
    assert_eq!(std::fs::read(&input).unwrap(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn default_naming_suffixes_never_overwrites() {
    let dir = temp_dir("suffix");
    let input = write_input(&dir);
    let taken = dir.join("vacation_compliant.jpg");
    std::fs::write(&taken, b"sentinel").unwrap();
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG under 100KB 200x230px",
    ]));
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert_eq!(std::fs::read(&taken).unwrap(), b"sentinel");
    assert!(dir.join("vacation_compliant_1.jpg").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn success_stdout_includes_understood_preview() {
    let dir = temp_dir("preview");
    let input = write_input(&dir);
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG under 100KB 200x230px",
    ]));
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert!(
        out.stdout.contains("Understood rules"),
        "stdout: {}",
        out.stdout
    );
    assert!(out.stdout.contains("Format"), "stdout: {}", out.stdout);
    assert!(
        out.stdout.contains("102,400") || out.stdout.contains("102400"),
        "stdout: {}",
        out.stdout
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dry_run_to_writes_nothing() {
    let dir = temp_dir("dry-to");
    let input = write_input(&dir);
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG under 100KB 200x230px",
        "--dry-run",
    ]));
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert!(
        out.stdout.contains("Understood rules"),
        "stdout: {}",
        out.stdout
    );
    assert!(out.stdout.contains("Dry run"), "stdout: {}", out.stdout);
    assert!(!dir.join("vacation_compliant.jpg").exists());
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, vec!["vacation.png".to_string()]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dry_run_spec_file_writes_nothing() {
    let dir = temp_dir("dry-spec");
    let input = write_input(&dir);
    let spec_path = dir.join("spec.json");
    std::fs::write(
        &spec_path,
        r#"{"schema_version":1,"format":"png","max_bytes":1000000}"#,
    )
    .unwrap();
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--spec",
        spec_path.to_str().unwrap(),
        "--dry-run",
    ]));
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert!(
        out.stdout.contains("Understood rules"),
        "stdout: {}",
        out.stdout
    );
    assert!(!dir.join("vacation_compliant.png").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dry_run_with_output_is_usage_error() {
    let dir = temp_dir("dry-output");
    let input = write_input(&dir);
    let out = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG",
        "--output",
        dir.join("x.jpg").to_str().unwrap(),
        "--dry-run",
    ]));
    assert_eq!(out.code, 1, "stderr: {}", out.stderr);
    let dup = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "JPEG",
        "--dry-run",
        "--dry-run",
    ]));
    assert_eq!(dup.code, 1, "stderr: {}", dup.stderr);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dry_run_error_exits_unchanged() {
    let dir = temp_dir("dry-errors");
    let input = write_input(&dir);
    let bad = run_args(args(&[
        input.to_str().unwrap(),
        "--to",
        "blurple 42",
        "--dry-run",
    ]));
    assert_eq!(bad.code, 3, "stderr: {}", bad.stderr);
    let missing = run_args(args(&[
        dir.join("nope.png").to_str().unwrap(),
        "--to",
        "JPEG",
        "--dry-run",
    ]));
    assert_eq!(missing.code, 2, "stderr: {}", missing.stderr);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn help_exit_0() {
    let out = run_args(args(&["--help"]));
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("Usage: specshape"));
}
