//! What:
//!  The worktree one branch check runs in and the Git commands it issues.
//! Why:
//!  The check finds or makes the branch's worktree,
//!  refuses a half-removed standing worktree,
//!  and removes the worktree it made on every ending.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await ensureWorktreeForBranch({ repositoryRoot, branch, environment, print });
//! ```

/// Import the branch command seam and environment.
use crate::remote_branch_commands::{
    BranchEnvironment,
    RemoteBranchCommands,
};
/// Import the branch refusal type.
use crate::remote_branch_error::RemoteBranchError;
/// Import JavaScript UTF-16 slicing.
use crate::module_index_text_units::js_slice;
/// Import JavaScript whitespace trimming.
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// Import filesystem helpers.
use std::fs;
/// Import path joining for filesystem checks and made worktree paths.
use std::path::Path;
/// Import the owned path type:
/// the worktree path the check found or made is stored in the returned record.
use std::path::PathBuf;

/// How many characters of a failed command's output one line keeps.
const COMMAND_TAIL_WIDTH: isize = 200;
/// How many characters of a failed worktree add's error the refusal keeps.
const WORKTREE_ADD_ERROR_WIDTH: isize = 400;
/// How many characters of the branch's last name part a made worktree's folder keeps.
const WORKTREE_BRANCH_NAME_WIDTH: isize = 60;

/// The worktree a branch check runs in and whether this call made it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnsuredWorktree {
    /// The worktree path the branch has checked out.
    pub worktree: String,
    /// The made worktree path when this call made one.
    pub made_worktree: Option<String>,
}

/// The worktree blocks `git worktree list --porcelain` printed,
/// in its own order.
pub fn worktree_blocks_of(text: &str) -> Vec<Vec<String>> {
    // What: `blocks` collects each non-empty block of non-empty lines.
    // Why:  Git separates worktree records with a blank line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.split('\n\n').map((block) => block.split('\n').filter((line) => line.length > 0)).filter((lines) => lines.length > 0);
    // ```
    let mut blocks: Vec<Vec<String>> = Vec::new();
    for block in text.split("\n\n") {
        let mut lines: Vec<String> = Vec::new();
        for line in block.split('\n') {
            if !line.is_empty() {
                lines.push(line.to_owned());
            }
        }
        if !lines.is_empty() {
            blocks.push(lines);
        }
    }
    return blocks;
}

/// The path in one worktree block's `worktree` line.
fn worktree_path_of(lines: &[String]) -> Option<String> {
    // What: `line` is the first line starting with the worktree keyword.
    // Why:  a block without that line has no path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = lines.find((entry) => entry.startsWith('worktree '));
    // ```
    for line in lines {
        if line.starts_with("worktree ") {
            return Some(line["worktree ".len()..].to_owned());
        }
    }
    return None;
}

/// The last part of a failed command's combined output.
pub(crate) fn output_tail(
    stdout: &str,
    stderr: &str,
    width: isize,
) -> String {
    // What: `chosen` follows JavaScript's `stderr || stdout` truthiness.
    // Why:  a non-empty standard error is preferred even if it has only spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = answer.stderr || answer.stdout;
    // ```
    let chosen: &str = if !stderr.is_empty() { stderr } else { stdout };
    // What: `trimmed` removes JavaScript whitespace before cutting the tail.
    // Why:  the refusal shows the last useful characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chosen.trim().slice(-width);
    // ```
    let trimmed: &str = trim_javascript_whitespace(chosen);
    return js_slice(trimmed, -width, isize::MAX);
}

