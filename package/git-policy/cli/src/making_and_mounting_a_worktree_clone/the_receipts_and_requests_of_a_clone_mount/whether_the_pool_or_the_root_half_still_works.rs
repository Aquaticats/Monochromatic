//! What:
//!  Whether a wait's request is still alive:
//!  the clone's pool writing one transaction group slowly,
//!  and root's installed pass read from the process table.
//! Why:
//!  The owner's report of 2026-12-26 found the pool's write rounds running 18.7,
//!  30.2 and 15.0 s while a removal waited 30 s,
//!  and root's pass started at 14:30:43 and got past its start check at 14:31:25.
//!  OpenZFS `zfs-2.4.5`,
//!  the module version this host reports,
//!  module/zfs/spa_stats.c `spa_txg_history_show` writes:
//!
//!  ```c
//!  case TXG_STATE_OPEN:          state = 'O'; break;
//!  case TXG_STATE_QUIESCED:      state = 'Q'; break;
//!  case TXG_STATE_WAIT_FOR_SYNC: state = 'W'; break;
//!  case TXG_STATE_SYNCED:        state = 'S'; break;
//!  case TXG_STATE_COMMITTED:     state = 'C'; break;
//!  ```
//!
//!  and computes the last columns as:
//!
//!  ```c
//!  if (sth->times[TXG_STATE_WAIT_FOR_SYNC])
//!  wait = sth->times[TXG_STATE_WAIT_FOR_SYNC] -
//!      sth->times[TXG_STATE_QUIESCED];
//!  if (sth->times[TXG_STATE_SYNCED])
//!  sync = sth->times[TXG_STATE_SYNCED] -
//!      sth->times[TXG_STATE_WAIT_FOR_SYNC];
//!  ```
//!
//!  `spa_txg_history_init_io` records `TXG_STATE_WAIT_FOR_SYNC` with `gethrtime()`
//!  and increments the state,
//!  so `S` is the group syncing now,
//!  and its writing began at `birth + otime + qtime + wtime`.
//!  `C` holds the completed group's `stime`.
//!  The pool always keeps one group in `O`,
//!  healthy for its five-second timeout,
//!  so the open state says nothing;
//!  only `S` and the newest `C` say how long writing took.
//!  Reading both needs no privilege.
//!  Either one being alive only decides whether the wait goes on;
//!  it never authorizes an action,
//!  and an unreadable pool file is reported rather than read as a quiet pool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const read = readTheRequestsLiveness({ kstatRoot, procRoot, rootHalfProgram, pool, ceiling });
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
///  How long a write group runs before the wait reads the pool as still writing.
/// Why:
///  The owner's measurement of the real pool on 2026-12-26 found committed groups writing
///  in under 0.1 s on a healthy pool,
///  and the three rounds of 18.7,
///  30.2 and 15.0 s that held a removal are sync times of `txgs`'s last column.
///  The owner's watch of 98 kept rounds found 69 open groups of 0.5 s or longer
///  and exactly one group syncing for that long,
///  so the open state is never this bound's signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_ROUND_IS_LONG = 500n;
/// ```
pub(crate) const A_ROUND_IS_LONG: Duration = Duration::from_millis(500);

/// What:
///  The longest any wait goes on,
///  even while its request stays alive.
/// Why:
///  The owner requires that nothing waits for ever or indefinitely.
///  The longest write round measured on this computer took 323.8 s on 2026-12-25,
///  holding four commits (`checking_the_source_tree_against_the_rules/no_file_copy_through_the_kernels_block_clone_tests.rs`
///  records that round,
///  and `doc/handover/cli-git-rust-implementation.md` points to the pool's write cycles).
///  Ten minutes is about twice that longest round,
///  so a pool that hangs or a root pass that never ends stops at this ceiling
///  with the request still filed and the reports naming what stood and what to type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WAIT_CEILING = 600_000n;
/// ```
pub(crate) const THE_WAIT_CEILING: Duration = Duration::from_secs(600);

/// What:
///  How long a wait runs before it tells the person once why it is still waiting.
/// Why:
///  The owner asked that while waiting longer than a few seconds the person read once why,
///  with the seconds of the slow write group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FEW_SECONDS = 5000n;
/// ```
pub(crate) const A_FEW_SECONDS: Duration = Duration::from_secs(5);

/// What:
///  Parse the first whitespace field of `/proc/uptime` as seconds.
/// Why:
///  A field that is no number leaves the pool unread rather than guessing a time.
fn a_seconds_figure(one: &str) -> Option<f64> {
    return one.parse::<f64>().ok();
}

