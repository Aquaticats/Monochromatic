# A reused worktree path recompiles the workspace's own crates

Unapproved and non-final.
Written 2027-01-01T08:14:00-05:00.

A path used by an earlier worktree can be made again with source files older than the compiled units in the keyed
build folder that still stands for that path.
Cargo judges freshness by modification times,
so the earlier worktree's own crates could be taken as fresh although the source differs.
`src/copying_the_build_folder_clean.rs` now compares the birth or change time of the worktree's `.git` entry with the
modification time of the keyed folder's ledger,
and when the worktree is newer it takes the workspace's own member crates out of the folder before Cargo runs.

## The danger, measured with the locked nightly

A throwaway two-crate workspace was built at path P with nightly-2027-01-01,
its throwaway `HOME` and `CARGO_HOME` were under the run's scratch folder,
and `build.build-dir` pointed at a scratch base under the same hash template the shadow uses.
The program printed `one 1`.
Path P was removed and made again with source printing `two 2`,
and the new source files were dated 2000-01-01,
older than the build units.
`cargo run --offline` then printed:

- all files old:
  `Finished` and `one 1`.
- only the two `src` files old:
  `Finished` and `one 1`.
- only the manifests old,
  sources left current:
  `Compiling dep`,
  `Compiling app`,
  `Finished` and `two 2`.
- everything old except the root directory:
  `Finished` and `one 1`.

So the danger is real for a new worktree whose source files are older than the build units.

## What the check costs an ordinary build

`strace -c -f` traced one `cargo build --offline` start of the shadow against a workspace whose keyed folder and
ledger already stood and whose worktree entry was older than the ledger,
with a stand-in `cargo` on `PATH` that exited 0.
The same fixture was traced once with the binary before this change and once with the binary after it:

- before:
  344 system calls in total,
  of which 22 were `statx`,
  13 `newfstatat`,
  23 `openat` and 3 `execve`.
- after:
  354 system calls in total,
  of which 32 were `statx`,
  13 `newfstatat`,
  23 `openat` and 3 `execve`.

The check adds 10 `statx` calls:
the walk to the nearest `.git` entry,
the entry itself and the ledger.
It adds no `execve`,
`openat` or `newfstatat` call,
and starts no Cargo before the user's command.
Both "before" readings gave 344 system calls and 22 `statx` calls.

## The controls

`tests/build_folder_from_main_checkout.rs` holds four controls:

- `a_reused_path_with_older_sources_compiles_the_worktrees_own_crate_again` builds a real worktree,
  replaces it at the same path with new source dated 2000-01-01,
  and requires `Compiling app`,
  no `Compiling shared-dep`,
  and a run printing `8`.
- `two_builds_starting_together_at_a_reused_path_both_leave_the_new_source` starts two real builds at once there.
- `a_killed_clean_is_done_again_by_the_next_build_and_an_ordinary_build_starts_no_cargo_early` kills a build while
  its clean is held,
  requires the next build to clean again,
  and requires an ordinary build afterwards to log only its own `build` call.
- `two_builds_starting_together_wait_for_one_clean_and_both_build` holds the first clean at a gate and requires the
  second build to wait on the claim and the folder to be cleaned once.
