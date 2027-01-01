//! What:
//!  Refusing a move from a tree whose source root or allow lists hold changed or untracked paths.
//! Why:
//!  A move killed between its renames and commit leaves a tree a later run could read as finished,
//!  so the move reads its tree only when those paths match `HEAD`.
//!  The refusal names the first few paths,
//!  the count and the two commands that restore the tree.
//!  Captured from `native-source-folder-move-refusing-an-uncommitted-tree.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refuseDirtyTree({ options, sourceRoot });
//! ```

/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the shared Git boundary and backend trait.
use crate::source_move_apply_git_command::{
    GitBackend,
    git,
};
/// Import the narrow Git context.
use crate::source_move_apply_options::GitContext;
/// Import the relative path spelling.
use crate::source_move_apply_paths::relative_path_spelling;
/// Import owned and borrowed path types.
use std::path::{
    Path,
    PathBuf,
};

/// How many reported paths one refusal names before it counts the rest.
pub const PATHS_NAMED_IN_A_REFUSAL: usize = 5;

/// The two columns Git porcelain writes before the path on each line.
const PORCELAIN_COLUMNS: usize = 2;

/// The arrow a rename places between its old and new path.
const RENAME_ARROW: &str = " -> ";

/// What:
///  `unquoted` removes the quotes Git wraps a path holding a space or quote in.
///  Its sibling a full Git quote unescaper would decode escapes the TypeScript leaves.
/// Why:
///  The refusal sentence names the path without the outer quotes Git added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.startsWith('"') ? text.slice(1) ...
/// ```
fn unquoted(text: &str) -> String {
    // What: The path with a leading quote removed when present.
    // Why: Git wraps paths with spaces and quotes this way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutLeading = text.startsWith('"') ? text.slice(1) : text;
    // ```
    let without_leading: &str = match text.strip_prefix('"') {
        Some(rest) => rest,
        None => text,
    };
    return match without_leading.strip_suffix('"') {
        Some(rest) => rest.to_string(),
        None => without_leading.to_string(),
    };
}

/// What:
///  `porcelain_paths` lists the path each `git status --porcelain` line names.
///  Its sibling reading both rename ends would name the old path a reader does not need.
/// Why:
///  A rename line names its destination after the arrow,
///  and quoted paths lose their quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function porcelainPaths({ status }): string[]
/// ```
pub fn porcelain_paths(status: &str) -> Vec<String> {
    // What: Every path named by one porcelain line, in Git's order.
    // Why: The refusal shows and counts these paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths: string[] = [];
    // ```
    let mut paths: Vec<String> = Vec::new();
    for line in status.split('\n') {
        if line.is_empty() {
            continue;
        }
        // What: The line after its two status columns, with leading space trimmed.
        // Why: The path begins after those columns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named = line.slice(2).trimStart();
        // ```
        let named: &str = match line.get(PORCELAIN_COLUMNS..) {
            Some(rest) => rest.trim_start(),
            None => "",
        };
        // What: The destination path after a rename arrow when one stands there.
        // Why: A reader needs the path the file now stands at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = named.includes(' -> ') ? named.slice(named.indexOf(' -> ') + 4) : named;
        // ```
        let chosen: &str = match named.split_once(RENAME_ARROW) {
            Some((_, destination)) => destination,
            None => named,
        };
        paths.push(unquoted(chosen));
    }
    return paths;
}

/// What:
///  `refuse_dirty_tree` asks Git for the porcelain status of the source root and both lists.
///  Its sibling `refuse_uncommitted_paths` checks the paths a planned move will write.
/// Why:
///  A dirty or untracked path under the move's own tree blocks a safe read of its placement data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await refuseDirtyTree({ options, sourceRoot });
/// ```
pub fn refuse_dirty_tree(
    crate_root: &Path,
    context: &GitContext,
    source_root: &str,
    backend: &dyn GitBackend,
) -> Result<(), SourceMoveApplyError> {
    // What: The three absolute paths the move reads its tree through.
    // Why: They are the source root and the folder and file allow lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = [join(crateRoot, 'src', sourceRoot), join(crateRoot, 'layout-allow-list', 'folder-rule.txt'), join(crateRoot, 'layout-allow-list', 'file-rule.txt')];
    // ```
    let absolute_tree: [PathBuf; 3] = [
        crate_root.join("src").join(source_root),
        crate_root.join("layout-allow-list").join("folder-rule.txt"),
        crate_root.join("layout-allow-list").join("file-rule.txt"),
    ];
    // What: Those three paths relative to the repository root.
    // Why: Git pathspecs and the refusal sentence name them this way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = three.map(path => relative(repositoryRoot, path));
    // ```
    let mut tree: Vec<String> = Vec::new();
    for path in &absolute_tree {
        tree.push(relative_path_spelling(
            context.repository_root.as_path(),
            path.as_path(),
        )?);
    }
    // What: The porcelain status command words naming those paths.
    // Why: Untracked files are asked for as well as changed tracked paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['status', '--porcelain', '--untracked-files=all', '--', ...tree]
    // ```
    let mut args: Vec<String> = vec![
        "status".to_string(),
        "--porcelain".to_string(),
        "--untracked-files=all".to_string(),
        "--".to_string(),
    ];
    args.extend(tree.iter().cloned());
    let status: String = git(context, args.as_slice(), backend)?;
    if status.is_empty() {
        return Ok(());
    }
    let paths: Vec<String> = porcelain_paths(status.as_str());
    let shown_count: usize = paths.len().min(PATHS_NAMED_IN_A_REFUSAL);
    let shown: &[String] = &paths[..shown_count];
    let extra: String = if paths.len() > shown.len() {
        format!("and {} more,", paths.len() - shown.len())
    } else {
        String::from("")
    };
    // What: The sentence pieces joined by single spaces as the TypeScript joins them.
    // Why: The empty extra piece keeps the captured double space when no paths remain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // [first, second, `${shown.join(', ')},`, extra, fifth, restore, clean, status].join(' ');
    // ```
    let tree_joined: String = tree.join(", ");
    let tree_words: String = tree.join(" ");
    let pieces: Vec<String> = vec![
        format!(
            "the tree holds {} paths with changes against HEAD, or files Git does not track,",
            paths.len()
        ),
        format!(
            "under '{tree_joined}', and a move read from it may pass over a folder a kill left half moved:"
        ),
        format!("{},", shown.join(", ")),
        extra,
        String::from(
            "and the two commands that put the tree back are below, and following them discards every uncommitted change and every untracked file under those paths, a person's own work included:",
        ),
        format!("git restore --source=HEAD --staged --worktree -- {tree_words};"),
        format!("git clean --force -- {tree_words};"),
        format!("git status --porcelain -- {tree_words} lists every path."),
    ];
    return Err(SourceMoveApplyError::refusal(pieces.join(" ")));
}
