# Reproducing the branch verification fixtures

Run from the repository top level with Node 26 and `TZ=UTC`.
Use two separate disposable directories under the run scratch folder,
one per capture.

## Capture steps

1. Create the output directory and a disposable work base under `$HOME/temp/agent`.
2. Create the isolated `home`,
   `runtime`,
   `tmp`,
   `cache`,
   `config`,
   `data` and `state` folders.
3. Write the disposable stand-in `git` and `mvm` programs inside the work folder,
   never in the repository.
4. Create the disposable local Git repositories inside the work folder with plain `git` and isolated `HOME`,
   `XDG_RUNTIME_DIR` and `GIT_CONFIG_GLOBAL=/dev/null`.
5. Unset `DBUS_SESSION_BUS_ADDRESS`.
6. Import the TypeScript modules from `package/git-policy/cli/bin` by `file://` URL.
7. Run every case and write `cases.json` with two-space indentation and one trailing newline.
8. Run the whole capture a second time into a second output directory and run `diff -r`.
   The expected result is no differences;
   the two captures of this corpus were byte-identical.

The capture script imports the TypeScript modules directly with Node's type stripping.
It was kept in disposable scratch during capture and is not committed.

## Recheck

The committed `cases.json` is the durable oracle.
The Rust fixture tests in `tests/remote_branch_fixture_tests.rs` read it directly and never regenerate it.
