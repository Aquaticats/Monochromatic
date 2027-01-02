//! What:
//!     Takes the lock text a caller already asked Git for
//!     and says whether `main` holds a lock there.
//! Why:
//!     A bake's image outlives the checkout that started it,
//!     so a bake reads what `main` names when it runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { lockText } = await toolchainLockOnMain({ rl, root });
//! // lockText is the lock on main, or undefined when main holds none there.
//! ```

/// What:
///     The lock text on `main` when the caller's `git show` succeeded,
///     and nothing (`None`) when it did not.
/// Why:
///     A folder in no repository,
///     a branch named differently,
///     or `main` without a lock there all fall back to the checkout's own lock.
///
/// Gotcha:
///     `git_exit_was_zero` is whether Git exited with status 0 for
///     `git show refs/heads/main:./chromapm.lock.json` in the checkout folder;
///     `git_stdout` is what Git printed,
///     borrowed from the caller's own text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await gitQueryOf({ args: ['show', `refs/heads/main:./${TOOLCHAIN_LOCK_FILE_NAME}`], root });
/// return answer.status === 0 ? { lockText: answer.stdout } : {};
/// ```
pub fn lock_text_on_main(
    git_exit_was_zero: bool,
    git_stdout: &str,
) -> Option<&str> {
    // What:     `if git_exit_was_zero { Some(git_stdout) } else { None }`
    //           wraps the text in the present variant or answers the absent one.
    // Why:      "No lock on main" is an ordinary answer here, not an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer.status === 0 ? { lockText: answer.stdout } : {};
    // ```
    return if git_exit_was_zero {
        Some(git_stdout)
    } else {
        None
    };
}
