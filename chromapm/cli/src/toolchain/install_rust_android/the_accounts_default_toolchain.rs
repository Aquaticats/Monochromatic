//! What:
//! The account's default `rustup` toolchain as a machine-global `rustup-toolchain` row's option asks for it:
//! reading `rustup default`,
//! matching its answer with the row's channel,
//! setting the row's channel when another toolchain is the default,
//! and naming a different default as drift.
//! Why:
//! `rustup`'s default toolchain decides which `cargo` and `rustc` every terminal,
//! editor and agent starts,
//! and a person may have chosen that default themselves,
//! so only a row with `options.rustupDefault` reads and changes it.
//! A checkout refuses the option because it must not change a setting of the whole account.
//! The forms of rustup's answers are in
//! `doc/the-answers-of-rustup-default-that-the-account-default-option-reads-2026-12-28.txt`,
//! captured from `rustup 1.29.4` in a throwaway `HOME` and `RUSTUP_HOME`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-accounts-default-toolchain.ts
//! export function theDefaultOptionRefusal(path: string): string
//! export function checkTheDefaultScope(ctx: Context, tool: LockedTool): void
//! export function reconcileRustupDefault(ctx: Context, tool: LockedTool): boolean
//! export function theDefaultToolchainDrift(ctx: Context, tool: LockedTool): string | undefined
//! ```

/// Imports `Context` from `super::super::context`,
/// the bundle of seams a question and a change run through.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`,
/// the failure a question or a refused setting answers with.
use super::super::error::ToolchainError;
/// Imports `failed_step` and `run_checked` from `super::super::install_support`,
/// which turn a failed program into the sentence a row reports and run the setting checked.
use super::super::install_support::{
    failed_step,
    run_checked,
};
/// Imports `the_name_matches_the_channel` from `super::super::manager_installs`,
/// the rule that tells a toolchain name rustup printed from the channel the row names.
use super::super::manager_installs::the_name_matches_the_channel;
/// Imports `LockedTool` and `Route` from `super::super::model`,
/// the row whose option and channel this module reads.
use super::super::model::{
    LockedTool,
    Route,
};
/// Imports what a question is asked with and what came back,
/// from `super::super::runner`.
use super::super::runner::{
    RunOutcome,
    RunRequest,
};
/// Imports `ScopeKind` from `super::super::scope`,
/// which tells the machine-global scope from a checkout.
use super::super::scope::ScopeKind;

/// The clause every refusal of the option in a checkout ends with.
pub(crate) const A_CHECKOUT_MUST_NOT_CHANGE_THE_ACCOUNT: &str =
    "a checkout must not change a setting of the whole account";

/// The answer `rustup 1.29.4` prints on standard error when no default toolchain is configured,
/// copied from
/// `doc/the-answers-of-rustup-default-that-the-account-default-option-reads-2026-12-28.txt`.
const NO_DEFAULT_TOOLCHAIN_ANSWER: &str = "error: no default toolchain is configured";

/// What:
/// The suffix `rustup default` appends to the toolchain it names when the default is set.
/// Why:
/// The capture shows `mine (default)` and `nightly-2026-10-30-x86_64-unknown-linux-gnu (default)`,
/// so a success answer without this suffix is one this command cannot read.
const THE_DEFAULT_SUFFIX: &str = " (default)";

/// What:
/// The refusal of `rustupDefault` at the JSON path `path`.
/// Why:
/// The plan decoder names the field it refused,
/// and the install that is handed a decoded row still says why a checkout refuses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDefaultOptionRefusal(path: string): string
/// ```
pub(crate) fn the_default_option_refusal(path: &str) -> String {
    return format!(
        "{path}: only the machine-global scope (`--global`) may set rustup's default toolchain; {A_CHECKOUT_MUST_NOT_CHANGE_THE_ACCOUNT}"
    );
}

/// What:
/// Refuses `rustupDefault` outside the machine-global scope and off a `rustup-toolchain` row.
/// Why:
/// A checkout must not change a setting of the whole account,
/// and another route has no rustup channel to make the default;
/// refusing before any program starts keeps a refused row from installing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTheDefaultScope(ctx: Context, tool: LockedTool): void
/// ```
pub(crate) fn check_the_default_scope(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    if !tool.declaration.options.rustup_default {
        return Ok(());
    }
    let path: String = format!("tools.{}.options.rustupDefault", tool.declaration.id);
    if ctx.scope.kind != ScopeKind::Global {
        return Err(ToolchainError::config(the_default_option_refusal(&path)));
    }
    if tool.declaration.route != Route::RustupToolchain {
        return Err(ToolchainError::config(format!(
            "{path}: only a rustup-toolchain row may make its toolchain rustup's default"
        )));
    }
    return Ok(());
}

