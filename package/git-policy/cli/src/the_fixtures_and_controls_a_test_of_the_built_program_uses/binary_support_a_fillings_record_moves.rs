//! What:
//!  The moves a filling's record makes between the states of one work directory,
//!  the order a look at that queue reads the states in,
//!  and the watch that tells a look whether the queue moved while it read.
//! Why:
//!   A record stands in exactly one state at every moment,
//! and it moves between two of them by a rename,
//! which is atomic:
//! a look that reads the state a record stands in cannot see a half-moved record,
//! so a look that finds the record in no state at all saw the record move between two of its own reads.
//!  The order below closes every move that goes forward through the queue,
//! and a move that goes backward can land in a state the look has already passed.
//! No order closes that one,
//! and no number of looks closes a look whose thread was stalled across a whole move,
//! so the reader keeps a watch on the queue and asks it whether anything moved while the look read:
//! a watch is armed before the look's first read,
//! so a move the look could have missed is one the watch has already told it about.
//!  The reader is test support and the ring of a kernel watch costs a handful of descriptors,
//! so the watch lives here rather than in the product's queue,
//! which a person's command reads without one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const moves = theRecordsMoves(workDirectory); const standing = moves.aLook(worktree); if (moves.nothingMoved()) return standing;
//! ```

/// What:
///  The state names a look reads,
///  which are the queue's own words for them.
/// Why:
///  A look that spelled a state itself could read a folder the queue never writes.
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    HELD,
    PENDING,
    RECOVERING,
};
/// What:
///  The place names a look and a watch are given.
/// Why:
///  A look reads every state folder of one work directory and the work directory itself.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  How long a wait for a move lasts and when it began,
///  as a `Duration` and an `Instant`.
/// Why:
///  A wait that answers whether a move came within a bound needs both the bound and the moment it started.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The states of the work directory one look reads,
///  in the order a record moves through them:
///  `held`,
///  `pending`,
///  `recovering`,
///  `claimed`,
///  `done`,
///  `failed`.
/// Why:
///   A look that reads the folders in the order a record moves through them cannot miss a move forward:
/// the record lands in a folder the look has not read yet,
/// and a record that settles in `done` during such a look is seen settled by that same look.
///  `held` comes first because a producer promotes a held record into `pending` and settles one in `done`
/// (`promote`,
/// `settle_held`),
/// and `failed` comes last because a claim settles in it and a producer may queue a given-up record again in `pending`
/// (`requeue_after_giving_up`).
///  The three folders a claim moves through keep the order the wait for the after-commit work reads them in
/// (`A_RECORD_IN_FLIGHT_FOLDERS`),
/// so the two waits of this queue miss the same moves of a claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statesInTheOrderARecordMoves = ['held', 'pending', 'recovering', 'claimed', 'done', 'failed'] as const;
/// ```
pub const STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH: &[&str] =
    &[HELD, PENDING, RECOVERING, CLAIMED, DONE, FAILED];

/// What:
///  A step a control runs before one state is read,
///  and no ordinary run installs one.
/// Why:
///  The window this wait closes is one record moving between two states while a look reads them,
/// and only a step between two reads moves the record there without waiting on a clock,
/// so the controls of the wait install one (`binary_support_package_filling_tests.rs`).
///  The wait a commit control uses keeps a seam of its own for its own reads (`run_before_each_folder_read`),
/// so a step a control installs here counts only this reader's reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeAStateRead = (state: string) => void;
/// ```
type BeforeAStateRead = fn(state: &str);

thread_local! {
    /// The step the running control installed,
    /// and nothing in an ordinary run.
    static BEFORE_A_STATE_READ: std::cell::Cell<Option<BeforeAStateRead>> = const { std::cell::Cell::new(None) };
}

/// What:
///  Install the step a look runs before it reads each state,
///  or take the step away with `None`.
/// Why:
///  A control that means to move a record between two states of one look has to move it between two reads,
/// and this is the only point between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beforeEachStateRead(step);
/// ```
pub fn run_before_each_state_read(step: Option<BeforeAStateRead>) {
    BEFORE_A_STATE_READ.with(|installed| {
        installed.set(step);
    });
}

