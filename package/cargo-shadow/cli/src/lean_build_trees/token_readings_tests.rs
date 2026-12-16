//! The tests of the readings one prerequisite's bytes have:
//! the path the producer wrote,
//! the path the same bytes name under a C compiler's escaping,
//! and the tokens a rule broke into.
//! Every byte string here is built the way its producer's source builds it,
//! and the line beside it names the source.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use super::paths_of;

/// What:
/// `fn readings(listed: &[u8]) -> super::Prerequisite` is the one prerequisite a rule lists.
/// Why:
/// Each test writes one rule,
/// so one accessor keeps every assertion about one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readings = (listed: Buffer): Prerequisite => { const found = pathsOf(listed); if (found.length !== 1) throw new Error(`one prerequisite: ${found.length}`); return found[0]; };
/// ```
fn readings(listed: &[u8]) -> super::Prerequisite {
    let found: Vec<super::Prerequisite> = paths_of(listed);
    assert_eq!(
        found.len(),
        1,
        "one prerequisite is listed: {}",
        found.len()
    );
    return found
        .into_iter()
        .next()
        .expect("one prerequisite was found");
}

/// What:
/// `fn bytes(path: &str) -> Vec<u8>` is a path's own bytes.
/// Why:
/// The readings are compared as bytes,
/// because a name that is not UTF-8 is a name this reader keeps as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = (path: string): Buffer => Buffer.from(path, 'latin1');
/// ```
fn bytes(path: &str) -> Vec<u8> {
    return Vec::from(path.as_bytes());
}

/// What:
/// `fn beside(found: &super::Prerequisite) -> Vec<Vec<u8>>` is every reading of a prerequisite that is a whole path.
/// Why:
/// A caller that takes a lead reads the path the producer wrote and the C compiler's reading of the same bytes,
/// so the assertions are about those two together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beside = (found: Prerequisite): Buffer[] => [...(found.written ? [found.written] : []), ...found.compilerReadings];
/// ```
fn beside(found: &super::Prerequisite) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    if let Some(written) = &found.written {
        out.push(written.clone().into_os_string().into_vec());
    }
    for reading in &found.compiler_readings {
        out.push(reading.clone().into_os_string().into_vec());
    }
    return out;
}

#[test]
fn a_c_compilers_doubled_backslash_before_a_space_names_the_path_it_wrote() {
    // What: GCC's `munge` writes every backslash that stands directly before a space twice and escapes the space after it
    // (`libcpp/mkdeps.cc:159-179` at `d2ad1dba8`), and clang's `quoteMakeTarget` does the same
    // (`clang/lib/Basic/MakeSupport.cpp:14-38` at `2768887e5a`, whose comment at `:66-82` spells out that the folder `a\ b` is
    // written `a\\\ b`).
    // Why: the joined reading of those bytes holds two backslashes before the space, so the path the file system holds was read as
    // gone and a live tree was removed at the ten-day mark
    // (Low 1 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = readings(Buffer.from('/src/a\\\\\\ b/src/lib.rs')); assert(beside(found).includes(Buffer.from('/src/a\\ b/src/lib.rs')));
    // ```
    let listed: &[u8] = b"/src/a\\\\\\ b/src/lib.rs";
    let found: super::Prerequisite = readings(listed);
    let wanted: Vec<u8> = bytes("/src/a\\ b/src/lib.rs");
    assert!(
        beside(&found).contains(&wanted),
        "the folder named `a\\ b` is named by one reading of these bytes: {:?}",
        beside(&found)
            .iter()
            .map(|reading| {
                return String::from_utf8_lossy(reading).into_owned();
            })
            .collect::<Vec<String>>()
    );
    // What: the bytes as written stay the first reading, so a rustc path that really holds those two backslashes is still named.
    // Why: the two producers write different bytes for the same name, and neither reading may be dropped.
    assert_eq!(
        found.written,
        Some(PathBuf::from(OsString::from_vec(bytes(
            "/src/a\\\\ b/src/lib.rs"
        ))))
    );
}

#[test]
fn the_rustc_form_of_the_same_folder_is_the_path_the_producer_wrote() {
    // A control: rustc escapes the space and leaves the backslash alone, so the same folder is written with two backslashes.
    let listed: &[u8] = b"/src/a\\\\ b/src/lib.rs";
    let found: super::Prerequisite = readings(listed);
    assert_eq!(
        found.written,
        Some(PathBuf::from(OsString::from_vec(bytes(
            "/src/a\\ b/src/lib.rs"
        )))),
        "the bytes rustc writes are the path itself"
    );
}

#[test]
fn a_c_compilers_doubled_backslash_before_a_tab_is_not_halved() {
    // A control for the run rule: the halving is for a run a space follows, and a compiler writes a tab as a backslash and a tab.
    // The bytes as written hold the tab, so no run of backslashes is before it.
    let listed: &[u8] = b"/src/a\tb/src/lib.rs";
    let found: super::Prerequisite = readings(listed);
    assert_eq!(
        found.written,
        Some(PathBuf::from(OsString::from_vec(bytes(
            "/src/a\tb/src/lib.rs"
        ))))
    );
    assert!(found.compiler_readings.is_empty());
}

#[test]
fn a_run_of_two_backslashes_that_no_space_follows_is_left_as_it_is() {
    // A control for the same rule: a name that holds two backslashes and no space is not a compiler's doubling.
    let listed: &[u8] = b"/src/a\\b/src/lib.rs";
    let found: super::Prerequisite = readings(listed);
    assert_eq!(
        found.written,
        Some(PathBuf::from(OsString::from_vec(bytes(
            "/src/a\\b/src/lib.rs"
        )))),
    );
    assert!(
        found.compiler_readings.is_empty(),
        "no reading is made where no run a space follows is halved: {:?}",
        found.compiler_readings
    );
}

#[test]
fn the_other_escapes_of_a_c_compiler_are_still_read() {
    // What: `$$` for `$`, a backslash before `#`, and a backslash before a tab are the three escapes this reader already knew
    // (`libcpp/mkdeps.cc:148-158`, `:172-177`, `:181-184`).
    // Why: the halving rule is added beside them, and a rule that took a run of backslashes before any byte would have lost them.
    let listed: &[u8] = b"/src/a$$b/\\#c/d\\\te/src/lib.rs";
    let found: super::Prerequisite = readings(listed);
    assert!(
        beside(&found).contains(&bytes("/src/a$b/#c/d\te/src/lib.rs")),
        "the C compiler's own escapes name the path: {:?}",
        beside(&found)
            .iter()
            .map(|reading| {
                return String::from_utf8_lossy(reading).into_owned();
            })
            .collect::<Vec<String>>()
    );
}
