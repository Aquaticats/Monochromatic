//! What:
//!  Count the work a check and a fix spend per finding over Rust doc comments.
//! Why:
//!  A file whose comments need breaks held hundreds of findings and took seconds,
//!  because the whole host was parsed and scanned again for each finding.
//!  A control that timed the run would read this machine's load,
//!  so these controls count parses,
//!  text scans and container extractions instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const many = rustDocHost(true); const none = rustDocHost(false);
//! for (const flags of [[], ['--fix'], ['--fix-content']]) {
//!   const before = workOf(none, flags); const after = workOf(many, flags);
//!   assert(after.findings > 20); assert(after.rustParseBytes <= before.rustParseBytes * 2);
//! }
//! ```

use crate::counted_work;
use crate::run_output::RunOutput;
/// Import the production invocation,
/// fixture writer and finding code list.
use crate::run_test_support::{
    CONFIG,
    codes,
    run,
    write,
};
use crate::test_fs::Fixture;
use std::path::Path;

/// The configuration selecting only the line-break rule over Rust doc comments.
const SEMANTIC_BREAKS: &str = r#"[
  { "files": ["**/*.rs/*.md"], "rules": {
    "markdown/semantic-line-breaks": { "severity": "error" }
  } }
]"#;

/// The configuration selecting only the break-at-no-boundary class over Rust doc comments.
const AT_NO_BOUNDARY: &str = r#"[
  { "files": ["**/*.rs/*.md"], "rules": {
    "markdown/semantic-line-breaks-at-no-boundary": { "severity": "warn" }
  } }
]"#;

/// The configuration for a Markdown host holding plain paragraphs needing breaks.
const MARKDOWN_HOST: &str = r#"[
  { "files": ["**/*.md"], "rules": {
    "markdown/semantic-line-breaks": { "severity": "error" }
  } }
]"#;

/// The configuration for a Markdown host holding Rust fences with rustdoc comments.
const MARKDOWN_FENCE_HOST: &str = r#"[
  { "files": ["**/*.md/*.rs/*.md"], "rules": {
    "markdown/semantic-line-breaks-at-no-boundary": { "severity": "warn" }
  } }
]"#;

/// The work counters a run spent.
struct Work {
    /// Findings reported;
    /// check mode prints them on standard output and fix mode on standard error.
    findings: usize,
    /// Whether fix mode changed the source.
    changed: bool,
    /// Whole-host and virtual Rust parses.
    rust_parses: usize,
    /// Bytes those Rust parses read.
    rust_parse_bytes: usize,
    /// Markdown parses,
    /// including those of a host or fence.
    markdown_parses: usize,
    /// Bytes those Markdown parses read.
    markdown_parse_bytes: usize,
    /// Doc-comment extractions.
    doc_extractions: usize,
    /// Fence extractions.
    fence_extractions: usize,
    /// Mapping lines the span and edit lookups stepped over.
    mapping_line_steps: usize,
    /// Bytes the processor rewrites copied.
    rewrite_bytes: usize,
    /// Bytes the newline lookups scanned.
    newline_scan_bytes: usize,
    /// Bytes the physical-line splitter read.
    text_scan_bytes: usize,
    /// Host position queries answered.
    span_queries: usize,
    /// Finding messages the at-no-boundary rule built.
    message_builds: usize,
}

/// Read the work counters of this thread.
fn work() -> Work {
    return Work {
        findings: 0,
        changed: false,
        rust_parses: counted_work::rust_parses(),
        rust_parse_bytes: counted_work::rust_parse_bytes(),
        markdown_parses: counted_work::markdown_parses(),
        markdown_parse_bytes: counted_work::markdown_parse_bytes(),
        doc_extractions: counted_work::doc_extractions(),
        fence_extractions: counted_work::fence_extractions(),
        mapping_line_steps: counted_work::mapping_line_steps(),
        rewrite_bytes: counted_work::rewrite_bytes(),
        newline_scan_bytes: counted_work::newline_scan_bytes(),
        text_scan_bytes: counted_work::text_scan_bytes(),
        span_queries: counted_work::span_queries(),
        message_builds: counted_work::message_builds(),
    };
}

/// Run one invocation on a source as a Rust file and return its work counters.
fn run_rust_work(
    root: &Path,
    configuration: &str,
    flags: &[&str],
    source: &str,
) -> Work {
    write(root, CONFIG, configuration);
    let mut arguments: Vec<&str> = vec!["--stdin", "--stdin-filename", "src/doc.rs"];
    arguments.extend(flags);
    counted_work::reset();
    let output: RunOutput = run(root, arguments.as_slice(), source);
    assert_ne!(output.exit_code, 2, "{}", output.stderr);
    let printed: &str = if flags.is_empty() {
        output.stdout.as_str()
    } else {
        output.stderr.as_str()
    };
    let mut measured: Work = work();
    measured.findings = codes(printed).len();
    measured.changed = !flags.is_empty() && output.stdout != source;
    return measured;
}

