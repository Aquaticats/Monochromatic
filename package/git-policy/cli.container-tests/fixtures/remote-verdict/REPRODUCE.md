# Reproducing the remote verdict fixtures

The capture ran from the repository root at source commit
`2d62fe86f14607f7458401a242d814985ab8f450` with Node 26.
The disposable generator and fake `mvm` lived under
`${HOME}/temp/agent/port-remote-verdict-for-git-6360-scratch` and are not committed.

## Capture steps

1. Make a disposable directory with a fresh `home` and `tmp`.
2. Run the capture with a clean environment:
   `PATH` holding Node and `/usr/bin:/bin`,
   `HOME` and `TMPDIR` inside the disposable directory,
   and `DBUS_SESSION_BUS_ADDRESS` unset.
3. The generator imports the six TypeScript modules by `file://` URL from
   `package/git-policy/cli/bin`.
4. For run cases the generator writes a fake `mvm` Node program in scratch,
   puts its folder first on `PATH`,
   and sets `CHECK_HOME` to a disposable folder so no child reads real user state.
5. Write `cases.json` with two-space indentation and one trailing newline.
6. Run the capture twice into two separate output directories,
   then run `diff` on the two `cases.json` files.
   The expected result is no differences.

## Recheck of the Rust port

The committed `cases.json` is the durable oracle.
Replay every case through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/remote-verdict/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- remote_verdict
```

The live TypeScript unit suites at the capture revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/remote-verdict/REPRODUCE.md
node package/git-policy/cli/bin/native-rented-gate.unit.test.ts
node package/git-policy/cli/bin/native-rented-gate-verdict.unit.test.ts
node package/git-policy/cli/bin/native-rented-gate-program.unit.test.ts
```
