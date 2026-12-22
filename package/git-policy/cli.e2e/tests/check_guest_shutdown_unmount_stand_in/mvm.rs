//! What:
//!  The inert `mvm` stand-in verbs for the shutdown-unmount driver controls.
//! Why:
//!  Listings,
//!  pushes,
//!  pulls and guest exec commands are answered from each case's answer file
//!  without a guest,
//!  VM,
//!  container service,
//!  network,
//!  provider or shell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verb = args.find((word) => verbs.includes(word)) ?? '';
//! ```

/// Import the shared answer readers and call recorder.
/// What:
///     The record helpers read answers,
///     record the invocation and write both streams.
/// Why:
///     Every mvm verb uses the same answer and recording rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAnswers, recordCall } from './records.ts';
/// ```
use crate::records::{
    RecordedCall,
    answer_value,
    integer_answer,
    read_answers,
    record_call,
    text_answer,
    write_standard_error,
    write_standard_output,
};

/// Import the explicit file-mode option.
/// What:
///     `OpenOptionsExt::mode` states the pulled file's mode explicitly.
/// Why:
///     The captured fixture records pulled file modes as `644`,
///     independent of the test process's umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, content, { mode: 0o644 });
/// ```
use std::os::unix::fs::OpenOptionsExt;

/// Import filesystem operations.
/// What:
///     `create_dir_all` makes the stand-in shared folder,
///     `copy` copies pushed files and `OpenOptions` writes pulled files.
/// Why:
///     The mvm stand-in reproduces filesystem effects without a real guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    copy,
    create_dir_all,
};

/// Import standard I/O writing.
/// What:
///     `Write` writes the pulled file's bytes.
/// Why:
///     The pulled file content is read back by the driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(destination, readFileSync(source));
/// ```
use std::io::Write;

/// Import the borrowed path type.
/// What:
///     `Path` tests whether a shared file exists.
/// Why:
///     A missing shared file is the absent-log answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// existsSync(source);
/// ```
use std::path::Path;

/// Import the JSON value type.
/// What:
///     `Value` holds the case's answers object.
/// Why:
///     Every verb reads its answers from that one document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answersPath, 'utf8'));
/// ```
use serde_json::Value;

/// Import the shared POSIX base-name and join helpers.
/// What:
///     `basename_posix` and `join_posix` reproduce Node's path rules for the
///     shared paths.
/// Why:
///     The TypeScript stand-in spelled paths with `path.join` and `path.basename`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename, join } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::{
    basename_posix,
    join_posix,
};

/// What:
///  Replace every guest shared-folder mention with the fixture folder.
/// Why:
///  The stand-in machine keeps `/mnt/shared` files in a disposable host folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('/mnt/shared').join(sharedFolder);
/// ```
fn in_machine(
    text: &str,
    shared_folder: &str,
) -> String {
    return text.replace("/mnt/shared", shared_folder);
}

/// What:
///  Answer one list command from its configured answer.
/// Why:
///  The listing cases pin unreadable and read listings through stdout,
///  stderr and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = answers.list ?? { status: 0, stdout: '' };
/// ```
fn answer_list(answers: &Value) -> Result<i32, String> {
    let Some(answer) = answer_value(answers, "list") else {
        return Ok(0);
    };
    let stdout_text: &str = text_answer(answer, "stdout");
    let stderr_text: &str = text_answer(answer, "stderr");
    write_standard_output(stdout_text)?;
    write_standard_error(stderr_text)?;
    return Ok(integer_answer(answer, "status").unwrap_or(0));
}

/// What:
///  Answer one `mvm push` by copying the named host file into the shared folder.
/// Why:
///  The driver pushes its snapshot,
///  scripts and logs through this verb.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyFileSync(args[args.length - 2], join(sharedFolder, basename(args[args.length - 1])));
/// ```
fn answer_push(
    args: &[String],
    shared_folder: &str,
    answers: &Value,
) -> Result<i32, String> {
    let push_status: Option<i32> = integer_answer(answers, "pushStatus");
    if let Some(status) = push_status {
        write_standard_error("stand-in push refusal\n")?;
        return Ok(status);
    }
    let from_index: Option<usize> = args.len().checked_sub(2);
    let to_index: Option<usize> = args.len().checked_sub(1);
    let (Some(from_at), Some(to_at)) = (from_index, to_index) else {
        return Err(String::from("mvm push needs a source and destination"));
    };
    let Some(from_word) = args.get(from_at) else {
        return Err(String::from("mvm push needs a source"));
    };
    let Some(to_word) = args.get(to_at) else {
        return Err(String::from("mvm push needs a destination"));
    };
    let destination_name: String = basename_posix(to_word.as_str());
    let destination: String = join_posix(&[shared_folder.to_owned(), destination_name]);
    if let Err(error) = create_dir_all(shared_folder) {
        return Err(format!("the shared folder could not be made: {error}"));
    }
    if let Err(error) = copy(from_word.as_str(), destination.as_str()) {
        return Err(format!("the push could not copy the file: {error}"));
    }
    return Ok(0);
}

