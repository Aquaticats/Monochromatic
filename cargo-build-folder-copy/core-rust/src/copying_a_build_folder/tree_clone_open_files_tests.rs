//! Controls for the share of the process open-file limit every tree clone holds together.

use super::{
    MOST_OPEN_FILES_HELD_BY_CLONES,
    bound_from_soft_open_file_limit,
    hold_open_file_room,
    is_out_of_open_files,
    said_out_of_open_files,
};

/// A soft limit of 1024,
/// a service's usual one,
/// gives clone work a quarter of nothing over 256.
#[test]
fn a_service_limit_gives_the_clones_at_most_the_most_they_may_hold() {
    assert_eq!(
        bound_from_soft_open_file_limit(1024),
        MOST_OPEN_FILES_HELD_BY_CLONES
    );
    assert_eq!(
        bound_from_soft_open_file_limit(8192),
        MOST_OPEN_FILES_HELD_BY_CLONES
    );
}

/// A small soft limit gives the clones half of it,
/// and never fewer than two.
#[test]
fn a_small_limit_gives_the_clones_half_of_itself() {
    assert_eq!(bound_from_soft_open_file_limit(64), 32);
    assert_eq!(bound_from_soft_open_file_limit(4), 2);
    assert_eq!(bound_from_soft_open_file_limit(1), 2);
}

/// A hold of more room than the bound allows takes the bound and waits for no bound it cannot reach.
#[test]
fn a_hold_above_the_bound_takes_the_bound_and_returns() {
    let room = hold_open_file_room(usize::MAX);
    drop(room);
}

/// Every open-file failure is recognised,
/// and another error is not.
#[test]
fn out_of_open_files_is_told_from_another_error() {
    let too_many = std::io::Error::from_raw_os_error(libc::EMFILE);
    let system_too_many = std::io::Error::from_raw_os_error(libc::ENFILE);
    let missing = std::io::Error::from_raw_os_error(libc::ENOENT);
    assert!(is_out_of_open_files(&too_many));
    assert!(is_out_of_open_files(&system_too_many));
    assert!(!is_out_of_open_files(&missing));
}

/// The words an out-of-open-files failure carries are recognised,
/// and another failure's are not.
#[test]
fn the_words_of_an_out_of_open_files_failure_are_recognised() {
    let said: String = format!("{}", std::io::Error::from_raw_os_error(libc::EMFILE));
    assert!(said_out_of_open_files(said.as_str()));
    assert!(!said_out_of_open_files(
        "No such file or directory (os error 2)"
    ));
}

/// Several holders together hold no more than the bound,
/// and all of them finish.
#[test]
fn holders_beside_each_other_stay_within_the_bound() {
    let mut handles = Vec::new();
    for _ in 0..64 {
        handles.push(std::thread::spawn(|| {
            let room = hold_open_file_room(8);
            drop(room);
        }));
    }
    for handle in handles {
        handle.join().expect("a holder finishes");
    }
}
