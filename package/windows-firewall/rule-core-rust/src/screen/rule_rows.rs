//! What:
//!     Laying out one stored rule row:
//!     its action,
//!     target,
//!     aligned detail column and optional update line.
//! Why:
//!     The numbered rules list and the unnumbered duration sample share this wording and alignment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ruleRows(entries: RuleEntry[], now: number, numbered: boolean): Line[]
//! ```

/// What:
///     `crate::rule::{ Action, Expiry, Limit, Target }` are the stored rule pieces rows turn into action words,
///     target names,
///     limits and expiry phrases.
/// Why:
///     A rule row shows the rule's own target and expiry rather than loose strings from a caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Limit, Target } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Expiry,
    Limit,
    Target,
};
/// What:
///     `crate::screen::folder_row_counts::folder_summary_text` says how many programs a folder has.
/// Why:
///     A folder's row shows it behind the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderSummaryText } from './folder_row_counts.ts';
/// ```
use crate::screen::folder_row_counts::folder_summary_text;
/// What:
///     `crate::screen::layout::{ Line, Span }` build rows with aligned spans.
/// Why:
///     Rule rows are logical lines whose plain spans wrap at the terminal width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line, Span } from './layout.ts';
/// ```
use crate::screen::layout::{
    Line,
    Span,
};
/// What:
///     `crate::screen::rows` supplies shared numbering,
///     names and safe paths.
/// Why:
///     Rule rows use the same numbered prefix and sanitized program names as other lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maxIndexDigits, numberedPrefix, programFileName, sanitizedPath } from './rows.ts';
/// ```
use crate::screen::rows::{
    numbered_prefix,
    sanitized_path,
};
/// What:
///     `crate::screen::text` speaks remaining times,
///     measures columns and sanitizes external text.
/// Why:
///     Expiry phrases use the shared speech rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayWidth, formatRemaining, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    display_width,
    format_remaining,
    sanitize_external,
};
/// What:
///     `crate::screen::values::RuleEntry` is everything one rule row shows.
/// Why:
///     A rule row reads its rule,
///     product name,
///     folder count,
///     waiting program and update note from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleEntry } from './values.ts';
/// ```
use crate::screen::values::RuleEntry;
/// What:
///     `crate::windows_programs::is_windows_itself` recognizes `System`,
///     the core of Windows reported without a path.
/// Why:
///     A System rule row shows the note that says it is Windows itself under its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsItself } from '../windows_programs.ts';
/// ```
use crate::windows_programs::is_windows_itself;

/// The narrowest action column in a rule row;
/// `visitors` plus two spaces fills it.
const ACTION_COLUMN_MIN_WIDTH: usize = 10;

/// What:
///     `rule_limit_text` writes a stored limit as `only port 443` or `only to an address`.
/// Why:
///     A limited program rule row says what it is limited to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleLimitText(limit: Limit): string
/// ```
pub(crate) fn rule_limit_text(limit: &Limit) -> String {
    // `match` reads each limit case without moving its contents.
    match limit {
        Limit::Port {
            port,
        } => {
            return format!("only port {}", port.port);
        }
        Limit::Address {
            address,
        } => {
            let address_text: String = sanitize_external(address);
            return format!("only to {address_text}");
        }
    }
}

/// What:
///     `rule_limit_conflict_text` writes the extra clause on a blocked limited allow,
///     such as `, also on port 443`.
/// Why:
///     The conflict screen says the program stays blocked also on the limited port or address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleLimitConflictText(limit: Limit | undefined): string
/// ```
pub(crate) fn rule_limit_conflict_text(limit: Option<&Limit>) -> String {
    // `Option<&Limit>` is either a borrowed limit or nothing; `None` needs no extra clause.
    let Some(limit_value) = limit else {
        return String::new();
    };
    // `match` picks a port or address limit.
    match limit_value {
        Limit::Port {
            port,
        } => {
            return format!(", also on port {}", port.port);
        }
        Limit::Address {
            address,
        } => {
            let address_text: String = sanitize_external(address);
            return format!(", also to {address_text}");
        }
    }
}

/// What:
///     `blocked_where_text` writes the blocked folder or file a conflict names.
/// Why:
///     The conflict screen says which block wins over the allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockedWhereText(target: Target): string
/// ```
pub(crate) fn blocked_where_text(target: &Target) -> String {
    // `match` extracts a path from program or folder targets and a port from a visitors target.
    match target {
        Target::Program {
            path,
            ..
        }
        | Target::Folder {
            path,
        } => {
            return sanitized_path(path);
        }
        Target::Port {
            port,
            ..
        } => {
            return format!("port {port}");
        }
    }
}

