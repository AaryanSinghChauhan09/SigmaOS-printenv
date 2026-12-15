// SPDX-License-Identifier: GPL-3.0-or-later
//! Faithful port of the printenv(1) core: raw environ iteration and
//! the NAME-prefix match used for VARIABLE operands.
#![warn(missing_docs)]

extern "C" {
    /// The process environment array (char **environ).
    static environ: *const *const libc::c_char;
}

/// environ entries as raw bytes, exactly as stored (including any
/// entries without '=').
pub fn environ_entries() -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    // SAFETY: environ is a valid NULL-terminated array of C strings for
    // the lifetime of the process.
    unsafe {
        let mut p = environ;
        while !p.is_null() && !(*p).is_null() {
            out.push(std::ffi::CStr::from_ptr(*p).to_bytes().to_vec());
            p = p.add(1);
        }
    }
    out
}

/// GNU printenv operand match: does environ entry `ep` (a "NAME=VALUE"
/// byte string) match operand `ap`? The match requires ap to be a
/// strict prefix of ep ending exactly at ep's '='.
pub fn env_matches(ep: &[u8], ap: &[u8]) -> bool {
    if ap.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < ep.len() && i < ap.len() && ep[i] == ap[i] {
        i += 1;
    }
    // C loop: while (*ep && *ap && *ep++ == *ap++) { if (*ep=='=' && *ap==0) match }
    // Equivalent: after the common prefix, ep[i] must be '=' and ap must
    // be exhausted.
    i == ap.len() && ep.get(i) == Some(&b'=')
}

/// Value bytes for operand `name` (the part after the matching '='),
/// if matched.
pub fn lookup(name: &[u8]) -> Option<Vec<u8>> {
    for e in environ_entries() {
        if env_matches(&e, name) {
            return Some(e[name.len() + 1..].to_vec());
        }
    }
    None
}

/// Mirrors gnulib `emit_ancillary_info`: returns true when the
/// effective LC_MESSAGES locale name starts with "en_" (English
/// locales suppress the --help translation-bugs line). Applies
/// `setlocale(LC_ALL, "")` first, like `initialize_main`.
pub fn lc_messages_is_en() -> bool {
    // SAFETY: setlocale with a valid category and ""/NULL pointers is
    // always safe; the returned pointer is a static C string.
    unsafe {
        libc::setlocale(libc::LC_ALL, b"\0".as_ptr().cast());
        let p = libc::setlocale(libc::LC_MESSAGES, std::ptr::null());
        if p.is_null() {
            return false;
        }
        std::ffi::CStr::from_ptr(p).to_bytes().starts_with(b"en_")
    }
}
