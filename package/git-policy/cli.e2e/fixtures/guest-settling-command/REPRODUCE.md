# Reproducing the guest settling-command fixtures

The TypeScript capture program is not committed.
It was run twice,
each time with its own output and work folder under
`${HOME}/temp/agent`,
by a disposable Node module that:

1. copies the driver and its reachable TypeScript helpers into a disposable
   repository-shaped mirror per case,
2. replaces the hard-wired recipe runner path with `<recipe-driver>` and creates
   no runner file,
3. seeds placeholder files for every wrapper snapshot entry,
4. writes inert stand-ins named `node`,
   `mvm` and `tar` into one fixed `PATH`,
5. runs 52 cases with clean environments and records their calls,
   outputs,
   log folder modes and log file text.

Both runs wrote the same bytes for `cases.json`,
and the committed `cases.json` is the first run's file.
The Rust tests under `tests/` read this fixture without Node.
