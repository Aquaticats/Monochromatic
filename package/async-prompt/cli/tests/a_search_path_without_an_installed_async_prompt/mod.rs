#![allow(dead_code)]
//! What:
//! Builds the search path a fixture gives its child shells and commands:
//! the fixture's own `bin` folder first,
//! then the machine's folders with every folder that holds an executable `async-prompt` shadowed.
//! Why:
//! A test of the missing-program fallback needs a `PATH` with no `async-prompt` at all,
//! whatever copy the machine has installed,
//! while shells,
//! `git` and `sh` still come from the machine's own folders.

/// Import the borrowed operating system text type.
/// What:
/// `OsStr` is a borrowed view of an operating system string whose bytes need not be valid UTF-8;
/// its sibling `OsString` owns the same text.
/// Why:
/// `PATH` is handed to and from the operating system as `OsString` or `OsStr`,
/// so the helper takes the machine's value as borrowed `OsStr` without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::ffi::OsStr;

/// Import the owned operating system text type.
/// What:
/// `OsString` owns text whose bytes may be any the operating system allows;
/// its sibling `OsStr` borrows such text and `String` is always UTF-8.
/// Why:
/// The returned `PATH` value and each folder name read from a directory are owned `OsString`s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: strings are owned in TS.
/// ```
use std::ffi::OsString;

/// Import the file system functions.
/// What:
/// `fs` creates the shadow folder,
/// reads directory entries,
/// follows a candidate program's metadata and makes symbolic links.
/// Why:
/// The helper inspects each machine folder and builds a shadow folder beside the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readdirSync, statSync, symlinkSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix permission bits trait.
/// What:
/// `PermissionsExt` adds `mode()` with the numeric permission bits such as `0o755`;
/// its siblings `FileTypeExt` and `MetadataExt` describe other Unix metadata.
/// Why:
/// A program lookup accepts only a regular file with at least one execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's statSync(...).mode carries the same bits.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the symbolic link function.
/// What:
/// `symlink` creates a new symbolic link naming an existing path;
/// its siblings `hard_link` makes a second name for one file and `copy` copies bytes.
/// Why:
/// Each shadow folder links every other entry of a machine folder without copying its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the borrowed path type.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns the path's text.
/// Why:
/// The helper receives borrowed fixture and machine folders and does not keep them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the owned path type.
/// What:
/// `PathBuf` owns a file path and can grow;
/// its sibling `Path` only borrows one.
/// Why:
/// The joined `PATH` and shadow folder paths are built locally and kept until the function returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
/// The program name the helper keeps off the fixture's search path.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned);
/// `str` is UTF-8 text (sibling:
/// `OsStr`,
/// operating system text).
/// Why:
/// The hooks look for this name and the missing-program test must find none on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_NAME = 'async-prompt';
/// ```
const PROGRAM_NAME: &str = "async-prompt";

/// What:
/// The mask of the execute bits in a Unix file mode.
/// `u32` is the whole number type Unix modes use (siblings:
/// `u64`,
/// `i32`);
/// `0o111` is the owner,
/// group and other execute bits.
/// Why:
/// A candidate program without an execute bit is not one that `PATH` lookup would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTE_BITS = 0o111;
/// ```
const EXECUTE_BITS: u32 = 0o111;

