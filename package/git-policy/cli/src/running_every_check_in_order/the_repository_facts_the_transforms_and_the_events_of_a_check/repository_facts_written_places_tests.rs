//! What:
//!  The written-place reading against repositories real Git holds:
//!  a path inside the worktree,
//!  a path outside it through `..`,
//!  a path through a link outside and through a link inside,
//!  an absolute path inside,
//!  a word naming a directory,
//!  a repository with no worktree,
//!  and the entries standing at or on the way to an outside place.
//! Why:
//!  This reading is the whole evidence a refusal of a form that writes outside the worktree rests on,
//!  and each arm is a path `git checkout-index`,
//!  `git mv` or `git read-tree --prefix` accepts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(placesOfWrittenPaths(facts, [Buffer.from('../outside/person.txt')]))
//! //   .toEqual([{ kind: 'outside', path: resolveAsFarAsItExists(outside/person.txt) }]);
//! ```

/// The reading under test.
use super::{
    WrittenPlace,
    places_of_written_paths,
};
/// The look at what stands outside the worktree.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_outside_overwritten::standing_outside_entries;
/// The provider,
/// built on a fixture repository.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::{
    GitFacts,
    git_facts,
};
/// The shared real-Git path resolution the answered places carry.
use crate::rules_about_what_a_command_may_do::checking_the_repository_link::repository_link_paths::resolve_as_far_as_it_exists;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// A disposable repository,
/// its real Git and its removal.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::{
    fixture,
    git,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The provider whose one global option names `repo`,
///  so Git answers for that repository and not for this process's directory.
fn facts_for(repo: &Path) -> GitFacts {
    let global: Vec<OsString> = vec![OsString::from("-C"), repo.as_os_str().to_os_string()];
    return git_facts(Path::new(REAL_GIT), global.as_slice(), &[]);
}

/// What:
///  One repository holding a tracked file,
///  a link to a directory outside it,
///  and a link to a directory inside it,
///  with the outside directory and its person's file beside it.
/// Why:
///  Every arm asks where one word lands against the same three directories.
fn a_repository_with_links_and_an_outside_folder(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"tracked\n").expect("a tracked file");
    std::fs::create_dir_all(repo.join("sub")).expect("a directory inside the worktree");
    let outside: PathBuf = root.join("outside");
    std::fs::create_dir_all(outside.as_path()).expect("a directory outside the worktree");
    std::fs::write(outside.join("person.txt"), b"the person's bytes\n").expect("the person's file");
    std::os::unix::fs::symlink("../outside", repo.join("link-out")).expect("a link outside");
    std::os::unix::fs::symlink("sub", repo.join("link-in")).expect("a link inside");
    return (root, repo, outside);
}

