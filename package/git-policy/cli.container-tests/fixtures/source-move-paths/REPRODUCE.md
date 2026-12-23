# Reproducing the source move path fixtures

The capture ran from the repository root at source commit `2d62fe86f14607f7458401a242d814985ab8f450`.
A Node process imported the live TypeScript modules
and wrote every case into fresh disposable trees under
`${HOME}/temp/agent/port-source-move-paths-for-git-6360-scratch`.
The capture ran twice into two separate output directories.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-paths/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- source_move_path
```

The corpus holds path rewrites,
include and attribute rewrites,
spelling disagreement refusals,
filesystem walks and new-text cases.
It holds no timings or machine identifiers.
The only normalized field is the disposable fixture root inside `filesToRewrite` paths and rejection sentences,
recorded as `<crate>`.
