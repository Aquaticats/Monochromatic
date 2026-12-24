//! What:
//!  `markdown/autofix` through the built executable,
//!  with the linter linked into the executable,
//!  and a policy option that stops Markdown work.
//! Why:
//!  The policy's promises are about the program a person runs as `git`:
//!  an add warns about a Markdown file the linter would rewrite and stages it unchanged,
//!  `check` reports it,
//!  `fix` rewrites only the worktree file,
//!  an excluded file is left alone,
//!      and a candidate the policy cannot check stops the command with exit status 2 and stages nothing.
//!  No linter is installed or found on PATH:
//! the controls run with only the system programs after the wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const added = spawnSync(join(fixture, 'bin/git'), ['add', '--', 'pkg/README.md'], { env: { PATH: `${bin}:/usr/bin:/bin` } });
//! ```

use super::hold_at_prepare::{
    Ended,
    Held,
    Hold,
    held_commit,
    marker_directory,
    release,
    wait_held,
};
use super::service_commit::{
    Running,
    start,
};
use super::support::{
    bounded,
    bounded_for,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// Import the shared fixtures and bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    porcelain,
    repository,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// The object URL of `pkg/asset/shot.png`;
///  the digest is `sha256sum` of `image bytes`.
const SHOT_URL: &str = "https://lfs.example.com/org/repo/de7030234493a8bea844dbe1d8676e68a2c1a4b014c721f0425a22b6df66faec/pkg/asset/shot.png";

/// A Markdown file whose relative image link the LFS rule rewrites.
const RELATIVE: &[u8] = b"# T\n\n![shot](asset/shot.png)\n";

/// The PATH that has the wrapper first and then the system:
///  no linter is on it.
fn plain_path(fixture: &Fixture) -> OsString {
    let mut path: OsString = fixture.root.join("bin").into_os_string();
    path.push(":/usr/bin:/bin");
    return path;
}

/// Run the wrapper in `repo` under `path` and return what the caller saw.
fn run_with(
    fixture: &Fixture,
    path: &OsStr,
    repo: &Path,
    arguments: &[&str],
) -> Observed {
    return observe(
        bounded(fixture, fixture.root.join("bin/git").as_path(), path)
            .current_dir(repo)
            .args(arguments),
        b"",
    );
}

/// A repository with an LFS endpoint,
///  the PNG rule,
///  one tracked image,
///  the Markdown policy configured with `setting` and `final-newline` off,
///  and all of that committed.
fn lfs_repository(
    fixture: &Fixture,
    setting: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::create_dir_all(repo.join("pkg/asset")).expect("tree");
    std::fs::write(
        repo.join(".lfsconfig"),
        b"[lfs]\n\turl = https://lfs.example.com/org/repo\n",
    )
    .expect("lfsconfig");
    std::fs::write(
        repo.join(".gitattributes"),
        b"*.png filter=lfs diff=lfs merge=lfs -text\n",
    )
    .expect("attributes");
    std::fs::write(repo.join("pkg/asset/shot.png"), b"image bytes").expect("image");
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        // The image is text without a final newline, so the built-in policy is turned off.
        format!(
            "{{ \"policies\": {{ \"final-newline\": \"off\", \"markdown/autofix\": {setting} }} }}\n"
        ),
    )
    .expect("configuration");
    git(fixture, repo.as_path(), &["add", "--all"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    return repo;
}

/// The autofix finding about `path` for one trigger,
///  severity and fix state.
fn autofix(
    sequence: u64,
    trigger: &str,
    severity: &str,
    path: &str,
    fix: &str,
) -> String {
    return format!(
        "{{\"schemaVersion\":1,\"sequence\":{sequence},\"type\":\"finding\",\"trigger\":\"{trigger}\",\
         \"policyId\":\"markdown/autofix\",\"severity\":\"{severity}\",\"code\":\"markdown/autofix/markdown-autofix\",\
         \"message\":\"monochromatic-lint --fix (markdown/lfs-image-url) rewrites {path}.\",\"path\":\"{path}\",\"fix\":\"{fix}\"}}\n"
    );
}

/// The staged bytes of `path`,
///  read from the index by real Git.
fn staged(
    fixture: &Fixture,
    repo: &Path,
    path: &str,
) -> Vec<u8> {
    return git(fixture, repo, &["show", format!(":{path}").as_str()]).stdout;
}

/// With the linked linter:
///  an add warns and stages the bytes as they are;
///  `check` reports;
/// `fix` rewrites the worktree file only and summarizes;
///  an excluded file and a file
/// that is already right report nothing;
///  at `error` the add stops and stages nothing.
#[test]
fn the_linked_linter_rewrites_through_add_check_and_fix() {
    let fixture: Fixture = fixture("markdown-real");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = lfs_repository(&fixture, "[\"warn\", { \"exclude\": [\"package/ssg/\"] }]");
    std::fs::write(repo.join("pkg/README.md"), RELATIVE).expect("relative link");
    std::fs::create_dir_all(repo.join("package/ssg")).expect("excluded tree");
    std::fs::write(
        repo.join("package/ssg/a.md"),
        b"![shot](../../pkg/asset/shot.png)\n",
    )
    .expect("excluded");
    std::fs::write(
        repo.join("pkg/done.md"),
        format!("![shot]({SHOT_URL})\n").as_bytes(),
    )
    .expect("already rewritten");
    let added: Observed = run_with(&fixture, &path, &repo, &["add", "--", "pkg/README.md"]);
    assert_eq!(
        (
            added.code,
            String::from_utf8_lossy(&added.stderr).into_owned()
        ),
        (
            Some(0),
            autofix(0, "pre-forward", "warn", "pkg/README.md", "none")
        )
    );
    assert_eq!(staged(&fixture, repo.as_path(), "pkg/README.md"), RELATIVE);
    let quiet: Observed = run_with(
        &fixture,
        &path,
        &repo,
        &["add", "--", "package/ssg/a.md", "pkg/done.md"],
    );
    assert_eq!((quiet.code, quiet.stderr), (Some(0), Vec::new()));
    let checked: Observed = run_with(
        &fixture,
        &path,
        &repo,
        &["monochromatic-git-policy-cli", "check", "--all"],
    );
    assert_eq!(
        (
            checked.code,
            String::from_utf8_lossy(&checked.stdout).into_owned()
        ),
        (
            Some(0),
            autofix(0, "direct-check", "warn", "pkg/README.md", "none")
        )
    );
    let index_before: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("index");
    let fixed: Observed = run_with(
        &fixture,
        &path,
        &repo,
        &["monochromatic-git-policy-cli", "fix", "--all"],
    );
    assert_eq!(
        (
            fixed.code,
            String::from_utf8_lossy(&fixed.stdout).into_owned()
        ),
        (
            Some(0),
            String::from(
                "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"fix-summary\",\"trigger\":\"direct-fix\",\
                 \"passes\":1,\"changedPaths\":[\"pkg/README.md\"]}\n"
            )
        )
    );
    assert_eq!(
        std::fs::read(repo.join("pkg/README.md")).expect("rewritten"),
        format!("# T\n\n![shot]({SHOT_URL})\n").into_bytes()
    );
    assert_eq!(
        std::fs::read(repo.join(".git/index")).expect("index"),
        index_before
    );
    assert_eq!(staged(&fixture, repo.as_path(), "pkg/README.md"), RELATIVE);
    // At `error` an add of a file the linter would rewrite stops before Git runs.
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        "{ \"policies\": { \"final-newline\": \"off\", \"markdown/autofix\": \"error\" } }\n",
    )
    .expect("configuration");
    std::fs::write(repo.join("pkg/new.md"), RELATIVE).expect("new file");
    let stopped: Observed = run_with(&fixture, &path, &repo, &["add", "--", "pkg/new.md"]);
    assert_eq!(
        (
            stopped.code,
            String::from_utf8_lossy(&stopped.stderr).into_owned()
        ),
        (
            Some(1),
            autofix(0, "pre-forward", "error", "pkg/new.md", "none")
        )
    );
    assert!(
        porcelain(&fixture, repo.as_path()).contains("?? pkg/new.md\n"),
        "{}",
        porcelain(&fixture, repo.as_path())
    );
    remove(&fixture);
}

/// The engine failure of a Markdown candidate the policy could not check,
/// with no path because the failure is the policy's own option.
fn unchecked_without_path(
    trigger: &str,
    reason: &str,
) -> String {
    // The message is a JSON string value, so the quotes in the pattern's reason are escaped as the event escapes them.
    let message: String = serde_json::to_string(&format!(
        "{reason}. The Markdown candidate was not checked and nothing was changed; fix the cause, \
         or pass --no-enforce-markdown/autofix to skip this policy for one command."
    ))
    .expect("message as JSON");
    return format!(
        "{{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"policy-incomplete\",\
         \"message\":{message},\
         \"trigger\":\"{trigger}\",\"policyId\":\"markdown/autofix\"}}\n"
    );
}

/// An exclude pattern the matcher cannot compile leaves a Markdown candidate unchecked:
/// an add and a direct check stop with exit status 2 naming the pattern's reason,
/// while an add with no Markdown file needs no pattern;
/// escaping the policy lets the Markdown add through.
/// A trailing escape is the shape that still cannot compile:
/// a character range that runs backwards is read the way Git reads it.
#[test]
fn an_exclude_that_does_not_compile_stops_only_markdown_work() {
    let fixture: Fixture = fixture("markdown-unchecked");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = lfs_repository(&fixture, "[\"warn\", { \"exclude\": [\"a\\\\\"] }]");
    std::fs::write(repo.join("a.md"), RELATIVE).expect("markdown");
    std::fs::write(repo.join("b.txt"), b"text\n").expect("text");
    let reason: String =
        git_policy_cli::running_every_check_in_order::fixing_markdown_in_process::markdown_exclude::compile_exclude(&[String::from("a\\")])
            .map(|_| {
                return String::new();
            })
            .expect_err("the pattern does not compile");
    let stopped: Observed = run_with(&fixture, &path, &repo, &["add", "--", "a.md"]);
    assert_eq!(
        (
            stopped.code,
            String::from_utf8_lossy(&stopped.stderr).into_owned()
        ),
        (
            Some(2),
            unchecked_without_path("pre-forward", reason.as_str())
        )
    );
    let checked: Observed = run_with(
        &fixture,
        &path,
        &repo,
        &["monochromatic-git-policy-cli", "check", "--", "a.md"],
    );
    assert_eq!(checked.code, Some(2));
    assert_eq!(
        String::from_utf8_lossy(&checked.stdout).into_owned(),
        unchecked_without_path("direct-check", reason.as_str())
    );
    let text: Observed = run_with(&fixture, &path, &repo, &["add", "--", "b.txt"]);
    assert_eq!((text.code, text.stderr), (Some(0), Vec::new()));
    let escaped: Observed = run_with(
        &fixture,
        &path,
        &repo,
        &["add", "--no-enforce-markdown/autofix", "--", "a.md"],
    );
    assert_eq!((escaped.code, escaped.stderr), (Some(0), Vec::new()));
    assert_eq!(porcelain(&fixture, repo.as_path()), "A  a.md\nA  b.txt\n");
    remove(&fixture);
}

/// The bound of one commit under host load,
/// in seconds;
/// the shared bound is for single Git commands.
const COMMIT_BOUND_SECONDS: &str = "120";

/// How long a control waits for the service to remove a landed commit's scratch tree.
///
/// Measured on 2026-11-09 in a shaped repository:
/// the service removes the tree when the client's connection closes,
/// which is
/// after the client printed the summary,
/// so the control reads the directory a moment later.
/// The wait is bounded because a tree that stays is the finding this control means to report.
const SCRATCH_SETTLE: std::time::Duration = std::time::Duration::from_secs(30);

/// The commit `main` names,
/// read by real Git.
fn head(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return String::from_utf8_lossy(&git(fixture, repo, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_owned();
}

/// A commit of a Markdown file lands with the linter linked in and no linter on the PATH:
/// the stale object URL in the file comes back as the policy's warning on standard error,
/// which only a run of the linter produces,
/// and the commit still lands with exit status 0.
#[test]
fn a_markdown_commit_is_checked_in_process_with_no_linter_on_the_path() {
    let fixture: Fixture = fixture("markdown-post-commit");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = lfs_repository(&fixture, "\"warn\"");
    let base: String = head(&fixture, repo.as_path());
    let stale: String = format!(
        "![shot](https://lfs.example.com/org/repo/{}/pkg/asset/gone.png)\n",
        "b".repeat(64)
    );
    std::fs::write(repo.join("doc.md"), stale.as_bytes()).expect("markdown");
    git(&fixture, repo.as_path(), &["add", "--", "doc.md"]);
    let committed: Observed = observe(
        bounded_for(
            &fixture,
            fixture.root.join("bin/git").as_path(),
            path.as_os_str(),
            COMMIT_BOUND_SECONDS,
        )
        .current_dir(&repo)
        .args(["commit", "--quiet", "--message=doc", "--", "doc.md"]),
        b"",
    );
    let stderr: String = String::from_utf8_lossy(&committed.stderr).into_owned();
    assert_eq!(committed.code, Some(0), "{stderr}");
    assert!(
        stderr.contains(
            format!(
                "markdown/autofix/{}",
                git_policy_cli::running_every_check_in_order::fixing_markdown_in_process::policy_markdown::MARKDOWN_VIOLATION_CODE
            )
            .as_str()
        ),
        "{stderr}"
    );
    assert_ne!(head(&fixture, repo.as_path()), base);
    remove(&fixture);
}

/// A commit needs no system temporary directory either:
/// with `TMPDIR` naming a path that does not exist the commit lands,
/// the private scratch directory exists beside the repository's other private storage,
/// and the commit's own scratch tree is gone from it once the service that held it lets go.
/// The tree goes when the service removes it,
/// which is after this command was answered,
/// so the control waits for the directory to be empty rather than reading it once.
#[test]
fn a_commit_keeps_its_git_input_in_the_repository_scratch_directory() {
    let fixture: Fixture = fixture("commit-scratch-location");
    let mut path: OsString = fixture.root.join("bin").into_os_string();
    path.push(":/usr/bin:/bin");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("base.txt"), b"base\n").expect("base");
    git(&fixture, repo.as_path(), &["add", "--", "base.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = head(&fixture, repo.as_path());
    std::fs::write(repo.join("doc.txt"), b"plain\n").expect("text");
    git(&fixture, repo.as_path(), &["add", "--", "doc.txt"]);
    let unusable: PathBuf = fixture.root.join("no-such-tmpdir");
    let committed: Observed = observe(
        bounded_for(
            &fixture,
            fixture.root.join("bin/git").as_path(),
            path.as_os_str(),
            COMMIT_BOUND_SECONDS,
        )
        .current_dir(&repo)
        .env("TMPDIR", &unusable)
        .args(["commit", "--quiet", "--message=doc", "--", "doc.txt"]),
        b"",
    );
    assert_eq!(
        (
            committed.code,
            String::from_utf8_lossy(&committed.stderr).into_owned()
        ),
        (Some(0), String::new())
    );
    assert_ne!(head(&fixture, repo.as_path()), base, "the commit landed");
    let scratch: PathBuf = repo
        .join(".git")
        .join("monochromatic-git-policy-cli-scratch");
    let began: std::time::Instant = std::time::Instant::now();
    let mut left: Vec<OsString> = std::fs::read_dir(&scratch)
        .expect("the repository scratch directory exists")
        .map(|entry| {
            return entry.expect("entry").file_name();
        })
        .collect();
    while !left.is_empty() && began.elapsed() < SCRATCH_SETTLE {
        std::thread::sleep(std::time::Duration::from_millis(20));
        left = std::fs::read_dir(&scratch)
            .expect("the repository scratch directory exists")
            .map(|entry| {
                return entry.expect("entry").file_name();
            })
            .collect();
    }
    assert!(
        left.is_empty(),
        "nothing is left in {} after {SCRATCH_SETTLE:?}: {left:?}",
        scratch.display()
    );
    assert!(
        !unusable.exists(),
        "nothing created the unusable temporary directory"
    );
    remove(&fixture);
}

/// A repository whose settings turn final-newline off and configure `markdown/autofix` as `setting`,
///  with that settings file committed in its base.
fn semantic_repository(
    fixture: &Fixture,
    setting: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        format!(
            "{{ \"policies\": {{ \"final-newline\": \"off\", \"markdown/autofix\": {setting} }} }}\n"
        ),
    )
    .expect("configuration");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "monochromatic-git-policy-cli.config.jsonc"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=settings"],
    );
    return repo;
}

/// The semantic-line-breaks setting this control configures.
const SEMANTIC_SETTING: &str = "[\"warn\", { \"rules\": [\"semantic-line-breaks\"] }]";

/// The words a worktree copy that changed or disappeared while a commit ran is reported with,
///  copied from the conflict arm of
///  `src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_completion.rs`.
const CHANGED_OR_DISAPPEARED: &str =
    "changed or disappeared while monochromatic-git-policy-cli completed the commit";

/// The long Markdown line and the bytes the linter makes of it.
const LONG_MARKDOWN: &[u8] = b"One sentence. Two sentence.\n";
const FIXED_MARKDOWN: &[u8] = b"One sentence.\nTwo sentence.\n";

/// The example Markdown file whose Rustdoc line comment makes the linked linter fail with status 2.
/// Why:
///  A commit must land it as typed,
///  because the owner's decision is that a commit sets missing line breaks and never refuses over them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unprocessable = readFileSync('unprocessable_markdown_example.txt', 'utf8');
/// ```
const UNPROCESSABLE_MARKDOWN: &str = include_str!(
    "../running_every_check_in_order/fixing_markdown_in_process/unprocessable_markdown_example.txt"
);

/// Run one wrapped commit in `repo` under the commit bound and return what the caller saw.
fn run_commit_with(
    fixture: &Fixture,
    path: &OsStr,
    repo: &Path,
    arguments: &[&str],
) -> Observed {
    return observe(
        bounded_for(
            fixture,
            fixture.root.join("bin/git").as_path(),
            path,
            COMMIT_BOUND_SECONDS,
        )
        .current_dir(repo)
        .args(arguments),
        b"",
    );
}

/// A semantic-line-breaks commit corrects the staged file and its worktree copy.
#[test]
fn a_semantic_commit_corrects_the_file_and_its_worktree_copy() {
    let fixture: Fixture = fixture("markdown-semantic-commit");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    std::fs::write(repo.join("a.md"), LONG_MARKDOWN).expect("a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=semantic"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        FIXED_MARKDOWN
    );
    assert_eq!(
        std::fs::read(repo.join("a.md")).expect("worktree"),
        FIXED_MARKDOWN
    );
    remove(&fixture);
}

/// A partly staged file's commit takes the correction in the index
///  while the worktree copy with its unstaged edit stays as it was,
///  as final-newline handles it.
#[test]
fn a_semantic_commit_corrects_a_partly_staged_file_without_overwriting_its_worktree() {
    let fixture: Fixture = fixture("markdown-semantic-partial");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    std::fs::write(repo.join("a.md"), LONG_MARKDOWN).expect("staged bytes");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    let worktree: &[u8] = b"One sentence. Two sentence.\nUnstaged edit.\n";
    std::fs::write(repo.join("a.md"), worktree).expect("worktree bytes");
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=partial"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        FIXED_MARKDOWN
    );
    assert_eq!(
        std::fs::read(repo.join("a.md")).expect("worktree"),
        worktree
    );
    remove(&fixture);
}

/// What:
///  A file with a staged change in one paragraph and an unstaged change far from it:
///  the commit lands the corrected staged bytes while the working copy keeps every unstaged byte.
/// Why:
///  Losing text a person wrote and did not stage is the worst thing this policy could do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // staged = corrected(staged); worktree = worktree_before
/// ```
#[test]
fn a_semantic_commit_keeps_a_far_apart_unstaged_hunk_and_commits_only_the_staged_correction() {
    let fixture: Fixture = fixture("markdown-semantic-far-apart");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    let base: &[u8] = b"# Title\n\nFirst paragraph.\n\nLast paragraph.\n";
    let staged_bytes: &[u8] = b"# Title\n\nOne sentence. Two sentence.\n\nLast paragraph.\n";
    let worktree_before: &[u8] =
        b"# Title\n\nOne sentence. Two sentence.\n\nLast paragraph.\n\nUnstaged. Another sentence.\n";
    let committed_bytes: &[u8] = b"# Title\n\nOne sentence.\nTwo sentence.\n\nLast paragraph.\n";
    std::fs::write(repo.join("a.md"), base).expect("base a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base a.md"],
    );
    std::fs::write(repo.join("a.md"), staged_bytes).expect("staged a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    std::fs::write(repo.join("a.md"), worktree_before).expect("worktree a.md");
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=far apart"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        committed_bytes,
        "the committed file holds the corrected staged hunks"
    );
    assert_eq!(
        std::fs::read(repo.join("a.md")).expect("worktree"),
        worktree_before,
        "the working copy keeps its unstaged hunk far from the staged change"
    );
    remove(&fixture);
}

