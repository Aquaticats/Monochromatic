//! Unit tests for the service command line quoting.

/// Brings the quoting helper into scope.
use super::*;

/// Plain words stay bare and spaces are quoted with escapes.
#[test]
fn service_arguments_are_quoted_only_when_needed() {
    assert_eq!(quote_service_argument("-u"), "-u");
    assert_eq!(
        quote_service_argument("HOME=/run/user/1000/x"),
        "HOME=/run/user/1000/x"
    );
    assert_eq!(
        quote_service_argument("HOME=/a b/\"c\"\\d"),
        "\"HOME=/a b/\\\"c\\\"\\\\d\""
    );
}
