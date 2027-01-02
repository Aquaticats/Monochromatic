//! What:
//!  The lines a rented machine's shell runs to check out one exact commit from its anonymous remote.
//! Why:
//!  The repository keeps its `.git` folder between calls so unchanged files keep their modification time.
//!  `git fetch --depth=1` asks for the full commit hash,
//!  the URL has every credential removed,
//!  and the full hash is compared with `HEAD` before anything builds.
//!  The anonymous Git environment is taken back once the checkout proved its commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! commitFetchScriptOf({ repositoryDir, remoteUrl, commit });
//! ```

/// Import the Git program word that every generated Git line names.
use git_policy_rented_try::rented_commit_git_query::GIT_PROGRAM;
/// Import the single-quote word spelling used for commit and remote URL.
use git_policy_rented_try::rented_commit_shell_quote::shell_quote;

/// The environment a machine's shell exports so its Git fetch is anonymous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// anonymousGitEnvironmentLinesOf();
/// ```
pub fn anonymous_git_environment_lines_of() -> Vec<String> {
    return vec![
        // What: `format!` places the single-quoted empty prompt program into the export line.
        // Why:  Git and Git LFS check GIT_ASKPASS before any other credential source.
        format!("export GIT_ASKPASS={}", shell_quote("")),
        String::from("export GIT_TERMINAL_PROMPT=0"),
        String::from("export GIT_CONFIG_GLOBAL=/dev/null"),
        String::from("export GIT_CONFIG_NOSYSTEM=1"),
        String::from("export GIT_LFS_SKIP_SMUDGE=1"),
    ];
}

/// The line that takes the anonymous Git environment back once the checkout proved its commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// anonymousGitEnvironmentUnsetLineOf(); // "unset GIT_ASKPASS ..."
/// ```
pub fn anonymous_git_environment_unset_line_of() -> String {
    // What: `Vec::new` holds each exported variable name found in the export lines.
    // Why:  deriving the names keeps the export and unset lists from drifting apart.
    let mut names: Vec<String> = Vec::new();
    for line in anonymous_git_environment_lines_of() {
        let without_prefix: &str = match line.strip_prefix("export ") {
            Some(rest) => rest,
            None => line.as_str(),
        };
        let name: &str = without_prefix.split('=').next().unwrap_or_default();
        names.push(String::from(name));
    }
    // What: `format!` builds the unset line with names joined by one space.
    // Why:  one line clears every variable the fetch exported.
    return format!("unset {}", names.join(" "));
}

/// One Git command inside the machine's tree,
/// with any account wrapper a gate script puts before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${prefix}${gitProgram} -C ${repositoryDir} ${args.join(' ')}`
/// ```
fn git_line_of(
    prefix: &str,
    repository_dir: &str,
    args: &[&str],
) -> String {
    return format!(
        "{prefix}{GIT_PROGRAM} -C {repository_dir} {}",
        args.join(" ")
    );
}