/// What:
///  Answer one `mvm pull` by copying a shared file into the host log folder.
/// Why:
///  The pull failed-or-absent distinction and pulled file modes are pinned by
///  the captured cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = join(sharedFolder, basename(args[args.length - 2]));
/// if (!existsSync(source)) { process.stderr.write('cat: no such file\n'); process.exitCode = 1; }
/// else writeFileSync(args[args.length - 1], readFileSync(source));
/// ```
fn answer_pull(
    args: &[String],
    shared_folder: &str,
    answers: &Value,
) -> Result<i32, String> {
    let pull_status: Option<i32> = integer_answer(answers, "pullStatus");
    if let Some(status) = pull_status {
        write_standard_error("stand-in pull refusal\n")?;
        return Ok(status);
    }
    let source_index: Option<usize> = args.len().checked_sub(2);
    let destination_index: Option<usize> = args.len().checked_sub(1);
    let (Some(source_at), Some(destination_at)) = (source_index, destination_index) else {
        return Err(String::from("mvm pull needs a source and destination"));
    };
    let Some(source_word) = args.get(source_at) else {
        return Err(String::from("mvm pull needs a source"));
    };
    let Some(destination_word) = args.get(destination_at) else {
        return Err(String::from("mvm pull needs a destination"));
    };
    let source_name: String = basename_posix(source_word.as_str());
    let source: String = join_posix(&[shared_folder.to_owned(), source_name]);
    if !Path::new(source.as_str()).exists() {
        write_standard_error("cat: no such file\n")?;
        return Ok(1);
    }
    let bytes: Vec<u8> = match std::fs::read(source.as_str()) {
        Ok(found) => found,
        Err(error) => return Err(format!("the pulled file could not be read: {error}")),
    };
    let mut file = match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o644)
        .open(destination_word.as_str())
    {
        Ok(opened) => opened,
        Err(error) => return Err(format!("the pulled file could not be opened: {error}")),
    };
    if let Err(error) = file.write_all(bytes.as_slice()) {
        return Err(format!("the pulled file could not be written: {error}"));
    }
    return Ok(0);
}

/// What:
///  Answer one `mvm exec` verb for the pool,
///  launcher,
///  tail,
///  file test or shared-folder command.
/// Why:
///  The stand-in never runs a guest shell script,
///  and answers each command shape the driver and its helpers issue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (verb === 'exec') { ... answer tail, test -e, install --directory and launch status ... }
/// ```
fn answer_exec(
    args: &[String],
    shared_folder: &str,
    answers: &Value,
) -> Result<i32, String> {
    let separator: Option<usize> = args.iter().position(|word| return word == "--");
    let after_dash: &[String] = match separator {
        Some(at) => &args[at + 1..],
        None => &args[..],
    };
    if after_dash.first().map(String::as_str) == Some("tail")
        && after_dash.get(1).map(String::as_str) == Some("--lines=1")
    {
        let file_word: &str = after_dash.get(2).map(String::as_str).unwrap_or("");
        let file_path: String = in_machine(file_word, shared_folder);
        if !Path::new(file_path.as_str()).exists() {
            write_standard_error("tail: cannot open\n")?;
            return Ok(1);
        }
        let bytes: Vec<u8> = match std::fs::read(file_path.as_str()) {
            Ok(found) => found,
            Err(error) => return Err(format!("the tailed log could not be read: {error}")),
        };
        let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
        let mut lines: Vec<&str> = text.split('\n').collect();
        if lines.last().copied() == Some("") {
            lines.pop();
        }
        let last_line: &str = lines.last().copied().unwrap_or("");
        write_standard_output(format!("{last_line}\n").as_str())?;
        return Ok(0);
    }
    if after_dash.iter().any(|word| return word == "install")
        && after_dash.iter().any(|word| return word == "--directory")
    {
        return Ok(0);
    }
    if after_dash.iter().any(|word| return word == "test")
        && after_dash.iter().any(|word| return word == "-e")
    {
        let target_word: &str = after_dash.last().map(String::as_str).unwrap_or("");
        let target_path: String = in_machine(target_word, shared_folder);
        return Ok(if Path::new(target_path.as_str()).exists() {
            0
        } else {
            1
        });
    }
    if let Some(launcher_word) = after_dash
        .iter()
        .find(|word| return word.ends_with(".launch.sh"))
    {
        let base: String = basename_posix(launcher_word.as_str());
        let launcher: String = base
            .strip_suffix(".launch.sh")
            .map(str::to_owned)
            .unwrap_or(base);
        let configured: Option<i32> = answers
            .get("launchers")
            .and_then(|launchers| return launchers.get(launcher.as_str()))
            .and_then(Value::as_i64)
            .and_then(|number| return i32::try_from(number).ok());
        return Ok(configured.unwrap_or(0));
    }
    if after_dash.len() == 1 {
        return Ok(integer_answer(answers, "guestScriptStatus").unwrap_or(0));
    }
    return Ok(0);
}

/// What:
///  Answer one `mvm` invocation and record its complete argument words.
/// Why:
///  The driver asks `mvm` for listings,
///  pushes,
///  pulls and exec commands,
///  and each captured case pins their order and arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verb = args.find((word) => verbs.includes(word)) ?? '';
/// fs.appendFileSync(callsPath, JSON.stringify({ verb, args }) + '\n');
/// ```
pub(crate) fn answer_mvm(args: &[String]) -> Result<i32, String> {
    let shared_folder: String = std::env::var("CAPTURE_SHARED").unwrap_or_default();
    let answers: Value = read_answers()?;
    record_call(&RecordedCall {
        program: "mvm",
        args: args.to_vec(),
        env: None,
    })?;
    let verbs: [&str; 6] = ["list", "push", "exec", "create", "destroy", "pull"];
    let verb: &str = args
        .iter()
        .find(|word| return verbs.contains(&word.as_str()))
        .map(String::as_str)
        .unwrap_or("");
    return match verb {
        "list" => answer_list(&answers),
        "push" => answer_push(args, shared_folder.as_str(), &answers),
        "pull" => answer_pull(args, shared_folder.as_str(), &answers),
        "exec" => answer_exec(args, shared_folder.as_str(), &answers),
        _ => Ok(0),
    };
}
