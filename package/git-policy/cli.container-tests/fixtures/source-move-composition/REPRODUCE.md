# Reproducing the source move composition fixtures

The capture ran from the repository root at source commit `879c2d54de180254dbb6ec76b9501a296f7b9bf3`.

A Node 26 process imported the live TypeScript modules `native-source-folder-move.ts`,
`native-source-folder-move-planning-the-move.ts` and `native-source-folder-move-making-the-move.ts`.
It wrote each base fixture into two separate disposable folders under the run scratch directory.
Each folder became a fresh local Git repository with an empty remote list,
a sterile `HOME` and `XDG_RUNTIME_DIR`,
and one initial commit.
The case ran once in each folder and the two JSON outcomes were compared byte for byte.
Any difference stopped the capture.
The capture generator is not committed.

The committed case files are the durable oracle.
Run them through the package test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-composition/REPRODUCE.md
pants --no-pantsd test //package/git-policy/cli.container-tests:test.selected -- source_move_composition
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-composition/REPRODUCE.md
node package/git-policy/cli/bin/native-source-folder-move.unit.test.ts
node package/git-policy/cli/bin/native-source-file-move.unit.test.ts
```

The only normalized fields are the disposable root,
recorded as `<root>`,
and forty-character lowercase Git commit hashes,
recorded as `<hash>`.
