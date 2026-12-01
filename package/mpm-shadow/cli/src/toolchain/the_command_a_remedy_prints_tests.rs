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

/// Imports the two scopes and the command builder.
use super::{
    PROGRAM_NAME,
    the_command,
};
/// Imports `ScopeKind` from `super::super::scope`.
use super::super::scope::ScopeKind;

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
