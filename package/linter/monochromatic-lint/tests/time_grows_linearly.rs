//! What:
//!  Times the linter's Markdown and Rust rules at two input sizes over a page of list items and links,
//!  a list of topics with explanations,
//!  a file of many functions,
//!  and one long paragraph,
//!  and fails a test when the time grows much faster than the input.
//! Why:
//!  The linter runs over every changed file of every commit,
//!  a rule that reads the whole text again for every line passes every correctness test
//!  and only slows down on the largest file a person commits.
//!  Calling the production dispatchers over one text in memory does not start the executable for each measurement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-linearly.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

use monochromatic_empty_home as _;

/// What:
///     `#[path = "..."] mod time_growth;` compiles the named file as a module of this test program,
///     as if its text stood here.
///     It is the one source file of `package/time-growth-with-input-size/core-rust`.
/// Why:
///     This package publishes to crates.io and cannot list that unpublished package as a development dependency;
///     the measurement package's `README.md` says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../../../time-growth-with-input-size/core-rust/src/index.ts';
/// ```
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;

/// Import the finding model the assertions read the rule code from.
/// What:
///     `Diagnostic` is one reported finding with its rule code and position.
/// Why:
///     A named helper checks the findings for the expected code without a closure
///     the repository's `implicit_return` Clippy lint rejects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Diagnostic } from 'monochromatic-lint';
/// ```
use monochromatic_lint::diagnostic::Diagnostic;
/// Import the finding severity the enabled rules report with.
/// What:
///     `Severity` is the linter's two-way choice between a warning and an error finding.
/// Why:
///     Selecting every rule at error severity runs each rule's real check exactly as repository configuration does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Severity } from 'monochromatic-lint';
/// ```
use monochromatic_lint::diagnostic::Severity;
/// Import the production Markdown dispatcher that runs every selected rule over one parse.
/// What:
///     `check_markdown_rules` takes the parsed document,
///     the selected rule settings,
///     the rustdoc flag and the optional LFS context.
/// Why:
///     Calling it is how the program runs all Markdown rules on one text without starting the executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkMarkdownRules } from 'monochromatic-lint';
/// ```
use monochromatic_lint::markdown_dispatch::check_markdown_rules;
/// Import the typed Markdown rule selection the dispatcher reads.
/// What:
///     `MarkdownRuleSettings` holds one optional severity per shipped Markdown rule.
/// Why:
///     A test can select every rule in memory instead of reading a configuration file for each measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MarkdownRuleSettings } from 'monochromatic-lint';
/// ```
use monochromatic_lint::markdown_rule_settings::MarkdownRuleSettings;
/// Import the owned Markdown parse the rules read.
/// What:
///     `MarkdownSource` owns the source text,
///     its syntax tree and its position index,
///     built once per check as the program builds it per file.
/// Why:
///     The timed work must include the parser the program runs on every changed file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MarkdownSource } from 'monochromatic-lint';
/// ```
use monochromatic_lint::markdown_source::MarkdownSource;
/// Import the production Rust syntax-rule dispatcher.
/// What:
///     `check_syntax_rules` runs the selected syntax-only Rust rules over one parsed source.
/// Why:
///     Calling it is how the program runs those rules on one text without starting the executable or cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkSyntaxRules } from 'monochromatic-lint';
/// ```
use monochromatic_lint::rust_dispatch::check_syntax_rules;
/// Import the typed Rust rule selection the dispatcher reads.
/// What:
///     `RustRuleSettings` holds one optional setting per shipped Rust rule.
/// Why:
///     Selecting every syntax-only Rust rule in memory runs all of them on one text for the measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RustRuleSettings } from 'monochromatic-lint';
/// ```
use monochromatic_lint::rust_rule_settings::RustRuleSettings;
/// Import the line-budget setting and the default line limit it reads.
/// What:
///     `LineBudget` pairs one selected severity with the code-line limit,
///     and `DEFAULT_MAX_LINES` is the limit a configuration omits.
/// Why:
///     Selecting `rust/max-lines` with the shipped default runs the same line budget the repository uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_MAX_LINES, type LineBudget } from 'monochromatic-lint';
/// ```
use monochromatic_lint::rust_rule_settings::{
    DEFAULT_MAX_LINES,
    LineBudget,
};
/// Import the owned Rust parse the rules read.
/// What:
///     `RustSource` owns the source text,
///     its syntax tree and its line index,
///     built once per check as the program builds it per file.
/// Why:
///     The timed work must include the parser the program runs on every changed Rust file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RustSource } from 'monochromatic-lint';
/// ```
use monochromatic_lint::rust_source::RustSource;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The timed rules' findings must not be skipped because nobody reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     One line of the long Markdown page:
///     a list item with a link and a sentence end.
/// Why:
///     Repeating it gives the page many list items and links while staying valid Markdown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_ITEM = '- An item with a [link](https://example.invalid/path) and some words.\n';
/// ```
const LIST_ITEM: &str = "- An item with a [link](https://example.invalid/path) and some words.\n";
/// What:
///     The heading at the end of the long Markdown page.
/// Why:
///     Its trailing period makes the trailing-punctuation rule report at the very end of the page,
///     proving the rules reached the whole input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAST_HEADING = '# A heading ending with punctuation.\n';
/// ```
const LAST_HEADING: &str = "# A heading ending with punctuation.\n";
/// What:
///     The finding code the last heading produces.
/// Why:
///     Asserting that code proves the page was parsed and the rules reached its final line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKDOWN_TAIL_CODE = 'markdown/no-trailing-punctuation';
/// ```
const MARKDOWN_TAIL_CODE: &str = "markdown/no-trailing-punctuation";
/// What:
///     One line of the long paragraph,
///     holding plain words and no sentence-ending punctuation.
/// Why:
///     Repeating it without blank lines makes one paragraph of many lines whose every break the rule inspects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARAGRAPH_LINE = 'a plain line of prose words without punctuation\n';
/// ```
const PARAGRAPH_LINE: &str = "a plain line of prose words without punctuation\n";
/// What:
///     The finding code the long paragraph's unbroken lines produce.
/// Why:
///     Asserting it proves the paragraph rule walked the whole paragraph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARAGRAPH_BREAK_CODE = 'markdown/semantic-line-breaks-at-no-boundary';
/// ```
const PARAGRAPH_BREAK_CODE: &str = "markdown/semantic-line-breaks-at-no-boundary";
/// What:
///     The file name given to each parsed Markdown source.
/// Why:
///     The rule findings carry the name and `.md` selects Markdown parsing as the program's routing does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKDOWN_NAME = 'long-page.md';
/// ```
const MARKDOWN_NAME: &str = "long-page.md";
/// What:
///     The first line of every generated Rust file,
///     an inner doc comment that documents the file.
/// Why:
///     It keeps the file's own declaration documented while functions repeated after it exercise the doc rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUST_FILE_DOC = '//! A file of many functions.\n';
/// ```
const RUST_FILE_DOC: &str = "//! A file of many functions.\n";
/// What:
///     The doc comment placed above each generated function.
/// Why:
///     Documented functions leave only the deliberate tail finding to assert while still making the rule inspect each item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FUNCTION_DOC = '/// Documented function.\n';
/// ```
const FUNCTION_DOC: &str = "/// Documented function.\n";
/// What:
///     The last function of every generated Rust file,
///     left undocumented on purpose.
/// Why:
///     Its missing-rustdoc finding proves the rule reached the last function of the whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNDOCUMENTED_TAIL = 'fn undocumented_tail() {}\n';
/// ```
const UNDOCUMENTED_TAIL: &str = "fn undocumented_tail() {}\n";
/// What:
///     The finding code the undocumented tail function produces.
/// Why:
///     Asserting it proves the Rust syntax rules reached the whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUST_TAIL_CODE = 'rust/require-rustdoc';
/// ```
const RUST_TAIL_CODE: &str = "rust/require-rustdoc";
/// What:
///     The file name given to each parsed Rust source.
/// Why:
///     Its `.rs` extension selects the Rust path and its name is no sidecar file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUST_NAME = 'many-functions.rs';
/// ```
const RUST_NAME: &str = "many-functions.rs";
/// What:
///     The first item count the list-page test starts from.
/// Why:
///     The shared measurement doubles it until a run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_LIST_ITEMS = 64;
/// ```
const FIRST_LIST_ITEMS: usize = 64;
/// What:
///     The first function count the Rust-file test starts from.
/// Why:
///     The shared measurement doubles it until a run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_FUNCTIONS = 32;
/// ```
const FIRST_FUNCTIONS: usize = 32;
/// What:
///     The first line count the long-paragraph test starts from.
/// Why:
///     The shared measurement doubles it until a run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PARAGRAPH_LINES = 256;
/// ```
const FIRST_PARAGRAPH_LINES: usize = 256;

