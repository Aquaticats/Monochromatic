//! What:
//!     The Windows-only driver of the wfwc commands:
//!     console,
//!     named-pipe client,
//!     elevation,
//!     setup and the `Environment` implementation.
//! Why:
//!     Everything that calls Windows lives in this folder,
//!     while every decision lives in the crate's sibling modules and is tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runProgram(args: string[]): number;
//! ```

///     `mod admin_files_tests` declares the Windows controls for files ordinary users planted in ProgramData.
/// Why:
///     Those controls prove that an ordinary user's files are neither believed nor in the way.
#[cfg(all(test, windows))]
#[path = "admin_files_tests.rs"]
mod admin_files_tests;
/// What:
///     `pub(crate) mod admin_store` declares the one HKLM registry key only administrators can change.
/// Why:
///     Kept decisions and removal marks survive removal there without any file ordinary users can pre-create.
pub(crate) mod admin_store;
/// What:
///     `pub mod child_job` declares the kill-on-close job for the raised part's child program.
/// Why:
///     A killed raised part leaves no second take-over running.
pub mod child_job;
/// What:
///     `pub mod console` declares terminal size,
///     colour and reading.
/// Why:
///     The commands need the real terminal width and whether colour works.
pub mod console;
/// What:
///     `pub mod elevation` declares the raised part and the permission window launch.
/// Why:
///     Every change is confirmed as data and sent by a raised copy of wfwc.
pub mod elevation;
/// What:
///     `pub mod elevation_apply` declares turning a confirmed change into service requests.
/// Why:
///     The raised part and an already raised prompt share one sender.
pub mod elevation_apply;
/// What:
///     `pub mod elevation_launch` declares opening the permission window for the raised copy.
/// Why:
///     The launch call lives in its own file under the line limit.
pub mod elevation_launch;
/// What:
///     `pub mod elevation_pipe` declares the private named pipe between the console and its raised copy.
/// Why:
///     No confirmed action or result sits in a folder another program can write.
pub mod elevation_pipe;
/// What:
///     `pub mod elevation_pipe_io` declares the overlapped pipe stream both ends use.
/// Why:
///     The shared frame reader and writer need ordinary Read and Write over the pipe.
pub mod elevation_pipe_io;
/// What:
///     `pub mod elevation_raised` declares the raised copy's own work.
/// Why:
///     The raised part reads and checks data and waits for the next confirmed change.
pub mod elevation_raised;
/// What:
///     `mod elevation_raised_work` declares the worker loop that sends heartbeats during long raised work.
/// Why:
///     A long rule change or removal stays visibly alive to the console without blocking its pipe.
mod elevation_raised_work;
/// What:
///     `mod elevation_setup_session` declares reading the raised setup frames and progress.
/// Why:
///     The setup session reading lives in a sibling file under the line limit.
mod elevation_setup_session;
/// What:
///     `pub mod host` declares the Windows `Environment` implementation.
/// Why:
///     The same command dispatcher runs against this host on Windows.
pub mod host;
/// What:
///     `pub mod host_programs` declares program names,
///     folder counts and listeners.
/// Why:
///     The host delegates these Windows reads to keep each file small.
pub mod host_programs;
/// What:
///     `pub mod host_setup` declares the raised half of the Windows host.
/// Why:
///     Setup and the change after it share one waiting raised part.
pub mod host_setup;
/// What:
///     `pub mod host_state` declares loading and saving this person's state.
/// Why:
///     State and rule copying live beside the host that uses them.
pub mod host_state;
/// What:
///     `pub mod installed_apps` declares the Installed apps entry in Windows settings.
/// Why:
///     Setup writes it,
///     doctor checks it and removal deletes it.
pub mod installed_apps;
/// What:
///     `pub mod kept_answers` declares the small file that remembers kept decisions.
/// Why:
///     Removal keeps lasting answers there and a later setup adopts them again.
pub mod kept_answers;
/// What:
///     `pub mod locked_program` declares opening the checked service program without sharing writes.
/// Why:
///     No same-person program can swap wfwc-svc.exe before the raised part starts it.
pub mod locked_program;
/// What:
///     `pub mod pipe_client` declares the two local named-pipe calls.
/// Why:
///     Looking reads the read channel and changes go to the change channel.
pub mod pipe_client;
/// What:
///     `pub mod progress_console` declares drawing take-over progress on the console.
/// Why:
///     Raised and direct setup runs share one console rendering path.
pub mod progress_console;
/// What:
///     `pub mod setup` declares the install folder,
///     service,
///     recording and PATH repair.
/// Why:
///     Setup observes and repairs the five setup items on Windows.
pub mod setup;
/// What:
///     `pub mod setup_execution` declares running setup in a worker thread with heartbeats.
/// Why:
///     An already elevated console keeps its progress line moving while the steps run.
pub mod setup_execution;
/// What:
///     `mod setup_holds` declares looking at what is in place after setting up.
/// Why:
///     Setup ends with a fresh look and not with a list of its steps.
mod setup_holds;
/// What:
///     `pub mod setup_registry` declares reading and writing the machine PATH.
/// Why:
///     Setup adds its folder to PATH without dropping other folders.
pub mod setup_registry;
/// What:
///     `pub mod setup_steps` declares running the setup steps.
/// Why:
///     The steps live in a sibling file under the line limit.
pub mod setup_steps;
/// What:
///     `pub mod setup_system` declares the SCM,
///     registry and permission calls.
/// Why:
///     Setup decisions stay in `setup` while Windows calls live here.
pub mod setup_system;
/// What:
///     `pub mod takeover_lookup` declares fixed install paths and the older-version lookup.
/// Why:
///     The take-over runner stays under the line limit while the lookup lives in a sibling file.
pub mod takeover_lookup;
/// What:
///     `pub mod takeover_plan_command` declares reading the service program's takeover plan.
/// Why:
///     The offer reads the plan through one child process before changing anything.
pub mod takeover_plan_command;
/// What:
///     `pub mod takeover_run` declares the raised part's take-over runner.
/// Why:
///     One place checks the plan and program and reports how the take-over ended.
pub mod takeover_run;
/// What:
///     `pub mod uninstall` declares the Windows removal work.
/// Why:
///     The command asks and this file stops the service and removes every item.
pub mod uninstall;
/// What:
///     `pub mod uninstall_files` declares folder removal and next-start deletion.
/// Why:
///     Windows cannot delete the running wfwc program,
///     so it is moved out and scheduled.
pub mod uninstall_files;
/// What:
///     `pub mod uninstall_marker` declares the unfinished-removal marker.
/// Why:
///     A kill leaves a sign that removal must finish.
pub mod uninstall_marker;
/// What:
///     `pub mod uninstall_path` declares taking wfwc out of machine PATH.
/// Why:
///     The word wfwc must stop working after removal.
pub mod uninstall_path;
/// What:
///     `pub mod uninstall_recording` declares remembering and restoring audit recording.
/// Why:
///     Setup changes Windows' audit policy and removal restores it.
pub mod uninstall_recording;
/// What:
///     `pub mod uninstall_service` declares stopping and deleting the service and event source.
/// Why:
///     The service must be gone before its rules are deleted.
pub mod uninstall_service;

