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
//! function answerText(hold: boolean, messages: string[], line: string): string;
//! ```

/// What:
/// Builds the whole answer:
/// `run 1` or `hold 1`,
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
/// return [`${hold ? 'hold' : 'run'} ${lines.length}`, ...lines, line, ''].join('\n');
/// ```
pub fn answer_text(
    hold: bool,
    messages: &[String],
    line: &str,
) -> String {
    let mut body: String = String::new();
    let mut count: usize = 0;
    for message in messages {
        for message_line in message.split('\n') {
            body.push_str(message_line);
            body.push('\n');
            count += 1;
        }
    }
    let decision: &str = if hold { "hold" } else { "run" };
    return format!("{decision} {count}\n{body}{line}\n");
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
    if typed == used {
        return None;
    }
    return Some(format!("before-enter: you typed: {}", &typed[floor..]));
}
