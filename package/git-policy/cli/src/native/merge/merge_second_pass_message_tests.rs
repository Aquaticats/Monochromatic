//! Controls for the block the word-level pass's lines make in a merge commit's message,
//! for the message that carries it,
//! and for the write of it into the message Git prepared.
//! One control commits through real Git for every adversarial path shape,
//! because the question is what a commit's message holds once Git has cleaned it,
//! which no assertion over a string alone answers.

use super::*;
use crate::merge_second_pass::{
    Conflict,
    INPUTS_HINT,
    Stage,
};
use crate::merge_second_pass_finish::without_conflicts_hint;
use crate::path_bytes::os_from_path_bytes;
use crate::test_support::{
    fixture,
    git,
    git_output,
    git_text,
    remove,
};
use crate::word_merge::{
    LineSpan,
    MergedPart,
};
use std::path::{
    Path,
    PathBuf,
};

/// One merged file named `path`,
/// with one part that became `text`,
/// and three stages named `one`,
/// `two` and `three`.
fn merged(
    path: &[u8],
    text: &[u8],
) -> Merged {
    return Merged {
        path: path.to_vec(),
        mode: 0o100_644,
        bytes: Vec::new(),
        parts: vec![MergedPart {
            base: LineSpan {
                first: 1,
                count: 0,
            },
            ours: LineSpan {
                first: 1,
                count: 1,
            },
            theirs: LineSpan {
                first: 1,
                count: 1,
            },
            merged: text.to_vec(),
        }],
        stages: Conflict {
            path: path.to_vec(),
            base: Some(Stage {
                mode: 0o100_644,
                oid: String::from("one"),
            }),
            ours: Some(Stage {
                mode: 0o100_644,
                oid: String::from("two"),
            }),
            theirs: Some(Stage {
                mode: 0o100_644,
                oid: String::from("three"),
            }),
        },
    };
}

/// A path shape the brief names and what Git writes for it,
/// copied from `git ls-tree -r --name-only` of the installed Git 2.56.1 on this host
/// (measured 2026-11-30,
/// `core.quotePath` on).
const QUOTED: &[(&[u8], &str)] = &[
    (b"plain.txt", "plain.txt"),
    (b"#hash-first.txt", "#hash-first.txt"),
    (b"dir\nnewline.txt", "\"dir\\nnewline.txt\""),
    (b"tab\there.txt", "\"tab\\there.txt\""),
    (b"colon: here.txt", "colon: here.txt"),
    (b"quote\"here.txt", "\"quote\\\"here.txt\""),
    (b"back\\slash.txt", "\"back\\\\slash.txt\""),
    (b"-leading-dash.txt", "-leading-dash.txt"),
    (b"trailing space ", "trailing space "),
    (b"not-utf8-\x1b.txt", "\"not-utf8-\\033.txt\""),
    (b"high-\xff.txt", "\"high-\\377.txt\""),
    (
        b"------------------------ >8 ------------------------",
        "------------------------ >8 ------------------------",
    ),
    (
        b"# ------------------------ >8 ------------------------",
        "# ------------------------ >8 ------------------------",
    ),
];

/// The block opens with the blank line that separates it from the message,
/// lists one line per part,
/// names the three inputs,
/// ends with the sentence about the blobs,
/// and is written after the message with one line feed after it.
#[test]
fn the_block_lists_every_part_and_follows_the_message_with_one_blank_line() {
    let block: String =
        part_lines_block(&[merged(b"dir/a.md", b"replacement\n")]).expect("a block");
    assert!(block.starts_with('\n'), "{block:?}");
    let lines: Vec<&str> = block.trim_start_matches('\n').split('\n').collect();
    assert_eq!(lines.len(), 2, "{block:?}");
    assert!(
        lines[0].starts_with(
            "word-level merge: dir/a.md: part 1 of 1: base no line (before line 1), ours line 1"
        ) && lines[0].ends_with("from base blob one, ours blob two, theirs blob three"),
        "{}",
        lines[0]
    );
    assert_eq!(lines[1], INPUTS_HINT, "{block:?}");
    assert!(
        !block.ends_with('\n'),
        "the caller decides the message's last line feed"
    );
    let written: Vec<u8> = message_with_the_block(b"Merge branch 'topic'\n", block.as_str());
    assert_eq!(
        String::from_utf8(written).expect("text"),
        format!("Merge branch 'topic'\n{block}\n")
    );
}

