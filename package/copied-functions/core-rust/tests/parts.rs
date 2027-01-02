//! Controls for the function scanner,
//! its line rules,
//! its checksum and its edge cases.

/// Import the public scanner and its two kinds.
/// What:
///     `functions_in`,
/// `Function` and `Language` are the crate's whole public surface.
/// Why:
///     These tests drive only what callers use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { functionsIn, type Function as FunctionRecord, type Language } from '../src/index.ts';
/// ```
use monochromatic_copied_functions::{
    Function,
    Language,
    functions_in,
};

/// What:
///     The baseline number of code lines the caller passes in these tests.
/// Why:
///     Rule MGN asks for a named constant instead of a bare five in test code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIVE_CODE_LINES = 5;
/// ```
const FIVE_CODE_LINES: usize = 5;

/// What:
///     The baseline source line where the first function starts.
/// Why:
///     Line numbers are one-based and tests compare them to a named value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_LINE = 1;
/// ```
const FIRST_LINE: usize = 1;

/// What:
///     Calls the scanner on UTF-8 text.
/// Why:
///     Most cases build source as a Rust string literal and must pass its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanRust(text: string): FunctionRecord[] { return functionsIn(new TextEncoder().encode(text), 'rust', 5); }
/// ```
fn scan_rust(text: &str) -> Vec<Function> {
    return functions_in(text.as_bytes(), Language::Rust, FIVE_CODE_LINES);
}

/// Calls the scanner on TypeScript text.
fn scan_typescript(text: &str) -> Vec<Function> {
    return functions_in(text.as_bytes(), Language::TypeScript, FIVE_CODE_LINES);
}

/// What:
///     The names of the records in source order.
/// Why:
///     Several cases assert which functions were found without spelling every other field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOf(found: FunctionRecord[]): string[] { return found.map((record) => record.name); }
/// ```
fn names_of(found: &[Function]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for record in found {
        names.push(record.name.clone());
    }
    return names;
}

#[test]
fn a_rust_function_reports_name_line_count_and_checksum() {
    let source = "fn greet(\n    name: &str,\n) -> usize {\n    let first = 1;\n    let second = 2;\n    let third = 3;\n    let fourth = 4;\n    let fifth = 5;\n    first + second + third + fourth + fifth + name.len()\n}\n";
    let found = scan_rust(source);
    assert_eq!(found.len(), 1);
    let record = &found[0];
    assert_eq!(record.name, "greet");
    assert_eq!(record.first_line, FIRST_LINE);
    assert_eq!(record.code_lines, 6);
    let again = scan_rust(source);
    assert_eq!(record.body_checksum, again[0].body_checksum);
}

#[test]
fn the_fewest_code_lines_is_the_callers_argument() {
    let source = "fn five() {\n    let a = 1;\n    let b = 2;\n    let c = 3;\n    let d = 4;\n    let e = 5;\n}\n";
    assert_eq!(
        functions_in(source.as_bytes(), Language::Rust, FIVE_CODE_LINES).len(),
        1
    );
    assert_eq!(
        functions_in(source.as_bytes(), Language::Rust, FIVE_CODE_LINES + 1).len(),
        0
    );
    assert_eq!(
        functions_in(source.as_bytes(), Language::Rust, FIVE_CODE_LINES - 1).len(),
        1
    );
}

#[test]
fn comments_and_blank_lines_do_not_count_and_trailing_comments_are_removed() {
    let with_comments = "fn first(value: u32) -> u32 {\n    // a leading comment\n    let a = value + 1; // a trailing comment\n\n    /* a block\n       comment */\n    let b = a + 2;\n    let c = b + 3;\n    let d = c + 4;\n    let e = d + 5;\n    return e;\n}\n";
    let plain = "fn second(value: u32) -> u32 {\n    let a = value + 1;\n    let b = a + 2;\n    let c = b + 3;\n    let d = c + 4;\n    let e = d + 5;\n    return e;\n}\n";
    let commented = scan_rust(with_comments);
    let uncommented = scan_rust(plain);
    assert_eq!(commented.len(), 1);
    assert_eq!(commented[0].code_lines, 6);
    assert_eq!(commented[0].code_lines, uncommented[0].code_lines);
    assert_eq!(commented[0].body_checksum, uncommented[0].body_checksum);
}

