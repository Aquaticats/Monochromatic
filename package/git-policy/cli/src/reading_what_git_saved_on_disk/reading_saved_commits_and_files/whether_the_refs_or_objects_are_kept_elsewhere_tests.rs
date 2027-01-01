//! Controls of the variables that name another store,
//! and the frame every in-process reader's own control runs in.

use super::*;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    passed,
};
use std::path::PathBuf;

/// Every variable that names another store for references or objects.
const STORE_VARIABLES: &[&str] = &[
    "GIT_REF_STORAGE_FORMAT",
    "GIT_REFERENCE_BACKEND",
    "GIT_OBJECT_STORAGE_FORMAT",
];

/// Tells a child which variable it holds.
const VARIABLE_MARKER: &str = "CLI_GIT_STORE_VARIABLE_CHILD";

/// Tells a child which value it gives that variable.
const VALUE_MARKER: &str = "CLI_GIT_STORE_VARIABLE_VALUE_CHILD";

/// What:
///  Ask one reader with nothing set,
///  then once per variable naming another folder and once per variable naming `files`.
///  `build` makes the fixture and `answers(fixture, moved)` asserts what the reader says;
///  `moved` is true where the reader must leave the question to Git.
/// Why:
///  A variable belongs to a whole process,
///  so each arm is a child that runs the named test again.
///  The child sets the variable after `build`,
///  so a Git that made the fixture never saw it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [name, value] of arms) runChild(exactTest, { name, value }); // child: build(); env[name] = value; answers()
/// ```
pub(crate) fn under_each_variable_that_names_another_store<Fixture>(
    exact_test: &str,
    build: impl Fn() -> Fixture,
    answers: impl Fn(&Fixture, bool),
) {
    // `if let Some(..)` runs the block only in a child, which is the only process with the marker.
    if let Some(name) = std::env::var_os(VARIABLE_MARKER) {
        let value = std::env::var_os(VALUE_MARKER).expect("a child is given a value");
        let built: Fixture = build();
        // SAFETY: this is the child the parent started for one arm, it runs one test (`--test-threads=1`), and every
        //  read of the variable this control makes happens after this line.
        unsafe { std::env::set_var(name.as_os_str(), value.as_os_str()) };
        answers(&built, value.as_os_str() != OsStr::new("files"));
        return;
    }
    // The positive control: with nothing set the reader answers by itself.
    answers(&build(), false);
    for &name in STORE_VARIABLES {
        for value in ["files://elsewhere", "files"] {
            let environment: [(&str, &OsStr); 2] = [
                (VARIABLE_MARKER, OsStr::new(name)),
                (VALUE_MARKER, OsStr::new(value)),
            ];
            passed(ChildTest {
                exact_test,
                environment: environment.as_slice(),
                ..ChildTest::default()
            });
        }
    }
}

/// An empty common directory with an `objects` folder.
fn a_folder_with_objects() -> PathBuf {
    let root: PathBuf = fixture("store-variable-object-database");
    std::fs::create_dir(root.join("objects")).expect("objects");
    return root;
}

/// The object database opens only where no variable names another store.
#[test]
fn the_object_database_is_left_to_git_under_a_store_variable() {
    under_each_variable_that_names_another_store(
        "reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::tests::the_object_database_is_left_to_git_under_a_store_variable",
        a_folder_with_objects,
        |root, moved| {
            assert_eq!(
                ObjectDatabase::open(root.as_path(), None, ObjectFormat::Sha1).is_none(),
                moved
            );
        },
    );
}
