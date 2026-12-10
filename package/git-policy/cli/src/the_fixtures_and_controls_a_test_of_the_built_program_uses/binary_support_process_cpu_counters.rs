//! What:
//!  The clock ticks one process used,
//!  as the kernel counts them for the whole of it,
//!  the ticks one thread of it used,
//!  and the sum over the threads one listing names,
//!  which is what this reader answered before and is not the process's own number.
//! Why:
//!   A process's number reaches `proc_tgid_stat`
//! (`fs/proc/array.c:677-680` at v7.3,
//! `return do_task_stat(m, ns, pid, task, 1);`),
//! which prints the two numbers `thread_group_cputime_adjusted` answers
//! (`:570-571`,
//! written out at `:603-604`).
//! `thread_group_cputime` adds every live thread's own counters to `sig->utime` and `sig->stime`
//! (`kernel/sched/cputime.c:348-355`,
//! `times->utime = sig->utime;` and `times->utime += utime;`),
//! and those two hold every thread that has already ended,
//! because `__exit_signal` folds a thread's time into them as it leaves
//! (`kernel/exit.c:197-200` at v7.3,
//! the same two additions at `:189-190` of v6.12,
//! `sig->utime += utime;` and `sig->stime += stime;`).
//! So an ended thread's time is in the process's own file from the moment the kernel folds it,
//! and that number never falls while the process lives:
//! the kernel's own adjustment of those two numbers promises it in the arm this host's build takes
//! (`CONFIG_VIRT_CPU_ACCOUNTING_GEN=y`,
//! no `CONFIG_VIRT_CPU_ACCOUNTING_NATIVE`,
//! `kernel/sched/cputime.c:732-737` at v7.3:
//! `stime + utime == rtime`
//! and `stime_i+1 >= stime_i, utime_i+1 >= utime_i`),
//! it remembers each answer in `prev_cputime` and refuses one that went backwards
//! (`:790-801`),
//! and a runtime that arrived out of order answers the previous pair instead
//! (`:749-758`,
//! `if (prev->stime + prev->utime >= rtime) goto out;`).
//!
//!  The file that is one thread's alone is `/proc/<pid>/task/<tid>/stat`:
//! it reaches `proc_tid_stat` (`:671-674`),
//! `return do_task_stat(m, ns, pid, task, 0);`,
//! and with `whole` false that prints `task_cputime_adjusted` (`:572-573`),
//! which is that one task's own counters.
//! A commit service does its looking on a worker of its runtime,
//! so a reading of one thread showed no processor time and no switch for a service that looked every five seconds
//! (`binary_a_record_nothing_announced_is_found_tests.rs`),
//! and the answer to that was a sum over every thread a listing named.
//! That sum falls:
//! a process starts and ends threads while it serves
//! (the build of its runtime,
//! the bounded wait of one connection),
//! so a thread a listing names can be gone before its own file is read,
//! and its ticks leave the sum with it although the process it served is still there
//! (issue 6333,
//! and the plant of `binary_support_process_cpu_counters_tests.rs` makes that certain rather than likely).
//! A listing is two moments whatever a reader does with it:
//! the kernel wakes a join inside the thread's own exit and removes its `/proc` entry later,
//! which that same file holds down to the tag it was read at.
//!
//! Limits:
//!  The process-wide reading is the process's own time and no child's:
//! `cutime` and `cstime`,
//!  the fourteenth and fifteenth fields,
//!  are left out,
//! so a service that starts Git and waits for it reads its own work alone
//! (`binary_supervisor_proc.rs` adds those two fields to judge a tree of processes).
//!  It is no thread's either:
//! it says nothing about which thread of the process spent the time.
//!  `nsec_to_clock_t` divides the kernel's nanoseconds by the `USER_HZ` the installed `getconf CLK_TCK` names,
//! which is a hundred on every Linux build this package runs on,
//! so one tick is ten milliseconds and two readings less than a tick apart answer the same number.
//!  A thread that ends takes its own ticks out of `ticks_of_threads`,
//! which is why that function serves a plant that has to show a fall and never a reader of a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const used = ticksOfStatFile(`/proc/${pid}/stat`);          // the whole process, threads that ended included
//! const theirs = ticksOfStatFile(`/proc/${pid}/task/${thread}/stat`); // that thread alone
//! const summed = ticksOfThreads(pid, taskNumbers(pid));         // the threads a listing names, which can fall
//! ```

