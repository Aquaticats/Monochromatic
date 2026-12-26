//! What:
//!     Unit controls for reading settings,
//!     matching excluded patterns and checking never-compared pairs.
//! Why:
//!     Each failure here names the settings file and what to do without starting Git or a stand-in command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // settings.test.ts
//! ```

/// Import the settings code and its file name from the parent module.
/// What:
///     `super::*` brings `from_text`,
/// `PathPatterns`,
/// `validate_pairs` and `SETTINGS_FILE` into the test module.
/// Why:
///     These tests exercise the same parsing and validation the command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fromText, validatePairs, SETTINGS_FILE } from './settings.ts';
/// ```
use super::*;

/// What:
///     Checks that valid JSONC settings with comments read and match Git-style patterns.
/// Why:
///     The repository file uses comments and a pattern may match a directory and its children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('settings read patterns and match excluded paths', () => { ... });
/// ```
#[test]
fn settings_read_patterns_and_match_excluded_paths() {
    let text: &str = r#"{
        // Audit reports are archives.
        "excludedPatterns": [
            "doc/audit/**",
            "**/fixtures/**",
            "**/CHANGELOG.md",
            "nothing-matches/**"
        ],
        // The second file explains the first.
        "neverComparedPairs": [["AGENTS.md", "doc/philosophy/agents.md"]]
    }"#;
    let settings: Settings = from_text(text).expect("valid settings text parses");
    assert!(is_excluded(&settings, "doc/audit/one.md"));
    assert!(is_excluded(&settings, "doc/audit/nested/two.md"));
    assert!(is_excluded(
        &settings,
        "package/git-policy/cli/fixtures/README.md"
    ));
    assert!(is_excluded(&settings, "package/logger/core/CHANGELOG.md"));
    assert!(!is_excluded(&settings, "AGENTS.md"));
    assert!(!is_excluded(
        &settings,
        "doc/troubleshooting/performance.logging.md"
    ));
    assert_eq!(settings.never_compared_pairs.len(), 1);
    assert_eq!(
        settings.never_compared_pairs[0],
        [
            "AGENTS.md".to_string(),
            "doc/philosophy/agents.md".to_string()
        ]
    );
}

/// What:
///     Checks that a broken settings file names the file and tells the reader how to fix it.
/// Why:
///     The brief requires every error to name the file and say what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a broken settings file is reported with its file and the fix', () => { ... });
/// ```
#[test]
fn a_broken_settings_file_is_reported_with_its_file_and_the_fix() {
    let error: String =
        from_text("{ \"excludedPatterns\": [").expect_err("unclosed JSONC must be refused");
    assert!(error.contains(SETTINGS_FILE));
    assert!(error.contains("cannot read settings"));
    assert!(error.contains("fix the JSONC syntax"));
    assert!(error.contains("run duplicate-prose again"));
}

