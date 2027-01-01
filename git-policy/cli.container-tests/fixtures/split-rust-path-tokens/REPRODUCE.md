# Reproducing the Rust path token fixtures

The capture ran from the repository root at source commit `01d55b912ae30d722a780a88bb96adcc417120cd`.
A Node process imported the three live TypeScript modules and wrote every case into fresh
disposable output directories under `${HOME}/temp/agent/port-split-rust-path-tokens-for-git-6360-scratch`.
The capture ran twice into two separate output directories.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-rust-path-tokens/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- \
  --no-fail-fast \
  --test split_rust_path_tokens_path_cases \
  --test split_rust_path_tokens_brace_and_names_cases \
  --test split_rust_path_tokens_helper_cases
```

The package lint is:

```sh
# package/git-policy/cli.container-tests/fixtures/split-rust-path-tokens/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:lint
```

The live TypeScript unit suite at the same revision is:

```sh
# package/git-policy/cli.container-tests/fixtures/split-rust-path-tokens/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-comment-markers-inside-literals.unit.test.ts
```

The corpus holds only pure text answers.
It holds no timings,
temporary paths or machine identifiers,
and no field is normalized.
The only durable index input is each case file and the captured TypeScript sources.
Living Markdown files are left out of the index.
