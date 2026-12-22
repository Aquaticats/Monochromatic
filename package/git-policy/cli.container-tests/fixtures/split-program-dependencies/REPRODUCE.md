# Reproducing the split program dependencies fixtures

Status:
unapproved and non-final.
The capture ran from the repository root at source commit
`dd1ed45fcae` with Node `v26.15.1`.

The steps that produced this corpus were:

1. Start at the captured source revision in a clean checkout.
2. Import the four assigned TypeScript modules and the shared manifest,
   placement and source modules with Node.
3. Build the round thirteen fixture tree and plant each case's overlay,
   removal or mode change in a fresh disposable root under the run scratch.
4. Record the normalized round thirteen and round eleven readings,
   the direct tree outcomes and the pure helper vectors.
5. Run the same capture a second time into a separate fresh output folder.
6. Compare the two folders with `diff --recursive`.
   Both captures matched byte for byte.
7. Copy one capture into
   `package/git-policy/cli.container-tests/fixtures/split-program-dependencies`
   and add this page and `README.md`.

The capture started no service,
used no network and changed no file outside its scratch output.
The committed case files and `pure-cases.json` are the durable oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-program-dependencies/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- split_program_dependencies
```

The live TypeScript unit suite at the same revision is:

```sh
# package/git-policy/cli.container-tests/fixtures/split-program-dependencies/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
```

The corpus holds no timings or machine identifiers.
The normalized fields are the disposable root as `<root>`,
operating-system error detail as `<os-error>`,
JSON parse detail as `<json-parse-error>` or `<json-error>`.
