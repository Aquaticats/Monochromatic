# Reproducing the split file placement fixtures

The capture ran from the repository root at source commit `66113721af6f77512e14ffd87a215a8da8c31e95`.
A Node process imported the live TypeScript modules,
created disposable fixture trees under `${HOME}/temp/agent/port-split-file-placement-for-git-6360-scratch`,
serialized the prepared placement facts and evaluated the placement queries.
The same capture ran twice into two separate output folders and `diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-file-placement/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- \
  --test split_file_placement_cases
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/split-file-placement/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-placements-of-a-file-one-level-up.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts
```

The corpus holds prepared inputs and outcomes only.
Object keys are sorted and arrays keep TypeScript order.
No timings,
host paths or machine identifiers appear.
No fixture input is a generated Rust or Cargo source file.
