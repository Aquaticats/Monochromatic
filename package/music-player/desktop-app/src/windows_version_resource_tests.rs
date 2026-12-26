use super::*;

#[test]
fn a_plain_version_takes_suffix_99() {
    assert_eq!(windows_version_words("0", "2", "1", ""), Ok([0, 2, 1, 99]));
}

#[test]
fn an_alpha_takes_its_own_number_below_the_plain_version() {
    assert_eq!(
        windows_version_words("0", "2", "1", "alpha.1"),
        Ok([0, 2, 1, 1])
    );
    assert_eq!(
        windows_version_words("0", "2", "1", "alpha.98"),
        Ok([0, 2, 1, 98])
    );
    assert!(packed_version([0, 2, 1, 1]) < packed_version([0, 2, 1, 99]));
    assert!(packed_version([0, 2, 1, 99]) < packed_version([0, 2, 2, 1]));
}

#[test]
fn a_prerelease_above_98_or_another_label_is_refused() {
    assert!(windows_version_words("0", "2", "1", "alpha.99").is_err());
    assert!(windows_version_words("0", "2", "1", "beta.1").is_err());
}
