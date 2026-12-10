//! What:
//!  The one line a person reads about a forced act that stopped short:
//!  the slot,
//!  what the receipt says the act came to,
//!  the step it stopped at,
//!  the errno where the act's own call answered one,
//!  and the two commands that answer it.
//! Why:
//!  The act's child files its answer and returns to nobody,
//!  so this sentence is the act's only voice once the shell that asked is gone,
//!  and it has to name the slot a person types,
//!  the step that stopped the act,
//!  and the command that resumes it,
//!  without naming a record the person would have to guess at.
//!  It is written beside the sentences of a removal's stops,
//!  which this folder keeps in `removal_stop_sentences.rs`,
//!  and that file's own doc points here,
//!  so the round that writes the act's vocabulary,
//!  `removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_refusal_sentences.rs`,
//!  `forced_removal_words.rs` and `removal_force_refusal_sentences.rs`,
//!  finds this line where the others are.
//!  Nothing here says how the line is printed or that it is printed at all:
//!  the reader that prints it is `the_failed_acts_receipt_line.rs`,
//!  and it adds no word of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theFailedActsReceiptSentence({ slot, receipt });          // the sentence
//! const said = theReceiptThatCouldNotBeRead({ slot, refusal });          // a file that is no receipt
//! ```

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;

/// What:
///  The slot a person types and the receipt the act's child filed,
///  which are the two facts one sentence about a failed act names.
/// Why:
///  A receipt names its clone and not its slot,
///  so the slot travels beside it,
///  rather than being derived from a record the sentence would then read,
///  and the two are the whole of what the sentence needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheActsReceiptAsAPersonReadsIt = { slot: string; receipt: CloneMountReceipt };
/// ```
pub(crate) struct TheActsReceiptAsAPersonReadsIt<'a> {
    /// The slot the command's own words name.
    pub(crate) slot: &'a str,
    /// The answer the act's child filed.
    pub(crate) receipt: &'a CloneMountReceipt,
    /// The lines the act filed beside its answer,
    /// or the answer that its file stands and could not be read.
    pub(crate) lines: TheActsLines<'a>,
    /// The file those lines stand in,
    /// which the sentence names for the person who will read them.
    pub(crate) lines_path: std::path::PathBuf,
}

/// What:
///  What one read of the act's lines file answered:
///  no file at all,
///  the lines it holds,
///  or the file that stands and could not be read.
/// Why:
///  The three are three different answers a person acts on:
///  an act that filed no lines,
///  an act whose lines a person can open,
///  and a file that is there and that this line cannot read,
///  which a file past the reader's bound or one no account may read makes.
///  A reader that answered all three as "no lines" told a person the act filed none,
///  when it had filed some,
///  so the sentence names the file and the refusal instead
///  (`doc/handover/questions-for-the-owner.md`,
///  the section on a lines file that stands and cannot be read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheActsLines = { kind: 'none' } | { kind: 'lines'; lines: string[] } | { kind: 'unreadable'; refusal: string };
/// ```
pub(crate) enum TheActsLines<'a> {
    /// The act filed no lines of its own.
    None,
    /// The lines the act's own steps made.
    Lines(&'a [String]),
    /// The file stands and could not be read,
    /// with the reader's own reason,
    /// which names the file.
    Unreadable(&'a str),
}

/// What:
///  The slot a person types,
///  and the refusal one file in the receipts folder answered,
///  which are the two facts the sentence about an unreadable receipt names.
/// Why:
///  The refusal already names the file and what the read answered,
///  so the sentence adds the slot,
///  and nothing the read did not say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AReceiptNobodyCouldRead = { slot: string; refusal: ReceiptsRefusal };
/// ```
pub(crate) struct AReceiptNobodyCouldRead<'a> {
    /// The slot the command's own words name.
    pub(crate) slot: &'a str,
    /// What the reader answered about this clone's file.
    pub(crate) refusal: &'a str,
}

