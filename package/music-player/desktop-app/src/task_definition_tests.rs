//! Tests of this package's task definitions:
//! the `mise.toml` environment mirrored into `task.ts`,
//! and the screenshot task's window sizing.
//! Why:
//! the mise-free task runner reads `task.ts`,
//! while the package's environment and task arguments live in `mise.toml`,
//! and a mirror that drops either breaks a sanctioned task path.

/// What:
/// `use std::collections::BTreeMap;` brings the ordered map of environment names to values.
/// Why:
/// a `BTreeMap` sorts names so a mismatch prints in a stable order;
/// the sibling `HashMap` has no order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected: Map<string, string> = new Map();
/// ```
use std::collections::BTreeMap;
/// What:
/// `use std::path::PathBuf;` brings the owned filesystem path type.
/// Why:
/// the test reads files beside `Cargo.toml`,
/// and `PathBuf` owns the joined path while `&Path` would only borrow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path: string = join(packageDirectory, name);
/// ```
use std::path::PathBuf;

/// What:
/// `package_file` reads one text file beside this package's `Cargo.toml`.
/// Why:
/// the tests compare the package's own configuration files with each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageFile(name: string): string { return readFileSync(join(packageDirectory, name), 'utf8'); }
/// ```
fn package_file(name: &str) -> String {
    let path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name);
    let text: String = std::fs::read_to_string(&path)
        .expect("a package configuration file should be readable");
    return text;
}

/// What:
/// `mise_environment` reads the flat `[env]` table of `mise.toml` as name-value pairs.
/// Why:
/// the task mirror must carry every package environment entry mise applies to every task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function miseEnvironment(): Map<string, string> { /* read [env] lines until the next table */ }
/// ```
fn mise_environment() -> BTreeMap<String, String> {
    let source: String = package_file("mise.toml");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let mut inside_env: bool = false;
    for line in source.lines() {
        let trimmed: &str = line.trim();
        if trimmed.starts_with('[') {
            if inside_env {
                break;
            }
            inside_env = trimmed == "[env]";
            continue;
        }
        if !inside_env || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        let name: &str = key.trim();
        let text: &str = value.trim().trim_matches('"');
        environment.insert(name.to_string(), text.to_string());
    }
    return environment;
}

/// What:
/// `task_blocks` splits `task.ts` into each task's name and its physical lines.
/// Why:
/// a test can then check one task's declaration without matching a property name elsewhere in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function taskBlocks(source: string): Array<[string, string[]]> { /* collect lines between each `"name": {` and `},` */ }
/// ```
fn task_blocks(source: &str) -> Vec<(String, Vec<String>)> {
    let mut blocks: Vec<(String, Vec<String>)> = Vec::new();
    let mut current: Option<(String, Vec<String>)> = None;
    for line in source.lines() {
        if let Some(rest) = line.strip_prefix("  ")
            && name_is_quoted(rest)
            && let Some(name) = rest.strip_suffix(": {")
        {
            let task_name: String = name.trim_matches('"').to_string();
            current = Some((task_name, Vec::new()));
            continue;
        }
        if line == "  }," {
            if let Some((name, lines)) = current.take() {
                blocks.push((name, lines));
            }
            continue;
        }
        if let Some((_, lines)) = &mut current {
            lines.push(line.to_string());
        }
    }
    return blocks;
}

/// What:
/// `name_is_quoted` reports whether a task header's `name: {` part starts with a quote.
/// Why:
/// only `"task-name": {` lines open a task entry;
/// a nested object inside a run body has no such quoted key at this indent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameIsQuoted = (header: string): boolean => header.startsWith('"');
/// ```
fn name_is_quoted(header: &str) -> bool {
    return header.starts_with('"');
}

/// What:
/// `task_environment` reads the `env` object of one task block.
/// Why:
/// a missing `env` field is the defect this test guards,
/// and `None` distinguishes it from an empty map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function taskEnvironment(block: string[]): Map<string, string> | undefined { /* read the env: {...}, line */ }
/// ```
fn task_environment(block: &[String]) -> Option<BTreeMap<String, String>> {
    for line in block {
        let trimmed: &str = line.trim();
        let Some(rest) = trimmed.strip_prefix("env:") else {
            continue;
        };
        let value: &str = rest.trim();
        let inner: &str = value.strip_prefix('{')?.strip_suffix("},")?;
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        for entry in inner.split(',') {
            let item: &str = entry.trim();
            if item.is_empty() {
                continue;
            }
            let (key, text) = item.split_once(':')?;
            environment.insert(
                key.trim().trim_matches('"').to_string(),
                text.trim().trim_matches('"').to_string(),
            );
        }
        return Some(environment);
    }
    return None;
}

/// What:
/// `mise_task_block` returns the text of one `[tasks.<name>]` section of `mise.toml`.
/// Why:
/// the screenshot task's body can be checked without reading the rest of the task file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function miseTaskBlock(source: string, name: string): string { /* slice from its header to the next header */ }
/// ```
fn mise_task_block(source: &str, name: &str) -> String {
    let header: String = format!("[tasks.{name}]");
    let start: usize = source
        .find(&header)
        .expect("the task section should exist in mise.toml");
    let rest: &str = &source[start..];
    let end: usize = rest[1..]
        .find("\n[")
        .map_or(rest.len(), |offset| return offset + 1);
    return rest[..end].to_string();
}

