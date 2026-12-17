//! What:
//!  The entries-a-form-writes-over fact of the real-Git provider:
//!  the worktree entries a forced discarding form would write over or delete
//!  and that no repository holds.
//! Why:
//!   A forced tree write replaces an untracked file at a path that tree holds,
//!  a forced `mv` replaces the entry at its destination,
//!  and `checkout-index --all --prefix=out/` replaces whatever stands at `out/<path>`;
//!  none of that is a change the status the guard reads shows,
//!  so nothing else the guard reads can see the loss.
//!  An entry Git prints with a trailing slash is a directory it did not look inside,
//!  which is what a nested repository is,
//!  and it is deleted whole with everything inside it.
//!  The ignored files a tree holds are another question's
//!  (`repository_facts_ignored_files.rs`),
//!  asked before this one and answered in its own words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // untrackedFilesTheTreeWrites(facts, 'other') => ['b.txt']
//! ```

/// The paths one `git checkout-index` region writes,
///  and the one a `git mv` region writes,
///  and the reading that turns their top into the bytes an absolute word is judged against.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths::{
    checkout_index_written_paths,
    move_written_paths,
};
/// The top level's own bytes that an absolute path word is compared with.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths_from_the_top::worktree_top_bytes;
/// The two queries over a list of paths and the reading of one answer.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::{
    ignored_paths_queries,
    nul_separated_paths,
    replaced_answers,
    untracked_paths_queries,
    with_ancestors,
};
/// The guarded form being judged.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
/// The provider whose Git,
///  global options and environment answer the queries.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// The tree resolution the three questions share.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_the_tree_word_resolution::paths_the_word_writes;
/// How one form resolves the revision word it carries.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm;
/// The answer the location query gives,
///  which holds the worktree's identity beside its prefix.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// The facts interface,
///  whose location answer names the directory the command runs in and the worktree's top.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// The captured-query runner's output type.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// The worktree top level an identity holds,
/// which an absolute word is judged against.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// `OsStr`/`OsString` are borrowed/owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
///  The worktree's untracked files at the paths a form's tree writes,
///  each as Git printed it.
///  `Option<&OsStr>` is "the revision the form names",
///  or nothing for `HEAD`.
/// Why:
///   A forced `checkout`,
///  a forced `switch`,
///  a hard `reset`,
///  a `read-tree -u` and a `restore --source` write a tree into the worktree,
///  and such a write replaces an untracked file the tree tracks whatever force flags it carries.
///  A form that names no tree writes `HEAD`'s,
///  and a word Git does not read as a tree is a failure naming that word,
///  never `HEAD`'s tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// untrackedFilesTheTreeWrites(facts, 'other') === ['b.txt'];
/// ```
pub(crate) fn untracked_files_the_tree_writes(
    facts: &mut GitFacts,
    revision: Option<&OsStr>,
    form: TreeWordForm,
) -> Result<Vec<String>, String> {
    // The revision the form names, or `HEAD` when it names none; a word Git writes no path for reads no tree.
    let named: &OsStr = revision.unwrap_or(OsStr::new("HEAD"));
    let Some(tracked): Option<Vec<Vec<u8>>> = paths_the_word_writes(facts, named, form)? else {
        return Ok(Vec::<String>::new());
    };
    if tracked.is_empty() {
        return Ok(Vec::<String>::new());
    }
    let asked: Vec<Vec<u8>> = with_ancestors(tracked.as_slice());
    let mut found: Vec<String> = Vec::<String>::new();
    for query in untracked_paths_queries(facts.global_prefix.as_slice(), asked.as_slice()) {
        let output: MetadataOutput = facts.query(query, "the untracked files")?;
        let answer: Vec<Vec<u8>> = stripped(read_untracked(&output)?);
        for path in replaced_answers(asked.as_slice(), tracked.as_slice(), answer.as_slice()) {
            found.push(printed(path.as_slice()));
        }
    }
    return Ok(found);
}

/// What:
///  The entries a forced `git mv` or `git checkout-index` region would write over,
///  untracked and ignored ones alike,
///  each as Git printed it.
/// Why:
///  These two forms write paths their own command line names rather than a tree's,
///  so no tree is compared and both kinds of entry Git did not put there are lost the same way.
///  Git reads those words from the directory the command runs in,
///  and every question below names its path anchored at the top of the worktree,
///  so the words are read from the top first:
///  `../outside.txt` typed in `sub/` is `outside.txt` there,
///  and a word left as Git typed it asks the top about a path it does not hold.
///  A `checkout-index --stdin` names its paths on a stream the guard never reads,
///  which is a failure of the reading and never "nothing is in the way".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entriesThoseFormsWriteOver(facts, 'Move', ['-f', 'a.txt', 'b.txt']) === ['b.txt'];
/// ```
pub(crate) fn entries_those_forms_write_over(
    facts: &mut GitFacts,
    command: GuardedCommand,
    region: &[OsString],
) -> Result<Vec<String>, String> {
    // What: the location answer, which names the directory the command runs in and the worktree's top.
    // Why:  Git reads the words of these two forms from that directory, and judges an absolute word against
    //       that top, so every question below asks about a path the top holds.
    let location: RepositoryLocation = facts.location()?;
    // Git reads these two forms' words from the directory the command runs in.
    let prefix: Vec<u8> = location.prefix.clone();
    // An absolute word is judged against the top, and an answer with none refuses every absolute word.
    let top: Vec<u8> = worktree_top_bytes(worktree_root(&location.identity));
    if command == GuardedCommand::Move {
        return Ok(entries_at(
            facts,
            move_written_paths(region, prefix.as_slice(), top.as_slice())?.as_slice(),
        )?);
    }
    let written: Vec<Vec<u8>> = checkout_index_written_paths(
        region,
        index_paths(facts)?.as_slice(),
        prefix.as_slice(),
        top.as_slice(),
    )?;
    return Ok(entries_at(facts, written.as_slice())?);
}