/// What:
///     `program_data_folder` returns the machine-wide ProgramData folder from Windows itself.
/// Why:
///     A person can set ProgramData in their own environment,
///     so raised work must never take it from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programDataFolder(): string { return knownFolder('ProgramData'); }
/// ```
pub(crate) fn program_data_folder() -> std::path::PathBuf {
    return wfwc_windows_access::program_data_folder()
        .unwrap_or_else(|_| return std::path::PathBuf::from(r"C:\ProgramData"));
}

/// What:
///     `local_app_data_folder` returns the signed-in person's own LocalAppData folder from Windows.
/// Why:
///     A person's saved state sits there and must not depend on a variable another process sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function localAppDataFolder(): string | undefined { try { return knownFolder('LocalAppData'); } catch { return undefined; } }
/// ```
pub(crate) fn local_app_data_folder() -> Option<std::path::PathBuf> {
    return wfwc_windows_access::local_app_data_folder().ok();
}

/// What:
///     `INSTALL_FOLDER` is the fixed folder under Program Files the programs go into.
/// Why:
///     Both the host and the validation of raised setup data use this one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALL_FOLDER = 'C:\\Program Files\\wfwc';
/// ```
pub const INSTALL_FOLDER: &str = r"C:\Program Files\wfwc";

/// What:
///     `APPLY_CONFIRMED_FLAG` is the fixed internal option the raised copy is started with.
///     Its sibling is the user commands,
///     which the help page lists;
///     this option is not a command and carries only a data file path we made.
/// Why:
///     The raised part receives what was confirmed as data,
///     never a command line built from words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APPLY_CONFIRMED_FLAG = '--apply-confirmed';
/// ```
pub const APPLY_CONFIRMED_FLAG: &str = "--apply-confirmed";

