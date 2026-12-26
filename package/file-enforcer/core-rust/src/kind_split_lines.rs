//! What:
//!  The `split-lines` rule kind:
//! split one UTF-8 text file on line boundaries into byte-bounded files under a directory,
//! optionally skipping a leading byte prefix already covered elsewhere,
//! and prune stale files matching the rule's prefix and suffix.
//! Why:
//!  Tools such as Antigravity truncate any single rule file at 24,000 bytes;
//! keeping `AGENTS.md` whole while generating byte-bounded overflow files under `.agents/rules/`
//! lets every harness read the full rule set without duplicating source edits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function splitLinesRule(config: SplitLinesConfig): Rule
//! ```

/// Imports `ValueExpr` from `crate::config_parts`.
use crate::config_parts::ValueExpr;
/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `EntryKind` from `crate::real_fs`.
use crate::real_fs::EntryKind;
/// Imports `Change`,
/// `Rule`,
/// `RulePlan` from `crate::rule`.
use crate::rule::{
    Change,
    Rule,
    RulePlan,
};
/// Imports `Vars`,
/// `evaluate_text` from `crate::value_eval`.
use crate::value_eval::{
    Vars,
    evaluate_text,
};
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `BTreeSet` from `std::collections`.
use std::collections::BTreeSet;

/// What:
///  Upper bound on fixed-point passes when chunk headers interpolate `total`.
///  `usize` is the pointer-sized unsigned integer (siblings:
/// `u32`,
/// `u64`,
/// `i32`,
/// `i64`).
/// Why:
///  The decimal width of `total` can grow at most once per power of ten;
/// eight passes covers up to ten million chunks and guarantees termination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_HEADER_WIDTH_PASSES = 8;
/// ```
const MAX_HEADER_WIDTH_PASSES: usize = 8;

/// What:
///  A planned `split-lines` rule holding its decoded configuration fields.
/// Why:
///  Planning reads `source` through the virtual view,
/// splits the tail past `skip_bytes` into files bounded by `max_bytes`,
/// and prunes stale files matching `<prefix><digits><suffix>` in `directory`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SplitLinesRule implements Rule {
///   id: string; source: string; directory: string; prefix: string; suffix: string;
///   skipBytes?: number; maxBytes: number; header?: ValueExpr;
/// }
/// ```
pub struct SplitLinesRule {
    /// Rule id.
    pub id: String,
    /// Repo-relative input UTF-8 file path.
    pub source: String,
    /// Repo-relative output directory.
    pub directory: String,
    /// Owned output filename prefix inside `directory`.
    pub prefix: String,
    /// Owned output filename suffix inside `directory`.
    pub suffix: String,
    /// Optional leading byte count already covered elsewhere.
    pub skip_bytes: Option<u64>,
    /// Maximum byte size of each emitted file including its header.
    pub max_bytes: u64,
    /// Optional header template prepended to each emitted file.
    pub header: Option<ValueExpr>,
}

/// What:
///  Check whether a single line opens or closes a Markdown fenced code block.
///  `&str` is a borrowed read-only UTF-8 slice (sibling:
/// owned `String`).
/// Why:
///  Blank lines inside a code fence are not paragraph boundaries and must not split a block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFenceDelimiter(line: string): boolean {
///   const trimmed = line.trimStart();
///   return trimmed.startsWith('```') || trimmed.startsWith('~~~');
/// }
/// ```
fn is_fence_delimiter(line: &str) -> bool {
    let trimmed = line.trim_start();
    return trimmed.starts_with("```") || trimmed.starts_with("~~~");
}

/// What:
///  Check whether a line holds only whitespace and line endings.
/// Why:
///  Blank lines outside code fences mark clean paragraph breaks for chunk boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBlankLine(line: string): boolean { return line.trim().length === 0; }
/// ```
fn is_blank_line(line: &str) -> bool {
    return line.trim().is_empty();
}

