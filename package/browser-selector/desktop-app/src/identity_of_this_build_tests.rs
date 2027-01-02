//! Every library the server links from this repository is part of the build's identity.
//!
//! `Cargo.lock` records no sources for a library named by its path,
//! so `build.rs` has to name each one.
//! One it leaves out would let an update keep the old server running,
//! because the new client and the old server would hold the same identity.

/// This package's manifest,
/// as text.
/// What:
///     `include_str!` puts the text of a file into the program while it is compiled;
///     the path counts from this file.
/// Why:
///     The manifest names the libraries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import MANIFEST from '../Cargo.toml' with { type: 'text' };
/// ```
const MANIFEST: &str = include_str!("../Cargo.toml");

/// The build script,
/// as text.
const BUILD_SCRIPT: &str = include_str!("../build.rs");

/// The libraries the client alone uses,
/// to start the server and replace its own process with the picker.
/// The server does not link them,
/// so a change in one gives the server nothing to restart for.
const USED_BY_THE_CLIENT_ALONE: &[&str] = &[
    "../../starting-and-watching-programs/core-rust",
    "../../server-life/core-rust",
];

/// What:
///     The folders of the libraries under `[dependencies]` that are named by their path.
///     `Vec<&'static str>` is an owned list of texts built into the program.
/// Why:
///     These are the ones whose sources `Cargo.lock` does not record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersOfPathDependencies(): string[];
/// ```
fn folders_of_path_dependencies() -> Vec<&'static str> {
    // What:     `.split_once(text)` cuts at the first place of the text and answers both sides as an `Option`,
    //           Rust's "a value or nothing"; `.expect(text)` takes the value or ends the test with the words.
    // Why:      Only the table between this heading and the next one holds what the programs link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = MANIFEST.split('\n[dependencies]\n')[1].split('\n[')[0];
    // ```
    let (_, after_the_heading) = MANIFEST
        .split_once("\n[dependencies]\n")
        .expect("the manifest has dependencies");
    let (table, _) = after_the_heading
        .split_once("\n[")
        .expect("another table follows");
    let mut folders = Vec::new();
    // `.lines()` walks the lines.
    for line in table.lines() {
        // What:     `if let Some((_, rest)) = ...` runs the block only for a line that names a path;
        //           `&& let` asks for a second thing, the text up to the closing quote.
        // Why:      A comment or a library from the registry names none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = /path = "([^"]*)"/.exec(line)?.[1];
        // ```
        if let Some((_, rest)) = line.split_once("path = \"")
            && let Some((folder, _)) = rest.split_once('"')
        {
            folders.push(folder);
        }
    }
    return folders;
}

/// What:
///     Each of those folders,
///     except the one only the client uses,
///     stands in the build script's list with its sources and its manifest.
/// Why:
///     A library added later is then not forgotten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every library the server links is part of the identity', () => { });
/// ```
#[test]
fn every_library_the_server_links_from_this_repository_is_part_of_the_identity() {
    let folders = folders_of_path_dependencies();
    // `.contains(&x)` asks whether the list holds the value; the `&` lends it.
    for alone in USED_BY_THE_CLIENT_ALONE {
        assert!(
            folders.contains(alone),
            "the manifest was read wrongly, or the client starts the server another way: {folders:?}"
        );
    }
    for folder in folders {
        if USED_BY_THE_CLIENT_ALONE.contains(&folder) {
            continue;
        }
        for place in ["src", "Cargo.toml"] {
            // `format!` builds text; `\"` is a quote inside it.
            let entry = format!("\"{folder}/{place}\"");
            assert!(
                BUILD_SCRIPT.contains(&entry),
                "build.rs does not name {entry}, so an update of that library would keep the old server running"
            );
        }
    }
}