/// What:
///     `run_program` handles the raised data file start or runs the normal commands.
/// Why:
///     `main.rs` calls this one Windows entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProgram(args: string[]): number {
///   if (args[1] === APPLY_CONFIRMED_FLAG) {
///     return runElevatedFile(args[2] ?? '', args[3] ? Number(args[3]) : undefined);
///   }
///   let host = new WindowsHost(); let color = console.color();
///   return runCommandLine(args, color, host);
/// }
/// ```
pub fn run_program(args: &[String]) -> i32 {
    if args.len() >= 3 && args[1] == APPLY_CONFIRMED_FLAG {
        let parent: Option<u32> = args.get(3).and_then(|text| return text.parse().ok());
        return elevation_raised::run_elevated_file(args[2].as_str(), parent);
    }
    if let Some(parsed) = crate::confirm_question::hidden_confirm_question_number(args) {
        // `match` sends a valid number to the raised or outer confirmation path.
        match parsed {
            Ok(number) => return run_confirm_question(number),
            Err(()) => {
                // `as i32` gives the failed process exit code in the width `main` returns.
                return wfwc_service_messages::PERMISSION_EXIT_FAILED as i32;
            }
        }
    }
    let is_uninstall: bool = args.iter().skip(1).any(|word| return word == "uninstall");
    // A double click or the Run box gives wfwc a window of its own, which closes with it.
    // A program that starts wfwc out of sight gives it a console too, but nobody can press Enter there;
    // its input and output are then not a terminal.
    let own_console: bool = crate::own_window::waits_before_its_window_closes(args)
        && console::is_terminal()
        && console::owns_console();
    if own_console {
        let title: &str = if is_uninstall {
            "wfwc uninstall"
        } else {
            "wfwc"
        };
        console::set_title(title);
    }
    let color: bool = console::color_enabled();
    let mut windows_host: host::WindowsHost = host::WindowsHost::new();
    let code: i32 = crate::run_command_line(args, color, &mut windows_host);
    if own_console {
        console::hold_window_open();
    }
    return code;
}

/// What:
///     `run_confirm_question` confirms a pop-up question in the raised copy or raises itself first.
/// Why:
///     The service starts this hidden command without raised rights;
///     the raised copy sends the one confirmation request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runConfirmQuestion(number: number): number {
///   if (isElevated()) return replyExit(sendChange({ kind: 'confirm_popup_question', number }));
///   return launchConfirmQuestion(number);
/// }
/// ```
fn run_confirm_question(number: u64) -> i32 {
    if !elevation::is_elevated() {
        return elevation_launch::launch_confirm_question(number);
    }
    let request = wfwc_service_messages::Request::ConfirmPendingQuestion {
        number,
    };
    let answer = pipe_client::send_change(&request);
    return crate::confirm_question::confirm_question_reply_exit(&answer);
}