/// What:
///     `rule_action_text` writes `allowed`,
///     `blocked` or `visitors` for one rule row.
/// Why:
///     The action column tells the person at a glance what each answer does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleActionText(entry: RuleEntry): string
/// ```
fn rule_action_text(entry: &RuleEntry) -> String {
    // A visitors rule reads as `visitors` when it allows visitors and `blocked` when it blocks them.
    match &entry.rule.target {
        Target::Port {
            ..
        } => {
            if entry.rule.action == Action::Allow {
                return "visitors".to_string();
            }
            return "blocked".to_string();
        }
        Target::Program {
            ..
        }
        | Target::Folder {
            ..
        } => {
            if entry.rule.action == Action::Allow {
                return "allowed".to_string();
            }
            return "blocked".to_string();
        }
    }
}

/// What:
///     `rule_detail_text` writes the right-hand detail column of one rule row.
/// Why:
///     Expiry,
///     limits,
///     signer,
///     folder count and waiting program share one aligned detail column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleDetailText(entry: RuleEntry, now: number): string
/// ```
fn rule_detail_text(
    entry: &RuleEntry,
    now_unix_seconds: i64,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    // `match` picks the expiry shape and reads its time without copying the rule.
    match &entry.rule.expiry {
        Expiry::At {
            unix_seconds,
        } => {
            let remaining: i64 = unix_seconds.saturating_sub(now_unix_seconds);
            // `format_remaining` writes how long the answer still lasts.
            let spoken: String = format_remaining(remaining);
            parts.push(spoken);
        }
        Expiry::UntilRestart {
            ..
        } => {
            // The group sentence in the rules list carries the restart wording once.
            parts.push("until the PC restarts".to_string());
        }
        Expiry::Forever => {}
    }
    // `match` on the target adds the detail its kind carries.
    match &entry.rule.target {
        Target::Program {
            limit,
            ..
        } => {
            // `Option<&Limit>` is either a borrowed limit or nothing.
            let limit_value: Option<&Limit> = limit.as_ref();
            if let Some(chosen_limit) = limit_value {
                parts.push(rule_limit_text(chosen_limit));
            }
        }
        Target::Folder {
            ..
        } => {}
        Target::Port {
            ..
        } => {
            let visitors: Option<&str> = entry.visitors_program.as_deref();
            if let Some(program) = visitors
                && !program.trim().is_empty()
            {
                parts.push(sanitize_external(program));
            }
        }
    }
    // `.join(", ")` writes several details on one line separated by commas.
    return parts.join(", ");
}

/// What:
///     `rule_update_text` writes the second line of a rule that followed an update,
///     or `None` when it did not move.
/// Why:
///     A followed update names the old and new version folders under its rule row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleUpdateText(entry: RuleEntry): string | undefined
/// ```
fn rule_update_text(entry: &RuleEntry) -> Option<String> {
    // What: `Option<&UpdateFollowed>` borrows the update note when one exists,
    // and `?` on an empty Option returns `None` from this function at once.
    // Why: A rule with no update note has no second line to print.
    // Gotcha: `?` works on `Option` here without an error value; its sibling `Result` would carry why it stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const followed = entry.updateFollowed;
    // if (followed === undefined) return undefined;
    // ```
    let update: Option<&crate::screen::values::UpdateFollowed> = entry.update_followed.as_ref();
    let followed: &crate::screen::values::UpdateFollowed = update?;
    let from_text: String = sanitize_external(&followed.from_version);
    let to_text: String = sanitize_external(&followed.to_version);
    // `Some(...)` wraps the finished line for the caller to place under the row.
    return Some(format!("followed an update from {from_text} to {to_text}"));
}

