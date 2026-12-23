# Reproducing the source move index fixtures

The capture ran from the repository root at source commit `2d62fe86f14607f7458401a242d814985ab8f450`.
A Node process imported the live TypeScript modules,
materialized each case's embedded input files into a fresh disposable folder under the run scratch directory,
and wrote each TypeScript answer.
The same capture ran twice into two separate output directories.
`diff -r` reported no difference.

The committed case file is the durable oracle.
Run it through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-indexes/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- --test source_move_index_cases
```
