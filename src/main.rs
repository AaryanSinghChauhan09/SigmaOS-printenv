// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `printenv` port — faithful to GNU coreutils
//! printenv: "+iu:0" getopt (POSIX ordering), -0/--null, silent
//! usage failure for unhandled -i/-u, GNU diagnostics.
#![forbid(unsafe_code)]

use sigmaos_printenv::{environ_entries, lc_messages_is_en, lookup};
use std::env;
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

const PRINTENV_FAILURE: u8 = 2;

fn prog() -> Vec<u8> {
    env::args_os()
        .next()
        .map(|s| s.as_bytes().to_vec())
        .unwrap_or_else(|| b"printenv".to_vec())
}

fn usage_full(p: &[u8], en_locale: bool) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"Usage: ");
    v.extend_from_slice(p);
    v.extend_from_slice(
        b" [OPTION]... [VARIABLE]...\nPrint the values of the specified environment VARIABLE(s).\nIf no VARIABLE is specified, print name and value pairs for them all.\n\n  -0, --null     end each output line with NUL, not newline\n      --help        display this help and exit\n      --version     output version information and exit\n\nNOTE: your shell may have its own version of printenv, which usually supersedes\nthe version described here.  Please refer to your shell's documentation\nfor details about the options it supports.\n\nGNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n",
    );
    if !en_locale {
        v.extend_from_slice(
            b"Report any translation bugs to <https://translationproject.org/team/>\n",
        );
    }
    v.extend_from_slice(
        b"Full documentation <https://www.gnu.org/software/coreutils/printenv>\nor available locally via: info '(coreutils) printenv invocation'\n",
    );
    v
}

fn version() -> &'static str {
    "printenv (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by David MacKenzie and Richard Mlynarik.\n"
}

fn try_help(p: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"Try '");
    out.extend_from_slice(p);
    out.extend_from_slice(b" --help' for more information.\n");
    out
}

/// usage(PRINTENV_FAILURE): only the try-help line, exit 2.
fn usage_fail(p: &[u8]) -> ExitCode {
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(&try_help(p));
    ExitCode::from(PRINTENV_FAILURE)
}

fn diag_then_usage_fail(p: &[u8], msg: &[u8]) -> ExitCode {
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(p);
    let _ = err.write_all(b": ");
    let _ = err.write_all(msg);
    let _ = err.write_all(b"\n");
    usage_fail(p)
}

