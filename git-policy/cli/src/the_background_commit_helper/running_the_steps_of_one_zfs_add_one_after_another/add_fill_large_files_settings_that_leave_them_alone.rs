//! What:
//!  Whether the settings a new worktree's own Git would read let Git LFS (the large file store)
//!  write a file's whole content at checkout,
//!  and the line-ending settings the same listing holds.
//! Why:
//!  The fill may leave a large file alone only where Git's own checkout would write that content.
//!  Git LFS 3.8.1 writes the short pointer text instead when `GIT_LFS_SKIP_SMUDGE` is set,
//!  when the filter commands skip it,
//!  and when `lfs.fetchinclude` or `lfs.fetchexclude` leave the path out
//!  (`commands/command_smudge.go`,
//!  `commands/command_filter_process.go`,
//!  `config/git_fetcher.go` of git-lfs).
//!  The two keys also count from `.lfsconfig`,
//!  which git-lfs reads from the work tree,
//!  else from the index,
//!  with its includes followed.
//!  Every answer this file cannot give is a refusal,
//!  and the caller then hands every path to Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! refuseSkipSmudge(context); // throws
//! const rules = settingsOfTheNewWorktree(context, cloneRoot, environment); // throws
//! refuseAFetchFilterInLfsconfig(cloneRoot, indexEntries, database); // throws
//! ```

/// What:
///     `run_in` starts one Git command of the conversion step and gives its output;
///     `run_reason` words a failed one;
///     `words` makes the command line's words owned.
/// Why:
///     The configuration is asked the way the checkout that follows is run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runIn, runReason, words } from '../../extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_git_reads.ts';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_git_reads::{
    run_in,
    run_reason,
    words,
};
/// What:
///     `ConversionRules` is what `core.autocrlf` and `core.eol` say,
///     `conversion_rules_from_config` reads it from a configuration listing,
///     and `last_value` answers the entry of a key that wins,
///     as `Option<Option<&[u8]>>`:
///     the outer `None` is "no such key",
///     the inner one a key written without a value.
///     `PathAttributes` is what Git says about one path,
///     and `TextAttribute` and `OutputEnding` are its line-ending answers.
/// Why:
///     A line-ending rule can change what Git writes for a path,
///     and the filter keys are read the way Git reads them:
///     the last one wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConversionRules, OutputEnding, PathAttributes, TextAttribute, conversionRulesFromConfig, lastValue } from '../../extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_rules.ts';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_rules::{
    ConversionRules,
    OutputEnding,
    PathAttributes,
    TextAttribute,
    conversion_rules_from_config,
    last_value,
};
/// What:
///     `ObjectDatabase` reads Git's stored objects in this process.
/// Why:
///     A tracked `.lfsconfig` missing from the work tree is read from the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObjectDatabase } from '../../reading_what_git_saved_on_disk/reading_saved_commits_and_files/the_object_database.ts';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
/// What:
///     The size limit of one object this program reads.
/// Why:
///     It also bounds the read of `.lfsconfig` from the work tree,
///     so both places of that file have one bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OBJECT_SIZE_LIMIT, ObjectKind } from '../../reading_what_git_saved_on_disk/reading_saved_commits_and_files/object_shapes_and_zlib.ts';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
    OBJECT_SIZE_LIMIT,
    ObjectKind,
};
/// What:
///     `ConfigSnapshot` is a parsed `git config --list`;
///     `ConfigEntry` is one line of it.
/// Why:
///     The keys and values are read without a second parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConfigEntry, ConfigSnapshot } from '../../running_the_real_git_program/reading_every_git_setting_once_and_looking_them_up/config_snapshot.ts';
/// ```
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::{
    ConfigEntry,
    ConfigSnapshot,
};
/// What:
///     `GitContext` names the real Git and the variables every child gets;
///     `GitOutput` is one finished run.
/// Why:
///     A variable the caller adds to every child reaches Git LFS too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GitContext, GitOutput } from '../../waits_logs_names_and_checksums_used_everywhere/.../transaction_git_request_and_reply_types.ts';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
/// What:
///     `read_regular_file` reads a plain file up to a bound;
///     `ReadRefusal` says why it could not.
/// Why:
///     A missing `.lfsconfig` is fine and an unreadable one is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRegularFile, ReadRefusal } from '../../waits_logs_names_and_checksums_used_everywhere/.../a_record_read_with_the_reason_it_was_refused.ts';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
/// What:
///     `OsString` is a text the operating system takes as it is,
///     which need not be UTF-8;
///     its sibling `String` must be UTF-8.
/// Why:
///     The environment of a Git child is a list of such pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::ffi::OsString;
/// What:
///     `Path` is a borrowed file path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The clone's root is only lent to this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// The variable that makes Git LFS write pointer texts.
const SKIP_SMUDGE_VARIABLE: &str = "GIT_LFS_SKIP_SMUDGE";