/// What:
///  The one line about the forced act this plan's child did not finish.
/// Why:
///  The act's child files its answer and returns to nobody,
///  so the sentence is the act's only voice once the shell that asked is gone.
///  It names the slot a person types,
///  what the receipt says the act came to and at which step,
///  the errno where the act's own call answered one,
///  the plan that still stands,
///  and the two commands that answer it.
///  The plan is named by the clone GUID its receipt is filed under,
///  which is the identity both records share.
///  A path a person must derive would send them to the records folder,
///  to guess at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = `the forced removal of the slot ${slot} did not finish: ...`;
/// ```
pub(crate) fn the_failed_acts_receipt_sentence(ask: &TheActsReceiptAsAPersonReadsIt<'_>) -> String {
    let slot: &str = ask.slot;
    // What: the step the receipt names,
    //       shown as text that cannot rewrite the sentence it lands in.
    // Why:  the word is the act's own,
    //       and this program only prints it,
    //       so a byte the terminal acts on is escaped here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = shownSoItCannotRewriteTheLine(receipt.failedStep ?? 'no step', TheWrappingAroundTheName.Backticks);
    // ```
    let step: String = shown_so_it_cannot_rewrite_the_line(
        ask.receipt.failed_step.as_deref().unwrap_or("no step"),
        TheWrappingAroundTheName::Backticks,
    );
    // What: the clause that names the step,
    //       which is the receipt's own word or the state of naming none.
    // Why:  the receipt's grammar makes a refusal or a failed step name its step,
    //       and an act that named none is said as that,
    //       rather than as a step called "no step".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = receipt.failedStep ? `at the step \`${step}\`` : 'at no step it named';
    // ```
    let at: String = match &ask.receipt.failed_step {
        Some(_named) => format!("at the step `{step}`"),
        None => String::from("at no step it named"),
    };
    // What: the errno clause,
    //       which stands only where the act's own call answered one.
    // Why:  the grammar's word for no answer is not a number,
    //       and a sentence that printed it would name an errno the kernel never
    //       gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const errno = receipt.errno ? ` and errno ${receipt.errno}` : ' and no errno';
    // ```
    let errno: String = match &ask.receipt.errno {
        Some(number) => format!(" and errno {number}"),
        None => String::from(" and no errno"),
    };
    // What: the clause that says where the act's own lines stand, and how many it made.
    // Why:  the answer names one bounded word and no holder and no step,
    //  so a person who is owed the act's own sentences must be told the file they are in
    //  (the alpha.58 read's finding 5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = ask.
    // lines.
    // kind === 'none' ?
    // ` The act filed no lines of its own at ${ask.linesPath}.` :
    // ask.
    // lines.
    // kind === 'lines' ?
    // ` The lines the act's own steps made stand at ${ask.linesPath}, one to a line (${ask.lines.length} lines).` :
    // ` The act's lines file could not be read, and this line cannot say which holders it ended: ${ask.lines.refusal}.`;
    // ```
    let lines: String = match &ask.lines {
        TheActsLines::None => format!(
            " The act filed no lines of its own at {}.",
            ask.lines_path.display()
        ),
        TheActsLines::Lines(held) => format!(
            " The lines the act's own steps made stand at {}, one to a line: which holders it ended and which step the rest of the removal stopped at ({} lines).",
            ask.lines_path.display(),
            held.len()
        ),
        TheActsLines::Unreadable(refusal) => format!(
            " The act's lines file could not be read, and this line cannot say which holders it ended: {refusal}.",
        ),
    };
    // What: the slot as one shell word, quoted where the text becomes a command and nowhere earlier,
    //       and the `--` that ends each command's options before it.
    // Why:  a slot is a folder name a person typed and may hold a space, a quote, a `$`, a backtick or a line break,
    //       so a command that printed it bare would reach Git and this wrapper as several operands or as shell
    //       syntax, and one that begins with a dash would reach them as an option.
    // Gotcha: this folder may not take `monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command` itself,
    //       because `rust/folder-uses-links` closes it against the folder that holds the quoter and no allow-list
    //       line may be added, so the sentence asks the delegation the crate already keeps beside the quoter,
    //       `waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote`, which takes a path's own bytes to the one quoter and
    //       decides no spelling of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(Path.from(slot));
    // ```
    let quoted_slot: String =
        crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(std::path::Path::new(slot));
    return format!(
        "the forced removal of the slot `{slot}` did not finish: its child's answer, filed under the clone GUID `{receipt}`, says `{outcome}` {at}{errno}.{lines} The word `{step}` is the act's own name for the step that stopped it, and this build's child files `holder-unendable` for every step of a detached act that did not finish. The destruction plan that still stands is what this line is read from, and a removal of this slot resumes it. Ways forward: `git worktree remove -- {quoted_slot}` resumes that plan, proves every name it records again, and carries what the act already destroyed into its report, and a removal that carries fewer than two forces ends no holder, so a clone that is still held needs `--force --force` given before that `--` and the slot; `git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` puts the clone back at its slot where the plan records nothing destroyed, and neither command restores a process the act ended. Every command that reads this slot says this line again until that plan is gone, and nothing was written, moved or rewritten to say it.",
        receipt = ask.receipt.dataset.file_name(),
        outcome = ask.receipt.outcome.word(),
    );
}

/// What:
///  The line a person reads when the file under this clone's GUID cannot be read
///  as a receipt at all.
/// Why:
///  A file that is no receipt is a person's mistake or a damaged file.
///  A command that stayed silent about it would leave no trace a person can read,
///  and would say nothing about why.
///  A command that refused on it would refuse the slot for a trace,
///  rather than for the slot's own records,
///  so the sentence says what the file is,
///  and stops nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = `the slot ${slot} has a file where a forced removal's receipt is filed, ...`;
/// ```
pub(crate) fn the_receipt_that_could_not_be_read(ask: &AReceiptNobodyCouldRead<'_>) -> String {
    let slot: &str = ask.slot;
    // What: the refusal's own words as one line,
    //       because one arm of that message carries a line break.
    // Why:  a message with a newline in it would end the line this program prints,
    //       and start one it never wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = refusal.message().replaceAll('\n', ' ');
    // ```
    let said: String = ask.refusal.replace('\n', " ");
    // What: the slot as one shell word, for the same reason the sentence before this one gives.
    // Why:  a line that printed it bare would tell the person to run something this command never named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(Path.from(slot));
    // ```
    let quoted_slot: String =
        crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(std::path::Path::new(slot));
    return format!(
        "the slot `{slot}` has a file where a forced removal's receipt is filed, and it cannot be read as one: {said} This line stops nothing: the plan that stands is what a removal of this slot resumes (`git worktree remove -- {quoted_slot}`), and `git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` puts the clone back at its slot. Nothing was written, moved or rewritten to say it."
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_failed_acts_receipt_sentence_tests.rs"]
mod tests;
