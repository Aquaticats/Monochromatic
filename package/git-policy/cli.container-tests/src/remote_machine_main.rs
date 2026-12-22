//! One round's rented-machine call:
//! options,
//! create,
//! prepare hook,
//! fetch,
//! snapshot hook,
//! action,
//! peak memory and standing message.

use crate::guest_options_backend::GuestBackend;
use crate::guest_options_backend_resolution::{
    guest_backend_word_of, resolve_guest_backend,
};
use crate::guest_options_bounds::FOLDER_MODE;
use crate::guest_options_guest_facts::GuestFacts;
use crate::remote_machine_action_words::RentedAction;
/// The prefix every rented name begins with.
use crate::remote_machine_machines_of_a_round::prefix_of_the_machines_name;
/// The check and Clippy actions run in a rented container where the backend offers one.
use crate::remote_machine_container_action::{
    run_the_action_in_a_container,
    runs_in_a_container,
};
use crate::remote_machine_create::{
    RemoteMachineCreateFailure, make_the_machine_when_none_is_listed,
};
use crate::remote_machine_destroy::destroy_the_machines_of_the_round;
use crate::remote_machine_error::{RemoteMachineFailure, RentedMachineError};
use crate::remote_machine_interrupt_notice::delete_request_of;
use crate::remote_machine_log_names::{
    action_log_of, call_token_of, prepare_log_of,
};
use crate::remote_machine_options::{
    RentedOptions, RentedStep, default_log_dir, rented_options_of,
};
use crate::remote_machine_peak_memory::peak_memory_of_the_machine;
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
use crate::remote_machine_steps::{
    fetch_the_commit_in_the_machine, run_the_action,
};
use crate::rented_commit_git_query::PlainGit;
use crate::rented_commit_source::{
    RentedCommitSource, commit_source_of,
};
use crate::rented_options_javascript_text::javascript_number_to_string;
use crate::rented_options_timeline::MemoryPeak;
use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;

/// Integration points the sibling preparation and snapshot modules supply.
pub trait RemoteMachineHooks {
    fn prepare<R: RemoteMachineProgramRunner>(
        &mut self,
        runner: &mut R,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        call_token: &str,
        lock_path: Option<&str>,
        write: &mut dyn FnMut(&str),
    ) -> Result<(), RemoteMachineFailure>;

    fn push_worktree_snapshot<R: RemoteMachineProgramRunner>(
        &mut self,
        runner: &mut R,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        root: &str,
    ) -> Result<(), RemoteMachineFailure>;
}

fn create_failure(failure: RemoteMachineCreateFailure) -> RemoteMachineFailure {
    return match failure {
        RemoteMachineCreateFailure::Refusal(error) => RemoteMachineFailure::Refusal(error),
        RemoteMachineCreateFailure::Recipe(error) => RemoteMachineFailure::GuestDriver(error),
    };
}

fn make_log_folder(path: &str) -> Result<(), RemoteMachineFailure> {
    let mut builder = DirBuilder::new();
    builder.recursive(true).mode(FOLDER_MODE);
    return builder
        .create(path)
        .map_err(|error| return RemoteMachineFailure::Plain(error.to_string()));
}

fn resolve_backend(argv: &[String]) -> Result<GuestBackend, RemoteMachineFailure> {
    let raw: String = guest_backend_word_of(argv);
    let environment: Option<String> = std::env::var("MVM_BACKEND").ok();
    return resolve_guest_backend(Some(raw.as_str()), environment.as_deref())
        .map_err(RemoteMachineFailure::BackendChoice);
}

fn chosen_facts(options: &RentedOptions, log_dir: Option<&str>) -> GuestFacts {
    return GuestFacts {
        name: options.name.clone(),
        log_dir: match log_dir {
            Some(path) => path.to_owned(),
            None => default_log_dir(),
        },
    };
}

fn push_reason(source: &RentedCommitSource, report: &mut dyn FnMut(&str)) {
    if let RentedCommitSource::Push { reason } = source {
        report(format!("git-policy rented machine: {reason}").as_str());
    }
}

