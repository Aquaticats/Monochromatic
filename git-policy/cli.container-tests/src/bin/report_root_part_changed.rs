//! What:
//!  The command that answers whether the code root's modes reach changed between two versions or commits.
//! Why:
//!  Replacing root's copy costs one touch of a security key,
//!  so the release runs this before replacing it and replaces it only when a reached file changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exitCode = await reportRootPartChanged(process.argv.slice(2));
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser trait so the positional words become typed fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the plain Git query runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { PlainGit } from './rented-commit-git-query.ts';
/// ```
use git_policy_cli_container_tests::rented_commit_git_query::PlainGit;
/// Import the repository root finder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { repositoryRootOf } from './root-part-changed-git.ts';
/// ```
use git_policy_cli_container_tests::root_part_changed_git::repository_root_of;
/// Import the report functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { exitStatusOf, linesOf, rootPartAnswerOf } from './root-part-changed-report.ts';
/// ```
use git_policy_cli_container_tests::root_part_changed_report::{
    exit_status_of,
    lines_of,
    root_part_answer_of,
};
/// Import the process arguments and current folder readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv.slice(2); process.cwd();
/// ```
use std::env;
/// Import the exit status type so standard streams flush before exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// The two version or commit words this command takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RootPartCommand = { from: string; to: string };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "native.release.root-part",
    about = "Answers whether the source files root's modes reach changed between two versions or commits; exits 0 when none changed, 1 when a reached file changed, and 2 when the question could not be answered.",
    disable_version_flag = true
)]
struct RootPartCommand {
    /// The earlier released version or commit.
    from: String,
    /// The later released version or commit.
    to: String,
}

/// Run the command line and answer its exit status.
fn run_command_line(raw_args: &[String]) -> Result<i32, String> {
    // What: `clap_words` puts the program name first because clap reads it as the first vector item.
    // Why:  the caller passes only the words after the program name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['native.release.root-part', ...rawArgs];
    // ```
    let mut clap_words: Vec<String> = Vec::with_capacity(raw_args.len() + 1);
    clap_words.push(String::from("native.release.root-part"));
    clap_words.extend(raw_args.iter().cloned());
    let parsed: RootPartCommand = match RootPartCommand::try_parse_from(clap_words.as_slice()) {
        Ok(command) => command,
        Err(error) => return Err(error.to_string()),
    };
    let current: std::path::PathBuf = env::current_dir()
        .map_err(|error| return format!("could not read the current folder: {error}"))?;
    let repository: std::path::PathBuf = match repository_root_of(current.as_path()) {
        Some(found) => found,
        None => {
            return Err(format!(
                "{} is not inside a Git repository",
                current.display()
            ));
        }
    };
    let repository_text: String = repository.to_string_lossy().into_owned();
    let git: PlainGit = PlainGit::new();
    let answer = root_part_answer_of(
        &git,
        repository_text.as_str(),
        parsed.from.as_str(),
        parsed.to.as_str(),
    )?;
    for line in lines_of(&answer) {
        println!("{line}");
    }
    return Ok(exit_status_of(&answer));
}

/// Read the process words,
/// run the command and answer its exit status.
fn main() -> ExitCode {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    return match run_command_line(raw_args.as_slice()) {
        Ok(status) => {
            let code: u8 = u8::try_from(status).unwrap_or(2);
            ExitCode::from(code)
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    };
}
