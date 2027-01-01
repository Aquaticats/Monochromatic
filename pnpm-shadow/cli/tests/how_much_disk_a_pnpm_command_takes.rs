//! What:
//! What one plain `pnpm` command started through the shadow takes beside the command itself:
//! which files are opened,
//! read and changed,
//! and which programs are started.
//! Why:
//! The shadow stands in front of every `pnpm` command,
//! so each of them pays for what it does before the real `pnpm` runs.
//! A fast drive hides disk work,
//! so it is counted and never timed:
//! the real `pnpm` is found on the search path,
//! looked at while choosing it and again on the open file as it starts,
//! and started once;
//! the workspace marker is read once;
//! the folder that holds the starts' names,
//! one start's folder and the link that names the started program are made;
//! and the shadow opens no file of its own.
//! `list` resolves or changes no dependency,
//! so no manifest is read.
//!
//! The counting is the repository's own,
//! in `package/test-harness/core`,
//! run here as a program because a Rust test cannot import it.
//! It needs Linux and `strace`.

// What:     `#![cfg(...)]` with a leading `!` keeps this whole file out of every other system's tests.
// Why:      `strace` is Linux's.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

/// What:
/// `use std::ffi::OsString;` imports the owned operating-system text type (siblings:
/// `String`,
/// which must be valid UTF-8,
/// and `&str`,
/// the borrowed text kind).
/// Why:
/// A search path is a list of folders as the system holds it,
/// and this test builds one to hand to the shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PATH is a plain string in Node.
/// ```
use std::ffi::OsString;
/// What:
/// `use std::fs;` imports the standard library's file-system module.
/// Why:
/// The fixture makes folders,
/// a symbolic link and the files of a workspace,
/// and reads the temp folder's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, realpathSync, symlinkSync, writeFileSync, copyFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::io;` imports the input/output module,
/// whose `Result` this test returns and whose `Error` name its error conversion uses.
/// Why:
/// Creating the fixture can fail,
/// and a failing test reports that failure as its error value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node throws errors instead of returning a Result.
/// ```
use std::io;
/// What:
/// `use std::os::unix::fs::DirBuilderExt;` imports the trait that adds `mode` to the folder builder.
/// Why:
/// The runtime folder must belong to this account alone,
/// so the shadow may use it for the name of each start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// mkdirSync(runtime, { mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// What:
/// `use std::os::unix::fs::symlink;` imports the one call that makes a symbolic link.
/// Why:
/// The `pnpm` link on the search path is how a person starts the shadow under pnpm's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;
/// What:
/// `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
/// Why:
/// The helper that builds a start takes paths it only reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings in Node.
/// ```
use std::path::Path;
/// What:
/// `use std::path::PathBuf;` imports the owned path type (its borrowed sibling is `Path`).
/// Why:
/// The shadow's own program path is kept to tell the counter not to count it beyond its folders,
/// and a built path outlives the temporary borrow that made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings in Node.
/// ```
use std::path::PathBuf;
/// What:
/// `use std::process::Command;` imports the builder that configures and starts a program.
/// Why:
/// The test starts the counter with a chosen environment and working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// `const COUNTER: &str = ...` is the path of the program that counts,
/// built from the crate folder by `concat!` and `env!`.
/// Why:
/// A Rust test cannot import the TypeScript counter,
/// so it starts it from its source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTER = `${thisCrate}/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts`;
/// ```
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// Opens of the real `pnpm` the job needs:
/// one while choosing it on the search path,
/// to see that it is no shadow,
/// and one on the file that is about to be started,
/// so that nothing put there in between is started.
const LOOKS_AT_THE_REAL_PNPM: u32 = 2;

/// Reads one look at a candidate that carries no shadow identity makes:
/// the ELF header,
/// the section table,
/// and the section names.
/// A candidate that carried an identity text would need one read more,
/// for the text itself.
const READS_OF_ONE_ELF_CHECK: u32 = 3;

/// Reads of the first four bytes the start check makes,
/// to see whether the program is compiled.
const READS_OF_THE_MAGIC: u32 = 1;