/// Every byte of a message the person gave is kept,
/// whether it ended in a line feed or not,
/// and a merge the pass did not touch makes no block at all.
#[test]
fn a_message_the_person_gave_keeps_every_byte_of_its_own() {
    let block: String = part_lines_block(&[merged(b"a.md", b"x")]).expect("a block");
    let ended: Vec<u8> = message_with_the_block(b"mine\n\nbody\n", block.as_str());
    assert!(
        ended.starts_with(b"mine\n\nbody\n\nword-level merge: a.md: part 1 of 1: "),
        "{}",
        String::from_utf8_lossy(ended.as_slice())
    );
    let unterminated: Vec<u8> = message_with_the_block(b"mine", block.as_str());
    assert!(
        unterminated.starts_with(b"mine\n\nword-level merge: a.md: part 1 of 1: "),
        "{}",
        String::from_utf8_lossy(unterminated.as_slice())
    );
    assert_eq!(
        part_lines_block(&[]),
        None,
        "a merge the pass did not touch makes no block"
    );
}

/// Each of the path shapes the brief names enters the block as the one line Git's own quoting writes,
/// with nothing a message's cleanup takes for commentary,
/// a scissors line or a second line.
#[test]
fn the_path_enters_the_message_the_way_git_writes_a_path() {
    for (path, written) in QUOTED {
        let block: String = part_lines_block(&[merged(path, b"x")]).expect("a block");
        let line: &str = block
            .trim_start_matches('\n')
            .split('\n')
            .next()
            .expect("a first line");
        assert!(
            line.starts_with(format!("word-level merge: {written}: part 1 of 1: ").as_str()),
            "{path:?}: {line}"
        );
        assert!(
            line.is_ascii() && !line.chars().any(|character| return character.is_control()),
            "{path:?}: the line is one printable line: {line:?}"
        );
    }
}

/// One conflicting merge of `path`,
/// left for the pass to settle.
fn a_merge_of_one_path(
    root: &Path,
    path: &[u8],
) -> PathBuf {
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository folder");
    let file: PathBuf = repo.join(os_from_path_bytes(path));
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(file.as_path(), b"one\ntwo\nthree\n").expect("the base text");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(repo.as_path(), &["switch", "--quiet", "--create", "topic"]);
    std::fs::write(file.as_path(), b"one\ntwo\nfour\nthree\n").expect("their text");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=theirs"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(file.as_path(), b"one\nTWO\nthree\n").expect("our text");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=ours"],
    );
    // A conflicted merge ends with a status of its own, so its output is read and its status is not required.
    let stopped: std::process::Output = git_output(repo.as_path(), &["merge", "topic"]);
    assert!(!stopped.status.success(), "the merge stops on the conflict");
    std::fs::write(file.as_path(), b"one\nTWO\nfour\nthree\n").expect("the resolution");
    git(repo.as_path(), &["add", "--all"]);
    return repo;
}

