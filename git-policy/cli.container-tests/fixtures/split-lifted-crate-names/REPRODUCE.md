# Reproducing the split lifted crate names fixtures

The capture ran from the repository root at source commit `41063927c02320efe81bf309daab4bad328c72aa`.
A Node process imported the live TypeScript modules and wrote every case into fresh disposable fixture trees under
`${HOME}/temp/agent/port-split-lifted-crate-names-for-git-6360-scratch`.
The same capture ran twice into two separate output directories.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-lifted-crate-names/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- split_lifted_crate_names
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/split-lifted-crate-names/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-round-two-over-the-lifted-packages.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts
```

The corpus holds lifted libraries reading cases,
lifted package naming cases,
sentence cases and standing package allow-list cases.
It holds no timings or machine identifiers.
The normalized fields are the disposable root as `<root>`,
operating-system error detail as `<os-error>`
and the JSON parse detail as `<json-error>`.
