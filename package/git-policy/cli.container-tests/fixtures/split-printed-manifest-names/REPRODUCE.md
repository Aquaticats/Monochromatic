# Reproducing the split printed manifest names fixtures

The capture ran from the repository root at source commit
`73ee5ac9fa27a4058bafe76b5b2167246d7e7e07`
with Node `v26.15.1`.
A Node process imported the live TypeScript modules beside `package/git-policy/cli/bin/` and wrote every case into a fresh disposable folder under the run's scratch folder.
The same capture ran twice into two separate output folders.
`diff -r` reported no difference between the two trees.

The case files are the committed oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-printed-manifest-names/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- split_printed_manifest_names
```

The live TypeScript unit suite at the same revision is:

```sh
# package/git-policy/cli.container-tests/fixtures/split-printed-manifest-names/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-round-eight.unit.test.ts
```

The corpus holds the round eight fixture tree,
its planted faults,
the published-list refusals,
the lifted-libraries refusal and the pure declaration operations.
It holds no timings or machine identifiers.
The normalized fields are the disposable root as `<root>` and the operating-system detail of an unreadable list as `<os-error>`.
