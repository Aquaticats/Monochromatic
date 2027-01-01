# Reproducing the bounded check command corpus

These steps ran on 2026-12-22 with Node `v26.15.1`,
which runs the TypeScript sources directly.
All scratch folders sat under `${HOME}/temp/agent` with `HOME`,
`XDG_RUNTIME_DIR` and `TMPDIR` pointing at disposable directories and `DBUS_SESSION_BUS_ADDRESS` unset.

1. In `package/git-policy/cli`,
   import the two named modules and their unit-test stand-ins from `bin/`.
2. Call the pure functions with the inputs in `scope-cases.json` and `check-result-cases.json`.
3. Run `runInCappedScope` and `endCappedScope` in a disposable folder with the Node stand-ins
   `stand-in-scope-programs-for-tests.ts` creates (`systemd-run` and `systemctl`),
   plus short Node programs for the command under the scope.
4. Run `node bin/native-ts-checks.ts` with the same stand-ins and a stand-in `pants`
   that records its arguments and prints the suite lines or failure lines each case names.
5. Normalize only the fields listed in `README.md`,
   sort the concurrent call arrays,
   write each JSON file,
   and repeat the whole capture into a second folder.
6. Compare the two folders with `diff -r`;
   both runs were byte equal,
   and no absolute scratch path remained in any output.
