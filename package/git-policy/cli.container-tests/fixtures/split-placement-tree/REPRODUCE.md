# Reproducing the split placement tree fixtures

The capture ran from the repository root at source commit `66113721af6f77512e14ffd87a215a8da8c31e95`
with Node `v26.15.1`.
A Node process imported the two assigned TypeScript modules and their
supporting modules from `package/git-policy/cli/bin/`,
materialized each fixture tree in a disposable folder under
`${HOME}/temp/agent/port-split-placement-tree-for-git-6360-scratch`,
and wrote every case into a fresh corpus folder.
The same capture ran twice into separate output and fixture root folders.
`diff -r` reported no difference between the two corpora.

The committed case files are the oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-placement-tree/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- split_placement_tree
```

The live TypeScript unit suites at the same revision that reach these modules are:

```sh
# package/git-policy/cli.container-tests/fixtures/split-placement-tree/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-placements-of-a-file-one-level-up.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts
node package/git-policy/cli/bin/the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts
```

The corpus holds pure tree and folder file cases,
disposable placement data fixture trees,
and both success and rejection outcomes.
It holds no timings or machine identifiers.
The normalized fields are the disposable root,
the operating system error detail,
the JSON parser error detail,
and sorted set order.
