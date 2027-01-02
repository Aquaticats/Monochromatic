//! What:
//!     Folds a worktree's branch or folder into words and drops its branch kind,
//!     package scope and small words.
//! Why:
//!     A machine name should say what the work is,
//!     not which kind of change it is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/run-commit-name-thinning.ts
//! ```

/// Import the path type whose last part is the folder's own name.
use std::path::Path;

/// Import the folder's word helper and prefix normaliser.
use super::words::{
    normalise_run_commit_prefix,
    words_of,
};

/// Branch kinds that say nothing about the work.
const BRANCH_KIND_WORDS: [&str; 11] = [
    "build", "chore", "ci", "docs", "feat", "feature", "fix", "perf", "refactor", "style", "test",
];

/// Small words that say nothing about the work.
const SMALL_WORDS: [&str; 17] = [
    "a", "an", "and", "are", "as", "at", "by", "for", "in", "is", "its", "of", "on", "that", "the",
    "to", "with",
];

/// What comes from outside the worktree words function.
pub struct WorktreeWordsInput<'a> {
    /// Folder the caller asked about,
    /// used in the refusal sentence.
    pub root: &'a str,
    /// Raw stdout of `git rev-parse --show-toplevel`,
    /// or `None` when Git failed;
    /// read by caller.
    pub top_stdout: Option<&'a str>,
    /// Raw stdout of `git rev-parse --abbrev-ref HEAD`,
    /// or `None` when Git failed;
    /// read by caller.
    pub branch_stdout: Option<&'a str>,
    /// Folder paths under `<top>/package` relative to it,
    /// slash separated;
    /// read by caller.
    pub package_folders: &'a [String],
    /// Caller's optional `--prefix` words.
    pub prefix: Option<&'a str>,
}

/// What:
///     `fn worktree_top_of(root: &str, top_stdout: Option<&str>) -> Result<String, String>`
///     reads the worktree top from Git's answer or refuses with today's sentence.
/// Why:
///     The path digest and every name need the one top-level folder Git printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeTopOf(root: string, answer: GitAnswer): string
/// ```
fn worktree_top_of(
    root: &str,
    top_stdout: Option<&str>,
) -> Result<String, String> {
    let Some(stdout) = top_stdout else {
        return Err(format!(
            "the directory '{root}' is not inside a Git worktree, so run-commit cannot derive a machine name"
        ));
    };
    let top = stdout.trim();
    if top.is_empty() {
        return Err(format!(
            "the directory '{root}' is not inside a Git worktree, so run-commit cannot derive a machine name"
        ));
    }
    return Ok(String::from(top));
}

/// What:
///     `fn basename_of(path: &str) -> String` reads the last part of a path.
/// Why:
///     The worktree folder's own name,
///     and never its path,
///     names the words.
fn basename_of(path: &str) -> String {
    match Path::new(path).file_name() {
        Some(name) => return name.to_string_lossy().into_owned(),
        None => return String::new(),
    }
}

/// What:
///     `fn thinned_tokens_of(tokens: &[&str], package_folders: &[String]) -> String`
///     drops the leading kind,
///     the package scope that follows it,
///     and small words.
/// Why:
///     A branch such as `feat/mvm-cli-the-memory` should name `the-memory`.
fn thinned_tokens_of(
    tokens: &[&str],
    package_folders: &[String],
) -> String {
    let after_kind: &[&str] = if !tokens.is_empty()
        && BRANCH_KIND_WORDS.contains(&tokens.first().copied().unwrap_or(""))
    {
        &tokens[1..]
    } else {
        tokens
    };
    let mut scope_len: usize = 0;
    let mut walk = String::new();
    let mut index: usize = 0;
    while index < after_kind.len() {
        let mut matched_width: usize = 0;
        for width in 1..=(after_kind.len() - index) {
            let name = after_kind[index..index + width].join("-");
            let candidate = if walk.is_empty() {
                name
            } else {
                format!("{walk}/{name}")
            };
            if package_folders
                .iter()
                .any(|folder| return folder == &candidate)
            {
                matched_width = width;
                walk = candidate;
                break;
            }
        }
        if matched_width == 0 {
            break;
        }
        scope_len += matched_width;
        index += matched_width;
    }
    let without_scope: &[&str] = if scope_len > 0 && after_kind.len() > scope_len {
        &after_kind[scope_len..]
    } else {
        after_kind
    };
    let kept: Vec<&str> = without_scope
        .iter()
        .copied()
        .filter(|token| return !SMALL_WORDS.contains(token) && !BRANCH_KIND_WORDS.contains(token))
        .collect();
    if !kept.is_empty() {
        return kept.join("-");
    }
    return tokens.join("-");
}

/// What:
///     `fn run_commit_words_of(input: &WorktreeWordsInput<'_>) -> Result<String, String>`
///     gives the folded words of the caller's prefix,
///     the branch,
///     or the folder.
/// Why:
///     Every place derives its machine and template names from these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitWordsOf({ root, prefix }: { root: string; prefix?: string }): Promise<string>
/// ```
pub fn run_commit_words_of(input: &WorktreeWordsInput<'_>) -> Result<String, String> {
    if let Some(prefix) = input.prefix {
        let normalised = normalise_run_commit_prefix(prefix)?;
        let words = normalised.strip_suffix('-').unwrap_or(normalised.as_str());
        return Ok(String::from(words));
    }
    let top = worktree_top_of(input.root, input.top_stdout)?;
    let branch = input.branch_stdout.map(str::trim).unwrap_or("");
    let folder = basename_of(top.as_str());
    let source = if branch.is_empty() || branch == "HEAD" || branch == "main" || branch == "master"
    {
        folder.as_str()
    } else {
        branch
    };
    let folded = words_of(source);
    let fallback = words_of(folder.as_str());
    let tokens: Vec<&str> = if !folded.is_empty() {
        folded.split('-').collect()
    } else {
        fallback.split('-').collect()
    };
    if tokens.first().copied().unwrap_or("").is_empty() {
        return Ok(String::from("run"));
    }
    return Ok(thinned_tokens_of(tokens.as_slice(), input.package_folders));
}
