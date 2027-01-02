//! Compiles the picker markup into Rust bindings and gives the build its identity,
//! before Cargo compiles the programs.

/// Read files and folders.
/// What:
///     The module `std::fs`,
///     brought in under its own name `fs`.
/// Why:
///     The identity is made from the contents of the sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns,
///     the sibling of the borrowed `Path`.
/// Why:
///     The found files are collected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// The methods of a fingerprint that is fed piece by piece.
/// What:
///     `Digest` is the trait that gives `Sha256` its `new`,
///     `update` and `finalize`.
/// Why:
///     A method of a trait can be called only where the trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hash = createHash('sha256'); hash.update(bytes); hash.digest('hex');
/// ```
use sha2::Digest;
/// A fingerprint of bytes.
/// What:
///     `Sha256` turns any number of bytes into 32 bytes that are different for different input.
/// Why:
///     Two builds from different sources get different identities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::Sha256;

/// What:
///     The places whose contents make the identity,
///     relative to the package's folder.
///     `[&str; 11]` is a list of exactly eleven borrowed texts.
///     `..` in a path means "the folder above".
/// Why:
///     The sources,
///     the markup and the locked dependencies are what a program is built from;
///     the manifest and this script say how.
///     The crate the server and the client share,
///     the connection crate they both use
///     and the crate that watches folders for the server
///     are path dependencies,
///     whose sources `Cargo.lock` does not record,
///     so they are listed here.
///     The library that starts the server is not listed:
///     the server does not link it,
///     so a change in it gives the server nothing to restart for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTENTS_OF_THE_BUILD = [
///   'src', 'ui', 'Cargo.lock', 'Cargo.toml', 'build.rs',
///   '../shared/src', '../shared/Cargo.toml',
///   '../../connection/src', '../../connection/Cargo.toml',
///   '../../watch/src', '../../watch/Cargo.toml',
/// ];
/// ```
const CONTENTS_OF_THE_BUILD: [&str; 11] = [
    "src",
    "ui",
    "Cargo.lock",
    "Cargo.toml",
    "build.rs",
    "../shared-by-client-and-server/src",
    "../shared-by-client-and-server/Cargo.toml",
    "../../connection-between-a-client-and-its-server/core-rust/src",
    "../../connection-between-a-client-and-its-server/core-rust/Cargo.toml",
    "../../debounced-folder-watch/core-rust/src",
    "../../debounced-folder-watch/core-rust/Cargo.toml",
];

/// What:
///     Cargo runs this entry point before compiling the programs.
/// Why:
///     The programs need typed access to the picker window and the identity of the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void { compileSlint('ui/picker.slint'); setEnvironment('BUILD_ID', identity); }
/// ```
fn main() {
    // What:     Compiles the markup; `.expect(text)` stops the build with the text if the compiler returns an
    //           error.
    // Why:      The programs require a valid picker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compileSlint('ui/picker.slint'); // throws on failure
    // ```
    slint_build::compile("ui/picker.slint").expect("compile browser picker");
    // What:     A line starting `cargo:rustc-env=` sets a variable the compiler reads through `env!`.
    //           `println!` prints a line to Cargo; the `!` marks a macro, code that writes code.
    //           `&CONTENTS_OF_THE_BUILD` lends the list.
    // Why:      The program's code holds its build's identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`cargo:rustc-env=BROWSER_SELECTOR_BUILD_ID=${identityOf(CONTENTS_OF_THE_BUILD)}`);
    // ```
    println!(
        "cargo:rustc-env=BROWSER_SELECTOR_BUILD_ID={}",
        identity_of(&CONTENTS_OF_THE_BUILD)
    );
    // What:     `rerun-if-changed` tells Cargo to run this script again when that place changes.
    // Why:      Printing any such line replaces Cargo's own watch of the whole package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const place of CONTENTS_OF_THE_BUILD) console.log(`cargo:rerun-if-changed=${place}`);
    // ```
    for place in CONTENTS_OF_THE_BUILD {
        println!("cargo:rerun-if-changed={place}");
    }
}

/// What:
///     The fingerprint of every file at and below `places`,
///     their names included,
///     as hexadecimal text.
///     `&[&str]` lends a list of texts.
/// Why:
///     A changed,
///     added,
///     removed or renamed file changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identityOf(places: readonly string[]): string;
/// ```
fn identity_of(places: &[&str]) -> String {
    // `let mut` declares a list that may change; `.sort()` orders it.
    let mut files = files_below(places);
    files.sort();
    // `Sha256::new()` is a fingerprint with nothing fed yet.
    let mut fingerprint = Sha256::new();
    for file in files {
        // What:     `.to_string_lossy()` views the path as text, with replacement characters where it is not.
        //           `fs::read(&file)` reads the whole file and `.expect(...)` stops the build when it cannot.
        // Why:      Name and contents are both part of the source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const contents = fs.readFileSync(file);
        // ```
        let name = file.to_string_lossy();
        let contents = fs::read(&file).expect("read a source file");
        // What:     `.len().to_le_bytes()` writes a length as bytes; `.update(...)` feeds bytes to the
        //           fingerprint.
        // Why:      The lengths keep one file's end apart from the next one's start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash.update(lengthBytes(name)); hash.update(name);
        // ```
        fingerprint.update(name.len().to_le_bytes());
        fingerprint.update(name.as_bytes());
        fingerprint.update(contents.len().to_le_bytes());
        // `&contents` lends the bytes.
        fingerprint.update(&contents);
    }
    // What:     `.finalize()` answers the 32 bytes; `.iter().map(|byte| ...)` writes each as two hexadecimal
    //           digits, with `|byte| ...` an arrow function, and `.collect()` joins the pieces into a `String`.
    // Why:      The identity travels as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hash.digest('hex');
    // ```
    return fingerprint
        .finalize()
        .iter()
        .map(|byte| return format!("{byte:02x}"))
        .collect();
}

/// What:
///     Every file at and below `places`.
///     `Vec<PathBuf>` is an owned list of owned paths.
/// Why:
///     Sources can stand in folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesBelow(places: readonly string[]): string[];
/// ```
fn files_below(places: &[&str]) -> Vec<PathBuf> {
    // What:     `.iter().map(PathBuf::from).collect()` turns each text into a path and gathers them.
    // Why:      A list of places still to look at, in place of a function calling itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting = [...places]; const files: string[] = [];
    // ```
    let mut waiting: Vec<PathBuf> = places.iter().map(PathBuf::from).collect();
    let mut files = Vec::new();
    // `while let Some(place) = waiting.pop()` takes places from the list until it is empty.
    while let Some(place) = waiting.pop() {
        // `.is_dir()` asks whether it is a folder.
        if place.is_dir() {
            // What:     `fs::read_dir` walks a folder's entries; each entry is a `Result`, so `.expect` is used
            //           again.
            // Why:      Its entries are looked at later.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const entry of fs.readdirSync(place)) waiting.push(join(place, entry));
            // ```
            for entry in fs::read_dir(&place).expect("list a source folder") {
                waiting.push(entry.expect("read a source folder's entry").path());
            }
        } else {
            files.push(place);
        }
    }
    return files;
}
