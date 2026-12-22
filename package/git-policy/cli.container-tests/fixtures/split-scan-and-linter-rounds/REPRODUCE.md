# Reproducing the split scan and linter rounds fixtures

The capture ran from the repository root at source commit
`66113721af6f77512e14ffd87a215a8da8c31e95`
with Node `v26.15.1`.

## Capture steps

1. Create two separate output and work directories under
   `${HOME}/temp/agent/port-split-scan-and-linter-rounds-for-git-6360-scratch`.
2. Run the scratch-only Node capture with isolated `HOME` and
   `XDG_RUNTIME_DIR`,
   with `DBUS_SESSION_BUS_ADDRESS` unset,
   and with `CAPTURE_REAL_LINTER` naming the installed `monochromatic-lint`.
   A scratch wrapper named `monochromatic-lint` captured the real linter argv
   and response.
   The three real linter cases and the four named linter controls ran through
   the live TypeScript `roundTwo`,
   `foldersHandedToTheLinter` and `roundFour` functions.
   The other linter reply shapes ran through a disposable Node stand-in.
   The round four pure cases ran directly on `CrateSources` inputs.
3. Materialize every fixture tree in the run work folder,
   stripping `.fixture` from sample file names and applying the recorded
   removals,
   directories,
   unreadable modes and links.
4. Write `pure-cases.json`,
   `bases/`,
   `cases/` and `index.json` with two-space JSON indentation and one trailing
   newline.
5. Repeat steps 1 to 4 into the second output and work directories,
   then compare them with `diff --recursive`.
   The two corpora matched byte for byte.
6. Copy one corpus into
   `package/git-policy/cli.container-tests/fixtures/split-scan-and-linter-rounds`
   and add this page,
   `README.md` and `.gitattributes`.

The capture script is kept only in the run scratch `keep/` folder and is not
committed because it is a TypeScript generator.
No real user state,
network,
service,
container or host checkout input was used beyond reading the live TypeScript
modules and starting the repository linter on disposable fixture trees.

The live TypeScript test that covers the four named linter checks also passed
at the same revision:

```sh
# package/git-policy/cli.container-tests/fixtures/split-scan-and-linter-rounds/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-round-two-over-the-lifted-packages.unit.test.ts
```

## Recheck

The committed JSON files are the durable oracle.
The Rust tests under `tests/split_scan_and_linter_rounds_*` read them directly
and never regenerate them or invoke Node.

```sh
# package/git-policy/cli.container-tests/fixtures/split-scan-and-linter-rounds/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- split_scan_and_linter_rounds
```