#[test]
fn renamed_copies_and_different_indentation_get_the_same_checksum() {
    let source = "fn first(value: u32) -> u32 {\n    let a = value + 1;\n    let b = a + 2;\n    let c = b + 3;\n    let d = c + 4;\n    return d;\n}\nfn second(value: u64) -> u64 {\n        let a = value + 1;\n        let b = a + 2;\n        let c = b + 3;\n        let d = c + 4;\n        return d;\n}\n";
    let found = scan_rust(source);
    assert_eq!(found.len(), 2);
    assert_ne!(found[0].name, found[1].name);
    assert_eq!(found[0].body_checksum, found[1].body_checksum);
}

#[test]
fn a_changed_body_line_changes_the_checksum() {
    let first = "fn first() {\n    let a = 1;\n    let b = 2;\n    let c = 3;\n    let d = 4;\n    let e = 5;\n}\n";
    let second = "fn second() {\n    let a = 1;\n    let b = 2;\n    let c = 3;\n    let d = 4;\n    let e = 6;\n}\n";
    let found_first = scan_rust(first);
    let found_second = scan_rust(second);
    assert_ne!(found_first[0].body_checksum, found_second[0].body_checksum);
}

#[test]
fn a_nested_function_belongs_to_the_outer_one() {
    let source = "fn outer() {\n    fn inner() {\n        let a = 1;\n        let b = 2;\n        let c = 3;\n        let d = 4;\n        let e = 5;\n    }\n    let after = 6;\n}\n";
    let found = scan_rust(source);
    assert_eq!(names_of(&found), vec![String::from("outer")]);
    assert_eq!(found[0].code_lines, 8);
}

#[test]
fn functions_inside_modules_traits_and_impls_count_and_bodiless_ones_do_not() {
    let source = "mod m {\n    pub trait T {\n        fn trait_method(&self) -> u32;\n        fn default_method(&self) -> u32 {\n            let a = 1;\n            let b = 2;\n            let c = 3;\n            let d = 4;\n            return a + b + c + d;\n        }\n    }\n    pub struct S;\n    impl S {\n        pub(crate) async fn method(&self) -> u32 {\n            let a = 1;\n            let b = 2;\n            let c = 3;\n            let d = 4;\n            let e = 5;\n            return a + b + c + d + e;\n        }\n    }\n}\n";
    let found = scan_rust(source);
    assert_eq!(
        names_of(&found),
        vec![String::from("default_method"), String::from("method")],
    );
}

#[test]
fn typescript_forms_and_overloads_are_read() {
    let source = "export async function loadFile(path: string): Promise<number> {\n  const a = 1;\n  const b = 2;\n  const c = 3;\n  const d = 4;\n  const e = 5;\n  return a + b + c + d + e;\n}\n\nfunction* values() {\n  yield 1;\n  yield 2;\n  yield 3;\n  yield 4;\n  yield 5;\n}\n\nexport function overloaded(a: string): void;\nexport function overloaded(a: number): void;\nexport function overloaded(a: string | number): void {\n  const a1 = 1;\n  const b1 = 2;\n  const c1 = 3;\n  const d1 = 4;\n  const e1 = 5;\n  return a;\n}\n";
    let found = scan_typescript(source);
    assert_eq!(
        names_of(&found),
        vec![
            String::from("loadFile"),
            String::from("values"),
            String::from("overloaded"),
        ],
    );
    assert_eq!(found[2].code_lines, 6);
}

#[test]
fn typescript_object_parameters_and_object_return_types_open_twice() {
    let source = "async function statusOf({\n  file,\n}: {\n  readonly file: string;\n},): Promise<number> {\n  const a = 1;\n  const b = 2;\n  const c = 3;\n  const d = 4;\n  const e = 5;\n  return await run(file,);\n}\n\nfunction shape(): {\n  a: string;\n} {\n  const a = 1;\n  const b = 2;\n  const c = 3;\n  const d = 4;\n  const e = 5;\n  return { a: 'x' };\n}\n";
    let found = scan_typescript(source);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].name, "statusOf");
    assert_eq!(found[0].code_lines, 6);
    assert_eq!(found[1].name, "shape");
    assert_eq!(found[1].code_lines, 6);
}

