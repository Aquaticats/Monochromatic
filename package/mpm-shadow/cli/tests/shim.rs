//! What:
//! End-to-end tests of the built `mpm-shadow` binary,
//! in six parts,
//! each in a file of its own beside this one.
//! This file holds how every part starts the binary and the disposable cargo home it starts it against:
//! the built binary is linked as `mpm`,
//! a
//!           fake "real" `mpm` script answers from `PATH`,
//! and the toolchain roots point into the fixture.
//! Why:
//! The unit tests prove the pieces;
//! only a real process shows that the arguments arrive untouched,
//! the exit
//!           status passes through,
//! and the stale copies are gone afterwards.
//! A part that started its own copy of this fixture would let the parts disagree about what the binary sees.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shim.test.ts
//! import { fixtureRoot, writeFakeMpm, startShadow } from './shim/fixture.ts';
//! await import('./shim/arguments_and_the_exit_code_pass_through.ts');
//! // ...one import per part...
//! ```

/// Imports the file-system module (writes the fake mpm,
/// makes links and fixtures).
use std::fs;

/// Imports the borrowed operating-system text type,
/// whose owning sibling is `OsString`
/// and whose text-only cousin is `&str`,
/// so a fixture can give the shadow a `PATH` whose bytes are not text.
use std::ffi::OsStr;
/// Imports the borrowed path type.
use std::path::Path;
use std::process::{
    Command,
    Output,
};

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// The holder of a program file a test starts while it is being written,
/// shared with the crate's other test binaries.
#[path = "held_programs/through_a_child_process.rs"]
mod held_programs;

/// The reader of the sentence a refusal's message prints about the tries it made,
/// shared with the crate's other test binaries.
#[path = "retry_lines/read_from_a_message.rs"]
mod retry_lines;

/// What:
/// `fn fixture_root() -> tempfile::TempDir` declares a helper returning a disposable directory that is
///           removed when the returned guard drops.
/// Why:
/// `env!("CARGO_TARGET_TMPDIR")` is a compile-time macro (the `!`) Cargo sets for integration tests:
/// a
///           directory in the build output,
/// so no test writes under the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = fs.mkdtempSync(path.join(TARGET_TMPDIR, 'mpm-shadow-'));
/// ```
fn fixture_root() -> tempfile::TempDir {
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
}

/// What:
/// `fn write_fake_mpm(directory: &Path, script: &str)` declares a helper writing an executable `mpm` script.
/// Why:
/// The shadow must find and run a program named `mpm` that is not itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFakeMpm(directory: string, script: string): void
/// ```
fn write_fake_mpm(
    directory: &Path,
    script: &str,
) {
    // What:     The shadow starts this script as the real mpm.
    // Why:      A write descriptor this process held on it would be inherited by a child of
    //           another test thread, and the start would be refused with `ETXTBSY`
    //           (issue 6527), so a child process writes it.
    through_a_child_process::write_program(&directory.join("mpm"), script.as_bytes());
}


/// What:
/// `fn start_shadow(root: &Path, arguments: &[&str]) -> Output` declares a helper that links the built binary
///           as `mpm` and runs it with a PATH holding the link directory then the fake mpm's directory.
/// Why:
/// This is the exact shape of the real setup:
/// the link's directory first on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startShadow(root: string, args: string[]): SpawnSyncReturns
/// ```
fn start_shadow(
    root: &Path,
    arguments: &[&str],
) -> Output {
    return start_shadow_with(root, arguments, &[]);
}

/// What:
/// `fn text_path(root: &Path) -> String` is the fixture's `PATH` of text alone:
/// the link directory,
/// the stand-in real `mpm`'s directory,
/// and the two system directories.
/// Why:
/// A test that adds one entry in front of it differs from a run without that entry in nothing else,
/// so the two arms answer the same thing for one reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textPath(root: string): string { return `${root}/links:${root}/real:/usr/bin:/bin` }
/// ```
fn text_path(root: &Path) -> String {
    return format!(
        "{}:{}:/usr/bin:/bin",
        root.join("links").display(),
        root.join("real").display()
    );
}

/// What:
/// `fn link_the_shadow_as_mpm(root: &Path) -> std::path::PathBuf` makes the fixture's link and answers its path.
/// Why:
/// The shadow decides what it is from the name it was started under,
/// so every arm starts the same link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkTheShadowAsMpm(root: string): string { symlinkSync(binPath, `${root}/links/mpm`); return `${root}/links/mpm` }
/// ```
fn link_the_shadow_as_mpm(root: &Path) -> std::path::PathBuf {
    let links: std::path::PathBuf = root.join("links");
    fs::create_dir_all(&links).expect("make the link directory");
    // `env!("CARGO_BIN_EXE_mpm-shadow")` is a compile-time macro Cargo sets to the built binary's path.
    let _ = fs::remove_file(links.join("mpm"));
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_mpm-shadow"), links.join("mpm"))
        .expect("link the shadow as mpm");
    return links.join("mpm");
}

