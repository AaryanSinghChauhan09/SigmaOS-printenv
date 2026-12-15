// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for the SigmaOS `printenv` port.

use pretty_assertions::assert_eq;
use sigmaos_printenv::{env_matches, environ_entries, lc_messages_is_en, lookup};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::{Command, Output};

fn our_printenv(args: &[&[u8]]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_printenv"));
    c.arg0("printenv");
    c.env_clear()
        .env("FOO", "bar")
        .env("FOO2", "baz")
        .env("A", "1")
        .env("EMPTY", "")
        .env("X_Y", "v");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

fn gnu_printenv(args: &[&[u8]]) -> Output {
    let mut c = Command::new("printenv");
    c.arg0("printenv");
    c.env_clear()
        .env("FOO", "bar")
        .env("FOO2", "baz")
        .env("A", "1")
        .env("EMPTY", "")
        .env("X_Y", "v");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

fn norm(out: &Output) -> (i32, Vec<u8>, Vec<u8>) {
    // Both sides run with arg0 "printenv", so argv[0]-dependent output
    // is already identical.
    (
        out.status.code().unwrap_or(-1),
        out.stdout.clone(),
        out.stderr.clone(),
    )
}

#[test]
fn env_matches_prefix_at_equals() {
    assert!(env_matches(b"FOO=bar", b"FOO"));
    assert!(env_matches(b"FOO=", b"FOO"));
    assert!(env_matches(b"FO=bar", b"FO"));
    assert!(!env_matches(b"FOOX=bar", b"FOO"));
    assert!(!env_matches(b"FOO=bar", b"FOOBAR"));
    assert!(!env_matches(b"FOO=bar", b""));
    assert!(!env_matches(b"FOO", b"FOO"));
    assert!(!env_matches(b"=v", b""));
}

#[test]
fn environ_entries_present() {
    let entries = environ_entries();
    assert!(entries.iter().any(|e| e.starts_with(b"PATH=")));
}

#[test]
fn lookup_finds_path() {
    // The test process always has PATH set.
    assert!(lookup(b"PATH").is_some());
    assert_eq!(lookup(b"SIGMAOS_DEFINITELY_MISSING_XYZ"), None);
}

#[test]
fn lc_messages_detection_runs() {
    // Must not panic; result depends on ambient locale.
    let _ = lc_messages_is_en();
}

#[test]
fn gnu_parity_dump_all() {
    let ours = our_printenv(&[]);
    let gnu = gnu_printenv(&[]);
    // Same env → identical output.
    assert_eq!(norm(&ours), norm(&gnu));
}

#[test]
fn gnu_parity_operands() {
    let cases: Vec<Vec<&[u8]>> = vec![
        vec![b"FOO"],
        vec![b"FOO", b"A"],
        vec![b"FO"],
        vec![b"EMPTY"],
        vec![b"NOPE"],
        vec![b"FOO=bar"],
        vec![b"FOO=bar", b"FOO"],
        vec![b"FOO", b"NOPE", b"A"],
        vec![b"-0", b"FOO"],
        vec![b"--null", b"FOO", b"A"],
        vec![b"--", b"FOO"],
        vec![b"-"],
        vec![b""],
        vec![b"-i"],
        vec![b"-u"],
        vec![b"-u", b"X"],
        vec![b"-0i"],
        vec![b"-i0"],
        vec![b"-x"],
        vec![b"--bogus"],
        vec![b"--n"],
        vec![b"--null=x"],
        vec![b"--=x"],
        vec![b"FOO", b"-0"],
    ];
    for args in cases {
        let ours = our_printenv(&args);
        let gnu = gnu_printenv(&args);
        assert_eq!(
            norm(&ours),
            norm(&gnu),
            "args: {:?}",
            args.iter()
                .map(|a| String::from_utf8_lossy(a))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn gnu_parity_help_version() {
    // env_clear → C locale → translation-bugs line present on both.
    for args in [&[b"--help" as &[u8]][..], &[b"--version"], &[b"--h"]] {
        let ours = our_printenv(args);
        let gnu = gnu_printenv(args);
        let (orc, oout, oerr) = norm(&ours);
        let (grc, gout, gerr) = norm(&gnu);
        assert_eq!(orc, grc, "rc for {:?}", args);
        // stdout contains argv[0]-dependent Usage line only for --help;
        // both run with arg0 "printenv" so should be identical.
        assert_eq!(oout, gout, "stdout for {:?}", args);
        assert_eq!(oerr, gerr, "stderr for {:?}", args);
    }
}
