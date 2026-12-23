//! What:
//!  Whether a worktree's full commit hash is already held by its remote.
//! Why:
//!  The remote is asked with a promptless `git ls-remote`:
//!  a failed query is an unanswered remote,
//!  which the archive push answers;
//!  a successful query proves the commit with a ref at it or with a remote-tracking ref
//!  or tag the remote still lists that contains it.
//!  Local branches never prove publication.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await isPublishedAtRemoteOf({ root, remote, commit, shas });
//! ```

/// Import full-hash recognition for ref lines and commit answers.
use crate::rented_commit_address::is_full_commit_hash_of;
/// Import the refusal type raised when the worktree names no full commit.
use crate::rented_commit_error::RentedMachineError;
/// Import the Git query seam and its outcome record.
use crate::rented_commit_git_query::GitQueries;
/// Import the record one Git query answers with,
/// its exit status and its printed standard output.
/// What:
///     `GitQueryOutcome` is what a `GitQueries` implementation hands back for one command.
///     Its sibling a bare `String` would lose the status that separates a failed query from an empty answer.
/// Why:
///     every read here decides on the status first,
///     because a nonzero `ls-remote` is an unanswered remote and not an empty ref list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitQueryOutcome = { status: number; stdout: string };
/// ```
use crate::rented_commit_git_query::GitQueryOutcome;
/// Import the ordered set that keeps one copy of each remote-listed sha.
/// What:
///     `BTreeSet` is Rust's ordered set of owned strings;
/// its sibling `HashSet` has no stable order.
/// Why:
///     duplicate ref lines collapse to one sha and fixtures compare the answer as a sorted list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shas = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// What one `git ls-remote` answer said about the remote's refs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemoteRefsAnswer = { kind: 'read'; shas: ReadonlySet<string> } | { kind: 'unanswered' };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteRefsAnswer {
    /// The remote answered with every full hash its refs printed.
    Read {
        /// What:
        ///     `shas` is the owned ordered set of full hashes the answer printed.
        ///     Its sibling `Vec<String>` would keep duplicate ref lines.
        /// Why:
        ///     publication asks membership only.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// shas: ReadonlySet<string>;
        /// ```
        shas: BTreeSet<String>,
    },
    /// The remote did not answer,
    /// which is what the archive path answers.
    Unanswered,
}

/// The worktree's full commit hash,
/// checked to be a full hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await headCommitOf({ root });
/// ```
pub fn head_commit_of<G: GitQueries + ?Sized>(
    git: &G,
    root: &str,
) -> Result<String, RentedMachineError> {
    // What: `query` asks Git for the commit that HEAD names.
    // Why:  `--verify` rejects a symbolic name that does not resolve to a commit object.
    let outcome: GitQueryOutcome =
        git.query(root, &["rev-parse", "--verify", "HEAD^{commit}"]);
    if outcome.status != 0 {
        // What: `format!` builds the exact refusal sentence with the worktree and exit status.
        // Why:  a caller can act on the named worktree and command.
        return Err(RentedMachineError::new(format!(
            "the worktree at '{root}' names no commit that can be fetched: git rev-parse HEAD exited {}",
            outcome.status
        )));
    }
    // What: `trim` borrows the printed hash without surrounding whitespace.
    // Why:  Git prints the hash with a trailing newline.
    let commit: &str = outcome.stdout.trim();
    if !is_full_commit_hash_of(commit) {
        return Err(RentedMachineError::new(format!(
            "the worktree at '{root}' answered '{commit}' for its commit, which is not a full hash"
        )));
    }
    // What: `to_string` allocates the verified hash text into the owned answer.
    // Why:  the outcome buffer is dropped when this function returns.
    return Ok(commit.to_string());
}

/// The first whitespace-separated word of one `git ls-remote` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = line.trim();
/// const at = [...trimmed].findIndex((c) => c <= ' ' || c === '\t');
/// return at === -1 ? trimmed : trimmed.slice(0, at);
/// ```
fn first_word_of(line: &str) -> &str {
    let trimmed: &str = line.trim();
    for (index, character) in trimmed.char_indices() {
        if character <= ' ' || character == '\t' {
            return &trimmed[..index];
        }
    }
    return trimmed;
}

/// Ask the remote for its refs with a promptless `git ls-remote`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await remoteRefsOf({ root, remote });
/// ```
pub fn remote_refs_of<G: GitQueries + ?Sized>(
    git: &G,
    root: &str,
    remote: &str,
) -> RemoteRefsAnswer {
    // What: `query` runs `ls-remote --refs` against the named remote.
    // Why:  a nonzero status is an unanswered remote, not an empty ref list.
    let outcome: GitQueryOutcome = git.query(root, &["ls-remote", "--refs", remote]);
    if outcome.status != 0 {
        return RemoteRefsAnswer::Unanswered;
    }
    // What: `BTreeSet::new` makes an empty ordered set of remote hashes.
    // Why:  every full hash line is added once.
    let mut shas: BTreeSet<String> = BTreeSet::new();
    for line in outcome.stdout.split('\n') {
        let sha: &str = first_word_of(line);
        if is_full_commit_hash_of(sha) {
            // What: `to_string` allocates the word into the owned set and `insert` stores it.
            // Why:  the split line borrows the outcome buffer that is dropped later.
            shas.insert(sha.to_string());
        }
    }
    return RemoteRefsAnswer::Read {
        shas,
    };
}

/// Whether the remote's answered refs prove the commit is published.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await isPublishedAtRemoteOf({ root, remote, commit, shas });
/// ```
pub fn is_published_at_remote_of<G: GitQueries + ?Sized>(
    git: &G,
    root: &str,
    remote: &str,
    commit: &str,
    shas: &BTreeSet<String>,
) -> bool {
    if shas.contains(commit) {
        return true;
    }
    // What: `format!` builds the remote-tracking ref prefix Git is asked about.
    // Why:  only remote-tracking refs and tags may prove publication, never local branches.
    let remote_refs: String = format!("refs/remotes/{remote}");
    // What: `query` lists ref tips that contain the commit in the remote-tracking refs and tags.
    // Why:  a remote branch tip that is a descendant still proves the commit reached the remote.
    let outcome: GitQueryOutcome = git.query(
        root,
        &[
            "for-each-ref",
            "--contains",
            commit,
            "--format=%(objectname)",
            remote_refs.as_str(),
            "refs/tags",
        ],
    );
    if outcome.status != 0 {
        return false;
    }
    for line in outcome.stdout.split('\n') {
        let trimmed: &str = line.trim();
        if shas.contains(trimmed) {
            return true;
        }
    }
    return false;
}
