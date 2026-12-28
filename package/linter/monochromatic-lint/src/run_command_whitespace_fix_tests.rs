//! What:
//!  Reproductions of the fixer rewriting content,
//!  and the property check that a whitespace-only fix leaves every whitespace-separated token in order.
//! Why:
//!  `--fix` runs in the commit path and in agents' hands;
//!  a fix that moves a token into or out of code,
//!  a table or a quotation changes what a reader sees,
//!  so each defect has a whole-invocation fixture and the property is checked over fixtures and a real tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('fix changes only whitespace', () => { /* one fixture per defect, then the token property */ });
//! ```

/// Import the shared invocation fixtures.
use crate::markdown_source::{
    MarkdownSource,
    block_containers,
    paragraph_placements,
    verbatim_blocks,
};
use crate::run_output::RunOutput;
use crate::run_test_support::{
    codes,
    read,
    run,
    write,
};
use crate::test_fs::Fixture;
use satteri_ast::mdast::MdastNodeType;
use serde::Deserialize;
use std::path::Path;

/// The configuration file name every fixture tree uses.
const CONFIG_FILE: &str = "monochromatic-lint.config.jsonc";

/// Every fixable Markdown rule,
///  for Markdown files and for the Markdown inside rustdoc comments:
///  plain `--fix` must still change no token with all of them enabled,
///  because only the rule that breaks lines may fix without a content flag.
const EVERY_FIXABLE_RULE: &str = r#"[
  { "files": ["**/*.md", "**/*.mdx", "**/*.rs/*.md", "**/*.md/*.rs/*.md"], "rules": {
    "markdown/semantic-line-breaks": { "severity": "error" },
    "markdown/no-emphasis-as-heading": { "severity": "error" },
    "markdown/commands-show-output": { "severity": "error" },
    "markdown/no-trailing-punctuation": { "severity": "error" },
    "markdown/no-bare-urls": { "severity": "error" },
    "markdown/fenced-code-language": { "severity": "error" },
    "markdown/link-image-reference-definitions": { "severity": "error" },
    "markdown/link-image-style": { "severity": "error" },
    "markdown/no-pipe-tables": { "severity": "error" }
  } }
]"#;

/// The whitespace rule plus the two rules whose fixes the reported defects came from.
const REPORTED_RULES: &str = r#"[
  { "files": ["**/*.md", "**/*.mdx", "**/*.rs/*.md", "**/*.md/*.rs/*.md"], "rules": {
    "markdown/semantic-line-breaks": { "severity": "error" },
    "markdown/no-bare-urls": { "severity": "error" },
    "markdown/no-pipe-tables": { "severity": "error" }
  } }
]"#;

/// One fixture of the property check,
///  read from `fixtures/whitespace-fix-cases.json`.
#[derive(Deserialize)]
struct Case {
    /// What the source exercises.
    name: String,
    /// The logical file name,
    ///  which picks the language and the configuration blocks.
    filename: String,
    /// The exact bytes the fixer receives.
    source: String,
}

/// The comment marker that opens a line of Rust comment text,
///  which a broken doc comment line gains on its continuation line.
///  Only that one leading marker is set aside:
///  a marker later in the line is quoted source and stays a token.
fn without_leading_comment_marker(line: &str) -> &str {
    let trimmed: &str = line.trim_start();
    for marker in ["///", "//!", "//"] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return rest;
        }
    }
    return trimmed;
}

/// Drop the quote markers that open a line,
///  which a broken line inside a quotation gains at the depth it continues.
///  A marker is container structure,
/// like a list marker or a Rust comment marker,
///  and not a token a reader sees;
///  the tests that require a particular depth compare exact bytes and parsed containers instead.
fn without_leading_quote_markers(line: &str) -> &str {
    let mut rest: &str = line.trim_start();
    while let Some(after_marker) = rest.strip_prefix('>') {
        rest = after_marker.trim_start();
    }
    return rest;
}

/// The tokens a language compares:
///  Rust source without the doc comment marker each line starts with,
///  and every language without the quote markers that place a line in a quotation.
fn comparable_tokens<'text>(
    filename: &str,
    text: &'text str,
) -> Vec<&'text str> {
    let rust: bool = filename.ends_with(".rs");
    let mut found: Vec<&'text str> = Vec::<&'text str>::new();
    for line in text.lines() {
        let without_comment: &'text str = if rust {
            without_leading_comment_marker(line)
        } else {
            line
        };
        found.extend(without_leading_quote_markers(without_comment).split_whitespace());
    }
    return found;
}