/// The main checkout of the repository a folder belongs to.
pub fn main_checkout_of(
    commands: &dyn RemoteBranchCommands,
    root: &str,
    environment: &BranchEnvironment,
) -> Result<String, RemoteBranchError> {
    // What: `answer` is the porcelain worktree listing.
    // Why:  the first block names the main checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await gitOf({ root, args: ['worktree', 'list', '--porcelain'], environment });
    // ```
    let answer = commands.git(
        root,
        &["worktree", "list", "--porcelain"],
        environment,
    );
    if answer.status != 0 {
        // What: `tail` is the last part of the failed listing's output.
        // Why:  the refusal carries what Git said.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tail = (answer.stderr || answer.stdout).trim().slice(-200);
        // ```
        let tail: String = output_tail(
            answer.stdout.as_str(),
            answer.stderr.as_str(),
            COMMAND_TAIL_WIDTH,
        );
        return Err(RemoteBranchError::rented_machine(format!(
            "git worktree list --porcelain failed at '{root}': {tail}"
        )));
    }
    // What: `blocks` are the listing records in order.
    // Why:  the main checkout is the first record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first] = worktreeBlocksOf({ text: answer.stdout });
    // ```
    let blocks: Vec<Vec<String>> = worktree_blocks_of(answer.stdout.as_str());
    let Some(first) = blocks.first() else {
        return Err(RemoteBranchError::rented_machine(format!(
            "git worktree list --porcelain at '{root}' named no worktree"
        )));
    };
    // What: `path` is the first block's worktree path.
    // Why:  the first worktree is the main checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = worktreePathOf({ lines: first });
    // ```
    let Some(path) = worktree_path_of(first) else {
        return Err(RemoteBranchError::rented_machine(format!(
            "git worktree list --porcelain at '{root}' named no worktree path"
        )));
    };
    return Ok(path);
}

/// The worktree that has one branch checked out,
/// if any.
pub fn standing_worktree_of(
    commands: &dyn RemoteBranchCommands,
    repository_root: &str,
    branch: &str,
    environment: &BranchEnvironment,
) -> Result<Option<String>, RemoteBranchError> {
    // What: `answer` lists the repository's worktrees.
    // Why:  the branch line identifies the standing worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await gitOf({ root: repositoryRoot, args: ['worktree', 'list', '--porcelain'], environment });
    // ```
    let answer = commands.git(
        repository_root,
        &["worktree", "list", "--porcelain"],
        environment,
    );
    if answer.status != 0 {
        let tail: String = output_tail(
            answer.stdout.as_str(),
            answer.stderr.as_str(),
            COMMAND_TAIL_WIDTH,
        );
        return Err(RemoteBranchError::rented_machine(format!(
            "git worktree list --porcelain failed at '{repository_root}': {tail}"
        )));
    }
    // What: `branch_line` is the porcelain line for this branch.
    // Why:  only a block holding it checks out the branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const branchLine = `branch refs/heads/${branch}`;
    // ```
    let branch_line: String = format!("branch refs/heads/{branch}");
    // What: `blocks` are the listing records in order.
    // Why:  the first matching block names the standing worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const block = worktreeBlocksOf({ text: answer.stdout }).find((lines) => lines.includes(branchLine));
    // ```
    let blocks: Vec<Vec<String>> = worktree_blocks_of(answer.stdout.as_str());
    let mut found: Option<Vec<String>> = None;
    for block in blocks {
        if block.contains(&branch_line) {
            found = Some(block);
            break;
        }
    }
    let Some(block) = found else {
        return Ok(None);
    };
    // What: `path` is the matching block's path, absent when it has no worktree line.
    // Why:  a malformed block answers the absent sentinel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = worktreePathOf({ lines: block });
    // return path === NO_WORKTREE_PATH ? NO_STANDING_WORKTREE : path;
    // ```
    return Ok(worktree_path_of(block.as_slice()));
}

