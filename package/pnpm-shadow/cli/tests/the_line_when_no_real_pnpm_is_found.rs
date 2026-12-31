//! What:
//! The controls of issue 6754:
//! when no real `pnpm` is found,
//! the line says which entries named `pnpm` the lookup passed over and why,
//! and a real `pnpm` behind a passed-over entry still runs and prints nothing of the skip.
//! Why:
//! Three states of a `PATH` entry named `pnpm` used to print the same one line and exit 127:
//! a link that leads nowhere,
//! a folder and a file of mode 0644.
//! The person reading it could not tell what to remove or repair.
//! Every test here starts the built binary,
//! so it holds the line a person sees,
//! not a function that builds it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-line-when-no-real-pnpm-is-found.ts
//! test('a dangling link is named as a link that leads to no file', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// Includes the world builder from its own file in this test's folder.
#[path = "the_line_when_no_real_pnpm_is_found/world.rs"]
mod world;

/// Imports the world builder and its constants.
use crate::world::{
    STAND_IN_EXIT_CODE,
    STAND_IN_MARKER,
    World,
    a_copy_of_the_shadow,
    a_dangling_link,
    a_folder_holding,
    a_folder_named_the_tool,
    a_launcher_that_leads_to_a_shadow,
    a_link_that_leads_to_itself,
    a_pipe,
    a_plain_file,
    a_stand_in_for_the_real_tool,
    link_the_shadow,
    make_world,
    run,
    run_after_an_earlier_start,
};
/// Imports the exit code the shadow answers when the search found no real pnpm,
/// so the expectation and the code cannot disagree.
use pnpm_shadow::constants::NOT_FOUND_EXIT_CODE;
/// Imports the borrowed and owned path types.
use std::path::PathBuf;

/// The lines a passed-over block costs around its entries:
/// the line about nothing being found,
/// the line with the count,
/// and the closing line about what the list leaves out.
const LINES_AROUND_THE_ENTRIES: usize = 3;

/// What:
/// `fn stderr_of(output: &std::process::Output) -> String` answers the standard error of one run as text.
/// Why:
/// Every control below reads the line a person reads,
/// and that line is on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderrOf = (output: Output): string => output.stderr.toString('utf8');
/// ```
fn stderr_of(output: &std::process::Output) -> String {
    return String::from_utf8_lossy(&output.stderr).to_string();
}

/// What:
/// `fn the_path_of(world: &World) -> Vec<PathBuf>` is the `PATH` of a world whose only entry is the folder that
/// starts the shadow.
/// Why:
/// Most controls need the shadow's own link on `PATH` first,
/// because that is how the shadow stands on a real machine,
/// and the entry under test comes behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePathOf = (world: World): string[] => [world.shadowFolder];
/// ```
fn the_path_of(world: &World) -> Vec<PathBuf> {
    return vec![world.shadow_folder.clone()];
}

#[test]
fn a_dangling_link_is_named_as_a_link_that_leads_to_no_file() {
    let world = make_world();
    let entry: PathBuf = a_folder_holding("entry-dangling", &world.root);
    let dangling: PathBuf = a_dangling_link(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains("no real pnpm found on PATH"),
        "the line no longer says what it said: {stderr}"
    );
    assert!(
        stderr.contains(&format!("{dangling:?}")),
        "the link that leads nowhere is not named: {stderr}"
    );
    assert!(
        stderr.contains("leads to no file"),
        "the line does not say the link leads nowhere: {stderr}"
    );
}

#[test]
fn a_folder_is_named_as_a_folder() {
    let world = make_world();
    let entry: PathBuf = a_folder_holding("entry-folder", &world.root);
    let folder: PathBuf = a_folder_named_the_tool(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains(&format!("{folder:?}")),
        "the folder named pnpm is not named: {stderr}"
    );
    assert!(
        stderr.contains("is a folder, not a program"),
        "the line does not say it is a folder: {stderr}"
    );
}

#[test]
fn a_file_with_no_execute_bit_is_named_with_the_missing_execute_bit() {
    let world = make_world();
    let entry: PathBuf = a_folder_holding("entry-plain-file", &world.root);
    let plain: PathBuf = a_plain_file(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains(&format!("{plain:?}")),
        "the file of mode 0644 is not named: {stderr}"
    );
    assert!(
        stderr.contains("no execute bit"),
        "the line does not say the execute bit is missing: {stderr}"
    );
    assert!(
        stderr.contains("chmod +x"),
        "the line does not say how to repair it: {stderr}"
    );
}

#[test]
fn a_pipe_is_named_as_no_regular_file() {
    let world = make_world();
    let entry: PathBuf = a_folder_holding("entry-pipe", &world.root);
    let pipe: PathBuf = a_pipe(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains(&format!("{pipe:?}")),
        "the pipe named pnpm is not named: {stderr}"
    );
    assert!(
        stderr.contains("not a regular file"),
        "the line does not say what stands there: {stderr}"
    );
}