/// What:
///  The clock ticks a `/proc` `stat` file reports:
///  the user and system times of the task it names added together,
///  or nothing when the text is not that file's.
/// Why:
///   A thread's own file and a process's own file hold the same fields from the same kernel function
/// (`do_task_stat`,
/// `fs/proc/array.c:466-467` at v7.3),
///  so one reader serves both and neither can drift from the other.
/// The field after the program's name,
/// which may hold spaces and brackets,
/// is the state,
/// and the user and system times are the twelfth and thirteenth of those that follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const f = text.slice(text.lastIndexOf(')') + 1).trim().split(/\s+/); return Number(f[11]) + Number(f[12]);
/// ```
fn ticks_of_a_stat_file(text: &str) -> Option<u64> {
    let after_name: &str = text.rsplit_once(')')?.1;
    let fields: Vec<&str> = after_name.split_whitespace().collect();
    let user: u64 = fields.get(11)?.parse().ok()?;
    let system: u64 = fields.get(12)?.parse().ok()?;
    return Some(user + system);
}

/// What:
///  The clock ticks `pid` used as a whole,
///  over every thread it ever had,
///  or nothing when the process is gone.
/// Why:
///   The process's own file is the one thing that has to be readable:
/// it is there while the process runs and gone once it ended,
///  while a thread's own file can be gone while the process that had it serves.
///  This is the reading a caller wants when the answer must not fall while the process lives:
/// the kernel keeps an ended thread's time in the process's own file
/// (`__exit_signal`,
///  above),
///  and one read of it replaces a listing plus one read for each thread the listing names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const used = ticksOfStatFile(`/proc/${pid}/stat`); // undefined once the process is gone
/// ```
pub fn cpu_ticks(pid: u32) -> Option<u64> {
    let stat: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    return ticks_of_a_stat_file(stat.as_str());
}

/// What:
///  The clock ticks one thread used,
///  or nothing when its own file cannot be read,
///  which is the answer for a thread that ended.
/// Why:
///   A caller that names one thread reads that thread's own file:
/// it holds that thread's time and no other's,
/// and it stops answering once the kernel detached the task
/// (`__unhash_process`,
///  `kernel/exit.c:211` at v7.3).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const used = ticksOfStatFile(`/proc/${pid}/task/${thread}/stat`); // undefined once that thread is released
/// ```
pub fn thread_ticks(
    pid: u32,
    thread: u32,
) -> Option<u64> {
    let stat: String = std::fs::read_to_string(format!("/proc/{pid}/task/{thread}/stat")).ok()?;
    return ticks_of_a_stat_file(stat.as_str());
}

/// What:
///  The numbers of every thread of `pid` now,
///  or the reason the process's own directory could not be read.
/// Why:
///   A control that holds a listing and reads it twice is what makes the listing and the reading two moments,
/// so the listing is a value of its own a control can name.
/// A name in the directory that is not a number is no thread and is passed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const numbers = readdir(`/proc/${pid}/task`).filter((name) => /^[0-9]+$/.test(name)).map(Number);
/// ```
pub fn thread_numbers(pid: u32) -> std::io::Result<Vec<u32>> {
    let mut numbers: Vec<u32> = Vec::new();
    for listed in std::fs::read_dir(format!("/proc/{pid}/task"))? {
        let Ok(entry) = listed else { continue };
        if let Some(number) = entry.file_name().to_str().and_then(|name| {
            return name.parse::<u32>().ok();
        }) {
            numbers.push(number);
        }
    }
    return Ok(numbers);
}

/// What:
///  The clock ticks the threads `numbers` name that are still there when their own file is read.
/// Why:
///   This is the sum the reader answered before,
/// and it is not the processor time the process used:
/// a thread that ended took its own ticks out of it,
/// because they are in the process's own file from `__exit_signal` on and in no thread's file at all.
///  So nothing shipped reads it,
/// and the plant of `binary_support_process_cpu_counters_tests.rs` holds it over one listing
/// to show that the fall it plants is a fall a reader can see,
/// which is what makes the same plant's reading of the process-wide number mean something.
/// A thread that went between the listing and its own read spent nothing more,
/// and no absence among the listing is a reason to answer nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summed = numbers.map((n) => threadTicks(pid, n) ?? 0).reduce((a, b) => a + b, 0);
/// ```
pub fn ticks_of_threads(
    pid: u32,
    numbers: &[u32],
) -> u64 {
    let mut used: u64 = 0;
    for number in numbers {
        if let Some(ticks) = thread_ticks(pid, *number) {
            used += ticks;
        }
    }
    return used;
}

/// What:
///  The clock ticks in one second,
///  which turns a difference of two readings into a duration.
/// Why:
///   The kernel counts in its own unit and says which,
/// so no number here may be assumed;
/// a system that will not say gets the hundred the kernel has used on every Linux build this package runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const perSecond = sysconf(_SC_CLK_TCK) || 100;
/// ```
pub fn ticks_per_second() -> f64 {
    // SAFETY: `sysconf` reads a constant of the system and touches no memory of this process.
    let per_second: i64 = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    return if per_second > 0 {
        per_second as f64
    } else {
        100.0
    };
}