/// What:
///  An unstaged change inside the very paragraph whose line breaks the commit sets:
///  the commit lands the corrected staged paragraph while the working copy keeps its own bytes.
/// Why:
///  A correction that reaches one paragraph must never reach the neighbouring unstaged text in that paragraph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // staged = corrected(staged); worktree = worktree_before
/// ```
#[test]
fn a_semantic_commit_keeps_an_unstaged_hunk_in_the_paragraph_it_breaks() {
    let fixture: Fixture = fixture("markdown-semantic-same-paragraph");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    let staged_bytes: &[u8] = b"# Title\n\nOne sentence. Two sentence.\n";
    let worktree_before: &[u8] = b"# Title\n\nOne sentence. Two sentence. Unstaged tail.\n";
    let committed_bytes: &[u8] = b"# Title\n\nOne sentence.\nTwo sentence.\n";
    std::fs::write(repo.join("a.md"), staged_bytes).expect("staged a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    std::fs::write(repo.join("a.md"), worktree_before).expect("worktree a.md");
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=same paragraph"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        committed_bytes,
        "the committed file holds the corrected staged paragraph only"
    );
    assert_eq!(
        std::fs::read(repo.join("a.md")).expect("worktree"),
        worktree_before,
        "the working copy keeps its unstaged text in the corrected paragraph"
    );
    remove(&fixture);
}

