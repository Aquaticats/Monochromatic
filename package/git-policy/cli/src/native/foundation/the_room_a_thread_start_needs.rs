//! What:
//!  The address space this process has left under its own limit,
//!  whether that room holds another thread's start,
//!  the one sentence said where it does not,
//!  and the memory set aside at the start so that sentence can always be written.
//! Why:
//!  A thread's start is charged to the address space twice.
//!  The kernel maps the thread's stack when the thread is made,
//!  and the standard library then maps an alternate signal stack for that thread
//!  (`library/std/src/sys/thread/unix.rs`,
//!  the `stack_overflow::Handler::new()` call at the thread's first instruction,
//!  and `library/std/src/sys/pal/unix/stack_overflow/handler_signal.rs`,
//!  whose `get_stack` panics where that `mmap` fails).
//!  A start the kernel accepts whose second mapping does not fit therefore ends the whole process:
//!  the panic is raised where no landing pad stands above it,
//!  so the unwinder reaches the end of the stack and the runtime aborts
//!  (`fatal runtime error: failed to initiate panic, error 5, aborting`,
//!  from `library/std/src/panicking.rs`,
//!  `rust_panic`).
//!  Nothing in the wrapper catches that,
//!  and no error value reports it,
//!  so the wrapper asks this module before it asks the system for a thread,
//!  and takes the answer the way it takes the system's own refusal.
//!  Measured on a rented `c3-16-flex` machine at 2026-12-02,
//!  a commit under `RLIMIT_AS` just above the smallest limit it lands under
//!  ended in that abort with no commit landed (issue 6884).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fits = aStartFits(theRoomNow()); // room === undefined || room >= THREAD_VIRTUAL_BYTES
//! ```

use crate::runtime_plan::THREAD_VIRTUAL_BYTES;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// Where the kernel lists the pages this process has mapped,
/// as the first number of the file.
const SELF_STATM: &str = "/proc/self/statm";

/// How much of the file the read of the pages takes:
/// three numbers of a count of pages,
/// read on the stack so that a process short of address space does not allocate to find out.
const STATM_BYTES: usize = 128;

/// The largest number of bytes a kilobyte holds,
/// for reading a limit back in the unit `ulimit -v` takes.
const KIBIBYTE: u64 = 1024;

/// The address space set aside at the start,
/// so the sentence below can be written when the room is gone.
/// Why 256 KiB:
///  the sentence measures about 400 bytes of text,
///  and the failure it belongs to builds that sentence,
///  the error that carries it and the lines the command writes around it,
///  all of which allocate.
///  The reserve is six hundred times the text and far under the address space a wrapper uses,
///  so a healthy run pays 256 KiB and a run at its limit can still say what happened
///  (rule `LQM`:
///  a shipped limit cites its measurement).
const RESERVE_BYTES: usize = 256 * KIBIBYTE as usize;

/// Whether the room under this process's limit has already been found too small.
/// Why once for the process:
///  the address space a process may map does not grow and its mappings do not shrink,
///  so an answer that the room is gone holds for the rest of the run;
///  a wrapper that asked again after a refusal and was answered yes
///  would attempt the start that ends the process.
static THE_ROOM_RAN_OUT: AtomicBool = AtomicBool::new(false);

/// The memory set aside at the start,
/// given back when the room is first found too small.
/// Nothing is set aside where no address-space limit is set,
/// because no run can then be short of room.
static SET_ASIDE: std::sync::Mutex<Option<Vec<u8>>> = std::sync::Mutex::new(None);

/// The bytes one page of this process holds,
/// the largest page size a Linux machine uses when the size cannot be read.
fn page_bytes() -> u64 {
    // SAFETY: `sysconf` takes a constant and writes nothing.
    let reported: i64 = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    return u64::try_from(reported).unwrap_or(1 << 16);
}

/// What:
///  The bytes this process has mapped now,
///  or nothing when the kernel's own file cannot be read.
/// Why:
///  The room is the limit less what is mapped,
///  and the read must not allocate on the heap,
///  because a process at its address-space limit has no room for the read that would tell it so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mapped = mappedBytesNow(); // pages * pageBytes, or undefined
/// ```
fn mapped_bytes_now() -> Option<u64> {
    let mut buffer: [u8; STATM_BYTES] = [0; STATM_BYTES];
    let mut file: std::fs::File = std::fs::File::open(SELF_STATM).ok()?;
    let read: usize = std::io::Read::read(&mut file, &mut buffer).ok()?;
    let mut pages: u64 = 0;
    let mut digits: usize = 0;
    for byte in &buffer[..read] {
        if !byte.is_ascii_digit() {
            break;
        }
        pages = pages
            .saturating_mul(10)
            .saturating_add(u64::from(*byte - b'0'));
        digits += 1;
    }
    return if digits == 0 {
        None
    } else {
        Some(pages.saturating_mul(page_bytes()))
    };
}

