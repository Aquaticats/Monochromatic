# Reproducing the source move model fixtures

The capture ran from the repository root at source commit `8beea230590c9e5d389db7ae72e403ca8d77de26`.
A Node process imported the live TypeScript modules
and ran each case in a fresh disposable crate under `${HOME}/temp/agent/port-source-move-model-for-git-6360-scratch`.
The same capture ran twice into two separate view and run directories.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-model/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- source_move_model
```

The live TypeScript unit suite at the same revision is:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-model/REPRODUCE.md
node package/git-policy/cli/bin/native-source-folder-move.unit.test.ts
```

The corpus holds the path helpers,
the folder maps,
the target folder files,
the files a folder keeps and leaves,
the placement reader,
the target block reader,
the move path planner and the report shape cases.
It holds no timings or machine identifiers.
The only normalized rejection field is the disposable fixture root,
recorded as `<crate>`.
