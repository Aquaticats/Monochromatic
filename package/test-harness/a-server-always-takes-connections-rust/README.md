# a-server-always-takes-connections

Checks that a server started by a test always takes a new client and says something to it in each of the six states the decision record names:

- all the work the server does at once is stuck;
- more clients than it can serve have connected and say nothing,
  or stop in the middle of a message;
- it has no open file left;
- the system gives it no further thread;
- it has just started,
  and is not ready for work yet;
- it is ending,
  and still waits for work it began.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.

No server of this repository uses it yet.

## How a server's test calls it

The library knows no program of ours.
The server's test hands in what only it knows:
how to start the program,
where to connect,
what a new client sends first,
how to tell the server said something,
how to make its work stick,
and how to ask it to end.

```rust monochromatic-lint-skip-rustdoc
// package/<server>/tests/the_server_takes_connections.rs
let server = ServerUnderCheck {
    start: &start_command,
    connect: &connect_to_socket,
    first_words: b"hello\n",
    said_something: &read_one_word,
    make_work_stick: &stick_a_work_request,
    ask_to_end: &send_the_end_request,
    bound: None,
};
a_server_always_takes_connections(server).expect("the server always takes connections");
```

The check starts a fresh real process for each state,
sets the open-file and thread limits itself,
bounds every wait,
and kills the started process group when a state ends or fails.

Each wait uses `DEFAULT_BOUND`,
thirty seconds,
unless `bound` overrides it.
The wait ends as soon as the server answers,
so a right server does not wait out the bound.

A local Unix socket is built in:
`connect` returns a `UnixStream` in a `Box<dyn ServerConnection>`.
A server on a loopback port or a socket passed by `systemd` fits the same fields by implementing `ServerConnection` for its connection kind.

## Tests

The package's tests start a small server program from its own test binary.
One arm for each fault is shown red and named by its state,
and one arm with no fault is shown green in all six states.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
