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

/// Import the guest backend record and kind and their helpers,
/// which give the provider name and the sizing kind of a resolved backend.
use crate::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    kind_word,
    machine_provider_name_of,
};
/// Import the rented sizing backend kind under a local name,
/// since the gate's backend kind carries the same variants.
use crate::rented_options_guest_backend_kind::GuestBackendKind as SizingKind;
/// Import the backend word reader and resolver that turn the call's words and `MVM_BACKEND` into the backend record.
use crate::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
/// Import the private folder mode the host log folder is created with.
use crate::guest_options_bounds::FOLDER_MODE;
/// Import the guest facts record naming the guest and log folder the call works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the console trait the call prints its lines and reads its clock through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the gate's refusal type this call answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the report stage:
/// it reads the call's files,
/// prints them and ends the machine.
use crate::remote_verdict_gate_report::{
    finish_rented_gate_call,
    finish_the_machine,
};
/// Import the machine operations trait the call runs its machine steps through.
use crate::remote_verdict_machine_operations::RemoteGateMachineOperations;
/// Import the three in-machine steps the call runs:
/// gate preparation,
/// the gate script and the checks script.
use crate::remote_verdict_run::{
    prepare_the_gate,
    run_the_checks,
    run_the_gate,
};
/// Import the plain Git query that reads the branch and commit the snapshot is made from.
use crate::rented_commit_git_query::PlainGit;
/// Import the commit source record and its reader that decide which commit the machine fetches.
use crate::rented_commit_source::{
    RentedCommitSource,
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
use crate::rented_options_machine_image::{
    gate_machine_create_words_with,
    gate_machine_image_line_of,
    gate_machine_kernel_line_of,
};
/// Import the machine size and flavor judgment and its printed lines.
use crate::rented_options_machine_size::{
    GateFlavorVerdict,
    gate_flavor_verdict,
    gate_machine_size_line_of,
    ovh_flavor_in_effect,
};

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

/// Map the resolved backend kind to the sizing and image functions' kind.
fn sizing_kind_of(backend: &GuestBackend) -> SizingKind {
    return SizingKind::from_name(kind_word(backend.kind))
        .expect("every resolved backend kind has a sizing kind");
}

/// The backend words one option line named,
/// plus the step word first.
fn backend_argv_of(argv: &[String], step: &str) -> Vec<String> {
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

/// The flavor printed for one made machine.
fn flavor_for_line(
    backend: &GuestBackend,
    options: &RentedGateOptions,
    environment: &RemoteGateEnvironment,
) -> String {
    if backend.kind == GuestBackendKind::Ovh {
        return ovh_flavor_in_effect(
            options.flavor.as_deref(),
            environment.ovh_flavor_env.as_deref(),
        );
    }
    return environment.ovh_flavor_env.clone().unwrap_or_default();
}

/// Run the steps after the machine was made or found,
/// ending its machine on an error.
fn run_the_gate_call_after_the_machine<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    call: &RemoteGateCall,
    options: &RentedGateOptions,
    source: &RentedCommitSource,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    made_now: bool,
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    let provider_name: String = machine_provider_name_of(
        backend,
        chosen.name.as_str(),
        call.environment.provider_records_directory.as_path(),
    );
    if made_now {
        console.stderr_line(
            format!(
                "git-policy rented gate: '{}' is made at {} on the {provider_name} provider",
                chosen.name,
                gate_machine_size_line_of(
                    sizing_kind_of(backend),
                    flavor_for_line(backend, options, &call.environment).as_str()
                )
            )
            .as_str(),
        );
    } else {
        console.stderr_line(
            format!(
                "git-policy rented gate: '{}' stands on the {provider_name} provider",
                chosen.name
            )
            .as_str(),
        );
    }
    console.stderr_line(
        gate_machine_image_line_of(sizing_kind_of(backend), chosen.name.as_str()).as_str(),
    );
    machine.prepare_the_machine(chosen, backend)?;
    prepare_the_gate(machine, chosen, backend)?;
    let release: String = machine.read_the_machines_kernel_release(chosen, backend)?;
    console.stderr_line(gate_machine_kernel_line_of(release.as_str()).as_str());
    if let RentedCommitSource::Fetch {
        fetched,
    } = source
    {
        console.stderr_line(
            format!(
                "git-policy rented gate: checking out commit {} on '{}'",
                fetched.commit, chosen.name
            )
            .as_str(),
        );
    }
    let prepared_source: RentedCommitSource = match source {
        RentedCommitSource::Fetch {
            fetched,
        } => {
            let call_token: String = machine.new_call_token();
            let fetched_ok: bool = machine.fetch_the_commit_in_the_machine(
                chosen,
                backend,
                fetched,
                call_token.as_str(),
            )?;
            if fetched_ok {
                source.clone()
            } else {
                RentedCommitSource::Push {
                    reason: format!(
                        "the machine could not fetch commit {} from the remote, so this call pushes the worktree snapshot as before",
                        fetched.commit
                    ),
                }
            }
        }
        RentedCommitSource::Push {
            ..
        } => source.clone(),
    };
    if matches!(source, RentedCommitSource::Fetch { .. })
        && let RentedCommitSource::Push {
            reason,
        } = &prepared_source
    {
        console.stderr_line(format!("git-policy rented gate: {reason}").as_str());
    }
    if matches!(prepared_source, RentedCommitSource::Push { .. }) {
        machine.push_the_gate_snapshot(chosen, backend, call.root.as_path())?;
    }
    let fetched_commit = match &prepared_source {
        RentedCommitSource::Fetch {
            fetched,
        } => Some(fetched),
        RentedCommitSource::Push {
            ..
        } => None,
    };
    let status: i32 = if options.step == RentedGateStep::Checks {
        run_the_checks(
            machine,
            chosen,
            options.checks_deadline_seconds,
            backend,
            None,
            fetched_commit,
        )?
    } else {
        run_the_gate(
            machine,
            chosen,
            options.checks_deadline_seconds,
            backend,
            None,
            fetched_commit,
        )?
    };
    return finish_rented_gate_call(
        machine,
        chosen,
        backend,
        options.checks_deadline_seconds,
        options.step == RentedGateStep::Gate,
        options.keep_machine,
        status,
        console,
    );
}

/// Run one call of a rented gate and answer the status it ends with.
pub fn remote_gate_main<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    call: &RemoteGateCall,
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    let options: RentedGateOptions = rented_gate_options_of(call.argv.as_slice())?;
    let backend_argv: Vec<String> =
        backend_argv_of(call.argv.as_slice(), options.step.as_str());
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
        return machine.destroy_the_machines_of_the_round(&chosen, &backend);
    }
    let source: RentedCommitSource = match &call.commit_source {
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
    let _watch = machine.announce_the_machine_on_interrupt(&chosen, &backend)?;
    let create_words: Vec<String> = gate_machine_create_words_with(
        sizing_kind_of(&backend),
        options.checks_deadline_seconds,
        options.keep_machine,
    );
    let made_now: bool = machine.make_the_machine_when_none_is_listed(
        &chosen,
        &backend,
        create_words.as_slice(),
    )?;
    let outcome: Result<i32, RemoteVerdictError> =
        run_the_gate_call_after_the_machine(
            machine,
            call,
            &options,
            &source,
            &chosen,
            &backend,
            made_now,
            console,
        );
    return match outcome {
        Ok(status) => Ok(status),
        Err(error) => {
            let _machine_may_bill: bool = finish_the_machine(
                machine,
                &chosen,
                &backend,
                options.keep_machine,
                console,
            );
            Err(error)
        }
    };
}
