//! What:
//!  Whether anything in a clone changed since it was made,
//!  asked of the objects the pool rewrote since the clone's origin snapshot.
//! Why:
//!  Every change of a file or folder rewrites the block that holds its object,
//!  and moves its change time.
//!  An object the pool did not rewrite still has the change time it had at the snapshot,
//!  which is older than the clone.
//!  So the change times of the rewritten objects answer what the walk of every entry answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { changed, asked } = whatTheObjectsSay(LiveObjects.ofTheClone(clone, origin), madeAt);
//! ```

/// Import the live answers.
/// What:
///  `LiveObjects` asks the kernel's ZFS device.
/// Why:
///  A settle asks the pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LiveObjects } from './add_proof_asking_the_pool_which_objects_changed';
/// ```
use super::add_proof_asking_the_pool_which_objects_changed::LiveObjects;
/// Import the type of a change time.
/// What:
///  `ChangeTime` is seconds and nanoseconds since 1970.
/// Why:
///  The walk and this question compare the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChangeTime } from './add_proof_watching_every_folder';
/// ```
use super::add_proof_watching_every_folder::ChangeTime;
/// Import the one read of a test's switch.
/// What:
///  `test_only_switches::value` reads a variable in a build for tests and nothing in a release.
/// Why:
///  A guest control runs as root,
///  which the pool never refuses,
///  and has to reach the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { testOnlySwitches } from './test_only_switches';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches;

/// The switch a guest control sets so that the pool is not asked and the walk answers.
const NO_OBJECT_LIST_SWITCH: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_ASKS_NO_OBJECT_LIST";

/// What the pool says one object is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ObjectFacts {
    /// When the object's content or facts last changed.
    pub(super) changed_at: ChangeTime,
    /// Its path below the clone root,
    /// starting with `/`,
    /// or empty when the pool cannot say one.
    pub(super) path: Vec<u8>,
}

/// What:
///  The two questions about one snapshot of a clone.
///  A trait is an interface.
/// Why:
///  A control answers them without a pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ObjectsOfTheClone {
///   rangesRewritten(): [bigint, bigint][];
///   factsOf(object: bigint): ObjectFacts | undefined;
/// }
/// ```
pub(super) trait ObjectsOfTheClone {
    /// Ranges of object numbers,
    /// both ends included,
    /// whose objects are in use in blocks rewritten since the origin snapshot.
    fn ranges_rewritten(&mut self) -> Result<Vec<(u64, u64)>, String>;

    /// The facts of one object,
    /// or nothing when the number names no file or folder.
    fn facts_of(
        &mut self,
        object: u64,
    ) -> Result<Option<ObjectFacts>, String>;
}

/// What the rewritten objects said.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct WhatTheObjectsSay {
    /// The path below the clone root of one object changed since the clone was made,
    /// empty for the root,
    /// or nothing when none changed.
    pub(super) changed: Option<Vec<u8>>,
    /// How many objects the pool was asked about.
    pub(super) asked: u64,
}

/// What:
///  Ask about the rewritten objects until one is as new as the clone.
/// Why:
///  One changed object is enough to keep the clone.
///
/// # Errors
/// A question the pool did not answer.
pub(super) fn what_the_objects_say(
    objects: &mut dyn ObjectsOfTheClone,
    since: ChangeTime,
) -> Result<WhatTheObjectsSay, String> {
    let mut asked: u64 = 0;
    for (first, last) in objects.ranges_rewritten()? {
        for object in first..=last {
            asked += 1;
            let Some(facts) = objects.facts_of(object)? else {
                continue;
            };
            if facts.changed_at < since {
                continue;
            }
            let below: &[u8] = facts
                .path
                .strip_prefix(b"/")
                .unwrap_or(facts.path.as_slice());
            let named: Vec<u8> = match facts.path.is_empty() {
                true => format!("object {object}").into_bytes(),
                false => below.to_vec(),
            };
            return Ok(WhatTheObjectsSay {
                changed: Some(named),
                asked,
            });
        }
    }
    return Ok(WhatTheObjectsSay {
        changed: None,
        asked,
    });
}

/// What:
///  [`what_the_objects_say`] of a snapshot taken now of one clone.
///  The snapshot is gone when this returns.
/// Why:
///  A settle asks once while the clone is mounted and once after its unmount.
///
/// # Errors
/// The sentence saying why the pool cannot answer,
/// so the walk has to.
pub(super) fn what_the_pool_says_changed(
    clone_dataset: &str,
    origin_snapshot: &str,
    since: ChangeTime,
) -> Result<WhatTheObjectsSay, String> {
    if test_only_switches::value(NO_OBJECT_LIST_SWITCH).is_some() {
        return Err(String::from("a test asked that the pool is not asked"));
    }
    let mut objects: LiveObjects = LiveObjects::of_the_clone(clone_dataset, origin_snapshot)?;
    return what_the_objects_say(&mut objects, since);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_no_object_changed_since_it_was_made_tests.rs"]
mod tests;