/// Run one invocation on a source as a Markdown file and return its work counters.
fn run_markdown_work(
    root: &Path,
    configuration: &str,
    flags: &[&str],
    source: &str,
) -> Work {
    write(root, CONFIG, configuration);
    let mut arguments: Vec<&str> = vec!["--stdin", "--stdin-filename", "doc/host.md"];
    arguments.extend(flags);
    counted_work::reset();
    let output: RunOutput = run(root, arguments.as_slice(), source);
    assert_ne!(output.exit_code, 2, "{}", output.stderr);
    let printed: &str = if flags.is_empty() {
        output.stdout.as_str()
    } else {
        output.stderr.as_str()
    };
    let mut measured: Work = work();
    measured.findings = codes(printed).len();
    measured.changed = !flags.is_empty() && output.stdout != source;
    return measured;
}

/// A Rust host whose doc comments either need breaks or already hold them,
///  with the same number of runs and functions on both sides.
fn rust_doc_host(needs_breaks: bool) -> String {
    let mut source: String = String::from("//! Module docs.\n");
    for index in 0..120 {
        if needs_breaks {
            // One line per run with two sentence ends reports two breaks.
            source.push_str(
                format!(
                    "/// Block {index} first sentence here. Second sentence follows. Third ends it.\n"
                )
                .as_str(),
            );
        } else {
            // The same words, each on its own line, report nothing.
            source.push_str(format!("/// Block {index} first sentence here.\n").as_str());
            source.push_str("/// Second sentence follows.\n");
            source.push_str("/// Third ends it.\n");
        }
        source.push_str(format!("fn item_{index}() {{}}\n").as_str());
    }
    return source;
}

/// A Rust host with one long doc comment run whose every line reports a break,
///  so a lookup that steps over the run's mapped lines per finding shows in the counts.
fn rust_doc_long_run(needs_breaks: bool) -> String {
    let mut source: String = String::from("//! Module docs.\n");
    for index in 0..300 {
        if needs_breaks {
            source.push_str(
                format!("/// Line {index} first sentence here. Second sentence follows.\n")
                    .as_str(),
            );
        } else {
            source.push_str(format!("/// Line {index} first sentence here.\n").as_str());
            source.push_str("/// Second sentence follows.\n");
        }
    }
    source.push_str("fn item() {}\n");
    return source;
}

/// A Rust host whose doc comment lines hold breaks at no boundary,
///  which the other Markdown rule over Rust comments reports with a message each.
fn rust_doc_no_boundary(needs_findings: bool) -> String {
    let mut source: String = String::from("//! Module docs.\n");
    for index in 0..60 {
        if needs_findings {
            source.push_str("/// First line of prose\n");
            source.push_str("/// second line of prose\n");
            source.push_str("/// third line of prose\n");
        } else {
            source.push_str("/// First line of prose second line of prose third line of prose\n");
        }
        source.push_str("///\n");
        source.push_str(format!("fn item_{index}() {{}}\n").as_str());
    }
    source.push_str("fn last() {}\n");
    return source;
}

/// A Markdown host holding plain paragraphs that need breaks or hold them.
fn markdown_paragraph_host(needs_breaks: bool) -> String {
    let mut source: String = String::from("# Host\n\n");
    for index in 0..120 {
        if needs_breaks {
            source.push_str(
                format!("Paragraph {index} first sentence here. Second sentence follows.\n\n")
                    .as_str(),
            );
        } else {
            source.push_str(format!("Paragraph {index} first sentence here.\n").as_str());
            source.push_str("Second sentence follows.\n\n");
        }
    }
    return source;
}

/// A Markdown host holding Rust fences whose rustdoc comments have breaks at no boundary.
fn markdown_fenced_host(needs_findings: bool) -> String {
    let mut source: String = String::from("# Host\n\n");
    for index in 0..80 {
        source.push_str("```rust\n");
        if needs_findings {
            source.push_str(format!("/// Fence {index} first line of prose\n").as_str());
            source.push_str("/// second line of prose\n");
        } else {
            source.push_str(
                format!("/// Fence {index} first line of prose second line of prose\n").as_str(),
            );
        }
        source.push_str("fn item() {}\n");
        source.push_str("```\n\n");
    }
    return source;
}

