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
    max_index_digits,
    numbered_prefix,
    program_file_name,
    sanitized_path,
};
/// What:
///     `crate::screen::text` speaks plural counts and remaining times and sanitizes external text.
/// Why:
///     Folder counts and expiry phrases use the shared speech rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayWidth, formatPlural, formatRemaining, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    display_width,
    format_plural,
    format_remaining,
    sanitize_external,
};
/// What:
///     `crate::screen::values::{ FolderSummary, RuleEntry }` are the rule row values.
/// Why:
///     A rule row reads its rule,
///     product name,
///     folder count,
///     waiting program and update note from these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderSummary, RuleEntry } from './values.ts';
/// ```
use crate::screen::values::{
    FolderSummary,
    RuleEntry,
};

/// The narrowest action column in a rule row;
/// `visitors` plus two spaces fills it.
const ACTION_COLUMN_MIN_WIDTH: usize = 10;
/// The extra spaces after the widest rule target in a numbered list.
const NUMBERED_TARGET_GAP: usize = 8;
/// The extra spaces after the widest rule target in an unnumbered row block.
const UNNUMBERED_TARGET_GAP: usize = 4;

/// What:
///     `folder_summary_text` writes a folder rule's program count and any new programs today.
/// Why:
///     A folder row says `267 programs, 1 new today` so the person sees how much the rule covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderSummaryText(summary: FolderSummary): string
/// ```
pub(crate) fn folder_summary_text(summary: &FolderSummary) -> String {
    let programs: String = format_plural(summary.program_count, "program", "programs");
    if summary.new_today > 0 {
        return format!("{programs}, {} new today", summary.new_today);
    }
    return programs;
}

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
///     `rule_target_text` writes the target column of one rule row:
///     product or file name for a program,
///     folder path for a folder,
///     or `port N, your home network` for visitors.
/// Why:
///     The rules list shows a readable target for every kind of stored rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleTargetText(entry: RuleEntry): string
/// ```
fn rule_target_text(entry: &RuleEntry) -> String {
    // `match` on a borrow of the target extracts its fields without moving the rule.
    match &entry.rule.target {
        Target::Program {
            path,
            ..
        } => {
            let file_name: String = program_file_name(path);
            let product: Option<&str> = entry.product_name.as_deref();
            return crate::screen::rows::name_with_product(&file_name, product);
        }
        Target::Folder {
            path,
        } => {
            return sanitized_path(path);
        }
        Target::Port {
            port,
            ..
        } => {
            return format!("port {port}, your home network");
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
            parts.push(format_remaining(remaining));
        }
        Expiry::UntilRestart {
            ..
        } => {
            if entry.nobody_answered {
                parts.push("until the PC restarts, nobody answered".to_string());
            } else {
                parts.push("until the PC restarts".to_string());
            }
        }
        Expiry::Forever => {}
    }
    // `match` on the target adds the detail its kind carries.
    match &entry.rule.target {
        Target::Program {
            signer,
            limit,
            ..
        } => {
            // `Option<&Limit>` is either a borrowed limit or nothing.
            let limit_value: Option<&Limit> = limit.as_ref();
            if let Some(chosen_limit) = limit_value {
                parts.push(rule_limit_text(chosen_limit));
            }
            let signer_text: Option<&str> = signer.as_deref();
            if let Some(company) = signer_text
                && !company.trim().is_empty()
            {
                let company_text: String = sanitize_external(company);
                parts.push(format!("signed by {company_text}"));
            }
        }
        Target::Folder {
            ..
        } => {
            // `Option<&FolderSummary>` borrows the summary when this folder row has one.
            let summary: Option<&FolderSummary> = entry.folder_summary.as_ref();
            if let Some(counts) = summary {
                parts.push(folder_summary_text(counts));
            }
        }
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
    /// The second line under the row when the rule followed an update.
    update: Option<String>,
}
/// What:
///     `rule_rows` builds rule rows with aligned action,
///     target and detail columns and an optional update line under each.
/// Why:
///     Both the numbered rules list and the unnumbered duration sample use the same row wording and alignment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleRows(entries: RuleEntry[], now: number, numbered: boolean): Line[]
/// ```
pub(crate) fn rule_rows(
    entries: &[RuleEntry],
    now_unix_seconds: i64,
    numbered: bool,
) -> Vec<Line> {
    // An owned list starts empty; `Vec::new()` is its constructor.
    let mut parts: Vec<RowParts> = Vec::new();
    for entry in entries {
        let location: Option<String> = match &entry.rule.target {
            Target::Program {
                path,
                ..
            } => Some(sanitized_path(path)),
            _ => None,
        };
        parts.push(RowParts {
            action: rule_action_text(entry),
            target: rule_target_text(entry),
            detail: rule_detail_text(entry, now_unix_seconds),
            location,
            update: rule_update_text(entry),
        });
    }
    let max_digits: usize = max_index_digits(entries.len());
    let prefix_width: usize = if numbered { 4 + max_digits + 2 } else { 4 };
    let mut max_action_width: usize = 0;
    let mut max_target_width: usize = 0;
    for row in &parts {
        let action_width: usize = display_width(&row.action);
        if action_width > max_action_width {
            max_action_width = action_width;
        }
        let target_width: usize = display_width(&row.target);
        if target_width > max_target_width {
            max_target_width = target_width;
        }
    }
    let action_width: usize = max_action_width.max(ACTION_COLUMN_MIN_WIDTH);
    let target_start: usize = prefix_width + action_width;
    let gap: usize = if numbered {
        NUMBERED_TARGET_GAP
    } else {
        UNNUMBERED_TARGET_GAP
    };
    let detail_column: usize = target_start + max_target_width + gap;
    let mut lines: Vec<Line> = Vec::new();
    for (zero_based, row) in parts.iter().enumerate() {
        let prefix: String = if numbered {
            numbered_prefix(zero_based + 1, max_digits)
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
        let mut detail_span: usize = 0;
        if !row.detail.is_empty() {
            let target_end: usize = target_start + display_width(&row.target);
            let detail_padding: usize = detail_column.saturating_sub(target_end);
            if detail_padding > 0 {
                let spaces: String = " ".repeat(detail_padding);
                spans.push(Span::plain(&spaces));
            }
            detail_span = spans.len();
            spans.push(Span::plain(&row.detail));
        }
        let mut row_line: Line = Line::new(spans);
        if !row.detail.is_empty() {
            row_line = row_line.with_detail_hang(detail_span, detail_column, target_start);
        }
        lines.push(row_line);
        if let Some(location) = &row.location {
            let indent: String = " ".repeat(target_start);
            let location_spans: Vec<Span> =
                Vec::from([Span::plain(&indent), Span::unbreakable(location.as_str())]);
            lines.push(Line::new(location_spans));
        }
        if let Some(update_line) = &row.update {
            let indent: String = " ".repeat(target_start);
            let update_spans: Vec<Span> =
                Vec::from([Span::plain(&indent), Span::plain(update_line)]);
            lines.push(Line::new(update_spans));
        }
    }
    return lines;
}
