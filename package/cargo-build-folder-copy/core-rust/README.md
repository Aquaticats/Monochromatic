# monochromatic-cargo-build-folder-copy

Copies one Cargo workspace's build folder from a source checkout into a destination,
cleans the destination's own crates out of the copy,
and publishes the copy under the destination's build-folder name.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it:
the owner registers the open libraries together,
after the last lift
(`doc/planning/cli-git-source-layout-target-tree.md`,
"Which libraries are lifted").

Unapproved and non-final:
this crate was moved out of `fix-packages-after-copying-a-folder` on 2026-12-31,
its door and its two-fillings control were added then,
and the owner's review of that change is open.

## What it holds

One folder,
`src/copying_a_build_folder/`,
holding the door and the steps it runs:

- `the_crate_door.rs`:
  `copy_build_folder`,
  the one function a caller uses,
  from the package's manifest facts in the source checkout and in the destination.
- `build_folder_filling.rs`,
  `the_names_a_filling_works_in.rs`,
  `staged_state.rs` and `what_a_filling_answers.rs`:
  the clone,
  the clean,
  the publish by a rename that never replaces,
  the staging names and the marker that proves them this job's,
  and what the filling answers.
- `what_the_clone_leaves_out.rs`,
  `newest_unit_folders.rs`,
  `unit_fingerprint.rs` and `packages_in_the_lock.rs`:
  what the clone leaves out:
  `incremental` folders,
  local package folders,
  older unusable units and packages the lock dropped.
- `tree_clone*.rs`:
  the walk,
  the threaded placing,
  the modes and times,
  the CMake cache removal and the open-file share.
- `clean_arguments.rs`,
  `cargo_lock*.rs`,
  `shell_quotes.rs` and `what_pwsh_reads_differently_and_the_note_about_it.rs`:
  the `cargo clean --locked` arguments,
  the command a person runs instead,
  the lock bytes kept across a clean and the checked-out lock put back without replacing a file nobody kept,
  and the quoting of a printed command.

## What a caller hands it

The door takes the manifest facts of one package in the source checkout and of the same package in the destination:
the source build directory,
the destination workspace root,
the destination build directory,
the workspace's member names and the staging path the add may have made.
It answers whether the folder was filled,
was already there,
had nothing to copy,
or failed and why.

The crate names no process runner of the wrapper:
the caller hands its own synchronous `RunTool` in `Fill`,
the way it hands its exclusive write,
its path encoder and its one-file copy.
The crate names no tokio dependency.
Its synchronous clone enters the process runtime through the job-budget library,
and `clone_tree_awaiting` awaits the clone on the caller's runtime.
The clone holds a place slow work may take,
so one place of the process's bound stays free for the work a person waits for.
A wrapper that pauses a filling while a removal waits does that check in its own loop before each entry.

## Two fillings of one folder run together

Two builds of one package may start at the same moment.
Today both fillings take the same staging name,
the same target directory name and the same marker beside the destination:
the second filling finds the first filling's marker,
removes the staging copy and target directory under those names,
and reuses them.
Both can therefore clone or clean into the same staging directory,
and a loser removes a staging copy the other is still using,
so either filling can report a failed clone or clean;
nothing either removes is outside those names or the marker it proves its own.
Publishing is one rename that never replaces:
at most one filling publishes the destination,
the other answers `AlreadyThere` or reports its failure,
and the destination holds one complete copy and never a part-written one.
`two_fillings_of_one_folder_leave_one_published_copy` in
`src/copying_a_build_folder/the_crate_door_tests.rs` runs two fillings together and checks those results.

## Tests

Each sidecar stands beside its subject and is declared by it behind `#[cfg(test)]`,
so a release build compiles none of them.
The controls use the test-folders library for disposable folders and fixture children.

## Speed test

No speed test of this crate stands:
its own cost is the caller's,
and its controls count entries and bytes rather than time.
