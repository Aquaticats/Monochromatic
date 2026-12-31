# monochromatic-starting-and-watching-programs

Starts another program with its output kept in files,
passes signals to it,
tells which programs are running and since when and which hold a file open,
ends a program that shows no sign of work,
and starts a server that keeps running after the command that needed it has ended.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it:
the four libraries round 11 lifts are registered together by the round after the last lift
(`doc/planning/cli-git-source-layout-target-tree.md`,
"Which libraries are lifted").

## When the operating system refuses a start

The retry budget counts whole requested pauses.
The clock starts on the first refusal.
If the next pause would exceed the budget,
the error gives the refusal count and separates the elapsed time from the sum of requested pauses.
Scheduling and the attempts themselves can change the observed interval.
A command that starts immediately needs no clock read for this report.

## What it holds

One folder for each thing a caller asks this library:

- `src/starting_programs_catching_signals_and_keeping_their_output/`:
  starts children,
  relays signals
  and keeps their output in files.
- `src/watching_a_started_program_until_it_stops_making_progress/`:
  watches a child
  and ends it when it shows no sign of work.
- `src/which_programs_are_running_and_since_when/`:
  process facts:
  birth identity,
  start time,
  tree,
  users of a file,
  and network connections.
- `src/a_start_that_is_tried_again_and_output_that_outlives_the_command/`:
  starts a child again when the kernel refuses it for lack of processes,
  and keeps what a child writes in two anonymous files,
  so that output outlives the command that started the child.
- `src/holding_a_child_waiting_for_it_and_reading_an_open_file_through_it/`:
  holds the child a caller owns,
  awaited on the runtime through a descriptor that names it,
  waits for a child at a ceiling,
  and reads the file an open descriptor refers to.
- `src/reaping_a_step_that_a_kill_signal_did_not_end/`:
  waits for a step whose ceiling's kill signal did not end it,
  reaps it there,
  and says once that the kernel has not released it.
- `src/the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets/`:
  holds the processes below one process,
  the device number and the inode number of the file an open descriptor refers to,
  and the connected sockets of this machine with the bytes each moved.
- `src/the_watch_a_caller_starts_and_the_runs_that_use_it/`:
  holds the watch a caller starts,
  which prints a notice while a wait lasts,
  and the two one-shot runs of a whole step that use it.
- `src/naming_a_signal_from_its_number/`:
  names a signal from its number,
  the way Node's child process reports `signalCode`.
- `src/starting_a_background_server_apart_from_the_command_that_needs_it/`:
  starts a server that keeps running after the command that needed it has ended.
  A caller fills in the program,
  its arguments,
  the file its output goes to
  and,
  when it knows of one,
  the client program of a service manager.
  `start_as_a_process_of_its_own` starts the server as a process of its own.
  `manager_that_answers` hands back the named manager only when it answers within `PROBE_WAIT`,
  and `start_through_the_manager` then starts the server as something that manager looks after.
  Neither of these waits for the server to be ready.
  `start_and_wait_until_it_answers` puts the two starts in order and waits:
  through the manager where one answers,
  and plainly in every other case,
  with no message.
  A caller hands it the wait
  and a value of its own with the two methods of `ServerTheCallerKnows`:
  one says whether the server answers,
  and one ends a server started through the manager that never did.
  The server must refuse to be a second one,
  as binding one address does,
  because a start through the manager can come up after the plain start was made.
  [Its controls](src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_that_waits_until_the_server_answers_tests.rs)
  hold a caller with no manager and nothing to end,
  whose server answers once a connection is accepted.

## What it does not do

It starts no program by itself and writes no line to a terminal:
a caller hands it what to start and where the output goes,
and reads the log lines it says through `tracing`,
whose output layer the program that links it installs.

## Standing alone

The crate builds,
lints
and tests from its own folder,
with its own `Cargo.toml` and `Cargo.lock`,
and names the crates it uses as path dependencies pinned to one version.
Its own `BUILD` file holds the same targets as its siblings.

Unapproved and non-final:
what this page says was checked when the crate was lifted out of the program
(round 11 of the crate split),
and only the project's owner declares the split finished.