/// What:
/// Builds a fixture's `PATH` with its own `bin` folder first and no installed `async-prompt` after it.
/// `Path` parameters borrow the fixture's folders;
/// `OsStr` borrows the machine's `PATH` value;
/// `OsString` owns the joined result.
/// Why:
/// Fixtures need the machine's shells,
/// `git` and `sh`,
/// but a missing-program test must not find an `async-prompt` installed elsewhere on the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withOnlyTheFixturesAsyncPrompt(fixtureBin: string, machinePath: string, shadowRoot: string): string
/// ```
pub fn with_only_the_fixtures_async_prompt(
    fixture_bin: &Path,
    machine_path: &OsStr,
    shadow_root: &Path,
) -> OsString {
    // What: `Vec::new()` starts an empty growable list of `PathBuf` folders (siblings: `&[PathBuf]`, borrowed; `[PathBuf; N]`, fixed length).
    // Why: the list collects the fixture bin and the usable machine folders in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders: string[] = [];
    // ```
    let mut folders: Vec<PathBuf> = Vec::new();
    // What: `.to_path_buf()` copies the borrowed fixture bin path into an owned `PathBuf` (sibling: `&Path`, borrowed).
    // Why: the join step consumes owned paths and the caller keeps its borrowed one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // folders.push(fixtureBin);
    // ```
    folders.push(fixture_bin.to_path_buf());
    // What: `folder_number` counts machine folders so each shadow folder gets a distinct name.
    // `usize` is the index type the platform uses (siblings: `u32`, `u64`, `i32`).
    // Why: two machine folders that hold `async-prompt` must not share one shadow folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let folderNumber = 0;
    // ```
    let mut folder_number: usize = 0;
    // What: `for folder in std::env::split_paths(machine_path)` visits each machine folder in order.
    // Why: the original order determines which program wins and must be kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of machinePath.split(':')) { ... }
    // ```
    for folder in std::env::split_paths(machine_path) {
        // `+= 1` moves to the next shadow folder number.
        folder_number += 1;
        // What: `folder_holds_program(&folder, PROGRAM_NAME)` borrows the folder and asks whether it has the executable (the `&` lends it read-only).
        // Why: only a folder that would supply an installed `async-prompt` needs a shadow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (folderHoldsProgram(folder, PROGRAM_NAME)) { ... }
        // ```
        if folder_holds_program(&folder, PROGRAM_NAME) {
            // What: `shadow_root.join(format!("shadow-{folder_number}"))` builds an owned path for this folder's shadow inside the fixture.
            // Why: the shadow lives under the fixture root and is removed with the fixture.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const shadowFolder = join(shadowRoot, `shadow-${folderNumber}`);
            // ```
            let shadow_folder: PathBuf =
                shadow_root.join(format!("shadow-{folder_number}"));
            // What: `fs::create_dir_all(&shadow_folder)` makes the shadow folder and its parents; `.expect(...)` fails the test if that is refused.
            // Why: symbolic links need a directory that already exists.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // mkdirSync(shadowFolder, { recursive: true });
            // ```
            fs::create_dir_all(&shadow_folder)
                .expect("make shadow folder for the machine search path");
            // What: `shadow_folder_without_program` fills the shadow with links to every other entry and skips `async-prompt`.
            // Why: the machine's other tools in that folder stay reachable while `async-prompt` does not.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // shadowFolderWithoutProgram(folder, shadowFolder, PROGRAM_NAME);
            // ```
            shadow_folder_without_program(&folder, &shadow_folder, PROGRAM_NAME);
            // What: `folders.push(shadow_folder)` adds the owned shadow path to the list (the value moves, not copied).
            // Why: the joined `PATH` must name the shadow in this folder's place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // folders.push(shadowFolder);
            // ```
            folders.push(shadow_folder);
        } else {
            // What: `folders.push(folder)` adds the unchanged machine folder to the list.
            // Why: a folder without an installed `async-prompt` is kept exactly as the machine gave it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // folders.push(folder);
            // ```
            folders.push(folder);
        }
    }
    // What: `std::env::join_paths(folders)` joins the owned folder list with the platform separator; `.expect(...)` fails the test if it cannot.
    // Why: the child shell and programs read one `PATH` string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = folders.join(':');
    // ```
    let joined: OsString = std::env::join_paths(folders).expect("join the fixture search path");
    // What: `return joined;` hands the owned `PATH` text back to the fixture.
    // Why: the fixture stores it in its child environment map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joined;
    // ```
    return joined;
}