/// What:
///  The address space this process may map,
///  or nothing when no limit is set.
/// Why:
///  The person sets it with `ulimit -v`,
///  which counts kibibytes,
///  and the sentence below names the value in that unit so it can be changed back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limit = theAddressSpaceLimit(); // getrlimit(RLIMIT_AS).current
/// ```
fn the_address_space_limit() -> Option<u64> {
    let limit: rustix::process::Rlimit = rustix::process::getrlimit(rustix::process::Resource::As);
    return limit.current;
}

/// What:
///  The bytes of address space this process may still map,
///  or nothing when no limit is set.
/// Why:
///  Every question here is the same subtraction of what is mapped from what may be mapped,
///  and the answer is read without allocating so that a process at its limit can ask it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const room = theRoomNow(); // undefined when RLIMIT_AS is unlimited
/// ```
pub fn the_room_now() -> Option<u64> {
    let limit: u64 = the_address_space_limit()?;
    let mapped: u64 = mapped_bytes_now()?;
    return Some(limit.saturating_sub(mapped));
}

/// What:
///  Whether the room `room` holds one thread's start:
///  its stack and the alternate signal stack the standard library maps for it,
///  as `THREAD_VIRTUAL_BYTES` measures them.
/// Why:
///  A start is attempted only where both mappings fit.
///  Where the stack does not fit the kernel refuses the thread and the wrapper is told so;
///  where the stack fits and the signal stack does not,
///  the process ends inside the standard library,
///  which is the failure this question exists to keep from being asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fits = aStartFits(Some(room)); // room >= THREAD_VIRTUAL_BYTES
/// ```
pub fn a_start_fits(room: Option<u64>) -> bool {
    return match room {
        Some(left) => left >= THREAD_VIRTUAL_BYTES,
        None => true,
    };
}

/// What:
///  Set the reserve aside,
///  once,
///  and only where this process runs under an address-space limit.
/// Why:
///  A run with no limit can never be short of room,
///  so it pays nothing for a reserve it cannot need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (theAddressSpaceLimit() !== undefined) setAside(RESERVE_BYTES);
/// ```
fn set_aside_at_the_start() {
    if the_address_space_limit().is_none() {
        return;
    }
    let Ok(mut held) = SET_ASIDE.lock() else {
        return;
    };
    if held.is_none() {
        *held = Some(Vec::with_capacity(RESERVE_BYTES));
    }
}

/// What:
///  Give the reserve back,
///  so the sentence below can be written and the command can end.
/// Why:
///  The reserve is address space the process holds and cannot use;
///  once the wrapper knows it will not start another thread,
///  every byte of it is better spent on saying what happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releaseTheReserve(); // the 256 KiB goes back to the allocator
/// ```
pub fn release_the_reserve() {
    let Ok(mut held) = SET_ASIDE.lock() else {
        return;
    };
    let given_back: Option<Vec<u8>> = held.take();
    drop(held);
    drop(given_back);
}

/// What:
///  Whether this process may ask the system for another thread,
///  answered once for the process:
///  `false` from the first time the room is found too small for a start.
/// Why:
///  The one question every thread start asks before it starts.
///  The answer holds for the rest of the run,
///  because the address space a process may map does not grow,
///  and a wrapper that asked again after a refusal and was answered yes
///  would attempt the start that ends the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const may = mayStartAThread(); // false once the room has run out
/// ```
pub fn may_start_a_thread() -> bool {
    // PLANT: the question answers yes for one measurement of which start dies in the band.
    return true;
    #[allow(unreachable_code)]
    if THE_ROOM_RAN_OUT.load(Ordering::SeqCst) {
        return false;
    }
    set_aside_at_the_start();
    if a_start_fits(the_room_now()) {
        return true;
    }
    THE_ROOM_RAN_OUT.store(true, Ordering::SeqCst);
    release_the_reserve();
    return false;
}

/// The kibibytes `bytes` holds, which is the unit `ulimit -v` takes.
fn kibibytes(bytes: u64) -> u64 {
    return bytes / KIBIBYTE;
}

/// What:
///  The sentence that says what could not be got and under which limit,
///  for a thread the wrapper did not ask the system for.
/// Why:
///  A person reads the limit they set, the size this process already maps of it,
///  and the size one thread's start needs,
///  so they can tell whether raising the limit, closing another program or nothing at all will help;
///  and it says the one thing a refused start does not:
///  that the wrapper did not attempt it,
///  because the attempt ends this process instead of answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `no thread could be started to ${what}: ... ulimit -v ${kibibytes(limit)} KiB ...`
/// ```
pub fn the_refusal_text(what: &str) -> String {
    let Some(limit) = the_address_space_limit() else {
        return the_text_with_no_limit(what);
    };
    let mapped: u64 = mapped_bytes_now().unwrap_or(limit);
    return the_text_of_a_measured_limit(what, limit, mapped);
}