/// What:
/// `fn a_command_for_the_shadow(root: &Path, arguments: &[&str]) -> Command` is the one place every arm builds its
/// command line:
/// the link,
/// the arguments,
/// and the three directories the shadow reads its records from.
/// Why:
/// The arms differ in the `PATH` they give the child alone,
/// so everything else about the run has to be built the same way.
/// The child's environment holds nothing else:
/// `env_clear` drops every variable this test process inherited,
/// because each of them names a folder of the person's that the shadow would read or write,
/// and the suite must touch none of them (issue 6873).
/// Those variables are `$XDG_CONFIG_HOME`,
/// `$XDG_STATE_HOME`,
/// `$PNPM_HOME`,
/// `$UV_TOOL_BIN_DIR` and `$XDG_RUNTIME_DIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCommandForTheShadow(root: string, args: string[]): ChildProcess {
///   return spawn(linkTheShadowAsMpm(root), args, { env: { CARGO_HOME: `${root}/cargo`, HOME: `${root}/home`, XDG_DATA_HOME: `${root}/data` }, clearEnv: true })
/// }
/// ```
fn a_command_for_the_shadow(
    root: &Path,
    arguments: &[&str],
) -> Command {
    let link: std::path::PathBuf = link_the_shadow_as_mpm(root);
    let mut command: Command = Command::new(link);
    // What: `env_clear()` empties the child's environment before the calls below fill in the fixture's own folders.
    // Why: anything this test process inherited would name a folder of the person's, which the child would read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env = {};  // clearEnv: true
    // ```
    command.env_clear();
    // The shadow finds the toolchain roots through these two, so they point into the fixture:
    // the machine's own install records must never decide what a test prunes.
    command
        .args(arguments)
        .env("CARGO_HOME", root.join("cargo"))
        .env("HOME", root.join("home"))
        .env("XDG_DATA_HOME", root.join("data"));
    return command;
}

/// What:
/// `fn start_shadow_with_path(root: &Path, arguments: &[&str], path_variable: &OsStr) -> Output` starts the shadow
/// with the `PATH` a test builds,
/// byte for byte.
/// Why:
/// A `PATH` whose bytes are not text cannot travel through `&str`,
/// and the case under test is exactly such a value (issue 6803).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startShadowWithPath(root: string, args: string[], pathVariable: Buffer): SpawnSyncReturns
/// ```
fn start_shadow_with_path(
    root: &Path,
    arguments: &[&str],
    path_variable: &OsStr,
) -> Output {
    let mut command: Command = a_command_for_the_shadow(root, arguments);
    command.env("PATH", path_variable);
    return command.output().expect("run the shadow");
}

/// What:
/// `fn start_shadow_without_path(root: &Path, arguments: &[&str]) -> Output` starts the shadow with no `PATH` at all.
/// Why:
/// An absent variable and an empty one are different states,
/// and `env_remove` is how a child is given the first;
/// a `PATH=""` would be the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startShadowWithoutPath(root: string, args: string[]): SpawnSyncReturns
/// ```
fn start_shadow_without_path(
    root: &Path,
    arguments: &[&str],
) -> Output {
    let mut command: Command = a_command_for_the_shadow(root, arguments);
    command.env_remove("PATH");
    return command.output().expect("run the shadow");
}

/// Like `start_shadow`,
/// with extra environment variables for the shadow.
fn start_shadow_with(
    root: &Path,
    arguments: &[&str],
    extra_env: &[(&str, &str)],
) -> Output {
    let mut command: Command = a_command_for_the_shadow(root, arguments);
    command
        .env("PATH", text_path(root))
        .envs(extra_env.iter().copied());
    return command.output().expect("run the shadow");
}

