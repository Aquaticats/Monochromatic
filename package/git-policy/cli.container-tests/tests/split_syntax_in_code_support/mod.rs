//! What:
//!  Load and replay the captured split-syntax cases against the Rust port.
//! Why:
//!  The committed JSON corpus is the durable oracle for lines,
//!  comments,
//!  declarations and code scans,
//!  and each Rust test compares one named case with its exact answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of corpus.cases) assert.deepStrictEqual(actualOf(testCase), testCase.expected);
//! ```

/// Import the public lines readers.
use git_policy_cli_container_tests::split_syntax_in_code_lines::{
    entry_lines,
    first_few,
    is_name_character,
    last_segment_of,
    lines_of,
    name_in_tree,
    one_line,
    words_of,
};
/// Import the public comment-piece and comment-holding readers.
use git_policy_cli_container_tests::split_syntax_in_code_comments::{
    CommentHeld,
    CommentKind,
    NonCodeKind,
    NonCodePiece,
    block_comment_end_of,
    comment_held_at,
    is_the_comments_margin,
    non_code_pieces_in,
};
/// Import the public declaration readers.
use git_policy_cli_container_tests::split_syntax_in_code_declarations::{
    ItemDeclaration,
    declaration_of,
    declared_items_in,
};
/// Import the public line-scan readers.
use git_policy_cli_container_tests::split_syntax_in_code_scans::{
    ReExportedPath,
    declares_a_type,
    re_exported_path_of,
    re_exports_a_name,
    text_outside_its_comments_and_literals,
    writes_field,
    writes_parameter,
};
/// Import JSON records and ordered object maps for fixture answers.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem paths for loading the corpus.
use std::path::Path;
use std::path::PathBuf;

/// One captured fixture case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureCase = { name: string; operation: string; input: unknown; expected: unknown };
/// ```
struct FixtureCase {
    /// The unique case name.
    name: String,
    /// The operation name from the captured TypeScript function.
    operation: String,
    /// The operation's fixed input record.
    input: Value,
    /// The exact TypeScript answer.
    expected: Value,
}

/// The subset of the corpus root these tests read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureCorpus = { cases: FixtureCase[] };
/// ```
struct FixtureCorpus {
    /// Every captured case in file order.
    cases: Vec<FixtureCase>,
}

/// Build one JSON object from its field-value pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function objectOf(pairs: [string, unknown][]): object { return Object.fromEntries(pairs); }
/// ```
fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Convert one unsigned number to a JSON number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(value);
/// ```
fn number_value(value: usize) -> Value {
    // What: `u64::try_from` widens or checks the position for serde_json's numeric type.
    // Why:  JSON numbers are non-negative here and `usize` may be 64 bits wide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const widened: number = value;
    // ```
    let widened: u64 = u64::try_from(value).expect("position fits in u64");
    return Value::Number(serde_json::Number::from(widened));
}

/// Read one string field of a JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textField(value: object, field: string): string { return value[field] as string; }
/// ```
fn text_field<'input>(
    value: &'input Value,
    field: &str,
) -> &'input str {
    return match value[field].as_str() {
        Some(found) => found,
        None => panic!("field '{field}' is a string"),
    };
}

/// Read one non-negative number field of a JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberField(value: object, field: string): number { return value[field] as number; }
/// ```
fn number_field(
    value: &Value,
    field: &str,
) -> usize {
    let raw: u64 = match value[field].as_u64() {
        Some(found) => found,
        None => panic!("field '{field}' is a non-negative number"),
    };
    return usize::try_from(raw).expect("fixture number fits in usize");
}

/// Read one string list field of a JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringListField(value: object, field: string): string[] { return value[field] as string[]; }
/// ```
fn string_list_field(
    value: &Value,
    field: &str,
) -> Vec<String> {
    let items: &Vec<Value> = match value[field].as_array() {
        Some(found) => found,
        None => panic!("field '{field}' is an array"),
    };
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        strings.push(
            item.as_str()
                .expect("list item is a string")
                .to_string(),
        );
    }
    return strings;
}

/// Load the committed split-syntax corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const corpus = JSON.parse(await readFile(corpusPath, 'utf8'));
/// ```
fn load_corpus() -> FixtureCorpus {
    // What: `path` points at the committed JSON corpus beside the package manifest.
    // Why:  tests run with the package manifest as the fixed base, not a working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // join(packageRoot, 'fixtures/split-syntax-in-code/cases.json');
    // ```
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/split-syntax-in-code/cases.json");
    let text: String = std::fs::read_to_string(path).expect("split-syntax corpus is readable");
    let parsed: Value = serde_json::from_str(&text).expect("split-syntax corpus is valid JSON");
    let raw_cases: &Vec<Value> = parsed["cases"]
        .as_array()
        .expect("cases is an array");
    let mut cases: Vec<FixtureCase> = Vec::new();
    for raw in raw_cases {
        cases.push(FixtureCase {
            name: text_field(raw, "name").to_string(),
            operation: text_field(raw, "operation").to_string(),
            input: raw["input"].clone(),
            expected: raw["expected"].clone(),
        });
    }
    return FixtureCorpus { cases };
}

/// Convert one non-code piece to its captured JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ kind: piece.kind, start: piece.start, end: piece.end, after: piece.after });
/// ```
fn piece_value(piece: &NonCodePiece) -> Value {
    let kind: &str = match piece.kind {
        NonCodeKind::Literal => "literal",
        NonCodeKind::Line => "line",
        NonCodeKind::Block => "block",
    };
    return object_of(vec![
        ("kind", Value::String(kind.to_string())),
        ("start", number_value(piece.start)),
        ("end", number_value(piece.end)),
        ("after", number_value(piece.after)),
    ]);
}

