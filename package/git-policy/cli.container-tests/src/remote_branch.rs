//! What:
//!  Check one wrapper branch on rented machines and land it when every step is green.
//! Why:
//!  This is the Rust equivalent of `native:rented:branch`:
//!  it finds or makes the branch worktree,
//!  refuses uncommitted changes,
//!  merges main when asked,
//!  publishes the branch,
//!  runs lints and tests on rented machines,
//!  destroys both prefixes and proves them gone,
//!  then hands the branch to its landing command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const status = await main({ argv, root, environment, landingCommand, runRentedTask, runLandingCommand, print, now, sleep, logDirectory });
//! ```

/// Import the backend resolution and backend record.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the backend resolver that turns the run's backend word and environment into the backend record the rented steps read.
use crate::guest_options_backend_resolution::resolve_guest_backend;
/// Import lexical path resolution.
use crate::release_smoke_paths::resolve_path;
/// Import the branch steps before machines run.
use crate::remote_branch_branching::{
    assert_worktree_clean,
    head_commit_of_worktree,
    merge_main_into_branch_if_asked,
    publish_branch_to_origin,
};
/// Import the cleanup run and state.
use crate::remote_branch_cleanup::{
    CleanupState,
    MachineNames,
    machine_cleanup_of,
};
/// Import the branch command seam and records.
use crate::remote_branch_commands::{
    MachineSlot,
    RemoteBranchCommands,
    RentedTaskRequest,
};
/// Import the branch refusal type.
use crate::remote_branch_error::RemoteBranchError;
/// Import the landing handoff.
use crate::remote_branch_landing::{
    landing_command_words_of,
    run_landing_calls,
};
/// Import the red message printer.
use crate::remote_branch_lines::{
    RedStep,
    red_message_of,
};
/// Import the settings reader.
use crate::remote_branch_settings::{
    BranchSettings,
    branch_settings_of,
};
/// Import the step runner and result.
use crate::remote_branch_step::{
    StepResult,
    run_rented_step,
};
/// Import the worktree functions.
use crate::remote_branch_worktree::{
    EnsuredWorktree,
    ensure_worktree_for_branch,
    main_checkout_of,
    remove_made_worktree,
};
/// Import filesystem path helpers.
use std::path::Path;
/// Import the owned path type the settings path,
/// the made worktree path and the log paths the branch check keeps are built as.
use std::path::PathBuf;

/// Folders below a worktree where the rented tasks and this check keep logs.
const RENTED_LOG_FOLDER_PARTS: [&str; 5] = [
    "package",
    "git-policy",
    "cli",
    "target",
    "rented-machine-logs",
];

/// Re-export the branch check options and production clock helpers.
pub use crate::remote_branch_options::{
    BranchRunOptions,
    default_repository_root,
    sleep_milliseconds,
    system_now_milliseconds,
};
/// Run one branch check.
pub fn main(
    argv: &[String],
    commands: &dyn RemoteBranchCommands,
    options: &mut BranchRunOptions<'_>,
) -> Result<i32, RemoteBranchError> {
    // What: `settings_word` is the first argument after the program name.
    // Why:  a missing settings path is the usage refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [settingsWord] = argv;
    // if (settingsWord === undefined) throw new RentedMachineError('usage: native:rented:branch -- <settings.json>');
    // ```
    let Some(settings_word) = argv.first() else {
        return Err(RemoteBranchError::rented_machine(
            "usage: native:rented:branch -- <settings.json>",
        ));
    };
    // What: `settings_path` is the resolved absolute settings path.
    // Why:  relative settings words resolve against the process directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settingsPath = resolve(settingsWord);
    // ```
    let settings_path: PathBuf = match resolve_path(Path::new(settings_word.as_str())) {
        Ok(path) => path,
        Err(error) => return Err(RemoteBranchError::plain(error.to_string())),
    };
    let settings_path_text: String = settings_path.to_string_lossy().into_owned();
    let settings: BranchSettings = branch_settings_of(settings_path_text.as_str())?;
    // What: `settings_directory` is the folder the landing entries resolve against.
    // Why:  a land entry is relative to the settings file's own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settingsDirectory = dirname(settingsPath);
    // ```
    let settings_directory: String = match settings_path.parent() {
        Some(parent) => parent.to_string_lossy().into_owned(),
        None => String::new(),
    };
    // What: `backend` is resolved from MVM_BACKEND before any step or worktree.
    // Why:  a run with no named backend refuses before renting anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = resolveGuestBackend({ env: environment });
    // ```
    let backend: GuestBackend =
        match resolve_guest_backend(None, options.environment.get("MVM_BACKEND")) {
            Ok(record) => record,
            Err(error) => {
                return Err(RemoteBranchError::plain(error.message().to_owned()));
            }
        };
    // What: `repository_root` is the main checkout of the repository.
    // Why:  standing worktrees and made worktrees hang off that checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repositoryRoot = await mainCheckoutOf({ root, environment });
    // ```
    let repository_root: String =
        main_checkout_of(commands, options.root.as_str(), &options.environment)?;
    // What: `worktree_info` is the branch worktree, standing or made now.
    // Why:  every step runs there and a made worktree is removed at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktreeInfo = await ensureWorktreeForBranch({ repositoryRoot, branch: settings.branch, environment, print });
    // ```
    let worktree_info: EnsuredWorktree = ensure_worktree_for_branch(
        commands,
        repository_root.as_str(),
        settings.branch.as_str(),
        &options.environment,
        options.print,
    )?;
    // What: `body_result` runs the check body with machine and step cleanup.
    // Why:  worktree removal happens after every ending, even when the body failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using worktreeCleanup = ...;
    // try { ... } finally { removeMadeWorktree(...); }
    // ```
    let body_result: Result<i32, RemoteBranchError> = run_branch_body(
        commands,
        &settings,
        &backend,
        &repository_root,
        settings_directory.as_str(),
        &worktree_info,
        options,
    );
    // What: `made` is the worktree this call made, if any.
    // Why:  only a made worktree is removed; a standing one stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (worktreeInfo.madeWorktree === undefined) return;
    // ```
    if let Some(made) = worktree_info.made_worktree.as_deref() {
        remove_made_worktree(
            commands,
            repository_root.as_str(),
            made,
            &options.environment,
            options.print,
        );
    }
    return body_result;
}

