//! What:
//!  The steps of a gate call after its machine was made or found.
//! Why:
//!  They end in the verdict on every path but an error,
//!  whose machines the caller ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runTheGateCallAfterTheMachine } from './remote_verdict_gate_call';
//! ```

/// Import the guest backend record and kind and their helpers,
/// which give the provider name and the sizing kind of a resolved backend.
use crate::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    kind_word,
    machine_provider_name_of,
};
/// Import the guest facts record naming the guest and log folder the call works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the words and records of a checks call beside a gate.
use crate::remote_verdict_checks_machine::{
    BesideGate,
    ChecksMachineHad,
};
/// Import the wait for the program built here and its copy.
use crate::remote_ready_program_delivery::{
    ProgramDelivery,
    deliver_the_program,
};
/// Import the running build of that program.
use crate::remote_ready_program_thread::RunningProgramBuild;
/// Import the console trait the call prints its lines and reads its clock through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the gate's refusal type this call answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the call's own records.
use crate::remote_verdict_gate::{
    RemoteGateCall,
    RemoteGateEnvironment,
};
/// Import the start of the checks call beside the gate.
use crate::remote_verdict_gate_beside::start_the_checks_beside;
/// Import what the gate does with the checks call beside it.
use crate::remote_verdict_gate_beside::{
    ChecksBeside,
    end_the_checks_call,
    finish_the_checks_beside_a_gate,
    wait_for_the_checks_call,
};
/// Import the report stage:
/// it reads the call's files,
/// prints them and ends the machine.
use crate::remote_verdict_gate_report::finish_rented_gate_call;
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
/// Import the commit source record and its reader that decide which commit the machine fetches.
use crate::rented_commit_source::{RentedCommitSource, RentedFetchedCommit};
/// Import the gate option record,
/// its step words and its parser.
use crate::rented_options_command_line::{
    RentedGateOptions,
    RentedGateStep,
};
/// Import the rented sizing backend kind under a local name,
/// since the gate's backend kind carries the same variants.
use crate::rented_options_guest_backend_kind::GuestBackendKind as SizingKind;
/// Import the machine image words builder and its two printed image and kernel lines.
use crate::rented_options_machine_image::{
    gate_machine_image_line_of,
    gate_machine_kernel_line_of,
};
/// Import the machine size and flavor judgment and its printed lines.
use crate::rented_options_machine_size::{
    gate_machine_size_line_of,
    ovh_flavor_in_effect,
};

/// Map the resolved backend kind to the sizing and image functions' kind.
pub(crate) fn sizing_kind_of(backend: &GuestBackend) -> SizingKind {
    return SizingKind::from_name(kind_word(backend.kind))
        .expect("every resolved backend kind has a sizing kind");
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
pub(crate) fn run_the_gate_call_after_the_machine<Machine: RemoteGateMachineOperations + ?Sized>(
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
    building: Option<Box<dyn RunningProgramBuild>>,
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
        start_the_checks_beside(
            machine, chosen, backend, options, source, watch, checks, console,
        );
    }
    // What:     `match` picks the commit out of the source, or `None` for a pushed snapshot.
    // Why:      The preparation begins the fetch of that commit beside its own steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // machine.prepareTheMachine(chosen, backend, source.kind === 'fetch' ? source.fetched : undefined);
    // ```
    let to_fetch: Option<&RentedFetchedCommit> = match source {
        RentedCommitSource::Fetch {
            fetched,
        } => Some(fetched),
        RentedCommitSource::Push {
            ..
        } => None,
    };
    machine.prepare_the_machine(chosen, backend, to_fetch)?;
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
    if let Some(ChecksMachineHad::NotHad {
        reason,
    }) = had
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
    let delivery: Option<ProgramDelivery> = building
        .map(|running| return deliver_the_program(machine, chosen, backend, running, console));
    let ready_program: Option<&str> = delivery
        .as_ref()
        .and_then(|delivered| return delivered.guest_path.as_deref());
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
                ready_program,
            )?
        } else {
            run_the_gate(
                machine,
                chosen,
                options.checks_deadline_seconds,
                backend,
                None,
                fetched_commit,
                ready_program,
            )?
        };
        let seconds: i64 = console.now_milliseconds().saturating_sub(started) / 1_000;
        console.stderr_line(
            format!(
                "git-policy rented gate: the gate script was followed to its end in {seconds} s"
            )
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
        delivery.as_ref(),
        console,
    )?;
    if left_standing && verdict == 0 {
        return Ok(1);
    }
    return Ok(verdict);
}
