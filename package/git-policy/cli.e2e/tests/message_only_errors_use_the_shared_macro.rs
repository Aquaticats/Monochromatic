//! What:
//!  A source guard over this package's Rust sources for error types that hold only one sentence.
//! Why:
//!  Every such error type is defined through `message_only_error!` of `cli.container-tests`,
//!  so its class name,
//!  sentence and displayed text stay one definition.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scan every .rs file under src for a struct whose only field is message: String
//! ```

/// Import the shared source-tree walk.
/// What:
///  `source_tree_files` lists every regular file below a folder without following symbolic links.
/// Why:
///  This guard reads every source file once and never walks a `uses` link in a circle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(root, { recursive: true, withFileTypes: true });
/// ```
use git_policy_cli_container_tests::source_layout_source_tree::source_tree_files;

/// Import the borrowed and owned path types.
/// What:
///  `Path` borrows a folder path and `PathBuf` owns a listed file path.
/// Why:
///  The walk answers owned file paths below the package's `src` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The class name the shared error definition keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_MACRO_NAME = 'message_only_error!';
/// ```
const SHARED_MACRO_NAME: &str = "message_only_error!";

/// The suffix every Rust source file has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUST_SOURCE_SUFFIX = '.rs';
/// ```
const RUST_SOURCE_SUFFIX: &str = "rs";

/// Remove a leading `pub`,
/// `pub(crate)`,
/// `pub(super)` or `pub(in ...)` visibility word from one trimmed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.replace(/^pub(\([^)]*\))?\s+/, '');
/// ```
fn without_visibility_word(line: &str) -> &str {
    // A restricted visibility spells its own closing parenthesis.
    if let Some(rest) = line.strip_prefix("pub(") {
        if let Some(close) = rest.find(") ") {
            return &rest[close + 2..];
        }
        return line;
    }
    // Private-in-a-module and bare public both write a space after `pub`.
    if let Some(rest) = line.strip_prefix("pub ") {
        return rest;
    }
    return line;
}

/// The struct name when one line opens a struct declaration,
/// otherwise nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const match = /^struct (\w+) \{$/.exec(withoutVisibility(line));
/// return match?.[1];
/// ```
fn struct_name_of_opening_line(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let without_visibility = without_visibility_word(trimmed);
    // Only a declaration whose opening brace ends the line opens a field list to inspect.
    let after_struct = without_visibility.strip_prefix("struct ")?;
    let name = after_struct.strip_suffix(" {")?;
    // A name holding anything but identifier characters is no plain struct name.
    if name.is_empty()
        || !name
            .chars()
            .all(|character| return character.is_ascii_alphanumeric() || character == '_')
    {
        return None;
    }
    return Some(name.to_owned());
}

/// Whether one trimmed struct field line declares the `message` field as a `String`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const match = /^(?:pub\s+)?message:\s*(?:::)?(?:std::string::)?String,$/.exec(fieldLine);
/// return match !== null;
/// ```
fn is_message_string_field(field_line: &str) -> bool {
    let without_comma = field_line.trim_end_matches(',');
    let without_visibility = without_visibility_word(without_comma);
    let Some((field_name, field_type)) = without_visibility.split_once(':') else {
        return false;
    };
    if field_name.trim() != "message" {
        return false;
    }
    let type_text = field_type.trim();
    return type_text == "String"
        || type_text == "std::string::String"
        || type_text == "::std::string::String";
}

/// Every struct in one source text whose only field is `message: String`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names: string[] = [];
/// for (const line of lines) { ... }
/// return names;
/// ```
fn message_only_struct_names_in_text(text: &str) -> Vec<String> {
    // Every source line in order, so a struct body is read from its opening line down.
    let lines: Vec<&str> = text.lines().collect();
    // Names of the offending structs found so far.
    let mut names: Vec<String> = Vec::new();
    // Where the scan stands in the source lines.
    let mut index: usize = 0;
    while index < lines.len() {
        // A line that opens no struct still moves the scan forward by one line.
        let Some(struct_name) = struct_name_of_opening_line(lines[index]) else {
            index += 1;
            continue;
        };
        // Non-comment lines between the opening brace and its closing brace.
        let mut field_lines: Vec<&str> = Vec::new();
        // Whether a closing brace on its own line ended the struct.
        let mut closed: bool = false;
        // Where the scan reads the struct body.
        let mut cursor: usize = index + 1;
        while cursor < lines.len() {
            let trimmed = lines[cursor].trim();
            // Blank lines, comments and attributes belong to no field.
            if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("#[") {
                cursor += 1;
                continue;
            }
            // A closing brace ends the struct's field list.
            if trimmed == "}" {
                closed = true;
                break;
            }
            field_lines.push(trimmed);
            cursor += 1;
        }
        // Only a closed struct with exactly one `message` field is a message-only error.
        if closed && field_lines.len() == 1 && is_message_string_field(field_lines[0]) {
            let macro_text: String =
                format!("instead of the shared {SHARED_MACRO_NAME} error definition");
            names.push(format!("{struct_name}: {macro_text}"));
        }
        index = cursor + 1;
    }
    return names;
}

/// Every message-only struct below one folder,
/// each labelled by its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const offenders: string[] = [];
/// for (const file of sourceTreeFiles(root)) { ... }
/// return offenders;
/// ```
fn message_only_errors_below(folder: &Path) -> Vec<String> {
    // Every regular file under the source folder, in code-unit order.
    let files: Vec<PathBuf> =
        source_tree_files(folder).expect("the source tree of this package is readable");
    // Offenders found in the files so far.
    let mut offenders: Vec<String> = Vec::new();
    for path in files {
        // Only Rust source files declare structs.
        if path
            .extension()
            .and_then(|extension| return extension.to_str())
            != Some(RUST_SOURCE_SUFFIX)
        {
            continue;
        }
        let text: String = std::fs::read_to_string(path.as_path())
            .expect("a source file of this package is readable");
        let names: Vec<String> = message_only_struct_names_in_text(text.as_str());
        if names.is_empty() {
            continue;
        }
        let relative: String = path
            .strip_prefix(folder)
            .expect("a walked file stands below the folder that was walked")
            .display()
            .to_string();
        for name in names {
            offenders.push(format!("{relative}: {name}"));
        }
    }
    return offenders;
}

/// The package defines every message-only error through the shared macro.
#[test]
fn every_message_only_error_in_this_package_is_defined_through_the_shared_macro() {
    // The folder this package's source modules stand in.
    let source_folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    // Structs that still write their own message-only error shape.
    let offenders: Vec<String> = message_only_errors_below(source_folder.as_path());
    assert_eq!(
        offenders,
        Vec::<String>::new(),
        "these structs hold only one message field; define them through {SHARED_MACRO_NAME} instead: {offenders:?}"
    );
}
