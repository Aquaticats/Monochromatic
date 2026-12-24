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
use crate::remote_verdict_machine_operations::{
    RemoteGateMachineOperations,
    RemoteGateWatch,
};
/// Import the three in-machine steps the call runs:
/// gate preparation,
/// the gate script and the checks script.
use crate::remote_verdict_run::{
    prepare_the_gate,
    run_the_checks,
    run_the_checks_beside_a_gate,
    run_the_gate,
    run_the_gate_without_checks,
};
/// Import the words and records of a checks call beside a gate.
use crate::remote_verdict_checks_machine::{
    BesideGate,
    ChecksMachineHad,
    ChecksMachineRequest,
    checks_machine_name_of,
    take_beside_gate_words,
};
/// Import the writer of the file that says the second machine is made.
use crate::remote_verdict_checks_process::{
    HAD_MARKER,
    write_checks_machine_file,
};
/// Import what the gate does with the checks call beside it.
use crate::remote_verdict_gate_beside::{
    ChecksBeside,
    checks_request_of,
    end_the_checks_call,
    finish_the_checks_beside_a_gate,
    wait_for_the_checks_call,
};
/// Import the plain Git query that reads the branch and commit the snapshot is made from.
use crate::rented_commit_git_query::PlainGit;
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

/// What:
///  `start_the_checks_beside` asks for the checks call on a second machine,
///  and fills the slot when one starts.
///  `&mut Option<ChecksBeside>` lends the caller's empty slot to be written.
/// Why:
///  two machines are held to one commit,
///  so a call with none keeps to one machine and says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheChecksBeside(..., slot: { checks?: ChecksBeside }): void
/// ```
fn start_the_checks_beside<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    options: &RentedGateOptions,
    source: &RentedCommitSource,
    watch: &dyn RemoteGateWatch,
    checks: &mut Option<ChecksBeside>,
    console: &mut dyn RemoteGateConsole,
) {
    // `let ... else` unwraps the fetched commit or takes the branch that returns.
    let RentedCommitSource::Fetch { fetched } = source else {
        console.stderr_line(
            format!(
                "git-policy rented gate: no second machine: both would have to run one commit and this call has none to fetch, so the checks run beside the containers on '{}'",
                chosen.name
            )
            .as_str(),
        );
        return;
    };
    let request: ChecksMachineRequest = checks_request_of(chosen, backend, options, fetched);
    // `match` takes both outcomes of the start.
    match machine.start_the_checks_machine(&request) {
        Ok(running) => {
            watch.end_the_checks_on_interrupt(request.name.as_str(), running.process_group());
            console.stderr_line(
                format!(
                    "git-policy rented gate: the package's checks run on a second machine, '{}', beside the containers on '{}'",
                    request.name, chosen.name
                )
                .as_str(),
            );
            // `*checks =` writes into the lent slot.
            *checks = Some(ChecksBeside {
                running,
                chosen: GuestFacts {
                    name: request.name,
                    log_dir: request.log_dir,
                },
                commit: fetched.commit.clone(),
            });
        }
        Err(reason) => {
            console.stderr_line(
                format!(
                    "git-policy rented gate: the second machine cannot be had ({reason}), so the checks run beside the containers on '{}', as they did before there were two",
                    chosen.name
                )
                .as_str(),
            );
        }
    }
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
    watch: &dyn RemoteGateWatch,
    beside_gate: Option<&BesideGate>,
    checks: &mut Option<ChecksBeside>,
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
    // The second machine is asked for now,
    // so it is made and prepared while this one is.
    if options.step == RentedGateStep::Gate {
        start_the_checks_beside(machine, chosen, backend, options, source, watch, checks, console);
    }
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
    // Set when ending the second machine could not prove it gone.
    let mut left_standing: bool = false;
    if matches!(prepared_source, RentedCommitSource::Push { .. }) {
        // A checks call beside a gate runs that gate's commit or nothing.
        if let Some(gate) = beside_gate {
            return Err(RemoteVerdictError::rented_machine(format!(
                "'{}' could not fetch commit {}, the commit of the gate on '{}', so the checks do not run",
                chosen.name, gate.commit, gate.gate_machine
            )));
        }
        // `take()` moves the value out of the slot and leaves it empty.
        if let Some(beside) = checks.take() {
            console.stderr_line(
                format!(
                    "git-policy rented gate: no commit is left to hold two machines to, so '{}' is ended and the checks run beside the containers on '{}'",
                    beside.chosen.name, chosen.name
                )
                .as_str(),
            );
            left_standing = end_the_checks_call(machine, beside, backend, console);
        }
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
    // A second machine that cannot be had leaves the checks where they were.
    let had: Option<ChecksMachineHad> = checks
        .as_mut()
        .map(|beside| return beside.running.wait_until_the_machine_is_had());
    if let Some(ChecksMachineHad::NotHad { reason }) = had
        && let Some(mut beside) = checks.take()
    {
        console.stderr_line(
            format!(
                "git-policy rented gate: the second machine '{}' cannot be had ({reason}), so the checks run beside the containers on '{}', as they did before there were two",
                beside.chosen.name, chosen.name
            )
            .as_str(),
        );
        beside.running.stop();
        let (_end, may_bill) = wait_for_the_checks_call(machine, beside, backend, console);
        left_standing = may_bill;
    }
    let status: i32 = if beside_gate.is_some() {
        run_the_checks_beside_a_gate(
            machine,
            chosen,
            options.checks_deadline_seconds,
            backend,
            fetched_commit,
        )?
    } else if options.step == RentedGateStep::Checks {
        run_the_checks(
            machine,
            chosen,
            options.checks_deadline_seconds,
            backend,
            None,
            fetched_commit,
        )?
    } else {
        let started: i64 = console.now_milliseconds();
        let found: i32 = if checks.is_some() {
            run_the_gate_without_checks(
                machine,
                chosen,
                options.checks_deadline_seconds,
                backend,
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
        let seconds: i64 = console.now_milliseconds().saturating_sub(started) / 1_000;
        console.stderr_line(
            format!("git-policy rented gate: the gate script was followed to its end in {seconds} s")
                .as_str(),
        );
        found
    };
    if beside_gate.is_some() {
        return Ok(finish_the_checks_beside_a_gate(
            machine,
            chosen,
            backend,
            options.checks_deadline_seconds,
            status,
            console,
        ));
    }
    let verdict: i32 = finish_rented_gate_call(
        machine,
        chosen,
        backend,
        options.checks_deadline_seconds,
        options.step == RentedGateStep::Gate,
        options.keep_machine,
        status,
        checks.take(),
        console,
    )?;
    if left_standing && verdict == 0 {
        return Ok(1);
    }
    return Ok(verdict);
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
        return machine.destroy_the_machines_of_the_round(&chosen, &backend);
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
    let source: RentedCommitSource = match named_by_the_gate.as_ref().or(call.commit_source.as_ref()) {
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
    let create_words: Vec<String> = gate_machine_create_words_with(sizing_kind_of(&backend), options.checks_deadline_seconds, options.keep_machine);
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
    let outcome: Result<i32, RemoteVerdictError> =
        run_the_gate_call_after_the_machine(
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