/// What:
///  A commit that names a path stages the whole working file,
///  sets its line breaks and keeps every word:
///  the working copy and the committed file both hold the corrected whole file.
/// Why:
///  An explicit-path commit is defined by the bytes in the working copy,
///  so its correction must keep those words too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // staged = corrected(worktree_before); worktree = corrected(worktree_before)
/// ```
#[test]
fn a_semantic_path_commit_corrects_the_whole_worktree_file_and_keeps_its_text() {
    let fixture: Fixture = fixture("markdown-semantic-with-path");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    let base: &[u8] = b"# Title\n\nFirst paragraph.\n\nLast paragraph.\n";
    let worktree_before: &[u8] =
        b"# Title\n\nOne sentence. Two sentence.\n\nLast paragraph.\n\nUnstaged. Another sentence.\n";
    let committed_bytes: &[u8] =
        b"# Title\n\nOne sentence.\nTwo sentence.\n\nLast paragraph.\n\nUnstaged.\nAnother sentence.\n";
    std::fs::write(repo.join("a.md"), base).expect("base a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base a.md"],
    );
    std::fs::write(repo.join("a.md"), worktree_before).expect("worktree a.md");
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--quiet", "--message=with path", "--", "a.md"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        committed_bytes,
        "the committed file holds the corrected whole working file"
    );
    assert_eq!(
        std::fs::read(repo.join("a.md")).expect("worktree"),
        committed_bytes,
        "the working copy holds the corrected whole file"
    );
    remove(&fixture);
}

