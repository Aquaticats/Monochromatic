//! What:
//!  Handing one green branch to the landing command,
//!  with its settings shape,
//!  masked log file and printed summary.
//! Why:
//!  The scratch script handed each landing settings file to the repository's
//!  landing command and wrote its masked output beside the settings file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const statuses = await runLandingCalls({ landEntries, settingsDirectory, repositoryRoot, landingCommand, environment, letters, testLetters, print });
//! ```

/// Import the branch command seam and environment.
use crate::remote_branch_commands::{
    BranchEnvironment,
    LandingCommandRequest,
    NODE_PROGRAM,
    RemoteBranchCommands,
};
/// Import the branch refusal type.
use crate::remote_branch_error::RemoteBranchError;
/// Import the landing summary line filter.
use crate::remote_branch_lines::landing_summary_of;
/// Import the landing command file check.
use crate::remote_branch_worktree::is_a_file_at;
/// Import the shared log file mode.
use crate::guest_options_bounds::LOG_FILE_MODE;
/// Import output masking.
use crate::remote_branch_mask::mask_machine_text;
/// Import filesystem writing and directories.
use std::fs;
/// Import `OpenOptions` to create each landing call's masked log file.
use std::fs::OpenOptions;
/// Import the `Write` trait:
/// the landing command's masked output is written through its `write_all` method.
use std::io::Write;
/// Import the Unix extension that sets the masked log file's shared log mode when it is created.
use std::os::unix::fs::OpenOptionsExt;
/// Import the borrowed path type the landing command candidates are checked as.
use std::path::Path;
/// Import the owned path type:
/// the landing command words are built from the candidate paths joined onto the repository root.
use std::path::PathBuf;

/// Candidate source files of the landing command under the repository root.
const LANDING_SOURCE_CANDIDATES: [&str; 2] = [
    "package/pi-shared/subagent-driver/src/land-a-finished-branch-onto-main-one-at-a-time.ts",
    "package/pi-shared/subagent-driver/bin/land-a-finished-branch-onto-main-one-at-a-time.ts",
];

/// The words that start the landing command in one repository.
pub fn landing_command_words_of(repository_root: &str) -> Result<Vec<String>, RemoteBranchError> {
    // What: `candidates` are resolved in lookup order.
    // Why:  the source file wins when present, then the binary source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const candidate of LANDING_SOURCE_CANDIDATES) { ... }
    // ```
    for candidate in LANDING_SOURCE_CANDIDATES {
        // What: `path` is the candidate resolved under the main checkout.
        // Why:  existence decides which source file the landing command starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = resolve(repositoryRoot, candidate);
        // ```
        let path: PathBuf = Path::new(repository_root).join(candidate);
        let path_text: String = path.to_string_lossy().into_owned();
        if is_a_file_at(path_text.as_str())? {
            return Ok(vec![String::from(NODE_PROGRAM), path_text]);
        }
    }
    // What: `fallback` names the first candidate path directly when no file exists.
    // Why:  the command is still a direct Node program and never a task runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [process.execPath, resolve(repositoryRoot, LANDING_SOURCE_CANDIDATES[0] ?? '')];
    // ```
    let fallback: PathBuf = Path::new(repository_root).join(LANDING_SOURCE_CANDIDATES[0]);
    return Ok(vec![
        String::from(NODE_PROGRAM),
        fallback.to_string_lossy().into_owned(),
    ]);
}

/// The log path beside a landing settings file.
pub fn landing_log_path_of(land_settings_path: &str) -> String {
    // What: `stem` drops a `.json` ending when present.
    // Why:  the landing log replaces `.json` with `.log` or appends `.log`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (path.endsWith('.json')) return `${path.slice(0, -5)}.log`;
    // return `${path}.log`;
    // ```
    if let Some(stem) = land_settings_path.strip_suffix(".json") {
        return format!("{stem}.log");
    }
    return format!("{land_settings_path}.log");
}

/// Hand each green branch to the landing command,
/// write its log and print its summary.
pub fn run_landing_calls(
    commands: &dyn RemoteBranchCommands,
    land_entries: &[String],
    settings_directory: &str,
    repository_root: &str,
    landing_command: &[String],
    environment: &BranchEnvironment,
    letters: &str,
    test_letters: &str,
    print: &dyn Fn(String),
) -> Result<Vec<i32>, RemoteBranchError> {
    // What: `statuses` collects each landing command's exit status in order.
    // Why:  the check returns one when any landing status is nonzero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const statuses: number[] = [];
    // ```
    let mut statuses: Vec<i32> = Vec::new();
    for entry in land_entries {
        // What: `land_settings_path` resolves the entry beside the settings file.
        // Why:  the landing command reads that file from its standard input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const landSettingsPath = resolve(settingsDirectory, entry);
        // ```
        let land_settings_path: String = Path::new(settings_directory)
            .join(entry)
            .to_string_lossy()
            .into_owned();
        // What: `program` is the first landing command word, empty when none exists.
        // Why:  a command with no program is refused before running anything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [program = '', ...rest] = landingCommand;
        // ```
        let program: String = match landing_command.first() {
            Some(word) => word.clone(),
            None => String::new(),
        };
        if program.is_empty() {
            return Err(RemoteBranchError::rented_machine(
                "the landing command names no program",
            ));
        }
        // What: `args` carries the remaining command words and then the settings path.
        // Why:  the landing program reads its settings path as the last word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args: [...rest, landSettingsPath]
        // ```
        let mut args: Vec<String> = Vec::new();
        for word in &landing_command[1..] {
            args.push(word.clone());
        }
        // What: `request` is the bounded landing command request.
        // Why:  the command seam keeps program, arguments and working folder typed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runCommand({ program, args, cwd: repositoryRoot, environment });
        // ```
        let request = LandingCommandRequest {
            program,
            args,
            settings_path: land_settings_path.clone(),
            cwd: repository_root.to_owned(),
            environment: environment.clone(),
        };
        let outcome = commands.landing(&request)?;
        // What: `text` is the masked combined output of the landing command.
        // Why:  both the log and the printed summary use the masked text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = maskMachineText({ text: `${outcome.stdout}${outcome.stderr}`, letters, testLetters });
        // ```
        let combined: String = format!("{}{}", outcome.stdout, outcome.stderr);
        let text: String = mask_machine_text(combined.as_str(), letters, test_letters);
        // What: `log_path` is the log beside the landing settings file.
        // Why:  the masked output is written there for a reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const logPath = landingLogPathOf({ landSettingsPath });
        // ```
        let log_path: String = landing_log_path_of(land_settings_path.as_str());
        if let Some(parent) = Path::new(log_path.as_str()).parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            return Err(RemoteBranchError::plain(error.to_string()));
        }
        // What: `file` creates or truncates the log with the private file mode.
        // Why:  the TypeScript writeFile call passed LOG_FILE_MODE.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeFile(logPath, text, { mode: LOG_FILE_MODE });
        // ```
        let mut file = match OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(LOG_FILE_MODE)
            .open(log_path.as_str())
        {
            Ok(opened) => opened,
            Err(error) => return Err(RemoteBranchError::plain(error.to_string())),
        };
        if let Err(error) = file.write_all(text.as_bytes()) {
            return Err(RemoteBranchError::plain(error.to_string()));
        }
        // What: the heading and filtered summary are printed for the landing entry.
        // Why:  a person reads the landing outcome under the settings entry name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // print(`== ${entry}`);
        // print(landingSummaryOf({ text }));
        // ```
        print(format!("== {entry}"));
        print(landing_summary_of(text.as_str()));
        statuses.push(outcome.status);
    }
    return Ok(statuses);
}