#[test]
fn strings_comments_and_character_literals_hide_braces_and_keywords() {
    let rust_source = "fn real() -> &'static str {\n    let text = \"fn fake() { }\";\n    let raw = r#\"fn fake2() { }\"#;\n    let brace = '{';\n    let life: &'static str = \"x\";\n    let big = r##\"}\"##;\n    text\n}\n// fn commented() {\n/* fn blocked() { } */\n";
    let rust_found = scan_rust(rust_source);
    assert_eq!(names_of(&rust_found), vec![String::from("real")]);
    assert_eq!(rust_found[0].code_lines, 6);

    let typescript_source = "function real() {\n  const text = \"function fake() { }\";\n  const template = `function fake2() { }`;\n  const a = 1;\n  const b = 2;\n  const c = 3;\n  const d = 4;\n  return text + template + a + b + c + d;\n}\n// function commented() {\n/* function blocked() { } */\n";
    let typescript_found = scan_typescript(typescript_source);
    assert_eq!(names_of(&typescript_found), vec![String::from("real")]);
    assert_eq!(typescript_found[0].code_lines, 7);
}

#[test]
fn unicode_crlf_half_functions_and_bad_bytes_do_not_end_the_program() {
    let source = "fn caf\u{e9}() {\r\n    let a = \"\u{e9}\";\r\n    let b = 2;\r\n    let c = 3;\r\n    let d = 4;\r\n    let e = 5;\r\n    return a;\r\n}\r\nfn broken() {\r\n    let x = 1;\r\n";
    let found = scan_rust(source);
    assert_eq!(names_of(&found), vec![String::from("caf\u{e9}")]);
    assert_eq!(found[0].first_line, FIRST_LINE);
    assert_eq!(found[0].code_lines, 6);

    let unclosed = "fn before() {\n    let a = 1;\n    let b = 2;\n    let c = 3;\n    let d = 4;\n    let e = 5;\n}\nfn after() {\n    let s = \"unterminated\n";
    let found_unclosed = scan_rust(unclosed);
    assert_eq!(names_of(&found_unclosed), vec![String::from("before")]);

    let bad_bytes = [0x66_u8, 0x6e, 0x20, 0xff, 0xfe];
    assert!(functions_in(&bad_bytes, Language::Rust, FIVE_CODE_LINES).is_empty());
    assert!(functions_in(&bad_bytes, Language::TypeScript, FIVE_CODE_LINES).is_empty());
}

#[test]
fn rust_escapes_nested_comments_raw_hashes_and_unicode_characters_are_masked() {
    let source = r###"
fn masked() {
    let nested = /* outer /* inner ) */ still outer */ 1;
    let text = "quote \" and brace } {";
    let bytes = br#"fn fake() { }"#;
    let mismatch = r##"a"# } b"##;
    let newline = '\n';
    let close = '\u{7d}';
    let a = nested + newline;
    let b = close;
    return a + b + text.len() + bytes.len() + mismatch.len();
}
fn r#match() {
    let a = 1;
    let b = 2;
    let c = 3;
    let d = 4;
    let e = 5;
    return a + b + c + d + e;
}
unsafe extern "C" fn extern_c() {
    let a = 1;
    let b = 2;
    let c = 3;
    let d = 4;
    let e = 5;
    return a + b + c + d + e;
}
"###;
    let found = scan_rust(source.trim_start());
    assert_eq!(
        names_of(&found),
        vec![
            String::from("masked"),
            String::from("r#match"),
            String::from("extern_c"),
        ],
    );
}

#[test]
fn tabs_byte_order_mark_and_else_lines_close_only_the_right_function() {
    let source = "\u{feff}fn outer() {\n\tif true {\n\t\tlet a = 1;\n\t} else {\n\t\tlet b = 2;\n\t}\n\tlet c = 3;\n\tlet d = 4;\n\tlet e = 5;\n\treturn a + b + c + d + e;\n}\n";
    let found = scan_rust(source);
    assert_eq!(names_of(&found), vec![String::from("outer")]);
    assert_eq!(found[0].code_lines, 9);

    let typescript_source = "declare function declared(): void;\nexport default function named() {\n  const a = 1;\n  const b = 2;\n  const c = 3;\n  const d = 4;\n  const e = 5;\n  return a + b + c + d + e;\n}\nfunction oneLine() {}\nfunction after() {\n  const a = 1;\n  const b = 2;\n  const c = 3;\n  const d = 4;\n  const e = 5;\n  return a + b + c + d + e;\n}\n";
    let typescript_found = scan_typescript(typescript_source);
    assert_eq!(
        names_of(&typescript_found),
        vec![String::from("named"), String::from("after")],
    );
}