/// Run one complete rented machine call and answer its exit status.
pub fn main<R: RemoteMachineProgramRunner, H: RemoteMachineHooks>(
    runner: &mut R,
    hooks: &mut H,
    argv: &[String],
    root: &str,
    log_dir: Option<&str>,
    call_token: Option<&str>,
    commit_source: Option<RentedCommitSource>,
    report: &mut dyn FnMut(&str),
    write: &mut dyn FnMut(&str),
) -> Result<i32, RemoteMachineFailure> {
    let options: RentedOptions =
        rented_options_of(argv).map_err(RemoteMachineFailure::Refusal)?;
    let backend: GuestBackend = resolve_backend(argv)?;
    let chosen: GuestFacts = chosen_facts(&options, log_dir);
    make_log_folder(chosen.log_dir.as_str())?;
    if options.step == RentedStep::Destroy {
        return destroy_the_machines_of_the_round(runner, &chosen, &backend, report)
            .map_err(RemoteMachineFailure::Refusal);
    }
    let source: RentedCommitSource = match commit_source {
        Some(given) => given,
        None => commit_source_of(&PlainGit::new(), root).map_err(|error| {
            return RemoteMachineFailure::Refusal(RentedMachineError::new(
                error.message().to_owned(),
            ));
        })?,
    };
    push_reason(&source, report);
    // What: a check or Clippy call that may rent a container ends here with the container's answer.
    // Why:  it needs no machine of its own, so none is made, prepared or left standing.
    //  A commit no remote holds cannot be fetched there, so that call keeps the virtual machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (action !== undefined && 'fetched' in source && runsInAContainer(action, backend)) return await runTheActionInAContainer(...);
    // ```
    if let (Some(action), RentedCommitSource::Fetch { fetched }) = (options.step.action(), &source)
        && runs_in_a_container(action, &backend)
    {
        // What: refuse a name without a round's prefix, as a virtual machine's create does.
        // Why:  the documentation's sample name has none on purpose, so a pasted example rents nothing here either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // prefixOfTheMachinesName(chosen.name); // throws for 'sample-r1'
        // ```
        prefix_of_the_machines_name(chosen.name.as_str()).map_err(RemoteMachineFailure::Refusal)?;
        return run_the_action_in_a_container(
            runner,
            action,
            &backend,
            fetched,
            root,
            options.filter_words.as_slice(),
            report,
            write,
        );
    }
    make_the_machine_when_none_is_listed(runner, &chosen, &backend, None, report)
        .map_err(create_failure)?;
    let token: String = match call_token {
        Some(given) => given.to_owned(),
        None => call_token_of(),
    };
    report(
        format!(
            "git-policy rented machine: preparing '{}', whose log of this call is {}/{}",
            chosen.name,
            backend.guest_shared_folder,
            prepare_log_of(token.as_str())
        )
        .as_str(),
    );
    hooks.prepare(
        runner,
        &chosen,
        &backend,
        token.as_str(),
        None,
        write,
    )?;
    let mut prepared_source: RentedCommitSource = source.clone();
    if let RentedCommitSource::Fetch { fetched } = &source {
        report(
            format!(
                "git-policy rented machine: checking out commit {} on '{}'",
                fetched.commit, chosen.name
            )
            .as_str(),
        );
        let fetched_ok: bool = fetch_the_commit_in_the_machine(
            runner,
            &chosen,
            &backend,
            fetched,
            Some(token.as_str()),
            write,
        )?;
        if !fetched_ok {
            prepared_source = RentedCommitSource::Push {
                reason: format!(
                    "the machine could not fetch commit {} from the remote, so this call pushes the worktree snapshot as before",
                    fetched.commit
                ),
            };
            push_reason(&prepared_source, report);
        }
    }
    let fetched_for_action: Option<crate::rented_commit_source::RentedFetchedCommit> =
        match &prepared_source {
            RentedCommitSource::Fetch { fetched } => Some(fetched.clone()),
            RentedCommitSource::Push { .. } => None,
        };
    if fetched_for_action.is_none() {
        report("git-policy rented machine: pushing the worktree snapshot");
        hooks.push_worktree_snapshot(runner, &chosen, &backend, root)?;
    }
    let action: RentedAction = options
        .step
        .action()
        .expect("destroy returned before action steps");
    report(
        format!(
            "git-policy rented machine: running {} on '{}', whose log of this call is {}/{}",
            options.step.as_str(),
            chosen.name,
            backend.guest_shared_folder,
            action_log_of(action, token.as_str())
        )
        .as_str(),
    );
    let status: i32 = run_the_action(
        runner,
        &chosen,
        action,
        &backend,
        options.filter_words.as_slice(),
        Some(token.as_str()),
        fetched_for_action.as_ref(),
        write,
    )?;
    let peak: MemoryPeak = peak_memory_of_the_machine(runner, &chosen, &backend);
    if let MemoryPeak::Found { peak_mib } = peak {
        report(
            format!(
                "git-policy rented machine: '{}' had {} MiB in use at its highest, from its own /proc/meminfo, sampled once a second",
                chosen.name,
                javascript_number_to_string(peak_mib)
            )
            .as_str(),
        );
    }
    report(
        format!(
            "git-policy rented machine: '{}' stands with its build folder, so the next call compiles only what changed; delete it with: {}",
            chosen.name,
            delete_request_of(chosen.name.as_str(), backend.mvm_argument_words.as_slice())
        )
        .as_str(),
    );
    return Ok(status);
}

/// A refusal hooks implementation for a process without preparation bindings.
pub struct UnboundPreparationHooks;

impl RemoteMachineHooks for UnboundPreparationHooks {
    fn prepare<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        chosen: &GuestFacts,
        _backend: &GuestBackend,
        _call_token: &str,
        _lock_path: Option<&str>,
        _write: &mut dyn FnMut(&str),
    ) -> Result<(), RemoteMachineFailure> {
        return Err(RemoteMachineFailure::Refusal(RentedMachineError::new(
            format!(
                "preparing '{}' needs the preparation script binding, which this crate does not hold; this call made the machine and stopped before preparing it",
                chosen.name
            ),
        )));
    }

    fn push_worktree_snapshot<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        chosen: &GuestFacts,
        _backend: &GuestBackend,
        _root: &str,
    ) -> Result<(), RemoteMachineFailure> {
        return Err(RemoteMachineFailure::Refusal(RentedMachineError::new(
            format!(
                "pushing the worktree snapshot for '{}' needs the snapshot binding, which this crate does not hold",
                chosen.name
            ),
        )));
    }
}
