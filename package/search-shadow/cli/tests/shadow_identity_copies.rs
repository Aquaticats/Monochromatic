//! What:
//! The check that the three shadow crates carry one copy of the rule "a shadow never starts a shadow".
//! Why:
//! `cargo-shadow`,
//! `pnpm-shadow` and `search-shadow` share no shipped dependency,
//! so `src/shadow_identity.rs`,
//! every file in `src/shadow_identity/` and the tests are byte-identical copies,
//! one per crate.
//! A copy that changed alone would make one shadow judge another by a different identity text,
//! and a shadow that the others skip is a shadow that can be started as a real tool.
//! This file is one of those copies,
//! so it sits in the `tests/` folder of each crate and each package's own test task runs it.
//! It reads the folder itself rather than a list of the folder's file names,
//! so a part added to one crate alone fails,
//! a part whose name differs fails,
//! and a part whose bytes differ fails,
//! and every failure names the file and the two crate folders it compared.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const own: string = thisCrate()
//! const ownFiles: Set<string> = filesUnder(join(own, IDENTITY_FOLDER))
//! for (const crate of SHADOW_CRATES) {
//!   if (resolve(crate) === resolve(own)) continue
//!   const otherFiles: Set<string> = filesUnder(join(crate, IDENTITY_FOLDER))
//!   for (const file of minus(ownFiles, otherFiles)) fail(`${file} is here and not there`)
//!   for (const file of minus(otherFiles, ownFiles)) fail(`${file} is there and not here`)
//!   for (const file of both(ownFiles, otherFiles)) compareCopies(file, own, crate)
//!   for (const file of LISTED_FILES) compareCopies(file, own, crate)
//! }
//! ```

use monochromatic_empty_home as _;

/// Imports the ordered set type,
/// whose sibling `HashSet` keeps no order and whose sibling `Vec` may hold one value twice.
/// The file names of two folders are compared as sets,
/// and an ordered one prints a failure in the same order on every run.
use std::collections::BTreeSet;
/// Imports the file-system module that reads a folder's entries and a file's bytes.
use std::fs;
/// Imports the borrowed path type.
/// Its owning sibling is `PathBuf`.
use std::path::Path;
/// Imports the owning path type.
/// The walk builds each path piece by piece.
use std::path::PathBuf;

/// What:
/// `const IDENTITY_FOLDER: &str = "src/shadow_identity";` names the copied folder.
/// The path is relative to the crate's folder,
/// and every file below it must be the same in every shadow crate.
/// Why:
/// The walk reads this folder rather than a list of its file names,
/// so a part that one crate added and the others did not is compared instead of skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDENTITY_FOLDER = "src/shadow_identity"
/// ```
const IDENTITY_FOLDER: &str = "src/shadow_identity";

/// What:
/// `const LISTED_FILES: &[&str] = &[...]` names the copied files that sit outside `IDENTITY_FOLDER`,
/// as paths relative to the crate's folder.
/// They are the module of the rule,
/// the unit tests of that module,
/// and this file.
/// Why:
/// No walk of a folder sees them,
/// so this list is their only comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LISTED_FILES = ["src/shadow_identity.rs", "src/shadow_identity_tests.rs", "tests/shadow_identity_copies.rs"]
/// ```
const LISTED_FILES: &[&str] = &[
    "src/shadow_identity.rs",
    "src/shadow_identity_tests.rs",
    "tests/shadow_identity_copies.rs",
];

/// What:
/// `const SHADOW_CRATES: &[&str] = &[...]` names every crate that carries a copy.
/// Each is named by its folder under `package/`,
/// which is `package/<name>/cli`.
/// Why:
/// Every crate runs this one file,
/// so the list names all three and the test skips the crate it is running in;
/// a list of "the other two" cannot be written once for three crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_CRATES = ["cargo-shadow", "pnpm-shadow", "search-shadow"]
/// ```
const SHADOW_CRATES: &[&str] = &["cargo-shadow", "pnpm-shadow", "search-shadow"];

/// What:
/// `fn this_crate() -> PathBuf` gives this crate's own folder.
/// It is the folder this source is in.
/// Why:
/// Every path the check builds starts here,
/// and cargo writes the build machine's folder into the binary at build time.
/// A nextest archive replayed under another root cannot rewrite those bytes,
/// so the run-time value wins when nextest sets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisCrate(): string { return manifestDirectory() }
/// ```
fn this_crate() -> PathBuf {
    // What: `std::env::var_os("CARGO_MANIFEST_DIR")` reads the folder as operating-system text while the test runs,
    // which is the remapped package's folder when nextest replays an archive.
    // Why: `env!` pastes the build machine's folder into the binary, and a remap cannot change bytes already there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifestDirectory: string = process.env.CARGO_MANIFEST_DIR ?? ""
    // ```
    // What: The compiled-in value is the fallback for a run that was given no runtime value,
    // such as a directly started test binary on the machine that built it.
    // Why: A build machine's folder is still this crate's folder there.
    let folder: PathBuf = match std::env::var_os("CARGO_MANIFEST_DIR") {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")),
    };
    // What: The answer is already the owning path type; no file is touched.
    // Why: The caller joins names onto it.
    return folder;
}

