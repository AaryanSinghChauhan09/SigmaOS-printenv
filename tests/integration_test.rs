use pretty_assertions::assert_eq;
use sigmaos_printenv::{environ, get};

#[test]
fn environ_is_sorted_map() {
    let e = environ();
    assert!(e.contains_key("PATH"));
}

#[test]
fn get_missing_is_none() {
    assert_eq!(get("SIGMAOS_DEFINITELY_MISSING_VAR_XYZ"), None);
}