/// What:
///     Select every shipped Markdown rule at error severity.
/// Why:
///     The program applies a configuration selection to each rule;
///     this selection is the in-memory equivalent with no rule left off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markdownSettings(): MarkdownRuleSettings
/// ```
fn markdown_settings() -> MarkdownRuleSettings {
    // One copied severity fills every rule field because `Severity` is a plain value.
    let error: Severity = Severity::Error;
    // The LFS rule needs a repository context, which a single text in memory has none of.
    return MarkdownRuleSettings {
        heading_increment: Some(error),
        commands_show_output: Some(error),
        no_duplicate_heading: Some(error),
        single_h1: Some(error),
        no_trailing_punctuation: Some(error),
        no_bare_urls: Some(error),
        no_emphasis_as_heading: Some(error),
        fenced_code_language: Some(error),
        non_closing_fence_delimiter: Some(error),
        reference_definitions: Some(error),
        link_image_style: Some(error),
        no_pipe_tables: Some(error),
        semantic_line_breaks: Some(error),
        semantic_line_breaks_at_no_boundary: Some(error),
        lfs_image_url: None,
    };
}

/// What:
///     Select every syntax-only Rust rule at error severity with the shipped line budget.
/// Why:
///     The syntax rules need no Cargo workspace,
///     so the test runs all of them over one parsed text the way the program's syntax pass does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustSettings(): RustRuleSettings
/// ```
fn rust_settings() -> RustRuleSettings {
    // A named budget pairs the error severity with the default line limit the configuration omits.
    let budget: LineBudget = LineBudget {
        severity: Severity::Error,
        max: DEFAULT_MAX_LINES,
    };
    // Workspace-backed checks are package-level steps outside one text and stay off here.
    return RustRuleSettings {
        max_lines: Some(budget),
        rustdoc: Some(Severity::Error),
        explicit_types: None,
        tests_in_sidecars: Some(Severity::Error),
        only_the_library_takes_connections: None,
        avoidable_closure: None,
        folder_uses_links: None,
        file_order_in_folder: None,
    };
}

