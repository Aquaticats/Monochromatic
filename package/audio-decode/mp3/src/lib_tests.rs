//! What:
//!     The sidecar tests for `lib.rs`.
//!     They check that [`UNSAFE.md`](../../UNSAFE.md) names every function containing
//!     `unsafe` code in `src` and names no function that contains none.
//! Why:
//!     The package came from a crate that had an encoder,
//!     a lab feature and an example,
//!     so its safety inventory kept files and kernels that were removed.
//!     This test makes the inventory follow the unsafe code that is present now.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { readFileSync, readdirSync, statSync } from 'node:fs';
//! import { join, relative } from 'node:path';
//! ```

/// What:
///     `BTreeMap` is the sorted map type from the standard library.
///     Its sibling `HashMap` is unordered;
///     this map's sorted order makes failure messages repeatable.
/// Why:
///     The test keys the unsafe function names by their source file path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const map = new Map<string, Set<string>>();
/// ```
use std::collections::BTreeMap;

/// What:
///     `BTreeSet` is the sorted set type from the standard library.
///     Its sibling `HashSet` is unordered;
///     the sorted order gives each file one predictable list of function names.
/// Why:
///     Each file maps to a set of enclosing function names that contain unsafe code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const set = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// What:
///     `fs` is Rust's standard module for reading files and directory entries.
/// Why:
///     The test reads `UNSAFE.md` and every Rust source file beneath `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync } from 'node:fs';
/// ```
use std::fs;

/// What:
///     `Path` is the borrowed filesystem path type,
///     and `PathBuf` is its owned sibling.
///     `PathBuf` can be built while walking directories,
///     then borrowed as `Path`.
/// Why:
///     Directory walking collects owned paths,
///     and joining a path with a child needs `Path`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, relative } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `ScanState` names where the simple source scanner is while it walks characters:
///     normal Rust code,
///     a `//` line comment,
///     a `/* ... */` block comment,
///     or a double-quoted string.
///     Its siblings are a parser that understands every Rust token;
///     the scanner needs only to skip comments and strings because the word `unsafe`
///     is looked for in code.
/// Why:
///     Documentation comments mention `unsafe` many times;
///     skipping comments keeps those mentions from counting as unsafe code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScanState = 'code' | 'lineComment' | 'blockComment' | 'string';
/// ```
#[derive(Clone, Copy, PartialEq)]
enum ScanState {
    /// Normal Rust code that is kept in the stripped text.
    Code,
    /// A `//` comment that ends at the next newline.
    LineComment,
    /// A `/* ... */` comment that ends at its closing delimiter.
    BlockComment,
    /// A double-quoted string literal whose contents are skipped.
    String,
}