/// The branch check after the worktree is found.
fn run_branch_body(
    commands: &dyn RemoteBranchCommands,
    settings: &BranchSettings,
    backend: &GuestBackend,
    repository_root: &str,
    settings_directory: &str,
    worktree_info: &EnsuredWorktree,
    options: &mut BranchRunOptions<'_>,
) -> Result<i32, RemoteBranchError> {
    let worktree: &str = worktree_info.worktree.as_str();
    assert_worktree_clean(commands, worktree, &options.environment)?;
    merge_main_into_branch_if_asked(
        commands,
        worktree,
        settings.merge_main,
        &options.environment,
        options.print,
        options.now,
    )?;
    let head: String = head_commit_of_worktree(commands, worktree, &options.environment)?;
    publish_branch_to_origin(
        commands,
        worktree,
        settings.branch.as_str(),
        head.as_str(),
        &options.environment,
        options.print,
        options.now,
        options.sleep,
    )?;
    // What: `machine_slots` are the two prefixed machine names.
    // Why:  r1 runs lints and r2 tests unless one machine is asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const machineSlots = { r1: `${settings.letters}-r1`, r2: `${settings.lettersForTests}-r2` };
    // ```
    let machines = MachineNames {
        r1: format!("{}-r1", settings.letters),
        r2: format!("{}-r2", settings.letters_for_tests),
    };
    // What: `create_log_path` is the worktree's mvm create log path.
    // Why:  the account-full test reads its tail when the output names it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const createLogPath = join(worktree, ...RENTED_LOG_FOLDER_PARTS, 'mvm-create.log');
    // ```
    let mut create_log_path: PathBuf = PathBuf::from(worktree);
    for part in RENTED_LOG_FOLDER_PARTS {
        create_log_path.push(part);
    }
    create_log_path.push("mvm-create.log");
    let create_log_text: String = create_log_path.to_string_lossy().into_owned();
    // What: `step_log_directory` is the caller's log folder or the worktree default.
    // Why:  masked step logs land beside the worktree's rented machine logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepLogDirectory = logDirectory ?? join(worktree, ...RENTED_LOG_FOLDER_PARTS);
    // ```
    let step_log_directory: String = match options.log_directory.as_deref() {
        Some(folder) => folder.to_owned(),
        None => {
            let mut path: PathBuf = PathBuf::from(worktree);
            for part in RENTED_LOG_FOLDER_PARTS {
                path.push(part);
            }
            path.to_string_lossy().into_owned()
        }
    };
    let mut red: Vec<RedStep> = Vec::new();
    let mut cleanup: CleanupState = CleanupState {
        proved: true,
    };
    // What: `steps_result` runs every lint and test step in order.
    // Why:  cleanup must run even when a step returns an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using machineCleanup = machineCleanupOf(...);
    // if (settings.oneMachine) { await lints(); await tests(); } else { await Promise.all([lints(), tests()]); }
    // ```
    let steps_result: Result<(), RemoteBranchError> = run_steps(
        commands,
        settings,
        backend,
        &machines,
        create_log_text.as_str(),
        step_log_directory.as_str(),
        options,
        worktree,
        &mut red,
    );
    let cleanup_result: Result<(), RemoteBranchError> = machine_cleanup_of(
        commands,
        worktree,
        repository_root,
        &machines,
        settings.letters.as_str(),
        settings.letters_for_tests.as_str(),
        &options.environment,
        backend,
        options.print,
        &mut cleanup,
    );
    steps_result?;
    cleanup_result?;
    if !red.is_empty() {
        (options.print)(red_message_of(red.as_slice()));
        return Ok(1);
    }
    if !cleanup.proved {
        (options.print)(String::from(
            "NOT LANDED, the listing after the destroys did not prove the machines of the round gone",
        ));
        return Ok(1);
    }
    // What: `resolved_landing` is the caller's command words or the repository's source.
    // Why:  landing runs only after every step and listing is green.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolvedLandingCommand = landingCommand ?? await landingCommandWordsOf({ repositoryRoot });
    // ```
    let resolved_landing: Vec<String> = match options.landing_command.clone() {
        Some(command) => command,
        None => landing_command_words_of(repository_root)?,
    };
    let statuses: Vec<i32> = run_landing_calls(
        commands,
        settings.land.as_slice(),
        settings_directory,
        repository_root,
        resolved_landing.as_slice(),
        &options.environment,
        settings.letters.as_str(),
        settings.letters_for_tests.as_str(),
        options.print,
    )?;
    for status in statuses {
        if status != 0 {
            return Ok(1);
        }
    }
    return Ok(0);
}

