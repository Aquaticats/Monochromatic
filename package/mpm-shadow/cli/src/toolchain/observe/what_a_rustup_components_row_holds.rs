//! What:
//! What a `rustup-components` row asks of the toolchain its channel names,
//! read from `rustup`:
//! the parts that toolchain holds,
//! or the reason none of them could be read.
//! Why:
//! A row of that route installs nothing of its own.
//! It names a channel and the components and targets to add to the toolchain that channel is,
//! with `rustup component add <name> --toolchain <channel>`,
//! and with `rustup target add <triple> --toolchain <channel>`
//! (both in `install_rust_android`).
//! Nothing is written under this tool's toolchain root for such a row,
//! so no version directory can record it.
//! `list` read such a row from `<toolchain root>/<id>/<version>` until issue 6789,
//! a directory no install creates,
//! so the row read absent and its step ran again on every install.
//! `rustup` is the only record of what a toolchain holds,
//! and it answers with `rustup component list --installed --toolchain <channel>`,
//! whose `rust-std-<triple>` lines are the targets as well
//! (the reading `the_parts_a_rust_toolchain_lacks` keeps,
//! and one listing answers both questions).
//!
//! Four states are read here,
//! and only one of them is a present row:
//!
//! - every declared part is a line of that listing:
//! the row is at what it asks,
//! and `list` reports it in sync.
//! - a declared component or target has no line:
//! the row is drift,
//! and the line names the part the next `install` would add.
//! - the listing fails and `rustup toolchain list` names no toolchain for the channel:
//! the toolchain itself is not installed,
//! and the row is drift whose line says what to run.
//! - the listing fails and `rustup toolchain list` failed too,
//! or named the toolchain:
//! nothing about the row could be read,
//! so this answers with a failure rather than with a state nobody observed.
//!
//! A question this command ended at its deadline is a failure of its own,
//! the sentence `the_deadline_failure` writes,
//! because an ended question says nothing about whether the toolchain is installed,
//! or about which parts it holds.
//! Both questions the read asks are read-only:
//! they carry `RUSTUP_AUTO_INSTALL=0`,
//! so asking about a channel that is not installed cannot install it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-a-rustup-components-row-holds.ts
//! type AComponentsRow = { toolchain: string | undefined; missingParts: string[] };
//! export function readAComponentsRow(ctx: Context, tool: LockedTool): AComponentsRow  // throws
//! ```

/// Imports `Context` from `super::super::context`,
/// the bundle of seams one question is asked through.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`,
/// the failure this read answers with when it can read nothing.
use super::super::error::ToolchainError;
/// Imports the readers of one `rustup` answer from `super::super::install_rust_android`,
/// which asks the same listing for the parts a `rustup-toolchain` row declares.
use super::super::install_rust_android::{
    the_components_on_each_line,
    the_parts_a_toolchain_lacks,
    the_targets_whose_standard_library_it_holds,
};
/// Imports `the_deadline_failure` from `super::super::install_support`,
/// the one sentence a question this command ended becomes.
use super::super::install_support::the_deadline_failure;
/// Imports the two name readers from `super::super::manager_installs`:
/// the channel a `rustup toolchain list` row stands for,
/// and the channel text `rustup` settles a version on before it reads it.
use super::super::manager_installs::{
    the_channel_a_listed_toolchain_names,
    the_channel_rustup_settles_on,
};
/// Imports `LockedTool` from `super::super::model`,
/// whose declaration names the channel and the parts.
use super::super::model::LockedTool;
/// Imports what a question is asked with and what came back,
/// from `super::super::runner`.
use super::super::runner::{
    RunOutcome,
    RunRequest,
};
/// Imports the builder of the command a remedy prints,
/// so the sentence names the install of the scope the run belongs to.
use super::super::the_command_a_remedy_prints::the_command;

/// What:
/// What one reading of a `rustup-components` row found:
/// the channel text when `rustup` says this host holds that toolchain,
/// and one sentence per reason the row is not at its parts.
/// Why:
/// Two facts decide the row,
/// and a person reading `list` needs both:
/// whether the toolchain is there at all,
/// which the `observed=` column says,
/// and which part is missing or which command installs the toolchain,
/// which the drift line's parentheses say.
/// `missing_parts` is empty only when `toolchain` is present,
/// and every declared part is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AComponentsRow = { toolchain: string | undefined; missingParts: string[] };
/// ```
pub(super) struct AComponentsRow {
    /// The channel text `rustup` resolved when this host holds the toolchain the row's channel names,
    /// or `None` when it says it holds none.
    pub toolchain: Option<String>,
    /// One sentence per declared part the toolchain lacks,
    /// or the one sentence that the toolchain is not installed;
    /// empty when every declared part is there.
    pub missing_parts: Vec<String>,
}