/// What:
///  Parse a transaction group number or a nanosecond count on the boot clock.
/// Why:
///  A line whose number is no number is skipped rather than read as an old group.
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

/// What:
///  Whether one byte separates two folders of a path.
/// Why:
///  A program's file name is what stands after the last one.
fn a_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///  The file name at the end of a program's path,
///  or the whole text where no slash stands.
/// Why:
///  ZED starts a handler under its bare file name,
///  and the boot unit starts the same program under its whole path,
///  so the file name is the one part both command lines share.
fn the_file_name_in(first_word: &[u8]) -> &[u8] {
    return first_word.rsplit(a_slash).next().unwrap_or(first_word);
}

/// What:
///  The pool name at the start of a clone's dataset path.
/// Why:
///  The wait reads only the file of the pool that holds this clone;
///  another pool's slow disk says nothing about this request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = thePoolOfACloneDataset('zpcachyos/nosnap/clones/one'); // 'zpcachyos'
/// ```
pub(crate) fn the_pool_of_a_clone_dataset(clone: &str) -> &str {
    return clone.split('/').next().unwrap_or(clone);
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
///  A control hands in a stand-in `/proc`,
///  kstat folder and ceiling,
///  and the release reads this machine's own with the pool of the clone it waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Liveness = { kstatRoot: string; procRoot: string; rootHalfProgram: string; pool: string; ceiling: bigint };
/// ```
pub(crate) struct TheRequestsLiveness<'a> {
    /// The folder holding each pool's `txgs` file.
    pub(crate) kstat_root: &'a Path,
    /// The process tree and `uptime` file.
    pub(crate) proc_root: &'a Path,
    /// The program root's installed copy runs at.
    pub(crate) root_half_program: &'a str,
    /// The pool whose `txgs` file decides whether the clone is still being written.
    pub(crate) pool: String,
    /// The longest this wait may run while its request stays alive.
    pub(crate) ceiling: Duration,
}

