# Reproducing the source layout fixtures

The capture ran from the repository root at source commit `2d62fe86f14607f7458401a242d814985ab8f450`.
A Node process imported the live TypeScript modules and wrote every case into a fresh disposable folder under
`${HOME}/temp/agent/port-source-layout-for-git-6360-scratch`.
The same capture ran twice into two separate output folders.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-layout/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- source_layout
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/source-layout/REPRODUCE.md
node package/git-policy/cli/bin/native-source-layout.unit.test.ts
node package/git-policy/cli/bin/source-tree-files.unit.test.ts
node package/git-policy/cli/bin/rust-source-file-of-module.unit.test.ts
node package/git-policy/cli/bin/the-layout-blocks-of-the-repository-configuration.unit.test.ts
node package/git-policy/cli/bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts
```

The corpus holds the layout crate,
manifest path,
source tree,
module reader,
layout block,
configuration block and repair library cases.
It holds no timings or machine identifiers.
The normalized fields are the disposable root as `<root>`,
operating-system error text as `<os-error>`
and the JSON parse detail as `<json-error>`.
