//! What:
//!  The POSIX path helpers of this package against the answers Node.js v26.15.1 gives.
//! Why:
//!  The helpers reproduce `node:path`,
//!  and five of them dropped a trailing slash that Node keeps.
//!  The Node run is the one recorded in `package/fs-path/core-rust/README.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(join('/logs', 'x/')).toBe('/logs/x/');
//! ```

use monochromatic_empty_home as _;

/// What:
///  `guest_script_host_paths::join_posix` joins host log paths with Node's rules.
/// Why:
///  The guest script's host paths use `node:path.join`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths;

/// What:
///  `source_move_index_files_and_paths` carries the index group's path helpers.
/// Why:
///  Its join and normalize functions must keep Node's trailing slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, normalize } from 'node:path';
/// ```
use git_policy_cli_container_tests::source_move_index_files_and_paths;

/// What:
///  `source_move_model_node_paths::node_join` joins the move model's path parts.
/// Why:
///  The move model reproduces `node:path.join`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::source_move_model_node_paths;

/// What:
///  `source_move_path_paths::join_path` joins the path rewrite helpers' two paths.
/// Why:
///  The path rewrites reproduce `node:path.join`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::source_move_path_paths;

/// What:
///  The host log path join keeps the trailing slash Node's `path.posix.join('/logs', 'x/')` keeps.
/// Why:
///  Node.js v26.15.1 answers `/logs/x/`,
///  and the old copy dropped the trailing slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(joinPosix(['a', 'b/'])).toBe('a/b/');
/// ```
#[test]
fn node_posix_path_answers_guest_script_host_paths_join_posix_keeps_the_trailing_slash_node_keeps()
{
    // Node.js v26.15.1: path.posix.join('a', 'b/') is 'a/b/'.
    assert_eq!(
        guest_script_host_paths::join_posix(&[String::from("a"), String::from("b/")]),
        "a/b/"
    );
}

/// What:
///  The index group's normalize keeps the trailing slash Node's `path.posix.normalize('a//b/')` keeps.
/// Why:
///  Node.js v26.15.1 answers `a/b/`,
///  and the old copy dropped the trailing slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(normalizePosix('a//b/')).toBe('a/b/');
/// ```
#[test]
fn node_posix_path_answers_source_move_index_files_and_paths_normalize_posix_keeps_the_trailing_slash_node_keeps()
 {
    // Node.js v26.15.1: path.posix.normalize('a//b/') is 'a/b/'.
    assert_eq!(
        source_move_index_files_and_paths::normalize_posix("a//b/"),
        "a/b/"
    );
}

/// What:
///  The index group's join keeps the trailing slash Node's `path.posix.join('a', 'b/')` keeps.
/// Why:
///  Node.js v26.15.1 answers `a/b/`,
///  and the old copy dropped the trailing slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(joinPosix('a', ['b/'])).toBe('a/b/');
/// ```
#[test]
fn node_posix_path_answers_source_move_index_files_and_paths_join_posix_keeps_the_trailing_slash_node_keeps()
 {
    // Node.js v26.15.1: path.posix.join('a', 'b/') is 'a/b/'.
    assert_eq!(
        source_move_index_files_and_paths::join_posix("a", &["b/"]),
        "a/b/"
    );
}

/// What:
///  The move model's join keeps the trailing slash Node's `path.posix.join('a', 'b/')` keeps.
/// Why:
///  Node.js v26.15.1 answers `a/b/`,
///  and the old copy dropped the trailing slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(nodeJoin(['a', 'b/'])).toBe('a/b/');
/// ```
#[test]
fn node_posix_path_answers_source_move_model_node_paths_node_join_keeps_the_trailing_slash_node_keeps()
 {
    // Node.js v26.15.1: path.posix.join('a', 'b/') is 'a/b/'.
    assert_eq!(
        source_move_model_node_paths::node_join(&["a", "b/"]),
        "a/b/"
    );
}

/// What:
///  The path rewrite join keeps the trailing slash Node's `path.posix.join('a', 'b/')` keeps.
/// Why:
///  Node.js v26.15.1 answers `a/b/`,
///  and the old copy dropped the trailing slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(joinPath('a', 'b/')).toBe('a/b/');
/// ```
#[test]
fn node_posix_path_answers_source_move_path_paths_join_path_keeps_the_trailing_slash_node_keeps() {
    // Node.js v26.15.1: path.posix.join('a', 'b/') is 'a/b/'.
    assert_eq!(source_move_path_paths::join_path("a", "b/"), "a/b/");
}

/// What:
///  The path rewrite join treats an absolute right part as Node's `path.posix.join('a', '/b')` does.
/// Why:
///  Node.js v26.15.1 answers `a/b`,
///  and the old copy made the whole answer absolute because the right part began with `/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(joinPath('a', '/b')).toBe('a/b');
/// ```
#[test]
fn node_posix_path_answers_source_move_path_paths_join_path_follows_node_for_an_absolute_right_part()
 {
    // Node.js v26.15.1: path.posix.join('a', '/b') is 'a/b'.
    assert_eq!(source_move_path_paths::join_path("a", "/b"), "a/b");
}
