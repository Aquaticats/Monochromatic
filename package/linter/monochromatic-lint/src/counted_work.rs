//! What:
//!  The counts of work the crate's cost controls read,
//!  one counter for each cost a round measured.
//! Why:
//!  Each of these paths reads unbounded input,
//!  and a control that timed one would read this machine's load rather than the code,
//!  so the control counts the work the path did and fails when that work grows with the input squared.
//!  Test builds only,
//!  so a release artifact carries no counter and no branch on one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let foldedNodes = 0; let askedRuns = 0; let hostIndexes = 0;
//! ```

/// Import the cell the counters live in.
use std::cell::Cell;

// What: one counter per thread, because the test runner runs several tests at once in one process.
// Why: a counter shared between tests would add two tests' work together and make both controls meaningless.
thread_local! {
    /// The paragraph nodes the prose fold visited.
    static FOLDED_NODES: Cell<usize> = const { Cell::new(0) };
    /// The prose runs the break-point questions stepped over.
    static ASKED_RUNS: Cell<usize> = const { Cell::new(0) };
    /// The prose runs the searches for a break point's own run compared.
    static SEARCHED_RUNS: Cell<usize> = const { Cell::new(0) };
    /// The host position indexes a projection built.
    static HOST_INDEXES: Cell<usize> = const { Cell::new(0) };
    /// The host bytes those indexes were built over.
    static HOST_INDEX_BYTES: Cell<usize> = const { Cell::new(0) };
    /// The walks of one node's subtree any rule asked for.
    static SUBTREE_WALKS: Cell<usize> = const { Cell::new(0) };
    /// The Rust parses the crate started.
    static RUST_PARSES: Cell<usize> = const { Cell::new(0) };
    /// The Rust source bytes those parses read.
    static RUST_PARSE_BYTES: Cell<usize> = const { Cell::new(0) };
    /// The Markdown parses the crate started.
    static MARKDOWN_PARSES: Cell<usize> = const { Cell::new(0) };
    /// The Markdown source bytes those parses read.
    static MARKDOWN_PARSE_BYTES: Cell<usize> = const { Cell::new(0) };
    /// The doc-comment extractions the crate ran.
    static DOC_EXTRACTIONS: Cell<usize> = const { Cell::new(0) };
    /// The fence extractions the crate ran.
    static FENCE_EXTRACTIONS: Cell<usize> = const { Cell::new(0) };
    /// The mapping lines the span and edit lookups stepped over.
    static MAPPING_LINE_STEPS: Cell<usize> = const { Cell::new(0) };
    /// The bytes the processor rewrites copied into output strings.
    static REWRITE_BYTES: Cell<usize> = const { Cell::new(0) };
    /// The bytes the newline lookup scanned past its offset.
    static NEWLINE_SCAN_BYTES: Cell<usize> = const { Cell::new(0) };
    /// The host position queries the crate answered.
    static SPAN_QUERIES: Cell<usize> = const { Cell::new(0) };
    /// The finding messages the at-no-boundary rule built.
    static MESSAGE_BUILDS: Cell<usize> = const { Cell::new(0) };
    /// The text scans the physical-line splitter made.
    static TEXT_SCANS: Cell<usize> = const { Cell::new(0) };
    /// The text bytes those scans read.
    static TEXT_SCAN_BYTES: Cell<usize> = const { Cell::new(0) };
}

/// Count one node a prose fold visited.
pub(crate) fn note_folded_node() {
    FOLDED_NODES.with(|count| return count.set(count.get() + 1));
}

/// How many nodes the prose folds of this thread visited.
pub(crate) fn folded_nodes() -> usize {
    return FOLDED_NODES.with(|count| return count.get());
}

/// Count one prose run a break-point question stepped over.
pub(crate) fn note_asked_run() {
    ASKED_RUNS.with(|count| return count.set(count.get() + 1));
}

/// How many prose runs the break-point questions of this thread stepped over.
pub(crate) fn asked_runs() -> usize {
    return ASKED_RUNS.with(|count| return count.get());
}

/// Count one prose run a search for the run at an offset compared.
pub(crate) fn note_searched_run() {
    SEARCHED_RUNS.with(|count| return count.set(count.get() + 1));
}

/// How many prose runs the searches of this thread compared.
///  A search that read every run from the first one counts one per run,
///  so a question answered by a whole-paragraph scan shows in this count.
pub(crate) fn searched_runs() -> usize {
    return SEARCHED_RUNS.with(|count| return count.get());
}

/// Count one walk of one node's subtree.
pub(crate) fn note_subtree_walk() {
    SUBTREE_WALKS.with(|count| return count.set(count.get() + 1));
}

/// How many subtree walks the rules of this thread asked for.
pub(crate) fn subtree_walks() -> usize {
    return SUBTREE_WALKS.with(|count| return count.get());
}

/// Count one host position index a projection built,
///  and the bytes it was built over.
pub(crate) fn note_host_index(bytes: usize) {
    HOST_INDEXES.with(|count| return count.set(count.get() + 1));
    HOST_INDEX_BYTES.with(|count| return count.set(count.get() + bytes));
}

/// How many host bytes the indexes of this thread were built over.
pub(crate) fn host_index_bytes() -> usize {
    return HOST_INDEX_BYTES.with(|count| return count.get());
}

/// How many host position indexes the projections of this thread built.
pub(crate) fn host_indexes() -> usize {
    return HOST_INDEXES.with(|count| return count.get());
}