/// What:
///  Check whether a filename in `directory` belongs to this rule:
/// `<prefix><one or more ASCII digits><suffix>`.
/// Why:
///  Only files matching this exact naming shape are pruned when chunk count shrinks,
/// leaving hand-authored sibling files in the same directory untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOwnedChunkName(name: string, prefix: string, suffix: string): boolean
/// ```
fn is_owned_chunk_name(
    name: &str,
    prefix: &str,
    suffix: &str,
) -> bool {
    // What: `let Some(after_prefix) = ... else { return false; };` unwraps `Option<&str>`,
    // returning early when `name` does not begin with `prefix`.
    // Why: Non-matching sibling files must never be pruned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!name.startsWith(prefix)) return false;
    // const afterPrefix = name.slice(prefix.length);
    // ```
    let Some(after_prefix) = name.strip_prefix(prefix) else {
        return false;
    };
    let Some(digits) = after_prefix.strip_suffix(suffix) else {
        return false;
    };
    if digits.is_empty() {
        return false;
    }
    for byte in digits.bytes() {
        if !byte.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///  Find the byte offset in `source` where emitted chunks begin,
/// or `None` when `source` already fits within `skip_bytes`.
///  `Option<usize>` is "a byte offset or nothing" (TS:
/// `number | undefined`).
/// Why:
///  When `skip_bytes` falls inside a multi-line paragraph (for example a rule truncated at 24,000 bytes),
/// backing up to the start of that paragraph keeps the split rule intact in the first overflow file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function overflowStartOffset(source: string, skipBytes: number): number | undefined
/// ```
fn overflow_start_offset(
    source: &str,
    skip_bytes: usize,
) -> Option<usize> {
    if skip_bytes == 0 {
        return Some(0);
    }
    if source.len() <= skip_bytes {
        return None;
    }
    // What: `&source.as_bytes()[..skip_bytes]` borrows the first `skip_bytes` raw UTF-8 bytes as a slice `&[u8]`.
    // Why: We scan for the last newline byte at or before `skip_bytes`, matching line-boundary truncation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixBytes = Buffer.from(source, 'utf8').subarray(0, skipBytes);
    // ```
    let bytes = source.as_bytes();
    let mut cut_newline: Option<usize> = None;
    let mut scan = skip_bytes;
    while scan > 0 {
        scan -= 1;
        if bytes[scan] == b'\n' {
            cut_newline = Some(scan);
            break;
        }
    }
    let Some(cut_pos) = cut_newline else {
        return Some(0);
    };
    let mut offset: usize = 0;
    let mut in_fence = false;
    let mut has_blank_before_cut = false;
    let mut last_was_blank = false;
    let mut paragraph_start: usize = 0;
    for line in source[..=cut_pos].split_inclusive('\n') {
        if is_fence_delimiter(line) {
            in_fence = !in_fence;
        }
        if !in_fence && is_blank_line(line) {
            has_blank_before_cut = true;
            last_was_blank = true;
            paragraph_start = offset + line.len();
        } else {
            last_was_blank = false;
        }
        offset += line.len();
    }
    if last_was_blank || !has_blank_before_cut {
        return Some(cut_pos + 1);
    }
    return Some(paragraph_start);
}

/// What:
///  Evaluate the optional chunk header with `part` and `total` bound.
///  `Result<String, Diagnostic>` is "header text or a rule error" (TS:
/// `string` or thrown `Diagnostic`).
/// Why:
///  Callers prepend the rendered header before measuring the remaining line budget for each chunk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function evaluateHeader(view: View, header: ValueExpr | undefined, part: number, total: number): string
/// ```
fn evaluate_header(
    view: &mut View,
    header: &Option<ValueExpr>,
    part: usize,
    total: usize,
) -> Result<String, Diagnostic> {
    let Some(expression) = header else {
        return Ok(String::new());
    };
    let mut vars = Vars::new();
    vars.insert("part".to_string(), part.to_string());
    vars.insert("total".to_string(), total.to_string());
    return evaluate_text(view, expression, &vars);
}

/// What:
///  Join a slice of lines into one owned `String`.
/// Why:
///  Keeps chunk assembly linear without rebuilding intermediate strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinLines(lines: string[], start: number, end: number): string
/// ```
fn join_lines(
    lines: &[&str],
    start: usize,
    end: usize,
) -> String {
    let mut total_bytes: usize = 0;
    for line in &lines[start..end] {
        total_bytes += line.len();
    }
    let mut joined = String::with_capacity(total_bytes);
    for line in &lines[start..end] {
        joined.push_str(line);
    }
    return joined;
}

/// What:
///  Partition `lines` into `(start_line, end_line)` slices so each chunk stays within `max_bytes` with its header,
/// preferring blank-line breaks outside fenced code blocks.
/// Why:
///  Separates one pass of greedy partitioning from the fixed-point header-width loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function partitionLines(view: View, rule: SplitLinesRule, lines: string[], maxBytes: number, assumedTotal: number): [number, number][]
/// ```
fn partition_lines(
    view: &mut View,
    rule: &SplitLinesRule,
    lines: &[&str],
    max_bytes: usize,
    assumed_total: usize,
) -> Result<Vec<(usize, usize)>, Diagnostic> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut cursor: usize = 0;
    let mut part: usize = 1;
    while cursor < lines.len() {
        let header_text = evaluate_header(view, &rule.header, part, assumed_total)?;
        if header_text.len() >= max_bytes {
            let message = format!(
                "rule {}: the header for part {part} is {} bytes, leaving no room inside maxBytes ({max_bytes})",
                rule.id,
                header_text.len()
            );
            return Err(Diagnostic::new("chunk-too-large", &message)
                .with_rule(&rule.id)
                .with_path(&rule.source));
        }
        let body_budget = max_bytes - header_text.len();
        let mut chunk_bytes: usize = 0;
        let mut end_index = cursor;
        let mut clean_break_blank: Option<usize> = None;
        let mut in_fence = false;
        while end_index < lines.len() {
            let line = lines[end_index];
            if chunk_bytes + line.len() > body_budget {
                break;
            }
            chunk_bytes += line.len();
            if is_fence_delimiter(line) {
                in_fence = !in_fence;
            }
            if !in_fence && is_blank_line(line) && end_index > cursor {
                clean_break_blank = Some(end_index);
            }
            end_index += 1;
        }
        if end_index == cursor {
            let line_len = lines[cursor].len();
            let message = format!(
                "rule {}: a single line of {} ({line_len} bytes) plus its header ({} bytes) exceeds maxBytes ({max_bytes})",
                rule.id,
                rule.source,
                header_text.len()
            );
            return Err(Diagnostic::new("chunk-too-large", &message)
                .with_rule(&rule.id)
                .with_path(&rule.source));
        }
        if end_index < lines.len()
            && let Some(blank_index) = clean_break_blank
        {
            ranges.push((cursor, blank_index));
            cursor = blank_index + 1;
        } else {
            ranges.push((cursor, end_index));
            cursor = end_index;
        }
        part += 1;
    }
    return Ok(ranges);
}

/// What:
///  Render every chunk with its final header,
/// retrying if the actual chunk count widened `total` enough to push a chunk over `max_bytes`.
/// Why:
///  Guarantees every emitted file is at most `max_bytes` bytes even when `header` interpolates `total`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderChunks(view: View, rule: SplitLinesRule, tail: string, maxBytes: number): string[]
/// ```
fn render_chunks(
    view: &mut View,
    rule: &SplitLinesRule,
    tail: &str,
    max_bytes: usize,
) -> Result<Vec<String>, Diagnostic> {
    if tail.is_empty() {
        return Ok(Vec::new());
    }
    let mut lines: Vec<&str> = Vec::new();
    for line in tail.split_inclusive('\n') {
        lines.push(line);
    }
    let mut assumed_total: usize = 1;
    for _pass in 0..MAX_HEADER_WIDTH_PASSES {
        let ranges = partition_lines(view, rule, &lines, max_bytes, assumed_total)?;
        let actual_total = ranges.len();
        let mut rendered: Vec<String> = Vec::with_capacity(actual_total);
        let mut all_fit = true;
        for (index, (start, end)) in ranges.iter().enumerate() {
            let header_text = evaluate_header(view, &rule.header, index + 1, actual_total)?;
            let body = join_lines(&lines, *start, *end);
            if header_text.len() + body.len() > max_bytes {
                all_fit = false;
                break;
            }
            let mut combined = String::with_capacity(header_text.len() + body.len());
            combined.push_str(&header_text);
            combined.push_str(&body);
            rendered.push(combined);
        }
        if all_fit {
            return Ok(rendered);
        }
        assumed_total = actual_total;
    }
    let message = format!(
        "rule {}: header total width did not converge within {MAX_HEADER_WIDTH_PASSES} passes for maxBytes ({max_bytes})",
        rule.id
    );
    return Err(Diagnostic::new("chunk-too-large", &message)
        .with_rule(&rule.id)
        .with_path(&rule.source));
}

/// What:
///  How the `split-lines` kind plugs into the engine:
/// its id,
/// its kind name and its plan.
/// Why:
///  The plan writes every generated chunk under `directory` and removes stale owned chunk files
/// without touching sibling files that do not match `<prefix><digits><suffix>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SplitLinesRule implements Rule { id(); kind(); plan(view) }
/// ```
impl Rule for SplitLinesRule {
    /// The rule id.
    fn id(&self) -> &str {
        return &self.id;
    }

    /// The kind tag.
    fn kind(&self) -> &str {
        return "split-lines";
    }

    /// Writes each chunk file whole.
    fn whole_file(&self) -> bool {
        return true;
    }

    /// What:
    ///  Read `source`,
    /// emit the byte-bounded chunk files under `directory`,
    /// and prune stale owned chunk files.
    /// Why:
    ///  A missing source fails the run;
    /// a source that fits inside `skip_bytes` prunes any stale chunks cleanly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan(view: View): RulePlan
    /// ```
    fn plan(
        &self,
        view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        let Some(source_text) = view.read_text(&self.source)? else {
            let message = format!("{} does not exist", self.source);
            return Err(Diagnostic::new("input-missing", &message)
                .with_rule(&self.id)
                .with_path(&self.source));
        };
        let max_bytes = match usize::try_from(self.max_bytes) {
            Ok(value) => value,
            Err(_) => usize::MAX,
        };
        let skip_bytes = match self.skip_bytes {
            Some(raw) => match usize::try_from(raw) {
                Ok(value) => value,
                Err(_) => usize::MAX,
            },
            None => 0,
        };
        let chunks = match overflow_start_offset(&source_text, skip_bytes) {
            Some(start) => render_chunks(view, self, &source_text[start..], max_bytes)?,
            None => Vec::new(),
        };
        let total_digits = chunks.len().to_string().len();
        let width = if total_digits > 2 { total_digits } else { 2 };
        let mut plan = RulePlan::default();
        let mut planned_names: BTreeSet<String> = BTreeSet::new();
        for (index, content) in chunks.into_iter().enumerate() {
            let number = index + 1;
            let file_name = format!("{}{number:0width$}{}", self.prefix, self.suffix);
            let path = format!("{}/{file_name}", self.directory);
            planned_names.insert(file_name);
            // What:
            //  `plan.outputs.push(path.clone())` appends a copy of this chunk's repo-relative path to the
            //  plan's output list. `.clone()` on a `String` allocates a fresh OWNED buffer copied from
            //  `path` (its borrowed sibling is `&str`), because `path` itself is moved into the change below.
            // Why:
            //  `outputs` must list the chunk even when the bytes on disk already match what the rule renders.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // plan.outputs.push(path);
            // ```
            plan.outputs.push(path.clone());
            plan.changes.push(Change::Write {
                path,
                content: content.into_bytes(),
                mode: None,
            });
        }
        for (name, kind) in view.list(&self.directory)? {
            if kind != EntryKind::Directory
                && is_owned_chunk_name(&name, &self.prefix, &self.suffix)
                && !planned_names.contains(&name)
            {
                plan.changes.push(Change::Remove {
                    path: format!("{}/{name}", self.directory),
                });
            }
        }
        return Ok(plan);
    }
}
