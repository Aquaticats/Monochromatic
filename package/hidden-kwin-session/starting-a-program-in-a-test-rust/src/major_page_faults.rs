//! How often a process waited for a page of its memory to come from the disk:
//! a major page fault,
//! as `/proc/<process>/stat` counts them for all the threads a process has and had.
//! A program that was swapped out,
//! or whose file is not in memory,
//! pays for each one with a wait for the disk,
//! which is no wait for a processor.

/// What:
///     The major page faults of the process since it started,
///     or nothing (`None`) when there is no such process.
///     `u32` is an unsigned 32 bit number and `u64` an unsigned 64 bit one,
///     which a count that only grows is kept in.
/// Why:
///     A link's time can hold waits for the disk,
///     which this count shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function majorPageFaultsOf(processNumber: number): number | undefined;
/// ```
pub fn major_page_faults_of(process: u32) -> Option<u64> {
    // What:     `std::fs::read_to_string` answers the file's text or an error; `.ok()?` turns an error into
    //           "nothing" and leaves. `format!` builds text; `{process}` is the variable of that name.
    // Why:      A process that ended has no file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stat = tryRead(`/proc/${process}/stat`);
    // ```
    let stat = std::fs::read_to_string(format!("/proc/{process}/stat")).ok()?;
    // What:     The second field is the program's name in brackets, which may hold spaces and brackets, so the
    //           fields are counted after the last `)`. `.rsplit_once(')')?` cuts there; `.nth(9)` takes the tenth
    //           word after it, `majflt` (the twelfth field, `man 5 proc_pid_stat`); `.parse().ok()` reads it as a
    //           number.
    // Why:      That field is the count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(stat.slice(stat.lastIndexOf(')') + 2).split(' ')[9]);
    // ```
    let (_, after_the_name) = stat.rsplit_once(')')?;
    return after_the_name.split_whitespace().nth(9)?.parse().ok();
}

/// The tests of the count,
/// in the file beside this one.
#[cfg(test)]
#[path = "major_page_faults_tests.rs"]
mod major_page_faults_tests;