/// What:
/// Says whether `folder` holds an executable regular file named `program_name`.
/// `&Path` and `&str` borrow their text;
/// `bool` is the answer.
/// Why:
/// `PATH` lookup finds only an executable file,
/// so the helper must skip folders with no such program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderHoldsProgram(folder: string, programName: string): boolean
/// ```
fn folder_holds_program(
    folder: &Path,
    program_name: &str,
) -> bool {
    // What: `folder.join(program_name)` builds this folder's candidate path.
    // Why: the candidate is the file the shell's search would run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidate = join(folder, programName);
    // ```
    let candidate: PathBuf = folder.join(program_name);
    // What: `fs::metadata(&candidate)` follows symbolic links and asks for the target's metadata;
    // `let Ok(metadata) = ... else { return false; }` returns false when no file is there.
    // Why: a missing or broken candidate cannot be the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata;
    // try { metadata = statSync(candidate); } catch { return false; }
    // ```
    let Ok(metadata) = fs::metadata(&candidate) else {
        return false;
    };
    // What: `metadata.is_file()` asks for a regular file and `metadata.permissions().mode() & EXECUTE_BITS != 0` asks for any execute bit.
    // Why: the program lookup skips directories and files without an execute bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return metadata.isFile() && (metadata.mode & 0o111) !== 0;
    // ```
    return metadata.is_file() && (metadata.permissions().mode() & EXECUTE_BITS) != 0;
}

/// What:
/// Fills `shadow_folder` with symbolic links to every entry of `source_folder` except `program_name`.
/// `Path` and `&str` borrow their values;
/// no value is returned because the caller reuses the folder it made.
/// Why:
/// A machine folder that holds `async-prompt` may also hold tools the tests need,
/// and linking the other entries keeps those tools reachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shadowFolderWithoutProgram(sourceFolder: string, shadowFolder: string, programName: string): void
/// ```
fn shadow_folder_without_program(
    source_folder: &Path,
    shadow_folder: &Path,
    program_name: &str,
) {
    // What: `fs::canonicalize(source_folder)` resolves the folder to an absolute path; `.expect(...)` fails when it cannot be resolved.
    // Why: symbolic link targets must be absolute or relative to the shadow folder, not to the process's current folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absoluteSource = realpathSync(sourceFolder);
    // ```
    let absolute_source: PathBuf =
        fs::canonicalize(source_folder).expect("resolve the machine folder holding async-prompt");
    // What: `fs::read_dir(&absolute_source)` lists the folder's entries; `.expect(...)` fails when it cannot be read.
    // Why: every other entry in this folder is linked into the shadow folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readdirSync(absoluteSource, { withFileTypes: true });
    // ```
    let entries =
        fs::read_dir(&absolute_source).expect("list the machine folder holding async-prompt");
    // What: `for entry_result in entries` visits each entry result in order.
    // Why: one symbolic link is made for each entry except the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entryResult of entries) { ... }
    // ```
    for entry_result in entries {
        // `let Ok(entry) = ... else { continue; }` skips an entry that could not be read.
        let Ok(entry) = entry_result else {
            continue;
        };
        // What: `entry.file_name()` returns the entry's name as an owned `OsString`.
        // Why: the same name is used for the link in the shadow folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // ```
        let name: OsString = entry.file_name();
        // What: `name.as_os_str() == OsStr::new(program_name)` borrows the name and compares it with the program's name.
        // Why: the one entry that must be left out is `async-prompt`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name === programName) continue;
        // ```
        if name.as_os_str() == OsStr::new(program_name) {
            continue;
        }
        // What: `absolute_source.join(&name)` builds the target path this entry names (the `&` borrows the name).
        // Why: a symbolic link records the destination it points to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = join(absoluteSource, name);
        // ```
        let target: PathBuf = absolute_source.join(&name);
        // What: `shadow_folder.join(&name)` builds the link path inside the shadow folder.
        // Why: the link appears under the same name in the shadow folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const link = join(shadowFolder, name);
        // ```
        let link: PathBuf = shadow_folder.join(&name);
        // What: `symlink(&target, &link)` creates a symbolic link from `link` to `target`; `.expect(...)` fails when it cannot.
        // Why: the shadow folder keeps this tool reachable under its machine name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // symlinkSync(target, link);
        // ```
        symlink(&target, &link).expect("link another entry from the shadowed machine folder");
    }
}