/// Fix one source on standard input under a configuration and return the fixed source.
fn fix_with(
    root: &Path,
    filename: &str,
    source: &str,
    configuration: &str,
) -> String {
    write(root, CONFIG_FILE, configuration);
    let output: RunOutput = run(
        root,
        &["--stdin", "--stdin-filename", filename, "--fix"],
        source,
    );
    assert_ne!(output.exit_code, 2, "{}", output.stderr);
    return output.stdout;
}

/// Run `--fix` over one file of a disposable tree and return its new text and the codes still reported.
fn fix_file(
    filename: &str,
    source: &str,
    configuration: &str,
) -> (String, Vec<String>) {
    return fix_file_with(filename, source, configuration, &["--fix"]);
}

/// Run one fix flag over one file of a disposable tree:
///  `--fix` applies the whitespace fixes and `--fix-content` the content fixes too.
fn fix_file_with(
    filename: &str,
    source: &str,
    configuration: &str,
    flags: &[&str],
) -> (String, Vec<String>) {
    let fixture: Fixture = Fixture::new();
    write(&fixture.path, CONFIG_FILE, configuration);
    write(&fixture.path, filename, source);
    let output: RunOutput = run(&fixture.path, flags, "");
    assert_ne!(output.exit_code, 2, "{}", output.stderr);
    return (read(&fixture.path, filename), codes(output.stdout.as_str()));
}

/// Parse text the way the rule does,
///  for questions about which block holds which text.
fn parse(source: &str) -> MarkdownSource {
    return MarkdownSource::new(String::from("quote.md"), String::from(source), false)
        .expect("fixture parses");
}

/// A URL that sits in a code span is the parser's code,
///  not a bare URL:
///  wrapping it would put the span's own backticks inside a link.
#[test]
fn a_url_inside_a_code_span_is_left_as_it_is() {
    let source: &str = "The endpoint is `https://example.com/a/b?c=d` and it takes no arguments.\n\nA second span names `https://example.com/` alone.\n";
    for flag in ["--fix", "--fix-content"] {
        let (fixed, remaining): (String, Vec<String>) =
            fix_file_with("a.md", source, REPORTED_RULES, &[flag]);
        assert_eq!(fixed, source, "{flag}");
        assert_eq!(remaining, Vec::<String>::new(), "{flag}");
    }
}

/// A bare URL that the parser read together with a code span's closing backtick is not wrapped:
///  wrapping `https://x.example/` plus the backtick would move the backtick into the link.
///  Both flags are run,
///  because only `--fix-content` applies a content fix.
#[test]
fn a_url_that_swallowed_a_backtick_is_not_wrapped() {
    let source: &str = "- `curl 'a/\n- b'`, see `<script>` tags.\n  All except `https://x.example/` (DNS\n  failure).\n";
    for flag in ["--fix", "--fix-content"] {
        let (fixed, remaining): (String, Vec<String>) =
            fix_file_with("a.md", source, REPORTED_RULES, &[flag]);
        assert_eq!(fixed, source, "{flag}");
        assert!(!fixed.contains("`<https"), "{flag}: {fixed}");
        assert_eq!(remaining, ["markdown/no-bare-urls"], "{flag}");
    }
}

/// A bare address right behind a backslash is reported and not wrapped:
///  the backslash would escape the opening bracket,
///  so the address would stay bare and every pass would wrap it once more.
///  Behind an escaped backslash the bracket keeps its meaning and the address is wrapped once.
#[test]
fn an_address_behind_a_backslash_is_not_wrapped() {
    for name in ["a.md", "a.mdx"] {
        for address in ["someone@example.com", "https://example.com/a"] {
            let escaping: String = format!("Write to\\{address} today.\n");
            for flag in ["--fix", "--fix-content"] {
                let (fixed, remaining): (String, Vec<String>) =
                    fix_file_with(name, escaping.as_str(), REPORTED_RULES, &[flag]);
                assert_eq!(fixed, escaping, "{name} {flag}");
                assert_eq!(
                    remaining,
                    ["markdown/no-bare-urls"],
                    "{name} {flag} {address}"
                );
            }
        }
    }
    let escaped: &str = "Write to \\\\someone@example.com today.\n";
    let (fixed, remaining): (String, Vec<String>) =
        fix_file_with("a.md", escaped, REPORTED_RULES, &["--fix-content"]);
    assert_eq!(fixed, "Write to \\\\<someone@example.com> today.\n");
    assert_eq!(remaining, Vec::<String>::new());
}

