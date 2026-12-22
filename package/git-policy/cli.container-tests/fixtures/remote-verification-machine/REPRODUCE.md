# Reproducing the remote verification machine fixtures

The capture ran from the repository root at source commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3` with Node 26.
The disposable generator and stand-ins lived under
`${HOME}/temp/agent/port-remote-verification-machine-for-git-6360-scratch`
and are not committed.

## Capture steps

1. Make a disposable working root,
   home,
   runtime and temporary folder under the agent scratch folder,
   all private to the account.
2. Run the generator with
   `DBUS_SESSION_BUS_ADDRESS`, `MVM_BACKEND` and `CHECK_HOME` unset,
   `HOME` and the XDG folders inside that disposable root,
   `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`.
3. The generator writes executable Node stand-ins named `mvm`,
   `node`,
   `tar` and `git`.
   Each records `{program, args}` as one JSON line in
   `GUEST_EXECUTION_STANDIN_DIR/standin-calls.jsonl`,
   consumes answers from `standins/<program>.json` in call order and answers
   only from those records.
4. Import the listed TypeScript modules by `file://` URL with Node's type
   stripping and run the 24 fixed cases under the disposable case folder.
   Normalize only the four fields recorded in `cases.json`.
5. Write `cases.json` with two-space indentation and one trailing newline.
6. Run the capture twice into separate disposable roots and run
   `diff --unified --text` on the two `cases.json` files.
   The expected result is no differences.
   The two runs produced SHA-256
   `db46da63c19a7ccbde975fd819dde7bf58d210f3eac1cc7962cbe29c91838087`.

## Recheck of the Rust port

The committed `cases.json` is the durable oracle.
Replay every case through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/remote-verification-machine/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- remote_verification_machine
```

The TypeScript unit suites at the capture revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/remote-verification-machine/REPRODUCE.md
node package/git-policy/cli/bin/native-rented-gate-script.unit.test.ts
node package/git-policy/cli/bin/native-rented-gate-prepare.unit.test.ts
node package/git-policy/cli/bin/native-rented-gate-snapshot.unit.test.ts
node package/git-policy/cli/bin/native-rented-gate.unit.test.ts
node package/git-policy/cli/bin/native-rented-gate-verdict.unit.test.ts
node package/git-policy/cli/bin/native-rented-gate-program.unit.test.ts
node package/git-policy/cli/bin/native-rented-gate-options.unit.test.ts
node package/git-policy/cli/bin/native-rented-commit-fetch.unit.test.ts
node package/git-policy/cli/bin/native-rented-machine.unit.test.ts
node package/git-policy/cli/bin/native-rented-machine-log-names.unit.test.ts
```
