//! Controls of the judgement over the objects the pool rewrote,
//! and of the reading of the pool's answers.
//! The answers are stand-ins:
//! no pool is asked here,
//! and the guest controls ask a real one.

use super::what_the_objects_say;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_asking_the_pool_which_objects_changed::{
    facts_from_answer,
    ranges_in_use,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_questions_about_a_clones_objects::{
    ObjectFacts,
    ObjectsOfTheClone,
};

/// The clone's making in these controls,
/// a made-up time.
const MADE: (i64, i64) = (1_000, 500);

/// Stand-in answers:
/// ranges,
/// and each object's change time in seconds.
struct Stated {
    ranges: Vec<(u64, u64)>,
    times: fn(u64) -> Option<i64>,
    refused: Option<u64>,
}

impl ObjectsOfTheClone for Stated {
    fn ranges_rewritten(&mut self) -> Result<Vec<(u64, u64)>, String> {
        return Ok(self.ranges.clone());
    }

    fn facts_of(
        &mut self,
        object: u64,
    ) -> Result<Option<ObjectFacts>, String> {
        if self.refused == Some(object) {
            return Err(String::from("a stand-in refusal"));
        }
        return Ok((self.times)(object).map(|seconds| {
            return ObjectFacts {
                changed_at: (seconds, 0),
                path: format!("/folder/{object}").into_bytes(),
            };
        }));
    }
}

fn older_but_every_tenth_number_free(object: u64) -> Option<i64> {
    return match object % 10 {
        0 => None,
        _ => Some(999),
    };
}

fn object_seventy_is_new(object: u64) -> Option<i64> {
    return match object {
        70 => Some(1_001),
        _ => Some(999),
    };
}

/// The work counted:
/// the pool is asked about the rewritten objects alone,
/// whatever the clone holds.
#[test]
fn only_the_rewritten_objects_are_asked_about() {
    let mut objects = Stated {
        ranges: vec![(32, 63), (640, 671)],
        times: older_but_every_tenth_number_free,
        refused: None,
    };
    let said = what_the_objects_say(&mut objects, MADE).expect("answered");
    assert_eq!(said.changed, None);
    assert_eq!(said.asked, 64);
}

#[test]
fn an_object_as_new_as_the_clone_is_named_and_ends_the_asking() {
    let mut objects = Stated {
        ranges: vec![(64, 95)],
        times: object_seventy_is_new,
        refused: None,
    };
    let said = what_the_objects_say(&mut objects, MADE).expect("answered");
    assert_eq!(said.changed, Some(b"folder/70".to_vec()));
    assert_eq!(said.asked, 7);
}

#[test]
fn a_question_the_pool_refuses_is_no_answer() {
    let mut objects = Stated {
        ranges: vec![(1, 3)],
        times: older_but_every_tenth_number_free,
        refused: Some(2),
    };
    assert_eq!(
        what_the_objects_say(&mut objects, MADE),
        Err(String::from("a stand-in refusal"))
    );
}

/// The root of the clone has the path `/`,
/// and the walk names it with an empty path.
#[test]
fn the_clone_root_is_named_by_an_empty_path() {
    let found = facts_from_answer(34, Ok(()), [1_001, 0], "/").expect("answered");
    assert_eq!(found.map(|facts| return facts.path), Some(b"/".to_vec()));
}

#[test]
fn a_number_that_names_no_file_answers_nothing_and_another_refusal_is_kept() {
    for errno in [libc::ENOENT, libc::EOPNOTSUPP] {
        let answered = Err(std::io::Error::from_raw_os_error(errno));
        assert_eq!(facts_from_answer(7, answered, [0, 0], ""), Ok(None));
    }
    let refused = Err(std::io::Error::from_raw_os_error(libc::EPERM));
    assert!(facts_from_answer(7, refused, [0, 0], "").is_err());
}

/// The kernel fills the times before the path,
/// so an object whose path it cannot find still counts.
#[test]
fn an_object_without_a_path_keeps_its_change_time() {
    let answered = Err(std::io::Error::from_raw_os_error(libc::ENOENT));
    let found = facts_from_answer(7, answered, [1_001, 3], "junk").expect("answered");
    let facts = found.expect("an object");
    assert_eq!(facts.changed_at, (1_001, 3));
    assert_eq!(facts.path, Vec::<u8>::new());
}

#[test]
fn only_the_records_of_objects_in_use_become_ranges() {
    let mut bytes: Vec<u8> = Vec::new();
    for field in [2_u64, 32, 63, 4, 64, 95, 2, 128, 128] {
        bytes.extend_from_slice(&field.to_ne_bytes());
    }
    assert_eq!(ranges_in_use(&bytes), Ok(vec![(32, 63), (128, 128)]));
    assert!(ranges_in_use(&bytes[..30]).is_err());
}
