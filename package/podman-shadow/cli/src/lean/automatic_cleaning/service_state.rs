//! What:
//! The state files of the automatic cleaning and the order of steps on both sides of its start and its end.
//! Why:
//! One service per person,
//! the moment of the last use and whether a service runs must be known without asking the user manager.
//! The lock held for the service's lifetime says whether it runs;
//! a short-lived lock around the start and the end orders them so that a call in the moment of the end finds the service or starts a new one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function noteAUseAndClaimTheStart(state: string, now: Date): boolean
//! export function tryToEnd(state: string, now: Date, alive: FileHandle | undefined): boolean
//! ```

/// Import the file and metadata calls of the state folder.
use std::fs;
/// Import the file type whose lock the service holds for its lifetime.
use std::fs::File;
/// Import the file-times type used to set the last-use moment.
use std::fs::FileTimes;
/// Import the lock-failure kinds and the error wrapper of the lock calls.
use std::fs::TryLockError;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the slice of the clock used by the bounded lock wait.
use std::thread;
/// Import the bounded wait of the change lock.
use std::time::Duration;
/// Import the instant and the wall clock of the protocol steps.
use std::time::{
    Instant,
    SystemTime,
};

/// The file whose modification time is the moment of the last call of podman that can leave something behind.
pub const LAST_USE_FILE_NAME: &str = "last-use";

/// The file the running service holds an exclusive lock on for its whole life.
pub const SERVICE_LOCK_FILE_NAME: &str = "service.lock";

/// The file both sides lock briefly around the steps of a start or an end.
pub const SERVICE_CHANGE_LOCK_FILE_NAME: &str = "service-change.lock";

/// The file a call writes after it decided to start the service and before it starts it.
pub const SERVICE_STARTING_FILE_NAME: &str = "service-starting";

/// The file a person creates to keep the automatic cleaning from starting.
pub const NO_AUTOMATIC_CLEANING_FILE_NAME: &str = "no-automatic-cleaning";

/// How long after a call marked a start another call trusts that a service is on its way.
/// A transient unit normally starts within milliseconds;
/// a duplicate start is harmless because only one service can hold the lifetime lock,
/// so the wait only saves program starts.
pub const STARTING_TRUST_SECONDS: u64 = 10;

/// How long a call waits for the short-lived change lock before it goes on without the state answer.
/// The holder keeps the lock for a few file reads and writes only;
/// a holder stopped or killed must not hold a person's podman call.
pub const CHANGE_LOCK_WAIT: Duration = Duration::from_millis(100);

/// The step numbers the protocol reports to a test that stops one side at each step.
pub mod step {
    /// The call has set the last-use time.
    pub const CALL_TOUCHED_LAST_USE: u8 = 1;
    /// The call has taken the change lock.
    pub const CALL_HOLDS_CHANGE_LOCK: u8 = 2;
    /// The call has found no running service through the lifetime lock.
    pub const CALL_FOUND_NO_SERVICE: u8 = 3;
    /// The call has found no recent start marker.
    pub const CALL_FOUND_NO_START: u8 = 4;
    /// The call has written the start marker.
    pub const CALL_MARKED_START: u8 = 5;
    /// The call has released the change lock before it starts the transient unit.
    pub const CALL_RELEASED_CHANGE_LOCK: u8 = 6;
    /// The service has taken the change lock for its end.
    pub const SERVICE_HOLDS_END_LOCK: u8 = 1;
    /// The service has found the last use three hours old.
    pub const SERVICE_FOUND_IDLE: u8 = 2;
    /// The service has released its lifetime lock.
    pub const SERVICE_RELEASED_LIFETIME: u8 = 3;
    /// The service has cleared the start marker and released the change lock.
    pub const SERVICE_CLEARED_STATE: u8 = 4;
}

/// What:
/// `StepHook` is told each protocol step's number and answers whether the process stops there.
/// Why:
/// A test stops either side after every step by returning true,
/// then runs the other side and checks what it finds;
/// production passes a hook that never stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StepHook = (step: number) => boolean;
/// ```
pub type StepHook<'a> = &'a mut dyn FnMut(u8) -> bool;

/// What:
/// `ClaimOutcome` is what a call decided about starting the service.
/// Why:
/// A call that finds a running service or a fresh start marker starts no program;
/// only `Start` runs the transient unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimOutcome = 'start' | 'running' | 'stopped';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaimOutcome {
    /// No service runs and none is starting,
    /// so the caller starts one.
    Start,
    /// The service runs or was just started by another call.
    Running,
    /// A test hook stopped the call at a step.
    Stopped,
}

