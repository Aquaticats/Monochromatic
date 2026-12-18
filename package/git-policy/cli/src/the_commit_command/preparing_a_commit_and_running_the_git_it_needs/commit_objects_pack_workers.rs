//! What:
//!  The number of threads the pack writer starts for a window of blobs.
//! Why:
//!  The number comes from the machine and from how much work there is,
//!  never more than the machine reports and never more than there are blobs,
//!  and a machine that reports nothing starts one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const workers = Math.max(1, Math.min(availableParallelism(), blobs.length));
//! ```

/// What:
///  The number of threads to deflate a window of blobs on.
/// Why:
///  The number comes from the machine and not from a constant,
///  so a commit on a two-core machine starts two threads and one on thirty-two starts thirty-two,
///  and a commit of three blobs starts three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workers = Math.max(1, Math.min(availableParallelism(), blobs.length));
/// ```
pub(super) fn workers_for(blobs: usize) -> usize {
    let reported: usize = match std::thread::available_parallelism() {
        Ok(count) => count.get(),
        Err(_) => 1,
    };
    return reported.max(1).min(blobs.max(1));
}