/// A pipe table is reported and left as it is:
///  the HTML table broke backticks in cells and the repository forbids tables of either kind.
///  Both flags are run,
///  because a table rewrite would be a content fix.
#[test]
fn a_pipe_table_is_left_as_it_is() {
    let source: &str = "| Name | Code |\n| - | - |\n| one | `a\\|b` |\n";
    for flag in ["--fix", "--fix-content"] {
        let (fixed, remaining): (String, Vec<String>) =
            fix_file_with("a.md", source, REPORTED_RULES, &[flag]);
        assert_eq!(fixed, source, "{flag}");
        assert_eq!(remaining, ["markdown/no-pipe-tables"], "{flag}");
    }
}

/// Doc comments inside a fenced Rust listing in Markdown are quoted source:
///  the rule reports nothing there,
///  and no run writes a comment marker into the quotation.
#[test]
fn doc_comments_in_a_fenced_listing_in_markdown_are_left_as_written() {
    let source: &str =
        "Quoted source:\n\n```rust\n/// Adds one. Then returns it.\npub fn f() {}\n```\n";
    let (fixed, remaining): (String, Vec<String>) = fix_file("a.md", source, EVERY_FIXABLE_RULE);
    assert_eq!(fixed, source);
    assert_eq!(remaining, Vec::<String>::new());
    // A file the fixer has run over is clean for this rule, and a second run changes nothing.
    let (again, second): (String, Vec<String>) =
        fix_file("a.md", fixed.as_str(), EVERY_FIXABLE_RULE);
    assert_eq!(again, fixed);
    assert_eq!(second, Vec::<String>::new());
}

/// A whole file the fixer has run over keeps that state:
///  no finding of the rule is left,
///  and the second run writes the same bytes.
#[test]
fn a_file_the_fixer_has_run_over_reports_no_break_finding_and_does_not_move_again() {
    let source: &str = "First sentence. Second sentence.\n\n> Quoted first. Quoted second.\n\n```rust\n/// Adds one. Then returns it.\npub fn f() {}\n```\n";
    let (fixed, remaining): (String, Vec<String>) = fix_file("a.md", source, EVERY_FIXABLE_RULE);
    assert_ne!(fixed, source, "the prose above holds a break to write");
    assert_eq!(remaining, Vec::<String>::new());
    assert!(
        !fixed.contains("/// Adds one.\n"),
        "no marker is written into the quotation: {fixed}"
    );
    let (again, second): (String, Vec<String>) =
        fix_file("a.md", fixed.as_str(), EVERY_FIXABLE_RULE);
    assert_eq!(again, fixed);
    assert_eq!(second, Vec::<String>::new());
}

/// A full stop inside a name,
///  and one a closing quote follows,
///  are no place for a break:
///  the older fixer turned `MagicBread.ca as the name` into `MagicBread.` and `ca as the name`,
///  and `share. "` into `share.` and `"`,
///  which reads as a space nobody wrote.
#[test]
fn a_name_and_a_closing_quote_keep_their_full_stop() {
    // Each case is the authored line and the line the fixer must leave, one break at the comma:
    //  no full stop moves to a line end that its own name or its own closing quote would follow.
    for (source, expected) in [
        (
            "We chose MagicBread. ca as the name, and the shop is small.\n",
            "We chose MagicBread. ca as the name,\nand the shop is small.\n",
        ),
        (
            "We chose MagicBread.ca as the name, and the shop is small.\n",
            "We chose MagicBread.ca as the name,\nand the shop is small.\n",
        ),
        (
            "The . ca top level domain name indicates a service, per the registry.\n",
            "The . ca top level domain name indicates a service,\nper the registry.\n",
        ),
        (
            "Visit the registry at aquati. cat, then come back.\n",
            "Visit the registry at aquati. cat,\nthen come back.\n",
        ),
        (
            "It means we can share. \" Do it now, and later.\n",
            "It means we can share. \" Do it now,\nand later.\n",
        ),
    ] {
        let (fixed, remaining): (String, Vec<String>) =
            fix_file("a.md", source, EVERY_FIXABLE_RULE);
        assert_eq!(fixed, expected, "{source}");
        assert_eq!(remaining, Vec::<String>::new(), "{source}: {fixed}");
        // A file the fixer has run over reports nothing and does not move again.
        let (again, second): (String, Vec<String>) =
            fix_file("a.md", fixed.as_str(), EVERY_FIXABLE_RULE);
        assert_eq!(again, fixed, "{source}");
        assert_eq!(second, Vec::<String>::new(), "{source}");
    }
}

