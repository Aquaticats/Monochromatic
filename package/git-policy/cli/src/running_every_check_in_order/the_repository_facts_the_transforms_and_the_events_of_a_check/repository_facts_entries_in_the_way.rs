//! What:
//!  The entries-a-form-writes-over fact of the real-Git provider:
//!  the worktree entries a forced discarding form would write over or delete
//!  and that no repository holds.
//! Why:
//!   A forced tree write replaces an untracked file at a path that tree holds,
//!  a forced `mv` replaces the entry at its destination,
//!  `checkout-index --all --prefix=out/` replaces whatever stands at `out/<path>`,
//!  and `read-tree -u --prefix=out/` replaces what stands under its prefix;
//!  a prefix that leaves through `..` or a link writes outside the worktree,
//!  where no listing of the worktree can see the file;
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
/// The prefix reading of a `git read-tree` region.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard::read_tree_prefix;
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
/// The tree a form names,
/// and how the form resolves the revision word it carries.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::{
    TargetTree,
    TreeWordForm,
    target_tree,
};
/// The places each written path names,
/// inside or outside the worktree.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_written_places::{
    WrittenPlace,
    places_of_written_paths,
};
/// The look that records what stood outside the worktree before Git runs.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_outside_overwritten::standing_outside_entries;
/// One entry that stood outside the worktree at a written place.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry;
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
/// `PathBuf` is an owned filesystem path.
use std::path::PathBuf;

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
    let with_directories: Vec<Vec<u8>> = with_ancestors(tracked.as_slice());
    // A directory no tree names is left out, so a pathspec never makes Git walk an ignored build folder.
    let asked: Vec<Vec<u8>> =
        super::repository_facts_abort_discard_worktree_entries::paths_a_write_could_replace(
            facts,
            with_directories.as_slice(),
            tracked.as_slice(),
        );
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
    let written: Vec<Vec<u8>> = match written_paths_of_form(facts, command, region)? {
        Some(paths) => paths,
        None => return Ok(Vec::<String>::new()),
    };
    let (inside, outside): (Vec<Vec<u8>>, Vec<PathBuf>) = inside_and_outside_places(facts, written)?;
    let mut found: Vec<String> = entries_at(facts, inside.as_slice())?;
    if command == GuardedCommand::Move {
        // A move's destination outside the worktree is refused as it was; only the two forms that write
        //  a prefix let an outside place through with a notice after Git runs.
        let standing: Vec<StandingOutsideEntry> = standing_outside_entries(outside.as_slice())?;
        for entry in standing {
            found.push(entry.shown);
        }
    }
    found.sort();
    found.dedup();
    return Ok(found);
}

/// What:
///  What stood outside the worktree at the places a `git checkout-index` or `git read-tree` region would write,
///  each with its identity before Git runs.
/// Why:
///  A place outside the worktree never stops these commands:
///  the command runs and the wrapper names the files and links Git overwrote afterwards.
///  Reading what stands there before Git runs is what makes that notice name only real losses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outsideEntriesAFormWouldWriteOver(facts, 'CheckoutIndex', ['-f', '--prefix=../outside/', '-a']).length === 1;
/// ```
pub(crate) fn outside_entries_a_form_would_write_over(
    facts: &mut GitFacts,
    command: GuardedCommand,
    region: &[OsString],
) -> Result<Vec<StandingOutsideEntry>, String> {
    let Some(written) = written_paths_of_form(facts, command, region)? else {
        return Ok(Vec::<StandingOutsideEntry>::new());
    };
    let (_inside, outside): (Vec<Vec<u8>>, Vec<PathBuf>) = inside_and_outside_places(facts, written)?;
    return standing_outside_entries(outside.as_slice());
}

