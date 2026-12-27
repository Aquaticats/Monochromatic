//! The Flatpak changes a few lines of zbus while it is built
//! (`flatpak/zbus-6-send-begin-after-the-replies.patch`).
//! This test reads the zbus this app is built with and says when those lines are no longer there,
//! so that an update of zbus shows it and not the next release.

/// What:
///     `PathBuf` is a file path a value owns;
///     its sibling `&Path` only lends one.
/// Why:
///     The place of the downloaded crates is put together piece by piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///     `include_str!` puts the text of a file into the program while it is built.
/// Why:
///     The test then reads the patch the build uses,
///     from wherever it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import PATCH from '../flatpak/zbus-6-send-begin-after-the-replies.patch' with { type: 'text' };
/// ```
const PATCH: &str = include_str!("../flatpak/zbus-6-send-begin-after-the-replies.patch");

/// The lock file with the version of every crate.
const LOCK: &str = include_str!("../Cargo.lock");

/// The version of zbus 6 in the lock file.
/// zbus 5 stands there too,
/// for crates that have not moved on.
fn version_of_zbus_6() -> &'static str {
    let mut names_zbus = false;
    for line in LOCK.lines() {
        // `if let Some(…) = …` runs its block only when there is a value, and names it.
        if names_zbus && let Some(rest) = line.strip_prefix("version = \"6.") {
            let start = line.len() - rest.len() - "6.".len();
            return line[start..].trim_end_matches('"');
        }
        names_zbus = line == "name = \"zbus\"" || (names_zbus && !line.is_empty());
    }
    panic!("Cargo.lock names no zbus 6: the patch and this test can go");
}

/// What:
///     `source_of_zbus` returns the text of the file the patch changes.
///     Cargo keeps downloaded crates under `registry/src/<registry>/`,
///     and the Flatpak's build under `vendor/`.
/// Why:
///     The test compares with what is really built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceOfZbus(version: string): string
/// ```
fn source_of_zbus(version: &str) -> String {
    let cargo_home = match std::env::var_os("CARGO_HOME") {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(std::env::var_os("HOME").expect("HOME is set")).join(".cargo"),
    };
    let mut roots = vec![cargo_home.join("vendor")];
    // There is one folder for each registry; `flatten` leaves out what could not be read.
    if let Ok(registries) = std::fs::read_dir(cargo_home.join("registry/src")) {
        for registry in registries.flatten() {
            roots.push(registry.path());
        }
    }
    let inner = format!("zbus-{version}/src/connection/handshake/client.rs");
    for root in &roots {
        if let Ok(text) = std::fs::read_to_string(root.join(&inner)) {
            return text;
        }
    }
    panic!("no {inner} in any of {roots:?}");
}

/// What:
///     `side_of` puts the lines of one hunk of the patch together as they stand before it (`-`)
///     or after it (`+`).
/// Why:
///     `patch` looks for just this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sideOf(hunk: string, sign: '-' | '+'): string
/// ```
fn side_of(
    hunk: &str,
    sign: char,
) -> String {
    let mut side = String::new();
    // The first line is the rest of the `@@` line.
    for line in hunk.lines().skip(1) {
        // A line without a sign is an empty line that both sides have.
        let first = line.chars().next().unwrap_or(' ');
        if first == ' ' || first == sign {
            side.push_str(line.get(1..).unwrap_or(""));
            side.push('\n');
        }
    }
    return side;
}

/// Every hunk finds its lines in the zbus of the lock file.
/// In the Flatpak's own build they are changed already.
#[test]
fn the_patch_of_the_flatpak_fits_the_zbus_of_the_lock_file() {
    let version = version_of_zbus_6();
    let source = source_of_zbus(version);
    let mut hunks = 0;
    for hunk in PATCH.split("\n@@ ").skip(1) {
        hunks += 1;
        assert!(
            source.contains(&side_of(hunk, '-')) || source.contains(&side_of(hunk, '+')),
            "zbus {version} no longer has the lines hunk {hunks} of \
             flatpak/zbus-6-send-begin-after-the-replies.patch changes: \
             look whether it is still needed \
             (doc/troubleshooting/zbus-6-inside-a-flatpak-with-xdg-dbus-proxy-before-0-1-6.md), \
             then make it fit"
        );
    }
    assert!(hunks > 0, "the patch has hunks");
}