/// What:
///  A file staged with a changed long line and then deleted from the working folder:
///  the commit lands the corrected staged bytes and the deletion in the working folder stays.
/// Why:
///  A commit must never recreate a working copy a person deleted,
///  and must still correct what they staged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // missing before and after; HEAD holds corrected(staged)
/// ```
#[test]
fn a_semantic_commit_keeps_a_file_deleted_from_the_worktree_deleted() {
    let fixture: Fixture = fixture("markdown-semantic-deleted-worktree");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    let staged_bytes: &[u8] = b"# Title\n\nOne sentence. Two sentence.\n";
    let committed_bytes: &[u8] = b"# Title\n\nOne sentence.\nTwo sentence.\n";
    std::fs::write(repo.join("a.md"), staged_bytes).expect("staged a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    std::fs::remove_file(repo.join("a.md")).expect("remove worktree a.md");
    assert!(
        !repo.join("a.md").exists(),
        "the working copy starts deleted"
    );
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &[
            "commit",
            "--no-only",
            "--quiet",
            "--message=deleted worktree",
        ],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        committed_bytes,
        "the committed file holds the corrected staged bytes"
    );
    assert!(
        !repo.join("a.md").exists(),
        "the working copy stays deleted after the commit"
    );
    remove(&fixture);
}