/// A doc example inside a Rust file's doc comment is a listing too,
///  while the file's own doc comments are still broken at their markers.
#[test]
fn a_doc_example_in_a_rust_file_is_left_as_written_beside_its_broken_doc_comment() {
    let source: &str = "/// Adds one. Then returns it.\n///\n/// ```rust\n/// /// Inner doc. More words.\n/// fn g() {}\n/// ```\nfn f() {}\n";
    let (fixed, remaining): (String, Vec<String>) = fix_file("a.rs", source, EVERY_FIXABLE_RULE);
    assert_eq!(
        fixed,
        "/// Adds one.\n/// Then returns it.\n///\n/// ```rust\n/// /// Inner doc. More words.\n/// fn g() {}\n/// ```\nfn f() {}\n"
    );
    assert_eq!(remaining, Vec::<String>::new());
}

/// A line break inside a blockquote re-emits the marker at the depth the paragraph sits at,
///  so the raw text keeps the quotation and a later edit cannot move the broken line out of it.
#[test]
fn a_blockquote_break_keeps_the_marker_at_the_same_depth() {
    let source: &str = "> I think we can make it much better. Because we control the code.\n> Second line, here.\n";
    let (fixed, remaining): (String, Vec<String>) = fix_file("a.md", source, EVERY_FIXABLE_RULE);
    assert_eq!(
        fixed,
        "> I think we can make it much better.\n> Because we control the code.\n> Second line,\n> here.\n"
    );
    assert_eq!(remaining, Vec::<String>::new());
    assert_eq!(
        comparable_tokens("a.md", fixed.as_str()),
        comparable_tokens("a.md", source)
    );
    // Every written line carries its marker, so the quotation holds in the raw text too.
    /// Whether every line of one quotation starts with its marker and a space.
    fn every_line_quoted(text: &str) -> bool {
        return text.lines().all(|line| return line.starts_with("> "));
    }
    assert!(every_line_quoted(fixed.as_str()), "{fixed}");
    let context: MarkdownSource = parse(fixed.as_str());
    let mut root_children: Vec<MdastNodeType> = Vec::<MdastNodeType>::new();
    for id in context.all_nodes() {
        if context.kind(*id) != MdastNodeType::Root {
            continue;
        }
        for child in context.children(*id) {
            root_children.push(context.kind(*child));
        }
    }
    assert_eq!(root_children, [MdastNodeType::Blockquote]);
}

/// Container and admonition markers keep their lines in Markdown and Rust comments.
#[test]
fn container_and_admonition_markers_keep_their_lines() {
    let markdown: [&str; 2] = [
        "::: warning\nBe careful. So this stays here.\n",
        "!!! note \"A. b\"\nBody here. More sentences.\n",
    ];
    for source in markdown {
        let (fixed, remaining): (String, Vec<String>) =
            fix_file("a.md", source, EVERY_FIXABLE_RULE);
        assert_eq!(fixed, source, "{source:?}");
        assert!(remaining.is_empty(), "{source:?}: {remaining:?}");
    }
    let rust: [&str; 4] = [
        "//! ::: warning\n//! Be careful. So this stays here.\n",
        "//! !!! note \"A. b\"\n//! Body here. More sentences.\n",
        "/** ::: warning\nBe careful. So this stays here.\n*/\n",
        "/** !!! note \"A. b\"\nBody here. More sentences.\n*/\n",
    ];
    for source in rust {
        let (fixed, remaining): (String, Vec<String>) =
            fix_file("a.rs", source, EVERY_FIXABLE_RULE);
        assert_eq!(fixed, source, "{source:?}");
        assert!(remaining.is_empty(), "{source:?}: {remaining:?}");
    }
}

