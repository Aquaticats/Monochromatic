# Reproducing the source-move allow-list fixtures

The capture ran from the repository root at source commit `8beea230590c9e5d389db7ae72e403ca8d77de26`.
A Node process imported the live TypeScript allow-list family
and ran every case twice into two separate temporary output folders.
`cmp` reported no byte difference between the two `cases.json` files.
The capture helper is deliberately not committed.

The committed corpus is replayed through the Rust package test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-allowlist/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- source_move_allowlist
```

The fixture suite materializes each filesystem case in a disposable folder under the package's `target` directory,
creates the recorded files and symlinks,
and removes that folder after the case.
It never runs the mover command
and never touches `package/git-policy/cli/src`.

The only normalized fields are the ones `README.md` lists:
ordered map and set encodings,
sorted output map keys,
sorted `sourceFoldersInside` set output,
and the source sentinel spelling.
No timings,
host names or machine identifiers are recorded.