/// What:
///  A commit naming a path whose worktree copy was deleted after staging records that deletion,
///  and leaves the working copy deleted.
/// Why:
///  An explicit-path commit takes the working copy as it is,
///  including a deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // missing before and after; HEAD has no a.md
/// ```
#[test]
fn a_semantic_path_commit_of_a_file_deleted_from_the_worktree_records_the_deletion() {
    let fixture: Fixture = fixture("markdown-semantic-path-deleted-worktree");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    std::fs::write(
        repo.join("a.md"),
        b"# Title\n\nOne sentence. Two sentence.\n",
    )
    .expect("base a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base a.md"],
    );
    std::fs::write(
        repo.join("a.md"),
        b"# Title\n\nOne sentence. Two sentence.\n",
    )
    .expect("staged a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    std::fs::remove_file(repo.join("a.md")).expect("remove worktree a.md");
    assert!(
        !repo.join("a.md").exists(),
        "the working copy starts deleted"
    );
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--quiet", "--message=path deletion", "--", "a.md"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(
            &fixture,
            repo.as_path(),
            &["ls-tree", "--name-only", "HEAD", "--", "a.md"]
        )
        .stdout,
        Vec::<u8>::new(),
        "the commit records no a.md"
    );
    assert!(
        !repo.join("a.md").exists(),
        "the working copy stays deleted after the commit"
    );
    remove(&fixture);
}

