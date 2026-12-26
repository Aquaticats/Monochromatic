//! What:
//!  Whether a wait's request is still alive:
//!  the pool's open write round read from its kstat file,
//!  and root's installed pass read from the process table.
//! Why:
//!  The owner's report of 2026-12-26 found the pool's write rounds running 18.7,
//!  30.2 and 15.0 s while a removal waited 30 s,
//!  and root's pass started at 14:30:43 and got past its start check at 14:31:25.
//!  Reading both needs no privilege.
//!  Either one being alive only decides whether the wait goes on;
//!  it never authorizes an action,
//!  and an unreadable pool file is reported rather than read as a closed round.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const read = readTheRequestsLiveness({ kstatRoot, procRoot, rootHalfProgram });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
    read_plain_text_at,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  How long a pool's write round runs before the wait reads it as still writing.
/// Why:
///  The owner's report of 2026-12-26 measured normal rounds under 0.5 s on the real pool,
///  and three rounds of 18.7,
///  30.2 and 15.0 s while a removal waited.
///  Reading the pool's own `/proc/spl/kstat/zfs/<pool>/txgs` needs no privilege,
///  and a round past this normal bound keeps the wait alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_ROUND_IS_LONG = 500n;
/// ```
pub(crate) const A_ROUND_IS_LONG: Duration = Duration::from_millis(500);

/// What:
///  How long a wait runs before it tells the person once why it is still waiting.
/// Why:
///  The owner asked that while waiting longer than a few seconds the person read once why,
///  with the seconds of the open write round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FEW_SECONDS = 5000n;
/// ```
pub(crate) const A_FEW_SECONDS: Duration = Duration::from_secs(5);

/// What:
///  Parse the first whitespace field of `/proc/uptime` as seconds.
/// Why:
///  A field that is no number leaves the round unread rather than guessing a time.
fn a_seconds_figure(one: &str) -> Option<f64> {
    return one.parse::<f64>().ok();
}

/// What:
///  Parse a transaction group's birth time on the boot clock.
/// Why:
///  A line whose birth is no number is skipped rather than read as an old round.
fn a_nanosecond_count(one: &str) -> Option<i128> {
    return one.parse::<i128>().ok();
}

/// What:
///  Whether one character of a process folder's name is a decimal digit.
/// Why:
///  Only numbered process folders describe processes.
fn an_ascii_digit(character: char) -> bool {
    return character.is_ascii_digit();
}

/// What:
///  Whether one byte of a command line ends its first word.
/// Why:
///  `/proc/<pid>/cmdline` separates arguments with zero bytes.
fn a_zero_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// The folder the pool keeps its kstat files under.
pub(crate) const POOL_KSTAT_ROOT: &str = "/proc/spl/kstat/zfs";

/// The tree this process reads mount namespaces and uptime from.
pub(crate) const PROC_ROOT: &str = "/proc";

/// The program root's installed copy runs at.
/// Why:
///  Copied from `attaching_a_zfs_clone_folder`'s `ROOT_COPY_PATH`,
///  which the root modes and the add name,
///  so a root pass that is running is recognised by the program it runs.
pub(crate) const ROOT_HALF_PROGRAM: &str =
    "/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets";

/// What:
///  Where the wait reads whether its request is still alive.
/// Why:
///  A control hands in a stand-in `/proc` and kstat folder,
///  and the release reads this machine's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Liveness = { kstatRoot: string; procRoot: string; rootHalfProgram: string };
/// ```
pub(crate) struct TheRequestsLiveness<'a> {
    /// The folder holding each pool's `txgs` file.
    pub(crate) kstat_root: &'a Path,
    /// The process tree and `uptime` file.
    pub(crate) proc_root: &'a Path,
    /// The program root's installed copy runs at.
    pub(crate) root_half_program: &'a str,
}

impl TheRequestsLiveness<'static> {
    /// What:
    ///  The release's own reads:
    ///  this machine's `/proc` and kstat folder.
    /// Why:
    ///  Reading the pool's write round needs no privilege.
    pub(crate) fn live() -> TheRequestsLiveness<'static> {
        return TheRequestsLiveness {
            kstat_root: Path::new(POOL_KSTAT_ROOT),
            proc_root: Path::new(PROC_ROOT),
            root_half_program: ROOT_HALF_PROGRAM,
        };
    }

    /// What:
    ///  A probe that never finds the request alive,
    ///  so a bounded wait keeps its exact deadline.
    /// Why:
    ///  Controls of the old deadline need a wait that does not read the host they run on.
    pub(crate) fn dead() -> TheRequestsLiveness<'static> {
        return TheRequestsLiveness {
            kstat_root: Path::new("/nonexistent-kstat-root"),
            proc_root: Path::new("/nonexistent-proc-root"),
            root_half_program: ROOT_HALF_PROGRAM,
        };
    }
}

/// What:
///  What one liveness read answered.
/// Why:
///  The wait either goes on with the reason a person reads once,
///  or ends with the words that say why it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LivenessRead = { alive: true; why: string } | { alive: false; why: string };
/// ```
pub(crate) enum LivenessRead {
    /// The pool's round is still open or root's pass still runs.
    Alive {
        /// The reason a person reads.
        why: String,
    },
    /// Neither is true,
    /// or neither could be read.
    NotAlive {
        /// The words the timeout report carries.
        why: String,
    },
}

/// What:
///  What one read of the pool's `txgs` file came to.
/// Why:
///  An unreadable file is its own answer,
///  so a report says it was not read rather than that no round was open.
enum RoundRead {
    /// The open write round has run at least `A_ROUND_IS_LONG`.
    OpenFor(Duration),
    /// No write round is open long.
    Quiet,
    /// The pool's round could not be read.
    Unread(String),
}