#[test]
fn a_link_that_leads_back_to_itself_is_named_with_the_systems_own_answer() {
    let world = make_world();
    let entry: PathBuf = a_folder_holding("entry-loop", &world.root);
    let looping: PathBuf = a_link_that_leads_to_itself(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains(&format!("{looping:?}")),
        "the looping link is not named: {stderr}"
    );
    assert!(
        stderr.contains("cannot be looked at"),
        "the line does not say the system would not describe it: {stderr}"
    );
    assert!(
        stderr.contains("Too many levels of symbolic links"),
        "the line does not carry the system's own answer: {stderr}"
    );
}

#[test]
fn a_link_to_this_shadow_is_named_as_the_shadow_and_not_as_a_repair() {
    let world = make_world();
    let other: PathBuf = a_folder_holding("entry-second-link", &world.root);
    let second_link: PathBuf = link_the_shadow(&other);
    let path: Vec<PathBuf> = vec![world.shadow_folder.clone(), other];

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains(&format!("{second_link:?}")),
        "the second link to the shadow is not named: {stderr}"
    );
    assert!(
        stderr.contains("is this shadow's own program"),
        "the line does not say the entry is the shadow itself: {stderr}"
    );
    assert!(
        stderr.contains("keep it"),
        "the line does not say the entry is one to keep: {stderr}"
    );
    // What:     `.lines().count()` counts the lines of the whole answer, and `LINES_AROUND_THE_ENTRIES` is the two
    // opening lines (nothing found, and the count of entries) plus the closing line.
    // Why:      Both links are the shadow's own program and nothing else was passed over, so the answer has one line
    // per entry and those three around them, and a line more would be one the entries did not earn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stderr.trimEnd().split('\n')).toHaveLength(LINES_AROUND_THE_ENTRIES + 2);
    // ```
    assert_eq!(
        stderr.trim_end().lines().count(),
        LINES_AROUND_THE_ENTRIES + 2,
        "the line does not account for both links and nothing else: {stderr:?}"
    );
}

#[test]
fn a_copy_of_a_shadow_is_named_as_a_shadow_of_pnpm() {
    let world = make_world();
    let entry: PathBuf = a_folder_holding("entry-copy", &world.root);
    let copy: PathBuf = a_copy_of_the_shadow(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains(&format!("{copy:?}")),
        "the copy of the shadow is not named: {stderr}"
    );
    assert!(
        stderr.contains("is or leads to a shadow of pnpm"),
        "the line does not say it is a shadow: {stderr}"
    );
    assert!(
        stderr.contains(env!("CARGO_PKG_VERSION")),
        "the line does not say which shadow stands there: {stderr}"
    );
}

#[test]
fn a_launcher_that_leads_to_a_shadow_is_named_as_leading_to_one() {
    let world = make_world();
    let shadow_folder: PathBuf = a_folder_holding("the-shadow-itself", &world.root);
    let shadow: PathBuf = a_copy_of_the_shadow(&shadow_folder);
    // What:     `std::fs::canonicalize(&shadow)` resolves the link the copy is reachable through, so the record names
    // the file rather than the link.
    // Why:      The check follows the record to a file and reads that file's identity, which a link's own bytes would
    // not carry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolvedShadow: string = realpathSync(shadow);
    // ```
    let resolved_shadow: PathBuf =
        std::fs::canonicalize(&shadow).expect("resolve the copy of the shadow");
    let entry: PathBuf = a_folder_holding("entry-launcher", &world.root);
    let launcher: PathBuf = a_launcher_that_leads_to_a_shadow(&entry, &resolved_shadow);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains(&format!("{launcher:?}")),
        "the launcher is not named: {stderr}"
    );
    assert!(
        stderr.contains("is or leads to a shadow of pnpm"),
        "the line does not say the launcher leads to a shadow: {stderr}"
    );
    assert!(
        stderr.contains("monochromatic-pnpm-shadow"),
        "the line does not say which shadow it leads to: {stderr}"
    );
}

#[test]
fn an_entry_an_earlier_start_already_picked_is_named_as_one_it_tried() {
    let world = make_world();
    let entry: PathBuf = a_folder_holding("entry-tried", &world.root);
    let tried: PathBuf = a_stand_in_for_the_real_tool(&entry);
    // What:     `std::fs::canonicalize(&tried)` resolves the stand-in's path the way an earlier start records it,
    // and `expect` fails the test when the system cannot resolve it.
    // Why:      The guard holds resolved paths, so a record built from the path as written would name no candidate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved: string = realpathSync(tried);
    // ```
    let resolved: PathBuf = std::fs::canonicalize(&tried).expect("resolve the stand-in");
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output = run_after_an_earlier_start(&world, &path, &resolved);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains(&format!("{tried:?}")),
        "the entry an earlier start picked is not named: {stderr}"
    );
    assert!(
        stderr.contains("was already tried by an earlier start of this shadow"),
        "the line does not say an earlier start picked it: {stderr}"
    );
    assert!(
        stderr.contains("which came back to this one"),
        "the line does not say why that matters: {stderr}"
    );
}

