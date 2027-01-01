//! What:
//!  The clause a stop prints once the removal knows the clone has left its slot,
//!  and which stops keep their own words instead.
//! Why:
//!  The five stops that say what refused and nothing of the slot are raised both before
//!  and after the unmount,
//!  so the clause is added here where the removal knows the clone left its slot,
//!  and a stop already carrying the clause is left as it stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const afterTheUnmount = (stop, slot) => stop;
//! ```

use super::removal_stop::RemovalStop;

impl RemovalStop {
    /// What:
    ///  The stop with the sentence that says this removal had already unmounted the clone,
    ///  where the stop is one of the five whose own words say nothing of the slot,
    ///  and the stop itself everywhere else.
    /// Why:
    ///  The five are raised both before the unmount and after it,
    ///  so the clause cannot stand in their own sentences:
    ///  it is added where the removal knows the clone left its slot,
    ///  and a stop raised before the unmount keeps the words it had.
    ///  A stop already carrying the clause is left as it stands,
    ///  so two callers that wrap one stop do not say it twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const afterTheUnmount = (stop, slot) =>
    ///   [DoesNotAnswer, IdentityDiffers, NoRunNonce, NoOwnerIdentity, ASnapshotIsNotTheRecordedOne]
    ///     .includes(stop.kind) ? { kind: 'the-clone-is-unmounted-before-this-stop', slot, then: stop } : stop;
    /// ```
    pub(super) fn after_the_unmount(
        self,
        slot: &str,
    ) -> RemovalStop {
        // What: whether this stop is one of the five whose sentence says what refused and nothing of the slot.
        // Why:  `matches!` reads the kind without moving the value, so the stop can be carried inside the wrapper
        //  that answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const withoutTheSlot = ['DoesNotAnswer', 'IdentityDiffers', 'NoRunNonce', 'NoOwnerIdentity', 'ASnapshotIsNotTheRecordedOne'].includes(stop.kind);
        // ```
        let without_the_slot: bool = matches!(
            &self,
            RemovalStop::DoesNotAnswer { .. }
                | RemovalStop::IdentityDiffers { .. }
                | RemovalStop::NoRunNonce { .. }
                | RemovalStop::NoOwnerIdentity { .. }
                | RemovalStop::ASnapshotIsNotTheRecordedOne { .. }
        );
        if !without_the_slot {
            return self;
        }
        return RemovalStop::TheCloneIsUnmountedBeforeThisStop {
            slot: String::from(slot),
            then: Box::new(self),
        };
    }
}
