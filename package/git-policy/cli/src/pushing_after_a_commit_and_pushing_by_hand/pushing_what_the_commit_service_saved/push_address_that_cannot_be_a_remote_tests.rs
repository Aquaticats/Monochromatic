//! Controls for the reading that ends a plan for an address this release asks no later try of:
//! the shape of each address Git can be given,
//! the refusal Git's own words are read from,
//! the line the journal keeps when a plan ends for one,
//! and the link below the worktree whose target is absent,
//! which the shape alone reads as a place on this filesystem.
//! Why:
//!   The reading is what ends a retry plan and what keeps one,
//! so each arm of it is asserted here beside the words it reads,
//! and a release that words Git's refusal differently is shown to end no plan.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use std::path::{
    Path,
    PathBuf,
};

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
fn a_path_that_is_not_there() -> String {
    return format!(
        "fatal: '{}' does not appear to be a git repository\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n",
        control_home("x", "backup.git")
    );
}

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
        a_path_that_is_not_there().as_str(),
        control_home("x", "backup.git")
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
        PathBuf::from(control_home("x", "clone")).as_path(),
        "DISABLED",
        A_NAME_THAT_HOLDS_NO_REPOSITORY,
    );
    for said in [
        "refs/heads/main",
        "0123456789abcdef0123456789abcdef01234567",
        control_home("x", "clone"),
        "`DISABLED`",
        PROOF_WORDS,
        "'DISABLED' does not appear to be a git repository",
    ] {
        assert!(line.contains(said), "{said} in {line}");
    }
}

//region A link below the worktree, whose target is not there

/// What:
///  The address the controls below plant as a symbolic link below the worktree:
///  one segment,
///  with no colon before a slash,
///  no leading `/` or `~` and no `..`.
/// Why:
///  A name of that shape is the one shape this reading ends a plan for,
/// which is what makes a link among those names the state the finding is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LINK_BELOW_THE_WORKTREE = 'backup.git';
/// ```
const A_LINK_BELOW_THE_WORKTREE: &str = "backup.git";

/// What:
///  An address below a directory in the worktree that holds nothing at all,
///  which is what a mount point looks like while its drive is not mounted.
/// Why:
///   The finding names a mount point inside the worktree whose target is absent beside a link whose target is,
/// and this is the text of the second half's address:
/// one name below the worktree that is not there,
/// under a place that may still be filled by a drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PATH_BELOW_A_MOUNT_POINT = 'drive/repo.git';
/// ```
const A_PATH_BELOW_A_MOUNT_POINT: &str = "drive/repo.git";

/// What:
///  The directory `A_PATH_BELOW_A_MOUNT_POINT` is below,
///  left empty the way a mount point is while its drive is away.
/// Why:
///   Nothing but the emptiness tells it from an ordinary directory carrying the repository's history,
/// and emptiness is the one state the proof reads as waiting for a drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_MOUNT_POINT_WITHOUT_ITS_DRIVE = 'drive';
/// ```
const A_MOUNT_POINT_WITHOUT_ITS_DRIVE: &str = "drive";

/// What:
///  The commit the record of a failed push below is written for,
///  in the full name the record keeps.
/// Why:
///   A record's file is named for its commit,
/// so the words a person reads need one,
/// and nothing of this control reaches a real repository's history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_COMMIT_OF_THE_CONTROL = '0123456789abcdef0123456789abcdef01234567';
/// ```
const A_COMMIT_OF_THE_CONTROL: &str = "0123456789abcdef0123456789abcdef01234567";

/// What:
///  The claims a plan's end has been worded with,
///  each of which a link below the worktree makes false.
/// Why:
///   The reading asks the shape of the address's text and Git's refusal,
/// and it follows no link and reads no mount table,
/// so a drive mounted at that name,
/// or at what the link points to,
/// still puts a repository where Git found none;
/// a sentence saying nothing can change what was found promises what neither the reading nor the filesystem keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLAIMS_A_WAIT_COULD_BEAT = ['no wait can change', 'no later try can reach', ...];
/// ```
const CLAIMS_A_WAIT_COULD_BEAT: &[&str] = &[
    "no wait can change",
    "No wait and no retry can change",
    "no later try can reach",
    "can never take a push",
    "no try of it can land",
];

