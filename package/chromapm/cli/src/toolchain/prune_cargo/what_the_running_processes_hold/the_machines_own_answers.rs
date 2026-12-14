//! What:
//! The facts this machine states about itself that the comparison of two times is made of:
//! the boot moment `/proc/stat` records,
//! the clock ticks one second holds,
//! the user number of this account,
//! and the whole seconds a process's start is counted in.
//! Why:
//! The owner's rule is a comparison of two times the machine records and no figure
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! lines 8219 to 8225),
//! so every number the comparison needs is read from the machine,
//! and a reading that fails answers nothing rather than a typed fallback.
//! A process's start is counted in clock ticks since the boot
//! (`/proc/<pid>/stat`,
//! field 22),
//! a version directory's birth is a time of the wall clock,
//! and `btime` is the one record that places the two on one clock.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-machines-own-answers.ts
//! export function thisAccountsNumber(): number | undefined;
//! export function theBootMoment(): number | undefined;
//! export function ticksInASecond(): number | undefined;
//! export function theSecondsSinceTheBoot(ticks: number, ticksInASecond: number | undefined): number | undefined;
//! ```

/// Imports `fs` from `std`,
/// which reads the three files these facts come from.
use std::fs;
/// Imports the owning user number of a table entry,
/// which no other read of `/proc` gives.
/// Why it is here rather than inside the one function that asks it:
/// the repository's linter wants every import documented,
/// and an import at the top of a file is where a reader looks for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { uidOf } from './unix-metadata.ts'; // no 1:1 equivalent: TS has no file owner
/// ```
use std::os::unix::fs::MetadataExt;

/// What:
/// The entry the kernel keeps for the process that is reading,
/// whose owner is this account's user number.
/// Why:
/// A process of another account is not this pass's to keep,
/// and the account number has to come from somewhere the account itself controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_PROCESS = '/proc/self';
/// ```
const THIS_PROCESS: &str = "/proc/self";

/// What:
/// The table of the machine's own facts,
/// which names the moment this machine booted.
/// Why:
/// A process's start is counted from the boot and a version's birth is a wall-clock time,
/// so one of them has to meet the other at the boot moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MACHINES_TABLE = '/proc/stat';
/// ```
const THE_MACHINES_TABLE: &str = "/proc/stat";

/// What:
/// The word that begins the line of that table which holds the boot moment (`proc(5)`,
/// "`/proc/stat`").
/// Why:
/// The table holds a line per fact and only one of them is the boot moment,
/// so the line is found by this word and not by its position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_BOOT_MOMENT_LINE = 'btime';
/// ```
const THE_BOOT_MOMENT_LINE: &str = "btime";

/// What:
/// The vector the kernel hands this process at its start,
/// which holds the machine's constants as it reports them (`getauxval(3)`).
/// Why:
/// The clock ticks one second holds are one of those constants,
/// and a typed number for it would be a figure this rule must not carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_AUXILIARY_VECTOR = '/proc/self/auxv';
/// ```
const THE_AUXILIARY_VECTOR: &str = "/proc/self/auxv";

/// What:
/// The key of that vector whose value is the clock ticks one second holds,
/// `AT_CLKTCK`,
/// which `getauxval(3)` lists beside `AT_PAGESZ`.
/// Why:
/// It is the kernel's own name for the constant the field 22 of `/proc/<pid>/stat` is counted in,
/// and it is an identifier of the interface rather than a value of this rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AT_CLOCK_TICKS_PER_SECOND = 17; // getauxval(3): AT_CLKTCK
/// ```
const AT_CLOCK_TICKS_PER_SECOND: usize = 17;

/// What:
/// The user number of the account this run works as,
/// read from this process's own entry in the process table.
/// Why:
/// Only this account's processes are this pass's to keep,
/// and the number has to come from the machine rather than from a typed or environment-held value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisAccountsNumber(): number | undefined {
///   return statSync(THIS_PROCESS).uid;
/// }
/// ```
pub(in crate::toolchain) fn this_accounts_number() -> Option<u32> {
    let ours = fs::metadata(THIS_PROCESS).ok()?;
    // What: the owning user number of this process's own table entry, which is this account.
    // Why: every other process's entry carries its own owner, and the two are compared as numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ours.uid;
    // ```
    return Some(ours.uid());
}

/// What:
/// The moment a process's own start was,
/// as whole seconds counted from the boot of this machine.
/// Why:
/// `/proc/<pid>/stat` counts that start in clock ticks since the boot,
/// and the ticks one second holds turn it into the seconds the version's birth is compared in.
/// A machine that does not report the ticks one second holds leaves nothing,
/// which keeps every version the process might hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSecondsSinceTheBoot(ticks: number, ticksInASecond: number | undefined): number | undefined {
///   if (ticksInASecond === undefined) return undefined;
///   return Math.floor(ticks / ticksInASecond);
/// }
/// ```
pub(in crate::toolchain) fn the_seconds_since_the_boot(
    ticks: u64,
    ticks_in_a_second: Option<u64>,
) -> Option<i64> {
    let per_second: u64 = ticks_in_a_second?;
    // What: the whole seconds since the boot, which is the reading the comparison is made in.
    // Why: the birth of a version is a whole second of the wall clock, so the truncation of both is the same kind of
    //  reading, and a truncated start is never later than the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Math.floor(ticks / perSecond);
    // ```
    let seconds: u64 = ticks / per_second;
    // What: those seconds as the signed number the comparison uses.
    // Why: the boot moment of the wall clock and a version's birth are signed values, and one arithmetic of them all
    //  is simpler than two.
    return i64::try_from(seconds).ok();
}

