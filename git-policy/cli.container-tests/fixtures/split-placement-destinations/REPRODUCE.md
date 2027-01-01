# Reproducing the split placement destinations fixtures

The capture ran from the repository root at source commit `01d55b912ae30d722a780a88bb96adcc417120cd`.
A Node process imported the live TypeScript modules
and evaluated the pure-value cases.
The same capture ran twice into two separate output directories under
`${HOME}/temp/agent/port-split-placement-destinations-for-git-6360-scratch`.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-placement-destinations/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- \
  --test split_placement_destinations_folder_and_index_cases \
  --test split_placement_destinations_lookup_and_report_cases \
  --test split_placement_destinations_ts_case_tests
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/split-placement-destinations/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-placements-of-a-file-one-level-up.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts
```

The corpus holds pure inputs and outputs only.
Object keys are sorted and arrays keep TypeScript order.
No timings,
host paths or machine identifiers appear.
No fixture input is a generated Rust or Cargo source file.
