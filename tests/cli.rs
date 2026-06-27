//! Black-box integration tests for the `rd` binary.

use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Path to the compiled `rd` binary. Cargo sets this for integration tests.
fn rd_bin() -> &'static str {
    env!("CARGO_BIN_EXE_rd")
}

/// Path to `Cargo.toml` in the package root.
fn cargo_toml_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")
}

fn cargo_toml_contents() -> String {
    fs::read_to_string(cargo_toml_path()).unwrap()
}

#[test]
fn whole_file_no_range() {
    let out = Command::new(rd_bin())
        .arg(cargo_toml_path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, cargo_toml_contents().as_bytes());
}

#[test]
fn single_range() {
    let out = Command::new(rd_bin())
        .args([cargo_toml_path().to_str().unwrap(), "-n", "1-1"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let contents = cargo_toml_contents();
    let first_line = contents.lines().next().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{}\n", first_line)
    );
}

#[test]
fn open_ended_to_eof() {
    let out = Command::new(rd_bin())
        .args([cargo_toml_path().to_str().unwrap(), "-n", "1-"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, cargo_toml_contents().as_bytes());
}

#[test]
fn out_of_range_empty() {
    let out = Command::new(rd_bin())
        .args([cargo_toml_path().to_str().unwrap(), "-n", "9999-10000"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(out.stdout.is_empty());
}

#[test]
fn stdin_implicit() {
    let mut child = Command::new(rd_bin())
        .args(["-n", "2"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"a\nb\nc\n").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, b"b\n");
}

#[test]
fn stdin_explicit_dash() {
    let mut child = Command::new(rd_bin())
        .args(["-", "-n", "2"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"a\nb\nc\n").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"b\n");
}

#[test]
fn multi_range_comma() {
    let mut child = Command::new(rd_bin())
        .args(["-n", "2-3,7"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"2\n3\n7\n");
}

#[test]
fn bad_range_exit_2() {
    let out = Command::new(rd_bin())
        .args([cargo_toml_path().to_str().unwrap(), "-n", "abc"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("invalid range"), "stderr was: {}", stderr);
}

#[test]
fn missing_file_exit_1() {
    let out = Command::new(rd_bin())
        .arg("/no/such/file/rd-test-missing")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("/no/such/file/rd-test-missing"),
        "stderr was: {}",
        stderr
    );
}

#[test]
fn empty_stdin_empty_stdout() {
    let out = Command::new(rd_bin())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(out.stdout.is_empty());
}
