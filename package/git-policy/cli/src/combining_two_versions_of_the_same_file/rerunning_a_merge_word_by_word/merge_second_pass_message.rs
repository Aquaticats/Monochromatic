//! What:
//!  The pass's per-part lines as they enter the message of the commit that carries the merge:
//!  the block itself,
//!  a message with the block after it,
//!  and the write of that block into the message Git prepared for a merge waiting in the checkout.
//! Why:
//!  The owner decided on 2026-11-30 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "What a merge the word-level pass finished says in its commit")
//! that a merge a person ran and the pass finished carries the pass's per-part lines in its commit message,
//! as the auto-push reconcile merge does.
//!  The merges computed from objects (the reconcile merge and the isolated merge) have the message in hand and
//!  append the block themselves;
//!  a merge Git stopped keeps its prepared message in `MERGE_MSG`,
//!  and the commit that concludes it is made by whatever command comes next,
//!  so the block is written into that file instead,
//!  and only while the operation waiting in the checkout is a merge:
//!  a pick,
//!  a revert and a rebase read the same file for their own commit,
//!  and their messages keep the picked commit's without these lines.
//!  Every place that words the block lives here,
//!  so no two of those callers can write it differently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const block = partLinesBlock(merged); // string | undefined
//! const message = messageWithTheBlock(prepared, block);
//! if (aMergeIsWaiting(gitDir, operation)) keepThePassLines(gitDir, merged); // writes the block into MERGE_MSG
//! ```

/// The reader and the writer of a plain file,
/// which open without blocking and bound what they read.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
    write_plain_file,
};
/// What a stopped operation is,
/// which says whether the message written here is a merge's.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_stops::Operation;
/// The message without the conflict hint Git appended when it stopped.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_words::without_conflicts_hint;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree::report;
/// What the pass merged,
/// which the block lists.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::Merged;
/// The shared byte questions the record parser asks of its separators.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::{
    is_line_feed_byte,
    is_nul_byte,
};
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// The file Git prepared for the merge a commit will conclude,
/// which every commit that ends a stopped merge reads its message from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREPARED_MESSAGE = 'MERGE_MSG';
/// ```
pub(crate) const PREPARED_MESSAGE: &str = "MERGE_MSG";

/// The pseodoref a merge leaves while it waits,
/// which no other stopped operation writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MERGE_HEAD = 'MERGE_HEAD';
/// ```
pub(crate) const THE_MERGE_HEAD: &str = "MERGE_HEAD";

/// The message a squashed merge leaves,
/// which is the only sign of a squash in progress,
/// because a squash writes no merge head.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SQUASHED_MERGE_MESSAGE = 'SQUASH_MSG';
/// ```
pub(crate) const THE_SQUASHED_MERGE_MESSAGE: &str = "SQUASH_MSG";

/// What:
///  The words of the commands whose commit reads a merge's prepared message.
/// Why:
///  A pull runs a merge or a rebase as its child and both write the prepared message,
///  so the word alone cannot say which one stopped;
///  but a pick or a rebase never is a merge,
///  and a pick told `--no-commit` leaves no state file of its own to tell them apart,
///  so the word is what keeps a merge's lines out of a pick's message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MERGE_OPERATIONS = ['merge', 'pull'];
/// ```
pub(crate) const MERGE_OPERATIONS: &[&[u8]] = &[b"merge", b"pull"];

/// What:
///  The directories a rebase or an `am` keeps while it waits.
/// Why:
///  A `pull` runs either a merge or a rebase,
///  and one of these standing says the rebase stopped,
///  so a message a squash left is no merge waiting for it;
///  `merge_second_pass_finish::operation_in_progress` reads the same two names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REBASE_STATE = ['rebase-merge', 'rebase-apply'];
/// ```
pub(crate) const REBASE_STATE: &[&str] = &["rebase-merge", "rebase-apply"];

