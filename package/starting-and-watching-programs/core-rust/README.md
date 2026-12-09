# monochromatic-starting-and-watching-programs

Starts another program with its output kept in files, passes signals to it, tells which programs are running and since when and which hold a file open, and ends a program that shows no sign of work.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it:
the four libraries round 11 lifts are registered together by the round after the last lift
(`doc/planning/cli-git-source-layout-target-tree.md`,
"Which libraries are lifted").

## What it holds

Three folders, one for each thing a caller asks this library:

- `src/starting_programs_catching_signals_and_keeping_their_output/`:
  a child started with the standard library and awaited through a pidfd,
  the pipes its two streams are read through,
  the output kept in anonymous files,
  and the signals a caller relays to it.
- `src/watching_a_started_program_until_it_stops_making_progress/`:
  a watcher task that looks at a started program and the programs it started,
  the clock marks that say when it last showed work,
  the stop that ends it after a grace,
  and the watch's step bounds and their words.
- `src/which_programs_are_running_and_since_when/`:
  a process's birth identity and start time,
  the tree of processes below it,
  the processes using a file or a folder,
  the network connections it holds,
  and the parsers that read a lock holder scan's answer.

## What it does not do

It starts no program by itself and writes no line to a terminal:
a caller hands it what to start and where the output goes,
and reads the log lines it says through `tracing`,
whose output layer the program that links it installs.

## Standing alone

The crate builds, lints and tests from its own folder,
with its own `Cargo.toml` and `Cargo.lock`,
and names the crates it uses as path dependencies pinned to one version.
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
is the program's guide;
this crate follows the same rules,
and its own `mise.toml` holds the same tasks as its siblings.

Unapproved and non-final:
what this page says was checked when the crate was lifted out of the Git wrapper
(round 11 of the crate split),
and only the project's owner declares the split finished.
