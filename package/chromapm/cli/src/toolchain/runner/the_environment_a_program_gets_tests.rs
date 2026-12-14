//! What:
//! Unit tests of the environment a program this tool starts is given:
//! the scope's home,
//! the whole inherited environment kept,
//! and `PATH` led by the scope's own directories with the inherited ones after them.
//! Why:
//! An installer that writes into the account's home instead of the scope's leaves the tool where `list` cannot find it,
//! so the merge is the behaviour these controls hold.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-environment-a-program-gets-tests.ts
//! test('the toolchain environment sets HOME and leads PATH with the scope directories', () => { ... });
//! ```

/// Imports `Path` from `std::path`,
/// a borrowed path,
/// its sibling `PathBuf` being an owned one.
use std::path::Path;

/// Imports what this control uses from `super::super::scope`:
/// the exposure directory's relative name,
/// the environment map,
/// and the scope of a repository.
use super::super::scope::{
    EXPOSURE_DIR_RELATIVE,
    EnvMap,
    repo_scope,
};
/// Imports the environment under test.
use super::toolchain_path_env;

/// Imports the operating-system text types,
/// whose text-only cousins are `&str` and `String`,
/// so a control can hand the builders a `PATH` whose bytes are not text.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports the trait that reads a byte list as operating-system text.
use std::os::unix::ffi::OsStrExt;

#[test]
fn the_toolchain_environment_sets_home_and_leads_path_with_the_scope_directories() {
    let env = EnvMap::from_pairs(&[
        ("HOME", "/real/home"),
        ("PATH", "/usr/bin:/bin"),
        ("KEEP", "me"),
        ("CARGO_HOME", "/cargo"),
    ]);
    let scope = repo_scope(std::path::Path::new("/work"), &env).expect("a scope");
    let merged = toolchain_path_env(&scope, &env);
    assert_eq!(merged.get("HOME").map(String::as_str), Some("/real/home"));
    assert_eq!(merged.get("KEEP").map(String::as_str), Some("me"));
    let path = merged.get("PATH").expect("PATH");
    let parts: Vec<&str> = path.split(':').collect();
    assert_eq!(
        parts[0],
        Path::new("/work")
            .join(EXPOSURE_DIR_RELATIVE)
            .to_str()
            .expect("a path of utf-8 names")
    );
    assert!(parts.contains(&"/cargo/bin"));
    assert_eq!(&parts[parts.len() - 2..], &["/usr/bin", "/bin"]);
}

/// The environment map answers `PATH` as operating-system text and nothing else,
/// even when the list holds a byte that is not text.
/// Why:
/// A text read of the variable is what made one such entry cost the whole list (issue 6803).
#[test]
fn the_environment_answers_path_as_operating_system_text() {
    // What: one entry ending in byte `0xFF`, which no UTF-8 sequence starts with, then a list of text.
    // Why:  the case is the bytes of the variable, and this fixture builds them without touching the test's own
    //       environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = Buffer.concat([Buffer.from('/a-folder-that-is-not-text-'), Buffer.from([0xff])])
    // const pathVariable = Buffer.concat([entry, Buffer.from(':/usr/bin:/bin')])
    // ```
    let mut entry: OsString = OsString::from("/a-folder-that-is-not-text-");
    entry.push(OsStr::from_bytes(&[0xff]));
    let mut path_variable: OsString = entry.clone();
    path_variable.push(":/usr/bin:/bin");
    let env: EnvMap = EnvMap::from_os_pairs(&[
        (OsStr::new("HOME"), OsStr::new("/real/home")),
        (OsStr::new("PATH"), path_variable.as_os_str()),
    ]);

    // What: `get("PATH")` answers `None` because the text map cannot hold the list, and `path_variable()` answers the
    // whole list as the bytes it is made of.
    // Why:  one reader for the variable is what keeps a later round from writing a second, lossy one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(env.get('PATH')).toBeUndefined()
    // expect(env.pathVariable()).toEqual(pathVariable)
    // ```
    assert_eq!(env.get("PATH"), None);
    assert_eq!(env.path_variable(), Some(path_variable));
}

/// A `PATH` entry whose bytes are not text keeps its place in the list the program gets,
/// written as its nearest text,
/// and every entry after it stands as it was.
/// Why:
/// The program's environment is a map of text,
/// so the one entry it cannot hold must not take the rest of the list with it (issue 6803).
#[test]
fn an_entry_that_is_not_text_keeps_its_place_and_costs_no_other_entry() {
    let mut entry: OsString = OsString::from("/a-folder-that-is-not-text-");
    entry.push(OsStr::from_bytes(&[0xff]));
    let mut path_variable: OsString = entry.clone();
    path_variable.push(":/usr/bin:/bin");
    let env: EnvMap = EnvMap::from_os_pairs(&[
        (OsStr::new("HOME"), OsStr::new("/real/home")),
        (OsStr::new("PATH"), path_variable.as_os_str()),
    ]);
    let scope = repo_scope(Path::new("/work"), &env).expect("a scope");

    let merged = toolchain_path_env(&scope, &env);
    let path = merged.get("PATH").expect("PATH");
    let parts: Vec<&str> = path.split(':').collect();

    // What: the entry that is not text appears as itself with the byte it cannot carry replaced by U+FFFD, and the
    // two entries after it are the ones the list held.
    // Why:  a list that dropped the entry would lose one directory, and a list that dropped the rest would lose
    //       `cargo`, `sh` and every other program the install needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nearestText = '/a-folder-that-is-not-text-\ufffd'
    // expect(parts.slice(-3)).toEqual([nearestText, '/usr/bin', '/bin'])
    // ```
    let nearest_text: String = format!("/a-folder-that-is-not-text-{}", '\u{fffd}');
    assert_eq!(
        &parts[parts.len() - 3..],
        &[nearest_text.as_str(), "/usr/bin", "/bin"],
        "the entry whose bytes are not text did not keep its place, or cost the entries after it: {path}"
    );
}