/// What:
///  The block a merge's commit message gains when the word-level pass settled parts of it,
///  or nothing when the pass merged nothing.
/// Why:
///   The block begins with the blank line that separates it from the message,
///  and the caller that hands it to a commit decides what ends the message,
///  because the commit of a merge Git stopped is a `git commit` that adds the last line feed itself.
///  The lines are `report`'s,
///  which writes each path the way Git writes a path into a message read by line,
///  so the block is one line per part whatever the file is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const partLinesBlock = (merged: Merged[]): string | undefined => merged.length === 0 ? undefined : `\n${report('', merged).join('\n')}`;
/// ```
pub(crate) fn part_lines_block(merged: &[Merged]) -> Option<String> {
    if merged.is_empty() {
        return None;
    }
    return Some(format!("\n{}", report("", merged).join("\n")));
}

/// What:
///  `message` with the block after it,
///  every byte of `message` kept.
/// Why:
///   A message of the person's own (`-m`,
///  `-F`,
///  an edited one) is theirs,
/// so the block goes after it and never in place of anything;
///  a message that already ends in a line feed gains the block's own blank line,
///  and one that does not gains the line feed it lacked,
///  so the two never land on the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const messageWithTheBlock = (message: Buffer, block: string): Buffer => Buffer.concat([message.length === 0 || message[message.length - 1] === 0x0a ? message : Buffer.concat([message, Buffer.from('\n')]), Buffer.from(`${block}\n`)]);
/// ```
pub(crate) fn message_with_the_block(
    message: &[u8],
    block: &str,
) -> Vec<u8> {
    // What: the bytes the commit's message is made of, once the block is added.
    // Why:  The caller writes them where the commit reads them, so they are built here in one piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written: Buffer = Buffer.concat([message, Buffer.from(`${block}\n`)]);
    // ```
    let mut written: Vec<u8> = Vec::with_capacity(message.len() + block.len() + 1);
    written.extend_from_slice(message);
    // A message that holds nothing of anyone's needs no line feed of its own: the block brings the blank line.
    if !written.is_empty() && written.last() != Some(&b'\n') {
        written.push(b'\n');
    }
    written.extend_from_slice(block.as_bytes());
    written.push(b'\n');
    return written;
}

/// What:
///  Add a block to the message Git prepared for the merge waiting in this checkout.
/// Why:
///   The message file is what the person's own `git commit` reads,
/// whether that commit is the finish's own
///  (`git merge` that commits at once),
/// the command the person types after `--no-commit` or `--squash`,
/// the editor `--edit` opens,
/// or a `git commit` after they resolved the rest by hand;
///  so the block written here is the block every one of those commits carries.
/// A message file that is not there holds nothing of anyone's,
/// and the block is then the whole of what stands in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addTheBlockToTheMessage(gitDir: string, block: string): void {
///   const at = join(gitDir, PREPARED_MESSAGE);
///   writeFileSync(at, messageWithTheBlock(existsSync(at) ? readFileSync(at) : Buffer.alloc(0), block));
/// }
/// ```
pub(crate) fn add_the_block_to_the_message(
    git_dir: &Path,
    block: &str,
) -> Result<(), String> {
    let message_at: std::path::PathBuf = git_dir.join(PREPARED_MESSAGE);
    // A message file that is not there holds nothing of anyone's; one that cannot be read at all says so below, when the
    //  write of it is asked for.
    let message: Vec<u8> =
        read_plain_file(message_at.as_path(), SMALL_FILE_LIMIT).unwrap_or_default();
    let written: Vec<u8> = message_with_the_block(message.as_slice(), block);
    if let Err(error) = write_plain_file(message_at.as_path(), written.as_slice()) {
        return Err(format!(
            "the message of this merge could not be written, so its commit cannot name what the word-level pass merged: {} ({error})",
            message_at.display()
        ));
    }
    return Ok(());
}