/// What a `git commit` that concludes a merge reads:
/// the message Git prepared,
/// the block after it,
/// and the hint cut,
/// with the block's line printed whole by `git show`.
/// One repository is made for each path shape,
/// because the path is the merged file's own name.
#[test]
fn a_commit_of_a_merge_carries_the_line_of_every_path_shape_whole() {
    for (path, _written) in QUOTED {
        // A name that is not UTF-8 is covered by the block control alone: this host's home is on ZFS, whose names must
        //  be UTF-8, and a write of `high-\377.txt` answers EILSEQ (measured 2026-11-30 with this control).
        if !path.is_ascii() {
            continue;
        }
        let root: PathBuf = fixture("word-merge-message-in-a-commit");
        let repo: PathBuf = a_merge_of_one_path(root.as_path(), path);
        let block: String = part_lines_block(&[merged(path, b"x")]).expect("a block of one file");
        // The order the finish writes in: Git's conflict hint goes first, and the block after it.
        let git_dir: PathBuf = repo.join(".git");
        let prepared: Vec<u8> =
            std::fs::read(git_dir.join("MERGE_MSG")).expect("the message Git prepared");
        std::fs::write(
            git_dir.join("MERGE_MSG"),
            without_conflicts_hint(prepared.as_slice()),
        )
        .expect("the hint is cut");
        add_the_block_to_the_message(git_dir.as_path(), block.as_str())
            .expect("the message is written");
        // The words the finish's own commit carries, so Git cleans the message exactly as it does there.
        git(
            repo.as_path(),
            &["commit", "--quiet", "--no-edit", "--cleanup=whitespace"],
        );
        let message: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
        let shown: String = git_text(repo.as_path(), &["show", "--format=%B", "HEAD"]);
        let line: &str = block
            .trim_start_matches('\n')
            .split('\n')
            .next()
            .expect("a first line");
        // The one line of the block, whole: a name a raw line feed would cut leaves this line short of the part it
        //  numbers, so the line that must stand in the message carries the whole of what the pass decided.
        assert!(
            line.starts_with("word-level merge: ")
                && line.contains(": part 1 of 1: ")
                && line.ends_with("theirs blob three"),
            "{path:?}: the block's line is one whole line: {line:?}"
        );
        assert!(
            message.lines().any(|held| return held == line),
            "{path:?}: the commit's message holds the line whole: {message:?}"
        );
        assert!(
            shown.lines().any(|held| return held == line),
            "{path:?}: git show prints the line whole: {shown:?}"
        );
        // Git writes its own conflict hint with the path raw, so a path holding a line feed cuts that hint's line
        //  in two and the finish's reader of the hint finds no shape it knows (`without_conflicts_hint`); the block is
        //  still one whole line, which is what this control is about.
        if !path.contains(&b'\n') {
            assert!(
                !message.contains("Conflicts"),
                "{path:?}: the hint the stop wrote is not in the message: {message:?}"
            );
        }
        remove(root.as_path());
    }
}

/// A person's own message at the commit is kept byte for byte,
/// and the block follows it,
/// as `--signoff` and an editor leave it.
#[test]
fn a_person_s_own_message_keeps_its_bytes_and_the_signoff_follows_the_block() {
    let root: PathBuf = fixture("word-merge-message-kept-together");
    let repo: PathBuf = a_merge_of_one_path(root.as_path(), b"story.txt");
    std::fs::write(
        repo.join(".git/MERGE_MSG"),
        b"my own subject\n\nand my own body\n",
    )
    .expect("the message the person gave");
    let block: String = part_lines_block(&[merged(b"story.txt", b"x")]).expect("a block");
    add_the_block_to_the_message(repo.join(".git").as_path(), block.as_str())
        .expect("the block added");
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--no-edit",
            "--cleanup=whitespace",
            "--signoff",
        ],
    );
    let message: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
    assert!(
        message.starts_with("my own subject\n\nand my own body\n\nword-level merge: story.txt: "),
        "{message:?}"
    );
    let signoff: &str = message.lines().last().expect("a last line of the message");
    assert!(
        signoff.starts_with("Signed-off-by: "),
        "the sign-off stands after the block: {message:?}"
    );
    remove(root.as_path());
}