/// Convert one held-comment answer to its captured JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ kind: held.kind, end: held.end });
/// ```
fn held_value(held: CommentHeld) -> Value {
    let kind: &str = match held.kind {
        CommentKind::None => "none",
        CommentKind::Line => "line",
        CommentKind::Block => "block",
    };
    return object_of(vec![
        ("kind", Value::String(kind.to_string())),
        ("end", number_value(held.end)),
    ]);
}

/// Convert one declaration answer to its captured JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declaration === undefined ? {} : { declaration };
/// ```
fn declaration_value(declaration: Option<ItemDeclaration>) -> Value {
    return match declaration {
        Some(found) => object_of(vec![(
            "declaration",
            object_of(vec![
                ("at", number_value(found.at)),
                ("signature", Value::String(found.signature)),
            ]),
        )]),
        None => object_of(Vec::new()),
    };
}

/// Convert one re-export path answer to its captured JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path === undefined ? {} : { path: path.path, at: path.at };
/// ```
fn re_exported_path_value(path: Option<ReExportedPath>) -> Value {
    return match path {
        Some(found) => object_of(vec![
            ("path", Value::String(found.path)),
            ("at", number_value(found.at)),
        ]),
        None => object_of(Vec::new()),
    };
}

/// Turn one captured case's operation and input into the Rust answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outcomeOf(testCase: FixtureCase): unknown
/// ```
fn outcome_of(test_case: &FixtureCase) -> Value {
    let input: &Value = &test_case.input;
    return match test_case.operation.as_str() {
        "linesOf" => {
            let result: Vec<String> = lines_of(text_field(input, "text"));
            serde_json::to_value(result).expect("lines serialize")
        }
        "entryLines" => {
            let result: Vec<String> = entry_lines(text_field(input, "text"));
            serde_json::to_value(result).expect("entry lines serialize")
        }
        "isNameCharacter" => Value::Bool(is_name_character(
            text_field(input, "line"),
            number_field(input, "index"),
        )),
        "wordsOf" => {
            let result: Vec<String> = words_of(text_field(input, "line"));
            serde_json::to_value(result).expect("words serialize")
        }
        "oneLine" => Value::String(one_line(text_field(input, "text"))),
        "lastSegmentOf" => Value::String(last_segment_of(Path::new(text_field(input, "path")))),
        "nameInTree" => Value::String(name_in_tree(
            Path::new(text_field(input, "root")),
            Path::new(text_field(input, "path")),
        )),
        "firstFew" => {
            let names: Vec<String> = string_list_field(input, "names");
            Value::String(first_few(&names))
        }
        "blockCommentEndOf" => Value::Number(serde_json::Number::from(
            u64::try_from(block_comment_end_of(
                text_field(input, "text"),
                number_field(input, "open"),
            ))
            .expect("comment end fits in u64"),
        )),
        "nonCodePiecesIn" => {
            let pieces: Vec<NonCodePiece> = non_code_pieces_in(text_field(input, "text"));
            let values: Vec<Value> = pieces.iter().map(piece_value).collect();
            Value::Array(values)
        }
        "commentHeldAt" => {
            let text: &str = text_field(input, "text");
            let pieces: Vec<NonCodePiece> = non_code_pieces_in(text);
            let held: CommentHeld = comment_held_at(text, number_field(input, "at"), &pieces);
            held_value(held)
        }
        "isTheCommentsMargin" => Value::Bool(is_the_comments_margin(
            text_field(input, "text"),
            number_field(input, "at"),
        )),
        "declarationOf" => declaration_value(declaration_of(
            text_field(input, "code"),
            text_field(input, "name"),
        )),
        "declaredItemsIn" => {
            let result: Vec<String> = declared_items_in(text_field(input, "code"));
            serde_json::to_value(result).expect("declared names serialize")
        }
        "declaresAType" => {
            let names: Vec<String> = string_list_field(input, "names");
            let borrowed: Vec<&str> = names.iter().map(|name| return name.as_str()).collect();
            Value::Bool(declares_a_type(text_field(input, "line"), &borrowed))
        }
        "writesField" => Value::Bool(writes_field(
            text_field(input, "line"),
            text_field(input, "field"),
            text_field(input, "type"),
        )),
        "writesParameter" => Value::Bool(writes_parameter(
            text_field(input, "line"),
            text_field(input, "name"),
        )),
        "reExportedPathOf" => re_exported_path_value(re_exported_path_of(text_field(input, "line"))),
        "reExportsAName" => Value::Bool(re_exports_a_name(text_field(input, "line"))),
        "textOutsideItsCommentsAndLiterals" => Value::String(
            text_outside_its_comments_and_literals(text_field(input, "text")),
        ),
        other => panic!("unknown operation {other}"),
    };
}

/// Run one named captured case and assert its exact TypeScript answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCase(name: string): void { const testCase = corpus.cases.find((c) => c.name === name); assert.deepStrictEqual(actualOf(testCase), testCase.expected); }
/// ```
pub fn run_case(case_name: &str) {
    let corpus: FixtureCorpus = load_corpus();
    let found: Option<FixtureCase> = corpus
        .cases
        .into_iter()
        .find(|case| return case.name == case_name);
    let test_case: FixtureCase = match found {
        Some(case) => case,
        None => panic!("split-syntax corpus lacks case '{case_name}'"),
    };
    let actual: Value = outcome_of(&test_case);
    assert_eq!(
        actual, test_case.expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(&test_case.expected).expect("expected serializes")
    );
}
