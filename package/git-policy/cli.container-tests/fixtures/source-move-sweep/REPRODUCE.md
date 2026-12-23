# Reproducing the source-move sweep fixtures

The capture ran from the repository root at source commit `2d62fe86f14607f7458401a242d814985ab8f450`.
A Node process imported the live TypeScript modules and ran the three commands
against disposable synthetic fixtures under `${HOME}/temp/agent`.
The same capture ran twice into two separate output directories.
`diff -r` reported no difference.
The capture generator is not committed.

The case files are the committed oracle.
Run them through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-sweep/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- source_move_sweep
```

The live TypeScript unit suite at the same revision is:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-sweep/REPRODUCE.md
node package/git-policy/cli/bin/native-move-every-source-folder.unit.test.ts
```

The corpus holds pure function cases,
printer cases and command cases.
It holds no timings or machine identifiers.
The only normalized field is the disposable fixture root,
recorded as `<root>`.
