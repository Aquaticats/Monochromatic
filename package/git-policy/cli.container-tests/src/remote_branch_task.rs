//! What:
//!  One rented action of a branch check:
//!  action words,
//!  log file names,
//!  the create-log tail and the account-full test.
//! Why:
//!  The TypeScript task names each step log and decides whether a failed
//!  create meant the account had no room for a machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { scriptActionOf, stepNameSlugOf, filterSlugOf, stepLogNameOf, accountIsFullOf } from './native-rented-branch-task.ts';
//! ```

/// Import JavaScript UTF-16 slicing.
use crate::module_index_text_units::js_slice;
/// Import the branch refusal type for a non-missing read error.
use crate::remote_branch_error::RemoteBranchError;
/// Import JavaScript whitespace trimming.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import file reading for the default create-log reader.
use std::fs;
/// Import the path join helper for the manifest path.
use std::path::Path;

/// How many trailing lines of the create log the account-full test adds.
const CREATE_LOG_TAIL_LINES: usize = 3;
/// How many characters a filter slug keeps.
const FILTER_SLUG_WIDTH: isize = 60;

/// The script action word one printed action names.
pub fn script_action_of(action: &str) -> String {
    // What: `test:binary` is the task's name while its script takes `test-binary`.
    // Why:  every other action word is unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // action === 'test:binary' ? 'test-binary' : action;
    // ```
    if action == "test:binary" {
        return String::from("test-binary");
    }
    return action.to_owned();
}

/// The lower-case slug a step's log file carries for its action.
pub fn step_name_slug_of(action: &str) -> String {
    // What: `slug` collects lowercase letters and single hyphens for non-lowercase runs.
    // Why:  the log file name replaces every run of non-lowercase characters with one hyphen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // action.replaceAll(/[^a-z]+/gu, '-');
    // ```
    let mut slug: String = String::new();
    // What: `in_gap` tracks whether a hyphen already stands for the current run.
    // Why:  a whole non-lowercase run becomes one hyphen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inGap = false;
    // ```
    let mut in_gap: bool = false;
    for character in action.chars() {
        if character.is_ascii_lowercase() {
            slug.push(character);
            in_gap = false;
        } else if !in_gap {
            slug.push('-');
            in_gap = true;
        }
    }
    return slug;
}

/// The slug a step's log file carries for its filter words.
pub fn filter_slug_of(filter_words: &[String]) -> String {
    // What: `joined` is the filter words joined by single spaces.
    // Why:  the scratch script built one slug from the joined filter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = filterWords.join(' ');
    // ```
    let joined: String = filter_words.join(" ");
    // What: `slug` replaces non-lowercase and non-underscore runs with one hyphen.
    // Why:  the filter slug keeps lowercase letters and underscores only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // joined.replaceAll(/[^a-z_]+/gu, '-');
    // ```
    let mut slug: String = String::new();
    // What: `in_gap` tracks an already written hyphen for the current run.
    // Why:  each run produces one hyphen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inGap = false;
    // ```
    let mut in_gap: bool = false;
    for character in joined.chars() {
        let allowed: bool = character.is_ascii_lowercase() || character == '_';
        if allowed {
            slug.push(character);
            in_gap = false;
        } else if !in_gap {
            slug.push('-');
            in_gap = true;
        }
    }
    // What: `js_slice` cuts the slug to sixty UTF-16 code units.
    // Why:  the TypeScript used `.slice(0, 60)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return slug.slice(0, 60);
    // ```
    return js_slice(slug.as_str(), 0, FILTER_SLUG_WIDTH);
}

/// The log file name one step writes.
pub fn step_log_name_of(
    backend_kind: &str,
    letters: &str,
    slot: &str,
    action: &str,
    filter_words: &[String],
) -> String {
    // What: `format!` builds the scratch script's base name.
    // Why:  logs from different backends, slots, actions and filters never collide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `${backendKind}-${letters}-${slot}-${stepNameSlugOf(action)}-${filterSlugOf(filterWords)}.log`
    // ```
    return format!(
        "{backend_kind}-{letters}-{slot}-{}-{}.log",
        step_name_slug_of(action),
        filter_slug_of(filter_words)
    );
}

/// The manifest of the branch worktree's own container-test crate,
/// which holds the program that runs one rented action.
pub fn task_manifest_path(worktree: &str) -> String {
    // What: `join` appends the package-relative manifest path.
    // Why:  the branch worktree may hold a different commit from this checkout,
    //  and the program finds the tree it copies from where it was built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // join(worktree, 'package', 'git-policy', 'cli.container-tests', 'Cargo.toml');
    // ```
    return Path::new(worktree)
        .join("package")
        .join("git-policy")
        .join("cli.container-tests")
        .join("Cargo.toml")
        .to_string_lossy()
        .into_owned();
}