/// What:
///     Build one long Markdown page of list items and links,
///     ending in a heading whose trailing period is a finding.
/// Why:
///     This is the many-blocks shape:
///     work done once per list item or link over the whole page grows with the square of the item count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markdownListPage(items: number): string
/// ```
fn markdown_list_page(items: usize) -> String {
    // An owned growable text receives every repeated line.
    let mut text: String = String::new();
    for _item in 0..items {
        // `.push_str(&str)` appends one borrowed line to the owned text.
        text.push_str(LIST_ITEM);
    }
    // The last heading makes the rules report at the end of the whole page.
    text.push_str(LAST_HEADING);
    // The whole input.
    return text;
}

/// What:
///     Build one paragraph of `lines` plain lines with no blank line between them.
/// Why:
///     This is the long-paragraph shape:
///     a rule that reads the paragraph from its start again for each line grows with the square of the line count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markdownLongParagraph(lines: number): string
/// ```
fn markdown_long_paragraph(lines: usize) -> String {
    let mut text: String = String::new();
    for _line in 0..lines {
        text.push_str(PARAGRAPH_LINE);
    }
    return text;
}

/// What:
///     Build a Rust file of `functions` documented one-line functions and one undocumented tail function.
/// Why:
///     This is the many-functions shape:
///     work done once per function over the whole file grows with the square of the function count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustFileOfFunctions(functions: number): string
/// ```
fn rust_file_of_functions(functions: usize) -> String {
    let mut text: String = String::from(RUST_FILE_DOC);
    for index in 0..functions {
        // The doc line satisfies `rust/require-rustdoc` for the function that follows it.
        text.push_str(FUNCTION_DOC);
        // `.to_string()` builds an owned number spelling used in the function's name and body.
        let number: String = index.to_string();
        // `format!` builds one owned line from its template; the string is appended at once.
        let line: String = format!("fn function_{number}() -> usize {{ {number} }}\n");
        text.push_str(line.as_str());
    }
    // The tail function is missing its doc comment, so the rule has a finding at the end of the file.
    text.push_str(UNDOCUMENTED_TAIL);
    return text;
}

