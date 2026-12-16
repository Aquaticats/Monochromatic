//! What:
//!  The controls of `descriptor_limit_child_test_support.rs` itself:
//!  a soft limit set from the count of open descriptors leaves the room it names only where the table below the limit
//!  is full,
//!  and `leave_free` fills the gaps a sparse inherited table leaves,
//!  so the room is exactly the one asked for.
//! Why:
//!  `RLIMIT_NOFILE` bounds descriptor numbers and not the count of open ones,
//!  so a process that inherited a table with holes below its highest number keeps those places free under a limit set
//!  from the count,
//!  and a control that set its room that way swept more than the room it meant to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the arm without `leaveFree` leaves every gap free, and the arm with it leaves exactly `ROOM` opens
//! ```

use super::{
    TheDescriptorLimitThisProcessHad,
    leave_free,
    open_descriptors,
    restore_limit,
    set_soft_limit,
    started_this_test_in_a_child,
    this_process_is_the_child,
};
use std::fs::File;
use std::os::fd::AsRawFd;

/// The room a limit in this control leaves beyond the descriptors it was set from.
const ROOM: usize = 3;

/// The descriptors of this control's batch that stay open,
/// numbered above every hole it makes and above the limit it sets.
///
/// Why:
/// a descriptor numbered at or above the limit is counted by the count the limit is set from and not by the limit,
/// which is one of the places a bare limit leaves free beside the holes.
const KEPT_ABOVE_THE_LIMIT: usize = ROOM + 1;

/// The holes this control makes below those kept descriptors,
/// one for each place a bare limit leaves free:
/// the room itself and every kept descriptor above the limit.
const HOLES: usize = KEPT_ABOVE_THE_LIMIT + ROOM;

/// The places below `limit` this process may still open,
/// counted by opening `/dev/null` until one lands at or above `limit`.
///
/// Why:
/// an open takes the lowest free number,
/// so a descriptor that landed at or above the limit means every place below it is taken,
/// and the count that came before is the room a bare limit of `limit` leaves.
fn free_places_below(limit: u64) -> usize {
    let mut opened: Vec<File> = Vec::new();
    loop {
        let file: File =
            File::open("/dev/null").expect("a place below this process's limit is free");
        if u64::try_from(file.as_raw_fd()).expect("a descriptor number") >= limit {
            return opened.len();
        }
        opened.push(file);
    }
}

/// How many `/dev/null` descriptors this process opens before its limit refuses one with `EMFILE`,
/// holding none of them.
///
/// Why:
/// the count of opens a limit allows is the room that limit leaves,
/// so the control compares that count with the room it asked for,
/// and a refusal for any other reason fails here rather than reading as a room.
fn opens_until_the_limit_refuses() -> usize {
    let mut opened: Vec<File> = Vec::new();
    loop {
        match File::open("/dev/null") {
            Ok(file) => opened.push(file),
            Err(error) => {
                assert_eq!(
                    error.raw_os_error(),
                    Some(libc::EMFILE),
                    "only the limit stops the opens: {error}"
                );
                return opened.len();
            }
        }
    }
}

/// What:
///  Under a table with holes below its highest number and descriptors numbered above the limit it sets,
///  a bare `set_soft_limit(open_descriptors() + room)` leaves more than `room` opens,
///  and the same limit paired with `leave_free(room)` leaves exactly `room`,
///  the next open failing with `EMFILE`.
/// Why:
///  The sparse table is the shape a program started from an editor's terminal hands a test run,
///  and it is what makes a limit set from the count too generous:
///  the arm without the fill proves that the holes and the descriptors above the limit are what a control then sweeps,
///  and the arm with it proves the room is the one the control named,
///  whichever the table it inherited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child: make holes, count them below the limit, then compare the two limits' arms
/// const holes = makeSparseTable(); const free = freePlacesBelow(limit);
/// expect(opensUntilRefused(setSoftLimit(limit))).toBe(free); expect(free).toBeGreaterThan(ROOM);
/// const held = leaveFree(ROOM); expect(opensUntilRefused()).toBe(ROOM); drop(held); restoreLimit(before);
/// ```
#[test]
fn a_sparse_table_leaves_more_than_the_room_a_limit_names_until_leave_free_fills_the_gaps() {
    // What: `this_process_is_the_child` answers whether this process is the one the parent started for the limit,
    //           and nothing else may lower it (issue 6492).
    // Why:  the parent's body only starts that child, so the limit reaches no other test of the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!thisProcessIsTheChild()) { startedThisTestInAChild(modulePath, name); return; }
    // ```
    if !this_process_is_the_child() {
        started_this_test_in_a_child(
            module_path!(),
            "a_sparse_table_leaves_more_than_the_room_a_limit_names_until_leave_free_fills_the_gaps",
            None,
        );
        return;
    }
    // What: `batch` is the descriptors this control opens before it closes the lowest of them, which leaves the holes
    //           the sparse table has, and the descriptors it keeps are the highest of the batch.
    // Why:  closing the lowest descriptors and keeping the highest is what puts the kept ones above the limit, and
    //           what a table inherited from a program with gaps below its own open descriptors looks like.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const batch: File[] = []; for (let i = 0; i < HOLES + KEPT_ABOVE_THE_LIMIT; i += 1) batch.push(open('/dev/null'));
    // const holes = batch.splice(0, HOLES); holes.forEach((file) => file.close());
    // ```
    let mut batch: Vec<File> = Vec::with_capacity(HOLES + KEPT_ABOVE_THE_LIMIT);
    for _ in 0..HOLES + KEPT_ABOVE_THE_LIMIT {
        batch.push(File::open("/dev/null").expect("a descriptor of the batch"));
    }
    let holes: Vec<File> = batch.drain(..HOLES).collect();
    drop(holes);
    let limit: u64 = u64::try_from(open_descriptors()).expect("a count of descriptors")
        + u64::try_from(ROOM).expect("a count of descriptors");
    let free_below_the_limit: usize = free_places_below(limit);
    assert!(
        free_below_the_limit > ROOM,
        "the table this control made leaves {free_below_the_limit} places free below the limit {limit}, and a bare \
         limit must leave more than the {ROOM} it names"
    );
    // The arm a control gets when it sets the limit from the count and stops there: every hole and every descriptor
    //  numbered above the limit is a place its next open still lands in.
    let bare_before: TheDescriptorLimitThisProcessHad = set_soft_limit(limit);
    let bare_room: usize = opens_until_the_limit_refuses();
    restore_limit(bare_before);
    assert!(
        bare_room > ROOM,
        "a limit set from the count alone leaves more than the {ROOM} it names: {bare_room} opens work"
    );
    assert_eq!(
        bare_room, free_below_the_limit,
        "the opens a bare limit allows are the places free below it"
    );
    // The arm this file asks every control for: the gaps filled, so exactly `ROOM` opens work and the next one is
    //  refused by the limit itself.
    let filled_before: TheDescriptorLimitThisProcessHad = set_soft_limit(limit);
    let filled_gaps: Vec<File> = leave_free(ROOM);
    let exact_room: usize = opens_until_the_limit_refuses();
    drop(filled_gaps);
    restore_limit(filled_before);
    assert_eq!(
        exact_room, ROOM,
        "a limit paired with `leave_free` leaves exactly the room it names, whatever the table it inherited"
    );
    drop(batch);
}
