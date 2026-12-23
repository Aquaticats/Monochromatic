#![cfg(unix)]

//! What:
//! Checks that a fixture search path keeps the machine's tools and finds no installed `async-prompt`.
//! Why:
//! The missing-program tests must behave the same whether or not the machine has `async-prompt` installed.

/// Import the bash hook fixture.
/// What:
/// `bash_hook_fixtures::BashHookScratch` makes disposable folders,
/// files and the hook fixture environment.
/// Why:
/// This test needs a real fixture whose `PATH` is built the way every hook fixture builds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BashHookScratch } from './bash_hook_fixtures/mod.ts';
/// ```
mod bash_hook_fixtures;

/// Import the borrowed operating system text type.
/// What:
/// `OsStr` is a borrowed view of an operating system string;
/// its sibling `OsString` owns the same text.
/// Why:
/// The search function receives the joined `PATH` as borrowed `OsStr` text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::ffi::OsStr;

/// Import the owned operating system text type.
/// What:
/// `OsString` owns text whose bytes may be any the operating system allows;
/// its sibling `OsStr` borrows such text.
/// Why:
/// The fake machine `PATH` value is owned `OsString` text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: strings are owned in TS.
/// ```
use std::ffi::OsString;

/// Import the file system functions.
/// What:
/// `fs` writes stand-in programs,
/// creates folders,
/// sets permissions and checks file metadata.
/// Why:
/// The test seeds a fake machine folder with an `async-prompt` copy and another tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, statSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix permission bits trait.
/// What:
/// `PermissionsExt` adds numeric modes and `mode()` to file permissions;
/// its siblings `FileTypeExt` and `MetadataExt` describe other Unix metadata.
/// Why:
/// The seeded stand-ins need execute bits,
/// and scanning the search path checks those bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's statSync(...).mode carries the same bits.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path and `PathBuf` owns its text (sibling:
/// `Path`,
/// borrowed);
/// `PathBuf` is used when a path must outlive a step.
/// Why:
/// The test compares found program paths and joins fake machine folders onto the scratch root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the child process type.
/// What:
/// `Command` describes a program and starts it without a shell in between.
/// Why:
/// The test asks the fixture's own bash to look up a program on its `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the fixture scratch type.
/// What:
/// `BashHookScratch` owns a disposable fixture root,
/// its environment and its `bin` link.
/// Why:
/// The test uses the fixture's real `PATH` and its `remove_async_prompt()` method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BashHookScratch } from './bash_hook_fixtures/mod.ts';
/// ```
use crate::bash_hook_fixtures::BashHookScratch;

/// Import the shared search path builder through the bash hook fixture module.
/// What:
/// `with_only_the_fixtures_async_prompt` prepends the fixture `bin` and shadows machine folders holding an executable `async-prompt`.
/// Why:
/// The seeded test calls it directly to see that a sibling tool stays reachable while the program is hidden,
/// and the bash hook fixture already compiles this helper module for its own `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withOnlyTheFixturesAsyncPrompt } from './bash_hook_fixtures/a_search_path_without_an_installed_async_prompt/mod.ts';
/// ```
use crate::bash_hook_fixtures::a_search_path_without_an_installed_async_prompt::with_only_the_fixtures_async_prompt;

/// What:
/// The program name the fixture search path must hide.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned).
/// Why:
/// The same name is used in the fixture and in the seeded machine folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASYNC_PROMPT_PROGRAM_NAME = 'async-prompt';
/// ```
const ASYNC_PROMPT_PROGRAM_NAME: &str = "async-prompt";

/// What:
/// The mode that makes a seeded stand-in program executable.
/// `u32` is the whole number type Unix modes use (siblings:
/// `u64`,
/// `i32`).
/// Why:
/// The program lookup only accepts a file with execute bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_MODE = 0o755;
/// ```
const EXECUTABLE_MODE: u32 = 0o755;

/// What:
/// The mask of the execute bits in a Unix file mode.
/// `u32` is used for the same reason as `EXECUTABLE_MODE`.
/// Why:
/// The test's own path scan must use the same executable test as the program lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTE_BITS = 0o111;
/// ```
const EXECUTE_BITS: u32 = 0o111;