/// A short rest after a break is left on its own line and no authored line is joined.
#[test]
fn a_short_rest_is_not_joined_after_a_break() {
    let source: &str = "Status: done. Yes\nOwner: bob\n";
    let expected: &str = "Status:\ndone.\nYes\nOwner:\nbob\n";
    let (fixed, remaining): (String, Vec<String>) = fix_file("a.md", source, EVERY_FIXABLE_RULE);
    assert_eq!(fixed, expected);
    assert!(remaining.is_empty(), "{remaining:?}");
    for shape in [
        "We solve it. So\n$$\nx = 1\n$$\n",
        "We solve it. only\n{% endif %}\n",
        "//! We solve it. So\n//! $$\n//! x = 1\n//! $$\n",
        "//! We solve it. only\n//! {% endif %}\n",
    ] {
        let name: &str = if shape.starts_with("//!") {
            "a.rs"
        } else {
            "a.md"
        };
        let (shape_fixed, shape_remaining): (String, Vec<String>) =
            fix_file(name, shape, EVERY_FIXABLE_RULE);
        assert_eq!(shape_fixed, shape, "{shape:?}");
        assert!(shape_remaining.is_empty(), "{shape:?}: {shape_remaining:?}");
    }
}

/// A join never inserts a blank between lines of Chinese or Japanese text.
#[test]
fn a_join_does_not_insert_a_blank_between_chinese_or_japanese_lines() {
    let cases: [(&str, &str, &str); 4] = [
        ("a.md", "First. 中文\n日文\n", "First.\n中文\n日文\n"),
        (
            "a.md",
            "First. 日本語\n次の行\n",
            "First.\n日本語\n次の行\n",
        ),
        (
            "a.rs",
            "//! First. 中文\n//! 日文\n",
            "//! First.\n//! 中文\n//! 日文\n",
        ),
        (
            "a.rs",
            "//! First. 日本語\n//! 次の行\n",
            "//! First.\n//! 日本語\n//! 次の行\n",
        ),
    ];
    for (name, source, expected) in cases {
        let (fixed, remaining): (String, Vec<String>) = fix_file(name, source, EVERY_FIXABLE_RULE);
        assert_eq!(fixed, expected, "{source:?}");
        assert!(remaining.is_empty(), "{source:?}: {remaining:?}");
    }
}

/// Continued lines keep their leading blanks and tabs,
///  both when no break is missing and beside a break the fix inserts.
#[test]
fn continued_lines_keep_their_leading_blanks_and_tabs() {
    let cases: [(&str, &str, &str); 6] = [
        (
            "a.md",
            "First line\n  second line\n\tthird line.\n",
            "First line\n  second line\n\tthird line.\n",
        ),
        (
            "a.md",
            "First. Second\n  continued line.\n",
            "First.\nSecond\n  continued line.\n",
        ),
        (
            "a.rs",
            "/** First line\n  second line\n    third line.\n*/\n",
            "/** First line\n  second line\n    third line.\n*/\n",
        ),
        (
            "a.rs",
            "/** First. Second\n  continued line.\n*/\n",
            "/** First.\nSecond\n  continued line.\n*/\n",
        ),
        (
            "a.rs",
            "//! First line\n//!   second line\n//!     third line.\n",
            "//! First line\n//!   second line\n//!     third line.\n",
        ),
        (
            "a.rs",
            "//! First. Second\n//!   continued line.\n",
            "//! First.\n//!   Second\n//!   continued line.\n",
        ),
    ];
    for (name, source, expected) in cases {
        let (fixed, remaining): (String, Vec<String>) = fix_file(name, source, EVERY_FIXABLE_RULE);
        assert_eq!(fixed, expected, "{source:?}");
        assert!(remaining.is_empty(), "{source:?}: {remaining:?}");
    }
}