/// What:
///  The push's Git for a fixture repository:
///  this machine's real Git,
///  the repository as the directory the push runs in,
///  and an environment that names none of the account's settings.
/// Why:
///   The question below is asked of a real Git and a real link,
/// and the account's own configuration could name another destination than the fixture's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const git = { realGit: '/usr/bin/git', cwd: repo, environment: [['PATH', '/usr/bin:/bin'], ...], lfs: false };
/// ```
fn push_git_in(repository: &Path) -> PushGit {
    let mut environment: Vec<(OsString, OsString)> = [
        ("PATH", "/usr/bin:/bin"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ("GIT_AUTHOR_NAME", "Fixture"),
        ("GIT_AUTHOR_EMAIL", "fixture@example.invalid"),
        ("GIT_COMMITTER_NAME", "Fixture"),
        ("GIT_COMMITTER_EMAIL", "fixture@example.invalid"),
    ]
    .iter()
    .map(|(name, value)| {
        return (OsString::from(name), OsString::from(value));
    })
    .collect();
    // The fixture's own home: a child that writes a scratch file writes it beside the fixtures.
    environment.extend(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::scratch_environment());
    return PushGit {
        global_prefix: Vec::new(),
        real_git: PathBuf::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT),
        cwd: repository.to_path_buf(),
        environment,
        lfs: false,
    };
}

/// What:
///  A clone in a fixture whose push address is `address`,
///  which its own configuration holds as the text it is.
/// Why:
///   Every control below plants the address in the clone's configuration,
/// because the address read here is the one Git's own push uses,
/// and the two branch settings are written by hand because the push that would set them is the one that fails:
/// they are the entries `git push --set-upstream` writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = aCloneWhosePushAddressIs(root, 'backup.git');
/// ```
fn a_clone_whose_push_address_is(
    root: &Path,
    address: &str,
) -> PathBuf {
    let repo: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root, "repo");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            "https://example.invalid/backup.git",
        ],
    );
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["remote", "set-url", "--push", "origin", address],
    );
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["config", "branch.main.merge", "refs/heads/main"],
    );
    return repo;
}

/// What:
///  A clone whose push address is the link below its own directory,
///  and the path that link points at.
/// Why:
///   The finding's state is one address read two ways:
/// the text is a name below the worktree,
/// and what it names is on a filesystem the worktree is not on,
/// which is what the reading does not look at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { repo, target } = aCloneWhosePushAddressIsTheLink(fixture('...'));
/// ```
fn a_clone_whose_push_address_is_the_link(root: &Path) -> (PathBuf, PathBuf) {
    let repo: PathBuf = a_clone_whose_push_address_is(root, A_LINK_BELOW_THE_WORKTREE);
    let target: PathBuf = root.join("drive").join(A_LINK_BELOW_THE_WORKTREE);
    // The link is below the worktree, and what it points at is a directory that is not there yet.
    std::os::unix::fs::symlink(target.as_path(), repo.join(A_LINK_BELOW_THE_WORKTREE))
        .expect("a link below the worktree");
    return (repo, target);
}

/// What:
///  Git's own words for a push that was refused at `address`,
///  required to be the refusal this reading is about.
/// Why:
///   The reading asks the failure's words as well as the address,
/// so an arm that pushed and met another refusal would prove nothing about this one,
/// and every arm below plants its address in the clone's own configuration so real Git words the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = refusedPushWords(repo, 'backup.git'); // "fatal: 'backup.git' does not appear to be a git repository" ...
/// ```
fn refused_push_words(
    repository: &Path,
    address: &str,
) -> String {
    let refused: std::process::Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output(
            repository,
            &["push", "origin", "refs/heads/main:refs/heads/main"],
        );
    assert!(
        !refused.status.success(),
        "a push to `{address}` was accepted: {refused:?}"
    );
    let said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert!(
        names_no_repository(said.as_str(), address),
        "the push was refused for another reason: {said}"
    );
    return said;
}

