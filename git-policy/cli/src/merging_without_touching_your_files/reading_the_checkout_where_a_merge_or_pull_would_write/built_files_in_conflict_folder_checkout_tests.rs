//! What:
//!  Controls of the built-file folder checkout's path splitting.
//! Why:
//!  Every path must go to exactly one worker,
//!  in its original order and with its NUL terminator preserved.

use super::{
    checkout_tree,
    create_parent_directories,
    split_tree_paths,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::{
    GitReply,
    GitRunner,
};
use std::future::Future;
use std::path::{
    Path,
    PathBuf,
};
use std::pin::Pin;

struct CheckingRunner {
    root: PathBuf,
}

impl GitRunner for CheckingRunner {
    fn run<'a>(
        &'a self,
        arguments: &'a [&'a str],
        _input: Option<&'a [u8]>,
        _index_file: Option<&'a Path>,
    ) -> Pin<Box<dyn Future<Output = Result<GitReply, String>> + Send + 'a>> {
        return Box::pin(async move {
            if arguments.first() == Some(&"read-tree") {
                return Ok(GitReply {
                    code: Some(0),
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                });
            }
            if arguments.first() == Some(&"ls-tree") {
                return Ok(GitReply {
                    code: Some(0),
                    stdout: b"a/b/c\0a/d\0".to_vec(),
                    stderr: Vec::new(),
                });
            }
            if !self.root.join("a").is_dir() {
                return Err(String::from(
                    "a checkout-index worker saw no parent directory a",
                ));
            }
            return Ok(GitReply {
                code: Some(0),
                stdout: Vec::new(),
                stderr: Vec::new(),
            });
        });
    }
}

#[test]
fn parent_directories_exist_before_any_checkout_worker_starts() {
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("built-files-folder-checkout-parents-before-workers");
    let folder = root.join("folder");
    let state = root.join("state");
    let index = root.join("index");
    std::fs::create_dir_all(folder.as_path()).expect("folder");
    std::fs::write(index.as_path(), b"index").expect("index");
    let runner = CheckingRunner {
        root: folder.clone(),
    };
    let result = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        checkout_tree(
            &runner as &dyn GitRunner,
            "tree",
            folder.as_path(),
            index.as_path(),
            state.as_path(),
        ),
    )
    .expect("runtime");
    result.expect("every worker finds its parent directory already made");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

#[test]
fn every_tree_path_lands_in_one_chunk_in_order() {
    let paths: &[u8] = b"a\0b\0c\0d\0e\0";
    let chunks: Vec<Vec<u8>> = split_tree_paths(paths, 4);
    let joined: Vec<u8> = chunks.concat();
    assert_eq!(joined.as_slice(), paths);
    assert_eq!(chunks.len(), 4);
    assert!(
        chunks.iter().all(|chunk| return !chunk.is_empty()),
        "every worker gets some of five paths: {chunks:?}"
    );
}

#[test]
fn paths_with_spaces_and_line_breaks_keep_their_bytes() {
    let paths: &[u8] = b"a path\0line\nbreak\0";
    let chunks: Vec<Vec<u8>> = split_tree_paths(paths, 4);
    assert_eq!(chunks.concat().as_slice(), paths);
}

#[test]
fn an_empty_tree_gives_each_worker_no_paths() {
    let chunks: Vec<Vec<u8>> = split_tree_paths(&[], 4);
    assert_eq!(chunks.len(), 4);
    assert!(chunks.iter().all(Vec::is_empty));
}

#[test]
fn every_parent_directory_is_made_once_before_the_checkout_workers() {
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("built-files-folder-checkout-directories");
    let paths: &[u8] = b"a/b/c\0a/d\0top\0";
    create_parent_directories(root.as_path(), paths).expect("parents made");
    assert!(root.join("a/b").is_dir(), "the nested parent exists");
    assert!(root.join("a").is_dir(), "the shared parent exists");
    assert!(!root.join("top").exists(), "a root file makes no directory");
    create_parent_directories(root.as_path(), paths).expect("second call is no-op");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