/// What:
/// The machine tools the fixture `PATH` must still find.
/// `&[&str]` is a borrowed list of borrowed names (siblings:
/// `Vec<&str>`,
/// owned;
/// `[&str; N]`,
/// fixed length).
/// Why:
/// Removing the installed `async-prompt` must not remove the shells,
/// Git or `sh` the tests need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_TOOLS = ['bash', 'git', 'sh'];
/// ```
const MACHINE_TOOLS: &[&str] = &["bash", "git", "sh"];

/// What:
/// Asks the fixture's bash to look up `program_name` through its own `PATH`.
/// `&BashHookScratch` borrows the fixture and `&str` borrows the program name;
/// `Option<PathBuf>` is the found path or `None` when bash finds none.
/// Why:
/// The hook finds `async-prompt` with a shell lookup,
/// so the test checks the same lookup a shell performs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellFindsProgram(scratch: BashHookScratch, programName: string): string | undefined
/// ```
fn shell_finds_program(
    scratch: &BashHookScratch,
    program_name: &str,
) -> Option<PathBuf> {
    // What: `Command::new("bash")` describes starting bash through the fixture `PATH`.
    // Why: bash's `type -P` searches the fixture's `PATH` the way the hook's `type -P` does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand('bash');
    // ```
    let mut command: Command = Command::new("bash");
    // What: `.args([...])` passes the no-startup options, the lookup script, the shell's name and the program name;
    // `.env_clear().envs(scratch.environment())` gives the child only the fixture's environment;
    // `.output().expect(...)` waits for it and takes its status and streams.
    // Why: no startup file may change the search, and the lookup must use the fixture's own `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync('bash', ['--norc', '--noprofile', '-c', 'type -P -- "$1"', 'bash', programName], {
    //   env: fixtureEnvironment,
    // });
    // ```
    let output = command
        .args([
            "--norc",
            "--noprofile",
            "-c",
            r#"type -P -- "$1""#,
            "bash",
            program_name,
        ])
        .env_clear()
        .envs(scratch.environment())
        .output()
        .expect("start bash to look up a program on the fixture PATH");
    // What: `if !output.status.success()` returns `None` because bash found no program.
    // Why: a missing program is the answer the missing-program test expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!output.status.success()) return undefined;
    // ```
    if !output.status.success() {
        return None;
    }
    // What: `String::from_utf8_lossy(&output.stdout).trim()` borrows the printed path as trimmed text,
    // and `PathBuf::from(...)` owns it.
    // Why: bash prints the found path followed by a line ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return PathBuf.from(output.stdout.toString().trim());
    // ```
    let text: String = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    // What: `PathBuf::from(text)` wraps the owned path text (sibling: `Path`, borrowed).
    // Why: the caller compares it with the fixture's bin link path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    let found: PathBuf = PathBuf::from(text);
    // What: `Some(found)` wraps the found path in the present variant of `Option` (sibling: `None`, absent).
    // Why: the caller distinguishes a found program from a missing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found;
    // ```
    return Some(found);
}

