//! A call of podman from a test's own home leaves no record in the person's folders.

use monochromatic_empty_home as _;

#[path = "support/world.rs"]
mod world;

use std::path::{
    Path,
    PathBuf,
};

use crate::world::{
    World,
    make_world,
    run_shadow,
    write_program,
};

/// The entries of one folder,
/// or nothing when the folder is not there.
fn entries_of(folder: &Path) -> Option<Vec<PathBuf>> {
    let entries = std::fs::read_dir(folder).ok()?;
    let mut names: Vec<PathBuf> = Vec::new();
    for found in entries {
        if let Ok(entry) = found {
            names.push(entry.path());
        }
    }
    names.sort();
    return Some(names);
}

#[test]
fn a_call_from_a_test_home_leaves_no_record_anywhere() {
    let world: World = make_world();
    let person_state: Option<PathBuf> = std::env::var_os("HOME")
        .map(|home| return PathBuf::from(home).join(".local/state/podman-lean/checkouts"));
    let before: Option<Vec<PathBuf>> = match &person_state {
        Some(folder) => entries_of(folder),
        None => None,
    };
    let output = run_shadow(&world, &["run", "--rm", "alpine", "true"], &[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text_home: PathBuf = world.home.join(".local/state/podman-lean");
    assert!(
        !text_home.exists(),
        "a record was written below the test's home: {}",
        text_home.display()
    );
    if let Some(folder) = &person_state {
        let after: Option<Vec<PathBuf>> = entries_of(folder);
        assert_eq!(before, after, "the person's state folder changed");
    }
}

#[test]
fn a_call_from_a_throwaway_home_does_not_even_ask_for_a_service() {
    let world: World = make_world();
    let marker: PathBuf = world.home.join("systemd-run-started");
    let script: String = format!("#!/bin/sh\nprintf started > \"{}\"\n", marker.display());
    write_program(&world.fake_directory.join("systemd-run"), script.as_bytes());
    let output = run_shadow(&world, &["run", "--rm", "alpine", "true"], &[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !marker.exists(),
        "a call from a throwaway home asked the manager for a service"
    );
    assert!(
        !world.home.join(".local/state/podman-lean").exists(),
        "a call from a throwaway home wrote state"
    );
}

#[test]
fn a_call_that_names_another_storage_leaves_no_record_either() {
    let world: World = make_world();
    let output = run_shadow(
        &world,
        &["--root", "/somewhere/else", "run", "--rm", "alpine", "true"],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !world.home.join(".local/state/podman-lean").exists(),
        "a record was written below the test's home"
    );
}
