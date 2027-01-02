//! What:
//!  Refuses a direct lookup of this process's environment,
//!  working folder or output streams,
//!  and a call to a shared reader that lacks a `_for` or `_to` sibling,
//!  inside the guarded provider folders.
//! Why:
//!  A server answers many commands in one process,
//!  and each command's environment,
//!  folder and streams come from who asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a scanner over the guarded source folders.
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that read the guarded source folders.
use std::fs;

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// A piece of code that reads this process instead of who asked,
/// or writes this process's streams.
/// What:
///     `FORBIDDEN` lists the source pieces that must not stand in a guarded file.
///     Its sibling is `lookup_found_in`,
/// which searches one source text.
/// Why:
///     The guarded folders take every fact from `WhoAsked`,
/// so a new process lookup or process-reading shared call fails this control.
const FORBIDDEN: [&str; 24] = [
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
    "SshSettings::load(",
    "socket_folder(",
    "socket_path(",
    "select_hosts(",
    "worktrees_for_listing(",
    "show_rows(",
    "logging_differs_from_plain(",
    "host_root_folder(",
    "note_file_path(",
    "warning_line(",
    "run_program(",
    "run_program_with_stdin_file(",
    "run_streaming(",
    "start_streaming_program(",
];

/// The source folders this guard checks.
/// What:
///     `GUARDED_FOLDERS` lists the provider folders that read who asked.
///     Its sibling is `FORBIDDEN`,
/// which lists the pieces they must not use.
/// Why:
///     Each folder moves onto `WhoAsked` one at a time and must keep it.
const GUARDED_FOLDERS: [&str; 4] = [
    "src/podman",
    "src/windows_sandbox",
    "src/answering_host_commands",
    "src/bringing_back_what_a_command_left",
];

/// Find the first process lookup in one source file's code lines.
/// What:
///     `lookup_found_in` strips each line's comment and answers the first forbidden piece it finds.
///     Its sibling is `FORBIDDEN`,
/// the list it searches for.
/// Why:
///     A comment may name the old lookup while the code reads who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookupFoundIn(source: string): string | undefined { ... }
/// ```
fn lookup_found_in(source: &str) -> Option<&'static str> {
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
        for token in FORBIDDEN {
            if code.contains(token) {
                return Some(token);
            }
        }
    }
    return Option::None;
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
        lookup_found_in("let home = std::env::var(\"HOME\");"),
        Some("std::env")
    );
    assert_eq!(
        lookup_found_in("// let home = std::env::var(\"HOME\");\nlet who = asked;"),
        None
    );
    assert_eq!(
        lookup_found_in("let rows = show_rows(machines, prefix, true, worktrees);"),
        Some("show_rows(")
    );
    assert_eq!(
        lookup_found_in("let rows = show_rows_for(who, machines, prefix, true, worktrees);"),
        None
    );
}

/// No file of a guarded folder reads this process or calls a process-reading shared reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no process lookup stands in a guarded folder', () => { ... });
/// ```
#[test]
fn no_guarded_file_reads_this_process() {
    // What: every file of every guarded folder.
    // Why:  a new process lookup or old shared call in any of them fails this control.
    for guarded_folder in GUARDED_FOLDERS {
        // What: this guarded source folder inside this crate.
        // Why:  every file in it is checked for a process lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = join(__dirname, '../src/podman');
        // ```
        let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(guarded_folder);
        // What: every entry in this guarded source folder.
        // Why:  each Rust file there is one command's code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of readdirSync(folder)) { ... }
        // ```
        let entries =
            fs::read_dir(folder.as_path()).expect("a guarded source folder must be readable");
        for source_entry in entries {
            // What: this directory entry.
            // Why:  its file name decides whether it is Rust source.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entry = entries.next().value;
            // ```
            let entry = source_entry.expect("a guarded source folder must be readable");
            // What: the entry's path.
            // Why:  only a `.rs` file holds guarded code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = join(folder, entry.name);
            // ```
            let path: PathBuf = entry.path();
            if path.extension().and_then(std::ffi::OsStr::to_str) != Some("rs") {
                continue;
            }
            // What: this guarded file's source text.
            // Why:  the scanner reads its code lines.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const source = readFileSync(path, 'utf8');
            // ```
            let source: String =
                fs::read_to_string(path.as_path()).expect("a guarded source file must be readable");
            // What: the forbidden lookup this file holds, if any.
            // Why:  a hit names the file and the piece to read from who asked.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = lookupFoundIn(source);
            // ```
            let found: Option<&'static str> = lookup_found_in(source.as_str());
            assert_eq!(
                found,
                None,
                "{} must read who asked instead of {found:?}",
                path.display()
            );
        }
    }
}
