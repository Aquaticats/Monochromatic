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