/// Looks for a launcher record beside the real `pnpm`,
/// where none is:
/// while choosing it,
/// to see that it does not lead back to this shadow,
/// and once at the moment of the start.
const LOOKS_FOR_A_LAUNCHER_RECORD: u32 = 2;

/// Changes each name made under a fresh runtime folder needs:
/// the folder that holds every start's name,
/// this start's own folder,
/// and the link inside it that names the started program are each made once.
/// A start that replaces this process with pnpm leaves them for the next start's sweep.
const MADE_ONCE: u32 = 1;

/// The pnpm command that resolves or changes nothing,
/// so the shadow only finds the workspace marker and hands the command to pnpm.
const PASSED_WORD: &str = "list";
/// The file in the working folder that the stand-in for `pnpm` looks for the passed word in.
const SEARCHED_FILE: &str = "haystack";

/// What:
/// The text of one `--allow`:
/// a JSON object,
/// built by `serde_json` so that a path is quoted as JSON quotes it.
/// Why:
/// The counter is told what the job needs beyond reading each file once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowance = JSON.stringify({ [place]: path, ...kinds });
/// ```
fn allowance(
    place: &str,
    path: &Path,
    kinds: &[(&str, serde_json::Value)],
) -> String {
    // What:     `Map::new()` is an empty JSON object; `insert` adds one entry, taking owned values.
    // Why:      The place and each kind become one entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object: Record<string, unknown> = { [place]: path };
    // ```
    let mut object = serde_json::Map::new();
    object.insert(
        place.to_string(),
        serde_json::Value::from(path.display().to_string()),
    );
    for (kind, most) in kinds {
        object.insert((*kind).to_string(), most.clone());
    }
    return serde_json::Value::Object(object).to_string();
}

/// What:
/// `fn through_the_shadow` builds the command that runs the shadow as a person runs it:
/// its own home,
/// its own runtime folder and the test's search path.
/// Why:
/// A variable of this process would change what the shadow reads or writes,
/// so the helper clears the environment and sets only those three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function throughTheShadow(program: string, root: string, searchPath: string): SpawnOptions {
///   return spawnSync(program, { env: { PATH: searchPath, HOME: join(root, 'home'), XDG_RUNTIME_DIR: join(root, 'run') }, cwd: join(root, 'work') });
/// }
/// ```
fn through_the_shadow(
    program: &Path,
    root: &Path,
    search_path: &OsString,
) -> Command {
    let mut command = Command::new(program);
    // What:     `env_clear` starts from no variable at all.
    // Why:      A setting of the machine would change what the shadow reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { env: { PATH, HOME, XDG_RUNTIME_DIR }, cwd };
    // ```
    command
        .env_clear()
        .env("PATH", search_path)
        .env("HOME", root.join("home"))
        .env("XDG_RUNTIME_DIR", root.join("run"))
        .current_dir(root.join("work"));
    return command;
}