/// What:
///     `RowParts` holds the already-written fields of one rule row before alignment.
/// Why:
///     Widths come from every row first,
///     so each action and detail column aligns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RowParts = { action: string; target: string; detail: string; update?: string };
/// ```
struct RowParts {
    /// The action column text,
    /// such as `allowed` or `visitors`.
    action: String,
    /// The target column text,
    /// such as a program name or folder path.
    target: String,
    /// The detail column text,
    /// such as a signer or remaining time.
    detail: String,
    /// The full program path shown on its own line under the row.
    location: Option<String>,
    /// The product and signer line under a program path.
    product_signer: Option<String>,
    /// The folder program summary shown on the folder's first line when it fits.
    folder_summary: Option<String>,
    /// The second line under the row when the rule followed an update.
    update: Option<String>,
}
/// What:
///     `rule_rows_from` builds rule rows with aligned action,
///     target and detail columns and an optional update line under each,
///     numbered from `first_index` with a shared `max_digits` width.
/// Why:
///     Both the numbered rules list and the unnumbered duration sample use the same row wording and alignment,
///     and the own group of the rules list shares its number width with the unanswered group that follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleRowsFrom(entries: RuleEntry[], now: number, numbered: boolean,
///   firstIndex: number, maxDigits: number): Line[]
/// ```
pub(crate) fn rule_rows_from(
    entries: &[RuleEntry],
    now_unix_seconds: i64,
    numbered: bool,
    first_index: usize,
    max_digits: usize,
) -> Vec<Line> {
    let mut parts: Vec<RowParts> = Vec::new();
    for entry in entries {
        let location: Option<String> = match &entry.rule.target {
            Target::Program {
                path,
                ..
            } => Some(sanitized_path(path)),
            _ => None,
        };
        let mut product_signer: Option<String> = None;
        let mut folder_summary: Option<String> = None;
        match &entry.rule.target {
            Target::Program {
                path,
                signer,
                ..
            } => {
                let file_name: String = crate::screen::rows::program_file_name(path);
                let product: Option<String> = crate::screen::rows::product_note(
                    file_name.as_str(),
                    entry.product_name.as_deref(),
                );
                // `Vec::new()` starts the list of product and signer notes empty.
                let mut product_parts: Vec<String> = Vec::new();
                // What: `is_windows_itself(path)` checks the one classifier for `System`.
                // Why: A rule for System says under its path that it is Windows itself.
                if is_windows_itself(path) {
                    // `.to_string()` copies the shared note into owned text for the row line.
                    product_parts.push(crate::screen::rows::windows_itself_note().to_string());
                }
                if let Some(note) = &product {
                    product_parts.push(note.clone());
                }
                if let Some(company) = signer
                    && !company.trim().is_empty()
                {
                    let company_text: String = sanitize_external(company);
                    product_parts.push(format!("signed by {company_text}"));
                }
                if !product_parts.is_empty() {
                    product_signer = Some(product_parts.join(", "));
                }
            }
            Target::Folder {
                ..
            } => {
                folder_summary = entry.folder_summary.as_ref().map(folder_summary_text);
            }
            Target::Port {
                ..
            } => {}
        }
        parts.push(RowParts {
            action: rule_action_text(entry),
            target: crate::screen::rule_choices::rule_target_text(entry),
            detail: rule_detail_text(entry, now_unix_seconds),
            location,
            product_signer,
            folder_summary,
            update: rule_update_text(entry),
        });
    }
    // `max_digits` is passed in so every row of one screen shares its number width.
    let prefix_width: usize = if numbered { 4 + max_digits + 2 } else { 4 };
    let mut max_action_width: usize = 0;
    for row in &parts {
        let action_width: usize = display_width(&row.action);
        if action_width > max_action_width {
            max_action_width = action_width;
        }
    }
    let action_width: usize = max_action_width.max(ACTION_COLUMN_MIN_WIDTH);
    let target_start: usize = prefix_width + action_width;
    let indent: String = " ".repeat(target_start);
    let mut lines: Vec<Line> = Vec::new();
    for (zero_based, row) in parts.iter().enumerate() {
        let prefix: String = if numbered {
            numbered_prefix(first_index + zero_based, max_digits)
        } else {
            "    ".to_string()
        };
        let mut spans: Vec<Span> = Vec::new();
        spans.push(Span::plain(&prefix));
        spans.push(Span::plain(&row.action));
        let action_padding: usize = action_width.saturating_sub(display_width(&row.action));
        if action_padding > 0 {
            let spaces: String = " ".repeat(action_padding);
            spans.push(Span::plain(&spaces));
        }
        spans.push(Span::plain(&row.target));
        if let Some(summary) = &row.folder_summary {
            spans.push(Span::plain("  "));
            spans.push(Span::unbreakable(summary.as_str()));
        }
        lines.push(Line::new(spans).with_continuation(target_start));
        if let Some(location) = &row.location {
            let location_spans: Vec<Span> =
                Vec::from([Span::plain(&indent), Span::unbreakable(location.as_str())]);
            lines.push(Line::new(location_spans));
        }
        if let Some(product_signer) = &row.product_signer {
            lines.push(
                Line::plain(&format!("{indent}{product_signer}")).with_continuation(target_start),
            );
        }
        if !row.detail.is_empty() {
            lines.push(
                Line::plain(&format!("{indent}{}", row.detail)).with_continuation(target_start),
            );
        }
        if let Some(update_line) = &row.update {
            lines.push(
                Line::plain(&format!("{indent}{update_line}")).with_continuation(target_start),
            );
        }
    }
    return lines;
}

/// What:
///     `rule_rows` builds rows numbered from one with the width of the whole list.
///     `Vec<Line>` owns the row lines;
///     its sibling `&[Line]` borrows another list.
/// Why:
///     The unnumbered duration sample and a rules list without unanswered answers call this simple form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleRows(entries: RuleEntry[], now: number, numbered: boolean): Line[] {
///   return ruleRowsFrom(entries, now, numbered, 1, maxIndexDigits(entries.length));
/// }
/// ```
#[cfg(test)]
pub(crate) fn rule_rows(
    entries: &[RuleEntry],
    now_unix_seconds: i64,
    numbered: bool,
) -> Vec<Line> {
    // The one-based first row and the widest number come from the list itself.
    let first_index: usize = 1;
    // The test-only wrapper names the shared width helper directly so normal builds need no import.
    let max_digits: usize = crate::screen::rows::max_index_digits(entries.len());
    // This tail expression forwards to the shared aligned row builder.
    return rule_rows_from(entries, now_unix_seconds, numbered, first_index, max_digits);
}