/// What:
/// `fn start_shadow_with_the_variable_unset(root, arguments, variable, extra_env) -> Output` runs the same shadow
/// through `env --unset=<variable>`,
/// with the fixture's `PATH` and its extra variables on the `env` process itself.
/// Why:
/// The nesting refusal prints this very command as one of the two ways past its count,
/// so a control runs the wrapper the line names rather than a stand-in for it,
/// and the variable is set on the outer process so that only the unset can be what lets the start through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startShadowWithTheVariableUnset(root, args, variable, extraEnv): SpawnSyncReturns {
///   return spawnSync('/usr/bin/env', [`--unset=${variable}`, linkTheShadowAsMpm(root), ...args], { env: fixtureEnv(root, extraEnv) });
/// }
/// ```
fn start_shadow_with_the_variable_unset(
    root: &Path,
    arguments: &[&str],
    variable: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    let link: std::path::PathBuf = link_the_shadow_as_mpm(root);
    // What:     The command line every other arm builds, whose `PATH` and variables are copied out below.
    // Why:      The way-out arm then runs the same command as the arm beside it and differs in the wrapper alone.
    let command: Command = a_command_for_the_shadow(root, arguments);
    // What:     `get_envs()` walks each variable the builder set, as a name and possibly a value.
    // Why:      `envs` takes owned pairs, and a copy is what lets the builder go before the wrapper is built.
    let mut variables: Vec<(std::ffi::OsString, std::ffi::OsString)> = Vec::new();
    for (name, value) in command.get_envs() {
        // What:     A value of `None` is a variable the builder removed, and the wrapper is given none of those.
        // Why:      The shadow under the wrapper has to meet the environment the arm beside it meets.
        if let Some(set_value) = value {
            variables.push((name.to_os_string(), set_value.to_os_string()));
        }
    }
    // What:     `/usr/bin/env` is named by its own path, because the fixture's `PATH` names only its own folders.
    // Why:      `env` is the wrapper the printed way out names, and this machine answers `/usr/bin/env` for it.
    // What:     The fixture's own `PATH`, without which the shadow would look the real `mpm` up on the machine's.
    // Why:      The arm must meet the same `PATH` as the arm beside it, and no run here reaches a real `mpm`.
    // What: `env_clear()` drops every variable this test process inherited from the wrapper's environment too.
    // Why: the wrapper hands its own environment to the shadow it starts, so a variable left here would reach the
    // shadow the arm beside it does not give (issue 6873).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawn('/usr/bin/env', [`--unset=${variable}`, link, ...], { env: { PATH: textPath(root), ...variables, ...extraEnv }, clearEnv: true })
    // ```
    return Command::new("/usr/bin/env")
        .arg(format!("--unset={variable}"))
        .arg(link)
        .env_clear()
        .env("PATH", text_path(root))
        .envs(variables)
        .envs(extra_env.iter().copied())
        .output()
        .expect("run the shadow through env");
}

/// What:
/// `fn write_stale_copies(root: &Path)` declares a helper creating a cargo home with an install record and
///           two cached versions of one of our crates.
/// Why:
/// The record says 0.4.0 is installed,
/// so the 0.1.0 archive and source must disappear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStaleCopies(root: string): void
/// ```
fn write_stale_copies(root: &Path) {
    let cargo: std::path::PathBuf = root.join("cargo");
    let cache: std::path::PathBuf = cargo.join("registry/cache/index.crates.io-fixture");
    let source: std::path::PathBuf = cargo.join("registry/src/index.crates.io-fixture");
    fs::create_dir_all(&cache).expect("make the cache");
    fs::create_dir_all(source.join("monochromatic-lint-0.1.0")).expect("make the old source");
    fs::create_dir_all(source.join("monochromatic-lint-0.4.0")).expect("make the current source");
    fs::write(cache.join("monochromatic-lint-0.1.0.crate"), "").expect("write the old archive");
    fs::write(cache.join("monochromatic-lint-0.4.0.crate"), "").expect("write the current archive");
    fs::write(
        cargo.join(".crates.toml"),
        "[v1]\n\"monochromatic-lint 0.4.0 (registry+https://github.com/rust-lang/crates.io-index)\" = [\"monochromatic-lint\"]\n",
    )
    .expect("write the install record");
}

/// The tests of the arguments and the exit status a run gets back.
#[path = "shim/arguments_and_the_exit_code_pass_through.rs"]
mod arguments_and_the_exit_code_pass_through;

/// The tests of what the post-run cleanup reads and what it prints.
#[path = "shim/what_the_post_run_cleanup_reads_and_says.rs"]
mod what_the_post_run_cleanup_reads_and_says;

/// The tests of the lines the shadow adds after mpm's own version and help.
#[path = "shim/the_notice_after_mpms_own_output.rs"]
mod the_notice_after_mpms_own_output;

/// The tests of a start that fails and of the nesting bound.
#[path = "shim/a_start_that_fails_and_the_nesting_bound.rs"]
mod a_start_that_fails_and_the_nesting_bound;

/// The tests of pnpm's verbs on `mpm` and of the per-tree launcher.
#[path = "shim/pnpm_verbs_and_the_per_tree_launcher.rs"]
mod pnpm_verbs_and_the_per_tree_launcher;

/// The tests of the `PATH` the shadow is given:
/// one entry whose bytes are not text,
/// no variable at all,
/// and an empty one (issue 6803).
#[path = "shim/the_path_the_shadow_is_given.rs"]
mod the_path_the_shadow_is_given;
