//! What:
//!  Controls for the question every removal the service makes by itself asks:
//!  another user namespace,
//!  an unreadable one,
//!  a table that cannot be listed,
//!  and a table lost after the question was answered.
//! Why:
//!  Each is a way of not seeing a program that may work in a folder about to be removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(() => sightOfEveryProgram(tableOfAnotherNamespace)).toThrow();
//! ```

use super::{
    sight_of_a_fixture_table,
    sight_of_every_program,
    stand_in_the_machines_first_namespaces,
};
/// Import the disposable fixture root every control here removes when it ends.
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
/// Import the bounded removal of a fixture root.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// Import the owned path the fixtures build.
use std::path::PathBuf;
/// Import the trait that sets a folder's mode.
use std::os::unix::fs::PermissionsExt;

#[test]
fn a_table_of_another_user_namespace_gives_no_sight() {
    let root: PathBuf = fixture("sight-another-namespace");
    let ns: PathBuf = root.join("proc").join("self").join("ns");
    std::fs::create_dir_all(ns.as_path()).expect("the namespace folder");
    std::os::unix::fs::symlink("user:[4026532392]", ns.join("user")).expect("the link");
    let why: String = sight_of_every_program(root.join("proc").as_path())
        .expect_err("another namespace sees only its own programs");
    assert!(why.contains("another user namespace"), "{why}");
    remove(root.as_path());
}

#[test]
fn a_table_with_no_namespace_answer_gives_no_sight() {
    let root: PathBuf = fixture("sight-no-namespace");
    let why: String = sight_of_every_program(root.join("proc").as_path())
        .expect_err("no answer is not the first namespace");
    assert!(why.contains("could not read which user namespace"), "{why}");
    remove(root.as_path());
}

#[test]
fn a_table_that_cannot_be_listed_gives_no_sight() {
    let root: PathBuf = fixture("sight-unlistable-table");
    let table: PathBuf = root.join("proc");
    stand_in_the_machines_first_namespaces(table.as_path());
    // Search permission alone: the link below is still read, and the listing is refused.
    std::fs::set_permissions(table.as_path(), std::fs::Permissions::from_mode(0o300))
        .expect("the table takes the mode");
    let answer = sight_of_every_program(table.as_path());
    std::fs::set_permissions(table.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the table takes its mode back");
    let why: String = answer.expect_err("a table nobody can list shows no program");
    assert!(why.contains("could not read the process table"), "{why}");
    remove(root.as_path());
}

#[test]
fn a_table_of_another_process_namespace_gives_no_sight() {
    let root: PathBuf = fixture("sight-another-process-namespace");
    let table: PathBuf = root.join("proc");
    stand_in_the_machines_first_namespaces(table.as_path());
    let link: PathBuf = table.join("self").join("ns").join("pid");
    std::fs::remove_file(link.as_path()).expect("the first namespace's link goes");
    std::os::unix::fs::symlink("pid:[4026532392]", link.as_path()).expect("the link");
    let why: String = sight_of_every_program(table.as_path())
        .expect_err("a container with a process list of its own sees only its own programs");
    assert!(why.contains("another process namespace"), "{why}");
    remove(root.as_path());
}

#[test]
fn a_table_with_no_process_namespace_answer_gives_no_sight() {
    let root: PathBuf = fixture("sight-no-process-namespace");
    let table: PathBuf = root.join("proc");
    stand_in_the_machines_first_namespaces(table.as_path());
    std::fs::remove_file(table.join("self").join("ns").join("pid")).expect("the link goes");
    let why: String =
        sight_of_every_program(table.as_path()).expect_err("no answer is not the first namespace");
    assert!(
        why.contains("could not read which process namespace"),
        "{why}"
    );
    remove(root.as_path());
}

#[test]
fn a_table_lost_after_the_question_is_noted_for_the_handler() {
    let root: PathBuf = fixture("sight-lost-table");
    let table: PathBuf = root.join("proc");
    let sight = sight_of_a_fixture_table(table.as_path());
    let shared = sight.clone();
    std::fs::remove_dir_all(table.as_path()).expect("the table goes");
    assert_eq!(sight.lost(), None, "nothing is noted before a walk");
    shared
        .who_works_in(root.as_path(), root.join(".git").as_path())
        .expect_err("a table that is gone is no reading");
    assert!(
        sight
            .lost()
            .is_some_and(|why| return why.contains("could not be listed")),
        "the copy's walk is noted in the sight the handler holds"
    );
    remove(root.as_path());
}