/// What:
///  Read the pool's open write round from its own kstat file.
/// Why:
///  `/proc/spl/kstat/zfs/<pool>/txgs` prints the open transaction group with state `O`
///  and its birth in nanoseconds on the boot clock,
///  and reading it needs no privilege.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const round = readTheOpenRound('/proc/spl/kstat/zfs', '/proc');
/// ```
fn read_the_open_round(
    kstat_root: &Path,
    proc_root: &Path,
) -> RoundRead {
    let uptime_path: PathBuf = proc_root.join("uptime");
    let uptime_text: String = match read_plain_text_at(uptime_path.as_path(), SMALL_FILE_LIMIT) {
        Ok(text) => text,
        Err(error) => {
            return RoundRead::Unread(format!(
                "{} could not be read ({error})",
                uptime_path.display()
            ));
        }
    };
    let Some(seconds) = uptime_text
        .split_whitespace()
        .next()
        .and_then(a_seconds_figure)
    else {
        return RoundRead::Unread(format!("{} held no seconds figure", uptime_path.display()));
    };
    let uptime_nanos: i128 = (seconds * 1_000_000_000.0) as i128;
    let pools = match std::fs::read_dir(kstat_root) {
        Ok(listed) => listed,
        Err(error) => {
            return RoundRead::Unread(format!(
                "{} could not be listed ({error})",
                kstat_root.display()
            ));
        }
    };
    let mut longest: Option<Duration> = None;
    let mut unread: Option<String> = None;
    for pool in pools {
        let Ok(entry) = pool else {
            continue;
        };
        let txgs_path: PathBuf = entry.path().join("txgs");
        let text: String = match read_plain_text_at(txgs_path.as_path(), SMALL_FILE_LIMIT) {
            Ok(text) => text,
            Err(error) => {
                unread = Some(format!(
                    "{} could not be read ({error})",
                    txgs_path.display()
                ));
                continue;
            }
        };
        for line in text.lines().skip(1) {
            let mut fields = line.split_whitespace();
            let _txg = fields.next();
            let Some(birth) = fields.next().and_then(a_nanosecond_count) else {
                continue;
            };
            let Some(state) = fields.next() else {
                continue;
            };
            if state != "O" {
                continue;
            }
            let age_nanos: i128 = uptime_nanos.saturating_sub(birth).max(0);
            let age: Duration = Duration::from_nanos(u64::try_from(age_nanos).unwrap_or(u64::MAX));
            let longer: bool = match longest {
                Some(held) => age > held,
                None => true,
            };
            if longer {
                longest = Some(age);
            }
        }
    }
    if let Some(age) = longest
        && age >= A_ROUND_IS_LONG
    {
        return RoundRead::OpenFor(age);
    }
    if let Some(said) = unread {
        return RoundRead::Unread(said);
    }
    return RoundRead::Quiet;
}

/// What:
///  Whether root's pass still runs,
///  read from the process table.
/// Why:
///  Root's handler is a short-lived process that runs one pass,
///  so a live process running that program is a pass still running,
///  and a process tree with none is a dead root half.
fn the_root_half_runs(
    proc_root: &Path,
    program: &str,
) -> Result<bool, String> {
    let listing = match std::fs::read_dir(proc_root) {
        Ok(listed) => listed,
        Err(error) => {
            return Err(format!(
                "{} could not be listed ({error})",
                proc_root.display()
            ));
        }
    };
    for listed in listing {
        let Ok(entry) = listed else {
            continue;
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if !name.chars().all(an_ascii_digit) {
            continue;
        }
        let cmdline: PathBuf = entry.path().join("cmdline");
        let Ok(bytes) = read_plain_file(cmdline.as_path(), SMALL_FILE_LIMIT) else {
            continue;
        };
        let first: &[u8] = bytes.split(a_zero_byte).next().unwrap_or(&[]);
        if first == program.as_bytes() {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
///  Whether the request this wait answers is still alive,
///  and the words that say so.
/// Why:
///  The wait goes on while the pool's round is open or root's pass runs,
///  and a dead root half with no open round ends it as before.
///  Where the pool's round cannot be read the report says so,
///  and the root half alone decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = readTheRequestsLiveness(liveness);
/// ```
pub(crate) fn read_the_requests_liveness(liveness: &TheRequestsLiveness<'_>) -> LivenessRead {
    let round: RoundRead = read_the_open_round(liveness.kstat_root, liveness.proc_root);
    let root_half = the_root_half_runs(liveness.proc_root, liveness.root_half_program);
    let pool_writing: Option<Duration> = match &round {
        RoundRead::OpenFor(age) => Some(*age),
        RoundRead::Quiet | RoundRead::Unread(_) => None,
    };
    let root_running: bool = matches!(root_half, Ok(true));
    if pool_writing.is_some() || root_running {
        let mut parts: Vec<String> = Vec::new();
        if let Some(age) = pool_writing {
            parts.push(format!(
                "the pool is still writing (its open write round has run {} s)",
                age.as_secs()
            ));
        }
        if root_running {
            parts.push(String::from("the root half is still running its pass"));
        }
        return LivenessRead::Alive {
            why: parts.join(", and "),
        };
    }
    let pool_word: String = match &round {
        RoundRead::Unread(said) => format!(
            "The pool's write round could not be read ({said}), so it did not keep the wait going"
        ),
        RoundRead::Quiet | RoundRead::OpenFor(_) => {
            String::from("The pool's write round is not open")
        }
    };
    let root_word: String = match root_half {
        Ok(true) => String::from("the root half is still running its pass"),
        Ok(false) => String::from("the root half is not running"),
        Err(said) => format!("the root half could not be checked ({said})"),
    };
    return LivenessRead::NotAlive {
        why: format!("{pool_word}, and {root_word}"),
    };
}