/// One file with many findings spends no more whole-host work than the same file with none.
///  The positive controls assert both sides reported what the comparison needs:
///  many findings on one side and none on the other.
#[test]
fn rust_doc_line_breaks_cost_the_same_with_many_findings_as_with_none() {
    let fixture: Fixture = Fixture::new();
    let many: String = rust_doc_host(true);
    let none: String = rust_doc_host(false);
    for flags in [Vec::<&str>::new(), vec!["--fix"], vec!["--fix-content"]] {
        let before: Work = run_rust_work(
            &fixture.path,
            SEMANTIC_BREAKS,
            flags.as_slice(),
            none.as_str(),
        );
        let after: Work = run_rust_work(
            &fixture.path,
            SEMANTIC_BREAKS,
            flags.as_slice(),
            many.as_str(),
        );
        if flags.is_empty() {
            assert!(
                after.findings >= 100,
                "{flags:?}: many-findings host reported only {} findings",
                after.findings
            );
            assert_eq!(
                before.findings, 0,
                "{flags:?}: already broken host reported findings"
            );
        } else {
            assert!(after.changed, "{flags:?}: many-findings host was not fixed");
            assert!(!before.changed, "{flags:?}: already broken host changed");
        }
        // One parse of the host and one per pass is expected on either side; a parse per finding is not.
        assert!(
            after.rust_parses <= before.rust_parses + 2,
            "{flags:?}: {:?} Rust parses for {} findings against {:?} for none",
            after.rust_parses,
            after.findings,
            before.rust_parses
        );
        assert!(
            after.rust_parse_bytes <= before.rust_parse_bytes * 2,
            "{flags:?}: {:?} Rust parse bytes for {} findings against {:?} for none",
            after.rust_parse_bytes,
            after.findings,
            before.rust_parse_bytes
        );
        assert!(
            after.doc_extractions <= before.doc_extractions + 2,
            "{flags:?}: {:?} doc extractions for {} findings against {:?} for none",
            after.doc_extractions,
            after.findings,
            before.doc_extractions
        );
        assert!(
            after.text_scan_bytes <= before.text_scan_bytes * 2,
            "{flags:?}: {:?} text scan bytes for {} findings against {:?} for none",
            after.text_scan_bytes,
            after.findings,
            before.text_scan_bytes
        );
        assert!(
            after.rewrite_bytes <= before.rewrite_bytes + many.len() * 2,
            "{flags:?}: {:?} rewrite bytes for {} findings against {:?} for none",
            after.rewrite_bytes,
            after.findings,
            before.rewrite_bytes
        );
    }
}

/// Every finding's edit lookup does not walk every line of its doc run,
///  and the newline lookup does not scan the rest of the host.
#[test]
fn rust_doc_fix_lookups_do_not_walk_the_host_per_finding() {
    let fixture: Fixture = Fixture::new();
    let many: String = rust_doc_long_run(true);
    let none: String = rust_doc_long_run(false);
    let before: Work = run_rust_work(&fixture.path, SEMANTIC_BREAKS, &["--fix"], none.as_str());
    let after: Work = run_rust_work(&fixture.path, SEMANTIC_BREAKS, &["--fix"], many.as_str());
    assert!(after.changed, "the many-findings host was not fixed");
    assert!(!before.changed);
    let lines: usize = many.lines().count();
    assert!(
        after.mapping_line_steps <= lines * 80 + after.findings * 80,
        "{:?} mapping lines stepped for {} findings over {} lines, against {:?} for none",
        after.mapping_line_steps,
        after.findings,
        lines,
        before.mapping_line_steps
    );
    assert!(
        after.newline_scan_bytes <= many.len() * 4,
        "{:?} newline scan bytes for {} findings over {} bytes",
        after.newline_scan_bytes,
        after.findings,
        many.len()
    );
}

/// Another Markdown rule over Rust comments carries the same projection work,
///  and builds one message per finding and no more.
#[test]
fn another_markdown_rule_over_rust_comments_spends_no_whole_host_work_per_finding() {
    let fixture: Fixture = Fixture::new();
    let many: String = rust_doc_no_boundary(true);
    let none: String = rust_doc_no_boundary(false);
    let before: Work = run_rust_work(&fixture.path, AT_NO_BOUNDARY, &[], none.as_str());
    let after: Work = run_rust_work(&fixture.path, AT_NO_BOUNDARY, &[], many.as_str());
    assert!(after.findings >= 50, "only {} findings", after.findings);
    assert_eq!(before.findings, 0);
    assert_eq!(
        after.message_builds, after.findings,
        "the rule built more messages than findings"
    );
    assert!(
        after.rust_parses <= before.rust_parses + 2,
        "{:?} Rust parses for {} findings against {:?} for none",
        after.rust_parses,
        after.findings,
        before.rust_parses
    );
    assert!(
        after.rust_parse_bytes <= before.rust_parse_bytes * 2,
        "{:?} Rust parse bytes for {} findings against {:?} for none",
        after.rust_parse_bytes,
        after.findings,
        before.rust_parse_bytes
    );
    assert!(
        after.doc_extractions <= before.doc_extractions + 2,
        "{:?} doc extractions for {} findings against {:?} for none",
        after.doc_extractions,
        after.findings,
        before.doc_extractions
    );
    assert!(
        after.span_queries <= before.span_queries + after.findings * 8,
        "{:?} span queries for {} findings against {:?} for none",
        after.span_queries,
        after.findings,
        before.span_queries
    );
}