/// Count one Rust parse and the bytes it read.
pub(crate) fn note_rust_parse(bytes: usize) {
    RUST_PARSES.with(|count| return count.set(count.get() + 1));
    RUST_PARSE_BYTES.with(|count| return count.set(count.get() + bytes));
}

/// How many Rust parses this thread started.
pub(crate) fn rust_parses() -> usize {
    return RUST_PARSES.with(|count| return count.get());
}

/// How many Rust source bytes those parses read.
pub(crate) fn rust_parse_bytes() -> usize {
    return RUST_PARSE_BYTES.with(|count| return count.get());
}

/// Count one Markdown parse and the bytes it read.
pub(crate) fn note_markdown_parse(bytes: usize) {
    MARKDOWN_PARSES.with(|count| return count.set(count.get() + 1));
    MARKDOWN_PARSE_BYTES.with(|count| return count.set(count.get() + bytes));
}

/// How many Markdown parses this thread started.
pub(crate) fn markdown_parses() -> usize {
    return MARKDOWN_PARSES.with(|count| return count.get());
}

/// How many Markdown source bytes those parses read.
pub(crate) fn markdown_parse_bytes() -> usize {
    return MARKDOWN_PARSE_BYTES.with(|count| return count.get());
}

/// Count one doc-comment extraction.
pub(crate) fn note_doc_extraction() {
    DOC_EXTRACTIONS.with(|count| return count.set(count.get() + 1));
}

/// How many doc-comment extractions this thread ran.
pub(crate) fn doc_extractions() -> usize {
    return DOC_EXTRACTIONS.with(|count| return count.get());
}

/// Count one fence extraction.
pub(crate) fn note_fence_extraction() {
    FENCE_EXTRACTIONS.with(|count| return count.set(count.get() + 1));
}

/// How many fence extractions this thread ran.
pub(crate) fn fence_extractions() -> usize {
    return FENCE_EXTRACTIONS.with(|count| return count.get());
}

/// Count the mapping lines one lookup stepped over.
pub(crate) fn note_mapping_line_step() {
    MAPPING_LINE_STEPS.with(|count| return count.set(count.get() + 1));
}

/// How many mapping lines the lookups of this thread stepped over.
pub(crate) fn mapping_line_steps() -> usize {
    return MAPPING_LINE_STEPS.with(|count| return count.get());
}

/// Count bytes one rewrite copied into its output.
pub(crate) fn note_rewrite_bytes(bytes: usize) {
    REWRITE_BYTES.with(|count| return count.set(count.get() + bytes));
}

/// How many bytes the rewrites of this thread copied.
pub(crate) fn rewrite_bytes() -> usize {
    return REWRITE_BYTES.with(|count| return count.get());
}

/// Count bytes the newline lookup scanned.
pub(crate) fn note_newline_scan_bytes(bytes: usize) {
    NEWLINE_SCAN_BYTES.with(|count| return count.set(count.get() + bytes));
}

/// How many bytes the newline lookups of this thread scanned.
pub(crate) fn newline_scan_bytes() -> usize {
    return NEWLINE_SCAN_BYTES.with(|count| return count.get());
}

/// Count one host position query.
pub(crate) fn note_span_query() {
    SPAN_QUERIES.with(|count| return count.set(count.get() + 1));
}

/// How many host position queries this thread answered.
pub(crate) fn span_queries() -> usize {
    return SPAN_QUERIES.with(|count| return count.get());
}

/// Count one finding message the at-no-boundary rule built.
pub(crate) fn note_message_build() {
    MESSAGE_BUILDS.with(|count| return count.set(count.get() + 1));
}

/// How many finding messages that rule built.
pub(crate) fn message_builds() -> usize {
    return MESSAGE_BUILDS.with(|count| return count.get());
}

/// Count one text scan and the bytes it read.
pub(crate) fn note_text_scan(bytes: usize) {
    TEXT_SCANS.with(|count| return count.set(count.get() + 1));
    TEXT_SCAN_BYTES.with(|count| return count.set(count.get() + bytes));
}

/// How many bytes those text scans read.
pub(crate) fn text_scan_bytes() -> usize {
    return TEXT_SCAN_BYTES.with(|count| return count.get());
}

/// Start one control from nothing counted.
pub(crate) fn reset() {
    FOLDED_NODES.with(|count| return count.set(0));
    ASKED_RUNS.with(|count| return count.set(0));
    SEARCHED_RUNS.with(|count| return count.set(0));
    HOST_INDEXES.with(|count| return count.set(0));
    HOST_INDEX_BYTES.with(|count| return count.set(0));
    SUBTREE_WALKS.with(|count| return count.set(0));
    RUST_PARSES.with(|count| return count.set(0));
    RUST_PARSE_BYTES.with(|count| return count.set(0));
    MARKDOWN_PARSES.with(|count| return count.set(0));
    MARKDOWN_PARSE_BYTES.with(|count| return count.set(0));
    DOC_EXTRACTIONS.with(|count| return count.set(0));
    FENCE_EXTRACTIONS.with(|count| return count.set(0));
    MAPPING_LINE_STEPS.with(|count| return count.set(0));
    REWRITE_BYTES.with(|count| return count.set(0));
    NEWLINE_SCAN_BYTES.with(|count| return count.set(0));
    SPAN_QUERIES.with(|count| return count.set(0));
    MESSAGE_BUILDS.with(|count| return count.set(0));
    TEXT_SCANS.with(|count| return count.set(0));
    TEXT_SCAN_BYTES.with(|count| return count.set(0));
}
