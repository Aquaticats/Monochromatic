# Reproducing the split placement input fixtures

The capture ran from the repository root at source commit `41063927c02320efe81bf309daab4bad328c72aa`
with Node `v26.15.1`.
A Node process imported the five assigned TypeScript modules and
`source-tree-files.ts` from `package/git-policy/cli/bin/`,
materialized each fixture tree in a disposable directory,
and wrote every case into a fresh corpus directory under
`${HOME}/temp/agent/port-split-placement-inputs-for-git-6360-scratch`.
The same capture ran twice into two separate output and fixture-root directories.
`diff -r` reported no difference between the two corpora.

The committed case files are the oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-placement-inputs/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- split_placement_inputs
```

The TypeScript tests at the same revision that exercise these modules
through the crate-split rounds and the placement cycle are the `the-crate-split-rounds-left-*.unit.test.ts` files and
`the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts`.
No dedicated TypeScript unit test file exists for `groupsOfProgramFolders`.

The corpus holds pure value cases,
disposable fixture trees with recorded symbolic links,
and both success and rejection outcomes.
It holds no timings or machine identifiers.
The normalized fields are the disposable fixture root,
the operating system's error detail
and the JSON parser's error detail.
