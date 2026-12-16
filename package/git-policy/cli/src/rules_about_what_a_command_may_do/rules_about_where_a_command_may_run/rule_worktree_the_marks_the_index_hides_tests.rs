//! What:
//!  The forms that write over an entry the index marks,
//!  and the forms that leave it,
//!  read from their own regions.
//! Why:
//!  The guard asks Git about the work behind a mark only for the forms that write it,
//!  so a form read the wrong way either costs a Git question for nothing
//!  or lets the person's bytes go with no refusal.
//!  Each expectation here is Git's own behaviour,
//!  measured with Git 2.56.1 in throwaway repositories.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(marksTheFormWritesOver('ReadTree', ['--reset', '-u', 'topic'])).toEqual({ assumeUnchanged: true, skipWorktree: false });
//! ```

use super::{
    MarksTheFormWritesOver,
    marks_the_form_writes_over,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use std::ffi::OsString;

/// What:
///  One region as the tokens the guard reads it as.
/// Why:
///  The rule reads the tokens after the command word,
///  never the whole command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const region = ['--reset', '-u', 'topic'].map((one) => Buffer.from(one));
/// ```
fn region_of(words: &[&str]) -> Vec<OsString> {
    let mut region: Vec<OsString> = Vec::<OsString>::with_capacity(words.len());
    for word in words {
        region.push(OsString::from(*word));
    }
    return region;
}

/// What:
///  An answer with neither mark written.
/// Why:
///  Most forms of the closed set write no worktree file over an entry,
///  and the control names that shape once instead of repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTHING = { assumeUnchanged: false, skipWorktree: false };
/// ```
const NOTHING: MarksTheFormWritesOver = MarksTheFormWritesOver {
    assume_unchanged: false,
    skip_worktree: false,
};

/// What:
///  An answer that writes the assume-unchanged entries and leaves the skip-worktree ones.
/// Why:
///  Every form that writes worktree files over the index does that for an assume-unchanged entry,
///  and only the spellings naming skip-worktree entries write those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASSUME_ONLY = { assumeUnchanged: true, skipWorktree: false };
/// ```
const ASSUME_ONLY: MarksTheFormWritesOver = MarksTheFormWritesOver {
    assume_unchanged: true,
    skip_worktree: false,
};

/// What:
///  An answer that writes both marks.
/// Why:
///  Three spellings tell Git to write the entries it marks skip-worktree as well,
///  and each of them writes the assume-unchanged ones too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOTH = { assumeUnchanged: true, skipWorktree: true };
/// ```
const BOTH: MarksTheFormWritesOver = MarksTheFormWritesOver {
    assume_unchanged: true,
    skip_worktree: true,
};

/// What:
///  A `git reset` writes the worktree over a marked entry with `--hard` alone,
///  and its other two worktree modes leave the marked file where it is.
/// Why:
///  Measured with Git 2.56.1:
///  `reset --hard topic` replaced the marked file and `reset --keep` and `reset --merge` left it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(marksTheFormWritesOver('ResetHard', ['--hard', 'topic']).assumeUnchanged).toBe(true);
/// ```
#[test]
fn a_reset_writes_the_marked_file_only_with_hard() {
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::ResetHard,
            region_of(&["--hard", "topic"]).as_slice()
        ),
        ASSUME_ONLY
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::ResetHard,
            region_of(&["--keep", "topic"]).as_slice()
        ),
        NOTHING
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::ResetHard,
            region_of(&["--merge", "topic"]).as_slice()
        ),
        NOTHING
    );
    // A region Git refuses is read as writing nothing, because Git then runs nothing.
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::ResetHard,
            region_of(&["--hard", "--no-such-option"]).as_slice()
        ),
        NOTHING
    );
}

/// What:
///  A forced checkout or path checkout writes a marked entry,
///  and the spelling naming skip-worktree entries writes those as well.
/// Why:
///  Measured with Git 2.56.1:
///  `checkout --force topic` and `checkout -- f.txt` replaced the marked file,
///  and `checkout --ignore-skip-worktree-bits -- f.txt` replaced a skip-worktree entry's file
///  where `checkout -- f.txt` refused the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(marksTheFormWritesOver('CheckoutPaths', ['--ignore-skip-worktree-bits', '--', 'f.txt']).skipWorktree).toBe(true);
/// ```
#[test]
fn a_checkout_writes_a_marked_entry_and_its_own_spelling_writes_a_skip_worktree_one() {
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::CheckoutPaths,
            region_of(&["--force", "topic"]).as_slice()
        ),
        ASSUME_ONLY
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::CheckoutPaths,
            region_of(&["--ignore-skip-worktree-bits", "--", "f.txt"]).as_slice()
        ),
        BOTH
    );
    // The abbreviation Git accepts is the same spelling.
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::CheckoutPaths,
            region_of(&["--ignore-skip-worktree", "--", "f.txt"]).as_slice()
        ),
        BOTH
    );
    // A path that begins with the option's own name after `--` is a path, never the option.
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::CheckoutPaths,
            region_of(&["--", "--ignore-skip-worktree-bits"]).as_slice()
        ),
        ASSUME_ONLY
    );
}