/// The Cargo arguments that build and run one rented action of the branch worktree.
pub fn rented_task_args(
    worktree: &str,
    action: &str,
    backend_words: &[String],
    machine: &str,
    filter_words: &[String],
) -> Vec<String> {
    // What: `args` starts with Cargo's own words, then the action, backend words, machine and filters.
    // Why:  these are the words the package's rented tasks run (`BUILD`, `native.rented.*`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['run', ..., '--', scriptActionOf(action), ...backend.mvmArgumentWords, machine, ...filterWords]
    // ```
    let mut args: Vec<String> = Vec::from([
        String::from("run"),
        String::from("--locked"),
        String::from("--offline"),
        String::from("--quiet"),
        String::from("--manifest-path"),
        task_manifest_path(worktree),
        String::from("--bin"),
        String::from("manage_remote_machine"),
        String::from("--"),
    ]);
    args.push(script_action_of(action));
    for word in backend_words {
        args.push(word.clone());
    }
    args.push(machine.to_owned());
    for filter in filter_words {
        args.push(filter.clone());
    }
    return args;
}

/// Read one create log file as text.
pub fn read_file_text(path: &str) -> std::io::Result<String> {
    // What: `fs::read_to_string` reads the whole UTF-8 log text.
    // Why:  the account-full test reads the tail of the create log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await readFile(path, 'utf8');
    // ```
    return fs::read_to_string(path);
}

/// The output extended with the create log's last lines when the output names it.
fn output_with_create_log_of<F: Fn(&str) -> std::io::Result<String>>(
    text: &str,
    create_log_path: &str,
    read_log: &F,
) -> Result<(String, bool), RemoteBranchError> {
    // What: `named_the_log` checks whether the step output mentioned the create log.
    // Why:  the log tail is added only when the output pointed at it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namedTheLog = text.includes('mvm-create.log');
    // ```
    let named_the_log: bool = text.contains("mvm-create.log");
    if !named_the_log {
        return Ok((text.to_owned(), false));
    }
    // What: `read_log` reads the create log or reports a missing path.
    // Why:  a missing log adds no lines while another read failure propagates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { const log = await readLog(createLogPath); ... }
    // catch (error) { if (!isMissingPathError(error)) throw error; }
    // ```
    let log: String = match read_log(create_log_path) {
        Ok(content) => content,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok((text.to_owned(), true));
            }
            return Err(RemoteBranchError::plain(error.to_string()));
        }
    };
    // What: `trimmed` drops JavaScript whitespace before splitting lines.
    // Why:  the scratch test took the last three trimmed lines of the create log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = log.trim().split('\n').slice(-3).join('\n');
    // ```
    let trimmed: &str = trim_javascript_whitespace(log.as_str());
    // What: `lines` holds the trimmed log's lines in order.
    // Why:  the last three are joined back with newlines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = trimmed.split('\n');
    // ```
    let lines: Vec<&str> = trimmed.split('\n').collect();
    // What: `start` is the index of the first kept tail line.
    // Why:  JavaScript slice(-3) keeps up to the last three lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.slice(-3)
    // ```
    let start: usize = lines.len().saturating_sub(CREATE_LOG_TAIL_LINES);
    // What: `tail` joins the kept lines with newlines.
    // Why:  the extended text appends this tail directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // con;st tail = lines.slice(-3).join('\n');
    // ```
    let tail: String = lines[start..].join("\n");
    return Ok((format!("{text}{tail}"), true));
}

/// Whether one failed step's output says the account had no room for a machine.
pub fn account_is_full_of<F: Fn(&str) -> std::io::Result<String>>(
    text: &str,
    create_log_path: &str,
    read_log: F,
) -> Result<bool, RemoteBranchError> {
    // What: `(extended, named_the_log)` adds the create log tail when named.
    // Why:  the account-full decision reads both the output and that tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { extended, namedTheLog } = await outputWithCreateLogOf({ text, createLogPath, readLog });
    // ```
    let (extended, named_the_log): (String, bool) =
        output_with_create_log_of(text, create_log_path, &read_log)?;
    if extended.contains("quota exceeded") || extended.contains("processors are all in use") {
        return Ok(true);
    }
    // What: `from_log` is the text starting at the last mention of the create log.
    // Why:  the failure sentence is checked only after that mention.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromLog = extended.slice(extended.lastIndexOf('mvm-create.log'));
    // ```
    let from_log: &str = match extended.rfind("mvm-create.log") {
        Some(index) => &extended[index..],
        None => "",
    };
    return Ok(named_the_log
        && extended.contains("create step exited")
        && !from_log.contains("failed:"));
}

/// Account-full test reading the create log from disk.
pub fn account_is_full_of_file(
    text: &str,
    create_log_path: &str,
) -> Result<bool, RemoteBranchError> {
    // What: `account_is_full_of` uses the default file reader.
    // Why:  production steps read the worktree's create log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await accountIsFullOf({ text, createLogPath });
    // ```
    return account_is_full_of(text, create_log_path, read_file_text);
}