/// The block is written into the message file Git prepared,
/// after whatever that file already held,
/// and into a file that held nothing at all.
#[test]
fn the_block_is_added_to_the_prepared_message_the_merge_left() {
    let root: PathBuf = fixture("word-merge-message-file");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir(git_dir.as_path()).expect("the Git directory");
    let block: String = part_lines_block(&[merged(b"a.md", b"x")]).expect("a block of one file");
    assert!(
        !a_merge_is_waiting(git_dir.as_path()),
        "no message and no merge head yet"
    );
    add_the_block_to_the_message(git_dir.as_path(), block.as_str())
        .expect("a message file made of the block");
    assert_eq!(
        std::fs::read(git_dir.join(PREPARED_MESSAGE)).expect("the message"),
        format!("{block}\n").as_bytes().to_vec()
    );
    std::fs::write(
        git_dir.join(PREPARED_MESSAGE),
        b"Merge branch 'topic'\n\n# Conflicts:\n#\ta.md\n",
    )
    .expect("the message Git prepared");
    add_the_block_to_the_message(git_dir.as_path(), block.as_str()).expect("the block added");
    assert_eq!(
        std::fs::read(git_dir.join(PREPARED_MESSAGE)).expect("the message"),
        format!("Merge branch 'topic'\n\n# Conflicts:\n#\ta.md\n{block}\n")
            .as_bytes()
            .to_vec()
    );
    remove(root.as_path());
}

/// What:
///  A merge is waiting when its own head is there,
///  or when a squashed merge's message stands and no other stopped operation owns the message files;
///  a stale `SQUASH_MSG` beside a pick's,
///  a revert's,
///  a rebase's or an am's own state answers no.
/// Why:
///   Git reads `SQUASH_MSG` before `MERGE_MSG` at a commit (measured 2026-12-01 with Git 2.56.1:
///  a pick beside a `SQUASH_MSG` an earlier squash left was committed with the squash's whole message),
///  so a `SQUASH_MSG` that survived its own operation speaks for the operation that is waiting now,
///  and the pass's lines belong in a merge's message alone.
#[test]
fn a_merge_is_waiting_only_where_a_merge_left_its_own_state() {
    let root: PathBuf = fixture("word-merge-message-waiting");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir(git_dir.as_path()).expect("the Git directory");
    assert!(!a_merge_is_waiting(git_dir.as_path()));
    std::fs::write(git_dir.join("CHERRY_PICK_HEAD"), b"a name\n").expect("a pick");
    assert!(!a_merge_is_waiting(git_dir.as_path()), "a pick is no merge");
    std::fs::write(git_dir.join("MERGE_HEAD"), b"a name\n").expect("a merge head");
    assert!(a_merge_is_waiting(git_dir.as_path()));
    std::fs::remove_file(git_dir.join("MERGE_HEAD")).expect("the merge head goes");
    std::fs::write(git_dir.join("SQUASH_MSG"), b"a squashed commit\n").expect("a squash");
    assert!(a_merge_is_waiting(git_dir.as_path()), "a squash is a merge");
    // What: the state files and directories each stopped operation other than a merge keeps.
    // Why:  a `SQUASH_MSG` that outlived its squash is no merge of this checkout while one of these stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const otherState = [['CHERRY_PICK_HEAD', false], ['REVERT_HEAD', false], ['rebase-merge', true], ['rebase-apply/rebasing', true], ['sequencer', true]];
    // ```
    let other_state: &[(&str, bool)] = &[
        ("CHERRY_PICK_HEAD", false),
        ("REVERT_HEAD", false),
        ("rebase-merge", true),
        ("rebase-apply/rebasing", true),
        ("sequencer", true),
    ];
    for &(name, is_directory) in other_state {
        let at: PathBuf = git_dir.join(name);
        if is_directory {
            std::fs::create_dir_all(at.as_path()).expect("the other operation's directory");
        } else {
            std::fs::write(at.as_path(), b"a name\n").expect("the other operation's state file");
        }
        assert!(
            !a_merge_is_waiting(git_dir.as_path()),
            "a stale SQUASH_MSG beside {name} is no merge of this checkout"
        );
        if is_directory {
            std::fs::remove_dir_all(at.as_path()).expect("the other operation's directory goes");
        } else {
            std::fs::remove_file(at.as_path()).expect("the other operation's state file goes");
        }
        assert!(
            a_merge_is_waiting(git_dir.as_path()),
            "the squash's message is the merge waiting here once {name} is gone"
        );
    }
    std::fs::write(git_dir.join("CHERRY_PICK_HEAD"), b"a name\n").expect("a pick");
    std::fs::write(git_dir.join("MERGE_HEAD"), b"a name\n").expect("a merge head");
    assert!(
        a_merge_is_waiting(git_dir.as_path()),
        "a merge head is a merge whatever state stands beside it"
    );
    remove(root.as_path());
}

