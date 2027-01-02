//! What:
//!     The bounded fetch of the pushed commit and the removal of ignored files.
//! Why:
//!     A stuck transfer must end and retry on the machine itself,
//!     and a kept checkout must hold nothing a later test could read from another commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-fetch-retry.ts and remove-ignored-files-no-tool-checks.ts
//! ```

/// What:
///     Import the fetch limits.
/// Why:
///     Each try gives Git the same low-speed bound today's program gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_FETCH_BOUNDS } from './commit-fetch-retry.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::{
    RUN_COMMIT_FETCH_ATTEMPTS,
    RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV,
    RUN_COMMIT_FETCH_LOW_SPEED_TIME_SECONDS,
    RUN_COMMIT_FETCH_RENTED_LOW_SPEED_LIMIT_BYTES_PER_SECOND,
};

/// What:
///     The POSIX shell lines that bound and retry one guest fetch of the pushed commit.
/// Why:
///     Each attempt removes a half-written shallow lock,
///     prints one line on failure,
///     and the last failure ends the script so its trap reports the command as not started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitFetchLinesOf({ commit, dir, git, lowSpeedLimitBytesPerSecond }) {
///   return [
///     `fetch_low_speed_time="\${${RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV}:-60}"`,
///     'fetch_attempt=1',
///     'while [ "$fetch_attempt" -le 3 ]; do',
///     '  ...',
///     'done',
///   ];
/// }
/// ```
pub(crate) fn run_commit_fetch_lines_of(
    commit: &str,
    dir: &str,
    git: &str,
    low_speed_limit_bytes_per_second: Option<u32>,
) -> Vec<String> {
    let limit: u32 = match low_speed_limit_bytes_per_second {
        Some(value) => value,
        None => RUN_COMMIT_FETCH_RENTED_LOW_SPEED_LIMIT_BYTES_PER_SECOND,
    };
    let shallow_lock: String = format!("{dir}/.git/shallow.lock");
    let attempts: u32 = RUN_COMMIT_FETCH_ATTEMPTS;
    return vec![
        format!(
            "fetch_low_speed_time=\"${{{RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV}:-{}}}\"",
            RUN_COMMIT_FETCH_LOW_SPEED_TIME_SECONDS
        ),
        String::from("fetch_attempt=1"),
        String::from("fetch_succeeded=0"),
        format!("while [ \"$fetch_attempt\" -le {attempts} ]; do"),
        format!("  rm --force {shallow_lock}"),
        format!(
            "  if GIT_HTTP_LOW_SPEED_LIMIT={} GIT_HTTP_LOW_SPEED_TIME=\"$fetch_low_speed_time\" {} -C {} fetch --quiet --depth=1 origin {}; then",
            limit, git, dir, commit
        ),
        String::from("    if [ \"$fetch_attempt\" -gt 1 ]; then"),
        format!(
            "      printf '%s\\n' \"mvm run-commit: fetch attempt $fetch_attempt of {attempts} succeeded\" >&2"
        ),
        String::from("    fi"),
        String::from("    fetch_succeeded=1"),
        String::from("    break"),
        String::from("  else"),
        String::from("    fetch_status=$?"),
        format!("    if [ \"$fetch_attempt\" -lt {attempts} ]; then"),
        format!(
            "      printf '%s\\n' \"mvm run-commit: fetch attempt $fetch_attempt of {attempts} failed with exit status $fetch_status; trying again\" >&2"
        ),
        String::from("    else"),
        format!(
            "      printf '%s\\n' \"mvm run-commit: fetch attempt $fetch_attempt of {attempts} failed with exit status $fetch_status; giving up\" >&2"
        ),
        String::from("    fi"),
        String::from("  fi"),
        String::from("  fetch_attempt=$((fetch_attempt + 1))"),
        String::from("done"),
        String::from("if [ \"$fetch_succeeded\" -ne 1 ]; then"),
        String::from("  exit 1"),
        String::from("fi"),
    ];
}

/// What:
///     One folder-name pattern of the case arm that keeps an ignored folder whole.
/// Why:
///     The shell case arm lists a pattern for every tool folder that stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stayingFolderPattern(name: string): string { return `*/${name}/`; }
/// ```
fn staying_folder_pattern(name: &&str) -> String {
    return format!("*/{name}/");
}

/// What:
///     One guard of the case arm that keeps a Gradle build folder whole.
/// Why:
///     A build folder beside a Gradle build file is compared by its tool and stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gradleBuildGuard(name: string): string { return `test -e "${'${path%build/'}${name}"`; }
/// ```
fn gradle_build_guard(name: &&str) -> String {
    return format!("test -e \"${{path%build/}}{name}\"");
}

/// What:
///     The shell line that removes every ignored path except what its own tool checks.
/// Why:
///     `node_modules`,
///     Cargo's `target`,
///     Pants',
///     Gradle's and Kotlin's folders stay whole,
///     because their tool compares them with the sources,
///     while every other ignored file goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeIgnoredFilesNoToolChecksLineOf({ dir, git }) {
///   return `( cd ${dir} && ${git} ls-files --others --ignored --exclude-standard --directory -z | xargs ... )`;
/// }
pub(crate) fn remove_ignored_files_no_tool_checks_line_of(
    dir: &str,
    git: &str,
) -> String {
    let staying: String = ["node_modules", "target", ".pants.d", ".gradle", ".kotlin"]
        .iter()
        .map(staying_folder_pattern)
        .collect::<Vec<String>>()
        .join("|");
    let gradles: String = ["build.gradle", "build.gradle.kts"]
        .iter()
        .map(gradle_build_guard)
        .collect::<Vec<String>>()
        .join(" || ");
    return format!(
        "( cd {} && {} ls-files --others --ignored --exclude-standard --directory -z | xargs --null --no-run-if-empty sh -c 'for path do case \"/$path\" in {}) continue;; */build/) if {}; then continue; fi;; esac; rm --recursive --force -- \"$path\" || exit 1; done' sh )",
        dir, git, staying, gradles
    );
}
