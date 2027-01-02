# Open file kept in reserve

Keeps one open file in reserve so a Unix server whose file table is full can still take a client,
refuse it in the caller's own words,
and keep a reserve for the next one.
The library is `monochromatic_open_file_kept_in_reserve`.
It is for every Unix listener that hands out a descriptor,
such as `UnixListener` and `TcpListener` on the standard library or on tokio,
and it knows nothing about sockets,
messages or servers:
what is written to the client is the caller's.

The crate holds one file open for as long as it lives (`standing`) and one more while the reserve is held.
Before an accept that would otherwise fail with `EMFILE` or `ENFILE`,
the caller checks that a client is in line,
gives the held descriptor up with `give_up`,
writes its refusal on the connection,
and hands the connection's descriptor number back with `keep_number_of`.
That last step uses `dup2` of the standing file onto the connection's own number,
so the number is never free for another thread's open to take.
When nobody is in line,
a synchronous caller keeps the reserve by waiting in `poll`,
and a caller that gave it up restores it with `take_back`,
which duplicates the standing file again while one place is free.
Linux answers `accept` with `EMFILE` before it looks for a client,
so a door that is full and alone must wait in `poll` with its reserve held.
When another open took the freed number before `accept` ran,
an asynchronous caller asks `win_back` for a reserve:
`win_back` duplicates the standing file again,
and while no descriptor is free it calls the function the caller gave,
which ends the caller's longest silent connection and tells it why.
`look_once` asks a future for its answer once without waiting,
for callers that look with an asynchronous `accept`.
The package never waits for a client to leave,
and it does not know what a connection is.

## What it promises and what it cannot promise

With the reserve held,
an accept that fails with `EMFILE` or `ENFILE` has one descriptor to give,
and the connection taken with it becomes the next reserve without its own number ever standing free.
When the reserve was lost because another open took that number first,
`win_back` wins one back as soon as the caller's function ends a connection,
and returns `false` when the caller has no silent connection left to end.
It cannot promise an answer when a program fills every descriptor itself and never closes one,
or when every remaining descriptor belongs to something that is not a silent connection the caller can end,
or when the system-wide file table answers `ENFILE` and other processes keep it full.
A caller must not hold another descriptor open from a clone of the same file in the window,
and must call `keep_number_of` only for a connection whose refusal or answer is written,
because `dup2` closes that connection's original open file at once.

## Tests

The controls stand in `src/lib_tests.rs` behind `#[cfg(test)]`,
so a release build compiles none of them.
The race control lowers this child process's descriptor limit,
fills the table,
gives the reserve up and lets another open take the freed number on purpose,
and checks that `win_back` still wins the reserve back and a new client is accepted.
The test is red with the earlier give-up,
close and open-again sequence and green with this one.

## Speed test

No speed test of this crate stands:
its own cost is the caller's,
and its controls count descriptors rather than time.

Links:
[No server of ours may stop taking connections](../../../../doc/decision/no-server-of-ours-may-stop-taking-connections.md),
[Which servers of ours can stop taking connections](../../../../doc/planning/which-servers-of-ours-can-stop-taking-connections.md).

**Written by Claude**,
unapproved and non-final.
