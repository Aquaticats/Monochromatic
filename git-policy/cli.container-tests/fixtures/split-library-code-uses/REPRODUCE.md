# Reproducing the split library code uses fixtures

The capture ran from the repository root at source commit `66113721af6f77512e14ffd87a215a8da8c31e95`.
A Node process imported the three live TypeScript modules and wrote every case into fresh
disposable output directories under `${HOME}/temp/agent/port-split-library-code-uses-for-git-6360-scratch`.
The capture ran twice into two separate output directories.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-library-code-uses/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- \
  --no-fail-fast \
  --test split_library_code_uses_library_uses_cases \
  --test split_library_code_uses_crate_names_cases \
  --test split_library_code_uses_library_file_uses_cases \
  --test split_library_code_uses_typescript_cases \
  --test split_library_code_uses_direct_cases \
  --test split_library_code_uses_fixture_index
```

The package lint is:

```sh
# package/git-policy/cli.container-tests/fixtures/split-library-code-uses/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:lint
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/split-library-code-uses/REPRODUCE.md
node package/git-policy/cli/bin/the-version-bump-library-names-no-program-file.unit.test.ts
node package/git-policy/cli/bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts
```

The corpus holds only pure predicate and text answers.
It holds no timings,
temporary paths or machine identifiers,
and no field is normalized.
The durable index inputs are each case file and the captured TypeScript sources.
Living Markdown files are left out of the index.
