# Reproducing the gate assembly reference fixtures

Run from the repository root at revision
`4983ae4e1cd1b695c5c2e947b24bc057c12e966e`
with Node that executes TypeScript source
(the capture used Node v26.15.1).
Use a disposable directory under `$HOME/temp/agent`.
Unset `DBUS_SESSION_BUS_ADDRESS` and isolate `HOME` and `XDG_RUNTIME_DIR` for the capture.

## Capture steps

1. Create two disposable output directories under `$HOME/temp/agent`.
2. Copy the fixture inputs of `inputs/` into the output directory.
3. For each case of `cases.json`:
   - make a disposable case root under the output directory;
   - copy `package/git-policy/cli/bin` and `package.json` into the root;
   - link the workspace packages under the root package's `node_modules`;
   - create the minimal wrapper crate tree,
     the repository root files,
     the fixture Containerfiles,
     the browserslist inputs,
     the `chromapm.lock.json` toolchain record,
     and the executable fixture sysroot programs;
   - install inert `podman`,
     `cargo`,
     `rustup` and `node` stand-in programs
     that record their complete argument arrays and replay the case scenario;
   - write the scenario,
     state and call log files,
     with `CONTAINER_LIMIT_DISK_WEIGHT=off`;
   - run a small Node driver with `cwd` at the disposable package directory
     that sets `process.argv` from the case `gateArguments`
     and imports the copied `bin/test-native-container.ts`,
     recording the caught error name and message when it throws;
   - collect stdout,
     stderr,
     the call log,
     the evidence file texts and
     any leftover context entries;
   - normalize only the fields listed in `README.md`.
4. Write `cases.json` with two-space JSON and a final newline.
5. Run the capture twice into separate output directories and compare with `diff -ru`.
   The expected result is no differences.

The capture driver and stand-in programs are kept in scratch
and are not committed,
because the task forbids committing TypeScript generators.

## Recheck against the Rust tests

The committed `cases.json` is the durable oracle for the Rust live wrapper tests.
The Rust tests materialize the same minimal repository,
install native inert stand-in children on the child process `PATH`,
run the `check_wrapper` binary with the recorded gate arguments,
and compare stdout,
stderr,
exit status,
caught refusal name and message,
external command arrays,
generated Containerfile text,
evidence file bytes and leftover context entries.
No real container,
Podman daemon,
image build import,
network,
systemd unit or host change is used.
