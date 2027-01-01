# Reproducing the gate container run fixtures

Run from the repository root with Node 26.
Use a disposable directory under `$HOME/temp/agent`.
Unset `DBUS_SESSION_BUS_ADDRESS` for every Node command that starts children.

## Capture steps

1. Create two disposable output directories under `$HOME/temp/agent`.
2. For each output directory,
   run the disposable Node capture program with that directory as its argument:
   - it imports the five TypeScript modules by `file://` URL;
   - it creates a disposable case root under the run's scratch folder;
   - it writes a stand-in `podman` executable and a stand-in command program there;
   - it runs the cases including deadline,
     start-failure,
     signal,
     capture-limit,
     unreadable-file,
     client-ended and memory-kill rejection paths;
   - it writes the JSON files with two-space indentation and one trailing newline.
3. Compare the two output directories with `diff -r`.
   The expected result is no differences.
4. The capture program is not committed,
   because the task forbids committing TypeScript generators.

The cases call:

- `gateRunContainersOf` on fixed evidence directories and record actions;
- `processLabelOf` on fixed argument arrays;
- `containerProcesses` over sterile control-group trees and inert live child processes;
- `containerIdWhenWritten` with injected wait and client settlement;
- `announceContainerId` with captured naming values;
- `stepNameOf`,
  `runGateCommand` and `runGateCommandOrThrow` over a disposable command stand-in;
- `runGateContainer` over a disposable stand-in `podman` with captured naming and memory hooks.

The stand-ins and fixture trees are disposable and never committed.
No real container,
podman daemon,
network,
systemd unit,
host service or machine change is used.

## Recheck against the live TypeScript

The captured corpus is the durable oracle for the Rust tests.
A recheck can run the same disposable capture twice and compare each JSON file
with this directory after applying the documented normalizations.
Those normalizations are:

- `<root>` for the disposable case root;
- `<runtime-error>` after the colon of an OS or refusal message;
- `<live-pid>`,
  `<other-pid>` and `<positive-rss>` for live process observations;
- the repeated-character object for the command-runner capture-limit stdout;
- the scenario words for the native command and podman stand-ins.

No timing value is compared.
