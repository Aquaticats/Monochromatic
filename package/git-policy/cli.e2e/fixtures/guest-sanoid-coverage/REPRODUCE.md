# Reproducing the guest snapshot schedule fixtures

The capture generator was disposable and is not committed.
These steps describe what ran on Node `v26.15.1` from the repository root at
commit `6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.

1. Copy `package/git-policy/cli/bin` and `package/git-policy/cli/e2e`
   without `*.test.ts` into a disposable folder under `${HOME}/temp/agent`.
2. Link the package's `node_modules` beside the copied package and create inert
   files for every wrapper snapshot entry the copied
   `mvm-guest-host-command.ts` reads.
3. Write inert Node stand-ins named `mvm`,
   `node` and `tar` in a fixed
   `PATH` folder.
   Each records its argument array and answers from the case's JSON config.
4. Run the copied driver once per case as a child with a disposable `HOME`,
   `XDG_RUNTIME_DIR`,
   `TMPDIR` and no `DBUS_SESSION_BUS_ADDRESS`.
   A disposable wrapper catches an uncaught error and writes
   `Name: message` with status 1.
5. Record exit status,
   both streams,
   stand-in calls,
   the log directory,
   every file under the logs folder except the snapshot contents,
   and the snapshot folder existence and stale entry removal.
6. Normalize `<case>`,
   `<repo>` and `<default-log-dir>`.
   Run the capture twice into separate output folders and compare both files
   with `diff -rq`.
   Both runs matched byte for byte.
7. Write `cases.json` with two-space indentation and a trailing newline,
   and write `index.json` with the SHA-256 digest of each source file and file.
