# Assert every ordered folder sweep case fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript every-source-folder command on disposable trees.

## Boundary and source

The captured source tree is at commit
`0b697af5a5f` of the Git wrapper port worktree.
The command under capture is `package/git-policy/cli/bin/native-move-every-source-folder.ts`,
with the unit assertions in
`package/git-policy/cli/bin/native-move-every-source-folder.unit.test.ts`.

The base tree under `bases/sweep` carries inert `.fixture` suffixes for Rust sources and the manifest.
`bases/sweep.meta.json` lists the empty `decided/` and `uses/` folders materialized in the copy.
Each case under `cases/` names its base,
overlay files,
extra directories and links,
then one or more command steps with expected normalized outcomes.

## Cases

- `dirty-tree-two-paths-real`:
  non-dry-run refusal of a modified plus untracked tree before any move.
- `unnamed-real`:
  non-dry-run sweep that lists the unnamed folder,
  finishes named folders,
  exits nonzero,
  and leaves the unnamed folder untouched.
- `refuses-first-folder-placement`:
  real placement-stage refusal at the first folder with no writes or commit.
- `moves-first-then-refuses-second-placement`:
  real move and commit of the first folder before a placement refusal at the second.
- `dirty-tree-below-root`:
  dry run started in `src/native` whose stand-in Git refuses calls below the root.
- `nested-folder-already-target`:
  real parent move after which the nested folder is reported already at its target.
- `second-real-sweep`:
  two chained real sweeps where the second moves nothing and commits nothing.

## Capture and normalization

Each capture ran the live TypeScript command with a closed inert `PATH` holding only symlinks to
Node and `rustfmt`,
an inert Node stand-in `git` recording its argument arrays,
a disposable `HOME` and `XDG_RUNTIME_DIR`,
and no `DBUS_SESSION_BUS_ADDRESS`.
The capture ran twice into separate output folders and `diff -r` reported no difference.

The disposable root is recorded as `<root>` in streams,
calls and expected values.
No timings,
host names,
temporary paths or machine identifiers are recorded.
The capture generator is not committed.

## Limitations

The Rust replay uses the compiled Rust stand-in Git binary and a private shell root-check wrapper
only for `dirty-tree-below-root`.
It exercises no real Git repository,
remote,
service or host setting.
The live placement control reads the checkout through `read_placement` without writing any file.
