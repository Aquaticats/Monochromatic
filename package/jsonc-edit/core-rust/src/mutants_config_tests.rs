//! What:
//!      Check the crate's cargo-mutants exclusions against the source they describe.
//! Why:
//!       Each exclusion is anchored on a line and column so a moved source makes the exclusion stop matching,
//!      but nothing checked that the anchors point at the quoted operator,
//!      and all six had gone stale together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('mutants.toml anchors', () => { /* read each line:column and assert the operator */ });
//! ```

/// What:
///      Read the crate's cargo-mutants configuration as text.
/// Why:
///       The test must inspect the same exclusion file a mutation run reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIG = readFileSync('../.cargo/mutants.toml', 'utf8');
/// ```
const CONFIG: &str = include_str!("../.cargo/mutants.toml");

/// What:
///      One parsed exclusion anchor.
/// Why:
///       Keeping the file,
///      line,
///      column and operator together lets the assertion name the exact stale anchor it rejects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Anchor = { file: string; line: number; column: number; operator: string };
/// ```
struct Anchor {
    /// What:
    ///      Source path relative to the crate root,
    ///      with regex escapes removed.
    /// Why:
    ///      The file is opened to read the line the anchor names.
    file: String,
    /// What:
    ///      One-based line number from the anchor.
    /// Why:
    ///      The anchor matches cargo-mutants' line numbering.
    line: usize,
    /// What:
    ///      One-based column number from the anchor.
    /// Why:
    ///      The column selects the operator token inside the line.
    column: usize,
    /// What:
    ///      Source operator text cargo-mutants replaces.
    /// Why:
    ///      The asserted character must match what the exclusion claims it is.
    operator: String,
}

/// What:
///      Parse every `exclude_re` entry in the embedded configuration.
/// Why:
///       The guard walks every exclusion rather than a named sample,
///      so a newly added stale entry is caught too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anchors: Anchor[] = [];
/// ```
fn parse_anchors() -> Vec<Anchor> {
    let mut anchors: Vec<Anchor> = Vec::new();
    for raw_line in CONFIG.lines() {
        let trimmed = raw_line.trim();
        if !trimmed.starts_with("\"src/") {
            continue;
        }
        // What:     Remove the surrounding TOML quotes and trailing comma.
        // Why:      Leave the pattern and its message as plain text.
        // (no comment block: this is a short plain string operation)
        let unquoted = trimmed.trim_matches(',').trim_matches('"');
        // What:     Split the pattern into its anchor prefix and mutant description.
        // Why:      The description starts with the replacement this test checks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [prefix, description] = unquoted.split(': ');
        // ```
        let Some((prefix, description)) = unquoted.split_once(": ") else {
            panic!("exclusion entry has no ': ' separator: {unquoted}");
        };
        // What:     Split the path, line and column parts.
        // Why:      The last two colon-separated fields are the numeric anchor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [file, line, column] = prefix.split(':');
        // ```
        let parts: Vec<&str> = prefix.split(':').collect();
        if parts.len() != 3 {
            panic!("exclusion anchor is not file:line:column: {prefix}");
        }
        // What:     Strip regex backslashes from the file path.
        // Why:      The source file is opened with its literal path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = parts[0].replaceAll('\\', '');
        // ```
        let file = parts[0].replace('\\', "");
        // What:     Parse the one-based line number.
        // Why:      It selects the source line to inspect.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = Number(parts[1]);
        // ```
        let anchor_line: usize = parts[1]
            .parse()
            .unwrap_or_else(|_| panic!("invalid line number in anchor: {prefix}"));
        // What:     Parse the one-based column number.
        // Why:      It selects the operator inside the source line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const column = Number(parts[2]);
        // ```
        let anchor_column: usize = parts[2]
            .parse()
            .unwrap_or_else(|_| panic!("invalid column number in anchor: {prefix}"));
        // What:     Split the replacement description into its five words.
        // Why:      `replace <from> with <to> in ...` names the original operator.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = description.split(' ');
        // ```
        let words: Vec<&str> = description.split(' ').collect();
        if words.len() < 4 || words[0] != "replace" || words[2] != "with" {
            panic!("exclusion description is not 'replace X with Y': {description}");
        }
        // What:     Unescape the original operator token.
        // Why:      Regex escaping writes `\\+=` for the source token `+=`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const operator = words[1].replaceAll('\\', '');
        // ```
        let operator = words[1].replace('\\', "");
        anchors.push(Anchor {
            file,
            line: anchor_line,
            column: anchor_column,
            operator,
        });
    }
    return anchors;
}

/// What:
///      Every exclusion anchor points at the source operator it names.
/// Why:
///       A moved line or shifted column would otherwise silently disable the
///  proof-backed exclusion and resurface an equivalent mutant as a test gap.
#[test]
fn every_exclusion_anchor_points_at_its_operator() {
    let anchors = parse_anchors();
    assert!(
        !anchors.is_empty(),
        "mutants.toml has no exclusion anchors to check"
    );
    for anchor in anchors {
        // What:     Join the crate root with the relative source path.
        // Why:      `include_str!` paths are relative to the source directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sourcePath = resolve(CRATE_ROOT, anchor.file);
        // ```
        let source_path = format!("{}/{}", env!("CARGO_MANIFEST_DIR"), anchor.file);
        // What:     Read the source file named by the anchor.
        // Why:      The anchor is checked against the live source, not a copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = readFileSync(sourcePath, 'utf8');
        // ```
        let source = std::fs::read_to_string(&source_path)
            .unwrap_or_else(|error| panic!("cannot read {source_path}: {error}"));
        // What:     Select the anchored source line.
        // Why:      Line numbers are one-based.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lineText = source.split('\n')[anchor.line - 1];
        // ```
        let line_text = source
            .lines()
            .nth(anchor.line - 1)
            .unwrap_or_else(|| panic!("{source_path}:{} is past the end of file", anchor.line));
        // What:     Take the text starting at the anchored column.
        // Why:      The exclusion matches only when the operator begins there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const atColumn = lineText.slice(anchor.column - 1);
        // ```
        let at_column: String = line_text.chars().skip(anchor.column - 1).collect();
        assert!(
            at_column.starts_with(&anchor.operator),
            "{}:{}:{} does not start with `{}`; found `{}`",
            anchor.file,
            anchor.line,
            anchor.column,
            anchor.operator,
            at_column
        );
    }
}
