//! What:
//!  Refuses a direct lookup of this process's environment,
//!  working folder or output streams inside the folders that read who asked,
//!  and any ask for this process's value inside the command folders.
//! Why:
//!  A server answers many commands in one process,
//!  and each command's environment,
//!  folder and streams come from who asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a scanner over the source folders that read who asked.
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that read the source folders.
use std::fs;

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// The source folders whose files must read who asked.
/// What:
///     `FOLDERS` names each folder under `src/` that this control scans,
///     holding the provider folders and the command dispatcher's folders.
///     Its sibling is `FORBIDDEN`,
/// the pieces it refuses there.
/// Why:
///     Every folder moved onto `WhoAsked` is listed here,
/// so a new process lookup in one of them fails this control.
const FOLDERS: [&str; 8] = [
    "src/podman",
    "src/aws",
    "src/libvirt",
    "src/utm",
    "src/hyper_v",
    "src/gcloud",
    "src/answering_commands",
    "src/checking_and_wording_a_destroy",
];

/// A piece of code that reads this process instead of who asked,
/// or writes this process's streams.
/// What:
///     `FORBIDDEN` lists the source pieces that must not stand in a moved folder.
///     Its sibling is `lookup_found_in`,
/// which searches one source text.
/// Why:
///     These folders take every fact from `WhoAsked`,
/// so a new process lookup fails this control.
const FORBIDDEN: [&str; 10] = [
    "std::env",
    "env::var",
    "env::current_dir",
    "current_dir(",
    "std::io::stdout",
    "std::io::stderr",
    "std::io::stdin",
    "print!(",
    "println!(",
    "eprintln!(",
];

/// The two command folders that never build this process's value.
/// What:
///     `ANSWERING_FOLDERS` names the dispatcher's folder and the shared destroy folder.
///     Their sibling is `FOLDERS`,
/// which also holds the provider folders.
/// Why:
///     Only `main` builds this process's value,
/// so no file of these two folders may name `of_this_process`.
const ANSWERING_FOLDERS: [&str; 2] = [
    "src/answering_commands",
    "src/checking_and_wording_a_destroy",
];

/// Find the first forbidden piece in one source file's code lines.
/// What:
///     `lookup_found_in` strips each line's comment and answers the first piece of `forbidden` it finds.
///     Its sibling is `FORBIDDEN`,
/// the list most folders are searched for.
/// Why:
///     A comment may name the old lookup while the code reads who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookupFoundIn(source: string, forbidden: string[]): string | undefined { ... }
/// ```
fn lookup_found_in(
    source: &str,
    forbidden: &[&'static str],
) -> Option<&'static str> {
    // What: every line of this source file, one at a time.
    // Why:  each line's code is checked after its comment is removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of source.split('\n')) { ... }
    // ```
    for line in source.lines() {
        // What: the code part of this line before any line comment.
        // Why:  a doc comment naming the old lookup is no lookup of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = line.split('//')[0];
        // ```
        let code: &str = match line.find("//") {
            // The line comment starts here, so only the part before it is code.
            Some(at) => &line[..at],
            // No line comment on this line, so the whole line is code.
            None => line,
        };
        for token in forbidden {
            if code.contains(token) {
                return Some(token);
            }
        }
    }
    return Option::None;
}

/// List every Rust file of one source folder under `src/`.
/// What:
///     `rust_files_in` answers one path per `.rs` entry of that folder.
///     Its sibling is the control that scans each file's text.
/// Why:
///     Both controls walk the same folders and differ only in the pieces they refuse.
fn rust_files_in(folder_name: &str) -> Vec<PathBuf> {
    // What: one source folder inside this crate.
    // Why:  every file of it is checked for a process lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(__dirname, '../src', folderName);
    // ```
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder_name);
    // What: the Rust files found in this folder.
    // Why:  each one is read and scanned by the caller.
    let mut files: Vec<PathBuf> = Vec::new();
    // What: every entry in this source folder.
    // Why:  each Rust file there is one command's code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync(folder)) { ... }
    // ```
    let entries = fs::read_dir(folder.as_path()).expect("the source folder must be readable");
    for source_entry in entries {
        // What: this directory entry.
        // Why:  its file name decides whether it is Rust source.
        let entry = source_entry.expect("the source folder must be readable");
        // What: the entry's path.
        // Why:  only a `.rs` file holds command code.
        let path: PathBuf = entry.path();
        if path.extension().and_then(std::ffi::OsStr::to_str) != Some("rs") {
            continue;
        }
        files.push(path);
    }
    return files;
}

/// The control sees a lookup in code and passes one named only in a comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the scanner finds a planted lookup', () => { ... });
/// ```
#[test]
fn the_scanner_finds_code_and_ignores_comments() {
    assert_eq!(
        lookup_found_in("let home = std::env::var(\"HOME\");", &FORBIDDEN),
        Some("std::env")
    );
    assert_eq!(
        lookup_found_in(
            "// let home = std::env::var(\"HOME\");\nlet who = asked;",
            &FORBIDDEN
        ),
        None
    );
}

/// No file of a moved folder reads this process or writes its streams directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no process lookup stands in a moved folder', () => { ... });
/// ```
#[test]
fn no_moved_provider_file_reads_this_process() {
    for folder_name in FOLDERS {
        for path in rust_files_in(folder_name) {
            // What: this moved file's source text.
            // Why:  the scanner reads its code lines.
            let source: String =
                fs::read_to_string(path.as_path()).expect("a source file must be readable");
            // What: the forbidden lookup this file holds, if any.
            // Why:  a hit names the file and the piece to replace with who asked.
            let found: Option<&'static str> = lookup_found_in(source.as_str(), &FORBIDDEN);
            assert_eq!(
                found,
                None,
                "{} must read who asked instead of {found:?}",
                path.display()
            );
        }
    }
}

/// No file of the command folders builds this process's value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no answering folder names of_this_process', () => { ... });
/// ```
#[test]
fn no_answering_file_names_of_this_process() {
    // What: the one piece these two folders may never name.
    // Why:  only `main` builds this process's value.
    let forbidden: [&str; 1] = ["::of_this_process"];
    for folder_name in ANSWERING_FOLDERS {
        for path in rust_files_in(folder_name) {
            // What: this command file's source text.
            // Why:  the scanner reads its code lines.
            let source: String =
                fs::read_to_string(path.as_path()).expect("a source file must be readable");
            // What: the process-value call this file holds, if any.
            // Why:  a hit names the file that must take the dispatcher's who asked.
            let found: Option<&'static str> = lookup_found_in(source.as_str(), &forbidden);
            assert_eq!(
                found,
                None,
                "{} must take who asked from the dispatcher instead of {found:?}",
                path.display()
            );
        }
    }
}