/// What:
///  Run the installed step before the read of `state`,
///  or do nothing where no control installed one.
/// Why:
///  The look calls this before each of its reads and keeps no reference to the seam itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beforeAStateRead(state);
/// ```
pub fn before_a_state_read(state: &str) {
    let installed: Option<BeforeAStateRead> = BEFORE_A_STATE_READ.with(std::cell::Cell::get);
    if let Some(step) = installed {
        step(state);
    }
}

/// What:
///  What one read of the kernel's queue of events found:
///  whether anything moved,
///  and whether the watch itself ended.
/// Why:
///  A move is a reason to read the states again,
///  and the end of a watch is a reason to arm a new one before it waits again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reads = { moved: boolean, ended: boolean };
/// ```
struct Reads {
    /// Whether the queue held an event at all.
    moved: bool,
    /// Whether the watch on a folder ended,
    /// by an unmount or the folder's own removal or rename.
    ended: bool,
}

/// How many buffers one drain reads before it leaves the rest of the queue to the next look.
/// Why:
///  A queue that never empties would hold the look for ever,
///  and the look is safe without a complete drain:
///  an event left in the queue makes the look's own quiet answer say a move came,
///  so the states are read again rather than answered.
const BUFFERS_ONE_DRAIN_READS: usize = 32;

/// The bytes one read takes out of the queue.
/// Why:
///  One event is 16 bytes plus the name it carries,
///  so a buffer holds far more than a rename's two events,
///  and a bigger one costs the look nothing it needs.
const BYTES_ONE_READ_TAKES: usize = 4096;

/// What:
///  A native-endian 32-bit field of an inotify event,
///  `offset` bytes into the event.
/// Why:
///  An event's mask and the length of its name are read as fields,
///  never by casting a buffer to a struct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fieldAt = (buffer: Buffer, at: number, offset: number) => buffer.readUInt32NE(at + offset);
/// ```
#[cfg(target_os = "linux")]
fn field_at(
    buffer: &[u8],
    at: usize,
    offset: usize,
) -> u32 {
    let mut bytes: [u8; 4] = [0; 4];
    bytes.copy_from_slice(&buffer[at + offset..at + offset + 4]);
    return u32::from_ne_bytes(bytes);
}

/// What:
///  Whether a buffer of events holds one that ends the watch:
/// the file system was unmounted,
/// the kernel dropped the watch,
/// or the watched folder itself was moved or removed.
/// Why:
///  A watch that ended reports nothing more,
/// so a look that kept it would answer that nothing moved when it cannot know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endsTheWatch = (mask) => (mask & (IN_UNMOUNT | IN_IGNORED | IN_MOVE_SELF)) !== 0;
/// ```
#[cfg(target_os = "linux")]
fn ends_the_watch(buffer: &[u8]) -> bool {
    const ENDINGS: u32 = libc::IN_UNMOUNT | libc::IN_IGNORED | libc::IN_MOVE_SELF;
    let header: usize = std::mem::size_of::<libc::inotify_event>();
    let mut at: usize = 0;
    while at + header <= buffer.len() {
        if field_at(buffer, at, 4) & ENDINGS != 0 {
            return true;
        }
        // The next event starts after this one's header and the name it carries, which is padded to four bytes.
        let length: usize = usize::try_from(field_at(buffer, at, 12)).unwrap_or(usize::MAX);
        at = at.saturating_add(header).saturating_add(length);
    }
    return false;
}

/// What:
///  The kernel's queue of what changed in the work directory and in its states,
///  or nothing where this machine has no such watch.
/// Why:
///  A record cannot pass from one state to another without a rename in one of these folders,
///  and a rename puts an event in this queue,
/// so a look that armed this watch before its first read and found no event afterwards cannot have missed a move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watch = inotifyWatch(workDirectory, IN_MOVED_FROM | IN_MOVED_TO | IN_CREATE | IN_DELETE);
/// ```
struct Watch {
    /// The descriptor of the kernel's event queue.
    #[cfg(target_os = "linux")]
    descriptor: i32,
}

