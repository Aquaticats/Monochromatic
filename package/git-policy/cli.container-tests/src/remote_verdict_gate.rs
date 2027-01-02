//! One whole rented gate call:
//! options,
//! backend and flavor refusal,
//! machine creation and preparation,
//! commit fetch or archive push,
//! the script,
//! the files it leaves,
//! and the call's verdict.

/// Import the owned path type:
/// the call stores its worktree root,
/// log folder and provider records directory as paths.
use std::path::PathBuf;

/// Import the backend word reader and resolver that turn the call's words and `MVM_BACKEND` into the backend record.
use crate::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
/// Import the private folder mode the host log folder is created with.
use crate::guest_options_bounds::FOLDER_MODE;
/// Import the guest facts record naming the guest and log folder the call works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the machines a destroy call selects.
use crate::remote_machine_destroy::DestroyChoice;
/// Import the running build of the gate's program.
use crate::remote_ready_program_thread::RunningProgramBuild;
/// Import the words and records of a checks call beside a gate.
use crate::remote_verdict_checks_machine::{
    checks_machine_name_of,
    take_beside_gate_words,
};
/// Import the writer of the file that says the second machine is made.
use crate::remote_verdict_checks_process::{
    HAD_MARKER,
    write_checks_machine_file,
};
/// Import the console trait the call prints its lines and reads its clock through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the gate's refusal type this call answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import what the gate does with the checks call beside it.
use crate::remote_verdict_gate_beside::{
    ChecksBeside,
    end_the_checks_call,
};
/// Import the steps after the machine,
/// and the sizing kind of a backend.
use crate::remote_verdict_gate_call::{
    run_the_gate_call_after_the_machine,
    sizing_kind_of,
};
/// Import the steps after the machine,
/// and the sizing kind of a backend.
use crate::remote_verdict_machine_end::finish_the_machine;
/// Import the machine operations trait the call runs its machine steps through.
use crate::remote_verdict_machine_operations::RemoteGateMachineOperations;
/// Import the commit source record and its reader that decide which commit the machine fetches.
use crate::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
    commit_source_of,
};
/// Import the gate option record,
/// its step words and its parser.
use crate::rented_options_command_line::{
    RentedGateOptions,
    RentedGateStep,
    rented_gate_options_of,
};
/// Import the machine image words builder and its two printed image and kernel lines.
use crate::rented_options_machine_image::gate_machine_create_words_with;
/// Import the machine size and flavor judgment and its printed lines.
use crate::rented_options_machine_size::{
    GateFlavorVerdict,
    gate_flavor_verdict,
};
/// Import the guest backend record and kind and their helpers,
/// which give the provider name and the sizing kind of a resolved backend.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the plain Git query that reads the branch and commit the snapshot is made from.
use git_policy_rented_try::rented_commit_git_query::PlainGit;

/// The environment the gate call reads,
/// injected rather than process-wide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteGateEnvironment {
    /// The value of `MVM_BACKEND`.
    pub backend_env: Option<String>,
    /// The value of `MVM_OVH_FLAVOR`.
    pub ovh_flavor_env: Option<String>,
    /// Folder mvm's virtual-provider records are read from.
    pub provider_records_directory: PathBuf,
}

/// One gate call's arguments and host-side inputs.
#[derive(Debug, Clone, PartialEq)]
pub struct RemoteGateCall {
    /// The words after the script path.
    pub argv: Vec<String>,
    /// The worktree root the snapshot is made from.
    pub root: PathBuf,
    /// The folder host logs go in.
    pub log_dir: PathBuf,
    /// The commit source when the caller names one,
    /// absent to ask Git.
    pub commit_source: Option<RentedCommitSource>,
    /// The environment values the call reads.
    pub environment: RemoteGateEnvironment,
}

/// The backend words one option line named,
/// plus the step word first.
fn backend_argv_of(
    argv: &[String],
    step: &str,
) -> Vec<String> {
    let after_step: &[String] = match argv.first() {
        Some(first) if first == step => &argv[1..],
        _other => argv,
    };
    let mut words: Vec<String> = vec![step.to_string()];
    words.extend(after_step.iter().cloned());
    return words;
}

/// Make the host log folder with the private folder mode.
fn make_log_folder(path: &PathBuf) -> Result<(), RemoteVerdictError> {
    /// Import the Unix extension that sets the host log folder's private mode when it is created.
    use std::os::unix::fs::DirBuilderExt;
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true).mode(FOLDER_MODE);
    return builder
        .create(path)
        .map_err(|error| return RemoteVerdictError::plain(error.to_string()));
}

