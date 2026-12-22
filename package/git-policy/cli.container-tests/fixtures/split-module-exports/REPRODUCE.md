# Reproducing the split module exports fixtures

The capture ran from the repository root at
`01d55b912ae30d722a780a88bb96adcc417120cd`,
with TypeScript source state
`9c793d149739949f0625f0e2066e4bed260034a3`,
and Node v26.15.1.

## Capture steps

1. Create two separate output directories and isolated `HOME` and
   `XDG_RUNTIME_DIR` folders under
   `${HOME}/temp/agent/port-split-module-exports-for-git-6360-scratch`.
2. Unset `DBUS_SESSION_BUS_ADDRESS` for the Node processes.
3. Run the assigned TypeScript unit suite through Node type stripping with
   small scratch-only wrappers around the assigned modules and their non-owned
   dependencies.
   The wrappers record each call under the exact active test name,
   run suites with concurrency one,
   and write the records to a scratch JSON file.
4. Run the same live TypeScript functions on the extra edge cases and write
   their results to a second scratch JSON file.
5. Turn both raw record sets into `index.json`,
   `cases/named-tests.json` and `cases/extra-cases.json` with two-space JSON
   indentation and one trailing newline.
6. Repeat steps 3 to 5 into the second output directory and compare the two
   directories with `diff --recursive`.
   Both captures matched byte for byte.
7. Copy one fixture directory into
   `package/git-policy/cli.container-tests/fixtures/split-module-exports`
   and add this page and `README.md`.

The capture scripts are kept only in the run scratch `keep/` folder and are
not committed because they are TypeScript generators.
No real user state,
Git repository,
network,
service,
container or host checkout input was used beyond reading the live
TypeScript modules.

## Recheck

The committed JSON files are the durable oracle.
The Rust tests under `tests/split_module_exports_*` read them directly and
never regenerate them or invoke Node.
