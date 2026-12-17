//! What:
//!  Controls of the built-file folder checkout's path splitting.
//! Why:
//!  Every path must go to exactly one worker,
//!  in its original order and with its NUL terminator preserved.

use super::split_tree_paths;

#[test]
fn every_tree_path_lands_in_one_chunk_in_order() {
    let paths: &[u8] = b"a\0b\0c\0d\0e\0";
    let chunks: Vec<Vec<u8>> = split_tree_paths(paths, 4);
    let joined: Vec<u8> = chunks.concat();
    assert_eq!(joined.as_slice(), paths);
    assert_eq!(chunks.len(), 4);
    assert!(
        chunks.iter().all(|chunk| !chunk.is_empty()),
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