/// What:
/// `task_block` finds one task in the parsed `task.ts` list.
/// Why:
/// the screenshot test checks both the mise task and its task-run mirror.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function taskBlock(blocks: Array<[string, string[]]>, name: string): string[] { return blocks.find(([n]) => n === name)![1]; }
/// ```
fn task_block<'blocks>(
    blocks: &'blocks [(String, Vec<String>)],
    name: &str,
) -> &'blocks [String] {
    let found: Option<&(String, Vec<String>)> =
        blocks.iter().find(|(task_name, _)| return task_name == name);
    return found
        .expect("the named task should exist in task.ts")
        .1
        .as_slice();
}

/// What:
/// The task-run mirror carries every package `[env]` entry on every task.
/// Why:
/// `task-run` applies no package `mise.toml` environment,
/// so a task like `lint:slint` failed with `Cannot access id 'SlintInternal'` there (issue 3646).
#[test]
fn the_task_file_carries_every_package_environment_entry() {
    let expected: BTreeMap<String, String> = mise_environment();
    assert!(
        !expected.is_empty(),
        "mise.toml [env] should declare at least one entry"
    );
    assert_eq!(
        expected
            .get("SLINT_ENABLE_EXPERIMENTAL_FEATURES")
            .map(String::as_str),
        Some("internal-types"),
        "the package enables Slint's internal types"
    );
    let task_source: String = package_file("task.ts");
    let blocks: Vec<(String, Vec<String>)> = task_blocks(&task_source);
    assert!(
        blocks.len() >= 20,
        "the scan should reach the package's task entries, found {}",
        blocks.len()
    );
    let mut missing: Vec<String> = Vec::new();
    let mut mismatched: Vec<String> = Vec::new();
    for (name, lines) in &blocks {
        match task_environment(lines) {
            None => missing.push(name.clone()),
            Some(actual) if actual != expected => {
                mismatched.push(format!("{name}: {actual:?}"));
            }
            Some(_) => {}
        }
    }
    assert!(
        missing.is_empty(),
        "tasks with no env field: {missing:?}"
    );
    assert!(
        mismatched.is_empty(),
        "tasks whose env differs from mise.toml [env]: {mismatched:?}"
    );
}

/// What:
/// The mcp task builds its container fallback with `cargo-zigbuild` for glibc 2.39 and runs the binary at that path,
/// in both `mise.toml` and its task-run mirror `task.ts`.
/// Why:
/// Building in the CachyOS container with plain `cargo build` gives a binary that dies with `GLIBC_2.44` on an older host,
/// though the task runs the built binary on the host (issue 2963).
#[test]
fn the_mcp_task_builds_its_container_fallback_for_glibc_2_39_in_both_task_files() {
    let mise_source: String = package_file("mise.toml");
    let mise_block: String = mise_task_block(&mise_source, "mcp");
    let task_source: String = package_file("task.ts");
    let blocks: Vec<(String, Vec<String>)> = task_blocks(&task_source);
    let task_text: String = task_block(&blocks, "mcp").join("\n");
    for (label, text) in [
        ("mise.toml", mise_block.as_str()),
        ("task.ts", task_text.as_str()),
    ] {
        assert!(
            text.contains("zigbuild"),
            "{label} mcp task should build with cargo-zigbuild in the container"
        );
        assert!(
            text.contains("x86_64-unknown-linux-gnu.2.39"),
            "{label} mcp task should target glibc 2.39"
        );
        assert!(
            text.contains("slint/mcp"),
            "{label} mcp task should keep the slint/mcp feature"
        );
        assert!(
            text.contains("target/x86_64-unknown-linux-gnu/debug/music-player"),
            "{label} mcp task should run the binary zigbuild writes"
        );
    }
}

/// What:
/// The screenshot task hands a custom size to `slint-viewer --size` instead of rewriting window markup.
/// Why:
/// the old body replaced `preferred-width` and `preferred-height` in `ui/app.slint`,
/// which has neither,
/// so both are checked on the mise task and its task-run mirror (issue 5196).
#[test]
fn the_screenshot_task_sizes_the_viewer_without_rewriting_markup() {
    let mise_source: String = package_file("mise.toml");
    let mise_block: String = mise_task_block(&mise_source, "screenshot");
    let task_source: String = package_file("task.ts");
    let blocks: Vec<(String, Vec<String>)> = task_blocks(&task_source);
    let task_text: String = task_block(&blocks, "screenshot").join("\n");
    for (label, text) in [
        ("mise.toml", mise_block.as_str()),
        ("task.ts", task_text.as_str()),
    ] {
        assert!(
            text.contains("'--size'"),
            "{label} screenshot task should pass slint-viewer --size"
        );
        assert!(
            text.contains("ui/app.slint"),
            "{label} screenshot task should render ui/app.slint"
        );
        assert!(
            !text.contains("preferred-width") && !text.contains("preferred-height"),
            "{label} screenshot task should not depend on markup anchor lines"
        );
        assert!(
            !text.contains("readFileSync") && !text.contains("writeFileSync"),
            "{label} screenshot task should not rewrite a derived markup file"
        );
    }
}