impl TheRequestsLiveness<'static> {
    /// What:
    ///  The release's own reads:
    ///  this machine's `/proc`,
    ///  kstat folder and ceiling for `pool`.
    /// Why:
    ///  Reading the pool's write groups needs no privilege,
    ///  and the wait reads only the pool that holds this clone.
    pub(crate) fn live(pool: &str) -> TheRequestsLiveness<'static> {
        return TheRequestsLiveness {
            kstat_root: Path::new(POOL_KSTAT_ROOT),
            proc_root: Path::new(PROC_ROOT),
            root_half_program: ROOT_HALF_PROGRAM,
            pool: String::from(pool),
            ceiling: THE_WAIT_CEILING,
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
            pool: String::from("nonexistent-pool"),
            ceiling: THE_WAIT_CEILING,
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
    /// The pool's write group draws on or root's pass still runs.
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
///  What one read of the clone's pool `txgs` file came to.
/// Why:
///  An unreadable file is its own answer,
///  so a report says it was not read rather than that the pool is quiet.
enum RoundRead {
    /// The group syncing now has written for at least `A_ROUND_IS_LONG`.
    WritingFor(Duration),
    /// The newest completed group took at least `A_ROUND_IS_LONG` and no quick one followed.
    LastTook(Duration),
    /// No slow write group.
    Quiet,
    /// The pool's write groups could not be read.
    Unread(String),
}

/// What:
///  Read the clone's pool write groups from that pool's own kstat file.
/// Why:
///  `/proc/spl/kstat/zfs/<pool>/txgs` lists each group's state and timings:
///  `S` is syncing now from `birth + otime + qtime + wtime`,
///  `C` is committed with its `stime`,
///  and `Q` and `W` wait for the group that is writing.
///  A slow completed `C` keeps the wait going through the gap until a quick `C` follows it,
///  so three slow rounds in a row keep the wait going and the first quick round ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const round = readThePoolRound('/proc/spl/kstat/zfs', '/proc', 'zpcachyos');
/// ```
fn read_the_pool_round(
    kstat_root: &Path,
    proc_root: &Path,
    pool: &str,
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
    let txgs_path: PathBuf = kstat_root.join(pool).join("txgs");
    let text: String = match read_plain_text_at(txgs_path.as_path(), SMALL_FILE_LIMIT) {
        Ok(text) => text,
        Err(error) => {
            return RoundRead::Unread(format!(
                "{} could not be read ({error})",
                txgs_path.display()
            ));
        }
    };
    let long_nanos: i128 = i128::try_from(A_ROUND_IS_LONG.as_nanos()).unwrap_or(i128::MAX);
    let mut syncing: Option<Duration> = None;
    let mut newest_commit: Option<(i128, i128)> = None;
    for line in text.lines().skip(1) {
        let mut fields = line.split_whitespace();
        let Some(txg) = fields.next().and_then(a_nanosecond_count) else {
            continue;
        };
        let Some(birth) = fields.next().and_then(a_nanosecond_count) else {
            continue;
        };
        let Some(state) = fields.next() else {
            continue;
        };
        let Some(_writes) = fields.nth(4) else {
            continue;
        };
        let Some(otime) = fields.next().and_then(a_nanosecond_count) else {
            continue;
        };
        let Some(qtime) = fields.next().and_then(a_nanosecond_count) else {
            continue;
        };
        let Some(wtime) = fields.next().and_then(a_nanosecond_count) else {
            continue;
        };
        let Some(stime) = fields.next().and_then(a_nanosecond_count) else {
            continue;
        };
        match state {
            "S" => {
                let writing_started: i128 = birth
                    .saturating_add(otime)
                    .saturating_add(qtime)
                    .saturating_add(wtime);
                let wrote_nanos: i128 = uptime_nanos.saturating_sub(writing_started).max(0);
                let wrote: Duration =
                    Duration::from_nanos(u64::try_from(wrote_nanos).unwrap_or(u64::MAX));
                let longer: bool = match syncing {
                    Some(held) => wrote > held,
                    None => true,
                };
                if wrote >= A_ROUND_IS_LONG && longer {
                    syncing = Some(wrote);
                }
            }
            "C" => {
                let newer: bool = match newest_commit {
                    Some((held, _)) => txg > held,
                    None => true,
                };
                if newer {
                    newest_commit = Some((txg, stime));
                }
            }
            _ => {}
        }
    }
    if let Some(wrote) = syncing {
        return RoundRead::WritingFor(wrote);
    }
    if let Some((_, stime)) = newest_commit
        && stime >= long_nanos
    {
        return RoundRead::LastTook(Duration::from_nanos(
            u64::try_from(stime).unwrap_or(u64::MAX),
        ));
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
    let wanted: &[u8] = the_file_name_in(program.as_bytes());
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
        if the_file_name_in(first) == wanted {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
///  Whether the request this wait answers is still alive,
///  and the words that say so.
/// Why:
///  The wait goes on while the clone's pool writes slowly or root's pass runs,
///  and a dead root half with a quiet pool ends it as before.
///  Where the pool's groups cannot be read the report says so,
///  and the root half alone decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = readTheRequestsLiveness(liveness);
/// ```
pub(crate) fn read_the_requests_liveness(liveness: &TheRequestsLiveness<'_>) -> LivenessRead {
    let round: RoundRead = read_the_pool_round(
        liveness.kstat_root,
        liveness.proc_root,
        liveness.pool.as_str(),
    );
    let root_half = the_root_half_runs(liveness.proc_root, liveness.root_half_program);
    let pool_writing: Option<String> = match &round {
        RoundRead::WritingFor(age) => Some(format!(
            "the pool is still writing (its current write group has been writing for {} s)",
            age.as_secs()
        )),
        RoundRead::LastTook(took) => Some(format!(
            "the pool is still writing (its last completed write group took {} s and no quick one followed it)",
            took.as_secs()
        )),
        RoundRead::Quiet | RoundRead::Unread(_) => None,
    };
    let root_running: bool = matches!(root_half, Ok(true));
    if pool_writing.is_some() || root_running {
        let mut parts: Vec<String> = Vec::new();
        if let Some(why) = pool_writing {
            parts.push(why);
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
            "The pool's write groups could not be read ({said}), so they did not keep the wait going"
        ),
        RoundRead::Quiet | RoundRead::WritingFor(_) | RoundRead::LastTook(_) => String::from(
            "The pool is not writing slowly (no write group has written for 0.5 s or longer)",
        ),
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

/// What:
///  The words a wait carries when it stops at its ceiling,
///  naming what it saw.
/// Why:
///  A pool that hangs or a root pass that never ends ends the wait at `ceiling`,
///  and the report says whether the request looked alive when it stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = the_ceiling_words(liveness);
/// ```
pub(crate) fn the_ceiling_words(liveness: &TheRequestsLiveness<'_>) -> String {
    let ceiling_millis: u128 = liveness.ceiling.as_millis();
    return match read_the_requests_liveness(liveness) {
        LivenessRead::Alive {
            why,
        } => format!("the wait stopped at its {ceiling_millis} millisecond ceiling while {why}"),
        LivenessRead::NotAlive {
            why,
        } => format!("the wait stopped at its {ceiling_millis} millisecond ceiling ({why})"),
    };
}
