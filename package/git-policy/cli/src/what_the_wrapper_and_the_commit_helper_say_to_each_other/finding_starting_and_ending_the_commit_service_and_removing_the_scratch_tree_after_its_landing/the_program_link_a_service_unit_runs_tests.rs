//! Controls of the program link:
//! a link that leads nowhere is pointed at this release's program,
//! a link that leads to a program is left alone,
//! and a link that cannot be pointed leaves no temporary name behind.

use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;

/// What:
///  The start's own facts for a fixture folder,
///  with `program` as the program that start would run.
/// Why:
///  A control that hands the call the facts a start hands it exercises the line the release runs,
///  and the fields no control reads are the ones a start reads from the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theServerOf = (root, program) => ({ address: { path: join(root, '3f9a.sock') }, directory: root, runtimeDir: root, instance: '3f9a', gitDir: join(root, 'repo/.git'), journal: join(root, 'journal'), git: '/usr/bin/git', program, manager: undefined });
/// ```
fn the_server_of(
    root: &Path,
    program: &Path,
) -> ServerToStart {
    return ServerToStart {
        address: Bind::Path(root.join("3f9a.sock")),
        directory: root.to_path_buf(),
        runtime_dir: root.to_path_buf(),
        instance: String::from("3f9a"),
        git_dir: root.join("repo").join(".git"),
        journal: root.join("journal"),
        git: PathBuf::from("/usr/bin/git"),
        program: program.to_path_buf(),
        manager: None,
    };
}

/// What:
///  A folder of this control's own,
///  with a file in it that stands for a release's program.
/// Why:
///  The link is a path under a runtime directory and its target is a program,
///  so a control needs both,
///  and neither may be a place of this account's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = fixture('program-link'); writeFileSync(join(root, 'monochromatic-git-policy-cli'), '');
/// ```
fn a_release_program(name: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture(name);
    let program: PathBuf = root.join("monochromatic-git-policy-cli");
    std::fs::write(program.as_path(), "a release's program\n").expect("a program's file");
    return (root, program);
}

/// What:
///  The names of a folder's entries,
///  which is what a temporary name would appear in.
/// Why:
///  a link this program made and did not remove is a file of the person's runtime directory forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(root).sort()
/// ```
fn entries_of(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root)
        .expect("the folder's entries")
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .collect();
    names.sort();
    return names;
}

/// What:
///  A link that names a release folder an update deleted is pointed at this release's program.
/// Why:
///  That link is the state a toolchain update leaves,
///  and a unit an earlier release left starts nothing until the link leads to a program again.
#[test]
fn a_link_that_leads_nowhere_names_this_release_s_program() {
    let (root, program) = a_release_program("program-link-dangling");
    let link: PathBuf = program_link(root.as_path());
    std::os::unix::fs::symlink(root.join("releases").join("0.6.1-alpha.61"), link.as_path())
        .expect("the link the update left dangling");
    point_it_at_this_release(&the_server_of(root.as_path(), program.as_path()));
    assert_eq!(
        std::fs::read_link(link.as_path()).expect("the link is there"),
        program,
        "the link that led nowhere names this release's program"
    );
    // What: One link and one program file is the whole of what the folder holds.
    // Why:  a temporary name the call left behind would be a third entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(entriesOf(root)).toEqual(['monochromatic-git-policy-cli', 'monochromatic-git-policy-cli-bin']);
    // ```
    assert_eq!(
        entries_of(root.as_path()),
        vec![
            String::from("monochromatic-git-policy-cli"),
            String::from(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::PROGRAM_LINK),
        ],
        "the folder holds the program, the link, and no temporary name"
    );
}

/// What:
///  A link that already leads to a program is left exactly as it is.
/// Why:
///  such a link names a release that is there,
///  and a command that rewrote it would move the link away from a release another command is running for no gain.
#[test]
fn a_link_that_leads_to_a_program_is_left_alone() {
    let (root, program) = a_release_program("program-link-there");
    let other: PathBuf = root.join("another-release");
    std::fs::write(other.as_path(), "another release's program\n").expect("the other program");
    let link: PathBuf = program_link(root.as_path());
    std::os::unix::fs::symlink(other.as_path(), link.as_path()).expect("the link a release wrote");
    point_it_at_this_release(&the_server_of(root.as_path(), program.as_path()));
    assert_eq!(
        std::fs::read_link(link.as_path()).expect("the link is there"),
        other,
        "the link still names the program it named"
    );
}

/// What:
///  A link that is not there at all is pointed at this release's program.
/// Why:
///  a unit that names a link nothing made starts nothing,
///  which is the same state as a link whose target went.
#[test]
fn an_absent_link_names_this_release_s_program() {
    let (root, program) = a_release_program("program-link-absent");
    let link: PathBuf = program_link(root.as_path());
    point_it_at_this_release(&the_server_of(root.as_path(), program.as_path()));
    assert_eq!(
        std::fs::read_link(link.as_path()).expect("the link is there"),
        program,
        "the link nothing made names this release's program"
    );
}

/// What:
///  A link that cannot be pointed is no link this call wrote,
///  and it leaves no temporary name behind.
/// Why:
///  the rename is what replaces the link,
///  and a refusal there must take the link this call made under its own name with it.
#[test]
fn a_link_that_cannot_be_pointed_leaves_no_temporary_name_behind() {
    let (root, program) = a_release_program("program-link-refused");
    let link: PathBuf = program_link(root.as_path());
    // A folder under the link's own name cannot be replaced by a rename onto it.
    std::fs::create_dir(link.as_path()).expect("a folder under the link's name");
    point_it_at_this_release(&the_server_of(root.as_path(), program.as_path()));
    assert_eq!(
        entries_of(root.as_path()),
        vec![
            String::from("monochromatic-git-policy-cli"),
            String::from(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::PROGRAM_LINK),
        ],
        "the folder holds the program, the folder under the link's name, and no temporary name"
    );
}
