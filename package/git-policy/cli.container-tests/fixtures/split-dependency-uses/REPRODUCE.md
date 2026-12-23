# Reproducing the split dependency uses fixtures

The capture ran from the repository root at source commit `dd1ed45fcae67083bfa38884487ccf4a7385bdee`
with Node `v26.15.1`.
A Node process imported the three assigned live TypeScript modules and their supporting modules,
materialized each fixture base in a disposable folder with `.fixture` suffixes stripped,
and wrote every case into a fresh corpus directory under
`${HOME}/temp/agent/port-split-dependency-uses-for-git-6360-scratch`.
The same capture ran twice into two separate output directories.
`diff -r` reported no difference between the two corpora.
The capture generator is not committed.

The committed case files are the oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-dependency-uses/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- \
  --no-fail-fast \
  --test split_dependency_uses_reference_corpus \
  --test split_dependency_uses_typescript_cases \
  --test split_dependency_uses_fixture_index
```

The package lint is:

```sh
# package/git-policy/cli.container-tests/fixtures/split-dependency-uses/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:lint
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/split-dependency-uses/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts
node package/git-policy/cli/bin/the-version-bump-library-names-no-program-file.unit.test.ts
node package/git-policy/cli/bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts
```

The corpus holds pure helper answers,
manifest-use tree cases,
lifted-crate tree cases and one unreadable-manifest rejection.
It holds no timings,
temporary paths or machine identifiers.
The normalized fields are the disposable root as `<root>`,
operating-system error detail as `<os-error>`,
set values sorted,
and map values recorded as key-sorted pairs.
Living Markdown files are left out of the index.
