//! What:
//!  The format and Clippy checks one try runs for each Rust package a changed file belongs to.
//! Why:
//!  GitHub's Rust lint job runs each crate's `format.rust.check` and `lint.clippy` targets,
//!  and a try that checks only the wrapper misses findings in the library and test packages it touches.

/// Import the Git questions a `BUILD` file of the named commit is read through.
use crate::rented_commit_git_query::{
    GitQueries,
    GitQueryOutcome,
};
/// Import the sorted maps and sets of target names and commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const targets = new Map<string, BuildTarget>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// The wrapper package folder a try always checks itself.
pub const WRAPPER_PACKAGE: &str = "package/git-policy/cli";
/// The file one package declares its Pants targets in.
const BUILD_FILE: &str = "BUILD";
/// The runnable of a target that runs Cargo.
const CARGO_RUNNABLE: &str = "//:cargo";
/// The Clippy target GitHub's Rust lint job runs first.
const CLIPPY_TARGET: &str = "lint.clippy";
/// The target GitHub's Rust lint job runs where a crate declares no `lint.clippy`.
const TYPES_TARGET: &str = "lint.types";
/// The Cargo subcommand that checks Clippy findings.
const CLIPPY_COMMAND: &str = "clippy";

/// One package's check commands for a try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageCheck = { package: string; clippyCommands: string[][] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCheck {
    /// The package folder from the repository root.
    pub package: String,
    /// Each cargo argument list one Clippy run gets.
    pub clippy_commands: Vec<Vec<String>>,
}

/// One Pants target as far as the Rust lint job reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildTarget = { runnable: string; args: string[]; dependencies: string[] };
/// ```
struct BuildTarget {
    /// What runs the target,
    /// or an empty string.
    runnable: String,
    /// The words the runnable is given.
    args: Vec<String>,
    /// The addresses the target runs after.
    dependencies: Vec<String>,
}

/// Read the checks of the named packages from their `BUILD` files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageChecksOf(root: string, packages: string[]): PackageCheck[] | Error
/// ```
pub fn package_checks_of<G: GitQueries + ?Sized>(
    git: &G,
    worktree_root: &str,
    commit: &str,
    packages: &[String],
) -> Result<Vec<PackageCheck>, String> {
    // What: the check plans in the order asked.
    // Why:  the guest script runs them in one stable order.
    let mut checks: Vec<PackageCheck> = Vec::new();
    for package in packages {
        checks.push(package_check_of(
            git,
            worktree_root,
            commit,
            package.as_str(),
        )?);
    }
    // In TS: `return checks;`
    return Ok(checks);
}

/// Read the check plan of one package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageCheckOf(root: string, package: string): PackageCheck | Error
/// ```
fn package_check_of<G: GitQueries + ?Sized>(
    git: &G,
    worktree_root: &str,
    commit: &str,
    package: &str,
) -> Result<PackageCheck, String> {
    // What: the package BUILD file in the tested commit.
    // Why:  its lint targets name the Clippy commands.
    let spec: String = format!("{commit}:{package}/{BUILD_FILE}");
    let outcome: GitQueryOutcome = git.query(worktree_root, &["show", spec.as_str()]);
    if outcome.status != 0 {
        return Err(format!(
            "could not read the BUILD file of {package} at {spec}: git show exited {}",
            outcome.status
        ));
    }
    let text: String = outcome.stdout;
    // What: the target records keyed by name.
    // Why:  dependencies name other targets of the same file.
    let targets: BTreeMap<String, BuildTarget> = build_targets_of(text.as_str());
    // What: the cargo Clippy commands the package's lint target runs.
    // Why:  each command lists its own Cargo options.
    let clippy_commands: Vec<Vec<String>> = clippy_commands_of(&targets, package)?;
    // In TS: `return { package, clippyCommands };`
    return Ok(PackageCheck {
        package: package.to_owned(),
        clippy_commands,
    });
}

