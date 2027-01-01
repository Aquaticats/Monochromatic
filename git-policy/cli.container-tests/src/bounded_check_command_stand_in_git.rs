//! What:
//!  Native stand-in `git` role for the bounded check command tests.
//! Why:
//!  The commit-line tests need no live repository or wrapper service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the stand-in git program of native-ts-checks.unit.test.ts
//! ```

/// Import the shared recording and output helpers.
///
/// What:
///     `append_json_line`,
///     `environment_text`,
///     `stand_in_directory` and `write_quietly` record and write output.
/// Why:
///     the git role shares fixture paths and recording with every stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shared helpers of the stand-in modules
/// ```
use crate::bounded_check_command_stand_in_scope_files::{
    append_json_line,
    environment_text,
    stand_in_directory,
    write_quietly,
};
/// Import serde's serializer for recorded calls.
///
/// What:
///     `Serialize` turns a recorded call object into JSON text.
/// Why:
///     the fixture reads `git.jsonl` records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(...)
/// ```
use serde::Serialize;
/// Import path types for the effective-directory resolution.
///
/// What:
///     `Path` borrows and `PathBuf` owns a resolved path.
/// Why:
///     `-C` moves the effective directory before the stand-in compares it with the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import `ExitCode` for the stand-in's status.
///
/// What:
///     `ExitCode` is the typed process exit status.
/// Why:
///     each git mode answers an explicit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exit(status)
/// ```
use std::process::ExitCode;

/// One recorded `git` call of the root-refusal stand-in.
///
/// What:
///     `RecordedGitRoot` records arguments,
///     effective directory and refusal flag;
///     its sibling a bare argument array would lose the path answer.
/// Why:
///     the CLI fixture checks the command ran at the checkout root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedGit = { args: string[]; effective: string; refused: boolean };
/// ```
#[derive(Serialize)]
struct RecordedGitRoot {
    /// Arguments after the program name.
    args: Vec<String>,
    /// Directory the command resolves to after `-C`.
    effective: String,
    /// Whether the stand-in refused the directory.
    refused: bool,
}

/// One recorded `git` call of the simple answer modes.
///
/// What:
///     `RecordedGitArgs` records only the argument array;
///     its sibling the root form adds fields those modes did not capture.
/// Why:
///     the captured answers cases compare arguments alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedGitArgs = { args: string[] };
/// ```
#[derive(Serialize)]
struct RecordedGitArgs {
    /// Arguments after the program name.
    args: Vec<String>,
}
/// Resolve a path lexically against a starting directory.
///
/// What:
///     joins a relative path and collapses `.` and `..` components without touching the filesystem.
/// Why:
///     the git root stand-in compares effective directories as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.resolve(base, value)
/// ```
fn lexical_resolve(
    base: &Path,
    value: &str,
) -> PathBuf {
    // What: `Path::new(value).is_absolute()` selects the starting path.
    // Why:  an absolute `-C` replaces the current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = path.isAbsolute(value) ? value : path.join(base, value);
    // ```
    let start: PathBuf = if Path::new(value).is_absolute() {
        // What: `PathBuf::from(value)` owns the absolute input.
        // Why:  the component loop normalizes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // value
        // ```
        PathBuf::from(value)
    } else {
        // What: `base.join(value)` appends a relative input.
        // Why:  `-C` moves relative to the previous directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // path.join(base, value)
        // ```
        base.join(value)
    };
    // What: `resolved` holds the normalized components.
    // Why:  `..` must cancel the previous component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = [];
    // ```
    let mut resolved: PathBuf = PathBuf::new();
    for component in start.components() {
        // What: `match component` handles parent and normal components.
        // Why:  `.` is skipped and `..` removes one preceding normal component.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (component === '..') resolved.pop(); else if (component !== '.') resolved.push(component);
        // ```
        match component {
            std::path::Component::ParentDir => {
                // What: `resolved.pop()` cancels the last normal component.
                // Why:  `..` resolves lexically.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // resolved.pop();
                // ```
                resolved.pop();
            }
            std::path::Component::CurDir => {}
            other => {
                // What: `.push(other.as_os_str())` appends one normal component.
                // Why:  the path stays absolute or relative as it began.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // resolved.push(component);
                // ```
                resolved.push(other.as_os_str());
            }
        }
    }
    return resolved;
}

