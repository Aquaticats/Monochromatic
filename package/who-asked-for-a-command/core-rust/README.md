# Who asked for a command

Says who asked for one command:
its words,
environment,
working folder,
home,
where standard output and standard error go,
and whether the asker wants it to end.
The library is `monochromatic_who_asked_for_a_command`.

A server answers many commands at the same time,
and each command has its own person,
environment,
folder and streams.
`WhoAsked` carries that whole answer once,
so no function reads the process's environment,
working folder,
home,
signal state or output streams by itself.
`WhoAsked::of_this_process()` makes a value from a program's own process as it stands at that call,
and `WhoAsked::from_parts` makes one from parts a server or a test gives it.
`WhoAsked::with_environment_entries` copies one with some environment entries set,
so a provider call can carry a record's settings without changing the process or the caller's own value.

`WhoAsked` knows nothing about any program's machines,
providers or command line.
The environment is held once behind a shared reference,
so passing the value to another thread copies no variable.

## Tests

The controls stand in `src/who_asked_tests.rs` behind `#[cfg(test)]`,
so a release build compiles none of them.
They check the parts a test gives it,
writes to both output streams,
the ending request,
and the value made from this process.

## Speed test

No speed test of this crate stands:
its own cost is one copy of the environment at each call to `WhoAsked::of_this_process()`,
which a program makes once and hands on,
and its controls count and compare values rather than time.