/// What:
///  The changes this watch reports in a folder it holds:
/// a name moved out of it,
/// a name moved into it,
/// a name created,
/// a name removed,
/// and the folder's own removal,
/// rename or unmount.
/// Why:
///  A record arrives and leaves only by a rename,
/// and the folders themselves are made by the queue's own writers and by fixtures,
/// so both are reported and a look treats each as a reason to read again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOVES = IN_MOVED_FROM | IN_MOVED_TO | IN_CREATE | IN_DELETE | IN_MOVE_SELF | IN_DELETE_SELF | IN_ONLYDIR;
/// ```
#[cfg(target_os = "linux")]
const MOVES_THIS_WATCH_REPORTS: u32 = libc::IN_MOVED_FROM
    | libc::IN_MOVED_TO
    | libc::IN_CREATE
    | libc::IN_DELETE
    | libc::IN_MOVE_SELF
    | libc::IN_DELETE_SELF
    | libc::IN_ONLYDIR;

#[cfg(target_os = "linux")]
impl Watch {
    /// What:
    ///  A watch whose queue is empty,
    ///  or nothing where this machine refuses one.
    /// Why:
    ///  The queue is watched before anything is armed on it,
    /// so no event of an armed folder is lost between its arming and the first look.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const watch = new Watch(); // undefined where inotify is refused
    /// ```
    fn opened() -> Option<Watch> {
        // SAFETY: the call opens one descriptor of this process and reads nothing else; the descriptor is closed in `Drop`.
        let descriptor: i32 = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
        if descriptor < 0 {
            return None;
        }
        // What: the watch this descriptor is of, which owns the descriptor from here on.
        // Why:  a descriptor nobody closes is a descriptor the process keeps for its whole life.
        return Some(Watch {
            descriptor,
        });
    }

    /// What:
    ///  Report every change in the folder at `path` from now on,
    ///  and answer whether the folder is watched.
    /// Why:
    ///  A folder that cannot be watched is a folder whose moves this watch cannot prove,
    /// so the caller stops trusting it rather than answer from a watch that covers less than the queue.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const added = inotifyAddWatch(fd, path, MOVES);
    /// ```
    fn on(
        &self,
        path: &Path,
    ) -> bool {
        use std::os::unix::ffi::OsStrExt as _;
        let Ok(named) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
            return false;
        };
        // SAFETY: `named` is a NUL-terminated string that outlives the call, and the descriptor is this watch's own.
        let added: i32 = unsafe {
            libc::inotify_add_watch(self.descriptor, named.as_ptr(), MOVES_THIS_WATCH_REPORTS)
        };
        return added >= 0;
    }

    /// What:
    ///  One read of the queue of events,
    ///  and what it found.
    /// Why:
    ///  The queue is read in one pass because every event says the same thing to the look:
    /// something in a watched folder changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const reads = watch.read(); // { moved: bytes > 0, ended: parsed }
    /// ```
    fn read(&self) -> Reads {
        let mut buffer: [u8; BYTES_ONE_READ_TAKES] = [0; BYTES_ONE_READ_TAKES];
        // SAFETY: the buffer is valid for its length and the descriptor is this watch's own.
        let read: isize = unsafe {
            libc::read(
                self.descriptor,
                buffer.as_mut_ptr().cast(),
                BYTES_ONE_READ_TAKES,
            )
        };
        let Ok(count) = usize::try_from(read) else {
            // What: the queue answered no event at once, which a queue that is empty does.
            // Why:  the drain reads a queue that is usually empty, so an empty answer must not be read as a queue that
            //       ended.
            let error: std::io::Error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::WouldBlock {
                return Reads {
                    moved: false,
                    ended: false,
                };
            }
            // A queue that answers any other error is read as one that ended: nothing of it can be trusted.
            return Reads {
                moved: true,
                ended: true,
            };
        };
        if count == 0 {
            return Reads {
                moved: false,
                ended: true,
            };
        }
        return Reads {
            moved: true,
            ended: ends_the_watch(&buffer[..count]),
        };
    }

    /// What:
    ///  Wait until the queue holds an event or `timeout` passes,
    ///  and answer whether an event came.
    /// Why:
    ///  A record the queue still holds moves when the service moves it,
    /// so the wait ends when that move reaches this queue rather than when a pause runs out.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ready = poll(fd, timeoutMs) > 0;
    /// ```
    fn wait_for_an_event(
        &self,
        timeout: Duration,
    ) -> bool {
        let milliseconds: i32 = i32::try_from(timeout.as_millis())
            .unwrap_or(i32::MAX)
            .max(1);
        let mut entry: libc::pollfd = libc::pollfd {
            fd: self.descriptor,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: `entry` is one descriptor of this process, valid for the one element the count names.
        let ready: i32 = unsafe { libc::poll(&raw mut entry, 1, milliseconds) };
        return ready > 0;
    }
}

