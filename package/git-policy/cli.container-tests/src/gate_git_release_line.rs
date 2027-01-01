//! What:
//!  The gate's question to its test image's Git,
//!  and the log line or refusal made of the answer.
//! Why:
//!  The base image takes the distribution's current Git with every build,
//!  so a gate's log must say which release its tests called.
//!  The rented gate and the local container gate both ask and print through this module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const answer = await podman(gitReleaseQuestionOf({ image, limits }));
//! // console.log(gateGitLineOf({ image, answer }));
//! ```

/// What:
/// imports the wrapper's tested minimum release `MINIMUM_GIT_VERSION`.
/// Why:
/// the line names the release the wrapper itself compares with.
use git_policy_cli::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_version::MINIMUM_GIT_VERSION;
/// What:
/// imports the wrapper's reader of `git --version` output,
/// `parse_git_version`.
/// Why:
/// the line reads the release the way the wrapper reads it.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::git_version_cache::parse_git_version;

/// What:
///  `GATE_GIT_MARK` starts the gate log's line naming the Git release its tests call.
/// Why:
///  A reader finds it beside the `GATE-END=` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_GIT_MARK = 'GATE-GIT=';
/// ```
pub const GATE_GIT_MARK: &str = "GATE-GIT=";

/// What:
///  the `podman` words that ask a container of `image` for its Git release,
///  bounded by `limits`,
///  the words a gate container starts under (`--rm` and `--network=none` among them).
///  `&[String]` borrows the caller's list;
///  its sibling `Vec<String>` would take it away.
/// Why:
///  The container takes the image's own user and `PATH`,
///  so the `git` that answers is the one the tests call,
///  and it starts under the bounds the tests' containers start under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = ['run', ...limits, image, 'git', '--version'];
/// ```
pub fn git_release_question_of(
    image: &str,
    limits: &[String],
) -> Vec<String> {
    let mut words: Vec<String> = vec![String::from("run")];
    words.extend(limits.iter().cloned());
    words.extend([
        image.to_string(),
        String::from("git"),
        String::from("--version"),
    ]);
    return words;
}

/// What:
///  the gate log's Git line for an answered question,
///  or the sentence that ends a gate whose image did not answer.
///  `Result<String, String>` holds the line or that sentence.
/// Why:
///  A gate on an unknown Git proves nothing,
///  so a failed container and unreadable output both refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateGitLineOf({ image, status, stdout, stderr }): string; // throws the sentence
/// ```
pub fn gate_git_line_of(
    image: &str,
    status: Option<i32>,
    stdout: &str,
    stderr: &str,
) -> Result<String, String> {
    // What: `if let ... &&` takes the release only from a zero status and readable output.
    // Why:  a failed command may still have printed a version.
    //
    // In TS you'd write (pseudocode):
    // const release = status === 0 ? parseGitVersion(stdout) : undefined;
    if status == Some(0)
        && let Some(release) = parse_git_version(stdout.as_bytes())
    {
        return Ok(format!(
            "{GATE_GIT_MARK}{}.{}.{} MINIMUM_GIT_VERSION={}.{}.{}",
            release.0,
            release.1,
            release.2,
            MINIMUM_GIT_VERSION.0,
            MINIMUM_GIT_VERSION.1,
            MINIMUM_GIT_VERSION.2,
        ));
    }
    // What: `match` words the status, which is absent when a signal ended the command.
    // Why:  the sentence names what happened.
    //
    // In TS you'd write (pseudocode):
    // const ended = status ?? 'none';
    let ended: String = match status {
        Some(code) => code.to_string(),
        None => String::from("none"),
    };
    return Err(format!(
        "The test image {image} did not say which Git release it holds, so no test in that image is started: a gate on an unknown Git proves nothing. `git --version` in a container of it ended with status {ended}, printed {:?} and wrote {:?} to standard error.",
        stdout.trim(),
        stderr.trim(),
    ));
}