/// Unknown and other-program syntax keeps every paragraph line as written.
#[test]
fn syntax_of_other_programs_keeps_its_paragraph_lines_as_written() {
    let markdown: [&str; 6] = [
        "::: warning\nwarning Be careful\n",
        "!!! note \"A. b\"\nBody here.\n",
        "$$\nx = 1. y = 2\n$$\n",
        "{% if repo %}\nValue. Next\n{% endif %}\n",
        "%%%\ntitle: A. b\nowner: bob\n%%%\n",
        " +++\ntitle = \"A. b\"\n+++\n",
    ];
    for source in markdown {
        let (fixed, remaining): (String, Vec<String>) =
            fix_file("a.md", source, EVERY_FIXABLE_RULE);
        assert_eq!(fixed, source, "{source:?}");
        assert!(remaining.is_empty(), "{source:?}: {remaining:?}");
    }
    let rust: [&str; 8] = [
        "//! ::: warning\n//! warning Be careful\n",
        "//! !!! note \"A. b\"\n//! Body here.\n",
        "//! $$\n//! x = 1. y = 2\n//! $$\n",
        "//! {% if repo %}\n//! Value. Next\n//! {% endif %}\n",
        "//! %%%\n//! title: A. b\n//! owner: bob\n//! %%%\n",
        "/** $$\nx = 1. y = 2\n$$\n*/\n",
        "/** {% if repo %}\nValue. Next\n{% endif %}\n*/\n",
        "/** %%%\ntitle: A. b\nowner: bob\n%%%\n*/\n",
    ];
    for source in rust {
        let (fixed, remaining): (String, Vec<String>) =
            fix_file("a.rs", source, EVERY_FIXABLE_RULE);
        assert_eq!(fixed, source, "{source:?}");
        assert!(remaining.is_empty(), "{source:?}: {remaining:?}");
    }
}

/// Each named shape settles after one run:
/// a second run writes the same bytes and reports nothing.
#[test]
fn named_line_break_shapes_settle_on_a_second_run() {
    let cases: [(&str, &str); 5] = [
        ("a.md", "::: warning\nBe careful. So this stays here.\n"),
        ("a.md", "We solve it. So\n$$\nx = 1\n$$\n"),
        ("a.md", "Status: done. Yes\nOwner: bob\n"),
        ("a.md", "First. 中文\n日文\n"),
        (
            "a.rs",
            "/** First line\n  second line\n    third line.\n*/\n",
        ),
    ];
    for (name, source) in cases {
        let (first, first_remaining): (String, Vec<String>) =
            fix_file(name, source, EVERY_FIXABLE_RULE);
        assert!(
            first_remaining.is_empty(),
            "{source:?}: {first_remaining:?}"
        );
        let (second, second_remaining): (String, Vec<String>) =
            fix_file(name, first.as_str(), EVERY_FIXABLE_RULE);
        assert_eq!(second, first, "{source:?}");
        assert!(
            second_remaining.is_empty(),
            "{source:?}: {second_remaining:?}"
        );
    }
}

/// A fragment ending inside a closing emphasis delimiter is where the rule wants the line to end,
///  so the fix leaves it on its line and one run settles.
#[test]
fn a_fragment_ending_inside_closing_emphasis_keeps_its_line() {
    let source: &str = "One two, *held,*\nfour five.\n";
    let (fixed, remaining_first): (String, Vec<String>) =
        fix_file("a.md", source, EVERY_FIXABLE_RULE);
    assert_eq!(fixed, "One two,\n*held,*\nfour five.\n");
    assert!(remaining_first.is_empty(), "{remaining_first:?}");
    let (again, remaining_second): (String, Vec<String>) =
        fix_file("a.md", fixed.as_str(), EVERY_FIXABLE_RULE);
    assert_eq!(again, fixed);
    assert!(remaining_second.is_empty(), "{remaining_second:?}");
}

/// Every fixture keeps its token sequence under plain `--fix` with every fixable Markdown rule enabled,
///  and a second run changes nothing.
#[test]
fn whitespace_fix_keeps_every_token_of_every_fixture() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../fixtures/whitespace-fix-cases.json"))
            .expect("fixture file is a list of cases");
    assert!(!cases.is_empty());
    let fixture: Fixture = Fixture::new();
    for case in &cases {
        let fixed: String = fix_with(
            &fixture.path,
            case.filename.as_str(),
            case.source.as_str(),
            EVERY_FIXABLE_RULE,
        );
        assert_eq!(
            comparable_tokens(case.filename.as_str(), fixed.as_str()),
            comparable_tokens(case.filename.as_str(), case.source.as_str()),
            "{}: {fixed}",
            case.name
        );
        if case.filename.ends_with(".md") || case.filename.ends_with(".mdx") {
            let mdx: bool = case.filename.ends_with(".mdx");
            let before = MarkdownSource::new(case.filename.clone(), case.source.clone(), mdx)
                .expect("fixture parses");
            let after = MarkdownSource::new(case.filename.clone(), fixed.clone(), mdx)
                .expect("fixed fixture parses");
            assert_eq!(
                block_containers(&before).expect("an acyclic parse"),
                block_containers(&after).expect("an acyclic parse"),
                "{} changed a block boundary",
                case.name
            );
            assert_eq!(
                verbatim_blocks(&before).expect("an acyclic parse"),
                verbatim_blocks(&after).expect("an acyclic parse"),
                "{} changed quoted source",
                case.name
            );
        }
        let again: String = fix_with(
            &fixture.path,
            case.filename.as_str(),
            fixed.as_str(),
            EVERY_FIXABLE_RULE,
        );
        assert_eq!(again, fixed, "{} is not stable", case.name);
    }
}