/// What:
///  Each word is read as the place Git writes it,
///  inside the worktree or outside it,
///  and a word naming a directory is refused.
/// Why:
///  A prefix that climbs out or goes through a link writes a person's file outside the worktree,
///  and every such word must be placed where the file lies.
#[test]
fn a_written_word_is_placed_inside_or_outside_the_worktree() {
    let (_root, repo, outside): (PathBuf, PathBuf, PathBuf) =
        a_repository_with_links_and_an_outside_folder("written-places");
    let outside_file: PathBuf = resolve_as_far_as_it_exists(outside.join("person.txt").as_path());
    let mut facts: GitFacts = facts_for(repo.as_path());
    let places: Vec<WrittenPlace> = places_of_written_paths(
        &mut facts,
        vec![
            b"a.txt".to_vec(),
            b"out/a.txt".to_vec(),
            b"sub/../a.txt".to_vec(),
            b"../outside/person.txt".to_vec(),
            b"link-out/person.txt".to_vec(),
            b"link-in/a.txt".to_vec(),
            b"link-out".to_vec(),
        ],
    )
    .expect("the places read");
    assert_eq!(
        places,
        vec![
            WrittenPlace::Inside(b"a.txt".to_vec()),
            WrittenPlace::Inside(b"out/a.txt".to_vec()),
            WrittenPlace::Inside(b"a.txt".to_vec()),
            WrittenPlace::Outside(outside_file.clone()),
            WrittenPlace::Outside(outside_file.clone()),
            WrittenPlace::Inside(b"sub/a.txt".to_vec()),
            WrittenPlace::Inside(b"link-out".to_vec()),
        ]
    );
    // An absolute word inside the worktree is the entry below its top.
    let resolved_repo: PathBuf = resolve_as_far_as_it_exists(repo.as_path());
    let absolute: Vec<u8> = resolved_repo
        .join("out/a.txt")
        .as_os_str()
        .as_encoded_bytes()
        .to_vec();
    let mut absolute_facts: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        places_of_written_paths(&mut absolute_facts, vec![absolute]).expect("the place read"),
        vec![WrittenPlace::Inside(b"out/a.txt".to_vec())]
    );
    // A word naming a directory through `.` or `..`, the worktree's own top and no name at all are refused.
    for word in [
        b".".as_slice(),
        b"..".as_slice(),
        b"".as_slice(),
        b"/".as_slice(),
        b"sub/..".as_slice(),
    ] {
        let mut directory_facts: GitFacts = facts_for(repo.as_path());
        assert!(
            places_of_written_paths(&mut directory_facts, vec![word.to_vec()]).is_err(),
            "{}",
            String::from_utf8_lossy(word)
        );
    }
    remove(repo.parent().expect("the fixture's directory"));
}

/// What:
///  A repository with no worktree of its own places no path,
///  and says so.
/// Why:
///  Every place is below a worktree or compared with its top,
///  and a bare repository has neither.
#[test]
fn a_repository_with_no_worktree_places_nothing() {
    let root: PathBuf = fixture("written-places-bare");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let bare: PathBuf = root.join("bare");
    git(
        root.as_path(),
        &[
            "clone",
            "--quiet",
            "--bare",
            repo.to_str().expect("the repository's path"),
            bare.to_str().expect("the bare repository's path"),
        ],
    );
    let mut facts: GitFacts = facts_for(bare.as_path());
    let refused: String = places_of_written_paths(&mut facts, vec![b"a.txt".to_vec()])
        .expect_err("a bare repository has no worktree");
    assert!(refused.contains("no worktree"), "{refused}");
    remove(root.as_path());
}

/// What:
///  The entries standing at an outside place or on the way to it are named,
///  a missing place and a directory answer nothing,
///  and a place below a regular file names the file.
/// Why:
///  Git creates the directories a place needs,
///  and a file standing where one must go is removed to make it;
///  a place that stands nowhere loses nothing.
#[test]
fn the_entries_on_the_way_to_an_outside_place_are_named() {
    let (_root, repo, outside): (PathBuf, PathBuf, PathBuf) =
        a_repository_with_links_and_an_outside_folder("written-places-outside");
    let resolved_outside: PathBuf = resolve_as_far_as_it_exists(outside.as_path());
    let person: PathBuf = resolved_outside.join("person.txt");
    let absent: PathBuf = resolved_outside.join("absent.txt");
    let below_a_file: PathBuf = person.join("child.txt");
    let named: Vec<String> = standing_outside_entries(&[
        person.clone(),
        absent.clone(),
        resolved_outside.clone(),
        below_a_file,
    ])
    .expect("the look answered")
    .into_iter()
    .map(|entry| return entry.shown)
    .collect();
    assert_eq!(
        named,
        vec![person.display().to_string()],
        "only the file standing there and the file on the way were named"
    );
    let nothing: Vec<String> = standing_outside_entries(&[absent, resolved_outside])
        .expect("the look answered")
        .into_iter()
        .map(|entry| return entry.shown)
        .collect();
    assert!(nothing.is_empty(), "{nothing:?}");
    remove(repo.parent().expect("the fixture's directory"));
}
