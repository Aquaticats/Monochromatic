# How many copied Cargo build folders a new worktree uses, 2026-12-31

**Written by Claude**.
Unapproved and non-final.
No owner acceptance,
edit or rejection yet.
This is a read-only measurement:
no program was changed.

## Answer

The service evidence log `build-folder-copies-of-2026-12-31.txt`
(given with this task) has 309 `ended` lines,
from 00:06:56 to 17:22:32 on 2026-12-31.
They record 7,020 published crate build folders and 14,645,770 copied files.

- 271 of the 309 worktrees no longer existed at 2026-12-31T18:13:25-05:00.
  Their 6,133 published copies have no folder left,
  so their later use is unknown.
- 38 worktrees remained.
  Their log lines record 887 published copies and 21 kept folders.
  A kept folder already existed before the fill
  (`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_filling.rs:299`).
- 865 of the 887 published copies were still found on disk.
  92 of those 865 (10.6%) show Cargo writes after the copy ended.
  22 of the 887 were no longer found,
  so they are not counted as used or unused.
- 24 of the 38 worktrees used at least one copied folder afterwards.
  26 of the 38 had any Cargo evidence at all.
- After the copy ended,
  Cargo created 121 more build folders,
  and all 121 contain `debug/incremental`.
  The 21 kept folders already existed before the fill.
- The found kept folders equal the log fields:
  21 found kept folders equal the 21 `kept` entries of the 38 worktrees.

## How a worktree crate maps to a build folder

The host Cargo config sets `build-dir = "/home/user/.cargo/build/{workspace-path-hash}"`
(`/home/user/.cargo/config.toml:10`).
Cargo fills `{workspace-path-hash}` from `short_hash(canonicalize(manifest))`,
the little-endian hexadecimal bytes of the stable SipHash of the path
(`doc/decision/cargo-build-dir-host-cache.md:27`,
`package/cargo-shadow/cli/src/lean_cargo_folder.rs:123`).
The first two digits name the shard folder and the other 14 name the folder inside it.
A probe reproduced the key for all 1,519 files in `~/.local/state/cargo-shadow/lean-cargo-folder-workspaces`,
each file named by its key and holding a workspace manifest path on its first line.

For each of the 38 existing worktrees,
the tracked manifests were listed as the service lists them
(`package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/the_git_facts_a_package_repair_is_given.rs:164`):

- `git -C <worktree> ls-files -z --full-name -- '*Cargo.toml'`

Only existing regular `Cargo.toml` files were used.
Each was hashed,
then its named folder and named files were read with `stat`.
No directory walk and no `du` ran over `~/.cargo/build`.

## Sign of use and its two controls

The log defines `worked_ms` from the start of the fill loop to the end
(`package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_prewarm_job_fill.rs:225`),
and `waited_ms` from the record's creation to that start (`:169`).
So the add ended at `at_ms - waited_ms - worked_ms`,
and the fill started at `at_ms - worked_ms`.
A folder was taken as copied only when its `stat -c %w` birth time fell between those two times;
this found 865 of the 887 published folders and all 21 kept folders.

A copied folder was taken as used after the copy when one named path inside it
had a modification time later than the log's `at_ms` (the copy's end):
`.rustc_info.json`,
`debug`,
`debug/build`,
`debug/deps`,
`debug/incremental`,
`debug/.fingerprint`,
`debug/.cargo-lock`,
the same paths under `release`,
and the same under `aarch64-linux-android/debug` and `x86_64-unknown-linux-gnu/debug`.
Cargo writes these on a build;
the clone leaves out `incremental` and local package folders
(`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_what_the_clone_leaves_out.rs:167`,
`:182`).
One copied folder had `debug/incremental` but no file newer than `at_ms`,
so it was not counted as used;
the sign is the newer file,
not the directory's existence.

Controls:

- Compiled-in case:
  `feat-chromapm-cli-run-a-program-built-from-the-checkout`,
  copy ended 14:28:01:
  23 of its 24 found copied folders have a named file newer than `at_ms`.
  Its worktree `.cache/cargo-shadow/verified` has mtime 16:24:42
  and `package/chromapm/cli/target/debug` has mtime 17:04:59,
  both later than the copy.
- Untouched case:
  `red-checkout-of-the-test-commit`,
  0 of its 25 copied folders has a newer file,
  and its worktree has neither `.cache/cargo-shadow` nor `package/chromapm/cli/target`.

## First Cargo run and one crate's copy time

For the 26 worktrees with Cargo evidence,
the first Cargo time was the earliest newer named-file time in a used copied folder,
or the birth time of a kept or new folder that holds `debug/incremental`:

- After the add ended:
  median 1,562.2 s (26.0 min),
  range 38.4 s to 5,111.7 s,
  count 26.
- Against the copy end:
  median 1,368.9 s later,
  23 worktrees after the copy end and 3 before it,
  range 4,582.7 s before to 5,085.9 s after.
  The three before it waited 2,215.5 s to 4,641.6 s for the copy.

The log has only totals per worktree,
not per-folder copy times.
One crate's file share is therefore `entries / published`:
median 2,363.8 files per published folder across the 309 lines,
range 264.0 to 3,323.7,
and 14,645,770 / 7,020 = 2,086.3 files per copy overall.
Its time share,
`worked_ms / published`,
has median 762.0 ms per crate,
range 172.6 ms to 49,119.0 ms.
The largest was 16:10:34,
22 published folders and `worked_ms` 1,080,619.
In the six lines from 17:01:18 to 17:22:32,
one crate's share was 6.5 s to 27.9 s against 163.3 s to 654.3 s for the whole copy.

## Worktrees removed since the copy

The retained service log covers 17:20:02 to 17:43:43 and is 1,911 lines.
It names removal handovers at 17:20:55.472 and 17:29:55.680 for six worktrees
(`type-imports-start-no-other-job`,
`pi-player-aac-decoder-is-a-package-of-ours`,
`fix-browser-selector-its-tests-hold-on-arm64`,
`feat-git-policy-cli-refuse-a-throwaway-home-on-a-real-repository`,
`pi-player-explains-matroska-and-mp4-boxes`,
`install-only-what-this-machine-can-run`).
All six still existed at 18:13:25,
so these lines do not give removal ages.
At 17:20:55 their ages since copy end were 2,966.3 s to 18,711.8 s (49.4 min to 5.2 h);
`docs-decision-bun-for-now-with-the-owners-example` was left in place at 47,290.2 s (13.1 h).
One subvolume delete failed at 17:21:53.715 for `install-only-what-this-machine-can-run`.
No line in this log names any of the 271 absent worktrees,
so their removal times and the age at which they were removed are not known from it.

## What was not found out

- Whether any of the 271 absent worktrees used their 6,133 copies.
- Whether the 22 missing copied folders of the 38 present worktrees were used before they disappeared;
  the cause of their absence was not measured.
- A per-folder copy time;
  the figures above are shares of each log line's totals.
- Cargo use in a profile or target folder outside the named paths listed above.
- The first Cargo command's start time;
  the time above is the earliest Cargo write seen.
