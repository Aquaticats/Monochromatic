# Reproducing the remote verification program fixtures

The capture ran from the repository root at source commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3` with Node 26.
The disposable generator and fake programs lived under
`${HOME}/temp/agent/port-remote-verification-program-for-git-6360-scratch`
and are not committed.

## Capture steps

1. Make a disposable fixture repository under scratch with
   `package/git-policy/cli/bin` copied from the captured TypeScript files,
   the committed `inputs/` files at the paths those modules read,
   a `node_modules/@monochromatic-dev` link to the workspace packages,
   and the minimal manifests and sample Rust sources materialized from the `.fixture` files.
2. Make one disposable folder per case with a `bin` folder holding inert Node fake programs named
   `node`,
   `podman`,
   `cargo`,
   `rustup`,
   `env` and `fixture-program`.
   Each records its argument array and reads scripted answers from a scenario file.
3. Run each case in a child Node process with a clean environment:
   `PATH` holding the case bin folder and `/usr/bin:/bin`,
   `HOME`,
   `TMPDIR` and `XDG_RUNTIME_DIR` inside the run root,
   `DBUS_SESSION_BUS_ADDRESS` unset,
   and `CONTAINER_LIMIT_DISK_WEIGHT=off`.
4. The child imports the copied TypeScript module for the operation,
   runs it,
   and writes the caught error or result record to a result file.
   The parent records captured standard streams,
   the fake programs' call arrays and the result.
5. Normalize only the fields listed in `README.md`,
   and write `cases.json` with two-space indentation and one trailing newline.
6. Run the capture twice into separate run roots and outputs,
   then run `diff` on the two `cases.json` files.
   The expected result is no differences.

## Recheck of the Rust port

The committed `cases.json` is the durable oracle.
Replay every case through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/remote-verification-program/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- remote_verification_program
```

## TypeScript sources and tests at the capture revision

```sh
# package/git-policy/cli.container-tests/fixtures/remote-verification-program/REPRODUCE.md
node package/git-policy/cli/bin/native-rented-gate-program.unit.test.ts
node package/git-policy/cli/bin/native-verification-process.unit.test.ts
node package/git-policy/cli/bin/native-test-base.unit.test.ts
node package/git-policy/cli/bin/native-gate-clippy-toolchain.unit.test.ts
node package/git-policy/cli/bin/native-gate-syscall-profile.unit.test.ts
node package/git-policy/cli/bin/native-rented-gate-pid-namespace-controls.unit.test.ts
```