#[cfg(target_os = "linux")]
impl Drop for Watch {
    fn drop(&mut self) {
        // SAFETY: the descriptor belongs to this watch and is closed exactly once.
        unsafe { libc::close(self.descriptor) };
    }
}

#[cfg(not(target_os = "linux"))]
impl Watch {
    fn opened() -> Option<Watch> {
        return None;
    }

    fn on(
        &self,
        _path: &Path,
    ) -> bool {
        return false;
    }

    fn read(&self) -> Reads {
        return Reads {
            moved: false,
            ended: true,
        };
    }

    fn wait_for_an_event(
        &self,
        _timeout: Duration,
    ) -> bool {
        return false;
    }
}

/// What:
///  One work directory,
///  the watch a look keeps on it,
///  and the folders that watch is armed on.
/// Why:
///  A look says where the record stands,
/// and its quiet answer says whether the record could have moved while it read,
/// so the watch,
/// the arming and the reading of the queue are one thing the wait owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moves = theRecordsMoves(workDirectory);
/// ```
pub struct TheRecordsMoves {
    /// The work directory whose states a look reads.
    work: PathBuf,
    /// The kernel's queue of what changed there,
    /// or nothing where no watch can be made.
    watch: Option<Watch>,
    /// The folders a watch is armed on now.
    armed: Vec<PathBuf>,
    /// The folders that did not exist when this look armed.
    absent: Vec<PathBuf>,
    /// How many looks have found no state holding the record while no watch could be made.
    looks_without_a_watch: usize,
}

impl TheRecordsMoves {
    /// What:
    ///  The moves of the queue in `work`,
    ///  watched where this machine offers a watch.
    /// Why:
    ///  The watch is made before the first look,
    /// so a move that happens while the caller works before that look is one the queue reports and not one that is lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const moves = new TheRecordsMoves(workDirectory);
    /// ```
    pub fn watching(work: &Path) -> TheRecordsMoves {
        return TheRecordsMoves {
            work: work.to_path_buf(),
            watch: Watch::opened(),
            armed: Vec::new(),
            absent: Vec::new(),
            looks_without_a_watch: 0,
        };
    }

    /// What:
    ///  Arm the watch on the work directory and on every state folder that exists,
    ///  then empty the queue of everything that moved before this look.
    /// Why:
    ///  An armed watch reports every move from now on,
    /// and what moved before the look is read by the look itself,
    /// so the queue must start this look empty for its answer to be about this look's own reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// armAndDrain();
    /// ```
    pub fn arm_and_drain(&mut self) {
        self.absent.clear();
        // What: the folders a look reads, the work directory first because a state folder is one of its children.
        // Why:  a state folder that appears during a look is a folder this arm did not watch, and the look's quiet answer
        //       cannot be had from a watch that did not cover it.
        let mut folders: Vec<PathBuf> =
            Vec::with_capacity(STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH.len() + 1);
        folders.push(self.work.clone());
        for &state in STATES_A_LOOK_READS_IN_THE_ORDER_A_RECORD_MOVES_THROUGH {
            folders.push(self.work.join(state));
        }
        for folder in folders {
            if self.armed.contains(&folder) {
                continue;
            }
            if !folder.is_dir() {
                self.absent.push(folder);
                continue;
            }
            let Some(watch) = self.watch.as_ref() else {
                continue;
            };
            if !watch.on(folder.as_path()) {
                // A folder this machine will not report is a move nothing here can prove, so the watch is dropped
                // rather than trusted for less than the queue.
                self.watch = None;
                self.armed.clear();
                return;
            }
            self.armed.push(folder);
        }
        self.drain();
    }

