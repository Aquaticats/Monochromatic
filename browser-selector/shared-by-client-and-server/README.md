# What the browser selector's client and server share

The code both programs of [the browser selector](../desktop-app/README.md) use:

- the messages between them (`messages_between_client_and_server.rs`),
  and what each side says (`requests_and_answers_of_client_and_server.rs`);
- the connection that carries them,
  on Linux an abstract Unix socket (`connection_between_client_and_server_on_linux.rs`);
- the desktop session both compare (`desktop_session_on_linux.rs`);
- paths and arguments as bytes (`native_text_as_bytes_on_unix.rs`);
- a program's own lines on standard error (`lines_written_to_standard_error.rs`);
- the server program's name and the argument that makes it the picker on its own
  (`command_line_of_the_server_program.rs`).

It is a crate of its own because the client must load nothing beyond the C library,
and the picker's library links GIO,
SQLite and Slint.
The build identity is not here:
the programs' package makes it in its build script and hands it in.

## Build and test

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/browser-selector/shared-by-client-and-server:test
pants --no-pantsd export-codegen //package/browser-selector/shared-by-client-and-server:lint
```