/// What:
/// `fn packages_folder() -> PathBuf` gives the folder that holds every crate's package folder,
/// which is `package/` in this repository.
/// Why:
/// A sibling crate is named from here (`package/<name>/cli`),
/// so the three names are relative to one known place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packagesFolder(): string { return dirname(dirname(thisCrate())) }
/// ```
fn packages_folder() -> PathBuf {
    // What: `this_crate()` gives `package/<name>/cli`, held here in the owning path type.
    // Why: Its two parents are needed, and a borrowed parent must outlive the value it points into.
    let crate_folder: PathBuf = this_crate();
    // What: `.parent()` gives the folder that holds this path, or `None` when there is none;
    // its sibling `.ancestors()` walks every parent at once.
    // Why: One step up is `package/<name>`, the crate's package folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shadowFolder: string | undefined = dirnameOrUndefined(crateFolder)
    // ```
    let shadow_folder: Option<&Path> = crate_folder.parent();
    // What: `.and_then(Path::parent)` takes the second step only when the first found a folder.
    // Why: Two steps up is `package/`, where every crate is named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packages: string | undefined = shadowFolder === undefined ? undefined : dirnameOrUndefined(shadowFolder)
    // ```
    let packages: Option<&Path> = shadow_folder.and_then(Path::parent);
    // What: `.expect("...")` takes the value out of the `Option`, and ends the program with the message when there is none.
    // `.to_path_buf()` copies the borrowed path into the owning form.
    // Why: A folder that is not `package/<name>/cli` means this file runs where the three-crate rule does not hold,
    // and a check that cannot find its siblings must say so instead of passing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (packages === undefined) throw new Error("the package folder above this crate's folder")
    // return packages
    // ```
    return packages
        .expect("the package folder above this crate's folder")
        .to_path_buf();
}

/// What:
/// `fn compare_copies(file: &Path, own_crate: &Path, other_crate: &Path, failures: &mut Vec<String>)`
/// reads one relative file in two crates and records one line when their bytes differ.
/// `&Path` lends a path without giving up ownership,
/// and `&mut Vec<String>` lends the failure list so this function can append to it.
/// Why:
/// One file is one comparison,
/// and collecting the lines lets a reader see every difference in one failing run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareCopies(file: string, own: string, other: string, failures: string[]): void {
///   if (!readFileSync(join(own, file)).equals(readFileSync(join(other, file)))) {
///     failures.push(`${join(other, file)} differs from ${join(own, file)}`)
///   }
/// }
/// ```
fn compare_copies(
    file: &Path,
    own_crate: &Path,
    other_crate: &Path,
    failures: &mut Vec<String>,
) {
    // What: `PathBuf` holds each file's full path, built by joining the crate's folder and the relative name.
    // Why: The message names the file a reader must open, and a relative name alone would not say which crate.
    let own_path: PathBuf = own_crate.join(file);
    let other_path: PathBuf = other_crate.join(file);
    // What: `fs::read(...)` returns a `Result`: `Ok` with the file's whole contents as bytes (`Vec<u8>`),
    // or `Err` with the operating system's reason.
    // `.unwrap_or_else(|error| panic!(...))` takes the bytes out and, on `Err`, runs the closure,
    // which ends the program with the file's name and the reason.
    // The `|error| ...` form is a closure: a function written where it is used, borrowing this line's names.
    // Why: A copy that cannot be read is a finding in itself, and the check may not report "same" for bytes it never saw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let own: Uint8Array
    // try { own = readFileSync(ownPath) } catch (error) { throw new Error(`read ${ownPath}: ${error}`) }
    // ```
    let own: Vec<u8> =
        fs::read(&own_path).unwrap_or_else(|error| panic!("read {}: {error}", own_path.display()));
    // What: `&own_path` lends the path to the reader; the same call reads the other crate's copy of the file.
    // Why: The path is still needed for the message below, so it is borrowed rather than moved.
    let copy: Vec<u8> = fs::read(&other_path)
        .unwrap_or_else(|error| panic!("read {}: {error}", other_path.display()));
    // What: `if own != copy` compares the two byte lists element by element.
    // Why: Equal length and equal bytes is what "byte-identical copies" means; the name alone proves nothing.
    if own != copy {
        // What: `failures.push(format!(...))` builds one line, appends it to the failure list,
        // and `.display()` writes each path as text a person can read.
        // Why: The line names both files, so the reader knows which copy to change and which one it must match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // failures.push(`${otherPath} differs from ${ownPath}: change both, byte for byte`)
        // ```
        failures.push(format!(
            "{} differs from {}: change both, byte for byte",
            other_path.display(),
            own_path.display()
        ));
    }
}