/// What:
///     `code_without_comments_and_strings(source)` returns the Rust source with every
///     comment and string literal replaced by spaces,
///     keeping newlines so line structure stays visible.
/// Why:
///     The inventory test must find the `unsafe` keyword in code,
///     not the word `unsafe` inside explanations or test messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeWithoutCommentsAndStrings(source: string): string {
///   let state: ScanState = 'code';
///   // walk characters and drop comment and string bodies, preserving newlines
/// }
/// ```
fn code_without_comments_and_strings(source: &str) -> String {
    // What: `state` is the scanner's current piece of Rust syntax.
    // Why: each state decides whether the next character belongs in the result.
    let mut state = ScanState::Code;
    // What: `kept` is the stripped code built one kept character at a time.
    // Why: keeping newlines lets the caller split the result into source lines.
    let mut kept = String::new();
    // What: `characters` is the source as a peekable character iterator.
    // Why: comment openers and closers need to look one character ahead.
    let mut characters = source.chars().peekable();
    // What: `while let Some(current) = characters.next()` walks every source character.
    // Why: each character advances the small comment-and-string state machine.
    while let Some(current) = characters.next() {
        // What: match on `state` chooses what the current character means.
        // Why: only code characters are copied into `kept`.
        match state {
            ScanState::Code => {
                // What: `if current == '/'` looks for a comment's first slash.
                // Why: comments must be skipped before their words reach the test.
                if current == '/' {
                    // What: `characters.peek()` inspects the character after the slash.
                    // Why: `//` and `/*` start different comment forms.
                    match characters.peek() {
                        Some('/') => {
                            // What: consume the second slash and enter the line-comment state.
                            // Why: the rest of this line is an explanation, not code.
                            characters.next();
                            state = ScanState::LineComment;
                            continue;
                        }
                        Some('*') => {
                            // What: consume the star and enter the block-comment state.
                            // Why: the block comment's body must be skipped through its close.
                            characters.next();
                            state = ScanState::BlockComment;
                            continue;
                        }
                        _ => {}
                    }
                }
                // What: `if current == '"'` starts a string literal.
                // Why: a string's contents are data, never an unsafe keyword in code.
                if current == '"' {
                    state = ScanState::String;
                    continue;
                }
                // What: copy this code character into the result.
                // Why: identifiers and keywords such as `unsafe` and `fn` are kept.
                kept.push(current);
            }
            ScanState::LineComment => {
                // What: keep the newline that ends a line comment.
                // Why: the caller splits `kept` into lines and needs their boundaries.
                if current == '\n' {
                    kept.push(current);
                    state = ScanState::Code;
                }
            }
            ScanState::BlockComment => {
                // What: recognise the closing `*/` pair inside a block comment.
                // Why: the comment ends there and code after it must be kept again.
                if current == '*' && characters.peek() == Some(&'/') {
                    characters.next();
                    state = ScanState::Code;
                } else if current == '\n' {
                    // What: keep newlines inside a block comment.
                    // Why: code after the comment keeps its line boundaries.
                    kept.push(current);
                }
            }
            ScanState::String => {
                // What: skip an escaped character in a string literal.
                // Why: an escaped quote must not be mistaken for the closing quote.
                if current == '\\' {
                    characters.next();
                } else if current == '"' {
                    // What: a closing quote returns the scanner to code.
                    // Why: the string literal has ended and following code is read again.
                    state = ScanState::Code;
                }
            }
        }
    }
    return kept;
}

/// What:
///     `first_identifier(text)` returns the leading run of letters,
///     digits and underscores
///     of a whitespace-separated piece,
///     or an empty string when the piece starts with punctuation.
/// Why:
///     A function declaration token such as `name(` yields its name without the parenthesis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstIdentifier(text: string): string {
///   return /^[A-Za-z_][A-Za-z0-9_]*/.exec(text)?.[0] ?? '';
/// }
/// ```
fn first_identifier(text: &str) -> String {
    // What: `identifier` collects identifier characters from the start of `text`.
    // Why: only the leading name is wanted; punctuation ends it.
    let mut identifier = String::new();
    // What: `for character in text.chars()` walks the piece's characters in order.
    // Why: the run ends at the first character that cannot be in an identifier.
    for character in text.chars() {
        // What: check whether the character is a letter, digit or underscore.
        // Why: Rust identifiers use those three kinds of character here.
        if character.is_ascii_alphanumeric() || character == '_' {
            identifier.push(character);
        } else {
            return identifier;
        }
    }
    return identifier;
}

/// What:
///     `contains_word(line, word)` reports whether `line` holds `word` as a complete token.
///     Its sibling is a substring search,
///     which would also match `my_unsafe_fn`.
/// Why:
///     The scanner needs a real `unsafe` keyword,
///     not a longer identifier containing those letters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containsWord(line: string, word: string): boolean {
///   return line.split(/[^A-Za-z0-9_]+/).includes(word);
/// }
/// ```
fn contains_word(
    line: &str,
    word: &str,
) -> bool {
    // What: `return line.split(...).any(...)` splits on non-identifier characters.
    // Why: each piece is then compared whole with `word`.
    return line
        .split(|character: char| return !(character.is_ascii_alphanumeric() || character == '_'))
        .any(|piece| return piece == word);
}