/// What:
///  The paths one of the three forms writes,
///  as their own words and tree name them,
///  or nothing for every other form.
///  `&[OsString]` borrows the tokens after the subcommand.
/// Why:
///  The entries-in-the-way question and the outside look ask the same paths of the same form,
///  so one reading of them serves both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writtenPathsOfForm(facts, 'Move', ['-f', 'a.txt', 'b.txt']) === ['b.txt'];
/// ```
fn written_paths_of_form(
    facts: &mut GitFacts,
    command: GuardedCommand,
    region: &[OsString],
) -> Result<Option<Vec<Vec<u8>>>, String> {
    let location: RepositoryLocation = facts.location()?;
    let prefix: Vec<u8> = location.prefix.clone();
    let top: Vec<u8> = worktree_top_bytes(worktree_root(&location.identity));
    let written: Vec<Vec<u8>> = if command == GuardedCommand::Move {
        move_written_paths(region, prefix.as_slice(), top.as_slice())?
    } else if command == GuardedCommand::CheckoutIndex {
        checkout_index_written_paths(
            region,
            index_paths(facts)?.as_slice(),
            prefix.as_slice(),
            top.as_slice(),
        )?
    } else if command == GuardedCommand::ReadTree {
        read_tree_written_paths(facts, region)?
    } else {
        return Ok(None);
    };
    return Ok(Some(written));
}

/// What:
///  The written paths split into those inside the worktree and the places outside it,
///  each as the place reading gives them.
/// Why:
///  A written path that resolves outside the worktree is judged and named where it lies,
///  while one inside it is asked of Git's own listings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// insideAndOutsidePlaces(facts, ['out/a.txt', '../outside/a.txt']) === [['out/a.txt'], ['/abs/outside/a.txt']];
/// ```
fn inside_and_outside_places(
    facts: &mut GitFacts,
    written: Vec<Vec<u8>>,
) -> Result<(Vec<Vec<u8>>, Vec<PathBuf>), String> {
    let places: Vec<WrittenPlace> = places_of_written_paths(facts, written)?;
    let mut inside: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    let mut outside: Vec<PathBuf> = Vec::<PathBuf>::new();
    for place in places {
        match place {
            WrittenPlace::Inside(path) => inside.push(path),
            WrittenPlace::Outside(path) => outside.push(path),
        }
    }
    return Ok((inside, outside));
}

/// What:
///  The paths a `git read-tree` region writes worktree files at,
///  each below the folder its `--prefix` names when it has one.
///  `&[OsString]` borrows the tokens after the subcommand.
/// Why:
///  `read-tree -u --prefix=out/ HEAD` writes `out/a.txt` while the tree holds `a.txt`,
///  so asking about the tree's own names misses the file Git replaces.
///  Git reads a `--prefix` as a folder whether or not the person ended it with a separator.
///  A region with no prefix writes the tree's own paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readTreeWrittenPaths(facts, ['-u', '--prefix=out/', 'HEAD']) === ['out/a.txt'];
/// ```
fn read_tree_written_paths(
    facts: &mut GitFacts,
    region: &[OsString],
) -> Result<Vec<Vec<u8>>, String> {
    // The one reading of a form's tree word, so this question asks for the tree the other questions ask for.
    let Some(target): Option<TargetTree> = target_tree(GuardedCommand::ReadTree, region) else {
        return Ok(Vec::<Vec<u8>>::new());
    };
    let named: &OsStr = target
        .revision
        .as_deref()
        .unwrap_or(OsStr::new("HEAD"));
    // A word Git writes no path for writes nothing below the prefix either.
    let Some(tree): Option<Vec<Vec<u8>>> = paths_the_word_writes(facts, named, target.form)? else {
        return Ok(Vec::<Vec<u8>>::new());
    };
    let Some(mut folder) = read_tree_prefix(region) else {
        return Ok(tree);
    };
    if !folder.is_empty() && !folder.ends_with(b"/") {
        folder.push(b'/');
    }
    let mut written: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(tree.len());
    for path in tree {
        let mut name: Vec<u8> = folder.clone();
        name.extend_from_slice(path.as_slice());
        written.push(name);
    }
    return Ok(written);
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
    let with_directories: Vec<Vec<u8>> = with_ancestors(paths);
    // A directory no form names is left out, so a pathspec never makes Git walk an ignored build folder.
    let asked: Vec<Vec<u8>> =
        super::repository_facts_abort_discard_worktree_entries::paths_a_write_could_replace(
            facts,
            with_directories.as_slice(),
            paths,
        );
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
