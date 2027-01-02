# monochromatic-server-life

Starts a server that keeps running after the command that needed it has ended,
and waits until it answers.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it.

## What it holds

`src/starting_a_background_server_apart_from_the_command_that_needs_it/`:

Starts a server apart from the command that asks for it.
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

The library knows no program,
repository,
browser,
machine,
profile,
secret or unit name:
a caller hands in every word of its own.

## What comes here later

The connection package is being written beside this crate.
Once it stands,
the call that connects or starts the server (`connect_or_start`),
the call that serves until the server ends (`serve_until_end`),
and the idle end wait move here and use it.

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

Written by Claude and unapproved and non-final:
what this page says was checked when the folder moved here from `starting-and-watching-programs`
on 2027-01-01T22:25:49-05:00;
the Git program and the browser selector use it,
and only the project's owner declares the cut finished.