/// What:
///  A `git restore` names skip-worktree entries with one long option,
///  which Git accepts abbreviated,
///  and a token after `--` is a path.
/// Why:
///  Measured with Git 2.56.1:
///  `restore --ignore-skip-worktree-bits -- f.txt` replaced the entry's file and `restore -- f.txt` refused it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(marksTheFormWritesOver('RestoreWorktree', ['--ignore-skip-worktree-bits', '--', 'f.txt']).skipWorktree).toBe(true);
/// ```
#[test]
fn a_restore_names_skip_worktree_entries_with_its_own_long_option() {
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::RestoreWorktree,
            region_of(&["--", "f.txt"]).as_slice()
        ),
        ASSUME_ONLY
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::RestoreWorktree,
            region_of(&["--ignore-skip-worktree-bits", "--", "f.txt"]).as_slice()
        ),
        BOTH
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::RestoreWorktree,
            region_of(&["--", "--ignore-skip-worktree-bits"]).as_slice()
        ),
        ASSUME_ONLY
    );
}

/// What:
///  A `git read-tree` writes worktree files only with `-u`,
///  and a forced checkout-index writes a marked entry unless its prefix writes beside the worktree.
/// Why:
///  Measured with Git 2.56.1:
///  `read-tree --reset topic` wrote the index alone and left the marked file,
///  `read-tree --reset -u topic` replaced it,
///  `checkout-index --force --all` replaced it,
///  and `checkout-index --force --prefix=out/ --all` left it and wrote under `out/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(marksTheFormWritesOver('ReadTree', ['--reset', 'topic'])).toEqual(NOTHING);
/// ```
#[test]
fn a_read_tree_writes_only_with_update_and_a_checkout_index_only_in_the_worktree() {
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::ReadTree,
            region_of(&["--reset", "topic"]).as_slice()
        ),
        NOTHING
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::ReadTree,
            region_of(&["--reset", "-u", "topic"]).as_slice()
        ),
        ASSUME_ONLY
    );
    // `git read-tree` has no `--update` (measured with Git 2.56.1: `error: unknown option `update'`),
    //  so a region that spells one is refused by Git and writes nothing.
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::ReadTree,
            region_of(&["--reset", "--update", "topic"]).as_slice()
        ),
        NOTHING
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::CheckoutIndex,
            region_of(&["--force", "--all"]).as_slice()
        ),
        ASSUME_ONLY
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::CheckoutIndex,
            region_of(&["--force", "--all", "--ignore-skip-worktree-bits"]).as_slice()
        ),
        BOTH
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::CheckoutIndex,
            region_of(&["--force", "--prefix=out/", "--all"]).as_slice()
        ),
        NOTHING
    );
    // A prefix that joins the path to itself writes the entry after all.
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::CheckoutIndex,
            region_of(&["--force", "--prefix=./", "--all"]).as_slice()
        ),
        ASSUME_ONLY
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::CheckoutIndex,
            region_of(&["--force", "--prefix=", "--all"]).as_slice()
        ),
        ASSUME_ONLY
    );
}

/// What:
///  The forms that delete or replace a named path write a marked entry,
///  and every other form of the closed set writes neither mark.
/// Why:
///  `rm --force` deleted a marked file and `mv --force` replaced the marked destination
///  (measured with Git 2.56.1),
///  while a clean,
///  a stash,
///  the two forms that only move `HEAD`,
///  the two that write the index alone
///  and every abort write no worktree file over an indexed entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(marksTheFormWritesOver('Remove', ['--force', '--', 'f.txt'])).toEqual(ASSUME_ONLY);
/// ```
#[test]
fn the_forms_that_delete_or_replace_a_path_write_a_marked_entry() {
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::Remove,
            region_of(&["--force", "--", "f.txt"]).as_slice()
        ),
        ASSUME_ONLY
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::Move,
            region_of(&["--force", "g.txt", "f.txt"]).as_slice()
        ),
        ASSUME_ONLY
    );
    assert_eq!(
        marks_the_form_writes_over(
            GuardedCommand::SwitchForce,
            region_of(&["--discard-changes", "topic"]).as_slice()
        ),
        ASSUME_ONLY
    );
    for command in [
        GuardedCommand::Stash,
        GuardedCommand::StashDrop,
        GuardedCommand::Clean,
        GuardedCommand::CleanIgnored,
        GuardedCommand::CleanIgnoredOnly,
        GuardedCommand::ResetMixed,
        GuardedCommand::RestoreStaged,
        GuardedCommand::CheckoutMove,
        GuardedCommand::SwitchMove,
        GuardedCommand::AbortMerge,
        GuardedCommand::AbortRebase,
        GuardedCommand::AbortPick,
        GuardedCommand::AbortAm,
        GuardedCommand::SkipRebase,
        GuardedCommand::SkipPick,
        GuardedCommand::SkipAm,
    ] {
        assert_eq!(
            marks_the_form_writes_over(command, region_of(&["--hard", "-u", "--all"]).as_slice()),
            NOTHING,
            "{command:?}"
        );
    }
}