/// What:
/// `fn files_under(folder: &Path) -> BTreeSet<PathBuf>` gives every file below `folder`,
/// as a path relative to `folder`.
/// Subfolders are read too.
/// Why:
/// A part of the rule can be a file of `src/shadow_identity/` or a file of a subfolder under it,
/// and the check must see either without a written list that goes stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesUnder(folder: string): Set<string> {
///   const found = new Set<string>()
///   const pending = [""]
///   while (pending.length > 0) {
///     const relative = pending.pop()!
///     for (const entry of readdirSync(join(folder, relative), { withFileTypes: true })) {
///       const name = joinWithSlash(relative, entry.name)
///       if (entry.isDirectory()) pending.push(name)
///       else found.add(name)
///     }
///   }
///   return found
/// }
/// ```
fn files_under(folder: &Path) -> BTreeSet<PathBuf> {
    // What: `BTreeSet::new()` makes an empty set: a collection that keeps each value at most once and hands it back in order.
    // Why: The same file must not be compared twice, and an ordered set prints a failure in the same order on every run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: Set<string> = new Set<string>()
    // ```
    let mut found: BTreeSet<PathBuf> = BTreeSet::new();
    // What: `Vec::new()` makes an empty growable list, used here as a stack of folders still to read.
    // Its siblings are `[T; N]` (a fixed length) and `&[T]` (borrowed from somewhere else).
    // Why: The walk finds subfolders as it goes, so the list of folders to read grows at run time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending: string[] = []
    // ```
    let mut pending: Vec<PathBuf> = Vec::new();
    // What: `PathBuf::new()` makes an empty path, which joined onto the folder below means the folder itself.
    // Why: The walk starts at the folder it was given, and an empty relative path is how it says "just there".
    pending.push(PathBuf::new());
    // What: `while let Some(relative) = pending.pop()` repeats while the stack has an item,
    // taking the last one out into `relative` on every round.
    // Why: Each round reads one folder and records the subfolders it finds, until none is left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (pending.length > 0) { const relative = pending.pop()! }
    // ```
    while let Some(relative) = pending.pop() {
        // What: `.join(&relative)` builds the folder's full path; `&relative` lends it because the stack still owns it.
        // Why: The file-system calls need a path from the repository's root, not one relative to the folder above.
        let here: PathBuf = folder.join(&relative);
        // What: `fs::read_dir` returns a `Result` holding an iterator of the folder's entries, or the operating system's reason.
        // Why: A folder that cannot be read would hide a part from the check, so it ends the program instead.
        let entries =
            fs::read_dir(&here).unwrap_or_else(|error| panic!("read {}: {error}", here.display()));
        // What: `for entry in entries` takes one folder entry per round.
        // Why: Every entry is either a file to record or a subfolder to read later.
        for entry in entries {
            // What: `std::fs::DirEntry` is one entry as the folder handed it over; the full path names the type here.
            // The entry itself is a `Result`, because reading a folder can fail part way through it,
            // and `.unwrap_or_else(...)` takes the entry out or ends the program with the reason.
            // Why: A folder whose middle cannot be read must say so, not pass as empty,
            // and a second binding name keeps the entry and the loop's value apart.
            let readable: std::fs::DirEntry = entry
                .unwrap_or_else(|error| panic!("read an entry of {}: {error}", here.display()));
            // What: `readable.file_type()` returns a `Result` holding the kind of entry (`is_dir()`, `is_file()` and so on);
            // `readable.path()` is that entry's full path, used only for the message.
            // Why: A subfolder holds more files and a file is a part of the rule, and only the kind tells them apart.
            let kind = readable.file_type().unwrap_or_else(|error| {
                panic!("read the kind of {}: {error}", readable.path().display())
            });
            // What: `relative.join(readable.file_name())` adds this entry's own name to the folder's relative path,
            // and `file_name()` gives the last piece of the name, with no folder in it.
            // Why: The set holds paths relative to the starting folder, which is what both crates can be asked for.
            let name: PathBuf = relative.join(readable.file_name());
            // What: `if kind.is_dir()` chooses between a subfolder and a file.
            // Why: A subfolder goes back on the stack to be read, and a file goes into the set.
            if kind.is_dir() {
                // What: `pending.push(name)` puts the subfolder on top of the stack; `name` is moved in, not copied.
                // Why: The next round reads it.
                pending.push(name);
            } else {
                // What: `found.insert(name)` adds the file to the set, which refuses a second copy of one path.
                // Why: The comparison is between sets of file names, so a repeat would answer nothing new.
                found.insert(name);
            }
        }
    }
    // What: `return found;` hands the whole set back to the caller and ends the function here.
    // Why: The caller compares it with a sibling crate's set of file names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found
    // ```
    return found;
}

