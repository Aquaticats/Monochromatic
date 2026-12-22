# Source move composition reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript source move composition before the Rust port.

## Boundary and revision

The captured source revision is `879c2d54de180254dbb6ec76b9501a296f7b9bf3`.

The boundary covers these behavior groups under `package/git-policy/cli/bin/`:

- `moveSourceFolder` from `native-source-folder-move-moving-one-folder.ts`.
- `moveSourceFiles` from `native-source-folder-move-moving-named-files.ts`.
- `planMove` from `native-source-folder-move-planning-the-move.ts`.
- `makeTheMove` from `native-source-folder-move-making-the-move.ts`.
- `refuseDirtyTree` from `native-source-folder-move-refusing-an-uncommitted-tree.ts`.

The corpus holds one case file per operation under `cases/<case>/case.json`.
Each case file records the base fixture,
the options,
optional pre-commit overlay and
post-commit touch,
and the expected normalized outcome.
The expected outcome holds the report or made record,
or the caught refusal name and sentence,
and the complete file,
directory and symlink snapshot of the disposable tree.

Base fixture trees stand under `bases/`.
Every base file keeps a `.fixture` suffix so formatters and discovery do not read it as live crate input.
`meta.json.fixture` records the symlinks a test materializes beside the copied files.
The Rust tests materialize each base in a disposable folder and strip the suffix in that copy.

The `index.json` file names the source commit,
every case and every committed corpus file with its
byte count and SHA-256 digest.
It carries no digest of a Markdown document outside the corpus.

## Cases

- `plan-move-folder`:
  direct `planMove` over the one-target folder fixture.
- `make-the-move-folder`:
  direct `makeTheMove` over the planned one-target move.
- `move-source-folder-dry-run`:
  a dry run reports placements and changes nothing on disk.
- `move-source-folder-real`:
  a real move renames files and links,
  rewrites paths,
  lists and indexes,
  and commits.
- `move-source-folder-rollback-check-failure`:
  a failing check command stops the move and puts every
  written path back.
- `move-source-folder-refuses-missing-message`:
  a real move without a commit message is refused.
- `move-source-folder-refuses-uncommitted-written-path`:
  an uncommitted change in a written path is
  refused before the first write.
- `move-source-folder-refuses-taken-target`:
  a target path that already holds a file is refused.
- `make-the-move-rollback-check-failure`:
  the direct move body rolls back on a failed check command.
- `move-source-files-refuses-absent-named-file`:
  a named file that stands nowhere is refused.
- `move-source-files-refuses-missing-message`:
  a real file move without a message is refused.
- `move-source-files-dry-run`:
  a dry run of a file move reports its sidecar-following placement.
- `move-source-files-real`:
  a real file move leaves the source folder standing,
  merges the target
  index and commits.
- `move-source-files-nothing-to-move`:
  a file move whose rows already match the tree writes nothing.
- `refuse-dirty-tree-dirty`:
  a dirty source root is refused with the restore commands.
- `refuse-dirty-tree-clean`:
  a clean source tree is accepted.

## Normalizations

- The disposable fixture root is recorded as `<root>` in messages,
  paths and file text.
- Every forty-character lowercase hexadecimal Git commit hash is recorded as `<hash>`,
  which covers the initial commit,
  the made commit and the starting commit named by a refusal.
- No other captured text is rewritten.
- Each base tree starts from a real Git repository with an initial commit in a sterile `HOME` and
  `XDG_RUNTIME_DIR`,
  no remote,
  no system configuration and no user configuration.
- Git commit hashes vary with the commit time and are the only normalized nondeterministic field.

## Limitations

- The capture generator is not committed.
- The fixture sources were formatted under the default rustfmt configuration,
  and the replay writes an empty `rustfmt.toml` beside the disposable crate so the repository settings do not reach it.
- The Rust replay uses the captured tree and report bytes as the oracle and the production rustfmt formatter,
  while Git commands still run as real Git commands in the disposable repository.
- The file-move fixture keeps `pub use leaver::Leaver;` directly below `pub mod leaver;` so the shared
  old-index parser's blank-line handling stays outside this composition group's scope.
- No live repository source,
  remote,
  host service or shared state was changed.