/// What:
///     `unsafe_functions_in_source(relative, source, found)` records every function in
///     `source` that contains an `unsafe` token under `relative` in `found`.
///     It tracks the last `fn NAME` seen so an `unsafe` block is attributed to the
///     function that contains it.
/// Why:
///     The inventory names functions rather than line numbers,
///     so an entry is checked against the function a person can find by searching its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordUnsafeFunctions(relative: string, source: string, found: Map<string, Set<string>>): void {
///   let current: string | undefined;
///   for (const line of codeWithoutCommentsAndStrings(source).split('\n')) {
///     // remember a `fn name` declaration, and record `unsafe` lines under the current function
///   }
/// }
/// ```
fn unsafe_functions_in_source(
    relative: &str,
    source: &str,
    found: &mut BTreeMap<String, BTreeSet<String>>,
) {
    // What: `current_function` is the most recently declared function name on the file so far.
    // Why: an `unsafe` block inside a function belongs to that function in the inventory.
    let mut current_function: Option<String> = None;
    // What: `stripped` holds the source with comments and strings removed.
    // Why: scanning it avoids counting the word `unsafe` in documentation.
    let stripped = code_without_comments_and_strings(source);
    // What: `for line in stripped.lines()` walks the stripped source one line at a time.
    // Why: function declarations and unsafe keywords are both found per line.
    for line in stripped.lines() {
        // What: `let words: Vec<&str> = line.split_whitespace().collect();` splits the line on spaces.
        // Why: the declaration lookahead needs the word after `fn`.
        let words: Vec<&str> = line.split_whitespace().collect();
        // What: `for index in 0..words.len()` walks every whitespace-separated word.
        // Why: a `fn` keyword anywhere on the line may name the current function.
        for index in 0..words.len() {
            // What: `if words[index] != "fn"` skips words that are not the function keyword.
            // Why: only a `fn` word can begin a function declaration.
            if words[index] != "fn" {
                continue;
            }
            // What: `if index + 1 >= words.len()` checks that a word follows `fn`.
            // Why: a line ending in `fn` names no function.
            if index + 1 >= words.len() {
                continue;
            }
            // What: `let name = first_identifier(words[index + 1]);` takes the name from the following piece.
            // Why: declarations are written `fn name(` with the parenthesis in that same piece.
            let name = first_identifier(words[index + 1]);
            // What: `if !name.is_empty()` keeps only a real name.
            // Why: a function-pointer type such as `fn(` has no identifier after it.
            if !name.is_empty() {
                current_function = Some(name);
            }
        }
        // What: `if contains_word(line, "unsafe")` tests for the unsafe keyword in code.
        // Why: this line is one place the inventory must account for.
        if contains_word(line, "unsafe") {
            // What: `owner` is the enclosing function's name or a top-level marker.
            // Why: an entry always names a function so a reader can find it in the file.
            let owner = current_function
                .clone()
                .unwrap_or_else(|| return "<top-level>".to_string());
            // What: insert `owner` under `relative` in the sorted map.
            // Why: the result becomes one inventory entry for this file and function.
            found.entry(relative.to_string()).or_default().insert(owner);
        }
    }
}

/// What:
///     `collect_rust_files(folder, collected)` appends every `.rs` file under `folder`
///     to `collected`.
/// Why:
///     The test walks the whole package source tree instead of a hard-coded file list,
///     so a new file with unsafe code cannot escape the inventory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectRustFiles(folder: string, collected: string[]): void {
///   for (const entry of readdirSync(folder, { withFileTypes: true })) {
///     // recurse into directories and push `.rs` files
///   }
/// }
/// ```
fn collect_rust_files(
    folder: &Path,
    collected: &mut Vec<PathBuf>,
) {
    // What: `for entry in fs::read_dir(folder)` visits each child of the directory.
    // Why: the source tree has subdirectories that also hold Rust files.
    for entry in fs::read_dir(folder).expect("read source directory") {
        // What: `let path = entry.expect("read directory entry").path();` takes the child path.
        // Why: the path is needed to decide whether it is a directory or a Rust file.
        let path = entry.expect("read directory entry").path();
        // What: `if path.is_dir()` detects a subdirectory to descend into.
        // Why: source files live several folders deep.
        if path.is_dir() {
            collect_rust_files(&path, collected);
        } else if path
            .extension()
            .is_some_and(|extension| return extension == "rs")
        {
            // What: push a `.rs` file's path onto `collected`.
            // Why: the caller reads and scans every collected source file.
            collected.push(path);
        }
    }
}

