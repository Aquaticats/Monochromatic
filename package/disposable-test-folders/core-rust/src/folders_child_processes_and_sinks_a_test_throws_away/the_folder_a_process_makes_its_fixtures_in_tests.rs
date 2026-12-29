//! What:
//!  Controls of the folder one process makes its fixtures in.
//! Why:
//!  Every fixture of every suite that uses this crate stands below that folder,
//!  so what an earlier process left there would reach any of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-folder-a-process-makes-its-fixtures-in.unit.test.ts
//! ```

/// What:
///  The maker under test.
/// Why:
///  Two controls call it with a root and a number of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aFolderMadeForProcess } from './the-folder-a-process-makes-its-fixtures-in.ts';
/// ```
use super::a_folder_made_for_process;
/// What:
///  `ChildTest` asks for one test in a child of this test binary,
///  and `passed` runs it and fails with the child's words when it did not pass.
/// Why:
///  A process settles its folder once,
///  so the control of a whole process needs one that has not yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passed } from './child-test-process.ts';
/// ```
use crate::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    passed,
};
/// What:
///  `fixture` makes a folder of a test's own.
/// Why:
///  The two controls of the maker need a root no other test writes in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './disposable-test-folders.ts';
/// ```
use crate::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
/// What:
///  The root of the run and the folder of this process below it.
/// Why:
///  The control of a whole process plants a leftover below the first and reads the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixtureRoot, runFixtureRoot } from './fixture-support-shared-by-both-test-targets.ts';
/// ```
use crate::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::{
    fixture_root,
    run_fixture_root,
};
/// What:
///  `OsStr` is text as the operating system holds it.
/// Why:
///  The child's environment is handed over in that form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string there.
/// ```
use std::ffi::OsStr;
/// What:
///  `PathBuf` is an owned path.
/// Why:
///  The controls keep the folders they plant and get.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string there.
/// ```
use std::path::PathBuf;

/// The variable that tells a test process it is the child of the last control.
const CHILD: &str = "TEST_ONLY_CHILD_THAT_MEETS_A_LEFTOVER_OF_ITS_NUMBER";

/// The file an earlier process left in the folder of its number.
const LEFTOVER: &str = "left-by-an-earlier-process";

/// A folder that holds something is another process's,
/// so it stays as it is and the maker takes the next name.
#[test]
fn a_folder_that_holds_something_is_left_and_another_is_made() {
    let base: PathBuf = fixture("process-folder-with-a-leftover");
    let number: u32 = std::process::id();
    let first: PathBuf = a_folder_made_for_process(base.as_path(), number).expect("a first folder");
    std::fs::write(first.join(LEFTOVER), b"kept").expect("the leftover");
    let second: PathBuf =
        a_folder_made_for_process(base.as_path(), number).expect("a second folder");
    std::fs::write(second.join(LEFTOVER), b"kept too").expect("the second leftover");
    let third: PathBuf = a_folder_made_for_process(base.as_path(), number).expect("a third folder");
    assert_ne!(first, second, "the second process got a folder of its own");
    assert_ne!(
        first, third,
        "the third process did not get the first folder"
    );
    assert_ne!(
        second, third,
        "the third process did not get the second folder"
    );
    assert_eq!(
        std::fs::read(first.join(LEFTOVER)).expect("the leftover stands"),
        b"kept",
        "nothing of the earlier process was changed"
    );
    assert_eq!(
        std::fs::read_dir(third).expect("the folder reads").count(),
        0,
        "the made folder is empty"
    );
}

/// An empty folder holds nothing of anybody,
/// so its name is taken again and names do not grow with every run.
#[test]
fn an_empty_folder_gives_its_name_back() {
    let base: PathBuf = fixture("process-folder-left-empty");
    let number: u32 = std::process::id();
    let first: PathBuf = a_folder_made_for_process(base.as_path(), number).expect("a first folder");
    let second: PathBuf =
        a_folder_made_for_process(base.as_path(), number).expect("the folder again");
    assert_eq!(first, second, "the empty folder's name is used again");
}

/// What:
///  A process whose number an earlier one had finds nothing of it below its fixture root,
///  and keeps one root for all its fixtures.
/// Why:
///  Two suites at GitHub's test machines met the records of the run before them.
///  The child plants the leftover before its first fixture,
///  which is where a run before it would have left one.
#[test]
fn a_process_meets_nothing_an_earlier_one_of_its_number_left() {
    if std::env::var_os(CHILD).is_some() {
        let left: PathBuf = run_fixture_root().join(format!("process-{}", std::process::id()));
        std::fs::create_dir_all(&left).expect("the folder of the earlier process");
        std::fs::write(left.join(LEFTOVER), b"kept").expect("the leftover");
        let root: PathBuf = fixture_root();
        let planted_is_met: bool = root.join(LEFTOVER).exists();
        let planted_stands: bool = left.join(LEFTOVER).exists();
        let same_again: bool = fixture_root() == root;
        std::fs::remove_file(left.join(LEFTOVER)).expect("the planted file goes");
        std::fs::remove_dir(&left).expect("the planted folder goes");
        assert!(!planted_is_met, "the leftover is not below the root");
        assert!(planted_stands, "the leftover was not removed");
        assert!(same_again, "every fixture of one process shares one root");
        return;
    }
    let module: &str = module_path!()
        .split_once("::")
        .expect("a module below the crate")
        .1;
    let exact: String =
        format!("{module}::a_process_meets_nothing_an_earlier_one_of_its_number_left");
    let environment: [(&str, &OsStr); 1] = [(CHILD, OsStr::new("1"))];
    let _output = passed(ChildTest {
        exact_test: exact.as_str(),
        environment: environment.as_slice(),
        ..ChildTest::default()
    });
}