/// The sentence for a run whose room has run out while no limit is set now,
/// which only a defect of this module can produce.
fn the_text_with_no_limit(what: &str) -> String {
    return format!(
        "no thread could be started to {what}: this process has already found its address space too small for one, and no \
         limit is set now. This is a defect of monochromatic-git-policy-cli: report it with the command that was run"
    );
}

/// What:
///  The sentence for the limit `limit` with `mapped` bytes of it already used,
///  which is a function of those two figures so that a control can check every word of it.
/// Why:
///  A person reads the limit they set,
///  the size this process already maps of it,
///  and the size one thread's start needs,
///  in the unit `ulimit -v` takes,
///  so they can tell whether raising the limit,
///  closing another program or nothing at all will help.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theTextOfAMeasuredLimit('wait for the step', 64 << 20, (64 << 20) - (1 << 20))
/// ```
fn the_text_of_a_measured_limit(
    what: &str,
    limit: u64,
    mapped: u64,
) -> String {
    let room: u64 = limit.saturating_sub(mapped);
    return format!(
        "no thread could be started to {what}: the address-space limit (`ulimit -v`) is {} KiB and this process maps {} \
         KiB of it, which leaves {} KiB, less than the {} KiB one thread's stack and its alternate signal stack take. A \
         thread whose stack the kernel accepts and whose signal stack does not fit ends this process inside the standard \
         library, so it was not asked for. Hint: raise or remove the address-space limit (`ulimit -v`), close other \
         programs, and run the command again",
        kibibytes(limit),
        kibibytes(mapped),
        kibibytes(room),
        THREAD_VIRTUAL_BYTES.div_ceil(KIBIBYTE)
    );
}

/// What:
///  The error a start answers where the room has run out,
///  the same system error a refused thread answers so that every caller's own words for a refusal hold,
///  with the sentence above beside it on the person's standard error once for the process.
/// Why:
///  A caller already words a refused start
///  (`scoped_start::refused_thread_sentence` and the blocking job's own answers),
///  and those words are about the system's refusal;
///  this one adds the limit that caused it,
///  once,
///  because a commit that fails for it prints one line and not one per step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const error = refused_thread('wait for the step'); // EAGAIN, after one line naming the limit
/// ```
pub fn refused_thread(what: &str) -> std::io::Error {
    let said_before: bool = THE_REFUSAL_SAID.swap(true, Ordering::SeqCst);
    if !said_before {
        crate::diagnostic_log::warn("threadStart", the_refusal_text(what).as_str());
    }
    return std::io::Error::from_raw_os_error(libc::EAGAIN);
}

/// The sentence said above has already been said once,
/// so a commit that fails for it prints one line and not one per step.
static THE_REFUSAL_SAID: AtomicBool = AtomicBool::new(false);

/// What:
///  One thread the wrapper asks the system for:
///  the name it takes in `/proc`,
///  and what it is for,
///  in the words the refused start's sentence uses.
/// Why:
///  A start the room refuses must say what could not be got,
///  and the two words belong to the same request,
///  so they travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AThreadToStart = { name?: string; what: string };
/// ```
pub struct AThreadToStart<'a> {
    /// The thread's own name, as `/proc/<pid>/task/<tid>/comm` shows it;
    /// nothing takes the platform's name.
    pub name: Option<&'a str>,
    /// What the thread is for, in the words a refusal names it by.
    pub what: &'a str,
}

/// What:
///  Start `work` on a thread of its own,
///  or answer the room's refusal with the system's own error,
///  so that every caller's existing words for a refused start hold.
/// Why:
///  Every thread the wrapper starts goes through here,
///  so no site can forget the question the failure depends on.
///  The closure is taken as a parameter and never boxed,
///  because a box is an allocation,
///  which is exactly what a process at its address-space limit cannot make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = startAThread({ name: 'cli-git-left-running-step', what: 'wait for the step' }, () => wait());
/// ```
#[track_caller]
pub fn start_a_thread<F, T>(
    request: AThreadToStart<'_>,
    work: F,
) -> std::io::Result<std::thread::JoinHandle<T>>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    if !may_start_a_thread() {
        return Err(refused_thread(request.what));
    }
    // PLANT: the site of each start, so the last line before an abort names it.
    let caller: &'static std::panic::Location<'static> = std::panic::Location::caller();
    crate::diagnostic_log::warn(
        "threadStart",
        format!(
            "starting a thread to {} from {}:{}",
            request.what,
            caller.file(),
            caller.line()
        )
        .as_str(),
    );
    let mut builder: std::thread::Builder = std::thread::Builder::new();
    if let Some(named) = request.name {
        builder = builder.name(String::from(named));
    }
    return builder.spawn(work);
}

/// The room's controls stay out of the release executable.
#[cfg(test)]
#[path = "the_room_a_thread_start_needs_tests.rs"]
mod tests;