/// What:
/// `EndOutcome` is what the service decided at one check for its end.
/// Why:
/// A pass or a fresh use keeps it alive;
/// three hours without use lets it release its lifetime lock and stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EndOutcome = 'alive' | 'end' | 'stopped';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EndOutcome {
    /// The last use is younger than the end bar or the lock was busy.
    Alive,
    /// The service released its lifetime lock and may stop.
    End,
    /// A test hook stopped the service at a step.
    Stopped,
}

/// What:
/// `state_file` builds the path of one state file below `state`.
/// Why:
/// Every state file has one name and one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateFile = (state: string, name: string): string => join(state, name);
/// ```
fn state_file(
    state: &Path,
    name: &str,
) -> PathBuf {
    return state.join(name);
}

/// What:
/// `open_lock_file` opens or creates one state file that carries a lock.
/// Why:
/// Both locks need a file to hold their lock on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openLockFile = (path: string): FileHandle => openSync(path, 'a+');
/// ```
fn open_lock_file(path: &Path) -> Result<File, String> {
    return File::options()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| return format!("{}: {error}", path.display()));
}

/// What:
/// `automatic_cleaning_is_off` says whether a person put the off file in the state folder.
/// Why:
/// It is the person's way to keep the automatic cleaning from running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const automaticCleaningIsOff = (state: string): boolean => existsSync(join(state, 'no-automatic-cleaning'));
/// ```
pub fn automatic_cleaning_is_off(state: &Path) -> bool {
    return fs::metadata(state_file(state, NO_AUTOMATIC_CLEANING_FILE_NAME)).is_ok();
}

/// What:
/// `touch_last_use` sets the last-use file's modification time to `now`.
/// Why:
/// Every call that may leave something behind records when podman was last used,
/// and the service reads that moment to decide when to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function touchLastUse(state: string, now: Date): void { mkdirSync(state, { recursive: true }); const f = openSync(join(state, 'last-use'), 'a'); fsetattrSync(f, { mtime: now }); closeSync(f); }
/// ```
pub fn touch_last_use(
    state: &Path,
    now: SystemTime,
) -> Result<(), String> {
    fs::create_dir_all(state).map_err(|error| return format!("{}: {error}", state.display()))?;
    let path: PathBuf = state_file(state, LAST_USE_FILE_NAME);
    let file: File = File::options()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|error| return format!("{}: {error}", path.display()))?;
    return file
        .set_times(FileTimes::new().set_modified(now))
        .map_err(|error| return format!("{}: {error}", path.display()));
}

/// What:
/// `last_use_age` is how long ago the last use was at `now`.
/// Why:
/// The service compares that age with its end bar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lastUseAge = (state: string, now: Date): Duration | undefined => { try { const age = now - statSync(join(state, 'last-use')).mtime; return age < 0 ? zero : age; } catch { return undefined; } };
/// ```
pub fn last_use_age(
    state: &Path,
    now: SystemTime,
) -> Option<Duration> {
    let metadata = fs::metadata(state_file(state, LAST_USE_FILE_NAME)).ok()?;
    let modified: SystemTime = metadata.modified().ok()?;
    return match now.duration_since(modified) {
        Ok(age) => Some(age),
        Err(_) => Some(Duration::ZERO),
    };
}

/// What:
/// `starting_is_recent` says whether a call marked a start less than `STARTING_TRUST_SECONDS` ago.
/// Why:
/// Two calls at nearly the same moment start one service,
/// while a marker left by a call that stopped before its start expires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startingIsRecent = (state: string, now: Date): boolean => { const age = lastUseAge of service-starting; return age !== undefined && age <= 10s; };
/// ```
pub fn starting_is_recent(
    state: &Path,
    now: SystemTime,
) -> bool {
    let Ok(metadata) = fs::metadata(state_file(state, SERVICE_STARTING_FILE_NAME)) else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let age: Duration = match now.duration_since(modified) {
        Ok(found) => found,
        Err(_) => Duration::ZERO,
    };
    return age <= Duration::from_secs(STARTING_TRUST_SECONDS);
}

