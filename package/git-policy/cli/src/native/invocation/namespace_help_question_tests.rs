//! What:
//!  The controls of `asks_for_the_namespace_help`:
//!  the question in both spellings of its namespace word and both spellings of its flag,
//!  the words around them that are not the question,
//!  and the words that merely look like it.
//! Why:
//!  The answer decides whether the wrapper's start makes its pass over the repository's Git directories,
//!  so a `true` where the invocation is not the help question would leave a lock no command clears,
//!  and a `false` where it is would put back the walk this question does not need.
//!  Every case below is a real spelling of a wrapper invocation: each arm's words are what a person or a launcher
//!  types after `git`.
//!
//! These controls read no repository and start no child: the answer is a decision over words alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('asksForTheNamespaceHelp', () => { it('takes the question in either spelling', () => { ... }); });
//! ```

/// What:
///  `super::asks_for_the_namespace_help` is the reader under control.
/// Why:
///  Each case below is one answer of that reader, and naming it here is what makes the controls its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asksForTheNamespaceHelp } from './namespace_help_question.ts';
/// ```
use super::asks_for_the_namespace_help;

/// What:
///  `COMMAND_WORD` holds both spellings of the namespace word:
///  `current` is `monochromatic-git-policy-cli` and `earlier` is the retired `cli-git`,
///  and a `&'static str` is text baked into the program for its whole run (the sibling `String` is owned and growable).
/// Why:
///  Both spellings print the same constant and pay the same walk, so both must be taken by every control below, and
///  naming them here keeps a control from pinning text the release could reword without a defect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND_WORD } from '../wrapper_names_old_and_new.ts';
/// ```
use crate::wrapper_names_old_and_new::COMMAND_WORD;

/// What:
///  `OsString` is owned operating-system text of raw bytes, and `OsString::from` builds one from a plain text literal;
///  the sibling `&str` borrows text that already exists and so cannot be built from a list at run time.
/// Why:
///  The reader takes the words a caller's own arguments are, so a control has to build those words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  The two flag spellings the namespace's grammar answers with its help, as the control's own list.
///  A `&[&str]` is a fixed list of borrowed text; the sibling `[&str; 2]` bakes the count into the type as a number every
///  added entry has to edit.
/// Why:
///  The reader no longer holds a list of spellings, because it asks the grammar, so the control has to name the spellings
///  it walks, and each entry of this list is checked against the reader below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELP_FLAGS: readonly string[] = ['--help', '-h'];
/// ```
const HELP_FLAGS: &[&str] = &["--help", "-h"];

/// What:
///  `fn words_of(words: &[&str]) -> Vec<OsString>` turns a list of plain words into the arguments a caller would have.
///  `&[&str]` borrows a fixed list of borrowed text; `Vec<OsString>` is an owned list the reader may be handed.
/// Why:
///  Every control below writes its case as the words a person types, and this is the one place that turns them into the
///  type the reader takes, so no control builds an argument vector its own way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsOf = (words: readonly string[]): OsString[] => words.map((w) => OsString.from(w));
/// ```
fn words_of(words: &[&str]) -> Vec<OsString> {
    // What: `Vec::new()` is an empty owned list, and `mut` is what lets the loop below push into it.
    // Why:  The answer is built one word at a time from the caller's list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const built: OsString[] = [];
    // ```
    let mut built: Vec<OsString> = Vec::new();
    // What: `for word in words` iterates the borrowed words, yielding each as a `&&str` that `*` reads as a `&str`.
    // Why:  One push per word keeps the order the person typed, which is what the reader reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const word of words) built.push(OsString.from(word));
    // ```
    for word in words {
        built.push(OsString::from(*word));
    }
    // What: The tail expression hands the built list to the caller; no `;` means this is the return value.
    // Why:  The controls below need the list the reader takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return built;
    // ```
    built
}

/// What:
///  `#[test] fn` declares one control the test runner runs by name; this crate's Rust tests are functions, not the
///  `describe`/`it` shape its TypeScript tests use, so every case is a function whose name is the sentence it proves.
/// Why:
///  A failing name is what tells a reader which spelling broke, and the runner prints exactly this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('takes the question in either spelling of its word and its flag', () => { ... });
/// ```
#[test]
fn takes_the_question_in_either_spelling_of_its_word_and_its_flag() {
    // What: `for namespace in [..]` walks the two spellings of the namespace word, and the inner loop walks every help
    //  spelling the control's own list holds; `assert!` fails the control with the message it is given.
    // Why:  Four spellings reach one answer, and a control that named one of them would pass while another answered
    //  `false`, which is the walk this question does not need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const namespace of [COMMAND_WORD.current, COMMAND_WORD.earlier])
    //   for (const flag of HELP_FLAGS)
    //     expect(asksForTheNamespaceHelp(wordsOf([namespace, flag]))).toBe(true);
    // ```
    for namespace in [COMMAND_WORD.current, COMMAND_WORD.earlier] {
        for flag in HELP_FLAGS {
            assert!(
                asks_for_the_namespace_help(words_of(&[namespace, flag]).as_slice()),
                "{} {} is the namespace's help question",
                namespace,
                flag
            );
        }
    }
}