/// What:
///     `flush_inventory_entry(path, names, entries, problems)` stores one finished
///     bullet's function names under its path and reports a bullet that named none.
/// Why:
///     The inventory parser closes an entry at a heading,
///     a new bullet or the end of the file;
///     one helper keeps that close action in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flushEntry(path: string | undefined, names: Set<string>): void {
///   if (path !== undefined) entries.set(path, names);
/// }
/// ```
fn flush_inventory_entry(
    path: &mut Option<String>,
    names: &mut BTreeSet<String>,
    entries: &mut BTreeMap<String, BTreeSet<String>>,
    problems: &mut Vec<String>,
) {
    // What: `let Some(finished_path) = path.take()` takes the pending path if there is one.
    // Why: a missing pending path means this boundary had no open bullet to close.
    let Some(finished_path) = path.take() else {
        return;
    };
    // What: `if names.is_empty()` reports a bullet that listed no function names.
    // Why: an inventory entry without a function cannot match an unsafe site.
    if names.is_empty() {
        problems.push(format!(
            "inventory entry for {finished_path} names no functions"
        ));
        return;
    }
    // What: move the collected names into the map under `finished_path`.
    // Why: the comparison needs all entries keyed by their source path.
    entries.insert(finished_path, std::mem::take(names));
}

