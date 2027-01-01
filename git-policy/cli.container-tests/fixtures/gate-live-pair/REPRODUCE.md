# Reproducing the gate live pair reference fixtures

Run from the repository root with Node 26 that executes TypeScript source.
Use a disposable directory under `$HOME/temp/agent`.
Unset `DBUS_SESSION_BUS_ADDRESS` and isolate `HOME` and `XDG_RUNTIME_DIR` for the capture.

## Capture steps

1. Create two disposable output and tree directories under `$HOME/temp/agent`.
2. Set `CONTAINER_LIMIT_DISK_WEIGHT=off` in the capture process.
3. Import the TypeScript modules of the captured call pair by `file://` URL.
4. For each case of `cases.json`:
   - make a disposable case root with `bin`,
     `home`,
     `run`,
     `seq` and the evidence directory;
   - write an inert stand-in `podman` program that records each argument array,
     writes the role's ID file,
     waits for the manifest to carry the started IDs,
     and exits or hangs as the scenario says;
   - compute the suite and Clippy bounds with `gateLimitsFrom` and `gateContainerBounds`;
   - build the run containers and run manifest with `gateRunContainersOf` and `gateRunManifestOf`;
   - write the manifest once before the pair;
   - call `runGateChecks` with the exact two `runGateContainer` calls and callbacks of
     `package/git-policy/cli/bin/test-native-container.ts` lines 340 to 397,
     using an inert memory watch;
   - collect `console.log` lines,
     caught error name and message,
     stand-in call arrays,
     the final manifest write and the final run records;
   - replace the disposable case root with `<root>` only.
5. Write the document as two-space JSON with a final newline.
6. Run the capture twice into separate output directories and compare with `diff -ru`.
   The expected result is no differences.

The capture program is not committed,
because the task forbids committing TypeScript generators.

## Recheck against the Rust tests

The committed `cases.json` is the durable oracle for the Rust live pair tests.
A recheck runs the Rust tests against the corpus and compares every case,
including the refusal paths.
The Rust tests use a native inert stand-in with the same scenario words,
inject an inert memory watch,
and build the bounds,
run containers,
manifest and arguments through the sibling Rust modules.
No real container,
Podman daemon,
network,
systemd unit,
host service or machine change is used.
