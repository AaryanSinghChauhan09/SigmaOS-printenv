//! printenv — print environment variables.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// Collect the current environment as an ordered map.
pub fn environ() -> BTreeMap<String, String> {
    std::env::vars().collect()
}

/// Value of a single variable.
pub fn get(name: &str) -> Option<String> {
    std::env::var(name).ok()
}
