# Reproducing the split sidecar positions fixtures

The capture ran from the repository root at source commit `dd1ed45fcae67083bfa38884487ccf4a7385bdee`
with Node `v26.15.1`.
A Node process imported the assigned TypeScript modules and their supporting
modules from `package/git-policy/cli/bin/`,
materialized each case tree from the base and its overlay in a disposable folder,
and wrote every case outcome into a fresh corpus folder.
The same capture ran twice into two output folders and `diff -r` reported no difference.
The capture generator is not committed;
the committed JSON is the oracle.

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/split-sidecar-positions/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-placements-of-a-file-one-level-up.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-round-seven-reads-the-whole-path-from-the-group-file.unit.test.ts
```

Run the committed cases through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-sidecar-positions/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- \
  --test split_sidecar_positions_cases
```

The corpus holds base trees,
case requests and normalized expected outcomes only.
Object keys are sorted,
set values are sorted,
and other arrays keep TypeScript order.
No timings,
host paths or machine identifiers appear.
No fixture input is a generated Rust or Cargo source file.
