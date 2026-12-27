//! What:
//! The long-lived loop of the automatic cleaning:
//! one pass when the last one is an hour old,
//! the first one soon after the start,
//! and the end when podman was not used for three hours.
//! Why:
//! The owner's Bazel model keeps the cleaner while podman is used and lets it end after a while without use.
//! A pass runs the real podman,
//! so it never counts as a use of podman.

/// Import the file type whose lock the service holds for its life.
use std::fs::File;
/// Import the thread sleep between two checks of the state.
use std::thread;
/// Import the span of a wait and the pass schedule.
use std::time::Duration;
/// Import the instant and wall clock of one check.
use std::time::{
    Instant,
    SystemTime,
};

/// Import the old installed units removal of the first start.
use super::old_installed_units::take_away_the_old_units;
/// Import the state functions of the service protocol.
use super::service_state::{
    EndOutcome,
    clear_the_start_marker_of_a_service,
    try_to_end_the_service,
    try_to_hold_the_service_lifetime,
};
/// Import the real Podman program of a pass.
use super::start_of_the_service::REAL_PODMAN_PROGRAM;
/// Import the boot clock and the pass bar.
use crate::lean::age_bars::{
    IDLE_END_SECONDS,
    PASS_DEADLINE_SECONDS,
    PASS_INTERVAL_SECONDS,
};
/// Import the clock question that reads the last pass moment.
use crate::lean::clock_of_this_program::uptime_of_the_last_pass;
/// Import one pass and where its state folder is.
use crate::lean::pass::{
    Pass,
    run_pass,
    state_directory,
};
/// Import the real process table of the pause-process step.
use crate::lean::pause_processes::PauseEnvironment;
/// Import the lines the service writes to its journal.
use crate::lean::report_lines::{
    log_line,
    summary_line,
};

/// What:
/// How long the service sleeps between two looks at its files.
/// Why:
/// It waits for an hour to pass or for three hours without a use,
/// so nothing is lost when it notices that some seconds later,
/// and a service that woke twice a second would keep a laptop's processor from resting.
/// It starts no program for a look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const POLL_INTERVAL_SECONDS = 10;
/// ```
pub const POLL_INTERVAL: Duration = Duration::from_secs(10);

/// What:
/// `pass_is_due` says whether an hourly pass is due at the boot second `uptime_now`.
/// Why:
/// The clock record holds the boot second of the last pass,
/// so a wall clock step changes no schedule,
/// a missing or older record means a pass is due,
/// and a local attempt after a failed pass keeps one hour between attempts.
/// Missed hours make one pass because only the age of the last pass is weighed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const passIsDue = (lastPassUptime: number | undefined, uptimeNow: number, localElapsed: Duration | undefined): boolean => { const clockDue = lastPassUptime !== undefined && uptimeNow >= lastPassUptime ? uptimeNow - lastPassUptime >= 3600 : true; const localDue = localElapsed === undefined || localElapsed >= 3600s; return clockDue && localDue; };
/// ```
pub fn pass_is_due(
    last_pass_uptime: Option<i64>,
    uptime_now: i64,
    local_elapsed: Option<Duration>,
) -> bool {
    let clock_due: bool = match last_pass_uptime {
        Some(previous) if uptime_now >= previous => uptime_now - previous >= PASS_INTERVAL_SECONDS,
        _ => true,
    };
    let local_due: bool = match local_elapsed {
        Some(elapsed) => elapsed >= Duration::from_secs(3600),
        None => true,
    };
    return clock_due && local_due;
}

/// What:
/// `run_one_pass` runs one non-dry pass over the remembered checkouts with the real podman.
/// Why:
/// The pass is what the service is for;
/// its output goes to the journal through the same reporter a manual pass uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runOnePass(state: string): void { const pass = { dryRun: false, limit: 5h, repository: undefined, state }; runPass(pass, '/usr/bin/podman', realPauseEnvironment(), summaryLine); }
/// ```
pub fn run_one_pass(state: &std::path::Path) {
    let pass: Pass = Pass {
        dry_run: false,
        limit: Duration::from_secs(PASS_DEADLINE_SECONDS),
        repository: None,
        state: Some(state.to_path_buf()),
    };
    let _status: u8 = run_pass(
        &pass,
        std::path::Path::new(REAL_PODMAN_PROGRAM),
        &PauseEnvironment::real(),
        &mut summary_line,
    );
}

/// What:
/// `run_the_service` is the hidden process of the transient unit.
/// It answers the exit status of the process.
/// Why:
/// One service per person holds the lifetime lock for its whole life,
/// runs one pass when due,
/// and releases the lock when three hours passed without a use.
/// The end runs before a new pass,
/// so a service whose hour and idle bar pass together ends without starting a pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheService(): number { const state = stateDirectory(); if (state === undefined) return 1; const alive = tryToHoldServiceLifetime(state); if (alive === undefined) return 0; clearTheStartMarkerOfAService(state); takeAwayTheOldUnits(); let local: Instant | undefined; for (;;) { const now = new Date(); const [ending, kept] = tryToEndTheService(state, now, 3h, alive, noStop); alive = kept; if (ending === 'end') return 0; if (passIsDue(uptimeOfLastPass(state), uptimeSeconds(), local?.elapsed())) { runOnePass(state); local = Instant.now(); continue; } sleep(POLL_INTERVAL); } }
/// ```
pub fn run_the_service() -> i32 {
    let Some(state) = state_directory() else {
        log_line("the service has no state folder, so it stops");
        return 1;
    };
    let initial_alive: Option<File> = match try_to_hold_the_service_lifetime(&state) {
        Ok(Some(file)) => Some(file),
        Ok(None) => return 0,
        Err(reason) => {
            log_line(&format!(
                "the service could not take its lifetime lock: {reason}"
            ));
            return 1;
        }
    };
    if let Err(reason) = clear_the_start_marker_of_a_service(&state) {
        log_line(&format!(
            "the service could not clear the start marker: {reason}"
        ));
    }
    for line in take_away_the_old_units() {
        log_line(&line);
    }
    let mut alive: Option<File> = initial_alive;
    let mut local_attempt: Option<Instant> = None;
    loop {
        let now: SystemTime = SystemTime::now();
        let idle: Duration = Duration::from_secs(IDLE_END_SECONDS);
        match try_to_end_the_service(&state, now, idle, alive.take(), &mut |_| return false) {
            Ok((EndOutcome::End, _)) => return 0,
            Ok((EndOutcome::Alive, kept)) => alive = kept,
            Ok((EndOutcome::Stopped, kept)) => alive = kept,
            Err(reason) => {
                log_line(&format!("the service could not check its end: {reason}"));
                return 1;
            }
        }
        let last_pass: Option<i64> = uptime_of_the_last_pass(Some(&state));
        let uptime_now: i64 =
            monochromatic_old_leftover_removal::clock::uptime_seconds().unwrap_or(0);
        let elapsed: Option<Duration> = local_attempt.map(|began| return began.elapsed());
        if pass_is_due(last_pass, uptime_now, elapsed) {
            run_one_pass(&state);
            local_attempt = Some(Instant::now());
            continue;
        }
        thread::sleep(POLL_INTERVAL);
    }
}
