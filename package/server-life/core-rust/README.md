# monochromatic-server-life

Starts a server that keeps running after the command that needed it has ended,
waits until it answers,
and serves its listener until the server ends idle,
is asked to stop,
or meets a client of another build.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0-alpha.1` and no release is registered for it.

## What it holds

`src/the_build_a_client_and_a_server_compare/`:

The one `Build` and the one way both halves send and read it:
protocol number and identity bytes,
a `build` message of three fields,
and an `answer` message of two fields saying `same` or `give-way`.
Both `connect_or_start` and `serve_until_end` use these codecs.

`src/connecting_to_or_starting_the_server/`:

Connects to a server of this build,
or starts it when no server answers,
within the caller's bound:

- `connect_or_start` connects bounded through the connection library,
sends the shared `Build` as the first message,
waits out a full server (answered `full`) and another build's giving way (answered `give-way`),
takes one starter claim on a kernel lock beside the server's log,
tries the manager then the plain start,
and names the log when a start ended or never answered within the bound;
- `ask_the_server_to_end` connects bounded,
sends the same three-field first message with `ask-to-end` beside the build,
and answers success only when the server answers `same` and begins its end;
a server that answers `give-way` or `full` is an error;
- a server of another build closes its listener,
answers `give-way` and finishes its running work while the client waits for and starts the new one.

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
`ask_the_server_to_end` is re-exported at the crate root beside `connect_or_start`.

`src/serving_the_listener_until_the_server_ends/`:

Serves one listener until the server ends in exactly one of three ways:
idle time without a client or work,
a request to stop,
or a client of another build.
`serve_until_end` takes the listener,
a `ServerSettings` with the build and every limit,
a `WorkInFlight` and a handler for each taken connection.
A `WorkInFlight` that answers `tell_when_running_changes` with true keeps the `WorkNotice` it was handed and calls `WorkNotice::tell` when its work starts or stops,
so the server sleeps until its idle deadline or a change;
a work that answers false is looked at every 100 milliseconds.
It hands the listener to the connection library's `serve`,
which greets each connection `served`,
refuses it `full` or `ending` itself,
reserves a descriptor for a full file table,
and runs each connection on a thread of its own,
at most twice `most_connections` at once:
at most `most_connections` taken places and as many again waiting for a first message.
On those threads `serve_until_end` reads each client's first message,
the shared `Build` of a protocol number and identity bytes with `build` or `ask-to-end` first,
within `handshake_limit`,
and then counts the place.
A client of the same build asking for work is answered `same` and handed to the caller's handler,
or is answered `full` when every place is taken.
A client of another build is answered `give-way` and makes the server end by giving way.
A client asking the server to end with the same build is answered `same`,
and the server begins its end with `AskedToStop` even when every place is taken.
A client asking to end without the right build is answered `give-way` and the server gives way,
as it does for every client of another build.
A server that is already ending answers `give-way` to any client that reaches it,
and a second request to end before the door closes is such a client;
once the door is closed a client finds a refused connection.
The caller's handler then runs on that connection's own thread,
counted as taken while it runs,
so a client whose work lasts holds up no other client.
The top text of the module states what never changes in those two messages:
the field count,
field order,
the literal words and the decimal protocol number,
so an older server understands a newer client.
A connection of another build is answered `give-way` at once;
the server then takes nobody new,
finishes the work it has and ends.
A client that meets the end is either taken before the end was decided,
answered `give-way`,
or sees its connection end without an answer,
which is no server answering.
A silent or half-spoken client holds its own bounded thread until `handshake_limit` drops it,
which an end also wakes so it holds up neither another client nor the end,
and a client arriving when every reading thread is busy is answered `full` at once.
No lock is held while the caller's work runs,
and a `RunningServer` handle asks a running server to give way or stop.
A connection handed to the handler keeps `handshake_limit` as its read limit,
because the connection crate offers no call to clear a read limit.
The shared check `a-server-always-takes-connections` is run against a small server
built on this call in the crate's tests.
The together controls in `tests/how_connect_or_start_and_serve_until_end_work_together.rs`
run a real server built on `serve_until_end` behind `connect_or_start`:
one server for twenty callers,
another build after running work,
a client meeting a just-ending server,
and a long client work beside another client.

## One program uses both halves

```rust monochromatic-lint-skip-rustdoc
// package/server-life/core-rust/README.md
use connection_between_a_client_and_its_server::connection::{
    Address,
    address_for,
    listen,
    runtime_folder,
};
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::{
    server_start_as_a_process_of_its_own::BackgroundServer,
};
use monochromatic_server_life::{
    Build,
    ServerSettings,
    WorkInFlight,
    WorkNotice,
    connect_or_start,
    serve_until_end,
};
use std::time::Duration;