/// Act as the stand-in `git` program.
///
/// What:
///     records its arguments and,
///     in root-refusal mode,
///     the effective directory and refusal flag,
///     then answers the fixed commit,
///     empty output,
///     fatal failure or wrapper refusal the fixture asks for.
/// Why:
///     the CLI commit-line tests need no live repository or wrapper service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInGit = `...`;
/// ```
pub fn git(arguments: &[String]) -> ExitCode {
    // What: `directory` is the fixture recording folder.
    // Why:  the git call log lives there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = process.env.CHECK_STAND_IN_DIR;
    // ```
    let directory: PathBuf = stand_in_directory();
    // What: `mode` chooses the stand-in's answer.
    // Why:  one helper serves root-refusal,
    // nothing,
    // no-commit and ordinary answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = process.env.CHECK_TEST_GIT_MODE ?? 'answers';
    // ```
    let mode: String = environment_text("BOUNDED_CHECK_COMMAND_GIT_MODE");
    if mode == "root-refusal" {
        // What: `effective` starts at the stand-in's current directory.
        // Why:  `-C` moves it before the commit query runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let effective = process.cwd();
        // ```
        let mut effective: PathBuf = match std::env::current_dir() {
            Ok(path) => path,
            Err(_error) => PathBuf::new(),
        };
        // What: `index` walks the argument array.
        // Why:  each `-C` pair moves the effective directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let at = 0; at < args.length; at += 1) { ... }
        // ```
        let mut index: usize = 0;
        while index < arguments.len() {
            // What: `if arguments[index] == "-C"` reads the next directory.
            // Why:  Git resolves `-C` before other arguments.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (args[at] === '-C' && at + 1 < args.length) { effective = path.resolve(effective, args[at + 1]); at += 1; }
            // ```
            if arguments[index] == "-C"
                && let Some(directory_word) = arguments.get(index + 1)
            {
                // What: `lexical_resolve` moves the effective directory.
                // Why:  the path comparison matches the wrapper rule.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // effective = path.resolve(effective, args[at + 1]);
                // ```
                effective = lexical_resolve(effective.as_path(), directory_word.as_str());
                index += 1;
            }
            index += 1;
        }
        // What: `root` is the checkout root the fixture names.
        // Why:  the stand-in refuses any other effective directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = path.resolve(process.env.CHECK_TEST_GIT_ROOT ?? '');
        // ```
        let root: PathBuf = lexical_resolve(
            Path::new("/"),
            environment_text("BOUNDED_CHECK_COMMAND_GIT_ROOT").as_str(),
        );
        // What: `refused` is true when the effective directory is not the root.
        // Why:  this stands in for the wrapper's require-root rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refused = effective !== root;
        // ```
        let refused: bool = effective != root;
        // What: `record` holds the arguments, effective directory and refusal.
        // Why:  tests assert every call ran from the checkout root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = { args, effective, refused };
        // ```
        let record = RecordedGitRoot {
            args: arguments.to_vec(),
            effective: effective.to_string_lossy().into_owned(),
            refused,
        };
        // What: `append_json_line` records this call in `git.jsonl`.
        // Why:  the fixture reads the root-refusal call shapes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.appendFileSync(path.join(directory, 'git.jsonl'), JSON.stringify(record) + '\n');
        // ```
        append_json_line(directory.as_path(), "git.jsonl", &record);
        if refused {
            // What: writes the wrapper-shaped refusal to standard error.
            // Why:  the stand-in behaves as the wrapper away from the root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('monochromatic-git-policy-cli: not at the root of the git repository.\n');
            // ```
            write_quietly(
                std::io::stderr(),
                b"monochromatic-git-policy-cli: not at the root of the git repository.\n",
            );
            return ExitCode::from(1);
        }
        // What: writes the fixture short commit to standard output.
        // Why:  the commit line prints this word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write('abcdef1234\n');
        // ```
        write_quietly(std::io::stdout(), b"abcdef1234\n");
        return ExitCode::SUCCESS;
    }
    // What: `record` holds only the argument array for the simple modes.
    // Why:  those captured cases carry no effective directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(path.join(directory, 'git.jsonl'), JSON.stringify({ args }) + '\n');
    // ```
    let record = RecordedGitArgs {
        args: arguments.to_vec(),
    };
    append_json_line(directory.as_path(), "git.jsonl", &record);
    if mode == "nothing" {
        // What: writes the fatal refusal to standard error.
        // Why:  the CLI prints Git's reason in place of a commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write('fatal: the stand-in git cannot answer: it was told to answer nothing at all\n');
        // ```
        write_quietly(
            std::io::stderr(),
            b"fatal: the stand-in git cannot answer: it was told to answer nothing at all\n",
        );
        return ExitCode::from(128);
    }
    if mode == "no-commit" {
        // What: `return ExitCode::SUCCESS` answers zero with no output.
        // Why:  the CLI reports that Git named no commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(0);
        // ```
        return ExitCode::SUCCESS;
    }
    // What: writes the fixed short commit.
    // Why:  the default answer names a commit without a repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout.write('abcdef1234\n');
    // ```
    write_quietly(std::io::stdout(), b"abcdef1234\n");
    return ExitCode::SUCCESS;
}