/// What:
/// Scans a `PATH` value in order for an executable regular file named `program_name`.
/// `&OsStr` borrows the path value and `&str` borrows the program name;
/// `Option<PathBuf>` is the first matching path or `None`.
/// Why:
/// The seeded test checks the helper's returned path without using the helper's own search code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programOnSearchPath(searchPath: string, programName: string): string | undefined
/// ```
fn program_on_search_path(
    search_path: &OsStr,
    program_name: &str,
) -> Option<PathBuf> {
    // What: `for folder in std::env::split_paths(search_path)` visits each folder in the value's order.
    // Why: the first executable named program wins, so order matters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of searchPath.split(':')) { ... }
    // ```
    for folder in std::env::split_paths(search_path) {
        // What: `folder.join(program_name)` builds this folder's candidate path.
        // Why: the path scan checks each folder for the program name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(folder, programName);
        // ```
        let candidate: PathBuf = folder.join(program_name);
        // What: `fs::metadata(&candidate)` follows symbolic links and asks for the target's metadata;
        // `let Ok(metadata) = ... else { continue; }` skips a missing candidate.
        // Why: a missing candidate is not a program the lookup would run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let metadata;
        // try { metadata = statSync(candidate); } catch { continue; }
        // ```
        let Ok(metadata) = fs::metadata(&candidate) else {
            continue;
        };
        // What: `metadata.is_file() && (metadata.permissions().mode() & EXECUTE_BITS) != 0` checks for a regular file with any execute bit.
        // Why: that is the same rule a shell's `PATH` lookup uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (metadata.isFile() && (metadata.mode & 0o111) !== 0) return candidate;
        // ```
        if metadata.is_file() && (metadata.permissions().mode() & EXECUTE_BITS) != 0 {
            // What: `Some(candidate)` wraps the found path in the present variant of `Option`.
            // Why: the scan returns the first match.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return candidate;
            // ```
            return Some(candidate);
        }
    }
    // What: `return None;` hands back the absent variant of `Option`.
    // Why: no folder held an executable with that name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// Writes one executable stand-in script into `folder` and returns its owned path.
/// `Path` is borrowed and `&str` borrows the body text;
/// `PathBuf` owns the path it returns.
/// Why:
/// The seeded machine folder needs an installed `async-prompt` copy and another tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeSwitchedOnStandIn(folder: string, name: string, body: string): string
/// ```
fn write_executable_stand_in(
    folder: &Path,
    name: &str,
    body: &str,
) -> PathBuf {
    // What: `folder.join(name)` builds the stand-in's owned path inside the given folder.
    // Why: the seeded machine folder must hold the program under its search name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(folder, name);
    // ```
    let path: PathBuf = folder.join(name);
    // What: `format!("#!/bin/sh\n{body}\n")` builds the whole script text with its shell header.
    // Why: the operating system starts a script through `/bin/sh`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `#!/bin/sh\n${body}\n`;
    // ```
    let script: String = format!("#!/bin/sh\n{body}\n");
    // What: `fs::write(&path, script)` writes the borrowed path's file content.
    // Why: the seeded folder needs a real file for metadata to find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path, script);
    // ```
    fs::write(&path, script).expect("write seeded stand-in program");
    // What: `fs::set_permissions(&path, fs::Permissions::from_mode(EXECUTABLE_MODE))` sets the execute bits on that file.
    // Why: the program lookup skips a file with no execute bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(path, EXECUTABLE_MODE);
    // ```
    fs::set_permissions(&path, fs::Permissions::from_mode(EXECUTABLE_MODE))
        .expect("make seeded stand-in executable");
    // What: `return path;` hands the owned path back to the caller.
    // Why: the caller may want to compare a found path with this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path;
    // ```
    return path;
}

/// What:
/// Three real programs survive on the fixture `PATH` after its link is removed.
/// Why:
/// The fixture `PATH` must still supply the machine's shells,
/// `git` and `sh`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('fixture PATH keeps the machine tools', () => { ... });
/// ```
#[test]
fn the_fixture_path_still_finds_the_machine_tools_after_removing_async_prompt() {
    // What: `BashHookScratch::new(...)` makes this test's disposable fixture and links the built program into its bin.
    // Why: the test changes this fixture's link and inspects the same environment the hook tests use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = BashHookScratch.new('missing-program-machine-tools');
    // ```
    let scratch: BashHookScratch = BashHookScratch::new("missing-program-machine-tools");
    // What: `scratch.remove_async_prompt()` deletes the fixture's own link from its bin folder.
    // Why: the missing-program state is exactly this fixture's link removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scratch.removeAsyncPrompt();
    // ```
    scratch.remove_async_prompt();
    // What: `for tool in MACHINE_TOOLS` visits each required machine tool name.
    // Why: every one must still be found through the fixture environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const tool of MACHINE_TOOLS) { ... }
    // ```
    for tool in MACHINE_TOOLS {
        // What: `shell_finds_program(&scratch, tool)` borrows the fixture and asks its bash for the tool.
        // Why: a shell lookup is what a hook or test command performs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = shellFindsProgram(scratch, tool);
        // ```
        let found: Option<PathBuf> = shell_finds_program(&scratch, tool);
        // What: `assert!(found.is_some(), ...)` fails when the tool is missing and prints its name.
        // Why: dropping the machine folder would lose the shells or Git the tests need.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(found).toBeDefined();
        // ```
        assert!(
            found.is_some(),
            "the fixture PATH must still find {tool}, got {found:?}"
        );
    }
}

/// What:
/// A fixture `PATH` finds its own `async-prompt` link and none after `remove_async_prompt()`.
/// Why:
/// The machine's ordinary `PATH` may hold an installed copy,
/// and a missing-program test must not find it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('fixture PATH finds no installed async-prompt after removing its link', () => { ... });
/// ```
#[test]
fn a_fixture_path_finds_no_async_prompt_after_removing_its_link() {
    // What: `BashHookScratch::new(...)` builds a fixture from this machine's ordinary `PATH`.
    // Why: this run is the case where the machine's `PATH` holds the installed copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = BashHookScratch.new('missing-program-search-path');
    // ```
    let scratch: BashHookScratch = BashHookScratch::new("missing-program-search-path");
    // What: `scratch.root().join("bin").join(ASYNC_PROMPT_PROGRAM_NAME)` is the path of the fixture's own link.
    // Why: before removal the fixture must still find its own linked built program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = join(scratch.root(), 'bin', ASYNC_PROMPT_PROGRAM_NAME);
    // ```
    let expected: PathBuf = scratch
        .root()
        .join("bin")
        .join(ASYNC_PROMPT_PROGRAM_NAME);
    // What: `shell_finds_program(&scratch, ...)` asks the fixture's bash where `async-prompt` is.
    // Why: the link must be the program the fixture finds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = shellFindsProgram(scratch, ASYNC_PROMPT_PROGRAM_NAME);
    // ```
    let before: Option<PathBuf> = shell_finds_program(&scratch, ASYNC_PROMPT_PROGRAM_NAME);
    // What: `assert_eq!(before, Some(expected), ...)` compares the found path with the link path.
    // Why: the fixture's own link must win over any installed copy while it exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(before).toBe(expected);
    // ```
    assert_eq!(
        before,
        Some(expected),
        "the fixture PATH must find its own async-prompt link"
    );
    // What: `scratch.remove_async_prompt()` removes the fixture's link from its own bin folder.
    // Why: this is the missing-program state the hook tests create.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scratch.removeAsyncPrompt();
    // ```
    scratch.remove_async_prompt();
    // What: `shell_finds_program(&scratch, ...)` looks for `async-prompt` again through the fixture's bash.
    // Why: the answer must now be absent even when the machine has an installed copy on its ordinary `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = shellFindsProgram(scratch, ASYNC_PROMPT_PROGRAM_NAME);
    // ```
    let after: Option<PathBuf> = shell_finds_program(&scratch, ASYNC_PROMPT_PROGRAM_NAME);
    // What: `assert!(after.is_none(), ...)` fails when any folder on the fixture `PATH` still supplies a program.
    // Why: a missing-program hook test that finds an installed copy would test the wrong branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(after).toBeUndefined();
    // ```
    assert!(
        after.is_none(),
        "the fixture PATH must find no async-prompt after its link is removed, got {after:?}"
    );
}

/// What:
/// The builder hides a seeded installed `async-prompt` while keeping its sibling tool reachable.
/// Why:
/// The check is deterministic on any machine because the installed-looking copy lives in a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('builder shadows installed async-prompt and keeps sibling tool', () => { ... });
/// ```
#[test]
fn the_builder_hides_an_installed_async_prompt_and_keeps_its_sibling_tool() {
    // What: `BashHookScratch::new(...)` supplies a disposable root folder under the package's build folder.
    // Why: the seeded machine folder must be removed when the test ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = BashHookScratch.new('seeded-installed-async-prompt');
    // ```
    let scratch: BashHookScratch = BashHookScratch::new("seeded-installed-async-prompt");
    // `scratch.root().join("machine-bin")` names the fake machine folder inside the fixture.
    let machine_bin: PathBuf = scratch.root().join("machine-bin");
    // What: `fs::create_dir_all(&machine_bin)` makes the fake machine folder and any missing parents.
    // Why: the seeded stand-ins live in a folder of their own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(machineBin, { recursive: true });
    // ```
    fs::create_dir_all(&machine_bin).expect("make seeded machine folder");
    // What: `write_executable_stand_in(&machine_bin, ...)` writes and marks an installed-looking `async-prompt`.
    // Why: this copy stands in for an installation elsewhere on the machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeExecutableStandIn(machineBin, ASYNC_PROMPT_PROGRAM_NAME, 'exit 0');
    // ```
    let installed: PathBuf = write_executable_stand_in(
        &machine_bin,
        ASYNC_PROMPT_PROGRAM_NAME,
        "exit 0",
    );
    // `write_executable_stand_in` writes the sibling tool into the same folder.
    let sibling: PathBuf = write_executable_stand_in(&machine_bin, "sibling-tool", "exit 0");
    // What: `format!("{}:/usr/bin:/bin", machine_bin.display())` builds a fake machine `PATH` naming the seeded folder first.
    // Why: the sibling tools and shells must stay reachable through the system folders too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const machinePath = `${machineBin}:/usr/bin:/bin`;
    // ```
    let machine_path: OsString = OsString::from(format!(
        "{}:/usr/bin:/bin",
        machine_bin.display()
    ));
    // `scratch.root().join("fixture-bin")` names the fixture's own bin folder inside the scratch root.
    let fixture_bin: PathBuf = scratch.root().join("fixture-bin");
    // What: `fs::create_dir_all(&fixture_bin)` makes the fixture bin folder.
    // Why: the builder puts this folder first on the returned search path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(fixtureBin, { recursive: true });
    // ```
    fs::create_dir_all(&fixture_bin).expect("make fixture bin folder");
    // `scratch.root().join("shadow")` names the folder where the builder puts its shadow links.
    let shadow_root: PathBuf = scratch.root().join("shadow");
    // What: `with_only_the_fixtures_async_prompt(&fixture_bin, machine_path.as_os_str(), &shadow_root)` builds the sanitized search path.
    // Why: the seeded installed copy is in a folder this call must shadow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = withOnlyTheFixturesAsyncPrompt(fixtureBin, machinePath, shadowRoot);
    // ```
    let search_path: OsString = with_only_the_fixtures_async_prompt(
        &fixture_bin,
        machine_path.as_os_str(),
        &shadow_root,
    );
    // What: `program_on_search_path(&search_path, ASYNC_PROMPT_PROGRAM_NAME)` scans the built path for the program.
    // Why: no folder may supply the installed copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const foundAsyncPrompt = programOnSearchPath(searchPath, ASYNC_PROMPT_PROGRAM_NAME);
    // ```
    let found_async_prompt: Option<PathBuf> =
        program_on_search_path(&search_path, ASYNC_PROMPT_PROGRAM_NAME);
    // What: `assert!(found_async_prompt.is_none(), ...)` fails when the seeded copy is still reachable.
    // Why: the builder must hide the program wherever a machine folder holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(foundAsyncPrompt).toBeUndefined();
    // ```
    assert!(
        found_async_prompt.is_none(),
        "the built PATH must hide the seeded installed async-prompt {installed:?}, got {found_async_prompt:?}"
    );
    // What: `program_on_search_path(&search_path, "sibling-tool")` scans the built path for the other tool.
    // Why: shadowing the folder must keep its other programs reachable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const foundSibling = programOnSearchPath(searchPath, 'sibling-tool');
    // ```
    let found_sibling: Option<PathBuf> = program_on_search_path(&search_path, "sibling-tool");
    // What: `assert!(found_sibling.is_some(), ...)` fails when the sibling tool was lost.
    // Why: the machine folders must stay useful for the tests' tools.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(foundSibling).toBeDefined();
    // ```
    assert!(
        found_sibling.is_some(),
        "the built PATH must keep the sibling tool {sibling:?}, got {found_sibling:?}"
    );
}
