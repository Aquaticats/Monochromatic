# Reproducing the rented machine hooks corpus

The capture generator was disposable and is not committed.
These steps describe what ran on Node `v26.15.1` from the repository root at
commit `879c2d54de180254dbb6ec76b9501a296f7b9bf3`.

## Capture steps

1. Make disposable `home`,
   `runtime`,
   `tmp` and work folders under `${HOME}/temp/agent`.
2. Unset `DBUS_SESSION_BUS_ADDRESS` and `CHECK_HOME`.
3. Put disposable executable Node stand-ins named `mvm` and `tar` first on
   `PATH`.
   Each appends one JSON line holding `program` and `args` to the calls file
   and answers from a JSON rule table in `FAKE_PROGRAM_CONFIG`.
4. Import the live TypeScript modules by `file://` URL with Node's type
   stripping.
5. Create a disposable log folder for each case.
   Call `prepareTheMachine` with the libvirt backend and a fixed call token
   for the preparation cases.
6. Set `MVM_BACKEND` to the case's backend,
   call `forgetPreparedGuests`,
   and call `pushTheWorktreeSnapshot` with the repository root or a
   disposable empty root for the snapshot cases.
7. Call `main` with a fixed call token,
   an injected push commit source,
   the repository root and a stand-in listing that names the machine already,
   for the main integration cases.
8. Capture stdout and stderr,
   the stand-in calls,
   and every file under the log folder with its relative name,
   permission bits and text.
9. Normalize disposable case paths to `<case>` and the repository root to
   `<repo>`.
   Write `cases.json` with two-space indentation and one trailing newline.
10. Run the whole capture twice into separate output folders and compare the
    two `cases.json` files with `diff --unified --text`.
    The expected result is no difference.

The generator is not committed.
Both capture runs wrote byte-identical files with SHA-256
`d1665fdd50f212f154fc8864ae689e067b6266c2c3932654eb58ded8ef184283`.

## Rust replay

The `remote_machine_hooks_` tests read the committed `cases.json`
directly and replay every case through injected stand-in commands.
They never regenerate the oracle and they start no real `mvm`,
tar or Node fixture program.
