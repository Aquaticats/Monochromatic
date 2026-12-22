# Reproducing the apply source move command fixtures

The capture ran from the repository root at source commit
`b2d331183bd3312fb277dc2ac5c9ea1e42f05fec`.
A Node process started each live TypeScript command against two separate disposable copies of a base fixture
under `${HOME}/temp/agent`,
with a temporary Node stand-in `git` first on `PATH`,
sterile `HOME` and `XDG_RUNTIME_DIR`,
and no `DBUS_SESSION_BUS_ADDRESS`.
The two normalized outcomes were compared byte for byte.
The capture generator is not committed.

The committed case files are the durable oracle.
Run them through the package test target:

```sh
# package/git-policy/cli.container-tests/fixtures/apply-source-move/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- apply_source_move
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/apply-source-move/REPRODUCE.md
node package/git-policy/cli/bin/native-source-folder-move.unit.test.ts
node package/git-policy/cli/bin/native-source-file-move.unit.test.ts
node package/git-policy/cli/bin/native-move-every-source-folder.unit.test.ts
```

The only normalized field is the disposable root,
recorded as `<root>`.
The stand-in Git hash is fixed and stays literal.
