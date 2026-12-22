# Reproducing the split rust source paths fixtures

The capture ran from the repository root at source commit
`73ee5ac9fa27a4058bafe76b5b2167246d7e7e07`.
A Node process imported the live TypeScript modules and wrote every case
into a fresh disposable folder under
`${HOME}/temp/agent/port-split-rust-source-paths-for-git-6360-scratch`.
The same capture ran twice into separate output folders.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-rust-source-paths/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- --test split_rust_source_paths_fixture_cases --test split_rust_source_paths_fixture_index --test split_rust_source_paths_direct_cases
```

The live TypeScript unit suite that reaches these helpers at the same revision is:

```sh
# package/git-policy/cli.container-tests/fixtures/split-rust-source-paths/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts
node package/git-policy/cli/bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts
node package/git-policy/cli/bin/the-version-bump-library-names-no-program-file.unit.test.ts
```

The corpus holds source path names,
module chains,
standing modules,
declared files,
sidecar subjects,
test targets,
target folder standings and the mover's placement facts,
including rejected inputs.
It holds no timings or machine identifiers.
The normalized fields are the disposable root as `<root>`,
operating system error text as `<os-error>`
and JSON parse detail as `<json-error>`.