struct NoWorkOutsideConnections;
impl WorkInFlight for NoWorkOutsideConnections {
    fn is_running(&self) -> bool {
        return false;
    }

    fn tell_when_running_changes(&self, _notice: WorkNotice) -> bool {
        return true;
    }
}

fn the_build() -> Build {
    return Build {
        protocol: 1,
        identity: b"my-program-build".to_vec(),
    };
}

fn server_main(address: &Address) -> std::io::Result<()> {
    let Some(listener) = listen(address)? else {
        return Ok(());
    };
    let settings = ServerSettings {
        idle: Duration::from_secs(3_600),
        handshake_limit: Duration::from_secs(10),
        most_connections: 16,
        build: the_build(),
    };
    let _ended = serve_until_end(
        listener,
        settings,
        &NoWorkOutsideConnections,
        |mut connection, server| {
            // Read and answer this program's own messages on `connection`,
            // and call `server.stop()` or `server.give_way()` when asked to end.
            let _ = (&mut connection, server);
        },
    )?;
    return Ok(());
}

fn client_main(server_program: BackgroundServer) -> std::io::Result<()> {
    let folder = runtime_folder()?;
    let address = address_for("my-program", folder.as_path())?;
    let mut connection = connect_or_start(
        &address,
        &server_program,
        &the_build(),
        Duration::from_secs(10),
    )?;
    // Send this program's own messages on `connection`.
    let _ = &mut connection;
    return Ok(());
}
```

## What comes here later

The idle end wait moves here later.

## What the two existing servers do that this does not

The commit service of `package/git-policy/cli` and the picker server of
`package/browser-selector/desktop-app` were read and are not changed.

What each does that `serve_until_end` leaves to its caller:

- The commit service owns its address and unit:
one service for each worktree,
started by the wrapper or a systemd socket unit.
`serve_until_end` takes a listener the caller already bound.
- The commit service lands commits in batches,
keeps its journal and markers,
replays by request id,
and does its after-commit work.
`serve_until_end` hands each connection to the caller and knows no request after the build answer.
- The commit service's stop is a signal and its shutdown waits a bounded settle time,
starts and asks a marker sweep within a bound,
and ends by that signal with a last-resort alarm.
`serve_until_end` has no signal handling,
no settle or sweep,
and waits for `WorkInFlight::is_running` to say false with no ceiling.
- The commit service retires on a client's retire message,
stops its socket unit when retired before serving,
and watches whether its worktree is still there.
`serve_until_end` knows no unit,
worktree or retire message,
only the build answer and the handle a caller keeps.
- The picker server ends on an idle limit,
three hours by default and zero to never end idle,
measured from its start and from the closing of its last window,
and stops the timer while a window is open.
`serve_until_end` measures idle from its start and from taken clients and work,
and takes readiness of a connection from the caller's work.
- The picker server answers another build with its own `Answer::OtherVersion`,
stops accepting and asks its Slint event loop to leave once no window is open,
while open windows stay until they close.
`serve_until_end` answers `give-way`,
takes nobody new and waits for the caller's work in flight.
- The picker server starts a thread for each connection with no bound,
and runs windows and their state on one event loop.
`serve_until_end` bounds connection threads by twice `most_connections`,
the taken places plus the first-message readers,
has no event loop and runs each handler on its connection's own thread.

## What it does not do

It starts no program by itself and writes no line to a terminal.
The caller starts the server,
supplies its listener,
and reads whatever the program's own logs show.

## Standing alone

The crate builds,
lints
and tests from its own folder,
with its own `Cargo.toml` and `Cargo.lock`,
and names the crates it uses as path dependencies pinned to one version.
Its own `BUILD` file holds the same targets as its siblings.

Written by Claude and unapproved and non-final:
what this page says was checked when the folder moved here from `starting-and-watching-programs`
on 2027-01-01T22:25:49-05:00,
`connect_or_start` was added to it on 2027-01-02T02:25:23-05:00,
and the shared build and the together controls were added on 2027-01-02;
what this page says is unapproved and non-final,
the Git program and the browser selector use the start folder,
and only the project's owner declares the cut finished.