/// What:
/// `mark_starting` writes the start marker with the moment `now`.
/// Why:
/// A second call sees the marker and starts no second transient unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markStarting(state: string, now: Date): void { mkdirSync(state, { recursive: true }); writeFileSync(join(state, 'service-starting'), String(Math.floor(now.getTime() / 1000))); }
/// ```
pub fn mark_starting(
    state: &Path,
    now: SystemTime,
) -> Result<(), String> {
    fs::create_dir_all(state).map_err(|error| return format!("{}: {error}", state.display()))?;
    let path: PathBuf = state_file(state, SERVICE_STARTING_FILE_NAME);
    let seconds: u64 = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|since| return since.as_secs())
        .unwrap_or(0);
    fs::write(&path, format!("{seconds}\n"))
        .map_err(|error| return format!("{}: {error}", path.display()))?;
    let file: File = File::options()
        .write(true)
        .open(&path)
        .map_err(|error| return format!("{}: {error}", path.display()))?;
    return file
        .set_times(FileTimes::new().set_modified(now))
        .map_err(|error| return format!("{}: {error}", path.display()));
}

/// What:
/// `clear_starting` removes the start marker if one is there.
/// Why:
/// Once the service runs the marker no longer describes the state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clearStarting = (state: string): void => { try { unlinkSync(join(state, 'service-starting')); } catch (e) { if (e.code !== 'ENOENT') throw e; } };
/// ```
pub fn clear_starting(state: &Path) -> Result<(), String> {
    let path: PathBuf = state_file(state, SERVICE_STARTING_FILE_NAME);
    return match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    };
}

/// What:
/// `try_to_hold_the_service_lifetime` takes the lifetime lock when no service holds it.
/// Why:
/// The returned file keeps the lock until it is dropped;
/// `None` means a service runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tryToHoldServiceLifetime = (state: string): FileHandle | undefined => { const f = openSync(join(state, 'service.lock'), 'a+'); try { flockSync(f, 'ex'); return f; } catch (e) { if (e.code === 'EWOULDBLOCK') { closeSync(f); return undefined; } throw e; } };
/// ```
pub fn try_to_hold_the_service_lifetime(state: &Path) -> Result<Option<File>, String> {
    fs::create_dir_all(state).map_err(|error| return format!("{}: {error}", state.display()))?;
    let path: PathBuf = state_file(state, SERVICE_LOCK_FILE_NAME);
    let file: File = open_lock_file(&path)?;
    return match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(format!("{}: {error}", path.display())),
    };
}

/// What:
/// `lock_the_change` takes the short-lived change lock within `wait`.
/// Why:
/// The start and the end are ordered by this lock;
/// `None` means the holder did not release it within the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockTheChange(state: string, wait: Duration): FileHandle | undefined { const f = openSync(join(state, 'service-change.lock'), 'a+'); const deadline = Date.now() + wait; for (;;) { try { flockSync(f, 'exnb'); return f; } catch (e) { if (e.code !== 'EWOULDBLOCK' || Date.now() >= deadline) return undefined; sleep(1); } } }
/// ```
pub fn lock_the_change(
    state: &Path,
    wait: Duration,
) -> Result<Option<File>, String> {
    fs::create_dir_all(state).map_err(|error| return format!("{}: {error}", state.display()))?;
    let path: PathBuf = state_file(state, SERVICE_CHANGE_LOCK_FILE_NAME);
    let file: File = open_lock_file(&path)?;
    let deadline: Instant = Instant::now() + wait;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(TryLockError::WouldBlock) => {
                if Instant::now() >= deadline {
                    return Ok(None);
                }
                thread::sleep(Duration::from_millis(1));
            }
            Err(TryLockError::Error(error)) => return Err(format!("{}: {error}", path.display())),
        }
    }
}