/// What:
///     Whether any finding carries the expected rule code.
/// Why:
///     The timed rules must have reported at the end of the input,
///     and a named helper keeps the assertion free of an implicit-return closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasCode(findings: Diagnostic[], expectedCode: string): boolean
/// ```
fn has_code(
    findings: &[Diagnostic],
    expected_code: &str,
) -> bool {
    for finding in findings {
        if finding.code == expected_code {
            return true;
        }
    }
    return false;
}

/// What:
///     Parse and check one Markdown text through the production dispatcher,
///     assert its tail finding is present,
///     and hide the findings from the optimiser.
/// Why:
///     The timed work must run every Markdown rule as the program does and must reach the end of the whole text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkMarkdownText(text: string, settings: MarkdownRuleSettings, expectedCode: string): void
/// ```
fn check_markdown_text(
    text: &str,
    settings: &MarkdownRuleSettings,
    expected_code: &str,
) {
    // `String::from(text)` copies the borrowed text into the owned buffer the parser takes.
    let document: MarkdownSource =
        MarkdownSource::new(String::from(MARKDOWN_NAME), String::from(text), false)
            .expect("the generated Markdown parses");
    // One dispatch call runs every selected rule over the shared parse.
    let findings = check_markdown_rules(&document, settings, false, None);
    // The helper succeeds only when the rule that reports at the end of the input did run.
    assert!(has_code(findings.as_slice(), expected_code));
    // Keep the result alive so the optimiser cannot skip building it.
    black_box(findings);
}

/// What:
///     Parse and check one Rust text through the production syntax dispatcher,
///     assert its tail finding is present,
///     and hide the findings from the optimiser.
/// Why:
///     The timed work must run every syntax rule as the program does and must reach the end of the whole text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkRustText(text: string, settings: RustRuleSettings, expectedCode: string): void
/// ```
fn check_rust_text(
    text: &str,
    settings: &RustRuleSettings,
    expected_code: &str,
) {
    // `String::from(text)` copies the borrowed text into the owned buffer the parser takes.
    let source: RustSource = RustSource::new(String::from(RUST_NAME), String::from(text));
    // One dispatch call runs every selected syntax rule over the shared parse.
    let findings = check_syntax_rules(&source, settings);
    // The helper succeeds only when the rule that reports at the end of the input did run.
    assert!(has_code(findings.as_slice(), expected_code));
    // Keep the result alive so the optimiser cannot skip building it.
    black_box(findings);
}