/// What:
/// The moment this machine booted,
/// in whole seconds of the wall clock,
/// as `/proc/stat` reports it (`btime`).
/// Why:
/// It is what turns a process's start,
/// counted from the boot,
/// into a time the wall clock gives,
/// and a machine whose table does not report it keeps every version a hidden process might hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theBootMoment(): number | undefined {
///   const line = readFileSync(THE_MACHINES_TABLE, 'utf8').split('\n').find((one) => one.startsWith('btime '));
///   return line === undefined ? undefined : Number(line.split(' ')[1]);
/// }
/// ```
pub(in crate::toolchain) fn the_boot_moment() -> Option<i64> {
    let text: String = fs::read_to_string(THE_MACHINES_TABLE).ok()?;
    for line in text.lines() {
        // What: the words of one line, of which the first is the fact and the second its value.
        // Why: the table holds a different number of words per line, so the two are taken by name and position
        //  within the one line that names the boot moment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = line.split(/\s+/);
        // if (words[0] !== THE_BOOT_MOMENT_LINE) continue;
        // return Number(words[1]);
        // ```
        let mut words = line.split_whitespace();
        if words.next() != Some(THE_BOOT_MOMENT_LINE) {
            continue;
        }
        return words.next()?.parse().ok();
    }
    return None;
}

/// What:
/// The clock ticks one second holds,
/// as this process's own auxiliary vector reports them (`getauxval(3)`,
/// `AT_CLKTCK`).
/// Why:
/// It is the unit `/proc/<pid>/stat` counts a start in,
/// and the kernel's own answer is what the comparison is made with instead of a typed number.
/// A vector this run cannot read,
/// or one that names no such key,
/// answers nothing,
/// which keeps every version a hidden process might hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ticksInASecond(): number | undefined {
///   const words = bytesToNativeWords(readFileSync(THE_AUXILIARY_VECTOR)); // pairs of key and value
///   for (let index = 0; index < words.length; index += 2) {
///     if (words[index] === AT_CLOCK_TICKS_PER_SECOND) return words[index + 1];
///   }
///   return undefined;
/// }
/// ```
pub(in crate::toolchain) fn ticks_in_a_second() -> Option<u64> {
    // What: the vector as the bytes the kernel wrote, which is a run of machine words in pairs.
    // Why: each pair is one key and its value, and the vector is binary rather than text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readFileSync(THE_AUXILIARY_VECTOR); // throws
    // ```
    let bytes: Vec<u8> = fs::read(THE_AUXILIARY_VECTOR).ok()?;
    // What: how many bytes one machine word of that vector takes, which is the width of every key and value in it.
    // Why: the pairs are counted in words, and a word is the machine's own width rather than a number this file
    //  carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const width = 8; // the width of a machine word, read from the platform
    // ```
    let width: usize = std::mem::size_of::<usize>();
    // What: one pair of the vector at a time.
    // Why: `chunks_exact` answers only whole pairs, so a vector that was cut short names no key this read trusts.
    for pair in bytes.chunks_exact(width * 2) {
        // What: the key of this pair, which names what its value is.
        // Why: the vector's order is the kernel's to choose, so the key is what finds the clock ticks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = word(pair.slice(0, width));
        // ```
        let key: usize = a_word(&pair[..width]);
        if key != AT_CLOCK_TICKS_PER_SECOND {
            continue;
        }
        // What: the value of that pair, which is the clock ticks one second holds.
        // Why: it is the machine's own answer for the unit a process's start is counted in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = word(pair.slice(width));
        // ```
        let value: usize = a_word(&pair[width..]);
        // What: that value as the number the arithmetic uses, or nothing when the kernel reported none.
        // Why: a zero would divide every start by nothing, and a machine that reports no ticks is one whose starts
        //  this run cannot read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value === 0 ? undefined : value;
        // ```
        return u64::try_from(value).ok().filter(|ticks| return *ticks != 0);
    }
    return None;
}

/// What:
/// One machine word of the auxiliary vector,
/// read from the bytes at its place.
/// Why:
/// The vector is the kernel's own binary run of words,
/// and this is the one place a word of it is turned into a number.
/// The vector is written in the machine's own byte order,
/// which is what `from_ne_bytes` reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWord(bytes: Uint8Array): number {
///   const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
///   return view.getBigUint64(0); // little-endian, and native for this machine
/// }
/// ```
fn a_word(bytes: &[u8]) -> usize {
    // What: the room one machine word takes, which is what the caller handed over.
    // Why: `copy_from_slice` needs the two to be the same length, and the caller sliced one word exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const room = new Uint8Array(8);
    // ```
    let mut room: [u8; std::mem::size_of::<usize>()] = [0; std::mem::size_of::<usize>()];
    room.copy_from_slice(bytes);
    // What: those bytes read as the machine's own integer, which is what the kernel wrote there.
    // Why: the vector is not text, and the word's meaning is its value in this machine's byte order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(view.getBigUint64(0));
    // ```
    return usize::from_ne_bytes(room);
}
