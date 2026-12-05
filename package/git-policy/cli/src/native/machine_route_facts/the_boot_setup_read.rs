//! What:
//!  Every fact the boot setup's check reads of this machine,
//!  gathered from places and seams a control can hand its own:
//!  the five files this build's plan writes,
//!  each read at its install path,
//!  the key-loading unit the checkout dataset's own reply names,
//!  and every dataset whose mountpoint lies inside the checkout,
//!  with its `canmount` value.
//! Why:
//!  Plan step 19 installs the boot and shutdown units of the route.
//!  The owner's answer V7 asks `doctor` to print the whole setup,
//!  so the check compares this build's own text with the bytes that stand
//!  there and with the property the kernel answers
//!  (`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`,
//!  V1 to V9).
//!  `package/git-policy/cli/SPEC.md` names the boot setup among its checks:
//!  the one plan step 19 installs.
//!  A gate an older release or a hand edit wrote reads exactly like the one
//!  this build writes until the two are compared.
//!  That comparison is the answer the page's last steps promise a person.
//!  The plan is built here from the machine's own facts,
//!  so a gate for a machine with a key-loading unit is compared with the gate
//!  that machine's own boot could use.
//!  A path nobody could read stays unknown rather than passing:
//!  the check answers that itself.
//!  A list or a reply this file could not read answers the check's unknown.
//!  Nothing here writes anything,
//!  and nothing here opens `/dev/zfs` outside the pool seam:
//!  a control hands in a scripted pool and a fixture's places.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theBootSetupRead({ places, pool, layout, datasets, unread }); // { gate, others, keyUnit, nested }
//! ```

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_boot_setup_read_tests.rs"]
mod tests;