/// What:
///  Cut Git's conflict hint from the message the operation kept,
///  as a clean run leaves it.
/// Why:
///   A stop appends a blank line,
/// a `Conflicts:` line and one comment line per conflicted file,
///  and the second pass has just resolved those files,
///  so a prepared message that keeps the hint tells the person to resolve what is already resolved.
///  The cut comes first and the block after it,
///  because the cut finds the hint as the last block of the file and would not find it behind these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cutTheConflictHint(gitDir: string): void {
///   const at = join(gitDir, PREPARED_MESSAGE);
///   try { const message = readFileSync(at); const cut = withoutConflictsHint(message); if (cut.equals(message)) return; cut.length === 0 ? rmSync(at) : writeFileSync(at, cut); } catch {}
/// }
/// ```
pub(crate) fn cut_the_conflict_hint(git_dir: &Path) {
    let message_at: std::path::PathBuf = git_dir.join(PREPARED_MESSAGE);
    let Ok(message) = read_plain_file(message_at.as_path(), SMALL_FILE_LIMIT) else {
        return;
    };
    let cut: Vec<u8> = without_conflicts_hint(message.as_slice());
    if cut == message {
        return;
    }
    let written = if cut.is_empty() {
        std::fs::remove_file(message_at.as_path())
    } else {
        write_plain_file(message_at.as_path(), cut.as_slice())
    };
    if let Err(error) = written {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
            "wordMergeMessage",
            format!(
                "the conflict hint could not be cut from {}: {error}",
                message_at.display()
            )
            .as_str(),
        );
    }
}

/// What:
///  Write the message the commit that ends a stopped operation reads:
///  Git's prepared message without the conflict hint,
///  and for a merge,
///  after it,
///  the block of lines the word-level pass settled.
/// Why:
///   The message is the whole of what the pass can leave for a commit made later,
///  so both parts of it are written here,
///  in the order the cut needs.
///  A rebase keeps its message,
///  because its continuing step writes one of its own.
///  The block is a merge's alone:
///  a cherry-pick's or a revert's message is the picked commit's,
///  and the owner's decision is about a merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareTheMessage(gitDir: string, operation: Operation, block: string | undefined): void {
///   if (operation !== 'rebase') cutTheConflictHint(gitDir);
///   if (operation !== 'merge' || block === undefined) return;
///   addTheBlockToTheMessage(gitDir, block);
/// }
/// ```
pub(crate) fn prepare_the_message(
    git_dir: &Path,
    operation: Operation,
    block: Option<&str>,
) {
    if operation != Operation::Rebase {
        cut_the_conflict_hint(git_dir);
    }
    let Some(lines) = block else {
        return;
    };
    if operation != Operation::Merge {
        return;
    }
    if let Err(reason) = add_the_block_to_the_message(git_dir, lines) {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn("wordMergeMessage", reason.as_str());
    }
}

/// What:
///  Whether the operation `operation` that has just stopped is a merge waiting for the commit that concludes it.
/// Why:
///   A cherry-pick,
///  a revert and a rebase write their commit's message into the same prepared file a merge does,
/// and the pass runs on those too;
///  only a merge leaves a merge head,
/// and only a squashed merge leaves a message and no head,
///  so the word is what says a merge stopped,
///  and the state says whether it still waits.
///  The state alone cannot answer it:
///  a pick told `--no-commit` leaves the prepared message and nothing else
///  (measured 2026-12-01 with Git 2.56.1),
///  while Git reads `SQUASH_MSG` before `MERGE_MSG` at any commit
///  (measured the same day:
///  a pick beside a `SQUASH_MSG` an earlier squash left was committed with the squash's whole message as its subject).
///  The state is read from the worktree's own Git directory,
///  the one Git resolves these names in:
///  `SQUASH_MSG`,
///  `MERGE_MSG` and `MERGE_HEAD`,
///  a linked worktree's `.git/worktrees/<name>` included
///  (measured the same day).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aMergeIsWaiting(gitDir: string, operation: string): boolean {
///   if (!MERGE_OPERATIONS.includes(operation)) return false;
///   if (existsSync(join(gitDir, THE_MERGE_HEAD))) return true;
///   if (REBASE_STATE.some((name) => existsSync(join(gitDir, name)))) return false;
///   return existsSync(join(gitDir, THE_SQUASHED_MERGE_MESSAGE));
/// }
/// ```
pub(crate) fn a_merge_is_waiting(
    git_dir: &Path,
    operation: &[u8],
) -> bool {
    // The word is what says whether a merge is the operation waiting at all.
    if !MERGE_OPERATIONS.contains(&operation) {
        return false;
    }
    // A merge that stopped leaves its head, and a squashed merge leaves a message and no head.
    if git_dir.join(THE_MERGE_HEAD).exists() {
        return true;
    }
    // A pull runs whichever of the two its own state names, so a rebase's state rules a merge out.
    for name in REBASE_STATE {
        if git_dir.join(*name).exists() {
            return false;
        }
    }
    return git_dir.join(THE_SQUASHED_MERGE_MESSAGE).exists();
}

