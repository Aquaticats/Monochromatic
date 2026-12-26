//! What:
//!     Lists the paths Git tracks and says which of them are Markdown.
//! Why:
//!     Only tracked files are read,
//!     so an untracked draft or build output never becomes a passage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // trackedPaths(): string[]; isMarkdownPath(path: string): boolean
//! ```

/// Import path parsing for the Markdown extension check.
/// What:
///     `Path` is a borrowed file system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     Splitting a path into its extension avoids matching a dot anywhere earlier in the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extname } from 'node:path';
/// ```
use std::path::Path;
/// Import the type that runs `git ls-files`.
/// What:
///     `std::process::Command` starts another program and captures its streams;
///     its sibling `Child` is a program still running.
/// Why:
///     Git is the one authority on which paths are tracked in this checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     Runs `git ls-files -z` and returns every tracked path in Git's order.
/// Why:
///     NUL-separated output keeps names with spaces or line breaks as one path,
///     and a failed command stops the scan instead of silently reading nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackedPaths(): string[] // throws with git's own error
/// ```
pub(crate) fn tracked_paths() -> Result<Vec<String>, String> {
    // `Command::new("git").args(["ls-files", "-z"])` lists every file in the index.
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .output()
        .map_err(|error| {
            return format!(
                "git ls-files: cannot run git: {error}; run duplicate-prose from inside the repository's Git checkout, then run it again"
            );
        })?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_string();
        return Err(format!(
            "git ls-files: exited with status {}: {stderr}; run duplicate-prose from inside the repository's Git checkout, then run it again",
            output.status
        ));
    }
    // `split(|byte| *byte == 0)` turns the NUL-terminated list into path byte slices.
    let mut paths: Vec<String> = Vec::new();
    for bytes in output.stdout.split(|byte| return *byte == 0) {
        if bytes.is_empty() {
            continue;
        }
        // `String::from_utf8` refuses a path that is not UTF-8 text.
        let path: String = String::from_utf8(bytes.to_vec()).map_err(|error| {
            return format!(
                "git ls-files: a tracked path is not UTF-8 text: {error}; rename the path to UTF-8 text or remove it from the repository, then run duplicate-prose again"
            );
        })?;
        paths.push(path);
    }
    return Ok(paths);
}

/// What:
///     Whether a repository-relative path names a Markdown file.
/// Why:
///     The scan reads `.md` and `.mdx` files,
///     and the never-compared pairs must name files the scan reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMarkdownPath(path: string): boolean {
///   const extension = extname(path).toLowerCase();
///   return extension === '.md' || extension === '.mdx';
/// }
/// ```
pub(crate) fn is_markdown_path(path: &str) -> bool {
    // `Path::new(path).extension()` gives the text after the final dot, when there is one.
    let Some(extension) = Path::new(path)
        .extension()
        .and_then(|value| return value.to_str())
    else {
        return false;
    };
    // `eq_ignore_ascii_case` accepts `.MD` and `.MDX` without allocating.
    return extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("mdx");
}

/// What:
///     The unit controls of tracked-file handling.
/// Why:
///     They check Markdown extension matching without starting Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tracked_files.test.ts
/// ```
#[cfg(test)]
#[path = "tracked_files_tests.rs"]
mod tests;
