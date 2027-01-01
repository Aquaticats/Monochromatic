//! What:
//! The text `before-enter check` prints for a hook.
//! Why:
//! A hook is shell code and must stay thin,
//! so the answer needs nothing but counting lines to read:
//! the decision and how many message lines follow,
//! the messages,
//! then the line to use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function answerText(word: AnswerWord, messages: string[], line: string): string;
//! function printAnswer(text: string): void;
//! ```

/// Import the kinds of failure.
/// What:
/// `ErrorKind` names why reading or writing failed,
/// the same on every system.
/// Without it there is only the number of the system itself,
/// which differs between them.
/// Why:
/// A reader that stops early is told apart from an answer that could not be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: TS puts the name into the error itself.
/// if (error.code === 'EPIPE') return;
/// ```
use std::io::ErrorKind;

/// Import the methods for writing.
/// What:
/// `Write` is a trait,
/// which is close to a TS interface:
/// files,
/// terminals and standard output all offer its methods.
/// Rust lets you call the methods of a trait only where the trait is imported.
/// Why:
/// What was printed has to be out before the program ends,
/// and `flush` comes from this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// process.stdout.write(text);
/// ```
use std::io::Write;

/// What:
/// What the shell should do with the line behind the messages.
/// Why:
/// There is nothing in between:
/// whatever the person was asked has been answered by now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnswerWord {
    /// Run it.
    Run,
    /// Put it at the prompt and wait.
    Edit,
    /// Forget what was typed.
    Drop,
    /// Do not run it,
    /// because a rule holds it and nobody can be asked.
    Stop,
}

/// What:
/// Builds the whole answer:
/// a word such as `run`,
/// the number 1,
/// one message line here,
/// then the line to use,
/// each ended by a newline.
/// Why:
/// A message may itself hold several lines,
/// so the count is of lines and not of messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = messages.flatMap((message) => message.split('\n'));
/// return [`${word} ${lines.length}`, ...lines, line, ''].join('\n');
/// ```
pub fn answer_text(
    word: AnswerWord,
    messages: &[String],
    line: &str,
) -> String {
    let mut body: String = String::new();
    // The hook has to know how many lines are messages,
    // because what follows them is run.
    let mut count: usize = 0;
    for message in messages {
        // A message can hold line ends of its own,
        // and each of its lines counts.
        for message_line in message.split('\n') {
            body.push_str(message_line);
            body.push('\n');
            count += 1;
        }
    }
    // A hook runs the line as typed when it finds any other word here.
    let word_to_print: &str = match word {
        AnswerWord::Run => "run",
        AnswerWord::Edit => "edit",
        AnswerWord::Drop => "drop",
        AnswerWord::Stop => "stop",
    };
    return format!("{word_to_print} {count}\n{body}{line}\n");
}

/// What:
/// The message that shows the line before its rewritten form.
/// `front` says where the line came from.
/// Why:
/// The person sees what they typed and what runs,
/// and in bash the typed line would otherwise leave the screen.
/// `floor` is where the newest line starts,
/// because earlier lines of an unfinished command cannot change.
/// `silent_rules` are the rules behind the change that have no message of their own,
/// so this is the only place where the person can read which rule it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (typed === used) return undefined;
/// const message = `before-enter: ${front}: ${typed.slice(floor)}`;
/// return silentRules.length === 0 ? message : `${message} (${silentRules.join(', ')})`;
/// ```
pub fn typed_line_message(
    front: &str,
    typed: &str,
    used: &str,
    floor: usize,
    silent_rules: &[&str],
) -> Option<String> {
    // Without a change there is nothing to compare.
    if typed == used {
        return None;
    }
    // What:
    // `&typed[floor..]` lends the text from that byte to the end.
    // Why:
    // The earlier lines of an unfinished command are still on the screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = `before-enter: ${front}: ${typed.slice(floor)}`;
    // ```
    let message: String = format!("before-enter: {front}: {}", &typed[floor..]);
    // Empty parentheses would look like a part of the command.
    if silent_rules.is_empty() {
        return Some(message);
    }
    return Some(format!("{message} ({})", silent_rules.join(", ")));
}

/// What:
/// Writes the answer to standard output.
/// Why:
/// `before-enter explain | head` stops reading when it has enough,
/// which is no failure.
/// A full disk is one.
pub fn print_answer(text: &str) -> Result<(), String> {
    let mut output = std::io::stdout();
    // What:
    // `write_all` hands over the text and `flush` sends off what is still waiting.
    // Why:
    // Only then is it known whether everything could be written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeSync(1, text);
    // ```
    let written = output
        .write_all(text.as_bytes())
        .and_then(|()| return output.flush());
    return match written {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            Err(format!("cannot write the answer: {error}"))
        }
        _ => Ok(()),
    };
}
