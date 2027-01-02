# connection-between-a-client-and-its-server

The connection a program's client and its server share,
one server for each account:

- the address made from the program's name and the account's private folder;
- a server that accepts many clients at once;
- a client that connects within its caller's bound,
  or hears that nobody answers;
- both sides refusing a peer of another user;
- bounded messages of fields between the sides;
- open files passed across on Linux and macOS;
- an end of the conversation noticed at once on both sides.

On Linux the socket is abstract,
held by the kernel,
so nothing stays behind when a server dies.
On every Unix the path code also works for a socket file;
macOS uses it in a private folder of the account.
A dead server's file is replaced under a kernel lock that is released when its holder dies,
so a killed takeover leaves no file that blocks the next server.
The server removes its socket file while the listening socket still owns it,
so a newer server that bound the path in between keeps its own file.
On Windows nothing is built yet:
every call answers with that sentence.

It links no async runtime,
so a client that loads nothing beyond the C library keeps that property.

## Build and test

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/connection-between-a-client-and-its-server/core-rust:test
pants --no-pantsd export-codegen //package/connection-between-a-client-and-its-server/core-rust:lint
```

Check each cross target the crate compiles for:

```sh
cargo clippy --locked --all-targets --target x86_64-pc-windows-gnu -- --deny warnings
```
