//! What:
//!  Tests for the path resolution the client sends to its server.
//! Why:
//!  A relative path has to cross the socket absolute,
//! and a current directory that cannot be read must surface as a usage error rather than reach the server unresolved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('absolutePath', () => { it('refuses a relative path when current_dir failed', () => {}); });
//! ```

/// Imports the helper under test.
use crate::commands_client::absolute_path_against;
/// Imports `io` from `std`.
use std::io;
/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// A relative path with an unreadable current directory is a usage error naming the path.
#[test]
fn a_relative_path_without_a_current_directory_is_a_usage_error() {
    let error = absolute_path_against(
        Path::new("user.config.jsonc"),
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "the directory was removed",
        )),
    )
    .expect_err("the current directory failed");
    assert_eq!(error.code, "usage-error");
    assert!(error.message.contains("user.config.jsonc"), "{error:?}");
    assert!(
        error.message.contains("current directory"),
        "{error:?}"
    );
}

/// A relative path joins a readable current directory,
/// and an absolute path is returned unchanged even when the directory cannot be read.
#[test]
fn a_relative_path_joins_the_current_directory_and_an_absolute_path_stays() {
    let joined = absolute_path_against(
        Path::new("user.config.jsonc"),
        Ok(PathBuf::from("/client")),
    )
    .expect("the current directory was read");
    assert_eq!(joined, PathBuf::from("/client/user.config.jsonc"));
    let unchanged = absolute_path_against(
        Path::new("/absolute/user.config.jsonc"),
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "the directory was removed",
        )),
    )
    .expect("an absolute path needs no current directory");
    assert_eq!(
        unchanged,
        PathBuf::from("/absolute/user.config.jsonc")
    );
}