    /// What:
    ///  Read away every event that is in the queue now,
    ///  and forget the arming of a watch that ended.
    /// Why:
    ///  The look's quiet answer is about the events that arrive after this point,
    /// so the ones that stand for moves before it must be out of the way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drain();
    /// ```
    pub fn drain(&mut self) {
        for _ in 0..BUFFERS_ONE_DRAIN_READS {
            let Some(watch) = self.watch.as_ref() else {
                return;
            };
            let reads: Reads = watch.read();
            if !reads.moved || reads.ended {
                if reads.ended {
                    self.armed.clear();
                }
                return;
            }
        }
    }

    /// What:
    ///  Whether the queue stood as this look read it:
    ///  nothing moved in a watched folder since the look drained the queue and began its reads,
    ///  and every folder that did not exist then still does not.
    /// Why:
    ///   This is the answer the whole wait rests on.
    /// A record stands in one state at every moment,
    /// so a look that read every state and found the record in none saw it move rather than saw a queue without it,
    /// unless nothing moved while the look read:
    /// then the record stood in one state the whole time,
    /// and the read of that state would have found it.
    ///  A folder that did not exist at the arm and does now is a folder that appeared during the look,
    /// and a record could have moved into a folder no watch covered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const quiet = moves.nothingMovedSinceTheLook();
    /// ```
    pub fn nothing_moved_since_the_look(&mut self) -> bool {
        let appeared: bool = self.absent.iter().any(|folder| {
            return folder.is_dir();
        });
        if appeared {
            return false;
        }
        let Some(watch) = self.watch.as_ref() else {
            // Without a watch the absence is sampled rather than proved: two looks that found no state holding the record
            // and no folder appearing under them are the answer, as they were before the watch existed.
            self.looks_without_a_watch += 1;
            return self.looks_without_a_watch > 1;
        };
        let reads: Reads = watch.read();
        if reads.ended {
            self.armed.clear();
        }
        return !reads.moved;
    }

    /// What:
    ///  Wait until something in the queue moves or `timeout` passes,
    ///  and answer whether a move came.
    /// Why:
    ///  A record the queue still holds is waited for,
    /// and its move is what ends the wait,
    /// so the wait ends on the queue's own event rather than on a pause that would have to guess how long the filling takes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const moved = moves.aMoveWithin(patienceLeft);
    /// ```
    pub fn a_move_within(
        &mut self,
        timeout: Duration,
    ) -> bool {
        let began: Instant = Instant::now();
        // What: a look that has just found a state holding the record, which begins a new count of looks that found none.
        // Why:  that count is only an answer where no watch could be made, and "two looks that found no state" means two in
        //       a row.
        self.looks_without_a_watch = 0;
        let Some(watch) = self.watch.as_ref() else {
            // Without a watch there is no event to wait for, so the wait is the pause between two looks.
            std::thread::sleep(timeout.min(Duration::from_millis(20)));
            return began.elapsed() < timeout;
        };
        // What: `wait_for_an_event` polls the queue with the caller's `timeout` as its bound.
        // Why:  the name says this is no child wait, and the wait is already bounded by the `timeout` the caller passes.
        if watch.wait_for_an_event(timeout) {
            return true;
        }
        // The queue answered no event within the bound, which is the bound itself and not a move.
        return false;
    }
}

/// The controls of the watch:
/// the move it reports while a wait is asleep,
/// the folder that appears under a look,
/// and the watch that ended.
#[cfg(test)]
#[path = "binary_support_a_fillings_record_moves_tests.rs"]
mod tests;
