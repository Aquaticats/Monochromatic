//! Which typed words of `git fetch` and `git pull` would cut history,
//! read as Git reads them.

use super::*;
use std::ffi::OsString;

fn found(
    word: &str,
    region: &[&str],
) -> Vec<&'static str> {
    let owned: Vec<OsString> = region.iter().map(OsString::from).collect();
    return options_that_cut_history(word.as_bytes(), owned.as_slice());
}

#[test]
fn every_option_of_the_kind_is_found_under_each_spelling() {
    for (region, name) in [
        (vec!["--depth=1"], "--depth"),
        (vec!["--depth", "1", "origin"], "--depth"),
        (vec!["--dep=1"], "--depth"),
        (vec!["--shallow-since=2000-01-01"], "--shallow-since"),
        (vec!["--shallow-s", "2000-01-01"], "--shallow-since"),
        (vec!["--shallow-exclude=old"], "--shallow-exclude"),
        (vec!["--shallow-e", "old"], "--shallow-exclude"),
        (vec!["--deepen=1"], "--deepen"),
        (vec!["--deepe", "1"], "--deepen"),
        (vec!["--update-shallow"], "--update-shallow"),
        (vec!["--update-sh"], "--update-shallow"),
        (vec!["origin", "main", "--depth=1"], "--depth"),
        (vec!["--no-depth", "--depth=1"], "--depth"),
        // Words Git hides from its help and still reads must not make the reading give up.
        (vec!["--submodule-prefix=x", "--depth=1"], "--depth"),
    ] {
        assert_eq!(found("fetch", region.as_slice()), vec![name], "{region:?}");
    }
    assert_eq!(
        found("pull", &["--summary", "--dep=1", "origin"]),
        vec!["--depth"]
    );
    assert_eq!(
        found("pull", &["--depth=1", "--deepen=2"]),
        vec!["--depth", "--deepen"]
    );
}

#[test]
fn words_that_cut_nothing_are_let_go() {
    for region in [
        vec!["origin", "main"],
        vec!["--depth=1", "--no-depth"],
        vec!["--update-shallow", "--no-update-shallow"],
        vec!["--unshallow", "origin"],
        // Git refuses these words before it does anything.
        vec!["--depth"],
        vec!["--de=1"],
        vec!["--", "--depth=1"],
        vec!["--upload-pack", "--depth=1"],
    ] {
        assert!(found("fetch", region.as_slice()).is_empty(), "{region:?}");
        assert!(found("pull", region.as_slice()).is_empty(), "{region:?}");
    }
    assert!(found("clone", &["--depth=1"]).is_empty());
}