/// What:
///     Checks that an unknown top-level settings key is refused by name.
/// Why:
///     A misspelled key would otherwise leave the scan silently ignoring the intended pattern or pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unknown settings key is refused', () => { ... });
/// ```
#[test]
fn an_unknown_settings_key_is_refused() {
    let error: String = from_text(r#"{"excluded": []}"#).expect_err("unknown key must be refused");
    assert!(error.contains(SETTINGS_FILE));
    assert!(error.contains("excluded"));
    assert!(error.contains("fix the JSONC syntax"));
}

/// What:
///     Checks that an invalid Git-style pattern is refused with its index and value.
/// Why:
///     Git-style patterns can fail to compile,
///     and the error must point at the entry to fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an invalid pattern names its index and pattern', () => { ... });
/// ```
#[test]
fn an_invalid_pattern_names_its_index_and_pattern() {
    let patterns: Vec<String> = vec!["[z-a]".to_string()];
    let error: String = PathPatterns::new(patterns.as_slice())
        .expect_err("a backwards character range must be refused")
        .to_string();
    assert!(error.contains(SETTINGS_FILE));
    assert!(error.contains("excludedPatterns[0]"));
    assert!(error.contains("[z-a]"));
    assert!(error.contains("fix the pattern"));
}

/// What:
///     Checks that a valid never-compared pair of tracked Markdown files passes.
/// Why:
///     The pair check must accept the repository's own pair shape before it refuses bad ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a valid never-compared pair passes', () => { ... });
/// ```
#[test]
fn a_valid_never_compared_pair_passes() {
    let tracked: BTreeSet<&str> = ["AGENTS.md", "doc/philosophy/agents.md"]
        .into_iter()
        .collect();
    let pairs: [[String; 2]; 1] = [[
        "AGENTS.md".to_string(),
        "doc/philosophy/agents.md".to_string(),
    ]];
    validate_pairs(pairs.as_slice(), &tracked)
        .expect("two tracked Markdown files are a valid pair");
}

/// What:
///     Checks that a pair naming the same path twice is refused.
/// Why:
///     Comparing a file with itself is meaningless,
///     so the pair must name two different files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pair naming the same file twice is refused', () => { ... });
/// ```
#[test]
fn a_pair_naming_the_same_file_twice_is_refused() {
    let tracked: BTreeSet<&str> = ["AGENTS.md"].into_iter().collect();
    let pairs: [[String; 2]; 1] = [["AGENTS.md".to_string(), "AGENTS.md".to_string()]];
    let error: String =
        validate_pairs(pairs.as_slice(), &tracked).expect_err("same path twice must be refused");
    assert!(error.contains(SETTINGS_FILE));
    assert!(error.contains("neverComparedPairs[0]"));
    assert!(error.contains("twice"));
    assert!(error.contains("run duplicate-prose again"));
}

/// What:
///     Checks that a pair naming an untracked path is refused.
/// Why:
///     A pair for a file the scan never reads would silently do nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pair naming an untracked path is refused', () => { ... });
/// ```
#[test]
fn a_pair_naming_an_untracked_path_is_refused() {
    let tracked: BTreeSet<&str> = ["AGENTS.md"].into_iter().collect();
    let pairs: [[String; 2]; 1] = [["AGENTS.md".to_string(), "missing.md".to_string()]];
    let error: String =
        validate_pairs(pairs.as_slice(), &tracked).expect_err("untracked path must be refused");
    assert!(error.contains(SETTINGS_FILE));
    assert!(error.contains("missing.md"));
    assert!(error.contains("not a file Git tracks"));
    assert!(error.contains("run duplicate-prose again"));
}

/// What:
///     Checks that a pair naming a tracked non-Markdown file is refused.
/// Why:
///     The scan reads Markdown only,
///     so a pair naming a JSON or Rust file does not fit the comparison step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pair naming a non-Markdown file is refused', () => { ... });
/// ```
#[test]
fn a_pair_naming_a_non_markdown_file_is_refused() {
    let tracked: BTreeSet<&str> = ["AGENTS.md", "package.json"].into_iter().collect();
    let pairs: [[String; 2]; 1] = [["AGENTS.md".to_string(), "package.json".to_string()]];
    let error: String =
        validate_pairs(pairs.as_slice(), &tracked).expect_err("non-Markdown path must be refused");
    assert!(error.contains(SETTINGS_FILE));
    assert!(error.contains("package.json"));
    assert!(error.contains("not Markdown"));
    assert!(error.contains("run duplicate-prose again"));
}

/// What:
///     Checks that the same unordered pair repeated in either order is refused.
/// Why:
///     Two copies of one pair would do the same work twice and make the settings file misleading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a repeated pair in either order is refused', () => { ... });
/// ```
#[test]
fn a_repeated_pair_in_either_order_is_refused() {
    let tracked: BTreeSet<&str> = ["AGENTS.md", "doc/philosophy/agents.md"]
        .into_iter()
        .collect();
    let pairs: [[String; 2]; 2] = [
        [
            "AGENTS.md".to_string(),
            "doc/philosophy/agents.md".to_string(),
        ],
        [
            "doc/philosophy/agents.md".to_string(),
            "AGENTS.md".to_string(),
        ],
    ];
    let error: String =
        validate_pairs(pairs.as_slice(), &tracked).expect_err("repeated pair must be refused");
    assert!(error.contains(SETTINGS_FILE));
    assert!(error.contains("neverComparedPairs[1]"));
    assert!(error.contains("repeats a pair"));
}

/// What:
///     Checks a pair of folders stands for every two Markdown files below them,
///     and that a folder without any is refused.
/// Why:
///     The website holds each page once for each language,
///     and a translation says the same thing on purpose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pair of folders stands for the files below them', () => { ... });
/// ```
#[test]
fn a_pair_of_folders_stands_for_the_files_below_them() {
    let tracked: BTreeSet<&str> = BTreeSet::from([
        "site/ca/about.mdx",
        "site/ca/picture.png",
        "site/en/about.mdx",
        "site/en/work/player.mdx",
        "site/english.md",
    ]);
    let folders: Vec<[String; 2]> = vec![["site/ca/".to_string(), "site/en/".to_string()]];
    validate_pairs(folders.as_slice(), &tracked).expect("both folders hold Markdown");
    assert_eq!(
        pairs_of_files(folders.as_slice(), &tracked),
        [
            [
                "site/ca/about.mdx".to_string(),
                "site/en/about.mdx".to_string()
            ],
            [
                "site/ca/about.mdx".to_string(),
                "site/en/work/player.mdx".to_string()
            ],
        ]
    );
    let nested: Vec<[String; 2]> = vec![["site/en/".to_string(), "site/en/".to_string()]];
    assert!(validate_pairs(nested.as_slice(), &tracked).is_err());
    let empty: Vec<[String; 2]> = vec![["site/de/".to_string(), "site/en/".to_string()]];
    let error: String =
        validate_pairs(empty.as_slice(), &tracked).expect_err("an empty folder is refused");
    assert!(error.contains("neverComparedPairs[0]"), "{error}");
    assert!(error.contains("site/de/"), "{error}");
}