/// What:
/// `note_a_use_and_claim_the_start` records the use and answers whether this call starts the service.
/// Why:
/// The order is:
/// the call sets the last-use time first,
/// then takes the change lock,
/// then asks the lifetime lock whether a service runs,
/// then checks the start marker,
/// writes the marker,
/// and releases the change lock before it starts the unit.
/// The service in its end takes the change lock,
/// reads the last-use time,
/// and only when it is three hours old releases the lifetime lock.
/// Thus a call that set the last-use time before the service read it keeps the service alive,
/// and a call that set it after the read waits for the lock and finds the lifetime lock free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteAUseAndClaimTheStart(state: string, now: Date, hook: StepHook): ClaimOutcome { touchLastUse(state, now); if (hook(1)) return 'stopped'; const change = lockTheChange(state, 100ms); if (change === undefined) return 'start'; if (hook(2)) return 'stopped'; if (tryToHoldServiceLifetime(state) === undefined) return 'running'; if (hook(3)) return 'stopped'; if (startingIsRecent(state, now)) return 'running'; if (hook(4)) return 'stopped'; markStarting(state, now); if (hook(5)) return 'stopped'; drop(change); if (hook(6)) return 'stopped'; return 'start'; }
/// ```
pub fn note_a_use_and_claim_the_start(
    state: &Path,
    now: SystemTime,
    hook: StepHook<'_>,
) -> Result<ClaimOutcome, String> {
    touch_last_use(state, now)?;
    if hook(step::CALL_TOUCHED_LAST_USE) {
        return Ok(ClaimOutcome::Stopped);
    }
    let Some(change) = lock_the_change(state, CHANGE_LOCK_WAIT)? else {
        return Ok(ClaimOutcome::Start);
    };
    if hook(step::CALL_HOLDS_CHANGE_LOCK) {
        return Ok(ClaimOutcome::Stopped);
    }
    if try_to_hold_the_service_lifetime(state)?.is_none() {
        return Ok(ClaimOutcome::Running);
    }
    if hook(step::CALL_FOUND_NO_SERVICE) {
        return Ok(ClaimOutcome::Stopped);
    }
    if starting_is_recent(state, now) {
        return Ok(ClaimOutcome::Running);
    }
    if hook(step::CALL_FOUND_NO_START) {
        return Ok(ClaimOutcome::Stopped);
    }
    mark_starting(state, now)?;
    if hook(step::CALL_MARKED_START) {
        return Ok(ClaimOutcome::Stopped);
    }
    drop(change);
    if hook(step::CALL_RELEASED_CHANGE_LOCK) {
        return Ok(ClaimOutcome::Stopped);
    }
    return Ok(ClaimOutcome::Start);
}

/// What:
/// `clear_the_start_marker_of_a_service` takes the change lock,
/// clears the start marker,
/// and releases the lock.
/// Why:
/// The service takes over the marker the call wrote before starting the unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearTheStartMarkerOfAService(state: string): void { const change = lockTheChange(state, 100ms); if (change === undefined) return; clearStarting(state); }
/// ```
pub fn clear_the_start_marker_of_a_service(state: &Path) -> Result<(), String> {
    let Some(_change) = lock_the_change(state, CHANGE_LOCK_WAIT)? else {
        return Ok(());
    };
    return clear_starting(state);
}

/// What:
/// `try_to_end_the_service` checks whether the last use is `idle` old and releases `alive` when it is.
/// Why:
/// It takes the change lock and reads the last-use time again under it,
/// so a call that set the time before this read keeps the service alive,
/// while a call after the lock takes the freed lifetime lock and starts a new service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryToEndTheService(state: string, now: Date, idle: Duration, alive: FileHandle | undefined, hook: StepHook): EndOutcome { const change = lockTheChange(state, 0ms); if (change === undefined) return 'alive'; if (hook(1)) return 'stopped'; if (lastUseAge(state, now) < idle) return 'alive'; if (hook(2)) return 'stopped'; drop(alive); if (hook(3)) return 'stopped'; clearStarting(state); drop(change); if (hook(4)) return 'stopped'; return 'end'; }
/// ```
pub fn try_to_end_the_service(
    state: &Path,
    now: SystemTime,
    idle: Duration,
    alive: Option<File>,
    hook: StepHook<'_>,
) -> Result<(EndOutcome, Option<File>), String> {
    let Some(change) = lock_the_change(state, Duration::ZERO)? else {
        return Ok((EndOutcome::Alive, alive));
    };
    if hook(step::SERVICE_HOLDS_END_LOCK) {
        return Ok((EndOutcome::Stopped, alive));
    }
    let age: Option<Duration> = last_use_age(state, now);
    if age.is_some_and(|found| return found < idle) {
        drop(change);
        return Ok((EndOutcome::Alive, alive));
    }
    if hook(step::SERVICE_FOUND_IDLE) {
        return Ok((EndOutcome::Stopped, alive));
    }
    drop(alive);
    if hook(step::SERVICE_RELEASED_LIFETIME) {
        return Ok((EndOutcome::Stopped, None));
    }
    clear_starting(state)?;
    drop(change);
    if hook(step::SERVICE_CLEARED_STATE) {
        return Ok((EndOutcome::Stopped, None));
    }
    return Ok((EndOutcome::End, None));
}