/// What:
///  One repository whose `main` holds `notes.md`,
///  whose `squashed` branch changes that file,
///  and whose `picked` branch changes it again,
///  so a pick of `picked` onto `main` stops on a conflict.
/// Why:
///   Both controls below need a squash merge the person then drops,
///  and one of them needs a pick that conflicts;
///  the two branches are made once here so neither control invents its own history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRepositoryAPickOfPickedConflictsWith(root: string): string;
/// ```
fn a_repository_a_pick_of_picked_conflicts_with(root: &Path) -> PathBuf {
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository folder");
    let file: PathBuf = repo.join("notes.md");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(file.as_path(), b"one\ntwo\nthree\n").expect("the base text");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "squashed"],
    );
    std::fs::write(file.as_path(), b"one\ntwo\nFOUR\n").expect("the squashed text");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=squashed"],
    );
    git(repo.as_path(), &["switch", "--quiet", "--create", "picked"]);
    std::fs::write(file.as_path(), b"one\nPICKED\nthree\n").expect("the picked text");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=picked"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    return repo;
}

/// What:
///  A `SQUASH_MSG` an earlier squash merge left, with nothing staged,
///  is no merge waiting for a cherry-pick that stops beside it:
///  the commit that concludes the pick carries no line of the pass.
/// Why:
///   The README promises that a pick's commit message keeps the picked commit's without these lines;
///  `git restore --staged --worktree .` is one route that leaves a `SQUASH_MSG` standing with the index clean.
///  Both steps run here are the wrapper's own (`merge_second_pass_worktree.rs`,
///  the question and the write it guards),
///  and the commit is real Git's, because the question is what the person's commit says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (aMergeIsWaiting(gitDir)) keepThePassLines(gitDir, [merged('notes.md', 'x')]);
/// expect(log1('%B')).not.toContain('word-level merge:');
/// ```
#[test]
fn a_squash_merge_the_person_unstaged_is_no_merge_waiting_for_a_pick() {
    let root: PathBuf = fixture("word-merge-message-stale-squash-pick");
    let repo: PathBuf = a_repository_a_pick_of_picked_conflicts_with(root.as_path());
    let git_dir: PathBuf = repo.join(".git");
    git(repo.as_path(), &["merge", "--squash", "squashed"]);
    git(repo.as_path(), &["restore", "--staged", "--worktree", "."]);
    assert!(
        git_dir.join("SQUASH_MSG").exists(),
        "the message the squash left stands after the index is put back"
    );
    let stopped: std::process::Output = git_output(repo.as_path(), &["cherry-pick", "picked"]);
    assert!(
        !stopped.status.success(),
        "the pick stops on the conflict: {}",
        String::from_utf8_lossy(stopped.stderr.as_slice())
    );
    assert!(
        git_dir.join("CHERRY_PICK_HEAD").exists(),
        "the pick's own state stands beside the message the squash left"
    );
    // The two steps the wrapper runs when no finish is planned: ask whether a merge waits, and write the lines only then.
    if a_merge_is_waiting(git_dir.as_path()) {
        keep_the_pass_lines(git_dir.as_path(), &[merged(b"notes.md", b"x")]).expect("the lines");
    }
    // The pick's own file, staged as resolved, so the person can conclude the pick.
    std::fs::write(repo.join("notes.md"), b"one\nPICKED\nthree\n").expect("the resolution");
    git(repo.as_path(), &["add", "--", "notes.md"]);
    git(repo.as_path(), &["commit", "--quiet", "--no-edit"]);
    let message: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
    assert!(
        !message.contains("word-level merge:"),
        "the pick's message carries no line of the pass: {message:?}"
    );
    remove(root.as_path());
}