#[test]
fn an_empty_entry_is_named_as_one_that_is_never_searched() {
    let world = make_world();
    let entry: PathBuf = a_folder_holding("entry-behind-empty", &world.root);
    let dangling: PathBuf = a_dangling_link(&entry);
    // What:     `PathBuf::new()` is an empty path, and `run` joins the entries with `:`, so the `PATH` starts with an
    // empty entry.
    // Why:      The empty entry is the one reason a person cannot read off the file system, because a shell reads it
    // as the folder the command stands in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = ['', entry];
    // ```
    let path: Vec<PathBuf> = vec![PathBuf::new(), entry];

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains("an entry that is empty is never searched"),
        "the empty entry is not named: {stderr}"
    );
    assert!(
        stderr.contains(&format!("{dangling:?}")),
        "the entry behind the empty one is not named: {stderr}"
    );
}

#[test]
fn a_working_pnpm_behind_a_passed_over_entry_runs_and_prints_nothing_of_the_skip() {
    let world = make_world();
    let entry: PathBuf = a_folder_holding("entry-dangling-with-real", &world.root);
    a_dangling_link(&entry);
    let real_folder: PathBuf = a_folder_holding("real", &world.root);
    a_stand_in_for_the_real_tool(&real_folder);
    let path: Vec<PathBuf> = vec![world.shadow_folder.clone(), entry, real_folder];

    let output = run(&world, &path);
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = stderr_of(&output);

    assert_eq!(
        output.status.code(),
        Some(STAND_IN_EXIT_CODE),
        "the stand-in's own status did not reach the caller: {stderr}"
    );
    assert_eq!(
        stdout,
        format!("{STAND_IN_MARKER} run task\n"),
        "the stand-in's own output did not reach the caller"
    );
    assert!(
        stderr.is_empty(),
        "a lookup that finds a real pnpm said something of its own: {stderr}"
    );
}

#[test]
fn a_working_pnpm_behind_no_passed_over_entry_prints_nothing_at_all() {
    let world = make_world();
    let real_folder: PathBuf = a_folder_holding("real-alone", &world.root);
    a_stand_in_for_the_real_tool(&real_folder);
    let path: Vec<PathBuf> = vec![world.shadow_folder.clone(), real_folder];

    let output = run(&world, &path);
    let stderr: String = stderr_of(&output);

    assert_eq!(
        output.status.code(),
        Some(STAND_IN_EXIT_CODE),
        "the stand-in's own status did not reach the caller: {stderr}"
    );
    assert!(
        stderr.is_empty(),
        "the line the crate printed before this change is gone: {stderr}"
    );
}

#[test]
fn an_entry_whose_name_holds_a_newline_is_shown_escaped_on_one_line() {
    let world = make_world();
    let plain_entry: PathBuf = a_folder_holding("entry-plain", &world.root);
    let plain: PathBuf = a_plain_file(&plain_entry);
    let newline_entry: PathBuf = a_folder_holding("entry-new\nline", &world.root);
    let with_newline: PathBuf = a_plain_file(&newline_entry);
    let plain_path: Vec<PathBuf> = vec![world.shadow_folder.clone(), plain_entry];
    let newline_path: Vec<PathBuf> = vec![world.shadow_folder.clone(), newline_entry];

    let plain_output = run(&world, &plain_path);
    let newline_output = run(&world, &newline_path);
    let plain_stderr: String = stderr_of(&plain_output);
    let newline_stderr: String = stderr_of(&newline_output);

    assert_eq!(
        plain_output.status.code(),
        Some(NOT_FOUND_EXIT_CODE),
        "{plain_stderr}"
    );
    assert_eq!(
        newline_output.status.code(),
        Some(NOT_FOUND_EXIT_CODE),
        "{newline_stderr}"
    );
    assert!(
        plain_stderr.contains(&format!("{plain:?}")),
        "the plain entry is not named: {plain_stderr:?}"
    );
    assert!(
        newline_stderr.contains(&format!("{with_newline:?}")),
        "the entry is not shown escaped the way a path is shown: {newline_stderr:?}"
    );
    assert!(
        newline_stderr.contains("no execute bit"),
        "the line does not say why the entry was passed over: {newline_stderr}"
    );
    // What:     The two answers are the same fixture but for the entry's name, so the number of lines of one is the
    // number of lines of the other; a name holding a newline that got through unescaped would make this one longer.
    // Why:      The count is derived from the control run rather than from a number written here, so a change to how
    // many lines the block costs cannot make this test pass for the wrong reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(newlineStderr.trimEnd().split('\n')).toHaveLength(plainStderr.trimEnd().split('\n').length);
    // ```
    assert_eq!(
        newline_stderr.trim_end().lines().count(),
        plain_stderr.trim_end().lines().count(),
        "the entry's name added a line of its own: {newline_stderr:?}"
    );
}