/// Run one call of a rented gate and answer the status it ends with.
pub fn remote_gate_main<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    call: &RemoteGateCall,
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    // The words a gate adds to its own checks call are read apart from the step's words.
    let (argv, beside_gate) = take_beside_gate_words(call.argv.as_slice())?;
    let options: RentedGateOptions = rented_gate_options_of(argv.as_slice())?;
    let backend_argv: Vec<String> = backend_argv_of(argv.as_slice(), options.step.as_str());
    let raw_backend: String = guest_backend_word_of(backend_argv.as_slice());
    let backend: GuestBackend = resolve_guest_backend(
        Some(raw_backend.as_str()),
        call.environment.backend_env.as_deref(),
    )?;
    let flavor_verdict: GateFlavorVerdict =
        gate_flavor_verdict(sizing_kind_of(&backend), options.flavor.as_deref());
    if let GateFlavorVerdict::Refused {
        problem,
    } = flavor_verdict
    {
        return Err(RemoteVerdictError::rented_machine(problem));
    }
    let chosen: GuestFacts = GuestFacts {
        name: options.name.clone(),
        log_dir: call.log_dir.to_string_lossy().into_owned(),
    };
    make_log_folder(&call.log_dir)?;
    if options.step == RentedGateStep::Destroy {
        let choice: DestroyChoice = if options.all {
            DestroyChoice::AllOfPrefix(options.prefix.clone())
        } else {
            DestroyChoice::Named(options.name.clone())
        };
        return machine.destroy_the_machines_of_the_round(&chosen, &backend, &choice);
    }
    // A checks call beside a gate is the only step that runs beside one,
    // on the machine named after the gate's.
    if let Some(gate) = &beside_gate
        && (options.step != RentedGateStep::Checks
            || options.name != checks_machine_name_of(gate.gate_machine.as_str()))
    {
        return Err(RemoteVerdictError::rented_machine(format!(
            "a call beside a gate is the checks step on the machine '{}'",
            checks_machine_name_of(gate.gate_machine.as_str())
        )));
    }
    // It takes the commit the gate names,
    // and asks no Git of this worktree.
    let named_by_the_gate: Option<RentedCommitSource> = beside_gate.as_ref().map(|gate| {
        return RentedCommitSource::Fetch {
            fetched: RentedFetchedCommit {
                commit: gate.commit.clone(),
                remote_url: gate.remote_url.clone(),
            },
        };
    });
    let source: RentedCommitSource =
        match named_by_the_gate.as_ref().or(call.commit_source.as_ref()) {
            Some(given) => given.clone(),
            None => {
                let root_text: String = call.root.to_string_lossy().into_owned();
                commit_source_of(&PlainGit::new(), root_text.as_str())?
            }
        };
    if let RentedCommitSource::Push {
        reason,
    } = &source
    {
        console.stderr_line(format!("git-policy rented gate: {reason}").as_str());
    }
    let watch = machine.announce_the_machine_on_interrupt(&chosen, &backend)?;
    watch.destroy_on_interrupt(options.keep_machine);
    // A gate's program is built here while its machine is made and prepared.
    // A checks call runs none.
    let building: Option<Box<dyn RunningProgramBuild>> =
        if options.step == RentedGateStep::Gate && beside_gate.is_none() {
            let checked_commit: Option<&str> = match &source {
                RentedCommitSource::Fetch {
                    fetched,
                } => Some(fetched.commit.as_str()),
                RentedCommitSource::Push {
                    ..
                } => None,
            };
            Some(machine.start_the_program_build(call.root.as_path(), checked_commit))
        } else {
            None
        };
    let create_words: Vec<String> = gate_machine_create_words_with(
        sizing_kind_of(&backend),
        options.checks_deadline_seconds,
        options.keep_machine,
    );
    let made_now: bool = match &beside_gate {
        Some(gate) => {
            let made: bool = machine.make_the_checks_machine(
                &chosen,
                &backend,
                create_words.as_slice(),
                gate.gate_machine.as_str(),
            )?;
            // The gate waits for this file before it decides what its own script runs.
            write_checks_machine_file(
                chosen.log_dir.as_str(),
                chosen.name.as_str(),
                HAD_MARKER,
                "",
            )
            .map_err(|error| return RemoteVerdictError::plain(error.to_string()))?;
            made
        }
        None => machine.make_the_machine_when_none_is_listed(
            &chosen,
            &backend,
            create_words.as_slice(),
        )?,
    };
    let mut checks: Option<ChecksBeside> = None;
    let outcome: Result<i32, RemoteVerdictError> = run_the_gate_call_after_the_machine(
        machine,
        call,
        &options,
        &source,
        &chosen,
        &backend,
        made_now,
        watch.as_ref(),
        beside_gate.as_ref(),
        &mut checks,
        building,
        console,
    );
    return match outcome {
        Ok(status) => Ok(status),
        Err(error) => {
            // The checks call first:
            // its machine costs money while this one is ended.
            if let Some(beside) = checks.take() {
                let _may_bill: bool = end_the_checks_call(machine, beside, &backend, console);
            }
            let _machine_may_bill: bool =
                finish_the_machine(machine, &chosen, &backend, options.keep_machine, console);
            Err(error)
        }
    };
}