/// The lines a machine's shell runs to check out one exact commit,
/// or verify it already is that commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commitCheckoutLinesOf({ repositoryDir, remoteUrl, commit, gitPrefix, beforeInitLines });
/// ```
pub fn commit_checkout_lines_of(options: &CommitCheckoutOptions<'_>) -> Vec<String> {
    // What: `Vec::new` collects the indented lines run inside the folder-replacement block.
    // Why:  a root-run script runs its ownership line before Git initializes the tree.
    let mut prepared: Vec<String> = Vec::new();
    for line in options.before_init_lines {
        prepared.push(format!("  {line}"));
    }
    // What: `shell_quote` returns the owned quoted commit word.
    // Why:  the commit may hold any bytes from a caller; the shell must read one word.
    let quoted_commit: String = shell_quote(options.commit);
    // What: `shell_quote` returns the owned quoted remote URL word.
    // Why:  credentials and punctuation in a URL stay one shell word.
    let quoted_remote_url: String = shell_quote(options.remote_url);
    // What: `let` binds the Git prefix word used before every Git command.
    // Why:  an account's own script uses an empty prefix and a root script wraps with runuser.
    let prefix: &str = options.git_prefix;
    let repository_dir: &str = options.repository_dir;
    let init_line: String = git_line_of(prefix, repository_dir, &["init", "--quiet"]);
    let get_url_line: String =
        git_line_of(prefix, repository_dir, &["remote", "get-url", "origin"]);
    let add_remote_line: String = git_line_of(
        prefix,
        repository_dir,
        &["remote", "add", "origin", quoted_remote_url.as_str()],
    );
    let set_url_line: String = git_line_of(
        prefix,
        repository_dir,
        &["remote", "set-url", "origin", quoted_remote_url.as_str()],
    );
    let head_line: String = git_line_of(prefix, repository_dir, &["rev-parse", "HEAD"]);
    let fetch_line: String = git_line_of(
        prefix,
        repository_dir,
        &[
            "fetch",
            "--quiet",
            "--depth=1",
            "origin",
            quoted_commit.as_str(),
        ],
    );
    let checkout_line: String = git_line_of(
        prefix,
        repository_dir,
        &[
            "checkout",
            "--quiet",
            "--force",
            "--detach",
            quoted_commit.as_str(),
        ],
    );
    let reset_line: String = git_line_of(
        prefix,
        repository_dir,
        &["reset", "--hard", "--quiet", quoted_commit.as_str()],
    );
    let clean_line: String = git_line_of(
        prefix,
        repository_dir,
        &["clean", "--force", "-x", "--quiet"],
    );
    // What: `Vec::new` builds the ordered script lines.
    // Why:  the shell runs these in the exact order the checkout depends on.
    let mut lines: Vec<String> = anonymous_git_environment_lines_of();
    lines.push(format!("if ! test -d {repository_dir}/.git; then"));
    lines.push(format!("  rm --recursive --force {repository_dir}"));
    lines.push(format!("  mkdir --parents {repository_dir}"));
    for line in &prepared {
        lines.push(line.clone());
    }
    lines.push(format!("  {init_line}"));
    lines.push(String::from("fi"));
    lines.push(format!("if ! {get_url_line} > /dev/null 2>&1; then"));
    lines.push(format!("  {add_remote_line}"));
    lines.push(String::from("else"));
    lines.push(format!("  {set_url_line}"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "if test \"$({head_line} 2>/dev/null)\" != {quoted_commit}; then"
    ));
    lines.push(format!("  {fetch_line}"));
    lines.push(format!("  {checkout_line}"));
    lines.push(String::from("fi"));
    lines.push(reset_line);
    lines.push(clean_line);
    lines.push(format!(
        "if test \"$({head_line})\" != {quoted_commit}; then"
    ));
    lines.push(format!("  rm --recursive --force {repository_dir}"));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(anonymous_git_environment_unset_line_of());
    return lines;
}

/// What:
///     `CommitCheckoutOptions` holds the words one checkout script is built from.
///     Its sibling a tuple would let a caller swap commit and URL.
/// Why:
///     the checkout builder has optional prefix and before-init lines and named fields stay readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitCheckoutOptions = { repositoryDir: string; remoteUrl: string; commit: string; gitPrefix?: string; beforeInitLines?: readonly string[] };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct CommitCheckoutOptions<'a> {
    /// The tree folder inside the machine.
    pub repository_dir: &'a str,
    /// The anonymous remote URL.
    pub remote_url: &'a str,
    /// The full commit hash.
    pub commit: &'a str,
    /// Words before every `git`,
    /// empty for an account's own script.
    pub git_prefix: &'a str,
    /// Lines run inside the folder's replacement when it holds no `.git`.
    pub before_init_lines: &'a [String],
}

/// The guest script that checks out one exact commit in the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commitFetchScriptOf({ repositoryDir, remoteUrl, commit });
/// ```
pub fn commit_fetch_script_of(
    repository_dir: &str,
    remote_url: &str,
    commit: &str,
) -> String {
    // What: `Vec::new` collects the script lines in shell order.
    // Why:  the synthetic single shell runs the lines one after another.
    let mut lines: Vec<String> = vec![String::from("set -eu")];
    let options: CommitCheckoutOptions<'_> = CommitCheckoutOptions {
        repository_dir,
        remote_url,
        commit,
        git_prefix: "",
        before_init_lines: &[],
    };
    for line in commit_checkout_lines_of(&options) {
        lines.push(line);
    }
    // What: `format!` builds the final printf line that tells the machine's log the checkout finished.
    // Why:  the machine's log reader looks for this line and its commit.
    lines.push(format!(
        "printf '%s\\n' 'RENTED-MACHINE: checked out commit {commit}'"
    ));
    // What: `push` adds the empty last element whose join makes a trailing newline.
    // Why:  the TypeScript joins an array with an empty last item.
    lines.push(String::new());
    return lines.join("\n");
}
