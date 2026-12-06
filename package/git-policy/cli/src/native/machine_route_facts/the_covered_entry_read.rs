//! What:
//!  The checkout's covered entry as this machine answers it:
//!  one read of the entry at the checkout path and of the folder above it,
//!  the account that folder is on,
//!  and the two of them as the facts the boot protection's check judges.
//! Why:
//!  `doctor`'s `boot-protection` line answered `unknown` on every machine,
//!  because the gather handed the check a constant instead of a reading,
//!  and the line the records promise a person is the underlay entry's own
//!  verdict (`package/git-policy/cli/SPEC.md`,
//!  "The ZFS route's checks";
//!  `doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
//!  "Protect the covered entry").
//!  The read and the verdict are the boot's own:
//!  `checkout_underlay_entry` reads the entry with two `statx(2)` calls and
//!  compares it with the account its parent folder is on,
//!  so the report and the gate a boot takes say one thing.
//!  The account is the folder above the checkout's,
//!  because the design's measured condition is that the entry is that
//!  account's and every folder above it is one the account cannot write
//!  (`SPEC.md`,
//!  "The checkout's covered entry verified before the first attach").
//!  This process's own account is the wrong question:
//!  `doctor` reports a machine it did not necessarily start on,
//!  and a run as root would report a correctly owned entry as another
//!  account's.
//!  Nothing here writes anything,
//!  and nothing here needs root:
//!  two `statx(2)` calls and one folder's owner are all the read takes,
//!  and it opens no file,
//!  asks the pool nothing and opens no `/dev/zfs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theCoveredEntryRead({ checkout, entry, account: theRequiredOwner(checkout), unread });
//! ```

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_covered_entry_read_tests.rs"]
mod tests;
