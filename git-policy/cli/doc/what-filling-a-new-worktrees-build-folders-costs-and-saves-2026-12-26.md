# What filling a new worktree's build folders costs and saves, 2026-12-26

**Written by Claude**.
Unapproved and non-final.
Read-only analysis of the wrapper's records on this computer.
No worktree,
build,
guest,
load,
pool change or change to another process's environment was made for this page.
This page records measurements;
no decision rests on it.

## The change and the two samples

Commit `0ba247232c3` landed on `main` at `2026-12-24T21:19:36-05:00` (`2026-12-25T02:19:36Z`)
and was installed with `0.6.1-alpha.143` at `2026-12-25T00:38-05:00` (`2026-12-25T05:38Z`).
It makes a filling of a new worktree's build folders leave out,
before cloning them,
each `incremental` folder of a profile and each `<profile>/build/<package>` folder of a local package
(`doc/decision/cargo-build-dir-host-cache.md`,
"Amendment 2026-12-24:
a filling leaves out what a new worktree cannot use").
The prior release `0.6.1-alpha.142` is the before sample.
Its adds run from `2026-12-24T21:20:49Z` to `2026-12-25T05:40:47Z`.
The after sample runs from the first `0.6.1-alpha.143` add at `2026-12-25T05:41:12Z` to `2026-12-26T10:26:00Z`,
covering releases `0.6.1-alpha.143` to `0.6.1-alpha.146`.
The cutoff between the samples is `2026-12-25T05:41:00Z`.

The records read were these:

- `.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl`
  and its numbered generations in the main checkout's Git directory.
  The fields are described under "Timing logs" in `package/git-policy/cli/SPEC.md`.
  `work.cargoPrewarmHandOver.ms` is measured around `hand_the_filling_over`
  in `package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_cargo_hand_over.rs`.
- `.git/monochromatic-git-policy-cli/work/done/prewarm-*` in the same Git directory.
  Each is a queued prewarm record:
  its `created` stamp is when the add queued the filling,
  and its `parent` is the JSON list of workspaces handed over.
  A record is removed from `claimed` and moved into `done` by one rename
  (`package/git-policy/cli/src/a_hidden_copy_of_git_data_for_preparing_commits/keeping_the_queue_of_work_a_landed_commit_leaves/work_item_settling.rs`,
  `settle`),
  so the done file's change time is the settlement time.
- `.git/monochromatic-git-policy-cli-commit-timing.jsonl`
  and its numbered generations.
  `landing.index.beforeLock` is `index_before_lock_ms`
  (`package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/service_timing_answered_line.rs`,
  which writes the field from `answered.landing.index.before_lock`).
- The unit `watch-rounds-6360.service` and the output its start line in the user journal names.

## Build folders, files and bytes

Before the install,
the `0.6.1-alpha.142` adds wrote 154 prewarm records with 870 build folders handed to the filling,
a median of 6 per record and a range of 4 to 8.
Every one had a source directory in `from`,
so every one asked the service to clone it.
In the after sample,
the adds wrote 340 prewarm records with 4,320 build folders handed to the filling,
a median of 7 per record and a range of 1 to 48.
Every one had a source directory in `from`.
`0.6.1-alpha.143` alone wrote 65 records with 517 build folders.

Those numbers count build folders handed to the filling,
not published ones.
The `done` record keeps the request and no verdict,
and the service's own diagnostic line with the published,
kept and failed counts is a debug line
(`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job.rs`,
`prewarm_awaiting_with`),
not recorded in the timing record or the work item.
The records therefore cannot say how many of the 870 and 4,320 build folders were filled,
how many were kept because a build got there first,
or how many failed.

The records also hold no file or byte count for a filling.
The clone returns `Cloned { made, left_out }`
(`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_tree_clone.rs`),
and the filling binds that value as `made` and checks only whether it is an error
(`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_filling.rs`).
The count of entries made is discarded,
and the copy function returns no byte sum.
The fields that would answer it are `filesCloned` and `bytesCloned` on each prewarm entry or its outcome,
and neither exists.
So the records cannot say whether the filter reduced copied files or bytes at all.

## Waiting for the filling

Nobody waits for the filling.
The add writes the prewarm record and wakes the commit service,
and the service fills the build folders after the add returns
(`package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_prewarm.rs`).

The add's wait for that hand-over is `work.cargoPrewarmHandOver.ms`.
In the `0.6.1-alpha.142` sample:
165 adds,
median 2.832 ms,
interquartile range 1.369 to 7.438 ms,
highest 382.527 ms.
In the after sample:
386 adds,
median 4.105 ms,
interquartile range 1.177 to 16.319 ms,
highest 535.93 ms.
In `0.6.1-alpha.143` alone:
81 adds,
median 11.322 ms,
interquartile range 2.631 to 31.529 ms,
highest 535.93 ms.
That is the time to write the record and wake the service,
not the time to fill anything.

The timing record holds no filling duration,
because the add has returned before the service starts the filling.
The work item's `created` stamp and the done file's change time give the queue-to-settlement time,
which includes waiting in the service queue and other work:
before the install,
154 records,
median 390.2 s,
interquartile range 72.4 to 2,211.6 s;
after the install,
340 records,
median 388.5 s,
interquartile range 86.4 to 3,001.8 s;
in `0.6.1-alpha.143` alone,
65 records,
median 4,757.6 s,
interquartile range 2,992.1 to 5,503.1 s.
That is an upper bound on the filling and not its duration.

## `index_before_lock_ms` before and after

The commit timing records give `landing.index.beforeLock` for landed commits.
Before the install,
in `0.6.1-alpha.142`:
1,473 landed commits,
median 523 ms,
interquartile range 261 to 1,811 ms,
minimum 94 ms,
maximum 169,633 ms.
After the install,
in `0.6.1-alpha.143` to `0.6.1-alpha.146`:
4,872 landed commits,
median 1,754 ms,
interquartile range 268 to 7,642 ms,
minimum 63 ms,
maximum 398,391 ms.

The per-release medians and interquartile ranges are:

- `0.6.1-alpha.143`:
  944 commits,
  median 3,759.5 ms,
  interquartile range 785 to 7,231 ms.
- `0.6.1-alpha.144`:
  2,203 commits,
  median 4,125 ms,
  interquartile range 756 to 12,467 ms.
- `0.6.1-alpha.145`:
  384 commits,
  median 503 ms,
  interquartile range 201 to 3,087 ms.
- `0.6.1-alpha.146`:
  1,341 commits,
  median 226 ms,
  interquartile range 145 to 1,314 ms.

The filling does not touch `index_before_lock_ms`.
That figure is the stat refresh of the real index made in the landing path before the lock is taken
(`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_batch_body.rs`,
where `the.timing.index.before_lock` is added).
The filling runs as a separate handler of the same service,
walks and clones Cargo build directories and staging copies,
and runs `cargo clean` in the staging copy
(`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_filling.rs`).
It starts no Git command on the repository index and reads or writes no entry of the real index.
The medians fall again in `0.6.1-alpha.145` and `0.6.1-alpha.146`
while the filtered filling still runs,
so the movement in this figure is not the filling's code path.

## How often the source build folder was stale

Neither the records nor `cargo-shadow`'s own reports say how often the source build folder was stale,
which is when its `Cargo.lock`,
a manifest or a build profile changed after that folder was last built,
so that the first build compiles nearly everything anyway.
The add timing record carries no lock or profile hash and no build-folder compare.
The prewarm entry carries only `root`,
`from`,
`to` and `members`.
The done record carries no outcome.
`cargo-shadow`'s state records hold workspace manifests,
checkout paths and toolchain pins
(`package/cargo-shadow/cli/src/lean_cargo_folder.rs`,
`package/cargo-shadow/cli/src/lean_remembered_pins.rs`,
`package/cargo-shadow/cli/src/lean_remembered_workspaces.rs`),
and its lean run reports name folders it removed or left alone,
not whether a lock or profile changed since the source was built.

The one field that would answer it is `sourceBuildStale`,
a boolean on each prewarm entry that is true when the source workspace's `Cargo.lock`,
manifests or profile changed after the newest build record in the source build folder.
Until that field exists,
the frequency of stale sources is unknown.

## The write cycles of `watch-rounds-6360`

`watch-rounds-6360.service` is collected now:
`systemctl --user show watch-rounds-6360.service` answers `LoadState=not-found`.
The start line in the user journal names the script and the output file it redirects to.
That output holds 232 ZFS transaction-group rounds from 2026-12-25 14:20 to 23:25 local time.
Each round gives its sync time,
dirty,
read and written megabytes,
read and write counts,
clone-table differences and pool counters.
It names no add and no filling,
and it starts after the `0.6.1-alpha.143` install,
with no before-install window.
It therefore cannot attribute a write cycle to a filling or compare before and after,
and none of its numbers is used here.

## Judgement

The records cannot say whether the filling pays.
Its cost for a person is nothing,
because nobody waits for it.
What it is for is the first build in the new worktree,
which without it compiles everything,
and no record measures that build.
[The decision of 2026-12-24](../../../../doc/decision/cargo-build-dir-host-cache.md) that build folders stay filled stands;
nothing here speaks against it.

One number asks for work.
Half of the fillings were settled only 388.5 s or more after their add,
a quarter after 50 minutes or more.
A build that starts before that finds an empty folder,
and the filling then keeps away from it.
So how long a filling waits in the queue decides how often it helps at all.

## What the records cannot answer

- How many of the handed-over build folders were published,
  kept or failed:
  the done record has no verdict or outcome count.
- How many files and bytes were cloned or copied:
  no record stores them,
  and the clone's `made` count is discarded.
- How long the filling itself took:
  only the add's hand-over wait and the work item's queue-to-settlement time exist.
- How often the source build folder was stale:
  no record and no `cargo-shadow` report holds the lock or profile change since the source build,
  and `sourceBuildStale` is the one field that would.
- Whether the filter cut the bytes copied:
  no file or byte count exists before or after the install.