/// The worktree a branch check runs in:
/// standing or made under the main checkout.
pub fn ensure_worktree_for_branch(
    commands: &dyn RemoteBranchCommands,
    repository_root: &str,
    branch: &str,
    environment: &BranchEnvironment,
    print: &dyn Fn(String),
) -> Result<EnsuredWorktree, RemoteBranchError> {
    // What: `standing` is an existing worktree for this branch, if any.
    // Why:  a standing worktree is reused without a new add.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standing = await standingWorktreeOf({ repositoryRoot, branch, environment });
    // ```
    let standing: Option<String> = standing_worktree_of(
        commands,
        repository_root,
        branch,
        environment,
    )?;
    if let Some(existing) = standing {
        // What: `git_entry` is the path of the worktree's `.git` entry.
        // Why:  a half-removed worktree still appears in the listing without it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await access(join(standing, '.git'));
        // ```
        let git_entry: PathBuf = Path::new(existing.as_str()).join(".git");
        let has_git: bool = match fs::metadata(git_entry) {
            Ok(_metadata) => true,
            Err(error) => {
                if error.kind() == std::io::ErrorKind::NotFound {
                    false
                } else {
                    return Err(RemoteBranchError::plain(error.to_string()));
                }
            }
        };
        if !has_git {
            return Err(RemoteBranchError::rented_machine(
                "the worktree is half removed",
            ));
        }
        return Ok(EnsuredWorktree {
            worktree: existing,
            made_worktree: None,
        });
    }
    // What: `last_part` is the branch's last path part cut to sixty characters.
    // Why:  the made folder name carries that part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastPart = branch.split('/').at(-1)?.slice(0, 60) ?? '';
    // ```
    let last_segment: &str = branch.rsplit('/').next().unwrap_or("");
    let last_part: String = js_slice(last_segment, 0, WORKTREE_BRANCH_NAME_WIDTH);
    // What: `made` is the folder this call makes under the main checkout.
    // Why:  the check removes this worktree when it ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = join(repositoryRoot, '.claude', 'worktrees', `checked-at-beam-${lastPart}`);
    // ```
    let made_path: PathBuf = Path::new(repository_root)
        .join(".claude")
        .join("worktrees")
        .join(format!("checked-at-beam-{last_part}"));
    let made: String = made_path.to_string_lossy().into_owned();
    // What: `dirname(made)` is the worktrees folder that must exist before git adds.
    // Why:  the TypeScript creates it recursively.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(dirname(made), { recursive: true });
    // ```
    if let Some(parent) = made_path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(RemoteBranchError::plain(error.to_string()));
    }
    // What: `added` is Git's answer to adding the branch worktree.
    // Why:  its status is printed and its error may become the refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added = await gitOf({ root: repositoryRoot, args: ['worktree', 'add', made, branch], environment });
    // ```
    let added = commands.git(
        repository_root,
        &["worktree", "add", made.as_str(), branch],
        environment,
    );
    print(format!(
        "a worktree made for the branch: exit {}",
        added.status
    ));
    // What: `made_standing` looks the branch up again after the add.
    // Why:  the answer is Git's actual worktree path for the branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const madeStanding = await standingWorktreeOf({ repositoryRoot, branch, environment });
    // ```
    let made_standing: Option<String> = standing_worktree_of(
        commands,
        repository_root,
        branch,
        environment,
    )?;
    let Some(result_path) = made_standing else {
        // What: `error_text` is the last part of the add's standard error.
        // Why:  the refusal names what Git said when no worktree appeared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const errorText = added.stderr.trim().slice(-400);
        // ```
        let trimmed: &str = trim_javascript_whitespace(added.stderr.as_str());
        let error_text: String = js_slice(trimmed, -WORKTREE_ADD_ERROR_WIDTH, isize::MAX);
        return Err(RemoteBranchError::rented_machine(error_text));
    };
    return Ok(EnsuredWorktree {
        worktree: result_path.clone(),
        made_worktree: Some(result_path),
    });
}

/// Remove the worktree this check made and print the removal's status.
pub fn remove_made_worktree(
    commands: &dyn RemoteBranchCommands,
    repository_root: &str,
    worktree: &str,
    environment: &BranchEnvironment,
    print: &dyn Fn(String),
) {
    // What: `removed` is Git's answer to removing the worktree.
    // Why:  the printed line shows the status and failure tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = await gitOf({ root: repositoryRoot, args: ['worktree', 'remove', worktree], environment });
    // ```
    let removed = commands.git(
        repository_root,
        &["worktree", "remove", worktree],
        environment,
    );
    // What: `failure` is empty on success and the stripped stderr tail otherwise.
    // Why:  the printed line always carries a space before this tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failure = removed.status === 0 ? '' : removed.stderr.trim().slice(-200);
    // ```
    let failure: String = if removed.status == 0 {
        String::new()
    } else {
        let trimmed: &str = trim_javascript_whitespace(removed.stderr.as_str());
        js_slice(trimmed, -COMMAND_TAIL_WIDTH, isize::MAX)
    };
    print(format!(
        "the worktree made for the branch: remove exit {} {failure}",
        removed.status
    ));
}

/// Whether a regular file stands at one path.
pub fn is_a_file_at(path: &str) -> Result<bool, RemoteBranchError> {
    // What: `metadata` follows a symlink to the entry's target.
    // Why:  the landing command check asks whether a regular file stands there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = await stat(path); return entry.isFile();
    // ```
    return match fs::metadata(path) {
        Ok(entry) => Ok(entry.is_file()),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                Ok(false)
            } else {
                Err(RemoteBranchError::plain(error.to_string()))
            }
        }
    };
}