/// A partly staged file's commit sets the line breaks of its staged text
///  without announcing a change or disappearance that did not happen while the commit ran.
/// Why:
///  The worktree copy was already different before the commit began,
///  so the commit must not tell the person that it changed or disappeared while the commit completed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // staged = LONG_MARKDOWN; worktree = worktree_before; commit; expect(stderr not to include CHANGED_OR_DISAPPEARED)
/// ```
#[test]
fn a_semantic_commit_of_a_partly_staged_file_announces_nothing_changed_or_disappeared() {
    let fixture: Fixture = fixture("markdown-semantic-partial-quiet");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    let worktree: &[u8] = b"One sentence. Two sentence.\nUnstaged edit.\n";
    std::fs::write(repo.join("a.md"), LONG_MARKDOWN).expect("staged a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    std::fs::write(repo.join("a.md"), worktree).expect("worktree a.md");
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=partial quiet"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    let stderr: String = String::from_utf8_lossy(&committed.stderr).into_owned();
    assert!(
        !stderr.contains(CHANGED_OR_DISAPPEARED),
        "the worktree copy differed before the commit began: {stderr}"
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        FIXED_MARKDOWN,
        "the committed file holds the corrected staged bytes"
    );
    assert_eq!(
        std::fs::read(repo.join("a.md")).expect("worktree"),
        worktree,
        "the working copy keeps its unstaged edit"
    );
    remove(&fixture);
}

/// A file deleted from the working folder before its commit
///  is committed with its corrected staged bytes and with no report that it changed or disappeared.
/// Why:
///  The deletion existed before the commit began,
///  so nothing changed during the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // staged = LONG_MARKDOWN; a.md removed; commit; expect(stderr not to include CHANGED_OR_DISAPPEARED)
/// ```
#[test]
fn a_semantic_commit_of_a_file_deleted_from_the_worktree_announces_nothing_changed_or_disappeared()
{
    let fixture: Fixture = fixture("markdown-semantic-deleted-quiet");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    std::fs::write(repo.join("a.md"), LONG_MARKDOWN).expect("staged a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    std::fs::remove_file(repo.join("a.md")).expect("remove worktree a.md");
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=deleted quiet"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    let stderr: String = String::from_utf8_lossy(&committed.stderr).into_owned();
    assert!(
        !stderr.contains(CHANGED_OR_DISAPPEARED),
        "the worktree copy was already gone before the commit began: {stderr}"
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        FIXED_MARKDOWN,
        "the committed file holds the corrected staged bytes"
    );
    assert!(
        !repo.join("a.md").exists(),
        "the working copy stays deleted after the commit"
    );
    remove(&fixture);
}

/// A worktree copy edited while the commit runs is kept
///  and reported as one that changed or disappeared.
/// Why:
///  That edit really happened while the commit completed,
///  so the person must be told where their bytes are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stage LONG_MARKDOWN; hold commit before landing; edit a.md; release; expect(stderr to include CHANGED_OR_DISAPPEARED)
/// ```
#[test]
fn a_semantic_commit_announces_a_worktree_copy_edited_while_it_runs() {
    let fixture: Fixture = fixture("markdown-semantic-edited-during-commit");
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    std::fs::write(repo.join("a.md"), LONG_MARKDOWN).expect("staged a.md");
    git(&fixture, repo.as_path(), &["add", "--", "a.md"]);
    let name: String = format!("msc-{}", std::process::id());
    let mut service: Running = start(&fixture, name.as_str());
    let markers: PathBuf = marker_directory(&fixture);
    let mut held: Held = held_commit(
        &fixture,
        repo.as_path(),
        name.as_str(),
        markers.as_path(),
        &Hold {
            arguments: &[
                "commit",
                "--no-only",
                "--quiet",
                "--message=edited during commit",
            ],
            stdin: None,
            environment: &[],
        },
    );
    wait_held(&mut held);
    let edited: &[u8] = b"An edit made while the commit ran.\n";
    std::fs::write(repo.join("a.md"), edited).expect("the edit while the commit runs");
    let ended: Ended = release(held);
    assert_eq!(ended.code, Some(0), "{}", ended.stderr);
    assert!(
        ended.stderr.contains(CHANGED_OR_DISAPPEARED),
        "the edit happened while the commit ran: {}",
        ended.stderr
    );
    assert!(
        ended.stderr.contains("a.md"),
        "the report names the copy: {}",
        ended.stderr
    );
    assert_eq!(
        std::fs::read(repo.join("a.md")).expect("worktree"),
        edited,
        "the edit made while the commit ran is kept"
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        FIXED_MARKDOWN,
        "the committed file holds the corrected staged bytes"
    );
    let _killed = service.kill();
    drop(service);
    remove(&fixture);
}

/// A merge commit takes over the sides' bytes and corrects nothing,
///  as final-newline does on the isolated merge path.
#[test]
fn a_merge_commit_takes_over_its_sides_and_corrects_nothing() {
    let fixture: Fixture = fixture("markdown-semantic-merge");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    std::fs::write(repo.join("main.txt"), b"main\n").expect("main.txt");
    git(&fixture, repo.as_path(), &["add", "--", "main.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "-c", "side"],
    );
    std::fs::write(repo.join("side.md"), LONG_MARKDOWN).expect("side.md");
    git(&fixture, repo.as_path(), &["add", "--", "side.md"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=side"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("other.txt"), b"other\n").expect("other.txt");
    git(&fixture, repo.as_path(), &["add", "--", "other.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=other"],
    );
    let merged: Observed = run_with(
        &fixture,
        &path,
        &repo,
        &["merge", "--no-ff", "--no-edit", "side"],
    );
    assert_eq!(
        merged.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&merged.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:side.md"]).stdout,
        LONG_MARKDOWN
    );
    assert_eq!(
        std::fs::read(repo.join("side.md")).expect("worktree"),
        LONG_MARKDOWN
    );
    remove(&fixture);
}

/// A file staged unchanged against the parent is not looked at,
///  while the changed file in the same commit is corrected.
#[test]
fn a_file_staged_unchanged_is_not_looked_at() {
    let fixture: Fixture = fixture("markdown-semantic-unchanged");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    std::fs::write(repo.join("unchanged.md"), LONG_MARKDOWN).expect("unchanged.md");
    git(&fixture, repo.as_path(), &["add", "--", "unchanged.md"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base file"],
    );
    std::fs::write(repo.join("changed.md"), LONG_MARKDOWN).expect("changed.md");
    git(&fixture, repo.as_path(), &["add", "--", "changed.md"]);
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=changed"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:unchanged.md"]).stdout,
        LONG_MARKDOWN
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:changed.md"]).stdout,
        FIXED_MARKDOWN
    );
    remove(&fixture);
}

/// A file the engine cannot read is committed as it was typed,
///  named by one line,
///  and another file of the same commit is still corrected.
#[test]
fn a_file_the_engine_cannot_handle_lands_as_typed_with_one_line_naming_it() {
    let fixture: Fixture = fixture("markdown-semantic-unreadable");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    let unreadable: &[u8] = b"One sentence. Two sentence. \xff\n";
    std::fs::write(repo.join("bad.md"), unreadable).expect("bad.md");
    std::fs::write(repo.join("good.md"), LONG_MARKDOWN).expect("good.md");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "bad.md", "good.md"],
    );
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=unreadable"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:bad.md"]).stdout,
        unreadable
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:good.md"]).stdout,
        FIXED_MARKDOWN
    );
    let stderr: String = String::from_utf8_lossy(&committed.stderr).into_owned();
    let named: Vec<&str> = stderr
        .lines()
        .filter(|line| {
            return line.contains("\"policy-incomplete\"") && line.contains("\"path\":\"bad.md\"");
        })
        .collect();
    assert_eq!(named.len(), 1, "{stderr}");
    assert!(named[0].contains("not valid UTF-8"), "{named:?}");
    remove(&fixture);
}

