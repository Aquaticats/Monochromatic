//! What:
//! Writes the `du` answer lines on standard output and the one explanatory sentence on standard error.
//! Why:
//! The line format and the sentence are the reader's whole view of what the shortcut did,
//! so they live together apart from the system questions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // answer-output.ts
//! export function writeAnswers(answers, output): void
//! export function noticeFor(answers, output): string
//! ```

/// Imports the owned operating-system text type for the operand spellings.
use std::ffi::OsString;

/// Imports `io` and `Write` for writing on standard output.
use std::io::{
    self,
    Write,
};

/// Imports the trait that lends an operating-system text's exact bytes to the output.
use std::os::unix::ffi::OsStrExt;

/// Imports the answer record and the size formatter.
use super::filesystem_walk::Total;
/// Imports the output mode and the size formatter from `size_text`.
use super::size_text::{
    OutputMode,
    format_size,
};

/// What:
/// `pub(crate) fn write_answers(answers, output) -> io::Result<()>` writes one `du` line per operand:
/// the formatted total,
/// a tab,
/// and the operand's exact path bytes.
/// Why:
/// The format is the one `du --summarize` prints,
/// so a script that reads the size and path keeps working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAnswers(answers: [Buffer, Total][], output: OutputMode): void {
///   for (const [operand, total] of answers) process.stdout.write(`${formatSize(total.totalBytes, output)}\t${operand}\n`);
/// }
/// ```
pub(crate) fn write_answers(
    answers: &[(OsString, Total)],
    output: &OutputMode,
) -> io::Result<()> {
    let stdout: io::Stdout = io::stdout();
    let mut lock: io::StdoutLock<'_> = stdout.lock();
    for (operand, total) in answers {
        let size_text: String = format_size(total.total_bytes, output);
        lock.write_all(size_text.as_bytes())?;
        lock.write_all(b"\t")?;
        lock.write_all(operand.as_os_str().as_bytes())?;
        lock.write_all(b"\n")?;
    }
    lock.flush()?;
    return Ok(());
}

/// What:
/// `pub(crate) fn notice_for(answers, output) -> String` builds the one sentence on standard error that says what the shadow
/// did instead of walking:
/// which file systems contributed their used bytes,
/// each with its size,
/// and how much of each operand was walked on the folder's own file system.
/// Why:
/// A reader has to know the number came from the file system and can differ from a walk's sum,
/// and the project's style for such a substitution is one sentence on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeFor(answers: [Buffer, Total][], output: OutputMode): string { ... }
/// ```
pub(crate) fn notice_for(
    answers: &[(OsString, Total)],
    output: &OutputMode,
) -> String {
    let mut clauses: Vec<String> = Vec::new();
    for (operand, total) in answers {
        if total.filesystem_sources.is_empty() {
            continue;
        }
        let mut source_texts: Vec<String> = Vec::new();
        for source in &total.filesystem_sources {
            source_texts.push(format!(
                "{} ({})",
                source.path.display(),
                format_size(source.used_bytes, output)
            ));
        }
        let source_list: String = source_texts.join(", ");
        let mut clause: String = if total.filesystem_sources.len() == 1 {
            format!(
                "the size of the file system mounted at {source_list} came from the file system (statvfs), not from a walk of its files"
            )
        } else {
            format!(
                "the sizes of the file systems mounted at {source_list} came from the file systems (statvfs), not from a walk of their files"
            )
        };
        if total.walked_bytes > 0 {
            clause.push_str(&format!(
                ", and the remaining {} of {} was walked on its own file system",
                format_size(total.walked_bytes, output),
                operand.to_string_lossy()
            ));
        }
        clauses.push(clause);
    }
    return format!(
        "search-shadow: answered `du` from the file system instead of walking it: {}.",
        clauses.join("; ")
    );
}
