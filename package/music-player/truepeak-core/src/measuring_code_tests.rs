//! Unit tests of the canonical measuring-source hash and its source list.

use super::*;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

static SCRATCH_SEQ: AtomicU64 = AtomicU64::new(0);

// A unique disposable directory under the crate's test scratch root.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(label: &str) -> ScratchDir {
        let seq = SCRATCH_SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let dir =
            crate::test_scratch::scratch_root().join(format!("measuring-code-{label}-{pid}-{seq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("make scratch dir");
        return ScratchDir(dir);
    }

    fn path(&self) -> &Path {
        return &self.0;
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// Copy only the listed sources below `root` into `dest`, omitting any Git metadata.
fn copy_measuring_sources(
    root: &Path,
    dest: &Path,
) {
    for relative in MEASURING_SOURCES {
        let from = root.join(relative);
        let to = dest.join(relative);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).expect("make source parent");
        }
        fs::copy(&from, &to).expect("copy measuring source");
    }
}

fn crate_root() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

// A copied tree gives the same identity without Git metadata and in another folder.
#[test]
fn same_sources_in_another_folder_and_without_git_give_same_id() {
    let root = crate_root();
    let original = measuring_code_id(&root);
    let first = ScratchDir::new("copy-one");
    let second = ScratchDir::new("copy-two");
    copy_measuring_sources(&root, first.path());
    copy_measuring_sources(&root, second.path());
    assert_eq!(measuring_code_id(first.path()), original);
    assert_eq!(measuring_code_id(second.path()), original);
}

// Changing a code line changes the identity; changing a comment or line endings does not.
#[test]
fn changed_code_line_changes_id_and_changed_comment_does_not() {
    let root = crate_root();
    let base = measuring_code_id(&root);

    let comment_dir = ScratchDir::new("comment");
    copy_measuring_sources(&root, comment_dir.path());
    let meter_path = comment_dir.path().join("src/meter.rs");
    let meter_text = fs::read_to_string(&meter_path).expect("read meter copy");
    let commented = format!("// an invented new comment\n{meter_text}\n// another comment\n");
    fs::write(&meter_path, commented).expect("write comment edit");
    assert_eq!(measuring_code_id(comment_dir.path()), base);

    let crlf_dir = ScratchDir::new("crlf");
    copy_measuring_sources(&root, crlf_dir.path());
    for relative in MEASURING_SOURCES {
        let path = crlf_dir.path().join(relative);
        let text = fs::read_to_string(&path).expect("read source for crlf");
        let crlf = text.replace("\r\n", "\n").replace('\n', "\r\n");
        fs::write(&path, crlf).expect("write crlf source");
    }
    assert_eq!(measuring_code_id(crlf_dir.path()), base);

    let code_dir = ScratchDir::new("code");
    copy_measuring_sources(&root, code_dir.path());
    let changed_meter = code_dir.path().join("src/meter.rs");
    let text = fs::read_to_string(&changed_meter).expect("read meter for code edit");
    let changed = text.replacen("return self.largest;", "return self.largest + 0.0;", 1);
    assert_ne!(changed, text, "the meter copy contains the edited line");
    fs::write(&changed_meter, changed).expect("write code edit");
    assert_ne!(measuring_code_id(code_dir.path()), base);
}

// Collect the identifiers and punctuation tokens of canonical Rust code.
fn tokens_of(source: &str) -> Vec<String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens: Vec<String> = Vec::new();
    let mut index: usize = 0;
    while index < chars.len() {
        let current = chars[index];
        if current.is_whitespace() {
            index += 1;
            continue;
        }
        if current == '"' {
            let mut token = String::from("\"");
            index += 1;
            while index < chars.len() {
                let ch = chars[index];
                token.push(ch);
                index += 1;
                if ch == '\\' && index < chars.len() {
                    token.push(chars[index]);
                    index += 1;
                } else if ch == '"' {
                    break;
                }
            }
            tokens.push(token);
            continue;
        }
        if current.is_alphabetic() || current == '_' {
            let start = index;
            index += 1;
            while index < chars.len() && (chars[index].is_alphanumeric() || chars[index] == '_') {
                index += 1;
            }
            tokens.push(chars[start..index].iter().collect());
            continue;
        }
        tokens.push(current.to_string());
        index += 1;
    }
    return tokens;
}

// Resolve one module name to its source file relative to the crate root.
fn module_path_for(
    current: &str,
    module: &str,
    is_child: bool,
) -> Option<String> {
    let root = crate_root();
    if is_child {
        let without_ext = current.strip_suffix(".rs")?;
        let plain = format!("{without_ext}/{module}.rs");
        if root.join(&plain).exists() {
            return Some(plain);
        }
        let nested = format!("{without_ext}/{module}/mod.rs");
        if root.join(&nested).exists() {
            return Some(nested);
        }
    } else {
        let plain = format!("src/{module}.rs");
        if root.join(&plain).exists() {
            return Some(plain);
        }
        let nested = format!("src/{module}/mod.rs");
        if root.join(&nested).exists() {
            return Some(nested);
        }
    }
    return None;
}

// Collect every crate module a measuring source references or declares as a child.
fn referenced_modules(relative: &str) -> Vec<String> {
    let source = fs::read_to_string(crate_root().join(relative)).expect("read measuring source");
    let canonical = canonicalize_rust_source(&source);
    let tokens = tokens_of(&canonical);
    let mut modules: Vec<String> = Vec::new();
    let mut index: usize = 0;
    while index < tokens.len() {
        if tokens[index] == "mod" && index + 2 < tokens.len() && tokens[index + 2] == ";" {
            let name = &tokens[index + 1];
            if name != "tests"
                && let Some(path) = module_path_for(relative, name, true)
            {
                modules.push(path);
            }
        }
        if tokens[index] == "crate"
            && index + 3 < tokens.len()
            && tokens[index + 1] == ":"
            && tokens[index + 2] == ":"
        {
            let name = &tokens[index + 3];
            if let Some(path) = module_path_for(relative, name, false) {
                modules.push(path);
            }
        }
        index += 1;
    }
    return modules;
}

// Every module referenced by the measuring list is itself in the list, so a new measuring file cannot be omitted.
#[test]
fn measuring_sources_include_every_module_the_code_references() {
    let listed: BTreeSet<String> = MEASURING_SOURCES
        .iter()
        .map(|p| return (*p).to_string())
        .collect();
    let mut referenced: BTreeSet<String> = BTreeSet::new();
    for relative in MEASURING_SOURCES {
        assert!(
            crate_root().join(relative).exists(),
            "listed source {relative} exists"
        );
        assert!(
            !relative.contains("test"),
            "listed measuring source {relative} is production code"
        );
        for module in referenced_modules(relative) {
            if !listed.contains(&module) {
                referenced.insert(module);
            }
        }
    }
    assert!(
        referenced.is_empty(),
        "measuring code references modules absent from MEASURING_SOURCES: {referenced:?}"
    );
}
