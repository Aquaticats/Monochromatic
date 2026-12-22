//! What:
//!  The host environment and provider-aware backend words used by guest script
//!  steps,
//!  the single `mvm exec` script run,
//!  and the adapter from the shared guest runner to the machine listing reader.
//! Why:
//!  A virtual-provider guest answers on a hostname named by its provider record,
//!  so the guest command line must use the provider-aware backend words.
//!  The shared listing reader takes the remote machine runner trait,
//!  which this adapter bridges to the guest runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = executionBackendWordsWithProvider(backend, recordedProviderOf(name));
//! const listed = await machineListing({ chosen, backend });
//! ```

/// Import the backend kind and virtual provider record readers.
/// What:
///     `GuestBackendKind` selects whether a provider record is read,
///     `provider_records_folder` finds the record folder,
///     and `recorded_provider_of` reads one machine's concrete provider;
///     the sibling backend table already holds each backend's words.
/// Why:
///     A `local-beam-gcloud` guest's hostname depends on its provider record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { providerRecordsFolder, recordedProviderOf } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};
/// Import the provider-aware backend words builders.
/// What:
///     `execution_backend_words_with_provider` converts a full backend record
///     into the smaller script record with one provider word;
///     the sibling `execution_backend_words_of` drops that provider word.
/// Why:
///     The guest command line's hostname check needs the recorded provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executionBackendWordsWithProvider } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::execution_backend_words_with_provider;
/// Import the injectable program runner,
/// its host outcome and the step request
/// records.
/// What:
///     `ProgramRunner` runs one complete command array,
///     `GuestHostCommandOutcome` carries a host query's streams and status,
///     and the request records name the log,
/// program and timeout;
///     the sibling remote machine runner speaks a different outcome type.
/// Why:
///     The module reuses the shared supervisor-backed runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStepCommand, readLog } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestStepCommandRequest,
};
/// Import the guest facts,
/// chosen run,
/// refusal,
/// paths and script text helpers.
/// What:
///     `GuestFacts` names the guest and log folder,
///     `GuestChosen` is the smaller name-and-folder record,
///     `GuestScriptRefusal` carries a typed refusal,
///     `join_posix` joins host log paths,
///     `guest_command_line` builds the checked shell line,
///     and `guest_exit_status` refuses a nonzero status;
///     the sibling detached script helpers build two-file launchers.
/// Why:
///     These shared operations build and judge one guest script step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandLine } from './mvm-guest-command-line.ts';
/// import { guest } from './mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::guest_command_line;
use git_policy_cli_container_tests::guest_script_single_command::{
    guest_exit_status,
    guest_step_argument_words,
};
/// Import the remote machine runner trait and outcome type.
/// What:
///     `RemoteMachineProgramRunner::run_command` answers with a
///     `CommandOutcome` from the release smoke module;
///     the sibling guest host outcome has the same fields under another type.
/// Why:
///     The shared machine listing reader runs over this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await answerOfHostCommand({ command: 'mvm', args, timeoutMilliseconds });
/// ```
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import the owned path types for the environment record.
/// What:
///     `PathBuf` owns the home folder path and `Path` borrows a path for one
///     read;
///     the sibling `String` would lose path joining.
/// Why:
///     The provider record folder is built below the home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homedir } from 'node:os';
/// ```
use std::path::PathBuf;

/// What:
///  The host values one driver run reads to find virtual provider records.
///  `PathBuf` owns the home path and `Option<String>` keeps an absent override
///  distinct from an empty one;
///  the sibling borrowed form would tie the run to a temporary environment.
/// Why:
///  Tests construct this record with a disposable home instead of process
///  state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { home: process.env.HOME, providerRecordsOverride: process.env.MVM_PROVIDER_RECORDS_DIR };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckGuestSnapshotScheduleEnvironment {
    /// The account home directory for default provider record lookup.
    pub home: PathBuf,
    /// The `MVM_PROVIDER_RECORDS_DIR` override value,
    /// when the variable is set.
    pub provider_records_override: Option<String>,
}

impl CheckGuestSnapshotScheduleEnvironment {
    /// What:
    ///  Build the environment record from this process's own variables.
    ///  The result owns copies of the two values read.
    /// Why:
    ///  The executable needs the process's `HOME` and `MVM_PROVIDER_RECORDS_DIR`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { home: homedir(), providerRecordsOverride: process.env.MVM_PROVIDER_RECORDS_DIR };
    /// ```
    pub fn from_process_environment() -> CheckGuestSnapshotScheduleEnvironment {
        // What: `home` owns `HOME` when set and the root folder otherwise.
        // Why: Provider records live below the account's home by default.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const home = process.env.HOME ?? '/';
        // ```
        let home: PathBuf = match std::env::var_os("HOME") {
            Some(value) => PathBuf::from(value),
            None => PathBuf::from("/"),
        };
        // What: `provider_records_override` keeps the environment value when
        // present.
        // Why: The virtual provider folder can be moved by this variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const providerRecordsOverride = process.env.MVM_PROVIDER_RECORDS_DIR;
        // ```
        let provider_records_override: Option<String> =
            std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
        return CheckGuestSnapshotScheduleEnvironment {
            home,
            provider_records_override,
        };
    }