/// What:
/// The parts a `rustup-components` row asks of the toolchain its channel names,
/// from `rustup component list --installed --toolchain <channel>`,
/// or the failure of a question that could not be read.
/// Why:
/// `list` reports this reading,
/// and a row is in sync only when this says every part is there:
/// a row read as absent while its parts are installed runs its step again on every install,
/// which is what the version directory did (issue 6789).
/// The listing is the one read-only `rustup` question that answers this route,
/// and it is asked with the same bound and the same `RUSTUP_AUTO_INSTALL=0`,
/// so a channel that is not installed fails instead of being downloaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAComponentsRow(ctx: Context, tool: LockedTool): AComponentsRow  // throws
/// ```
pub(super) fn read_a_components_row(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<AComponentsRow, ToolchainError> {
    // What:
    // the channel the row names,
    // which is the channel text its package id or its version holds.
    // Why:
    // Every question and every add of this route is asked of the toolchain that channel is,
    // and never of a toolchain chosen by this tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const channel = tool.rustupChannel();
    // ```
    let channel: &str = tool.rustup_channel();
    // What:
    // the request for the listing,
    // which carries the deadline and `RUSTUP_AUTO_INSTALL=0`,
    // and what `rustup` answered.
    // Why:
    // The request is kept because a failure sentence names the question a person can run themselves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const partsRequest = ctx.thePartsTheToolchainHolds(channel); const parts = ctx.run(partsRequest);
    // ```
    let parts_request: RunRequest = ctx.the_parts_the_toolchain_holds(channel);
    let parts: RunOutcome = ctx.run(&parts_request);
    // What:
    // whether a deadline ended the question,
    // which is a failure and not an answer that the toolchain holds nothing.
    // Why:
    // An ended question has no status and no streams to read,
    // and reading it as "no parts" would name every declared part as missing on a toolchain that may hold them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts.end.theDeadlineEndedIt()) throw theDeadlineFailure(partsRequest, parts.end);
    // ```
    if parts.end.the_deadline_ended_it() {
        return Err(the_deadline_failure(&parts_request, &parts.end));
    }
    if parts.succeeded() {
        // What:
        // the names the answer printed,
        // and the target triples whose standard library those names hold.
        // Why:
        // One listing answers both questions,
        // and the comparison needs the targets to read a component `rustup` spells with a triple.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = theComponentsOnEachLine(parts.stdout);
        // const targets = theTargetsWhoseStandardLibraryItHolds(held);
        // ```
        let held: Vec<String> = the_components_on_each_line(&parts.stdout);
        let targets: Vec<String> = the_targets_whose_standard_library_it_holds(&held);
        // What:
        // the reading:
        // this host holds the toolchain,
        // and these declared parts are the ones the answer missed.
        // Why:
        // An answer that exits 0 is `rustup` speaking for the toolchain the channel resolves to,
        // so the channel text is what this row is installed as.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { toolchain: channel, missingParts: thePartsAToolchainLacks(tool, held, targets) };
        // ```
        return Ok(AComponentsRow {
            toolchain: Some(channel.to_string()),
            missing_parts: the_parts_a_toolchain_lacks(tool, &held, &targets),
        });
    }
    // What:
    // the second question, `rustup toolchain list`,
    // which this tool asks only when the listing failed,
    // and which carries no deadline.
    // Why:
    // `rustup` exits non-zero for a channel it holds no toolchain for the same way it exits non-zero for a
    // settings file it cannot read,
    // so the listing's failure cannot tell a missing toolchain from a broken rustup;
    // the listing of installed toolchains exits 0 whenever `rustup` can answer at all
    // (`list_toolchains` in rustup 1.29.3's `src/cli/rustup_mode.rs`),
    // which is the same reading `ask_the_manager` already takes of that command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listingRequest = ctx.rustupQuery(['toolchain', 'list']); const listing = ctx.run(listingRequest);
    // ```
    let listing_request: RunRequest = ctx.rustup_query(&["toolchain", "list"]);
    let listing: RunOutcome = ctx.run(&listing_request);
    if !listing.succeeded() {
        // What:
        // the failure for the state where neither question could be read,
        // naming both questions and what each program said.
        // Why:
        // `list` must not report a row as absent or in sync on the strength of an answer nobody gave,
        // and a person needs the two questions to run themselves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw failure(`\`${partsRequest.line()}\` failed, and so did ...`);
        // ```
        return Err(ToolchainError::failure(format!(
            "`{}` failed, and so did `{}`, so neither the toolchain the row's channel names nor the parts it holds \
             could be read: `{}` said {}, and `{}` said {}. Run `{}` yourself: what it prints, or the failure it \
             names, is what to look at",
            parts_request.line(),
            listing_request.line(),
            parts_request.line(),
            what_the_program_said(&parts),
            listing_request.line(),
            what_the_program_said(&listing),
            listing_request.line()
        )));
    }
    if !lists_the_toolchain(&listing.stdout, channel) {
        // What:
        // the reading for a toolchain this host does not have:
        // no toolchain text,
        // and one sentence naming the command that installs it.
        // Why:
        // The row installs nothing of its own,
        // so nothing it could add exists to add to;
        // a person has to install the toolchain first,
        // and the sentence says so rather than counting the row absent with no explanation.
        // The install it names is the run's own scope's,
        // because `mpm-shadow install` pasted outside a checkout exits 2 instead of installing the row
        // (M-2 of the second-pass read of `0.2.7-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { toolchain: undefined, missingParts: [`the toolchain its channel names is not installed, ...`] };
        // ```
        return Ok(AComponentsRow {
            toolchain: None,
            missing_parts: vec![format!(
                "the toolchain its channel names is not installed, so the parts the row asks for could not be \
                 read: `rustup toolchain list` names no toolchain for that channel; run `rustup toolchain install \
                 {channel}`, then `{}` again",
                the_command(ctx.scope.kind, "install", "")
            )],
        });
    }
    // What:
    // the failure for the state where the toolchain is there and the listing still failed.
    // Why:
    // The row's parts are then unknown rather than absent,
    // and a report that read them as absent would send a person to add parts the toolchain may hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw failure(`\`${partsRequest.line()}\` failed, so the parts the row asks for could not be read ...`);
    // ```
    return Err(ToolchainError::failure(format!(
        "`{}` failed, so the parts the row asks for could not be read although `{}` names the toolchain its channel \
         is: `{}` said {}. Run `{}` yourself, and if it fails the same way, what it reads is what to look at",
        parts_request.line(),
        listing_request.line(),
        parts_request.line(),
        what_the_program_said(&parts),
        parts_request.line()
    )));
}

/// What:
/// What a program said on standard error,
/// or that it said nothing and which status it exited with.
/// Why:
/// A failed question earns a sentence a person can judge,
/// and `rustup` printing nothing at all is a fact of its own rather than an empty quotation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheProgramSaid(outcome: RunOutcome): string
/// ```
fn what_the_program_said(outcome: &RunOutcome) -> String {
    // What: the text `failure_text` picks,
    // which is standard error when there is any and standard output otherwise.
    // Why: a program that fails after printing its complaint on standard output still said something worth quoting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = outcome.failureText();
    // ```
    let words: String = outcome.failure_text();
    if words.is_empty() {
        return format!("nothing (it exited with status {})", outcome.code);
    }
    return format!("`{words}`");
}

/// What:
/// Whether a `rustup toolchain list` answer names the toolchain `channel` resolves to on this host.
/// Why:
/// The listing names each toolchain by the name `rustup` installed it as,
/// which carries a host triple the channel does not (`nightly-2026-10-30-x86_64-unknown-linux-gnu`),
/// and a row that merely begins with the channel is another toolchain (a dated nightly beside the bare `nightly`).
/// The channel text of each row is compared after rustup's own rewrite of a two-part version (`1.8` is `1.8.0`),
/// which is what the crate's other reading of this listing does
/// (`ask_the_manager` in `manager_installs/the_manager_answer`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listsTheToolchain(stdout: string, channel: string): boolean
/// ```
fn lists_the_toolchain(
    stdout: &str,
    channel: &str,
) -> bool {
    // What: the channel text rustup settles this channel on,
    // which is what a listing row's own text is compared with.
    // Why: `1.8` and `1.8.0` are one channel to rustup, and the listing prints the settled spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = theChannelRustupSettlesOn(channel);
    // ```
    let wanted: String = the_channel_rustup_settles_on(channel);
    for row in stdout.split('\n') {
        // What: the row's first word,
        // which is the toolchain's name
        // (`rustup toolchain list` prints `<name> (active, default)` for the one it calls active).
        // Why: the words in parentheses say what rustup does with the toolchain, not which toolchain it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = row.split(/\s+/)[0]; if (!name) continue;
        // ```
        let Some(name) = row.split_whitespace().next() else {
            continue;
        };
        // What:
        // the channel text this row stands for,
        // as an `Option` because a custom toolchain's name stands for none.
        // Why:
        // A custom linked toolchain is not the toolchain any channel resolves to,
        // so it must not answer for this row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = theChannelAListedToolchainNames(name);
        // ```
        let listed: Option<String> = the_channel_a_listed_toolchain_names(name);
        // What: whether the row names the channel this row asks about,
        // as the bare success of one comparison.
        // Why: the comparison is the whole answer for this row,
        // and `.as_deref()` lends the two texts as `&str`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (listed === wanted) return true;
        // ```
        if listed.as_deref() == Some(wanted.as_str()) {
            return true;
        }
    }
    return false;
}
