//! What:
//!  The `shallow-fetch` policy:
//!  a `git fetch` or `git pull` that would make a repository with linked worktrees shallow is refused.
//! Why:
//!  All worktrees of a repository share one Git directory,
//!  so one `--depth` in one of them hides the history from every one
//!  (issue 7298).
//!  A repository that is shallow already,
//!  as on a CI runner,
//!  has nothing left to keep,
//!  and one without linked worktrees cuts only its own history.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkShallowFetch(facts, effectiveWord, region, notices);
//! ```

/// Import the question every check asks about the repository.
/// What:
///  A trait,
///  which is TS's interface:
///  the facts a policy may read.
/// Why:
///  The check needs where the shared Git directory is,
///  and a test can script the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryFacts } from './the-facts-a-repository-reads';
/// ```
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Import what one check answers.
/// What:
///  A record of findings.
/// Why:
///  The engine reads it from every check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PolicyOutcome } from './running-policies-in-order';
/// ```
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// Import the answer "nothing found".
/// What:
///  A function returning an empty outcome.
/// Why:
///  Every command this check does not refuse gets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clean } from './the-answers-a-policy-gives';
/// ```
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::clean;
/// Import the answer "one finding about the command".
/// What:
///  A function taking a code and a sentence.
/// Why:
///  It is how the command is refused before Git runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rejected } from './the-answers-a-policy-gives';
/// ```
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::rejected;
/// Import the question which Git directory all worktrees share.
/// What:
///  A function that answers that directory,
///  or nothing outside a repository.
/// Why:
///  `shallow` and the list of linked worktrees stand in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commonDirectory } from './worktree-identity';
/// ```
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::common_directory;
/// Import the reading of the typed options.
/// What:
///  A function answering which words would cut history.
/// Why:
///  It reads them as Git does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { optionsThatCutHistory } from './command-fetch';
/// ```
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_fetch::options_that_cut_history;
/// Import the spelling that lets one command through.
/// What:
///  A text constant.
/// Why:
///  The refusal names it,
///  and the table of controls reads the same constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHALLOW_FETCH_ESCAPE_HATCH } from './escape-hatch-spellings';
/// ```
use crate::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::SHALLOW_FETCH_ESCAPE_HATCH;
/// Import raw text of the operating system.
/// What:
///  `OsString` is owned text of raw bytes (its sibling `String` must be UTF-8).
/// Why:
///  The words of the command are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: process.argv entries.
/// ```
use std::ffi::OsString;
/// Import the borrowed form of a file path.
/// What:
///  `Path` is a borrowed path (its owned sibling is `PathBuf`).
/// Why:
///  The shared directory is only looked into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// The finding code of a fetch or pull refused for cutting history.
/// `&str` is borrowed text (its owned sibling is `String`),
/// here baked into the program.
pub(crate) const SHALLOW_FETCH_CODE: &str = "cuts-shared-history";

/// What:
///  Whether the shared Git directory registers at least one linked worktree.
///  `&Path` borrows the directory;
///  `bool` is true or false.
/// Why:
///  Without one,
///  a shallow history is seen by nobody but the person who asked for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasLinkedWorktrees = (common: string) => readdirSync(join(common, 'worktrees')).length > 0;
/// ```
fn has_linked_worktrees(common: &Path) -> bool {
    // What: `read_dir` returns a `Result`: the listing, or why the folder could not be listed. `let Ok(..) = .. else`
    //       takes the listing or returns early. `mut` lets the listing advance.
    // Why:  Git makes `worktrees/` with the first linked worktree; where it cannot be listed, none is known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries; try { entries = readdirSync(folder); } catch { return false; }
    // ```
    let Ok(mut entries) = std::fs::read_dir(common.join("worktrees")) else {
        return false;
    };
    // `.next().is_some()` asks whether the listing holds a first entry.
    return entries.next().is_some();
}

/// What:
///  The sentence of the refusal.
///  `&[&str]` borrows the option names found;
///  `String` is owned text,
///  built here.
/// Why:
///  A person has to learn what would happen,
///  to whom,
///  and every way on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = (word: string, options: string[], common: string): string => `...`;
/// ```
fn refusal(
    word: &str,
    options: &[&str],
    common: &Path,
) -> String {
    // What: `format!` fills each `{}` in turn; `.join(", ")` glues the names; `.display()` prints a path.
    // Why:  One sentence that names the command, the harm and the ways on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `git ${word} ${options.join(', ')} would ...`;
    // ```
    return format!(
        "git {word} with {} would make this repository shallow, which cuts the history for every worktree that shares {}. \
         Leave the option out, or fetch in a clone or a scratch repository. If you mean to cut it for all of them, pass \
         {SHALLOW_FETCH_ESCAPE_HATCH} directly after the subcommand (git {word} {SHALLOW_FETCH_ESCAPE_HATCH} ...).",
        options.join(", "),
        common.display(),
    );
}

/// What:
///  The check over one invocation.
///  `&mut dyn RepositoryFacts` lends any provider of facts for writing;
///  `&[u8]` borrows the command word;
///  `&mut Vec<String>` lends the list of notices to add to.
/// Why:
///  The repository is asked only after the words are found to cut,
///  so every other command costs nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkShallowFetch(facts, effectiveWord, region, notices): PolicyOutcome;
/// ```
pub(crate) fn check_shallow_fetch(
    facts: &mut dyn RepositoryFacts,
    effective_word: &[u8],
    region: &[OsString],
    notices: &mut Vec<String>,
) -> PolicyOutcome {
    // `Vec<&str>` is an owned list of borrowed names; empty means Git may run.
    let options: Vec<&str> = options_that_cut_history(effective_word, region);
    if options.is_empty() {
        return clean();
    }
    // What: `match` unpacks the `Result` of the question where this command runs. `.push` appends one notice.
    // Why:  A location that cannot be read is not a reason to block; the person is told the check did not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let location; try { location = facts.location(); } catch (reason) { notices.push(...); return clean(); }
    // ```
    let location = match facts.location() {
        Ok(found) => found,
        Err(reason) => {
            notices.push(format!(
                "Whether this command would cut the history of linked worktrees was not checked: {reason}"
            ));
            return clean();
        }
    };
    // `let Some(..) = .. else` takes the directory or returns: outside a repository Git itself refuses.
    let Some(common) = common_directory(&location.identity) else {
        return clean();
    };
    // Shallow already: there is no whole history left to keep.
    if common.join("shallow").exists() || !has_linked_worktrees(common) {
        return clean();
    }
    // `String::from_utf8_lossy` reads the word's bytes as text; the word is `fetch` or `pull` here.
    let word = String::from_utf8_lossy(effective_word);
    return rejected(
        SHALLOW_FETCH_CODE,
        refusal(&word, options.as_slice(), common),
    );
}