/// The cargo Clippy commands one package's lint target runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clippyCommandsOf(targets: Map<string, BuildTarget>, package: string): string[][] | Error
/// ```
fn clippy_commands_of(
    targets: &BTreeMap<String, BuildTarget>,
    package: &str,
) -> Result<Vec<Vec<String>>, String> {
    // What: the target GitHub's Rust lint job runs for Clippy.
    // Why:  `lint.clippy` wins over a `lint.types` that also runs Clippy.
    let mut lint_targets: Vec<&str> = Vec::new();
    if targets.contains_key(CLIPPY_TARGET) {
        lint_targets.push(CLIPPY_TARGET);
    } else if targets.contains_key(TYPES_TARGET)
        && any_clippy_command(cargo_commands_of(targets, TYPES_TARGET).as_slice())
    {
        lint_targets.push(TYPES_TARGET);
    }
    // What: every cargo Clippy command of those targets.
    // Why:  a package's lint target may run more than one Clippy command.
    let mut clippy_commands: Vec<Vec<String>> = Vec::new();
    for lint_target in lint_targets {
        for args in cargo_commands_of(targets, lint_target) {
            if is_clippy_command(args.as_slice()) {
                clippy_commands.push(args);
            }
        }
    }
    if clippy_commands.is_empty() {
        return Err(format!(
            "{package} declares no lint.clippy target and no lint.types target that runs Clippy"
        ));
    }
    return Ok(clippy_commands);
}

/// Whether one cargo argument list runs Clippy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isClippy = (args: string[]) => args[0] === 'clippy';
/// ```
fn is_clippy_command(args: &[String]) -> bool {
    return matches!(args.first().map(String::as_str), Some(CLIPPY_COMMAND));
}

/// Whether any cargo argument list of one package runs Clippy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anyClippy = (commands: string[][]) => commands.some(isClippy);
/// ```
fn any_clippy_command(commands: &[Vec<String>]) -> bool {
    for args in commands {
        if is_clippy_command(args.as_slice()) {
            return true;
        }
    }
    return false;
}

/// Every cargo command a target and its local dependencies run,
/// in the order that runs dependencies first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoCommandsOf(targets: Map<string, BuildTarget>, name: string): string[][]
/// ```
fn cargo_commands_of(
    targets: &BTreeMap<String, BuildTarget>,
    name: &str,
) -> Vec<Vec<String>> {
    // What: the cargo argument lists found, dependency first.
    // Why:  a step that depends on another runs after it.
    let mut commands: Vec<Vec<String>> = Vec::new();
    // What: the target names already expanded.
    // Why:  a dependency shared by two steps runs once.
    let mut seen: BTreeSet<String> = BTreeSet::new();
    // What: the targets still to expand, each with whether its command is due.
    // Why:  a dependency's command is collected before its dependent's.
    let mut pending: Vec<(String, bool)> = vec![(name.to_owned(), false)];
    while let Some((current, due)) = pending.pop() {
        if due {
            if let Some(cargo_target) = targets.get(current.as_str())
                && cargo_target.runnable == CARGO_RUNNABLE
            {
                commands.push(cargo_target.args.clone());
            }
            continue;
        }
        if !seen.insert(current.clone()) {
            continue;
        }
        let Some(target) = targets.get(current.as_str()) else {
            continue;
        };
        pending.push((current.clone(), true));
        // What: the local target dependencies in written order.
        // Why:  an address from another package names no target of this file.
        let mut local_dependencies: Vec<&String> = Vec::new();
        for dependency in &target.dependencies {
            if dependency.starts_with(':') {
                local_dependencies.push(dependency);
            }
        }
        for local_dependency in local_dependencies.iter().rev() {
            pending.push((local_dependency[1..].to_owned(), false));
        }
    }
    return commands;
}

/// Every named target of one `BUILD` file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildTargetsOf(text: string): Map<string, BuildTarget>
/// ```
fn build_targets_of(text: &str) -> BTreeMap<String, BuildTarget> {
    // What: the byte offset of each target's opening word.
    // Why:  each target's own text runs to the next target's start.
    let starts: Vec<usize> = target_start_offsets(text);
    // What: the targets read so far, keyed by name.
    // Why:  a dependency names its target by that name.
    let mut targets: BTreeMap<String, BuildTarget> = BTreeMap::new();
    for (position, start) in starts.iter().enumerate() {
        // What: where this target's text ends.
        // Why:  a target's arguments belong to it alone.
        let end: usize = match starts.get(position + 1) {
            Some(next) => *next,
            None => text.len(),
        };
        // What: one target's text.
        // Why:  its fields are read from that slice.
        let block: &str = &text[*start..end];
        // What: the target's name, when it declares one.
        // Why:  an unnamed helper block is not a target.
        let Some(name) = word_argument_of(block, "name") else {
            continue;
        };
        // What: what runs the target, or nothing when it declares none.
        // Why:  only the cargo runnable's arguments are checked.
        let runnable: String = word_argument_of(block, "runnable").unwrap_or_default();
        // What: the words the runnable is given.
        // Why:  a cargo target's words are the command GitHub runs.
        let args: Vec<String> = quoted_list_of(block, "args");
        // What: the targets this target runs after.
        // Why:  a compound lint target names its cargo steps this way.
        let dependencies: Vec<String> = quoted_list_of(block, "execution_dependencies");
        targets.insert(
            name,
            BuildTarget {
                runnable,
                args,
                dependencies,
            },
        );
    }
    return targets;
}

