//! Controls of what a kept reason means:
//! which two readings are one reason,
//! and which are two.

use super::reason_meaning;

/// Another process,
/// more processes or another order of the same files is the reason a person already read.
#[test]
fn another_process_or_another_order_of_the_same_files_is_the_same_reason() {
    for (first, second) in [
        (
            "process 4242 is working in it; `ps --pid 4242 --format lstart=,args=` shows its program and when it started to a person",
            "process 11 and process 12 are working in it; `ps --pid 11,12 --format lstart=,args=` shows their programs and when they started to a person",
        ),
        (
            "process 4242 has a file open in it, though its working folder is elsewhere",
            "2 other programs have a file open in it, though their working folders are elsewhere",
        ),
        (
            "process 4242 names a path in it on its command line",
            "2 other programs name a path in it on their command lines",
        ),
        (
            "it holds ignored files that /repo does not hold with the same bytes (a.secret, b.secret, 3 more), and nothing proves they are not yours",
            "it holds ignored files that /repo does not hold with the same bytes (b.secret, a.secret, 3 more), and nothing proves they are not yours",
        ),
    ] {
        assert_eq!(reason_meaning(first), reason_meaning(second), "{first}");
    }
}

/// Another kind of reason,
/// another file or one more file is news to a person.
#[test]
fn another_kind_another_file_or_more_files_is_another_reason() {
    for (first, second) in [
        (
            "process 4242 is working in it",
            "process 4242 has a file open in it, though its working folder is elsewhere",
        ),
        (
            "process 4242 is working in it",
            "process 4242 is working in it. its branch has moved",
        ),
        (
            "it holds ignored files that /repo does not hold with the same bytes (a.secret), and nothing proves they are not yours",
            "it holds ignored files that /repo does not hold with the same bytes (b.secret), and nothing proves they are not yours",
        ),
        (
            "it holds ignored files that /repo does not hold with the same bytes (a.secret, 3 more), and nothing proves they are not yours",
            "it holds ignored files that /repo does not hold with the same bytes (a.secret, 4 more), and nothing proves they are not yours",
        ),
    ] {
        assert_ne!(reason_meaning(first), reason_meaning(second), "{first}");
    }
}