/// What:
///     `documented_entries(document)` parses the bullet lists in `UNSAFE.md`.
///     Each inventory bullet starts with ``- `src/path.rs`:`` and its function names may follow on
///     the same line or on indented continuation lines.
///     It also records problems in `problems` for malformed bullets or backticked
///     `src/`,
///     `examples/` and `tools/` paths that do not exist.
/// Why:
///     The inventory is the contract this test checks against the source tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function documentedEntries(document: string, root: string): Map<string, Set<string>> {
///   // parse inventory bullets and their continuation lines, then check named paths exist
/// }
/// ```
fn documented_entries(
    document: &str,
    root: &Path,
    problems: &mut Vec<String>,
) -> BTreeMap<String, BTreeSet<String>> {
    // What: `documented` holds the parsed inventory keyed by source path.
    // Why: the function returns it for comparison with the scanned source.
    let mut documented: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // What: `in_inventory` says whether the current Markdown section holds inventory bullets.
    // Why: the Class 2 prose also has bullets, and those are not file inventories.
    let mut in_inventory = false;
    // What: `current_path` is the path of the bullet whose continuation lines are being read.
    // Why: continuation lines hold function names but do not repeat the path.
    let mut current_path: Option<String> = None;
    // What: `current_names` collects the function names of the open bullet.
    // Why: a bullet may span several lines after the Markdown fixer wraps it.
    let mut current_names: BTreeSet<String> = BTreeSet::new();
    // What: `for line in document.lines()` visits each line of `UNSAFE.md`.
    // Why: headings, bullets and continuation lines are all parsed line by line.
    for line in document.lines() {
        // What: `if line.starts_with("## ")` detects a section heading.
        // Why: a heading ends any open entry and decides whether the next bullets are inventory.
        if line.starts_with("## ") {
            flush_inventory_entry(
                &mut current_path,
                &mut current_names,
                &mut documented,
                problems,
            );
            in_inventory =
                line.starts_with("## Inventory") || line.starts_with("## Tests and test helpers");
            continue;
        }
        // What: `if !in_inventory` skips sections that are not machine-checked inventories.
        // Why: the Class 2 explanation has bullets that name operations, not files with functions.
        if !in_inventory {
            continue;
        }
        // What: `let trimmed = line.trim_start();` ignores a continuation line's leading spaces.
        // Why: the code needs to tell a blank line from a continuation's content.
        let trimmed = line.trim_start();
        // What: `if let Some(rest) = line.strip_prefix("- `")` looks for an inventory bullet.
        // Why: a bullet starts with a backticked source path.
        if let Some(rest) = line.strip_prefix("- `") {
            flush_inventory_entry(
                &mut current_path,
                &mut current_names,
                &mut documented,
                problems,
            );
            // What: `let Some(path_end) = rest.find('`')` finds the end of the backticked path.
            // Why: the path is the text between the two backticks.
            let Some(path_end) = rest.find('`') else {
                problems.push(format!("inventory bullet without a closed path: {line}"));
                continue;
            };
            // What: `let bullet_path = &rest[..path_end];` names the file this bullet documents.
            // Why: it keys the map and names the file the functions belong to.
            let bullet_path = &rest[..path_end];
            // What: `let after_path = &rest[path_end + 1..];` is the text after the path backtick.
            // Why: a colon there introduces the function list.
            let after_path = &rest[path_end + 1..];
            // What: check that the text after the path starts with the colon separator.
            // Why: a bullet that only names a file has no function list to check.
            if !after_path.trim_start().starts_with(':') {
                problems.push(format!(
                    "inventory entry for {bullet_path} names no functions"
                ));
                continue;
            }
            current_path = Some(bullet_path.to_string());
            // What: `let mut tail_parts = after_path.split('`')` walks backticked names on the bullet line.
            // Why: short bullets keep their names on the same line after the colon.
            let mut tail_parts = after_path.split('`');
            tail_parts.next();
            // What: `while let Some(token) = tail_parts.next()` reads one backticked name and skips its closing delimiter.
            // Why: every second piece of a backtick split is inside backticks.
            while let Some(token) = tail_parts.next() {
                tail_parts.next();
                let function_name = token.trim();
                if !function_name.is_empty() {
                    current_names.insert(function_name.to_string());
                }
            }
        } else if line.starts_with("  ") && !trimmed.is_empty() {
            // What: `if current_path.is_none()` skips a continuation that follows no open bullet.
            // Why: stray indented prose must not become a function name.
            if current_path.is_none() {
                continue;
            }
            // What: `let mut parts = line.split('`')` walks backticked names on a continuation line.
            // Why: the Markdown fixer wraps each long bullet's names onto indented lines.
            let mut parts = line.split('`');
            parts.next();
            while let Some(token) = parts.next() {
                parts.next();
                let function_name = token.trim();
                if !function_name.is_empty() {
                    current_names.insert(function_name.to_string());
                }
            }
        } else if trimmed.is_empty() || !line.starts_with("- ") {
            // What: close the open entry at a blank line or ordinary prose.
            // Why: the next bullet must not add names to the previous path.
            flush_inventory_entry(
                &mut current_path,
                &mut current_names,
                &mut documented,
                problems,
            );
        }
    }
    flush_inventory_entry(
        &mut current_path,
        &mut current_names,
        &mut documented,
        problems,
    );
    // What: check every parsed entry for a `src/` path and identifier names.
    // Why: an entry with stray prose cannot name a real unsafe function.
    for (entry_path, entry_names) in &documented {
        if !entry_path.starts_with("src/") {
            problems.push(format!(
                "inventory entry names an invalid path: {entry_path}"
            ));
        }
        for entry_name in entry_names {
            let valid_name = entry_name
                .chars()
                .all(|character| return character.is_ascii_alphanumeric() || character == '_');
            if !valid_name {
                problems.push(format!(
                    "inventory entry names an invalid function: {entry_path} {entry_name}"
                ));
            }
        }
    }
    // What: `for token in document.split('`').skip(1).step_by(2)` visits every backticked span.
    // Why: stale file paths can also sit in prose, not only in the inventory bullets.
    let mut parts = document.split('`');
    parts.next();
    // What: `while let Some(token) = parts.next()` reads a backticked span and skips the next delimiter.
    // Why: every second piece of a backtick split is inside backticks.
    while let Some(token) = parts.next() {
        parts.next();
        // What: check whether the token names a path under `src/`, `examples/` or `tools/`.
        // Why: those are the kinds of files the old inventory kept after removal.
        let is_file_path = token.starts_with("src/")
            || token.starts_with("examples/")
            || token.starts_with("tools/");
        if !is_file_path || token.contains("::") {
            continue;
        }
        // What: `let checked = token.trim_end_matches('/');` removes a directory's trailing slash.
        // Why: `Path::exists` works with either form, and the message names the path as written.
        let checked = token.trim_end_matches('/');
        if !root.join(checked).exists() {
            problems.push(format!(
                "UNSAFE.md names a path that does not exist: {token}"
            ));
        }
    }
    return documented;
}

