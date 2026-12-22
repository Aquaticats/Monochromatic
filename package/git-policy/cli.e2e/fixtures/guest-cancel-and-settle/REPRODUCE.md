# Reproducing the guest cancel-and-settle fixtures

The TypeScript capture program is not committed.
It was run twice,
each time with its own output folder under
`${HOME}/temp/agent`,
by a disposable Node module that:

1. copies the driver and its reachable TypeScript helpers into a disposable
   repository copy,
2. omits the ZFS recipe runner so no hard-wired external runner exists there,
3. writes inert stand-ins named `node`,
   `mvm` and `tar` into a fixed `PATH`,
4. runs 31 cases with clean environments and records their calls,
   outputs,
   log folder modes and log file text.

Both runs wrote the same bytes for `cases.json`,
and the committed
`cases.json` is the first run's file.
The Rust tests under `tests/` read this fixture without Node.