/// The byte offsets where top-level target calls open in one `BUILD` file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targetStartOffsetsOf = (text: string) => [...text.matchAll(/^[A-Za-z_]\w*\(/gmu)].map((found) => found.index);
/// ```
fn target_start_offsets(text: &str) -> Vec<usize> {
    // What: the offsets of each target line.
    // Why:  each target starts with a word and an opening parenthesis at column zero.
    let mut starts: Vec<usize> = Vec::new();
    // What: the byte offset of the line being read.
    // Why:  the file is sliced at those offsets.
    let mut offset: usize = 0;
    for line in text.split_inclusive('\n') {
        if target_line_starts(line) {
            starts.push(offset);
        }
        offset += line.len();
    }
    return starts;
}

/// Whether one line opens a target call at column zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targetLineStarts = (line: string) => /^[A-Za-z_]\w*\(/.test(line);
/// ```
fn target_line_starts(line: &str) -> bool {
    // What: the line's bytes.
    // Why:  an ASCII identifier opens every generated target.
    let bytes: &[u8] = line.as_bytes();
    let Some(first) = bytes.first() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || *first == b'_') {
        return false;
    }
    // What: where the identifier ends.
    // Why:  the opening parenthesis must follow it at once.
    let mut index: usize = 1;
    while index < bytes.len() && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_') {
        index += 1;
    }
    return index < bytes.len() && bytes[index] == b'(';
}

/// The quoted text after one `word="` argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordArgumentOf(block: string, argument: string): string | undefined
/// ```
fn word_argument_of(
    block: &str,
    argument: &str,
) -> Option<String> {
    // What: the text that opens the argument's quoted value.
    // Why:  the value runs to its closing quote.
    let opening: String = format!("{argument}=\"");
    let at: usize = block.find(opening.as_str())?;
    let rest: &str = &block[at + opening.len()..];
    let close: usize = rest.find('"')?;
    return Some(rest[..close].to_owned());
}

/// The quoted words inside one `argument=[...]` list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotedListOf(block: string, argument: string): string[]
/// ```
fn quoted_list_of(
    block: &str,
    argument: &str,
) -> Vec<String> {
    // What: the text that opens the argument's list.
    // Why:  the list's words run to its closing bracket.
    let opening: String = format!("{argument}=[");
    let Some(at) = block.find(opening.as_str()) else {
        return Vec::new();
    };
    let rest: &str = &block[at + opening.len()..];
    let Some(list_text) = list_body_of(rest) else {
        return Vec::new();
    };
    return quoted_words_in(list_text);
}

/// The text inside a bracket list,
/// before its unquoted closing bracket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listBodyOf(text: string): string | undefined
/// ```
fn list_body_of(text: &str) -> Option<&str> {
    // What: the bytes walked through, with whether a quoted word stands open.
    // Why:  a bracket inside a quoted word does not end the list.
    let bytes: &[u8] = text.as_bytes();
    let mut index: usize = 0;
    let mut in_string: bool = false;
    let mut escaped: bool = false;
    while index < bytes.len() {
        let byte: u8 = bytes[index];
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
        } else if byte == b'"' {
            in_string = true;
        } else if byte == b']' {
            return Some(&text[..index]);
        }
        index += 1;
    }
    return None;
}

/// Every double-quoted word of one list text,
/// with simple escapes read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotedWordsIn(text: string): string[]
/// ```
fn quoted_words_in(text: &str) -> Vec<String> {
    // What: the words found so far.
    // Why:  the caller gets them in written order.
    let mut words: Vec<String> = Vec::new();
    // What: the remaining characters.
    // Why:  each quoted word is read between two quote marks.
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character != '"' {
            continue;
        }
        let mut word: String = String::new();
        while let Some(inner) = characters.next() {
            if inner == '"' {
                break;
            }
            if inner == '\\' {
                if let Some(escaped) = characters.next() {
                    match escaped {
                        'n' => word.push('\n'),
                        't' => word.push('\t'),
                        other => word.push(other),
                    }
                }
                continue;
            }
            word.push(inner);
        }
        words.push(word);
    }
    return words;
}