/// What:
/// The toolchain name `rustup default` names,
/// or `None` when rustup says no default toolchain is configured.
/// Why:
/// The answer is text from another program,
/// so only the `(default)` line the capture shows is understood on success,
/// and the captured no-default error is the one failure that is an answer;
/// any other answer is an error carrying rustup's own text rather than a state nobody read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheDefault(ctx: Context, tool: LockedTool): string | undefined  // throws
/// ```
fn read_the_default(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Option<String>, ToolchainError> {
    let request: RunRequest = ctx.rustup_query(&["default"]);
    let outcome: RunOutcome = ctx.run(&request);
    if !outcome.succeeded() {
        if outcome
            .stderr
            .lines()
            .any(|line| return line.trim() == NO_DEFAULT_TOOLCHAIN_ANSWER)
        {
            return Ok(None);
        }
        return Err(failed_step(
            "rustup default",
            &tool.declaration.id,
            &outcome,
        ));
    }
    let mut printed_lines = outcome
        .stdout
        .lines()
        .filter(|line| return !line.trim().is_empty());
    let Some(first_line) = printed_lines.next() else {
        return Err(the_unreadable_default_answer(&request, tool, &outcome));
    };
    if printed_lines.next().is_some() {
        return Err(the_unreadable_default_answer(&request, tool, &outcome));
    }
    let Some(name) = first_line.trim().strip_suffix(THE_DEFAULT_SUFFIX) else {
        return Err(the_unreadable_default_answer(&request, tool, &outcome));
    };
    if name.is_empty() || name != name.trim() {
        return Err(the_unreadable_default_answer(&request, tool, &outcome));
    }
    return Ok(Some(name.to_string()));
}

/// What:
/// The failure for an answer of `rustup default` this command cannot read,
/// carrying rustup's own words.
/// Why:
/// A success exit with another shape is not the row being fine,
/// and a person needs the exact text rustup printed to see what it answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnreadableDefaultAnswer(request: RunRequest, tool: LockedTool, outcome: RunOutcome): ToolchainError
/// ```
fn the_unreadable_default_answer(
    request: &RunRequest,
    tool: &LockedTool,
    outcome: &RunOutcome,
) -> ToolchainError {
    // What: the parts of both streams that are not empty, kept so the error carries whatever rustup printed.
    // Why: a shape this command cannot read may be on either stream, and a person needs its exact text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = [outcome.stdout.trim(), outcome.stderr.trim()].filter(Boolean);
    // const shown = parts.length ? parts.join('; ') : '(no output)';
    // ```
    let mut printed_parts: Vec<String> = Vec::new();
    if !outcome.stdout.trim().is_empty() {
        printed_parts.push(outcome.stdout.trim().to_string());
    }
    if !outcome.stderr.trim().is_empty() {
        printed_parts.push(outcome.stderr.trim().to_string());
    }
    let shown: String = if printed_parts.is_empty() {
        "(no output)".to_string()
    } else {
        printed_parts.join("; ")
    };
    return ToolchainError::failure(format!(
        "`{}` printed an answer this command could not read for {}: {}",
        request.line(),
        tool.declaration.id,
        shown
    ));
}

/// What:
/// Makes the row's toolchain rustup's default when the option asks for it and another toolchain is the default.
/// Why:
/// The channel the row names is what `rustup default <channel>` accepts,
/// and telling rustup the toolchain it already names would rewrite the account's setting for nothing.
/// The boolean says whether this call set the default,
/// so the parts step can report the change the way it reports an added component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconcileRustupDefault(ctx: Context, tool: LockedTool): boolean  // throws
/// ```
pub(crate) fn reconcile_rustup_default(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<bool, ToolchainError> {
    check_the_default_scope(ctx, tool)?;
    if !tool.declaration.options.rustup_default {
        return Ok(false);
    }
    let current: Option<String> = read_the_default(ctx, tool)?;
    if let Some(name) = &current
        && the_name_matches_the_channel(name, tool.rustup_channel())
    {
        return Ok(false);
    }
    let request: RunRequest = ctx.rustup_query(&["default", tool.rustup_channel()]);
    run_checked(ctx, &request, "rustup default", &tool.declaration.id)?;
    return Ok(true);
}

/// What:
/// The sentence `list` prints as drift when the row asks for its toolchain to be the default and it is not,
/// or `None` when the default is the row's toolchain.
/// Why:
/// `list` reads a different default as drift so the next install repairs it,
/// and an answer this command cannot read travels out as the question's own error rather than as fine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDefaultToolchainDrift(ctx: Context, tool: LockedTool): string | undefined  // throws
/// ```
pub(crate) fn the_default_toolchain_drift(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Option<String>, ToolchainError> {
    check_the_default_scope(ctx, tool)?;
    if !tool.declaration.options.rustup_default {
        return Ok(None);
    }
    let channel: &str = tool.rustup_channel();
    return match read_the_default(ctx, tool)? {
        Some(name) => {
            if the_name_matches_the_channel(&name, channel) {
                return Ok(None);
            }
            return Ok(Some(format!(
                "rustup's default toolchain is {name}, not {channel}"
            )));
        }
        None => Ok(Some(format!(
            "rustup has no default toolchain; its default does not name {channel}"
        ))),
    };
}