/// What:
///  `#[test] fn reads_the_question_behind_a_global_option` proves that a global option before the namespace word does
///  not hide it: `git -C /x monochromatic-git-policy-cli --help` is the same question as the bare one.
/// Why:
///  A launcher asks the question in the folder the session would work in with the arguments it would give, and a prefix
///  the reader did not see through would make the walk run again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads the question behind a global option', () => { expect(asksForTheNamespaceHelp(wordsOf(['-C', '/x', 'monochromatic-git-policy-cli', '--help']))).toBe(true); });
/// ```
#[test]
fn reads_the_question_behind_a_global_option() {
    // What: The words are a global option, its value, the namespace word and the help flag; `-C /x` is Git's own
    //  "change to this folder" option, which the namespace word may follow.
    // Why:  This is the spelling a launcher uses when it asks in a folder that is not this process's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = wordsOf(['-C', '/x', COMMAND_WORD.current, '--help']);
    // ```
    let args: Vec<OsString> = words_of(&["-C", "/x", COMMAND_WORD.current, "--help"]);
    assert!(asks_for_the_namespace_help(args.as_slice()),);
}

/// What:
///  `#[test] fn refuses_every_word_that_is_not_the_question` walks the invocations that must keep the pass:
///  Git's own help, the namespace's commands, a namespace word with a word after the flag, a namespace word alone,
///  a word before the namespace word that is no global option, and an ordinary Git command.
/// Why:
///  A `true` here would skip the pass for an invocation that reads the repository, which is the one outcome this answer
///  must never give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('is false for every other invocation', () => { for (const args of cases) expect(asksForTheNamespaceHelp(wordsOf(args))).toBe(false); });
/// ```
#[test]
fn refuses_every_word_that_is_not_the_question() {
    // What: `&[&[&str]]` is a borrowed list of borrowed lists of words: one real invocation per entry, each written the
    //  way a person types it; the sibling `Vec<Vec<String>>` would own and copy them for nothing.
    // Why:  One walk over every case keeps a case from being added to one branch and forgotten in another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases: readonly (readonly string[])[] = [ ['--help'], [COMMAND_WORD.current, 'check', '--all'], ... ];
    // ```
    let cases: &[&[&str]] = &[
        // Git's own help, which the wrapper forwards to Git and which therefore reads the repository.
        &["--help"],
        // The namespace's `check`, which reads the repository.
        &[COMMAND_WORD.current, "check", "--all"],
        // The namespace's `doctor`, which reads the repository.
        &[COMMAND_WORD.current, "doctor"],
        // A namespace command followed by the help flag: the grammar answers the command's own help, not the namespace's,
        // so only the namespace word tells this apart from the question, and the pass must run.
        &[COMMAND_WORD.current, "doctor", "--help"],
        // The namespace word alone, which its grammar refuses without touching a repository: the pass stays in place
        // rather than being skipped for an invocation this reader has not been shown to answer.
        &[COMMAND_WORD.current],
        // A word after the help flag, which the grammar refuses: the same reasoning.
        &[COMMAND_WORD.current, "--help", "extra"],
        // A word before the namespace word that is no global option, so the layout names no command.
        &["not-a-namespace-word", COMMAND_WORD.current, "--help"],
        // Git's own `check` and `fix`, which are no Git commands: their words are the namespace's command words, so the
        // grammar alone would answer help for them and only the namespace word tells them apart from the question.
        // They reach Git, which reads the repository, so the pass must run.
        &["check", "--help"],
        &["fix", "--help"],
        // An ordinary Git command.
        &["commit", "--message", "x"],
    ];
    // What: `for words in cases` yields each case as a borrowed list, and `*words` reads what the borrowed reference
    //  points at, which is the `&[&str]` the helper takes.
    // Why:  Every case must answer `false`, and the message names the one that did not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const words of cases) expect(asksForTheNamespaceHelp(wordsOf(words)), JSON.stringify(words)).toBe(false);
    // ```
    for words in cases {
        assert!(
            !asks_for_the_namespace_help(words_of(*words).as_slice()),
            "{:?} is not the namespace's help question",
            words
        );
    }
}