/// Run every lint and test step,
/// appending each red step.
fn run_steps(
    commands: &dyn RemoteBranchCommands,
    settings: &BranchSettings,
    backend: &GuestBackend,
    machines: &MachineNames,
    create_log_text: &str,
    step_log_directory: &str,
    options: &mut BranchRunOptions<'_>,
    worktree: &str,
    red: &mut Vec<RedStep>,
) -> Result<(), RemoteBranchError> {
    // What: `run_one` runs one action on one slot and records a red result.
    // Why:  lints and tests share the same step call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function oneStep({ slot, action, filterWords }) { ... }
    // ```
    let mut run_one = |slot: MachineSlot,
                       action: &str,
                       filter_words: Vec<String>|
     -> Result<(), RemoteBranchError> {
        // What: `machine` is the prefixed name for this slot.
        // Why:  the rented task names its machine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // machine: machineSlots[slot]
        // ```
        let machine: String = match slot {
            MachineSlot::R1 => machines.r1.clone(),
            MachineSlot::R2 => machines.r2.clone(),
        };
        let request = RentedTaskRequest {
            worktree: worktree.to_owned(),
            backend: backend.clone(),
            action: action.to_owned(),
            slot,
            machine,
            filter_words,
            environment: options.environment.clone(),
        };
        let result: StepResult = run_rented_step(
            commands,
            &request,
            settings,
            create_log_text,
            step_log_directory,
            options.print,
            options.now,
            options.sleep,
        )?;
        if let StepResult::Red(step) = result {
            red.push(step);
        }
        return Ok(());
    };
    // What: `run_lints` runs the configured lint actions on r1.
    // Why:  lints run one after the other in settings order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const what of settings.lints) await oneStep({ slot: 'r1', action: what, filterWords: [] });
    // ```
    let run_lints = |step_runner: &mut dyn FnMut(
        MachineSlot,
        &str,
        Vec<String>,
    ) -> Result<(), RemoteBranchError>|
     -> Result<(), RemoteBranchError> {
        for what in &settings.lints {
            step_runner(MachineSlot::R1, what.as_str(), Vec::new())?;
        }
        return Ok(());
    };
    // What: `run_tests` runs library and executable filters on the test slot.
    // Why:  one machine runs them on r1, otherwise r2.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slot = settings.oneMachine ? 'r1' : 'r2';
    // for (const filter of settings.library) await oneStep({ slot, action: 'test', filterWords: [filter] });
    // for (const filter of settings.program) await oneStep({ slot, action: 'test:binary', filterWords: [filter] });
    // ```
    let run_tests = |step_runner: &mut dyn FnMut(
        MachineSlot,
        &str,
        Vec<String>,
    ) -> Result<(), RemoteBranchError>|
     -> Result<(), RemoteBranchError> {
        let slot: MachineSlot = if settings.one_machine {
            MachineSlot::R1
        } else {
            MachineSlot::R2
        };
        for filter in &settings.library {
            step_runner(slot, "test", vec![filter.clone()])?;
        }
        for filter in &settings.program {
            step_runner(slot, "test:binary", vec![filter.clone()])?;
        }
        return Ok(());
    };
    run_lints(&mut run_one)?;
    return run_tests(&mut run_one);
}
