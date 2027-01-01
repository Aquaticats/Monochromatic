//! What:
//!     The environment lines both two-phase scripts export:
//!     home,
//!     Rust folders,
//!     toolchain path and a run-local empty global Git configuration file.
//! Why:
//!     Setup and command must see the same folders and Git settings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommitEnvironmentLinesOf in run-commit-phase-scripts.ts
//! ```

/// What:
///     Import the Rustup home of the installed development tools.
/// Why:
///     RUSTUP_HOME is written unquoted from this fixed guest path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEV_TOOLS_RUSTUP_HOME } from '../../dev-tools-recipe-paths.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::DEV_TOOLS_RUSTUP_HOME;

/// What:
///     Import the POSIX quoting rule.
/// Why:
///     Each folder the environment names is quoted as one shell word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phaseQuotedWord(word: string): string { return `'${word.replaceAll("'", `'\\''`)}'`; }
/// ```
use crate::scripts_that_run_in_the_machine::shell_words_and_guest_paths::posix_quoted_word;

/// What:
///     The environment lines both phases export.
/// Why:
///     HOME,
///     Cargo's folder,
///     the toolchain path and the run's empty global Git configuration
///     must reach both setup and the caller's command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitEnvironmentLinesOf({ gitConfigPath, home, repositoryDir }): readonly string[] {
///   return [
///     `export HOME=${phaseQuotedWord(home)}`,
///     `export CARGO_HOME=${phaseQuotedWord(`${home}/.cargo`)}`,
///     `export RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME}`,
///     `export PATH=${...}`,
///     `export GIT_CONFIG_GLOBAL=${phaseQuotedWord(gitConfigPath)}`,
///     'export GIT_CONFIG_NOSYSTEM=1',
///     'export GIT_TERMINAL_PROMPT=0',
///     'export GIT_LFS_SKIP_SMUDGE=1',
///   ];
/// }
/// ```
pub(crate) fn run_commit_environment_lines_of(
    git_config_path: &str,
    home: &str,
    repository_dir: &str,
) -> Vec<String> {
    return vec![
        format!("export HOME={}", posix_quoted_word(home)),
        format!(
            "export CARGO_HOME={}",
            posix_quoted_word(format!("{home}/.cargo").as_str())
        ),
        format!("export RUSTUP_HOME={DEV_TOOLS_RUSTUP_HOME}"),
        format!(
            "export PATH={}:{}:/usr/local/bin:/opt/mvm-dev-tools/bin:/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin",
            posix_quoted_word(format!("{home}/.local/bin").as_str()),
            posix_quoted_word(format!("{repository_dir}/node_modules/.bin").as_str())
        ),
        format!(
            "export GIT_CONFIG_GLOBAL={}",
            posix_quoted_word(git_config_path)
        ),
        String::from("export GIT_CONFIG_NOSYSTEM=1"),
        String::from("export GIT_TERMINAL_PROMPT=0"),
        String::from("export GIT_LFS_SKIP_SMUDGE=1"),
    ];
}