/// A Markdown file the linked linter cannot process is committed as it was typed,
///  named by one line,
///  and its worktree copy keeps every byte.
#[test]
fn a_commit_with_an_unprocessable_markdown_file_goes_through_and_keeps_it_as_typed() {
    let fixture: Fixture = fixture("markdown-semantic-unprocessable");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    let unprocessable: &[u8] = UNPROCESSABLE_MARKDOWN.as_bytes();
    std::fs::write(repo.join("f01318.md"), unprocessable).expect("f01318.md");
    git(&fixture, repo.as_path(), &["add", "--", "f01318.md"]);
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=unprocessable"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:f01318.md"]).stdout,
        unprocessable
    );
    assert_eq!(
        std::fs::read(repo.join("f01318.md")).expect("worktree"),
        unprocessable
    );
    let stderr: String = String::from_utf8_lossy(&committed.stderr).into_owned();
    let named: Vec<&str> = stderr
        .lines()
        .filter(|line| {
            return line.contains("\"policy-incomplete\"")
                && line.contains("\"path\":\"f01318.md\"");
        })
        .collect();
    assert_eq!(named.len(), 1, "{stderr}");
    assert!(
        named[0].contains("could not finish (exit status 2)"),
        "{named:?}"
    );
    remove(&fixture);
}