/// The three filter commands `git lfs install` writes (`lfs/attribute.go`,
/// `filterAttribute`).
/// Any other command may write other bytes.
const STOCK_CLEAN: &[u8] = b"git-lfs clean -- %f";
const STOCK_SMUDGE: &[u8] = b"git-lfs smudge -- %f";
const STOCK_PROCESS: &[u8] = b"git-lfs filter-process";

/// The keys that make Git LFS leave paths as pointer texts.
const FETCH_FILTER_KEYS: &[&str] = &["lfs.fetchinclude", "lfs.fetchexclude"];

/// The words one of which a `.lfsconfig` must hold to filter paths:
/// `include` is part of `fetchinclude` and of an `[include]` section,
/// which names another file this check does not follow.
const LFSCONFIG_WORDS: &[&[u8]] = &[b"include", b"fetchexclude"];

/// The file git-lfs reads settings from beside Git's configuration.
const LFSCONFIG_NAME: &str = ".lfsconfig";

/// What:
///     `fn refuse_skip_smudge(context: &GitContext) -> Result<(), String>`.
///     `&GitContext` lends the context without giving it away.
///     `Result<(), String>` is "nothing,
///     or an error text",
///     which is how this language throws.
/// Why:
///     With the variable set,
///     Git's checkout writes pointer texts.
///     The child gets the variable from this process or from the context's additions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseSkipSmudge(context: GitContext): void
/// ```
pub(super) fn refuse_skip_smudge(context: &GitContext) -> Result<(), String> {
    // What: `var_os` answers `Some(value)` when this process has the variable, else `None`; `is_some` asks which.
    // Why:  any value counts: a value Git LFS reads as false only costs the old behaviour.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let named = process.env[SKIP_SMUDGE_VARIABLE] !== undefined;
    // ```
    let mut named: bool = std::env::var_os(SKIP_SMUDGE_VARIABLE).is_some();
    // What: `&context.overlay` borrows the list of (name, value) pairs; `(name, _value)` takes a pair apart.
    // Why:  the pairs are added to every Git child.
    for (name, _value) in &context.overlay {
        if name == SKIP_SMUDGE_VARIABLE {
            named = true;
        }
    }
    if named {
        // What: `Err(format!(..))` is the failure answer; `format!` builds the text like a template literal.
        // Why:  the text is the reason the log shows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`${SKIP_SMUDGE_VARIABLE} is set`);
        // ```
        return Err(format!(
            "{SKIP_SMUDGE_VARIABLE} is set, so Git writes pointer texts"
        ));
    }
    // What: `Ok(())` is the success answer that carries nothing.
    // Why:  nothing here stops the step.
    return Ok(());
}

/// What:
///     Refuse a listing under which Git's checkout can write other bytes than a large file's content.
/// Why:
///     The filter commands must be the stock ones and no fetch filter may be set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseOtherSettings(entries: ConfigEntry[]): void
/// ```
pub(super) fn refuse_other_settings(entries: &[ConfigEntry]) -> Result<(), String> {
    for key in FETCH_FILTER_KEYS {
        if last_value(entries, key).is_some() {
            return Err(format!("{key} is set, so Git LFS may leave pointer texts"));
        }
    }
    // What: `!=` compares the two optional values; `Some(Some(x))` is "the key is set, to x".
    // Why:  the clean command is what made the index's pointer, so it must be the stock one too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (last(entries, 'filter.lfs.clean') !== STOCK_CLEAN) throw new Error(...);
    // ```
    if last_value(entries, "filter.lfs.clean") != Some(Some(STOCK_CLEAN)) {
        return Err(String::from(
            "filter.lfs.clean is not the command git lfs install writes",
        ));
    }
    let process: Option<Option<&[u8]>> = last_value(entries, "filter.lfs.process");
    let smudge: Option<Option<&[u8]>> = last_value(entries, "filter.lfs.smudge");
    if process.is_none() && smudge.is_none() {
        return Err(String::from(
            "no filter writes large files here, so Git writes pointer texts",
        ));
    }
    if process.is_some() && process != Some(Some(STOCK_PROCESS)) {
        return Err(String::from(
            "filter.lfs.process is not the command git lfs install writes",
        ));
    }
    if smudge.is_some() && smudge != Some(Some(STOCK_SMUDGE)) {
        return Err(String::from(
            "filter.lfs.smudge is not the command git lfs install writes",
        ));
    }
    return Ok(());
}

