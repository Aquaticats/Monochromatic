//! Controls for the request that selects a private index.

use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;

/// The request carries the private index and object store,
/// and drops the invocation's prefix.
#[test]
fn the_request_selects_the_private_state() {
    let context: GitContext = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let request: GitRequest = indexed_request(
        &context,
        Path::new("/work"),
        &["write-tree"],
        Some(Path::new("/s/commit.index")),
        Some(Path::new("/s/objects")),
    );
    assert_eq!(request.cwd, PathBuf::from("/work"));
    assert!(request.without_prefix);
    assert_eq!(request.index, Some(PathBuf::from("/s/commit.index")));
    assert_eq!(request.object_directory, Some(PathBuf::from("/s/objects")));
}

/// Without a private index or object store the request leaves both to Git.
#[test]
fn the_request_may_select_neither() {
    let context: GitContext = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let request: GitRequest =
        indexed_request(&context, Path::new("/work"), &["status"], None, None);
    assert_eq!(request.index, None);
    assert_eq!(request.object_directory, None);
}

/// The request whose words this wrapper reads carries the locale that makes Git print them in English,
/// so the reading holds whatever language the person's shell asks for.
#[test]
fn the_request_whose_words_are_read_asks_for_english_ones() {
    let context: GitContext = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let request: GitRequest = caller_pathspec_request(
        &context,
        Path::new("/work"),
        &[std::ffi::OsString::from("add")],
        Some(Path::new("/s/commit.index")),
        None,
    );
    let locale: Vec<String> = request
        .environment
        .iter()
        .filter(|(name, _)| {
            return name == std::ffi::OsStr::new("LC_ALL");
        })
        .map(|(_, value)| {
            return value.to_string_lossy().into_owned();
        })
        .collect();
    assert_eq!(
        locale,
        vec![String::from("C")],
        "the parsed start prints English wording"
    );
}