/// What:
///     `unsafe_inventory_matches_the_source` checks `UNSAFE.md` against the package's
///     Rust sources in both directions:
///     every function with an `unsafe` token in code has an entry,
///     and every entry names a function that contains an `unsafe` token.
/// Why:
///     This is the guard that keeps the safety inventory from drifting stale again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('safe inventory matches the source', () => {
///   // scan src and compare with parsed UNSAFE.md entries
/// });
/// ```
#[test]
fn unsafe_inventory_matches_the_source() {
    // What: `root` is the package folder that holds `UNSAFE.md` and `src`.
    // Why: `CARGO_MANIFEST_DIR` tells the test where the package lives.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // What: `document` is the text of `UNSAFE.md`.
    // Why: the test parses its inventory entries and path mentions.
    let document = fs::read_to_string(root.join("UNSAFE.md")).expect("read UNSAFE.md");
    // What: `problems` collects mismatches so one test run reports all of them.
    // Why: a single stale entry should not hide another missing one.
    let mut problems: Vec<String> = Vec::new();
    // What: `documented` is the parsed inventory map.
    // Why: it is one side of the bidirectional comparison.
    let documented = documented_entries(&document, root, &mut problems);
    // What: `files` holds every `.rs` file path under `src`.
    // Why: the scanner reads those files to find unsafe code.
    let mut files: Vec<PathBuf> = Vec::new();
    collect_rust_files(&root.join("src"), &mut files);
    // What: `found` holds the scanned functions keyed by package-relative path.
    // Why: it is the other side of the comparison.
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // What: `for file in files` visits every Rust source file in sorted walk order.
    // Why: each file contributes its unsafe functions to `found`.
    for file in files {
        // What: `let relative = file.strip_prefix(root).expect(...).to_string_lossy().replace('\\', "/");`
        //     makes a slash-separated path like `src/lib.rs`.
        // Why: the inventory writes paths with forward slashes from the package root.
        let relative = file
            .strip_prefix(root)
            .expect("source file under package root")
            .to_string_lossy()
            .replace('\\', "/");
        // What: `let source = fs::read_to_string(&file).expect("read source file");`
        //     reads the file's text.
        // Why: the scanner works on source text.
        let source = fs::read_to_string(&file).expect("read source file");
        unsafe_functions_in_source(&relative, &source, &mut found);
    }
    // What: `for (path, functions) in &found` visits every scanned unsafe function set.
    // Why: each must appear in the documented inventory.
    for (path, functions) in &found {
        // What: `let listed = documented.get(path);` looks up the file's inventory names.
        // Why: a missing file entry leaves every function in it missing.
        let listed = documented.get(path);
        // What: `for function in functions` visits each unsafe function in the file.
        // Why: each function is one inventory requirement.
        for function in functions {
            // What: `if listed.is_none_or(|names| return !names.contains(function))`
            //     reports a function the document does not name.
            // Why: this is the `unsafe` without an entry direction.
            if listed.is_none_or(|names| return !names.contains(function)) {
                problems.push(format!("unsafe without an entry: {path} {function}"));
            }
        }
    }
    // What: `for (path, functions) in &documented` visits every documented inventory entry.
    // Why: each entry must name an unsafe function in scanned source.
    for (path, functions) in &documented {
        // What: `let actual = found.get(path);` looks up the scanned names for the file.
        // Why: a missing file means all of its entries are stale.
        let actual = found.get(path);
        // What: `for function in functions` visits each documented function name.
        // Why: each is one entry that must have backing unsafe code.
        for function in functions {
            // What: `if actual.is_none_or(|names| return !names.contains(function))`
            //     reports an entry without a matching unsafe function.
            // Why: this is the entry without `unsafe` direction.
            if actual.is_none_or(|names| return !names.contains(function)) {
                problems.push(format!("entry without unsafe: {path} {function}"));
            }
        }
    }
    // What: `assert!(problems.is_empty(), ...)` fails the test with every problem joined.
    // Why: all mismatches are reported at once so one run can guide the whole update.
    assert!(
        problems.is_empty(),
        "UNSAFE.md does not match the source:\n{}",
        problems.join("\n")
    );
}
