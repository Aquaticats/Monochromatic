# Reproducing the source group map fixtures

The capture ran from the repository root at source commit `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`
with Node `v26.15.1`.
A Node process imported the live TypeScript modules beside `package/git-policy/cli/bin/`
and wrote every case into a fresh disposable tree under
`${HOME}/temp/agent/port-source-group-map-for-git-6360-scratch`.
The same capture ran twice into two separate output directories.
`diff -r` reported no difference between the two trees.

The case files are the committed oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-group-map/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- source_groups
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/source-group-map/REPRODUCE.md
node package/git-policy/cli/bin/the-group-of-each-target-folder.unit.test.ts
node package/git-policy/cli/bin/the-layout-blocks-of-the-repository-configuration.unit.test.ts
node package/git-policy/cli/bin/native-write-uses-links.unit.test.ts
```

The corpus holds pure value cases,
disposable fixture trees,
writer tree snapshots
and command-line outcomes.
It holds no timings or machine identifiers.
The normalized fields are the disposable fixture root,
the operating system's error detail
and the JSON parser's error detail.
