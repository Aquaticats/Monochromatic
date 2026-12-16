//! Reads per-processor counters from `/proc/stat` and decides which processors
//! spent at least half of the interval between two reads outside idle.
//!
//! The research record `doc/research/linux-cpu-temperature-target.md`
//! defines a busy CPU that way for its 100 ms capture.
//! This module applies the same test to the interval between two service passes.

/// What:
///     Imports the ordered map and set and the filesystem types needed to
///     parse `/proc/stat` and compare two reads of it.
///     `BTreeMap` keeps processor numbers in a deterministic order,
///     unlike the hash map `HashMap`;
///     `BTreeSet` answers membership without a second collection type.
/// Why:
///     One read of the kernel's text file becomes one map,
///     and the second read is compared against it to list the processors that were busy.
///
/// TypeScript pseudocode:
/// ```ts
/// import * as fs from "node:fs";
/// type CpuTimes = Map<number, { total: number; idle: number }>;
/// ```
use std::{
    collections::{
        BTreeMap,
        BTreeSet,
    },
    fs,
    io,
    path::Path,
};

/// What:
///     `CpuCounters` holds two unsigned 64-bit counters for one processor as `/proc/stat` reports them:
///     total time across every state,
///     and time spent idle or waiting for I/O.
///     `u32` holds a processor number,
///     narrower than `u64` or `usize`;
///     `u64` holds the counters because kernel times are unsigned long
///     values whose width must not follow the machine's pointer size.
/// Why:
///     Subtracting two reads of these two counters gives the processor's fraction of the interval spent outside idle.
///
/// TypeScript pseudocode:
/// ```ts
/// type CpuCounters = { total: number; idle: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CpuCounters {
    /// Time counted across user,
    /// nice,
    /// system,
    /// idle,
    /// iowait,
    /// interrupt,
    /// softirq and steal states,
    /// in kernel clock ticks.
    total: u64,
    /// Time spent in the idle state plus time spent waiting for I/O.
    idle: u64,
}

/// What:
///     `CpuTimes` is one read of `/proc/stat`:
///     a map from processor number to the two counters above.
///     The map is ordered by number so a test or diagnostic reads in a stable order.
/// Why:
///     The watcher keeps one read from the previous pass and compares the next pass's read with it.
///
/// TypeScript pseudocode:
/// ```ts
/// type CpuTimes = Map<number, CpuCounters>;
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CpuTimes {
    /// Counters for each processor line found in `/proc/stat`.
    cpus: BTreeMap<u32, CpuCounters>,
}

