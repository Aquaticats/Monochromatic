# A reused worktree path recompiles the workspace's own crates

Unapproved and non-final.
Written 2027-01-01T08:14:00-05:00.
Updated 2027-01-01T08:35:00-05:00.

A path used by an earlier worktree can be made again with source files older than the compiled units in the keyed
build folder that still stands for that path.
Cargo judges freshness by modification times,
so the earlier worktree's own crates could be taken as fresh although the source differs.
`src/copying_the_build_folder_clean.rs` compares the worktree's entry with the modification time of the keyed folder's
ledger,
and when the worktree is newer it takes the workspace's own member crates out of the folder before Cargo runs.

The worktree's entry is the nearest `.git` entry,
or the package's own folder when no repository holds it.
A folder entry is an ordinary repository's `.git` directory or a package outside any repository.
It is judged by its birth time alone.
Its change time moves with every commit,
fetch or file made in it,
so it is never read for a folder.
Where the file system tells no birth time,
an ordinary repository is left as before and cleans nothing.
A `.git` file in a linked worktree or a submodule is judged by its birth or change time,
because the file stands still.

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

## A clean that cannot finish

When the clean cannot finish,
the keyed folder is not used.
`src/copying_the_build_folder_clean.rs` moves it into `<base>/.cargo-shadow-trash` through the package's
`lean_removal::claim_into_trash`,
which renames it atomically with its identity recorded in the trash name.
Cargo starts with no old units,
the existing lean cleanup deletes the claim later,
and a kill during the deletion leaves only a claim in the trash.
If even that rename fails,
cargo-shadow prints the folder's path,
the `rm -rf` command that removes it by hand and what exit status 1 means,
and stops before starting Cargo.

## What the check costs an ordinary build

`strace -c -f` traced one `cargo build --offline` start of the shadow against a workspace whose keyed folder and
ledger already stood,
with a stand-in `cargo` on `PATH` that exited 0.
The same fixture was traced with the binary before this change and with the binary after it,
in an ordinary repository whose `.git` is a folder.

- workspace at the repository root:
  before 344 system calls with 22 `statx`,
  after 347 system calls with 25 `statx`.
- workspace in `package/cat/app` below the repository root:
  before 350 system calls with 25 `statx`,
  after 356 system calls with 31 `statx`.

The check adds three `statx` calls at the repository root:
the `.git` entry,
the ledger and one ancestor check.
It adds six in the package three folders down:
four ancestor checks,
the `.git` entry and the ledger.
It adds no `openat`,
`newfstatat` or `execve` call,
and starts no Cargo before the user's command.

## The controls

`tests/build_folder_from_main_checkout.rs` holds these controls:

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
- `an_ordinary_repository_build_after_a_git_change_cleans_nothing_and_compiles_nothing` makes a file and removes it
  in `.git` of an ordinary repository between two real builds,
  and requires the second build to compile nothing.
- `a_package_outside_any_repository_cleans_nothing_after_a_file_in_its_folder_changes` makes and removes a file in a
  package folder with no repository above it,
  and requires the second build to log only its own `build` call.
- `a_clean_that_cannot_finish_drops_the_keyed_folder_and_builds_the_new_source` makes the stand-in Cargo fail the clean,
  runs real Cargo for the build,
  and requires the program to print the new source and an old folder to stand in the trash.
- `a_build_stops_when_the_folder_that_failed_its_clean_cannot_be_taken_away` blocks the trash with a file,
  makes the clean fail,
  and requires exit status 1,
  the folder named,
  the command that helps,
  and no build run.
