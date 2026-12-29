//! What:
//!  What only an arm that removes a clone asks of the live fixture beside this file:
//!  the account its grants are written for,
//!  the add's own origin name,
//!  a command whose failure is an answer,
//!  the plans that stand,
//!  the tuples no removal may lose and a device with a hook between two requests.
//! Why:
//!  The doctor's guest arms build the same pool and repository in the test program of the built executable,
//!  and use none of this,
//!  so it stands apart and that program compiles nothing it never calls.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const before = fixture.protectedGuids(); remove(); expect(fixture.planEntries()).toBe(0);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_live_fixtures::{
    A_HARNESSES_COMMAND_DEADLINE,
    LivePoolFixture,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DeviceError,
    NvList,
};
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
};

/// The account the item-12 grant set is written for.
pub(crate) const ACCOUNT: &str = "ubuntu";

impl LivePoolFixture {
    /// What:
    ///  The same fixture whose checkout snapshots the add's own name,
    ///  which the origin cleanup record's grammar requires.
    /// Why:
    ///  The record is keyed by the snapshot's own name,
    ///  and an arm that measured the cleanup against a snapshot named `origin` would measure a
    ///  record the release refuses to write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fixture = fixture.withOriginName('git-worktree-clone-origin-2f2f…');
    /// ```
    pub(crate) fn with_origin_name(
        mut self,
        name: &str,
    ) -> LivePoolFixture {
        self.origin_name = String::from(name);
        return self;
    }

    /// One pool command whose answer is printed whole,
    /// whether it worked or not.
    pub(crate) fn ask(
        &self,
        program: &str,
        arguments: &[&str],
    ) -> String {
        let mut command: Command = Command::new(program);
        command.args(arguments).env("PATH", self.search_path());
        let output: Output = output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE)
            .unwrap_or_else(|error| {
                panic!(
                    "`{program} {}` could not start in the guest: {error}",
                    arguments.join(" ")
                )
            });
        return format!(
            "{}{}",
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        );
    }

    /// How many entries the removal's plan folder holds,
    /// which is zero before a removal writes one.
    pub(crate) fn plan_entries(&self) -> usize {
        let folder: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(
            self.common().as_path(),
        );
        return std::fs::read_dir(folder.as_path()).map_or(0, |entries| return entries.count());
    }

    /// What:
    ///  Every snapshot and bookmark tuple the checkout and the clone hold,
    ///  by GUID and creation transaction group,
    ///  sorted and without repeats.
    /// Why:
    ///  Promotion moves objects between the two datasets without changing their tuples,
    ///  so a set of tuples is what proves no protected object was lost,
    ///  where a set of names would read a move as a loss.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const guids = fixture.protectedGuids();
    /// ```
    pub(crate) fn protected_guids(&self) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        for dataset in [self.checkout(), self.clone()] {
            for kind in ["snapshot", "bookmark"] {
                let printed: String = self.ask(
                    "zfs",
                    &[
                        "list",
                        "-H",
                        "-p",
                        "-o",
                        "guid,createtxg",
                        "-r",
                        "-t",
                        kind,
                        dataset.as_str(),
                    ],
                );
                for line in printed.lines() {
                    if line.trim().is_empty() || line.contains("no datasets available") {
                        continue;
                    }
                    // A bookmark carries its source snapshot's tuple, so the kind is what tells the two apart:
                    // without it a bookmark and the snapshot it marks are one entry and a lost bookmark reads as a
                    // shape the control expects.
                    found.push(format!("{kind}:{}", line.trim()));
                }
            }
        }
        found.sort();
        found.dedup();
        return found;
    }
}

/// What:
///  A device that sends every request to the guest's own kernel,
///  and runs one hook after the first request returns,
///  so an arm can change the pool in the window between two requests.
/// Why:
///  The owed measurement's second half needs the mark set after the batch's request and before the head check,
///  which is the window the design's pause route reaches in a shipped build;
///  this round reaches it from the arm's own answer instead,
///  because the pause route is plan step 16's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const device = { calls: 0, destroySnaps: (pool, names) => { const a = live.destroySnaps(pool, names); if (++this.calls === 1) hook(); return a; } };
/// ```
pub(crate) struct HookedDevice<'a> {
    /// The guest's own device,
    /// which every request reaches.
    pub(crate) live: &'a dyn SnapshotDestroyDevice,
    /// What the arm does once the first request has returned.
    pub(crate) after_the_first: Box<dyn Fn() + 'a>,
    /// How many requests have reached the kernel.
    pub(crate) calls: std::cell::Cell<usize>,
}

impl SnapshotDestroyDevice for HookedDevice<'_> {
    fn destroy_snaps(
        &self,
        pool: &str,
        names: &[&str],
    ) -> Result<Option<NvList>, DeviceError> {
        let answer: Result<Option<NvList>, DeviceError> = self.live.destroy_snaps(pool, names);
        let seen: usize = self.calls.get();
        self.calls.set(seen + 1);
        if seen == 0 {
            (self.after_the_first)();
        }
        return answer;
    }
}