/// What:
///     `read_cpu_times` reads `/proc/stat` at `path` and returns the counters of every numbered `cpuN` line.
///     Lines that do not name one processor,
///     such as the aggregate `cpu` line or `btime`,
///     are skipped.
/// Why:
///     One call per pass gives the cumulative counters whose difference
///     from the previous pass marks the processors that were busy.
///
/// TypeScript pseudocode:
/// ```ts
/// function readCpuTimes(path: string): CpuTimes // throws on unreadable or malformed file
/// ```
pub fn read_cpu_times(path: &Path) -> io::Result<CpuTimes> {
    // What:
    //     `fs::read_to_string` reads the whole text file; `map_err` rewrites
    //     its error to name the path, and `?` returns that error early.
    // Why:
    //     A failed read must name the file an operator needs to inspect.
    //
    // TypeScript pseudocode:
    // ```ts
    // const text = readTextOrThrow(path);
    // ```
    let text = fs::read_to_string(path).map_err(|error| {
        // Keep the operating-system error kind and name the unreadable file.
        return io::Error::new(error.kind(), format!("read {}: {error}", path.display()));
    })?;
    // What:
    //     `BTreeMap::new()` constructs an empty map that will collect one
    //     entry per processor line.
    // Why:
    //     The file is parsed line by line before any processor is compared.
    //
    // TypeScript pseudocode:
    // ```ts
    // const cpus = new Map<number, CpuCounters>();
    // ```
    let mut cpus = BTreeMap::new();
    // What:
    //     `for line in text.lines()` visits each line as a borrowed slice,
    //     without allocating an owned string for it.
    // Why:
    //     `/proc/stat` has one processor line per logical CPU beside a few
    //     summary lines, and only the numbered lines are wanted.
    //
    // TypeScript pseudocode:
    // ```ts
    // for (const line of text.split("\n")) { ... }
    // ```
    for line in text.lines() {
        // What:
        //     `strip_prefix` returns the text after `cpu` or an empty option
        //     when the line does not start with it; `let Some` takes that
        //     text out or skips the line.
        // Why:
        //     Summary lines such as `btime` are not per-processor counters.
        //
        // TypeScript pseudocode:
        // ```ts
        // if (!line.startsWith("cpu")) continue;
        // const rest = line.slice(3);
        // ```
        let Some(rest) = line.strip_prefix("cpu") else {
            continue;
        };
        // What:
        //     `chars().next()` borrows the first character of the remainder as
        //     an option; `let Some` takes it out or skips an empty remainder.
        // Why:
        //     The aggregate line starts with `cpu ` while a processor line
        //     starts with `cpu` and a digit.
        //
        // TypeScript pseudocode:
        // ```ts
        // const first = rest[0];
        // if (first === undefined) continue;
        // ```
        let Some(first) = rest.chars().next() else {
            continue;
        };
        // What:
        //     `is_ascii_digit` tests one character without locale rules.
        // Why:
        //     Only `cpu0`, `cpu1` and their siblings are per-processor lines.
        //
        // TypeScript pseudocode:
        // ```ts
        // if (!isAsciiDigit(first)) continue;
        // ```
        if !first.is_ascii_digit() {
            continue;
        }
        // What:
        //     `split_whitespace` yields pieces of text separated by any run of
        //     whitespace; `collect` gathers them into an owned list of
        //     borrowed slices.
        // Why:
        //     The processor number and its counters are whitespace-separated
        //     fields of the line.
        //
        // TypeScript pseudocode:
        // ```ts
        // const fields = rest.trim().split(/\s+/);
        // ```
        let fields: Vec<&str> = rest.split_whitespace().collect();
        // What:
        //     `fields.first()` borrows the first field as an option and
        //     `let Some` takes it out or skips the empty line.
        // Why:
        //     The first field is the processor number; without it the line
        //     cannot name a processor.
        //
        // TypeScript pseudocode:
        // ```ts
        // const numberText = fields[0];
        // if (numberText === undefined) continue;
        // ```
        let Some(number_text) = fields.first() else {
            continue;
        };
        // What:
        //     `.parse::<u32>()` tries to read the field as a 32-bit unsigned
        //     number and returns a result; `let Ok` takes it out or skips the
        //     line.
        // Why:
        //     A malformed summary line that happens to start with `cpu` and a
        //     digit is not a processor line.
        //
        // TypeScript pseudocode:
        // ```ts
        // const number = parseU32(numberText);
        // if (number === undefined) continue;
        // ```
        let Ok(number) = number_text.parse::<u32>() else {
            continue;
        };
        // What:
        //     `Vec::new()` creates an empty owned list for the numeric fields.
        // Why:
        //     The counter fields must be parsed before their sum and idle
        //     share can be computed.
        //
        // TypeScript pseudocode:
        // ```ts
        // const values: number[] = [];
        // ```
        let mut values: Vec<u64> = Vec::new();
        // What:
        //     `iter().skip(1).take(8)` walks up to the eight counter fields
        //     after the processor number: user, nice, system, idle, iowait,
        //     interrupt, softirq and steal.
        // Why:
        //     Guest times after those fields are already included in user and
        //     nice, so adding them again would count the same time twice.
        //
        // TypeScript pseudocode:
        // ```ts
        // for (const field of fields.slice(1, 9)) { ... }
        // ```
        for field in fields.iter().skip(1).take(8) {
            // What:
            //     `parse::<u64>()` returns a result whose `Ok` variant is
            //     matched by `match`, and a failed parse becomes a malformed
            //     line error naming the file.
            // Why:
            //     A counter that is not an unsigned number cannot be compared
            //     between passes, and silently dropping it would mark a wrong
            //     set of processors busy.
            //
            // TypeScript pseudocode:
            // ```ts
            // const value = parseU64(field);
            // if (value === undefined) throw new Error(`parse CPU line in ${path}: ${line}`);
            // values.push(value);
            // ```
            let value = match field.parse::<u64>() {
                Ok(value) => value,
                Err(error) => {
                    // Name the file and line that failed to parse.
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("parse CPU line in {}: {line}: {error}", path.display()),
                    ));
                }
            };
            values.push(value);
        }
        // What:
        //     A `if values.len() < 5` test checks that idle and iowait exist.
        // Why:
        //     The busy test needs both the idle count and the total, and a
        //     truncated line would otherwise mark the processor busy by
        //     accident.
        //
        // TypeScript pseudocode:
        // ```ts
        // if (values.length < 5) throw new Error(...);
        // ```
        if values.len() < 5 {
            // Name the truncated line so an operator can inspect the source.
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "parse CPU line in {}: {line}: missing idle counters",
                    path.display()
                ),
            ));
        }
        // What:
        //     Start the total at zero and add every counter with `saturating_add`,
        //     which stops at the largest `u64` instead of wrapping.
        // Why:
        //     The file counts time in kernel ticks; the total is the
        //     denominator of the busy fraction.
        //
        // TypeScript pseudocode:
        // ```ts
        // let total = 0;
        // for (const value of values) total += value;
        // ```
        let mut total = 0_u64;
        for value in &values {
            total = total.saturating_add(*value);
        }
        // What:
        //     `values[3]` is the idle counter and `values[4]` is the iowait
        //     counter; both are added into the idle time.
        // Why:
        //     A processor waiting for I/O is not running work, so counting
        //     it as idle matches the research record's busy definition.
        //
        // TypeScript pseudocode:
        // ```ts
        // const idle = values[3] + values[4];
        // ```
        let idle = values[3].saturating_add(values[4]);
        // What:
        //     `cpus.insert(number, CpuCounters { ... })` stores this processor's
        //     counters in the map, replacing an earlier line with the same
        //     number.
        // Why:
        //     Each processor line is one entry of the returned snapshot.
        //
        // TypeScript pseudocode:
        // ```ts
        // cpus.set(number, { total, idle });
        // ```
        cpus.insert(
            number,
            CpuCounters {
                total,
                idle,
            },
        );
    }
    // What:
    //     `Ok(CpuTimes { cpus })` wraps the finished snapshot in the success
    //     variant of `Result`; with no trailing semicolon it is the function's
    //     return value.
    // Why:
    //     The caller keeps the snapshot for comparison with the next pass.
    //
    // TypeScript pseudocode:
    // ```ts
    // return { cpus };
    // ```
    return Ok(CpuTimes {
        cpus,
    });
}

