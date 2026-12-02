//! What:
//! The unit tests of the command a printed remedy names:
//! one command per scope for a verb with arguments and for one without,
//! and the program every one of them names.
//! Why:
//! The scope word sits between the verb and its arguments,
//! which is the one place a paste reads it,
//! and no scope's command may end in a space.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-command-a-remedy-prints_tests.ts
//! expect(theCommand('repo', 'update', 'cargo:x')).toBe('mpm-shadow update cargo:x');
//! ```

/// Imports `ScopeKind` from `super::super::scope`.
use super::super::scope::ScopeKind;
/// Imports the two scopes and the command builders.
use super::{
    PROGRAM_NAME,
    TREE_PROGRAM_NAME,
    the_command,
    the_command_in_a_checkout,
    the_steps_after_the_record_is_mended,
};

#[test]
fn a_checkouts_command_names_the_verb_with_no_scope_word() {
    // What: `the_command` for a repository run, whose sentence reads exactly as it did before this rule:
    //  the verb alone, then the arguments.
    // Why: `-g` is what a checkout's run never passes, so a checkout's sentence must not grow one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theCommand('repo', 'update', 'cargo:x')).toBe('mpm-shadow update cargo:x');
    // ```
    assert_eq!(
        the_command(ScopeKind::Repo, "update", "cargo:x"),
        "mpm-shadow update cargo:x"
    );
    assert_eq!(
        the_command(ScopeKind::Repo, "install", "--lockfile-only --offline"),
        "mpm-shadow install --lockfile-only --offline"
    );
}

#[test]
fn a_machines_command_carries_the_scope_word_after_its_verb() {
    // What: `the_command` for a machine-wide run: the scope word between the verb and the arguments,
    //  which is where every sentence that already worked printed `-g`
    //  (`package/mpm-shadow/cli/src/toolchain/cargo_installs/the_older_lock_sentence.rs:155`).
    // Why: a pasted command reads the flag in that place, and `update -g cargo:x` is the form the crate prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theCommand('global', 'update', 'cargo:x')).toBe('mpm-shadow update -g cargo:x');
    // ```
    assert_eq!(
        the_command(ScopeKind::Global, "update", "cargo:x"),
        "mpm-shadow update -g cargo:x"
    );
    assert_eq!(
        the_command(ScopeKind::Global, "install", "--lockfile-only --offline"),
        "mpm-shadow install -g --lockfile-only --offline"
    );
}

#[test]
fn a_verb_with_no_arguments_ends_at_its_scope_word() {
    // What: `the_command` called with no arguments, in both scopes.
    // Why: a trailing space inside a Markdown code span is invisible,
    //  and the sentences that print a bare verb (`run \`mpm-shadow update\``) must not end in one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theCommand('global', 'update', '')).toBe('mpm-shadow update -g');
    // ```
    assert_eq!(
        the_command(ScopeKind::Repo, "update", ""),
        "mpm-shadow update"
    );
    assert_eq!(
        the_command(ScopeKind::Global, "update", ""),
        "mpm-shadow update -g"
    );
    assert_eq!(
        the_command(ScopeKind::Global, "list", ""),
        "mpm-shadow list -g"
    );
}

#[test]
fn a_checkouts_own_command_names_the_program_only_a_checkout_has() {
    // What: `the_command_in_a_checkout` for a verb with no arguments and for one with arguments.
    // Why: a worktree's install links this tool's shadow of `mpm` in that worktree's own directory,
    //  and a machine-wide install never puts that name on `PATH`,
    //  so the two scopes cannot share one spelling (M-2 of the second-pass read of `0.2.7-alpha.31`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theCommandInACheckout('install', '')).toBe('mpm install');
    // ```
    assert_eq!(
        the_command_in_a_checkout("install", ""),
        format!("{TREE_PROGRAM_NAME} install")
    );
    assert_eq!(
        the_command_in_a_checkout("update", "cargo:x"),
        format!("{TREE_PROGRAM_NAME} update cargo:x")
    );
    assert!(
        !the_command_in_a_checkout("install", "").ends_with(' '),
        "a command with no arguments ends at its verb"
    );
}

#[test]
fn a_process_that_is_not_this_tool_names_the_command_and_not_a_command_line_it_never_ran() {
    // What: the step a record's repair prints, read from a test process whose argument list is this binary's.
    // Why:
    //  The repair is `mend this by hand, then run that again`,
    //  and the command it names is the run's own argument list, which only the real program has:
    //  a test binary, a library caller or a shim that was handed another program must not have its own
    //  arguments printed as a command a person could paste, so the process that is not `mpm-shadow` or `mpm` gets the
    //  words "the command" instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theStepsAfterTheRecordIsMended()).toBe('then run the command again');
    // ```
    let steps: String = the_steps_after_the_record_is_mended("");
    assert_eq!(steps, "then run the command again");
    assert!(
        !steps.contains('`'),
        "no command line this process never ran is printed as one: {steps}"
    );
    // What: the sentence a run that knows its own command line prints, which is the other arm of the same rule.
    // Why: a caller that passes the command has to get it back inside the backticks, or the mend a person reads would
    //  be followed by words they cannot paste.
    let named: String = the_steps_after_the_record_is_mended("mpm-shadow install -g");
    assert_eq!(named, "then run `mpm-shadow install -g` again");
}

#[test]
fn every_command_names_the_program_both_installs_put_on_path() {
    // What: the program word of both commands, read from `PROGRAM_NAME`.
    // Why: the machine-wide install links the program under this one name
    //  (`package/mpm-shadow/cli/tests/printed_remedy/a_machine_with_both_scopes_installed.rs`'s `SHADOW_PROGRAM`),
    //  so a sentence naming anything else is one a fresh shell cannot find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theCommand('global', 'install', '').startsWith(PROGRAM_NAME + ' ')).toBe(true);
    // ```
    assert_eq!(
        the_command(ScopeKind::Global, "install", ""),
        format!("{PROGRAM_NAME} install -g")
    );
    assert_eq!(
        the_command(ScopeKind::Repo, "install", ""),
        format!("{PROGRAM_NAME} install")
    );
}