#[test]
fn every_shadow_crate_carries_the_same_files_in_the_identity_folder() {
    // What: `this_crate()` is this crate's folder and `packages_folder()` is `package/` above it.
    // Why: Every path below is built from these two, so the check reads the tree it runs in.
    let own_crate: PathBuf = this_crate();
    let packages: PathBuf = packages_folder();
    // What: `fs::canonicalize` returns the one absolute path a name really is, with no `.`, no `..` and no symbolic link left.
    // Why: The crate this file runs in is also one of the three names, and the resolved paths are how that name is recognised as itself.
    let own_resolved: PathBuf = fs::canonicalize(&own_crate)
        .unwrap_or_else(|error| panic!("resolve {}: {error}", own_crate.display()));
    // What: `files_under` gives every part of the rule in this crate's folder.
    // Why: These are the names every sibling must carry, and the check must see one that no list names.
    let own_files: BTreeSet<PathBuf> = files_under(&own_crate.join(IDENTITY_FOLDER));
    // What: `Vec::new()` starts the list of lines a failing run prints; `&mut` below lends it to each comparison.
    // Why: One run reports every difference instead of stopping at the first.
    let mut failures: Vec<String> = Vec::new();
    // What: `for &crate_name in SHADOW_CRATES` takes each name by value: the `&` in the pattern copies the `&str` out of the slice.
    // Why: Every crate but this one is a sibling to compare against, and this one is skipped inside the loop.
    for &crate_name in SHADOW_CRATES {
        // What: `packages.join(crate_name).join("cli")` builds that crate's folder, `package/<name>/cli`.
        // Why: The three crates live in that one place, so the names above are all the check needs.
        let other: PathBuf = packages.join(crate_name).join("cli");
        // What: The sibling's folder is resolved the same way as this crate's.
        // Why: Two spellings of one folder must not be compared as two crates, and a missing folder must be reported.
        let other_resolved: PathBuf = fs::canonicalize(&other)
            .unwrap_or_else(|error| panic!("resolve {}: {error}", other.display()));
        // What: `==` on two paths compares the two resolved names piece by piece.
        // Why: A crate cannot be compared with itself, and this is the one the file runs in.
        if other_resolved == own_resolved {
            continue;
        }
        // What: The sibling's parts of the rule, as paths relative to its own folder.
        // Why: Two sets of names can be subtracted, which is how a file present in one crate only is found.
        let other_files: BTreeSet<PathBuf> = files_under(&other.join(IDENTITY_FOLDER));
        // What: `.difference(&other_files)` gives the names in this crate's set that the sibling's set does not hold.
        // Why: A part added here and nowhere else is exactly this line's finding.
        for file in own_files.difference(&other_files) {
            // What: `format!` builds the line with the file's name and two folder paths, and `.display()` writes a path as text.
            // Why: The reader has to know which file is missing and which folder must receive it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // failures.push(`${file} is in ${here} and not in ${there}`)
            // ```
            failures.push(format!(
                "{} is in {} and not in {}: copy it there, byte for byte",
                file.display(),
                own_crate.join(IDENTITY_FOLDER).display(),
                other.join(IDENTITY_FOLDER).display()
            ));
        }
        // What: This line takes the sibling's names that this crate does not hold.
        // Why: A part removed here, or added only there, is this line's finding.
        for file in other_files.difference(&own_files) {
            failures.push(format!(
                "{} is in {} and not in {}: copy it here, byte for byte",
                file.display(),
                other.join(IDENTITY_FOLDER).display(),
                own_crate.join(IDENTITY_FOLDER).display()
            ));
        }
        // What: `.intersection(&other_files)` gives the names both sets hold.
        // Why: Only a file that exists in both crates can have its bytes compared.
        for file in own_files.intersection(&other_files) {
            // What: `Path::new(IDENTITY_FOLDER).join(file)` spells the relative name as one path.
            // Why: `compare_copies` reads that same relative file in both crates.
            compare_copies(
                &Path::new(IDENTITY_FOLDER).join(file),
                &own_crate,
                &other,
                &mut failures,
            );
        }
        // What: The files outside the folder are compared by their listed names.
        // Why: No walk of a folder reaches `src/shadow_identity.rs`, its unit tests or this file.
        for &file in LISTED_FILES {
            compare_copies(Path::new(file), &own_crate, &other, &mut failures);
        }
    }
    // What: `assert!` ends the program with the message when its condition is false,
    // and `failures.join("\n")` puts one row per line.
    // Why: A green run says the three crates carry one copy, and a red one lists every difference at once.
    assert!(
        failures.is_empty(),
        "the shadow crates' copies of the identity rule differ:\n{}",
        failures.join("\n")
    );
}
