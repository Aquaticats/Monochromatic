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

Used by the tests of `package/server-life/core-rust` against a small server built on
`serve_until_end`
(`tests/a_server_built_on_serve_until_end_takes_connections.rs`).

## How a server's test calls it

The library knows no program of ours.
The server's test hands in what only it knows:
how to start the program,
where to connect,
what a new client sends first,
how to tell what the server said,
how many clients it serves at once,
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
    serves_at_once: 4,
    bound: None,
    left_out_states: &[],
};
a_server_always_takes_connections(server).expect("the server always takes connections");
```

A state may be left out by its name with a written reason in `left_out_states`.
That is for a state the runtime itself answers,
never for one that is hard.
The check prints the reason and runs every other state;
an empty reason and leaving out every state are refused.

The check starts a fresh real process for each state,
bounds every wait,
and kills the started process group when a state ends or fails.

This package exists on Linux only.
The open-file and thread states set those limits on the running server process with `prlimit` on its process id,
after a first client got a word.
The open-file limit is set so that exactly a few free descriptor numbers lie below it,
whatever high number the server inherited,
and clients are opened until every descriptor number below that limit is held,
or all but one is held and a further client is already waiting,
which covers a server that needs a second descriptor to serve a new client.
The check reads the server's soft open-file limit and counts its descriptors below that limit,
and judges the state only once it proved the state was reached.
When the bound runs out before then,
the state fails saying the check could not bring the server into that state,
and the count and limit it saw.
If the server process is an administrator's and the thread limit is not bound,
the check fails the state saying it cannot bring the server into this state.
While a server is ending,
a refused connection or a removed socket is a right answer too;
a connection that is taken and then says nothing is the fault.

Each failed state's verdict says what the new client met:
no connection,
a connection without a word,
or a connection closed without a word,
and after how long.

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
The small servers have faults that raise their inherited limits again,
raise their open-file limit back before each accept,
stop at no open file left also after a slow accept,
stop at a capacity above the old fixed client count,
and close their doors while ending.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
