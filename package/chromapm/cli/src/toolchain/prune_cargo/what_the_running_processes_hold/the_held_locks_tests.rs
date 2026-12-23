//! What:
//! The parser of one `/proc/locks` line and the question whether a held lock lies inside a directory.
//! Why:
//! A held lock is readable evidence that a process uses a copy,
//! and the kernel's table names a lock by device and inode rather than by path.
//! Each control uses a disposable scratch folder and holds a real lock on its own file.

use std::fs;

use rustix::fs::{
    FlockOperation,
    flock,
};

use super::{
    a_lock_on,
    a_locked_file_lies_in,
    one_lock_from_a_line,
    the_held_locks,
};

#[test]
fn a_lock_line_names_its_inode() {
    let parsed = one_lock_from_a_line("1: POSIX  ADVISORY  WRITE 1234 08:01:42 0 EOF")
        .expect("a well-formed lock line");
    assert_eq!(parsed.inode, 42);
}

#[test]
fn a_queued_waiter_and_a_shapeless_line_name_no_held_lock() {
    assert!(one_lock_from_a_line("1: -> POSIX  ADVISORY  WRITE 1234 08:01:42 0 EOF").is_none());
    assert!(one_lock_from_a_line("not a lock line").is_none());
    assert!(one_lock_from_a_line("1: POSIX  ADVISORY  WRITE 1234 08:01:42:ff 0 EOF").is_none());
    assert!(one_lock_from_a_line("1: POSIX  ADVISORY  WRITE 1234 08:zz:42 0 EOF").is_none());
    assert!(
        one_lock_from_a_line("1: POSIX  ADVISORY  WRITE 1234 08:01:not-a-number 0 EOF").is_none()
    );
}

#[test]
fn a_real_held_lock_inside_a_directory_is_evidence() {
    let root: tempfile::TempDir = crate::test_scratch::scratch();
    let directory = root.path().join("copy");
    fs::create_dir_all(&directory).expect("make the copy");
    let file_path = directory.join("held.lock");
    let file = fs::File::create(&file_path).expect("make the locked file");
    flock(&file, FlockOperation::NonBlockingLockExclusive).expect("hold the lock");
    let expected = a_lock_on(&file_path).expect("the locked file has a device and inode");
    let locks = the_held_locks();
    assert!(
        locks.contains(&expected),
        "the kernel reports the lock held on the file: {expected:?}"
    );
    assert!(
        a_locked_file_lies_in(&directory, &locks),
        "the lock lies inside the directory that holds the file"
    );
    let other = root.path().join("other");
    fs::create_dir_all(&other).expect("make another directory");
    assert!(!a_locked_file_lies_in(&other, &locks));
    drop(file);
}