/// What:
///  Every entry Git prints as untracked or ignored at or below `paths`,
///  each as Git printed it.
///  `&[Vec<u8>]` borrows the paths the form writes.
/// Why:
///   A file is replaced by the file the form writes,
///  and a directory the form writes into keeps every entry the form does not name,
///  so the asked paths are the written ones and the directories on the way to them:
///  a file standing where one of those directories must go is lost as well.
///  Git answers for these paths alone,
///  so no query walks the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entriesAt(facts, ['out/a.txt']) === ['out/a.txt'];
/// ```
fn entries_at(
    facts: &mut GitFacts,
    paths: &[Vec<u8>],
) -> Result<Vec<String>, String> {
    if paths.is_empty() {
        return Ok(Vec::<String>::new());
    }
    let asked: Vec<Vec<u8>> = with_ancestors(paths);
    let mut found: Vec<String> = Vec::<String>::new();
    for query in untracked_paths_queries(facts.global_prefix.as_slice(), asked.as_slice()) {
        let output: MetadataOutput = facts.query(query, "the untracked files")?;
        let answer: Vec<Vec<u8>> = stripped(read_untracked(&output)?);
        for path in replaced_answers(asked.as_slice(), paths, answer.as_slice()) {
            found.push(printed(path.as_slice()));
        }
    }
    for query in ignored_paths_queries(facts.global_prefix.as_slice(), asked.as_slice()) {
        let output: MetadataOutput = facts.query(query, "the ignored files")?;
        let answer: Vec<Vec<u8>> =
            stripped(crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::ignored_paths_from_answer(&output)?);
        for path in replaced_answers(asked.as_slice(), paths, answer.as_slice()) {
            found.push(printed(path.as_slice()));
        }
    }
    found.sort();
    found.dedup();
    return Ok(found);
}

/// What:
///  The index's paths,
///  which `checkout-index --all` writes under its prefix,
///  each as Git printed it.
/// Why:
///   Only the index says which paths a checkout of everything writes,
///  and `-z` keeps each name's bytes exactly as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// indexPaths(facts) === ['a.txt'];
/// ```
fn index_paths(facts: &mut GitFacts) -> Result<Vec<Vec<u8>>, String> {
    let mut arguments: Vec<OsString> = facts.global_prefix.clone();
    for token in [
        "--no-optional-locks",
        "ls-files",
        "--cached",
        "-z",
        "--full-name",
    ] {
        arguments.push(OsString::from(token));
    }
    let output: MetadataOutput = facts.query(arguments, "the paths of the index")?;
    if !output.success {
        let detail: String = String::from_utf8_lossy(output.stderr.as_slice())
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        return Err(format!(
            "Git could not read the paths of the index: {detail}"
        ));
    }
    return Ok(nul_separated_paths(output.stdout.as_slice()));
}

/// What:
///  The paths one untracked-files answer names,
///  or why Git gave none.
/// Why:
///   A query that failed says nothing,
///  and a safety check must not read a failure as "nothing is untracked".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readUntracked(answer); // throws on a failed query
/// ```
fn read_untracked(answer: &MetadataOutput) -> Result<Vec<Vec<u8>>, String> {
    if !answer.success {
        let detail: String = String::from_utf8_lossy(answer.stderr.as_slice())
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        return Err(format!("Git could not read the untracked files: {detail}"));
    }
    return Ok(nul_separated_paths(answer.stdout.as_slice()));
}

/// What:
///  One entry's bytes as a rejection text names them.
/// Why:
///   Git writes a trailing slash on a directory it names,
///  a nested repository included,
///  and the slash is what tells a person the whole directory goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// printed(Buffer.from('nested/')) === 'nested/';
/// ```
fn printed(path: &[u8]) -> String {
    return String::from_utf8_lossy(path).into_owned();
}

/// What:
///  Each path with the trailing slash Git writes for a directory removed,
///  so it compares with the path the command line names.
/// Why:
///   `git ls-files --others` prints `holder/inner/` for a nested repository,
///  however it is asked,
///  and asking for `holder/inner` compares that answer with the asked path;
///  a comparison that kept the slash would say the repository stands nowhere,
///  and the form would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stripped([Buffer.from('nested/')]) === [Buffer.from('nested')];
/// ```
fn stripped(paths: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut without: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(paths.len());
    for path in paths {
        match path.last() {
            Some(b'/') => without.push(path[..path.len() - 1].to_vec()),
            _ => without.push(path),
        }
    }
    return without;
}