/// What:
///     `#[test]` marks a test that times every Markdown rule over a long page of list items and links.
/// Why:
///     A rule that reads the whole page again for each item or link grows with the square of the count.
///     On 2026-12-25,
///     five runs on a rented 4-vCPU n2-standard-4 machine (Intel Xeon CPU @ 2.80 GHz)
///     measured growth of 3.70 to 4.02 times for four times the items;
///     one and a half times the highest is 6.03,
///     and the helper's shared limit is eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('checks a long page of list items and links in time that grows with its length', () => { ... });
/// ```
#[test]
fn time_growth_over_markdown_list_page_is_linear() {
    // The selected rules stay fixed across every sized input of this test.
    let settings: MarkdownRuleSettings = markdown_settings();
    time_growth::assert_time_grows_linearly(
        "a long Markdown page of list items and links, all Markdown rules",
        FIRST_LIST_ITEMS,
        markdown_list_page,
        |text: &mut String| {
            // The timed check runs every selected rule over this text and asserts the tail finding.
            check_markdown_text(text.as_str(), &settings, MARKDOWN_TAIL_CODE);
        },
    );
}

/// What:
///     An entire list of distinct topics with their own paragraphs.
/// Why:
///     The ordinary link list never reaches the sibling and collision checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function topicList(items: number): string
/// ```
fn topic_list(items: usize) -> String {
    // A real parent enables the grouped content edit.
    let mut text = String::from("# Topics\n\n");
    for item in 0..items {
        // Each name is distinct so the planner has to check all proposed headings.
        text.push_str(&format!("- Topic {item}\n\n  Read the details.\n\n"));
    }
    return text;
}

/// A longer sibling list must not cause one scan of the entire list per topic.
#[test]
fn time_growth_over_markdown_topic_siblings_is_linear() {
    // Reuse the ordinary list test's input sizes and rule selection.
    let settings = markdown_settings();
    time_growth::assert_time_grows_linearly(
        "a list of topics and their explanations",
        FIRST_LIST_ITEMS,
        topic_list,
        |text: &mut String| {
            // Require a section finding in the timed path.
            check_markdown_text(text.as_str(), &settings, "markdown/no-emphasis-as-heading");
        },
    );
}

/// What:
///     `#[test]` marks a test that times every Markdown rule over one long paragraph of many lines.
/// Why:
///     A rule that scans the paragraph from its start for each line grows with the square of the line count.
///     On 2026-12-25,
///     five runs on a rented 4-vCPU n2-standard-4 machine (Intel Xeon CPU @ 2.80 GHz)
///     measured growth of 3.99 to 4.10 times for four times the lines;
///     one and a half times the highest is 6.15,
///     and the helper's shared limit is eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('checks one long paragraph in time that grows with its line count', () => { ... });
/// ```
#[test]
fn time_growth_over_one_long_paragraph_is_linear() {
    // The selected rules stay fixed across every sized input of this test.
    let settings: MarkdownRuleSettings = markdown_settings();
    time_growth::assert_time_grows_linearly(
        "one long Markdown paragraph of many lines, all Markdown rules",
        FIRST_PARAGRAPH_LINES,
        markdown_long_paragraph,
        |text: &mut String| {
            // The timed check runs every selected rule over this text and asserts a paragraph finding.
            check_markdown_text(text.as_str(), &settings, PARAGRAPH_BREAK_CODE);
        },
    );
}

/// What:
///     `#[test]` marks a test that times every Rust syntax rule over a long file of many functions.
/// Why:
///     A rule that reads the whole file again for each function grows with the square of the function count.
///     On 2026-12-25,
///     five runs on a rented 4-vCPU n2-standard-4 machine (Intel Xeon CPU @ 2.80 GHz)
///     measured growth of 3.87 to 4.04 times for four times the functions;
///     one and a half times the highest is 6.06,
///     and the helper's shared limit is eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('checks a long Rust file of many functions in time that grows with its length', () => { ... });
/// ```
#[test]
fn time_growth_over_rust_functions_is_linear() {
    // The selected rules stay fixed across every sized input of this test.
    let settings: RustRuleSettings = rust_settings();
    time_growth::assert_time_grows_linearly(
        "a long Rust file of many functions, all syntax-only Rust rules",
        FIRST_FUNCTIONS,
        rust_file_of_functions,
        |text: &mut String| {
            // The timed check runs every selected rule over this text and asserts the tail finding.
            check_rust_text(text.as_str(), &settings, RUST_TAIL_CODE);
        },
    );
}