/// A Markdown file with many findings spends no whole-file rewrite or reparse per finding.
#[test]
fn markdown_file_does_not_rewrite_or_reparse_the_host_per_finding() {
    let fixture: Fixture = Fixture::new();
    let many: String = markdown_paragraph_host(true);
    let none: String = markdown_paragraph_host(false);
    for flags in [Vec::<&str>::new(), vec!["--fix"], vec!["--fix-content"]] {
        let before: Work = run_markdown_work(
            &fixture.path,
            MARKDOWN_HOST,
            flags.as_slice(),
            none.as_str(),
        );
        let after: Work = run_markdown_work(
            &fixture.path,
            MARKDOWN_HOST,
            flags.as_slice(),
            many.as_str(),
        );
        if flags.is_empty() {
            assert!(
                after.findings >= 100,
                "{flags:?}: only {} findings",
                after.findings
            );
            assert_eq!(before.findings, 0, "{flags:?}");
        } else {
            assert!(after.changed, "{flags:?}: many-findings host was not fixed");
            assert!(!before.changed, "{flags:?}: already broken host changed");
        }
        assert!(
            after.markdown_parses <= before.markdown_parses + 2,
            "{flags:?}: {:?} Markdown parses for {} findings against {:?} for none",
            after.markdown_parses,
            after.findings,
            before.markdown_parses
        );
        assert!(
            after.markdown_parse_bytes <= before.markdown_parse_bytes * 2,
            "{flags:?}: {:?} Markdown parse bytes for {} findings against {:?} for none",
            after.markdown_parse_bytes,
            after.findings,
            before.markdown_parse_bytes
        );
        assert!(
            after.rewrite_bytes <= before.rewrite_bytes + many.len() * 2,
            "{flags:?}: {:?} rewrite bytes for {} findings against {:?} for none",
            after.rewrite_bytes,
            after.findings,
            before.rewrite_bytes
        );
    }
}

/// A Markdown host whose Rust fences hold rustdoc findings spends no whole-host parse per finding.
#[test]
fn markdown_host_with_rust_fences_does_not_reparse_the_host_per_finding() {
    let fixture: Fixture = Fixture::new();
    let many: String = markdown_fenced_host(true);
    let none: String = markdown_fenced_host(false);
    for flags in [Vec::<&str>::new(), vec!["--fix"], vec!["--fix-content"]] {
        let before: Work = run_markdown_work(
            &fixture.path,
            MARKDOWN_FENCE_HOST,
            flags.as_slice(),
            none.as_str(),
        );
        let after: Work = run_markdown_work(
            &fixture.path,
            MARKDOWN_FENCE_HOST,
            flags.as_slice(),
            many.as_str(),
        );
        if flags.is_empty() {
            assert!(
                after.findings >= 50,
                "{flags:?}: only {} findings",
                after.findings
            );
            assert_eq!(before.findings, 0, "{flags:?}");
        }
        assert!(
            after.markdown_parses <= before.markdown_parses + 2,
            "{flags:?}: {:?} Markdown parses for {} findings against {:?} for none",
            after.markdown_parses,
            after.findings,
            before.markdown_parses
        );
        assert!(
            after.fence_extractions <= before.fence_extractions + 2,
            "{flags:?}: {:?} fence extractions for {} findings against {:?} for none",
            after.fence_extractions,
            after.findings,
            before.fence_extractions
        );
        assert!(
            after.markdown_parse_bytes <= before.markdown_parse_bytes * 2,
            "{flags:?}: {:?} Markdown parse bytes for {} findings against {:?} for none",
            after.markdown_parse_bytes,
            after.findings,
            before.markdown_parse_bytes
        );
        assert!(
            after.doc_extractions <= before.doc_extractions + 2,
            "{flags:?}: {:?} doc extractions for {} findings against {:?} for none",
            after.doc_extractions,
            after.findings,
            before.doc_extractions
        );
    }
}