fn main() -> ExitCode {
    let p = prog();
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let args: Vec<Vec<u8>> = args.iter().map(|a| a.as_bytes().to_vec()).collect();

    let mut nul = false;
    let mut operands: Vec<&[u8]> = Vec::new();

    // getopt_long "+iu:0": POSIX ordering — options only before the
    // first non-option. 'i' and 'u:' are valid optstring chars but hit
    // `default:` in the switch → silent usage(2). 'u' consumes an arg.
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a.len() < 2 || a[0] != b'-' {
            operands.extend(args[i..].iter().map(|x| x.as_slice()));
            break;
        }
        if a == b"--" {
            operands.extend(args[i + 1..].iter().map(|x| x.as_slice()));
            break;
        }
        if a[1] == b'-' {
            let rest = &a[2..];
            let eqpos = rest.iter().position(|&b| b == b'=');
            let (name, raw) = match eqpos {
                Some(pos) => (&rest[..pos], rest),
                None => (rest, rest),
            };
            const NAMES: [&str; 3] = ["null", "help", "version"];
            const VALS: [u8; 3] = [b'0', 0, 1];
            let matches: Vec<usize> = NAMES
                .iter()
                .enumerate()
                .filter(|(_, n)| n.as_bytes().starts_with(name))
                .map(|(i, _)| i)
                .collect();
            if name.is_empty() {
                if eqpos.is_some() {
                    let mut m = Vec::new();
                    m.extend_from_slice(b"option '--");
                    m.extend_from_slice(raw);
                    m.extend_from_slice(b"' is ambiguous; possibilities: ");
                    for (k, n) in NAMES.iter().enumerate() {
                        if k > 0 {
                            m.push(b' ');
                        }
                        m.extend_from_slice(b"'--");
                        m.extend_from_slice(n.as_bytes());
                        m.push(b'\'');
                    }
                    return diag_then_usage_fail(&p, &m);
                }
                i += 1;
                continue;
            }
            if matches.is_empty() {
                let mut m = Vec::new();
                m.extend_from_slice(b"unrecognized option '--");
                m.extend_from_slice(raw);
                m.push(b'\'');
                return diag_then_usage_fail(&p, &m);
            }
            let chosen = if let Some(e) = matches.iter().find(|&&k| NAMES[k].as_bytes() == name) {
                *e
            } else if matches.len() > 1 {
                let mut m = Vec::new();
                m.extend_from_slice(b"option '--");
                m.extend_from_slice(raw);
                m.extend_from_slice(b"' is ambiguous; possibilities: ");
                for (k, idx) in matches.iter().enumerate() {
                    if k > 0 {
                        m.push(b' ');
                    }
                    m.extend_from_slice(b"'--");
                    m.extend_from_slice(NAMES[*idx].as_bytes());
                    m.push(b'\'');
                }
                return diag_then_usage_fail(&p, &m);
            } else {
                matches[0]
            };
            let _ = VALS;
            if eqpos.is_some() {
                let mut m = Vec::new();
                m.extend_from_slice(b"option '--");
                m.extend_from_slice(NAMES[chosen].as_bytes());
                m.extend_from_slice(b"' doesn't allow an argument");
                return diag_then_usage_fail(&p, &m);
            }
            match chosen {
                0 => nul = true,
                1 => {
                    let mut out = std::io::stdout().lock();
                    let _ = out.write_all(&usage_full(&p, lc_messages_is_en()));
                    return ExitCode::SUCCESS;
                }
                _ => {
                    print!("{}", version());
                    return ExitCode::SUCCESS;
                }
            }
            i += 1;
            continue;
        }
        // short-option cluster, optstring "+iu:0"
        let mut j = 1;
        while j < a.len() {
            match a[j] {
                b'0' => nul = true,
                b'i' => return usage_fail(&p),
                b'u' => {
                    // 'u:' requires an argument. Missing arg → getopt
                    // prints its own error first; present arg (attached
                    // or next argv) is consumed then hits `default:`.
                    let has_arg = j + 1 < a.len() || i + 1 < args.len();
                    if !has_arg {
                        let mut m = Vec::new();
                        m.extend_from_slice(b"option requires an argument -- 'u'");
                        return diag_then_usage_fail(&p, &m);
                    }
                    return usage_fail(&p);
                }
                c => {
                    let mut m = Vec::new();
                    m.extend_from_slice(b"invalid option -- '");
                    m.push(c);
                    m.push(b'\'');
                    return diag_then_usage_fail(&p, &m);
                }
            }
            j += 1;
        }
        i += 1;
    }
    let term = if nul { b'\0' } else { b'\n' };

    let mut out = std::io::stdout().lock();

    if operands.is_empty() {
        // C ignores printf() errors for the exit status; EPIPE is the
        // SIGPIPE case — terminate quietly like the sibling ports.
        for e in environ_entries() {
            if let Err(err) = out.write_all(&e).and_then(|_| out.write_all(&[term])) {
                if err.kind() == std::io::ErrorKind::BrokenPipe {
                    std::process::exit(1);
                }
            }
        }
        let _ = out.flush();
        return ExitCode::SUCCESS;
    }

    // Operand mode: 'printenv a=b' is silent even if 'a=b=c' exists.
    let mut matches = 0usize;
    for name in &operands {
        if name.contains(&b'=') {
            continue;
        }
        if let Some(val) = lookup(name) {
            if let Err(err) = out.write_all(&val).and_then(|_| out.write_all(&[term])) {
                if err.kind() == std::io::ErrorKind::BrokenPipe {
                    std::process::exit(1);
                }
            }
            matches += 1;
        }
    }
    // The C match loop scans environ per operand and breaks on first
    // match; lookup() does the same. `matches == argc - optind` counts
    // only operands without '=' — but skipped '=' operands still count
    // toward argc-optind in C? No: C does `matches += matched` per
    // operand including skipped ones (matched stays false) → a '='
    // operand always makes ok=false. Replicate: count non-'=' matches
    // vs total operand count.
    let _ = out.flush();
    let total = operands.len();
    if matches == total {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
