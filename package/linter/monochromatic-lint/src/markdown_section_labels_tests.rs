//! What:
//!  Parse real Markdown and MDX,
//!  check the findings,
//!  and apply the advertised edits twice.
//! Why:
//!  A rewrite can change which parent owns the rest of a document even when it still parses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Compare the entire output and check the repaired outline on another pass.
//! ```

/// What:
///  Reuse the Markdown controls' production parser,
///  checker and grouped edit applier.
/// Why:
///  Byte offsets,
///  Unicode and containers must work through the same path as the CLI.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { document, fixed, noEmphasisAsHeading } from './markdown-basic-tests';
/// ```
use super::{
    Severity,
    document,
    fixed,
    no_emphasis_as_heading,
};

/// Check exact bytes in both formats,
/// including a repeat pass that should find nothing.
fn repaired(
    source: &str,
    expected: &str,
    count: usize,
) {
    // Borrow the parser result for each check so the edits still refer to the original source.
    for mdx in [false, true] {
        let findings = no_emphasis_as_heading(&document(source, mdx), Severity::Warn);
        assert_eq!(findings.len(), count, "{source}");
        for report in &findings {
            assert_eq!(report.severity, Severity::Warn);
        }
        let result = fixed(source, &findings);
        assert_eq!(result, expected, "{source}");
        let again = no_emphasis_as_heading(&document(&result, mdx), Severity::Warn);
        assert!(again.is_empty(), "{again:?}");
    }
}

/// A single bullet list becomes sibling headings at the same depth,
/// including unbolded titles.
#[test]
fn converts_complete_plain_and_bold_topic_lists() {
    for items in [
        "- **Linux:** Install Bash.\n- **Windows**: Run Setup.",
        "- **Linux**\n  Install Bash.\n- __Windows__\n  Run Setup.",
        "- Linux\n\n  Install Bash.\n\n- Windows\n\n  Run Setup.",
        "- **Linux**\n\n  Install Bash.\n- **Windows**\n\n  Run Setup.",
    ] {
        let source = format!("# Tools\n\n{items}\n");
        repaired(
            &source,
            "# Tools\n\n## Linux\n\nInstall Bash.\n\n## Windows\n\nRun Setup.\n",
            2,
        );
    }
}

/// CRLF,
/// non-ASCII text,
/// no final newline,
/// and real nested levels survive the whole edit.
#[test]
fn fixes_simple_labels_with_the_original_line_endings() {
    repaired(
        "###### Full\n\n**Skip**\n\n#### Reset\n\n**Fix**: Proceed.\n",
        "###### Full\n\n**Skip**\n\n#### Reset\n\n##### Fix\n\nProceed.\n",
        1,
    );
    repaired(
        "##### Parent\r\n\r\n__Été__： Une phrase.\r\n",
        "##### Parent\r\n\r\n###### Été\r\n\r\nUne phrase.\r\n",
        1,
    );
    repaired(
        "# Parent\n\n**Setup** - Install it.",
        "# Parent\n\n## Setup\n\nInstall it.",
        1,
    );
    repaired(
        "# Parent\n\n**Before**\nCheck it.\n",
        "# Parent\n\n## Before\n\nCheck it.\n",
        1,
    );
}

/// Keep genuine inline emphasis,
/// ordinary steps,
/// and literal Markdown out of the reports.
#[test]
fn skips_inline_bold_code_and_unrelated_list_items() {
    for source in [
        "- **Run** the tool.\n- Close **it**.\n",
        "**Some** **words** in a sentence.\n",
        "A **label**: in prose.\n\n**pre**-release builds.\n",
        "## **Real heading**\n\n`**Title**`\n\n\\*\\*literal\\*\\*\n",
        "```md\n**Example:** text\n```\n",
        "1. Install.\n\n   Run it.\n2. Start!\n\n   Try it.\n",
        "- [ ] Setup\n\n  Try.\n- [x] Remove\n\n  Done.\n",
        "- One\n\n  Alone.\n- Two\n- Three\n",
        "- One\n  continued\n\n  Text.\n- Two\n\n  Text.\n",
        "- One\n\n  Text.\n\n## Next\n\n- Two\n\n  Text.\n",
        "###### Deep\n\n**Notice**\n\n- First\n\n  Text.\n- Second\n\n  Text.\n",
    ] {
        repaired(source, source, 0);
    }
    repaired("Use **one** word.", "Use **one** word.", 0);
    assert!(
        no_emphasis_as_heading(&document("<Box>**Code**</Box>\n", true), Severity::Error)
            .is_empty()
    );
}

/// An ambiguous boundary,
/// ordered procedure,
/// or occupied heading name rules out an edit.
#[test]
fn reports_without_changing_meaning_or_part_of_a_list() {
    for (source, count) in [
        ("**No parent**\n", 1),
        ("# Parent\n\n**Do not unplug.**\n", 1),
        ("# Parent\n\n**What is wrong.**\nText.\n", 1),
        ("# Parent\n\n**Label**: - new list\n", 1),
        ("# Parent\n\n**Status:** Pending\n", 1),
        ("# Parent\n\n> **Quoted**\n", 1),
        ("# Parent\n\n**Label**: Body.\n\nClosing text.\n", 1),
        ("# Parent\n\n**Label**: Body.\n\n### Child\n", 1),
        ("# Parent\n\n**Topic**: Body.\n\n## Topic\n", 1),
        ("# Parent\n\n**Topic**: One.\n\n**Topic**: Two.\n", 2),
        ("# Parent\n\n- **Linux:** Text.\n- Normal.\n", 1),
        ("# Parent\n\n- [ ] **Task**: Text.\n", 1),
        ("# Parent\n\n1. One\n\n   Text.\n2. Two\n\n   More.\n", 2),
        (
            "# Parent\n\n- One\n\n  Text.\n- Bridge.\n- Two\n\n  Text.\n",
            2,
        ),
        (
            "# Parent\n\n- **One**: Text.\n- **Two**: More.\n  - Nested.\n",
            2,
        ),
        (
            "# Parent\n\n- A\n  - X\n\n    Text.\n  - Y\n\n    More.\n",
            2,
        ),
    ] {
        let findings = no_emphasis_as_heading(&document(source, false), Severity::Error);
        assert_eq!(findings.len(), count, "{source}");
        assert_eq!(fixed(source, &findings), source, "{source}");
    }
}
