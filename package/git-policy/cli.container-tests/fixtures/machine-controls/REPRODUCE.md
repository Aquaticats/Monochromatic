# Reproducing the rented machine controls corpus

The generator was disposable and is not committed.
These steps describe what ran on Node `v26.15.1` from the repository top level:

1. Create disposable `home`,
   `runtime` and `tmp` folders under the run scratch folder.
2. Run `node --no-warnings <disposable-generator.mjs> <first-output-folder>`
   with `HOME`,
   `XDG_RUNTIME_DIR` and `TMPDIR` in that scratch folder and
   `DBUS_SESSION_BUS_ADDRESS` unset.
3. Run the same command a second time into another output folder.
4. Compare `<first-output-folder>/cases.json` and `<second-output-folder>/cases.json`
   with `diff --unified --text`.
5. Copy the byte-equal `cases.json` to `fixtures/machine-controls/cases.json`.

The generator imported the TypeScript source under `package/git-policy/cli/bin`,
used disposable fake `mvm` and `node` programs for listing,
create and destroy cases,
and called only pure functions for the other cases.