    /// What:
    ///  Build an explicit environment record from two supplied values.
    ///  `home` is owned here and the override is copied into an owned option.
    /// Why:
    ///  Tests replay cases without reading this process's real home.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { home, providerRecordsOverride };
    /// ```
    pub fn with_values(
        home: PathBuf,
        provider_records_override: Option<String>,
    ) -> CheckGuestSnapshotScheduleEnvironment {
        // What: Store both supplied values in the environment record.
        // Why: Provider lookup reads only these fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { home, providerRecordsOverride };
        // ```
        return CheckGuestSnapshotScheduleEnvironment {
            home,
            provider_records_override,
        };
    }
}

/// What:
///  Build the guest script backend words for one named guest,
///  reading a virtual provider record only for the virtual provider.
///  `backend` and `name` are borrowed,
///  `environment` supplies the record folder inputs,
///  and the result owns the words the script helpers use.
/// Why:
///  A virtual-provider guest's hostname check depends on its recorded concrete
///  provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const provider = backend.kind === 'local-beam-gcloud' ? recordedProviderOf({ name }) : '';
/// return { ...executionBackendWordsOf(backend), hostnameRule: { kind: 'from-provider', provider } };
/// ```
pub fn backend_words_for_run(
    backend: &GuestBackend,
    name: &str,
    environment: &CheckGuestSnapshotScheduleEnvironment,
) -> GuestScriptBackendWords {
    // What: `provider` is the recorded concrete provider for the virtual
    // backend, or empty text for every concrete backend.
    // Why: Only the virtual provider chooses its hostname from a record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const provider = backend.kind === 'local-beam-gcloud' ? recordedProviderOf({ name }) : '';
    // ```
    let provider: String = match backend.kind {
        GuestBackendKind::LocalBeamGcloud => {
            // What: `folder` is the provider record folder from the override
            // or the home folder.
            // Why: `recordedProviderOf` reads one JSON file in that folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const folder = providerRecordsFolder();
            // ```
            let folder: PathBuf = provider_records_folder(
                environment.home.as_path(),
                environment.provider_records_override.as_deref(),
            );
            // What: Read the concrete provider word from the record folder.
            // Why: A libvirt machine answers its own name while cloud machines
            // answer `mvm-<name>`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // recordedProviderOf({ name, recordsDirectory: folder });
            // ```
            recorded_provider_of(name, folder.as_path())
        }
        _ => String::new(),
    };
    // What: Convert the backend record into script words with the provider.
    // Why: The guest command line takes this smaller record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return executionBackendWordsWithProvider(backend, provider);
    // ```
    return execution_backend_words_with_provider(backend, provider.as_str());
}

/// What:
///  Build the two host-side facts for one guest from its chosen run record.
///  `chosen` is borrowed and the result owns copies for a shared step call.
/// Why:
///  The shared host command helpers take `GuestFacts` rather than `GuestChosen`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: chosen.name, logDir: chosen.logDir };
/// ```
pub fn facts_of_chosen(chosen: &GuestChosen) -> GuestFacts {
    // What: Copy the guest name and log folder into the host facts record.
    // Why: Recipe and snapshot helpers take `GuestFacts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: chosen.name, logDir: chosen.logDir };
    // ```
    return GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
}