/// The repository's linter configuration exempts its ignored tree and its `off` files in a commit.
#[test]
fn a_semantic_commit_honours_the_repository_linter_configuration() {
    let fixture: Fixture = fixture("markdown-semantic-repository-config");
    let path: OsString = plain_path(&fixture);
    let repo: PathBuf = semantic_repository(&fixture, SEMANTIC_SETTING);
    std::fs::write(
        repo.join("monochromatic-lint.config.jsonc"),
        r#"[
          { "name": "ignored-trees", "ignores": ["ignored/"] },
          { "name": "markdown", "files": ["**/*.md", "**/*.mdx"],
            "rules": { "markdown/semantic-line-breaks": { "severity": "error" } } },
          { "name": "verbatim-license-texts", "files": ["notices/**"],
            "rules": { "markdown/semantic-line-breaks": { "severity": "off" } } }
        ]"#,
    )
    .expect("linter configuration");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "monochromatic-lint.config.jsonc"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=linter settings"],
    );
    std::fs::create_dir_all(repo.join("ignored")).expect("ignored directory");
    std::fs::create_dir_all(repo.join("notices")).expect("notices directory");
    std::fs::write(repo.join("ignored/a.md"), LONG_MARKDOWN).expect("ignored/a.md");
    std::fs::write(repo.join("notices/a.md"), LONG_MARKDOWN).expect("notices/a.md");
    std::fs::write(repo.join("a.md"), LONG_MARKDOWN).expect("a.md");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "ignored/a.md", "notices/a.md", "a.md"],
    );
    let committed: Observed = run_commit_with(
        &fixture,
        &path,
        &repo,
        &["commit", "--no-only", "--quiet", "--message=exemptions"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:ignored/a.md"]).stdout,
        LONG_MARKDOWN
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:notices/a.md"]).stdout,
        LONG_MARKDOWN
    );
    assert_eq!(
        git(&fixture, repo.as_path(), &["show", "HEAD:a.md"]).stdout,
        FIXED_MARKDOWN
    );
    remove(&fixture);
}