/// What:
///  A squash merge Git stopped before committing is a merge waiting,
///  so its commit gains the pass's line,
///  and real Git reads it though `SQUASH_MSG` stands beside the message file.
/// Why:
///   The stale message above is worth nothing if the fix also silences a squash in progress;
///  the person's own `git commit` after `git merge --squash` is the commit that must carry the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(aMergeIsWaiting(gitDir)).toBe(true); keepThePassLines(gitDir, [merged('notes.md', 'x')]);
/// expect(log1('%B')).toContain('word-level merge: notes.md: part 1 of 1: ');
/// ```
#[test]
fn a_squashed_merge_waiting_for_its_commit_still_gains_the_lines() {
    let root: PathBuf = fixture("word-merge-message-squash-waiting");
    let repo: PathBuf = a_repository_a_pick_of_picked_conflicts_with(root.as_path());
    let git_dir: PathBuf = repo.join(".git");
    git(repo.as_path(), &["merge", "--squash", "squashed"]);
    assert!(
        git_dir.join("SQUASH_MSG").exists() && !git_dir.join("MERGE_HEAD").exists(),
        "a squashed merge leaves its message and no merge head"
    );
    assert!(
        a_merge_is_waiting(git_dir.as_path()),
        "a squashed merge waits for the commit that concludes it"
    );
    keep_the_pass_lines(git_dir.as_path(), &[merged(b"notes.md", b"x")]).expect("the lines");
    git(repo.as_path(), &["commit", "--quiet", "--no-edit"]);
    let message: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
    assert!(
        message
            .lines()
            .any(|held| return held.starts_with("word-level merge: notes.md: part 1 of 1: ")),
        "the squash's commit carries the pass's line: {message:?}"
    );
    remove(root.as_path());
}

/// The pass's lines are written into the message of the merge waiting in a repository,
/// and a run that merged nothing leaves that message exactly as Git wrote it.
#[test]
fn the_pass_lines_are_written_where_the_commit_reads_them() {
    let root: PathBuf = fixture("word-merge-message-kept");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir(git_dir.as_path()).expect("the Git directory");
    let prepared_message: Vec<u8> = b"Merge branch 'topic'\n\n# Conflicts:\n#\ta.md\n".to_vec();
    std::fs::write(git_dir.join(PREPARED_MESSAGE), prepared_message.as_slice())
        .expect("the message Git prepared");
    keep_the_pass_lines(git_dir.as_path(), &[]).expect("nothing to write");
    assert_eq!(
        std::fs::read(git_dir.join(PREPARED_MESSAGE)).expect("the message"),
        prepared_message
    );
    keep_the_pass_lines(git_dir.as_path(), &[merged(b"a.md", b"x")]).expect("the lines");
    let written: String =
        String::from_utf8(std::fs::read(git_dir.join(PREPARED_MESSAGE)).expect("the message"))
            .expect("text");
    assert!(
        written.starts_with(
            "Merge branch 'topic'\n\n# Conflicts:\n#\ta.md\n\nword-level merge: a.md: part 1 of 1: "
        ),
        "{written:?}"
    );
    assert!(
        written.ends_with(&format!("{INPUTS_HINT}\n")),
        "{written:?}"
    );
    remove(root.as_path());
}
