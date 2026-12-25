//! What:
//!  The two questions about one snapshot of a clone that say whether anything in it changed,
//!  and the shape of an answer.
//! Why:
//!  The judgement asks them,
//!  and the pool or a control's stand-in answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface ObjectsOfTheClone { rangesRewritten(): [bigint, bigint][]; factsOf(object: bigint): ObjectFacts | undefined; }
//! ```

/// Import the type of a change time.
/// What:
///  `ChangeTime` is seconds and nanoseconds since 1970.
/// Why:
///  An object's answer carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChangeTime } from './add_proof_watching_every_folder';
/// ```
use super::add_proof_watching_every_folder::ChangeTime;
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