#[test]
fn a_plain_start_is_looked_up_once_and_the_real_pnpm_started_once() -> io::Result<()> {
    // What:     `tempdir_in` makes an empty folder under the one given, removed when `scratch` goes out of use.
    // Why:      The test's own search path, homes, workspace and runtime folder live in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scratch = mkdtemp(join(process.env.CARGO_TARGET_TMPDIR, 'pnpm-command-'));
    // ```
    let scratch = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))?;
    // What:     `canonicalize` follows every link in a path.
    // Why:      The counter names files as the system does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = realpathSync(scratch.path);
    // ```
    let root = fs::canonicalize(scratch.path())?;
    let shim = root.join("shim");
    let real = root.join("real");
    let work = root.join("work");
    let runtime = root.join("run");
    for folder in [&shim, &real, &work, &root.join("home")] {
        fs::create_dir_all(folder)?;
    }
    // What:     `DirBuilder::new().mode(0o700)` makes a folder only its owner may enter.
    // Why:      The shadow keeps the start folders only in a runtime folder no other account can reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(runtime, { mode: 0o700 });
    // ```
    fs::DirBuilder::new().mode(0o700).create(&runtime)?;
    let shadow = shim.join("pnpm");
    symlink(env!("CARGO_BIN_EXE_pnpm-shadow"), &shadow)?;
    // A copy of the system's own `grep` stands in for `pnpm`, so every look at it stays in the counted folder.
    // `echo` cannot: on Ubuntu 26.04 it is one program with many names, which refuses a name it does not know.
    let real_pnpm = real.join("pnpm");
    fs::copy("/usr/bin/grep", &real_pnpm)?;
    // The marker makes the working folder the root of a pnpm workspace, as every command a person runs here is.
    let workspace = work.join("pnpm-workspace.yaml");
    fs::write(&workspace, "packages: []\n")?;
    // `grep`, started as `pnpm list haystack`, finds the word in this file and prints its line.
    fs::write(work.join(SEARCHED_FILE), format!("{PASSED_WORD}\n"))?;
    // What:     `var_os` reads a variable as the system holds it; `split_paths` and `join_paths` take a search path
    //           apart and put one together.
    // Why:      `node` and `strace` are found behind the test's own folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = [shim, real, ...(process.env.PATH ?? '').split(':')].join(':');
    // ```
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let mut folders = vec![shim.clone(), real.clone()];
    folders.extend(std::env::split_paths(&inherited));
    let search_path = std::env::join_paths(folders).map_err(io::Error::other)?;
    let own_file = PathBuf::from(env!("CARGO_BIN_EXE_pnpm-shadow"));
    let any = serde_json::Value::from("any");
    let number = |count: u32| return serde_json::Value::from(count);
    let allowances = [
        // The search and the start look at the folders and files on the way, and at the tree the workspace marker
        // is found in: which of those is a folder or a link is asked more than once.
        allowance("under", &root, &[("stats", any.clone())]),
        // The two looks at the real pnpm each read the ELF header, section table and section names in pieces, and the
        // start check reads the first four bytes: that is how one file is asked what it is without reading every byte
        // it holds.
        allowance(
            "path",
            &real_pnpm,
            &[
                ("opens", number(LOOKS_AT_THE_REAL_PNPM)),
                (
                    "reads",
                    number(LOOKS_AT_THE_REAL_PNPM * READS_OF_ONE_ELF_CHECK + READS_OF_THE_MAGIC),
                ),
            ],
        ),
        // The launcher record beside the real pnpm is asked for once while choosing it and once at the start, where
        // none is.
        allowance(
            "path",
            &real.join("pnpm.launch"),
            &[("failedOpens", number(LOOKS_FOR_A_LAUNCHER_RECORD))],
        ),
        // Each name the start makes under the runtime folder is made once.
        allowance("under", &runtime, &[("changes", number(MADE_ONCE))]),
        // The shadow learns its own path from the running process, so it opens none of its own file.
        allowance(
            "path",
            &own_file,
            &[("opens", number(0)), ("stats", any.clone())],
        ),
    ];
    let mut counter = through_the_shadow(Path::new("node"), &root, &search_path);
    // What:     `.args` adds a list of arguments, each kept as it is.
    // Why:      The counter takes the folders, the files the command cannot do without, what the job needs beyond one
    //           read of each, and then the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = [COUNTER, '--what', 'one command', '--folder', root, '--folder', ownFile, '--starts', 'pnpm'];
    // ```
    counter
        .arg(COUNTER)
        .args([
            "--what",
            "one plain pnpm command through the shadow",
            "--folder",
        ])
        .arg(&root)
        .arg("--folder")
        .arg(&own_file)
        .args(["--starts", "pnpm"]);
    for needed in [&real_pnpm, &workspace] {
        counter.arg("--must-open").arg(needed);
    }
    for stated in &allowances {
        counter.arg("--allow").arg(stated);
    }
    let output = counter
        .arg("--")
        .arg(&shadow)
        .args([PASSED_WORD, SEARCHED_FILE])
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{PASSED_WORD}\n")
    );
    return Ok(());
}