/// What:
///     `busy_cpus` compares two snapshots and returns the set of processor
///     numbers that spent at least half of the interval between them outside idle.
///     The set uses `BTreeSet` for stable ordering;
///     a `Vec` would allow duplicates and a linear membership test for every policy CPU.
/// Why:
///     The controller starts a cut only from policies whose processors were busy,
///     so a set answers each policy's membership question directly.
///
/// TypeScript pseudocode:
/// ```ts
/// function busyCpus(previous: CpuTimes, current: CpuTimes): Set<number>
/// ```
pub fn busy_cpus(
    previous: &CpuTimes,
    current: &CpuTimes,
) -> BTreeSet<u32> {
    // What:
    //     `BTreeSet::new()` creates an empty set that will collect the busy
    //     processor numbers.
    // Why:
    //     Each processor present in both snapshots is tested once.
    //
    // TypeScript pseudocode:
    // ```ts
    // const busy = new Set<number>();
    // ```
    let mut busy = BTreeSet::new();
    // What:
    //     `for (processor, now) in &current.cpus` borrows each processor
    //     number and its current counters from the ordered map.
    // Why:
    //     Only processors present in the current snapshot can be reported.
    //
    // TypeScript pseudocode:
    // ```ts
    // for (const [processor, now] of current.cpus) { ... }
    // ```
    for (processor, now) in &current.cpus {
        // What:
        //     `previous.cpus.get(processor)` borrows the earlier counters as an
        //     option; `let Some` takes them out or skips a newly appeared
        //     processor.
        // Why:
        //     A processor with no prior reading has no interval to judge.
        //
        // TypeScript pseudocode:
        // ```ts
        // const before = previous.cpus.get(processor);
        // if (before === undefined) continue;
        // ```
        let Some(before) = previous.cpus.get(processor) else {
            continue;
        };
        // What:
        //     `saturating_sub` subtracts two unsigned counters and stops at
        //     zero instead of wrapping when the earlier read is larger.
        // Why:
        //     A counter reset or processor hotplug must not look like a huge
        //     amount of elapsed time.
        //
        // TypeScript pseudocode:
        // ```ts
        // const total = Math.max(now.total - before.total, 0);
        // const idle = Math.max(now.idle - before.idle, 0);
        // ```
        let total = now.total.saturating_sub(before.total);
        let idle = now.idle.saturating_sub(before.idle);
        // What:
        //     A zero total delta gives no interval to divide, so the processor
        //     is skipped and left out of the busy set.
        // Why:
        //     An unchanged line must not be counted as busy.
        //
        // TypeScript pseudocode:
        // ```ts
        // if (total === 0) continue;
        // ```
        if total == 0 {
            continue;
        }
        // What:
        //     `outside_idle` is the total delta less the idle delta, and
        //     `saturating_mul(2)` doubles it without overflow.
        // Why:
        //     Comparing twice the busy time against the total tests "at least
        //     half of the interval outside idle" without division rounding.
        //
        // TypeScript pseudocode:
        // ```ts
        // const outsideIdle = Math.max(total - idle, 0);
        // if (outsideIdle * 2 >= total) busy.add(processor);
        // ```
        let outside_idle = total.saturating_sub(idle);
        if outside_idle.saturating_mul(2) >= total {
            busy.insert(*processor);
        }
    }
    // What:
    //     `return busy;` hands the finished set back to the caller.
    // Why:
    //     The survey uses this set to decide which policies' frequencies can
    //     start a cut.
    //
    // TypeScript pseudocode:
    // ```ts
    // return busy;
    // ```
    return busy;
}