/// What:
///     Ask Git for the whole configuration as the checkout in the new worktree reads it,
///     refuse it where the large files could come out otherwise,
///     and answer its line-ending settings.
///     `environment` points Git at the new worktree's own Git folder and index.
///     `Vec<(OsString, OsString)>` is a growable list of pairs,
///     owned by the callee.
/// Why:
///     The new worktree's settings can differ from the source's
///     (`config.worktree`,
///     `includeIf`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsOfTheNewWorktree(context, cloneRoot, environment): ConversionRules // throws
/// ```
pub(super) fn settings_of_the_new_worktree(
    context: &GitContext,
    clone_root: &Path,
    environment: Vec<(OsString, OsString)>,
) -> Result<ConversionRules, String> {
    // What: `?` hands a failure straight to this function's caller. `&words(..)` lends the words.
    // Why:  a Git that cannot start proves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = runIn(context, cloneRoot, ['config', '--list', '-z', '--show-scope'], undefined, environment);
    // ```
    let output: GitOutput = run_in(
        context,
        clone_root,
        &words(&["config", "--list", "-z", "--show-scope"]),
        None,
        environment,
    )?;
    if output.code != Some(0) {
        return Err(run_reason("`git config --list`", &output));
    }
    // What: `let Some(x) = .. else { .. }` unwraps a present value or runs the block, which must leave.
    //       `false` says the listing was not taken without the caller's global options; this file never uses that fact.
    // Why:  a listing of an unknown shape proves nothing.
    let Some(snapshot) = ConfigSnapshot::parse(output.stdout.as_slice(), false) else {
        return Err(String::from(
            "the configuration listing has an unknown shape",
        ));
    };
    refuse_other_settings(snapshot.entries())?;
    return Ok(conversion_rules_from_config(snapshot.entries()));
}

/// What:
///     Whether these bytes of a `.lfsconfig` hold a word that can filter paths.
///     `to_ascii_lowercase` copies the bytes in lower case;
///     `windows(n)` walks every run of `n` bytes.
/// Why:
///     Git's key names ignore case,
///     and a word search needs no parser of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = (text: string) => WORDS.some((word) => text.toLowerCase().includes(word));
/// ```
fn may_filter_paths(bytes: &[u8]) -> bool {
    let lower: Vec<u8> = bytes.to_ascii_lowercase();
    for word in LFSCONFIG_WORDS {
        for window in lower.windows(word.len()) {
            if window == *word {
                return true;
            }
        }
    }
    return false;
}

/// What:
///     Refuse when `.lfsconfig`,
///     in the work tree or as the index records it,
///     may filter paths.
///     `indexed` is the object name of the index's entry for it,
///     or nothing.
/// Why:
///     Git LFS takes the two fetch keys from that file too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseAFetchFilterInLfsconfig(cloneRoot, indexed: Uint8Array | undefined, database): void
/// ```
pub(super) fn refuse_a_fetch_filter_in_lfsconfig(
    clone_root: &Path,
    indexed: Option<&[u8]>,
    database: &ObjectDatabase,
) -> Result<(), String> {
    let refusal: String = format!("{LFSCONFIG_NAME} may name a fetch filter");
    // What: `match` takes the answer apart by its shape, like a `switch` that must cover every case.
    //       `as u64` widens the number to the bound's type.
    // Why:  only a missing file is as good as a harmless one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { if (mayFilterPaths(readRegularFile(path, LIMIT))) throw refusal; }
    // catch (error) { if (error !== 'missing') throw error; }
    // ```
    match read_regular_file(
        clone_root.join(LFSCONFIG_NAME).as_path(),
        OBJECT_SIZE_LIMIT as u64,
    ) {
        Ok(bytes) => {
            if may_filter_paths(bytes.as_slice()) {
                return Err(refusal);
            }
        }
        Err(ReadRefusal::Missing) => {}
        Err(_) => return Err(format!("{LFSCONFIG_NAME} cannot be read")),
    }
    // What: `if let Some(name) = indexed` runs only when the index records the file.
    // Why:  git-lfs reads the index's copy when the work tree has none.
    if let Some(name) = indexed {
        let harmless: bool = match database.read(name) {
            Some(object) => object.kind == ObjectKind::Blob && !may_filter_paths(&object.bytes),
            None => false,
        };
        if !harmless {
            return Err(refusal);
        }
    }
    return Ok(());
}

/// What:
///     Whether the large file filter is the only thing that converts a path's bytes on the way out.
///     `&PathAttributes` and `&ConversionRules` lend both values.
/// Why:
///     Git's checkout writes the filter's own output only then:
///     a line-ending rule,
///     an encoding or `ident` runs before the filter and changes what it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onlyLargeFileFilter = (attributes, rules) => attributes.largeFileFilter && !converting && outputEnding(actionOf(attributes)) !== 'crlf';
/// ```
pub(super) fn only_the_large_file_filter_converts(
    attributes: &PathAttributes,
    rules: &ConversionRules,
) -> bool {
    return attributes.large_file_filter
        && !attributes.encoding
        && !attributes.ident
        && attributes.text != TextAttribute::Other
        && rules.output_ending(rules.action_of(attributes.text, attributes.crlf, attributes.eol))
            != OutputEnding::Crlf;
}
