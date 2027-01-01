# Reproducing the source move visibility fixtures

The capture ran at source commit `2d62fe86f14607f7458401a242d814985ab8f450`.
A Node process imported the live TypeScript modules and wrote every case into fresh disposable trees under the run's scratch folder.
The same capture ran twice into two separate output directories.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-visibility/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- -E 'binary(source_move_visibility_captured_cases) | binary(source_move_visibility_fixture_index)'
```

The direct Rust controls run with the same target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-visibility/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- -E 'binary(source_move_visibility_rust_controls)'
```

The live TypeScript unit suite at the same revision is:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-visibility/REPRODUCE.md
node package/git-policy/cli/bin/native-source-folder-move.unit.test.ts
```

The corpus holds visibility scanner,
widening,
link discovery,
link move,
kept link,
taken link name,
collision and retired index cases.
It holds no timings or machine identifiers.
The only normalized field is the disposable fixture root inside rejection sentences,
recorded as `<crate>`.