/// What:
///  A forced `git rm` writes the entries the index marks skip-worktree only when its own options leave
///  `--sparse` enabled and `--cached` disabled,
///  in every spelling Git accepts for them.
/// Why:
///  Measured with Git 2.56.1: `git rm -f --sparse s.txt` deletes an edit behind skip-worktree while
///  `git rm -f --sparse --cached s.txt` leaves the worktree file alone, the shortest abbreviation of
///  `--sparse` is `--s`, `--no-sparse` and `--no-cached` turn each off, the last use wins,
///  a token after `--` is a path, and the value of `--pathspec-from-file` is never an option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(marksTheFormWritesOver('Remove', ['-f', '--sparse', 's.txt'])).toEqual(BOTH);
/// ```
#[test]
fn a_forced_removal_writes_skip_worktree_entries_only_when_sparse_is_on_and_cached_is_off() {
    for (values, expected) in [
        (vec!["-f", "--sparse", "s.txt"], BOTH),
        (vec!["--force", "--sparse", "--", "s.txt"], BOTH),
        (vec!["-rf", "--sp", "s.txt"], BOTH),
        (vec!["-f", "--s", "s.txt"], BOTH),
        (vec!["-f", "--no-sparse", "--sparse", "s.txt"], BOTH),
        (vec!["-f", "--sparse", "--no-sparse", "--s", "s.txt"], BOTH),
        (vec!["-f", "--sparse", "--no-cached", "s.txt"], BOTH),
        (
            vec!["-f", "--cached", "--no-cached", "--sparse", "s.txt"],
            BOTH,
        ),
        (
            vec!["-f", "--sparse", "--cached", "--no-cached", "s.txt"],
            BOTH,
        ),
        (vec!["-f", "s.txt"], ASSUME_ONLY),
        (vec!["-f", "--no-sparse", "s.txt"], ASSUME_ONLY),
        (vec!["-f", "--sparse", "--no-sparse", "s.txt"], ASSUME_ONLY),
        (vec!["-f", "--sparse", "--cached", "s.txt"], ASSUME_ONLY),
        (vec!["-f", "--cached", "--sparse", "s.txt"], ASSUME_ONLY),
        (
            vec!["-f", "--sparse", "--no-cached", "--cached", "s.txt"],
            ASSUME_ONLY,
        ),
        (vec!["-f", "--", "--sparse"], ASSUME_ONLY),
        (vec!["-f", "--pathspec-from-file", "--sparse"], ASSUME_ONLY),
        (vec!["-f", "--sparse=1", "s.txt"], ASSUME_ONLY),
        (vec!["-f", "--sparse-checkout", "s.txt"], ASSUME_ONLY),
    ] {
        assert_eq!(
            marks_the_form_writes_over(
                GuardedCommand::Remove,
                region_of(values.as_slice()).as_slice()
            ),
            expected,
            "{values:?}"
        );
    }
}

/// What:
///  Every form of the closed set answers for a region it carries nothing of,
///  and the forms whose arm is unconditional write a marked entry whatever the region says.
/// Why:
///  The set grows,
///  and a form added without an arm here would be read as writing nothing,
///  which is the answer that lets a loss through;
///  `RestoreWorktree` and `CheckoutPaths` restore or write whatever their paths name,
///  `SwitchForce`,
///  `Remove` and `Move` were decided as overwriting by the guard itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const command of ALL_GUARDED_COMMANDS) marksTheFormWritesOver(command, []);
/// ```
#[test]
fn every_guarded_form_answers_for_an_empty_region() {
    for command in GuardedCommand::ALL {
        let expected: MarksTheFormWritesOver = match *command {
            GuardedCommand::CheckoutPaths
            | GuardedCommand::RestoreWorktree
            | GuardedCommand::SwitchForce
            | GuardedCommand::Remove
            | GuardedCommand::Move
            | GuardedCommand::CheckoutIndex => ASSUME_ONLY,
            _ => NOTHING,
        };
        assert_eq!(
            marks_the_form_writes_over(*command, &[]),
            expected,
            "{command:?}"
        );
    }
}