/// What:
///  Write the pass's lines into the message of the merge waiting in this checkout.
/// Why:
///   The pass has just staged files as resolved,
/// and the merge it settled parts of is concluded by a command that is not this one,
///  so the lines are put where that command reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepThePassLines(gitDir: string, merged: Merged[]): Result<void, string>;
/// ```
pub(crate) fn keep_the_pass_lines(
    git_dir: &Path,
    merged: &[Merged],
) -> Result<(), String> {
    let Some(block) = part_lines_block(merged) else {
        return Ok(());
    };
    return add_the_block_to_the_message(git_dir, block.as_str());
}

/// The file in a worktree's Git directory that names each file the second pass resolved,
///  the blob it staged there,
///  and the recorded merge result it belongs to.
/// Why:
///  The abort guard compares a standing difference from `AUTO_MERGE` with it,
///  and the pass is the only writer that knows what it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESOLVED_RECORD_FILE = 'monochromatic-git-policy-cli-word-merge';
/// ```
pub(crate) const RESOLVED_RECORD_FILE: &str = "monochromatic-git-policy-cli-word-merge";

/// What:
///  Write the record of the files `merged` the pass staged as `oids`,
///  under the merge result `auto_merge`.
/// Why:
///  A later abort reads this record to tell the pass's own resolution from a person's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordResolvedByPass(gitDir, autoMerge, merged, oids) { writeFileSync(join(gitDir, RESOLVED_RECORD_FILE), `${autoMerge}\n` + records); }
/// ```
pub(crate) fn record_resolved_by_pass(
    git_dir: &Path,
    auto_merge: &str,
    merged: &[Merged],
    oids: &[String],
) -> Result<(), String> {
    let mut record: Vec<u8> = format!("{auto_merge}\n").into_bytes();
    for (file, oid) in merged.iter().zip(oids) {
        record.extend_from_slice(oid.as_bytes());
        record.push(b'\t');
        record.extend_from_slice(file.path.as_slice());
        record.push(0);
    }
    let written = write_plain_file(
        git_dir.join(RESOLVED_RECORD_FILE).as_path(),
        record.as_slice(),
    );
    if let Err(error) = written {
        return Err(format!(
            "the record of the files the second pass resolved could not be written at {} ({error})",
            git_dir.join(RESOLVED_RECORD_FILE).display()
        ));
    }
    return Ok(());
}

/// Whether one byte is the tab that ends a recorded entry's blob name.
fn is_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// What:
///  The paths and staged blobs the second pass recorded under `auto_merge`,
///  or nothing when the record is absent,
///  malformed,
///  or names another merge result.
///  `Option<Vec<(Vec<u8>, String)>>` is the absent case or one path-and-blob pair per file.
/// Why:
///  A record of another merge result says nothing about this one,
///  and a record that cannot be read must leave the abort's refusal standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readResolvedByPass(gitDir, autoMerge) { const text = readFileSync(join(gitDir, RESOLVED_RECORD_FILE)); return text.startsWith(`${autoMerge}\n`) ? entriesOf(text) : undefined; }
/// ```
pub(crate) fn read_resolved_by_pass(
    git_dir: &Path,
    auto_merge: &str,
) -> Option<Vec<(Vec<u8>, String)>> {
    let bytes: Vec<u8> = read_plain_file(
        git_dir.join(RESOLVED_RECORD_FILE).as_path(),
        SMALL_FILE_LIMIT,
    )
    .ok()?;
    let newline: usize = bytes.iter().position(is_line_feed_byte)?;
    if &bytes[..newline] != auto_merge.as_bytes() {
        return None;
    }
    let mut entries: Vec<(Vec<u8>, String)> = Vec::new();
    for record in bytes[newline + 1..].split(is_nul_byte) {
        if record.is_empty() {
            continue;
        }
        let tab: usize = record.iter().position(is_tab)?;
        let oid: String = String::from_utf8(record[..tab].to_vec()).ok()?;
        entries.push((record[tab + 1..].to_vec(), oid));
    }
    return Some(entries);
}

/// Controls for the block and the message that carries it.
#[cfg(test)]
#[path = "merge_second_pass_message_tests.rs"]
mod tests;
