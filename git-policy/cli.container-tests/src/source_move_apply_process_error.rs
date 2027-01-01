//! What:
//!  The exit code and printed tail read from a failed child process.
//! Why:
//!  Git command failures,
//!  the check command refusal and the formatter refusal all name
//!  the last twenty lines of the failed program's two streams and the exit code it gave.
//!  The captured fixtures normalize Node's caught value into these three optional fields.
//!  Captured from `native-source-folder-move-committing-a-move-the-git-command.ts` and
//!  `native-source-folder-move-formatting-the-rust-files-a-move-wrote.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // exitCodeOf({ caught }); printedTailOf({ caught });
//! ```

/// The number of trailing lines a refusal prints.
pub const OUTPUT_TAIL_LINES: usize = 20;

/// What:
///  `ProcessFailure` is the caught value of a failed child reduced to its three fields.
///  Its siblings are an enum per failure kind and a raw `std::process::Output`.
/// Why:
///  Node's caught value carries a numeric exit code or a string error code,
///  and optional standard output and error strings;
///  keeping the three fields optional preserves the exact captured answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessFailure = { code?: number | string; stdout?: unknown; stderr?: unknown };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProcessFailure {
    /// What:
    ///  `exit_code` is the numeric exit status when the program ran and exited.
    ///  Its siblings are `u32`,
    ///  `i64` and an absent value.
    /// Why:
    ///  Node reports only a number here and the captured text uses one for a start failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// code?: number;
    /// ```
    pub exit_code: Option<i32>,
    /// What:
    ///  `stdout` is the standard output text when the caught value carried a string.
    ///  Its sibling is `&str`,
    ///  which cannot own the child output.
    /// Why:
    ///  A refusal prints the last lines of this stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stdout?: string;
    /// ```
    pub stdout: Option<String>,
    /// What:
    ///  `stderr` is the standard error text when the caught value carried a string.
    ///  Its sibling is `&str`,
    ///  which cannot own the child output.
    /// Why:
    ///  A Git command failure embeds this stream beside the exit code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stderr?: string;
    /// ```
    pub stderr: Option<String>,
}

/// What:
///  `exit_code_of` answers the caught value's numeric code and 1 when it carries none.
/// Why:
///  A refused start has no numeric code and the TypeScript reports exit 1 for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof code === 'number' ? code : 1;
/// ```
pub fn exit_code_of(failure: &ProcessFailure) -> i32 {
    return failure.exit_code.unwrap_or(1);
}

/// What:
///  `stderr_of` borrows the standard error text or the empty string.
/// Why:
///  A Git failure sentence places this text after its colon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof stderr === 'string' ? stderr : '';
/// ```
pub fn stderr_of(failure: &ProcessFailure) -> &str {
    return failure.stderr.as_deref().unwrap_or("");
}

/// What:
///  `printed_tail_of` keeps the last twenty lines of standard output then standard error.
/// Why:
///  A check or formatter refusal prints a bounded tail instead of everything the child wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${stdout ?? ''}\n${stderr ?? ''}`.split('\n').slice(-20).join('\n');
/// ```
pub fn printed_tail_of(failure: &ProcessFailure) -> String {
    // What: The two streams joined by one newline as the TypeScript template does.
    // Why: The empty gap between them is part of the captured tail when both carry lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all = `${stdout}\n${stderr}`;
    // ```
    let joined: String = format!(
        "{}\n{}",
        failure.stdout.as_deref().unwrap_or(""),
        stderr_of(failure)
    );
    // What: Every line of the joined text.
    // Why: The tail keeps the last fixed number of lines, not bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = all.split('\n');
    // ```
    let lines: Vec<&str> = joined.split('\n').collect();
    // What: Where the kept tail begins, or zero when fewer lines exist.
    // Why: The subtraction saturates so a short output keeps every line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = Math.max(0, lines.length - 20);
    // ```
    let start: usize = lines.len().saturating_sub(OUTPUT_TAIL_LINES);
    return lines[start..].join("\n");
}
