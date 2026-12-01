//! Controls for the reading that tells an address no try can reach from one that may come back:
//! the shape of each address Git can be given,
//! the refusal Git's own words are read from,
//! and the line the journal keeps when a plan ends for one.
//! Why:
//!   The reading is what ends a retry plan and what keeps one,
//! so each arm of it is asserted here beside the words it reads,
//! and a release that words Git's refusal differently is shown to end no plan.

use super::*;
use std::path::PathBuf;

/// What:
///  The words of the arm that ends a plan,
///  word for word,
///  as Git 2.56.1 printed them in this run's own measurement.
/// Why:
///   A string that stands for another program's output is copied from a real capture,
/// and this is the one this reading is built on
/// (`arm-a-bare-word-that-is-not-an-address.log` of the run's kept report).
const A_NAME_THAT_HOLDS_NO_REPOSITORY: &str = "fatal: 'DISABLED' does not appear to be a git repository\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n";

/// What:
///  The words of the arm that keeps its retries,
///  word for word,
///  from the same measurement:
///  a path from the root of the filesystem that is not there.
/// Why:
///   This is the state an unmounted drive leaves,
/// and Git words it exactly as it words a name below the worktree:
/// the words alone cannot tell the two apart,
/// which is why the shape of the address is read as well.
const A_PATH_THAT_IS_NOT_THERE: &str = "fatal: '/home/x/backup.git' does not appear to be a git repository\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n";

/// What:
///  The words of a stall,
///  which names no address at all,
///  from the retry's own record of a push that showed nothing.
/// Why:
///   A failure that can pass must end no plan even where the push's address is one this reading refuses,
/// so the absence of Git's refusal in these words is what keeps the plan.
const A_STALL: &str = "monochromatic-git-policy-cli: git push made no progress for 30 seconds and was stopped (limit=stall, bytes_moved=0, elapsed_seconds=30)";

/// What:
///  A name below the worktree is the one shape no drive and no host can answer,
///  and every other shape is kept for a later try.
/// Why:
///   This is the decision the retry rests on:
/// a URL and a path from the root may come back (the owner's decision of 2026-11-13 names an unmounted drive and a
/// host that is down),
///  and a `..` can leave the filesystem the worktree is on.
#[test]
fn only_a_name_below_the_worktree_ends_a_plan() {
    assert_eq!(shape_of("DISABLED"), AddressShape::BelowTheWorktree);
    assert_eq!(shape_of("not-a-remote"), AddressShape::BelowTheWorktree);
    assert_eq!(shape_of("./DISABLED"), AddressShape::BelowTheWorktree);
    assert_eq!(
        shape_of("sub/dir/backup.git"),
        AddressShape::BelowTheWorktree
    );
    for kept in [
        "https://github.com/example/repo",
        "ssh://git@example.invalid/repo.git",
        "git@example.invalid:repo.git",
        "example.invalid:repo.git",
        "file:///media/drive/repo.git",
        "ext::sh -c something",
        "/media/drive/repo.git",
        "~/backup.git",
        "../backup.git",
        "sub/../../backup.git",
    ] {
        assert_ne!(
            shape_of(kept),
            AddressShape::BelowTheWorktree,
            "{kept} would end a plan"
        );
    }
}

/// What:
///  Git's refusal is read as being about the address it names,
///  and never as being about another address,
///  nor as a failure that can pass.
/// Why:
///   A reading that took any refusal would end a plan for a push that failed for another reason,
/// and a reading that took a refusal about another address would end the wrong branch's plan.
#[test]
fn the_refusal_is_read_only_for_the_address_it_names() {
    assert!(names_no_repository(
        A_NAME_THAT_HOLDS_NO_REPOSITORY,
        "DISABLED"
    ));
    assert!(names_no_repository(
        A_PATH_THAT_IS_NOT_THERE,
        "/home/x/backup.git"
    ));
    assert!(
        !names_no_repository(A_NAME_THAT_HOLDS_NO_REPOSITORY, "not-a-remote"),
        "a refusal about another address answered for this one"
    );
    assert!(
        !names_no_repository(A_STALL, "DISABLED"),
        "a stall ended a plan"
    );
    assert!(
        !names_no_repository("", "DISABLED"),
        "a push that printed nothing ended a plan"
    );
}

/// What:
///  The line the journal keeps names the branch,
///  the commit,
///  the address,
///  the proof,
///  and Git's own cause.
/// Why:
///   A person reading the journal has to tell this end from a repository that is gone and from a retry that is still
/// running,
/// and the line is the only place the address and the reason stand together.
#[test]
fn the_journal_line_names_the_address_the_proof_and_the_cause() {
    let line: String = journal_line(
        "refs/heads/main",
        "0123456789abcdef0123456789abcdef01234567",
        PathBuf::from("/home/x/clone").as_path(),
        "DISABLED",
        A_NAME_THAT_HOLDS_NO_REPOSITORY,
    );
    for said in [
        "refs/heads/main",
        "0123456789abcdef0123456789abcdef01234567",
        "/home/x/clone",
        "`DISABLED`",
        PROOF_WORDS,
        "'DISABLED' does not appear to be a git repository",
    ] {
        assert!(line.contains(said), "{said} in {line}");
    }
}