/// What:
///  Run one guest script through `mvm exec` with provider-aware backend words,
///  refuse a nonzero status,
///  and return the log text the command wrote.
///  The runner is borrowed mutably,
///  the script and log names are borrowed,
///  and the result owns the pulled log text.
/// Why:
///  A script reaches the guest as one argument after the hostname check,
///  and the guest's whole answer is the log it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function guest({ chosen, script, log, timeoutMilliseconds }): Promise<string> {
///   const status = await runStepCommand({ program: 'mvm', argumentWords: [...], log, timeoutMilliseconds });
///   if (status !== 0) throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
///   return await readLog({ path: join(chosen.logDir, log) });
/// }
/// ```
pub fn run_guest_script_with_provider_words<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend_words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    // What: `command_line` is the hostname-checked, timeout-bounded script line.
    // Why: The guest's shell receives it as one argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = guestCommandLine({ name: chosen.name, timeoutMilliseconds, script });
    // ```
    let command_line: String = guest_command_line(
        chosen.name.as_str(),
        timeout_milliseconds,
        script,
        backend_words,
    );
    // What: `argument_words` places that line after the guest name and `--`.
    // Why: `mvm exec` runs one command string inside the named guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentWords = [...backend.mvmArgumentWords, 'exec', chosen.name, '--', line];
    // ```
    let argument_words: Vec<String> =
        guest_step_argument_words(backend_words, chosen.name.as_str(), command_line.as_str());
    // What: `request` is the shared step command record for this logged step.
    // Why: The runner owns the log file, timeout and process group handling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { logDirectory: chosen.logDir, program: 'mvm', argumentWords, log, timeoutMilliseconds };
    // ```
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: chosen.log_dir.clone(),
        program: String::from("mvm"),
        argument_words,
        log: log.to_owned(),
        timeout_milliseconds,
    };
    // What: Run the step and keep its status.
    // Why: A nonzero status means the guest script failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await runStepCommand(request);
    // ```
    let status: i32 = runner.run_step(&request)?;
    // What: Refuse any nonzero status with the log name.
    // Why: The refusal tells a person which log holds the guest's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status !== 0) throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
    // ```
    guest_exit_status(status, log)?;
    // What: `log_path` is the host path of the log the step wrote.
    // Why: The driver judges the guest's own output from that file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logPath = join(chosen.logDir, log);
    // ```
    let log_path: String = join_posix(&[chosen.log_dir.clone(), log.to_owned()]);
    // What: Read the log text and return it.
    // Why: The caller judges markers or ignores the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await readLog({ path: logPath });
    // ```
    return read_log(log_path.as_str());
}

/// What:
///  The adapter that presents the guest program runner as the remote machine
///  runner the shared listing reader takes.
///  `runner` is borrowed mutably for one listing call;
///  the adapter owns no process state.
/// Why:
///  `machineListing` reads a failed listing's status,
///  both streams,
///  timeout and start problem through that trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await answerOfHostCommand({ command: 'mvm', args, timeoutMilliseconds });
/// ```
pub struct CheckGuestSnapshotScheduleHostRunner<'runner, Runner: ProgramRunner> {
    /// The guest runner that starts the bounded host query.
    pub runner: &'runner mut Runner,
}

/// What:
///  Convert one guest host outcome into the release smoke command outcome.
///  `outcome` is owned because its strings move into the result.
/// Why:
///  The listing reader compares its own outcome type's fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: outcome.status, stdout: outcome.stdout, stderr: outcome.stderr, timedOut: outcome.timedOut, problem: outcome.problem };
/// ```
fn command_outcome_of(outcome: GuestHostCommandOutcome) -> CommandOutcome {
    // What: Move every field into the remote machine outcome record.
    // Why: Both records hold the same five answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status: outcome.status, stdout: outcome.stdout, stderr: outcome.stderr, timedOut: outcome.timedOut, problem: outcome.problem };
    // ```
    return CommandOutcome {
        status: outcome.status,
        stdout: outcome.stdout,
        stderr: outcome.stderr,
        timed_out: outcome.timed_out,
        problem: outcome.problem,
    };
}

impl<'runner, Runner: ProgramRunner> RemoteMachineProgramRunner
    for CheckGuestSnapshotScheduleHostRunner<'runner, Runner>
{
    /// What:
    ///  Run one host command through the guest runner and answer its outcome.
    ///  The program,
    ///  arguments and timeout are borrowed;
    ///  the returned outcome owns both streams.
    /// Why:
    ///  The shared listing reader asks its question through this method.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const answer = await answerOfHostCommand({ command: program, args, timeoutMilliseconds });
    /// ```
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        timeout_milliseconds: i64,
    ) -> CommandOutcome {
        // What: Build the host query request from the borrowed program, args
        // and timeout.
        // Why: The guest runner's host method takes this typed record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = { program, args, timeoutMilliseconds };
        // ```
        let request: GuestHostCommandRequest = GuestHostCommandRequest {
            program: program.to_owned(),
            args: args.to_vec(),
            timeout_milliseconds,
        };
        // What: Run the query and map its outcome, mapping a refused runner to
        // a failed-start outcome carrying the refusal message.
        // Why: The listing reader reports a failed query as unreadable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await answerOfHostCommand(request);
        // ```
        return match self.runner.run_host(&request) {
            Ok(outcome) => command_outcome_of(outcome),
            Err(refusal) => CommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: Some(refusal.message().to_owned()),
            },
        };
    }
}
