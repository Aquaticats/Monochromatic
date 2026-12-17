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
//! ```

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
    };
    return format!("{word_to_print} {count}\n{body}{line}\n");
}

/// What:
/// The message that shows the typed line above its rewritten form.
/// Why:
/// The person sees what they typed and what runs,
/// and in bash the typed line would otherwise leave the screen.
/// `floor` is where the newest line starts,
/// because earlier lines of an unfinished command cannot change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return typed === used ? undefined : `before-enter: you typed: ${typed.slice(floor)}`;
/// ```
pub fn typed_line_message(
    typed: &str,
    used: &str,
    floor: usize,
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
    // return `before-enter: you typed: ${typed.slice(floor)}`;
    // ```
    return Some(format!("before-enter: you typed: {}", &typed[floor..]));
}
