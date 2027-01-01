//! What:
//! The reader a control uses for the command a printed line presents:
//! the text between two backticks,
//! and the words a POSIX shell's own parser makes of it,
//! read without running any of them.
//! Why:
//! The claim a printed command has to hold is about the shell a person pastes into,
//! not about the printer:
//! a path holding a space must arrive as one word,
//! a quote must not end a word,
//! a `;`,
//! a `$( )` or a backquote must run nothing,
//! and a line break must not end the line.
//! Comparing the printed text with a string the printer built would prove only that the printer
//! prints what the printer prints,
//! so the words come from the parser here,
//! and that parser is held against `bash`'s own reading of the same text
//! (`the_parser_reads_the_words_a_real_shell_reads`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printed_remedy/the_words_a_shell_makes_of_a_printed_command.ts
//! export const HOSTILE_VALUES: readonly string[]
//! export function commandsALinePrints(line: string): string[]
//! export function theWords(printed: string): Buffer[] // throws on live shell syntax
//! export function theWordsFromBash(printed: string): Buffer[]
//! ```

/// Imports the command and the standard streams of the shell the parser is held against.
use std::process::{
    Command,
    Output,
};

/// What:
/// The awkward values every printed path and every printed command is tried with,
/// each one a text a file name may legally hold.
/// Why:
/// A space splits a word,
/// a single quote and a double quote change which quoting a reader thinks it is inside,
/// a line break ends the line a person sees,
/// an escape character changes how a terminal shows the rest of the line,
/// and `$( )`,
/// `;`,
/// `$` and a soft hyphen are the four shapes a word can run something or change its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOSTILE_VALUES: readonly string[] = ['a space', "it's", 'a "double" quote', 'a\nline', 'an\u{1b}[31mescape'];
/// ```
pub(crate) const HOSTILE_VALUES: [&str; 7] = [
    "a space",
    "it's",
    "a \"double\" quote",
    "a\nline",
    "an\u{1b}[31mescape",
    "a $dollar $(id) sign",
    "a soft\u{00ad}hyphen",
];

/// What:
/// The commands one printed line presents,
/// each the text between two backticks,
/// in the order the line prints them.
/// Why:
/// Every line of this crate that tells a person to run something puts the command inside backticks,
/// so a control takes the command from the line it read rather than from a command it composed itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandsALinePrints = (line: string): string[] => line.split('`').filter((_, at) => at % 2 === 1);
/// ```
pub(crate) fn commands_a_line_prints(line: &str) -> Vec<String> {
    let mut commands: Vec<String> = Vec::new();
    let mut parts = line.split('`');
    // What: the prose before the first backtick, which is not a command.
    // Why: the parts alternate prose and command, so the first part is dropped and every other one after it
    //  is a command.
    parts.next();
    let mut take_command: bool = true;
    for part in parts {
        if take_command {
            commands.push(part.to_string());
        }
        // What: the toggle, which makes the next part prose.
        // Why: a line presents one command between each pair of backticks.
        take_command = !take_command;
    }
    return commands;
}

/// What:
/// The command of one printed line that begins with `opening`,
/// as the line printed it,
/// from that word to the backtick that closes it.
/// Why:
/// A line names two or three commands and a control judges one,
/// so asking for it by the words it opens with keeps the control from naming the rest of the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandOf = (line: string, opening: string): string => {
///   const start = line.indexOf(opening);
///   return line.slice(start, line.indexOf('`', start));
/// };
/// ```
pub(crate) fn command_of(
    line: &str,
    opening: &str,
) -> String {
    let Some(start) = line.find(opening) else {
        panic!("the line {line:?} prints no command that opens with {opening:?}");
    };
    let Some(end) = line[start..].find('`') else {
        panic!("the command that opens with {opening:?} is never closed in {line:?}");
    };
    return String::from(&line[start..start + end]);
}

/// What:
/// The words a POSIX shell gives a program for one printed command's text,
/// with every quoting form removed and nothing run,
/// through the shared fixture that reads the escaped `"$(printf '...')"` run and refuses any other command substitution.
/// Why:
/// The printed text is the whole of what a person pastes,
/// so its words are what the program receives,
/// and the shared quoting crate writes a control byte or a line break on one line through that exact run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWords(printed: string): Buffer[] // throws on an unquoted metacharacter
/// ```
pub(crate) fn the_words(printed: &str) -> Result<Vec<Vec<u8>>, String> {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::the_words(printed);
}

/// What:
/// The words a real `bash` makes of one printed command's text,
/// through `set --`,
/// which assigns the positional parameters and starts nothing.
/// Why:
/// The parser above is only as good as its agreement with the shell a person pastes into,
/// and this is that shell's own reading of the same bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fromBash = (printed: string): Buffer[] => execFileSync('bash', ['--norc', '--noprofile', '-c', `set -- ${printed}; for w in "$@"; do printf '%s\\0' "$w"; done`]);
/// ```
pub(crate) fn the_words_from_bash(printed: &str) -> Vec<Vec<u8>> {
    // What: the script, whose `for` loop writes each positional parameter and a NUL after it.
    // Why: a NUL is the one byte a path cannot hold, so it is the separator that cannot appear inside a word.
    let script: String =
        format!("set -- {printed}\nfor word in \"$@\"; do printf '%s\\0' \"$word\"; done");
    let ran: Output = Command::new("bash")
        .arg("--norc")
        .arg("--noprofile")
        .arg("-c")
        .arg(script.as_str())
        .output()
        .expect("bash runs");
    assert!(
        ran.status.success(),
        "bash refuses {printed:?}: {}",
        String::from_utf8_lossy(ran.stderr.as_slice())
    );
    // What: the words the script wrote, which are the bytes between the NULs.
    // Why: the last NUL closes the last word, so the piece after it is the empty remainder and not a word.
    let mut words: Vec<Vec<u8>> = ran
        .stdout
        .split(|byte| return *byte == 0)
        .map(|word| return word.to_vec())
        .collect();
    // What: the empty piece after the last NUL, dropped.
    // Why: an empty word of the command's own is written as one NUL, and that one is a word.
    if words.last().is_some_and(|word| return word.is_empty()) {
        words.pop();
    }
    return words;
}