/// The property's comparisons can each fail:
///  a paragraph moved into another quotation,
///  one changed word,
///  one quotation split in two,
///  and one character changed inside a fence are all detected,
///  so a green run is not a comparison that never looks.
#[test]
fn the_property_comparisons_detect_a_moved_word_a_split_quotation_and_a_changed_fence() {
    let plain: MarkdownSource = parse("> quoted words\n\nplain text\n");
    let quoted: MarkdownSource = parse("> quoted words\n\n> plain text\n");
    assert_ne!(
        paragraph_placements(&plain).expect("an acyclic parse"),
        paragraph_placements(&quoted).expect("an acyclic parse")
    );
    assert_ne!(
        comparable_tokens("a.md", "one two\n"),
        comparable_tokens("a.md", "one three\n")
    );
    // One quotation with two paragraphs is not the same block structure as two quotations,
    // which the paragraph comparison above cannot tell apart.
    let joined: MarkdownSource = parse("> first\n>\n> second\n");
    let split: MarkdownSource = parse("> first\n\n> second\n");
    assert_eq!(
        paragraph_placements(&joined).expect("an acyclic parse"),
        paragraph_placements(&split).expect("an acyclic parse")
    );
    assert_ne!(
        block_containers(&joined).expect("an acyclic parse"),
        block_containers(&split).expect("an acyclic parse")
    );
    // A marker the token comparison sets aside inside a fence is still compared as quoted source.
    let kept: MarkdownSource = parse("```text\n> keep\n```\n");
    let lost: MarkdownSource = parse("```text\nkeep\n```\n");
    assert_eq!(
        comparable_tokens("a.md", "```text\n> keep\n```\n"),
        comparable_tokens("a.md", "```text\nkeep\n```\n")
    );
    assert_ne!(
        verbatim_blocks(&kept).expect("an acyclic parse"),
        verbatim_blocks(&lost).expect("an acyclic parse")
    );
}