/// What:
///  The words the person reads once a plan ends for an address,
///  taken from a record of that kind and read back the way a command reads it.
/// Why:
///   The finding's own sentence reaches the person through this record,
/// so the claim is asserted on the text they are shown and never on the constant alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notice = theNoticeAPlanThatEndsLeaves(gitDir, said);
/// ```
fn the_notice_a_plan_that_ends_leaves(
    git_dir: &Path,
    said: &str,
) -> String {
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::record_no_remote_at_the_address(
        git_dir,
        "refs/heads/main",
        A_COMMIT_OF_THE_CONTROL,
        A_LINK_BELOW_THE_WORKTREE,
        said,
    )
    .expect("the record of a push that ended");
    return crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures(git_dir),
    )
    .join("\n");
}

/// What:
///  A push address that is a link below the worktree,
///  whose target is not there,
///  keeps the retries a later mount of that drive would serve;
///  and the same address takes the next push once a repository stands where the link points.
/// Why:
///   This is the state the finding names.
/// Git words that refusal exactly as it words one for a word that is not an address,
/// so only the address's own place tells them apart,
/// and nothing there is read:
/// the link's own entry is a symbolic link,
/// which may point at a drive that is not mounted.
///  The second half is the measurement the first half rests on:
/// nothing about the address changed between the two pushes,
/// and a repository at what the link points at was enough for the same address to deliver,
/// so the retry a later mount would serve is a retry this reading has to keep.
///  The owner's decision of 2026-11-13 keeps the retries of an address that might come back and names an unmounted
/// drive,
/// and this is what an unmounted drive behind a name below the worktree looks like (issue 6806).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = refusedPushWords(repo);
/// const proof = await provedAwaiting(git, 'refs/heads/main', said); // undefined: the plan keeps its retry
/// git(root, ['init', '--bare', target]);
/// git(repo, ['push', 'origin', 'main']); // the same address delivers
/// ```
#[test]
fn a_link_below_the_worktree_whose_target_is_absent_keeps_the_retries_a_later_mount_would_serve() {
    let root: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("push-address-that-is-a-link");
    let (repo, target): (PathBuf, PathBuf) = a_clone_whose_push_address_is_the_link(root.as_path());
    assert_eq!(
        shape_of(A_LINK_BELOW_THE_WORKTREE),
        AddressShape::BelowTheWorktree,
        "the text of the address is a name below the worktree"
    );
    let said: String = refused_push_words(repo.as_path(), A_LINK_BELOW_THE_WORKTREE);
    let git: PushGit = push_git_in(repo.as_path());
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of this thread");
    let proof: Option<CannotBeARemote> =
        runtime.block_on(proved_awaiting(&git, "refs/heads/main", said.as_str()));
    assert_eq!(
        proof, None,
        "a link below the worktree may point at a drive that is not mounted, so the plan keeps its retry"
    );
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        root.as_path(),
        &[
            "init",
            "--bare",
            "--quiet",
            target.to_str().expect("a root that is text"),
        ],
    );
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["push", "origin", "refs/heads/main:refs/heads/main"],
    );
    let delivered: String = std::fs::read_to_string(target.join("refs").join("heads").join("main"))
        .expect("the branch the same address delivered")
        .trim()
        .to_owned();
    assert_eq!(
        delivered,
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(repo.as_path(), &["rev-parse", "HEAD"]),
        "the address that kept its retry delivered once a repository stood where the link points"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  The words a plan's end is said with,
///  to the person and in the journal,
///  claim nothing a wait could beat,
///  and name the two facts the reading asked.
/// Why:
///   The reading asks the shape of the address and Git's refusal and nothing else,
/// so a sentence that nothing can change what it found is false for a link below the worktree that a drive brings back,
/// and the words must say what was read instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const words of [PROOF_WORDS, journalLine(...), theNoticeAPlanThatEndsLeaves(...)]) {
///   expect(CLAIMS_A_WAIT_COULD_BEAT.some((claim) => words.includes(claim))).toBe(false);
/// }
/// ```
#[test]
fn the_words_of_a_plan_that_ends_claim_no_more_than_the_reading_asked() {
    let journal: String = journal_line(
        "refs/heads/main",
        A_COMMIT_OF_THE_CONTROL,
        PathBuf::from(control_home("x", "clone")).as_path(),
        A_LINK_BELOW_THE_WORKTREE,
        A_NAME_THAT_HOLDS_NO_REPOSITORY,
    );
    let root: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("push-address-words-of-an-end");
    let git_dir: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "repo")
            .join(".git");
    let notice: String =
        the_notice_a_plan_that_ends_leaves(git_dir.as_path(), A_NAME_THAT_HOLDS_NO_REPOSITORY);
    for words in [PROOF_WORDS, journal.as_str(), notice.as_str()] {
        for claim in CLAIMS_A_WAIT_COULD_BEAT {
            assert!(
                !words.contains(claim),
                "{claim} is a promise a drive mounted at the address breaks: {words}"
            );
        }
    }
    for said in ["name below", "does not appear to be a git repository"] {
        assert!(journal.contains(said), "{said} in {journal}");
        assert!(notice.contains(said), "{said} in {notice}");
    }
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A push address below a directory that holds nothing,
///  which is what a mount point looks like while its drive is not mounted,
///  keeps its retry:
///  the directory the push would find its repository in may be filled by a drive that comes back.
/// Why:
///   The finding names this half beside the link,
/// and nothing about the address's text says whether the directory it runs through is empty,
/// so a reading of the shape alone ends the plan of a repository a drive would bring back.
///  The refusal is real Git's own for the same address,
/// so the arm differs from the link's in the filesystem and in nothing in the words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = aCloneWhosePushAddressIs(root, A_PATH_BELOW_A_MOUNT_POINT);
/// mkdir(join(repo, A_MOUNT_POINT_WITHOUT_ITS_DRIVE));
/// expect(await provedAwaiting(git, 'refs/heads/main', refusedPushWords(repo, address))).toBeUndefined();
/// ```
#[test]
fn a_mount_point_whose_drive_is_away_keeps_the_retries() {
    let root: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("push-address-at-a-mount-point");
    let repo: PathBuf = a_clone_whose_push_address_is(root.as_path(), A_PATH_BELOW_A_MOUNT_POINT);
    // The empty directory is the mount point, and its drive is not mounted.
    std::fs::create_dir(repo.join(A_MOUNT_POINT_WITHOUT_ITS_DRIVE))
        .expect("a directory holding nothing below the worktree");
    let said: String = refused_push_words(repo.as_path(), A_PATH_BELOW_A_MOUNT_POINT);
    let git: PushGit = push_git_in(repo.as_path());
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of this thread");
    let proof: Option<CannotBeARemote> =
        runtime.block_on(proved_awaiting(&git, "refs/heads/main", said.as_str()));
    assert_eq!(
        proof, None,
        "a directory holding nothing may be a mount point waiting for its drive, so the plan keeps its retry"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A push address that is a name below the worktree and no repository anywhere near the place it names
///  still ends its plan,
///  so the retry the owner's decision of 2026-11-13 asks the service to stop is still stopped.
/// Why:
///   The reading now asks the filesystem as well as the shape,
/// and a reading that kept every retry would put the service back where issue 6320 found it:
/// one try every pause,
/// doubling to 600 s with no end,
/// for a word rule `APQ` of `AGENTS.md` plants on purpose.
///  This is that one arm held still while the two above are kept,
/// and it is the arm a reading that answered nothing at all would fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = aCloneWhosePushAddressIs(root, 'DISABLED');
/// expect(await provedAwaiting(git, 'refs/heads/main', refusedPushWords(repo, 'DISABLED'))).toBeDefined();
/// ```
#[test]
fn a_name_whose_place_the_filesystem_proves_still_ends_the_plan() {
    const A_WORD_WHERE_AN_ADDRESS_BELONGS: &str = "DISABLED";
    let root: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("push-address-the-filesystem-proves");
    let repo: PathBuf =
        a_clone_whose_push_address_is(root.as_path(), A_WORD_WHERE_AN_ADDRESS_BELONGS);
    let said: String = refused_push_words(repo.as_path(), A_WORD_WHERE_AN_ADDRESS_BELONGS);
    let git: PushGit = push_git_in(repo.as_path());
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of this thread");
    let proof: Option<CannotBeARemote> =
        runtime.block_on(proved_awaiting(&git, "refs/heads/main", said.as_str()));
    assert_eq!(
        proof.map(|found| {
            return String::from(found.address());
        }),
        Some(String::from(A_WORD_WHERE_AN_ADDRESS_BELONGS)),
        "a name below the worktree, whose place the filesystem proves holds nothing, ends its plan"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

//endregion