/// The measurement on a real tree,
///  run through the package task:
///  `MONOCHROMATIC_LINT_PROPERTY_ROOT=<directory> MONOCHROMATIC_LINT_PROPERTY_STEP=<n> pants --no-pantsd export-codegen //package/linter/monochromatic-lint:test.property`.
///  Every `n`th tracked Markdown,
/// MDX and Rust file under the directory is fixed on standard input.
///  Tokens are compared for every file;
///  every Markdown host is parsed before and after so its paragraphs,
///  its block boundaries and its quoted source are compared as well.
///  Nothing is skipped:
/// a host the linter cannot process,
///  a file that cannot be read and a host that stops parsing are failures,
///  so the measurement cannot pass by measuring less.
#[test]
#[ignore = "measurement over a real tree named by MONOCHROMATIC_LINT_PROPERTY_ROOT, not a unit control"]
fn real_tree_keeps_every_token_and_block_structure_under_the_whitespace_rule() {
    let root: String = std::env::var("MONOCHROMATIC_LINT_PROPERTY_ROOT")
        .expect("MONOCHROMATIC_LINT_PROPERTY_ROOT names the tree to measure");
    let step: usize = match std::env::var("MONOCHROMATIC_LINT_PROPERTY_STEP") {
        Ok(text) => text.parse::<usize>().expect("the step is a count"),
        Err(_) => 1,
    };
    let listing: std::process::Output = std::process::Command::new("git")
        .args([
            "-C",
            root.as_str(),
            "ls-files",
            "-z",
            "*.md",
            "*.mdx",
            "*.rs",
        ])
        .output()
        .expect("git runs");
    assert!(
        listing.status.success(),
        "git lists {root}: {}",
        String::from_utf8_lossy(listing.stderr.as_slice())
    );
    let names: Vec<String> = String::from_utf8(listing.stdout)
        .expect("tracked names are text")
        .split('\0')
        .filter(|name| return !name.is_empty())
        .map(String::from)
        .collect::<Vec<String>>();
    assert!(!names.is_empty(), "{root} lists no Markdown or Rust file");
    let fixture: Fixture = Fixture::new();
    write(&fixture.path, CONFIG_FILE, EVERY_FIXABLE_RULE);
    let mut measured: usize = 0;
    let mut changed: usize = 0;
    let mut tokens: usize = 0;
    let mut structured: usize = 0;
    let mut quoted: usize = 0;
    let mut authored_longest: usize = 0;
    let mut fixed_longest: usize = 0;
    let mut broken_tokens: Vec<String> = Vec::<String>::new();
    let mut moved: Vec<String> = Vec::<String>::new();
    let mut reshaped: Vec<String> = Vec::<String>::new();
    let mut misquoted: Vec<String> = Vec::<String>::new();
    let mut longer: Vec<String> = Vec::<String>::new();
    let mut removed_breaks: Vec<String> = Vec::<String>::new();
    for name in names.iter().step_by(step) {
        let source: String = std::fs::read_to_string(Path::new(root.as_str()).join(name))
            .unwrap_or_else(|error| panic!("{name} is readable text: {error}"));
        let output: RunOutput = run(
            &fixture.path,
            &["--stdin", "--stdin-filename", name.as_str(), "--fix"],
            source.as_str(),
        );
        assert_ne!(
            output.exit_code, 2,
            "{name} is processed: {}",
            output.stderr
        );
        measured += 1;
        let fixed: String = output.stdout;
        if fixed != source {
            changed += 1;
        }
        let source_longest: usize = source
            .lines()
            .map(|line| return line.chars().count())
            .max()
            .unwrap_or(0);
        let output_longest: usize = fixed
            .lines()
            .map(|line| return line.chars().count())
            .max()
            .unwrap_or(0);
        authored_longest = authored_longest.max(source_longest);
        fixed_longest = fixed_longest.max(output_longest);
        if output_longest > source_longest {
            longer.push(name.clone());
        }
        if fixed.matches('\n').count() < source.matches('\n').count() {
            removed_breaks.push(name.clone());
        }
        let written: Vec<&str> = comparable_tokens(name.as_str(), source.as_str());
        tokens += written.len();
        if written != comparable_tokens(name.as_str(), fixed.as_str()) {
            broken_tokens.push(name.clone());
        }
        if !(name.ends_with(".md") || name.ends_with(".mdx")) {
            continue;
        }
        let mdx: bool = name.ends_with(".mdx");
        let before: MarkdownSource = MarkdownSource::new(name.clone(), source, mdx)
            .unwrap_or_else(|error| panic!("{name} parses: {error}"));
        let after: MarkdownSource = MarkdownSource::new(name.clone(), fixed, mdx)
            .unwrap_or_else(|error| panic!("{name} still parses after the fix: {error}"));
        structured += 1;
        let placement_before = paragraph_placements(&before).expect("an acyclic parse");
        let placement_after = paragraph_placements(&after).expect("an acyclic parse");
        if placement_before != placement_after {
            moved.push(name.clone());
        }
        let shape_before = block_containers(&before).expect("an acyclic parse");
        let shape_after = block_containers(&after).expect("an acyclic parse");
        if shape_before != shape_after {
            reshaped.push(name.clone());
        }
        let quoted_before = verbatim_blocks(&before).expect("an acyclic parse");
        let quoted_after = verbatim_blocks(&after).expect("an acyclic parse");
        quoted += quoted_before.len();
        if quoted_before != quoted_after {
            misquoted.push(name.clone());
        }
    }
    eprintln!(
        "measured {measured} files ({changed} changed by the fix, {tokens} tokens, {structured} Markdown hosts parsed, {quoted} quoted blocks, longest line {authored_longest} authored and {fixed_longest} fixed)"
    );
    assert!(
        broken_tokens.is_empty(),
        "token sequence changed in: {broken_tokens:#?}"
    );
    assert!(
        moved.is_empty(),
        "paragraph containers or words changed in: {moved:#?}"
    );
    assert!(
        reshaped.is_empty(),
        "block boundaries changed in: {reshaped:#?}"
    );
    assert!(
        misquoted.is_empty(),
        "quoted source changed in: {misquoted:#?}"
    );
    assert!(
        longer.is_empty(),
        "a fixed line holds more than its authored line in: {longer:#?}"
    );
    assert!(
        removed_breaks.is_empty(),
        "a line break the author wrote was removed in: {removed_breaks:#?}"
    );
}
