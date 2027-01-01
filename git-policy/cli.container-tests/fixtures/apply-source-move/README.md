# Apply source move command reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript commands named by the four `native.move.*` BUILD targets before the Rust command adapters existed.

## Boundary and source commit

The captured source revision is `b2d331183bd3312fb277dc2ac5c9ea1e42f05fec`.

The boundary covers the four CLI entry points under `package/git-policy/cli/bin/`:

- `native-move-source-folder.ts` (`native.move.source-folder`,
  entry `source-folder`).
- `native-move-every-source-folder.ts` (`native.move.every-source-folder`,
  entry `every-source-folder`).
- `native-move-source-file.ts` (`native.move.source-file`,
  entry `source-file`).
- `native-move-source-file.ts --every-file` (`native.move.every-source-file`,
  entry `every-source-file`).

The corpus holds one JSON file per case under `cases/`.
Each case records the entry name,
the base fixture name,
the command arguments with the disposable root spelled `<root>`,
the fixture environment additions,
the fixture overlay files,
and the expected normalized outcome.
The outcome holds the process status,
standard output,
standard error,
the recorded stand-in Git argument arrays,
and the complete file,
directory and symlink tree snapshot.

Base trees stand under `bases/` and keep every Rust source as `*.rs.fixture`
and every manifest as `Cargo.toml.fixture` so formatters and discovery do not read them as live crate inputs.
`meta.json.fixture` records the symlinks and extra directories a test materializes beside the copied files.

## Cases

- `source-folder-*`:
  dry run,
  real move with check and commit,
  failed check with rollback,
  dirty tree refusal,
  uncommitted written path refusal,
  message file trimming,
  refused index rollback,
  nothing to move,
  refused unplaced file,
  missing `--source-folder`,
  and missing commit message.
- `source-file-*`:
  named file dry run,
  real named file move with check and commit,
  dirty tree refusal,
  every-file nothing to move,
  absent named file refusal,
  missing choice,
  both choices,
  and files of two folders.
- `every-source-file-*`:
  dry run,
  real move of every misplaced file,
  nothing to move,
  and both choices.
- `every-source-folder-*`:
  dry run,
  real folder sweep,
  dirty tree refusals,
  taken target refusal in a dry run,
  stop at the first refusal,
  unnamed folder status,
  and refused index stop.

## Stand-ins and normalization

The capture used a temporary Node stand-in `git` program in the run scratch folder,
not committed here,
that answered `rev-parse HEAD` with one fixed hash,
`status` from the case environment,
`ls-tree` empty,
and refused `add` and `commit` when the case asked it to.
The check commands are shell built-ins or `printf` with `exit 7`.
Every run used a disposable root,
an isolated `HOME` and `XDG_RUNTIME_DIR`,
and no `DBUS_SESSION_BUS_ADDRESS`.
No live repository source,
branch,
remote or user Git state was touched.

- The disposable root is recorded as `<root>` in arguments,
  output,
  errors and recorded Git argument arrays.
- No other captured text is rewritten.
- The fixed stand-in hash remains literal because it does not vary.
- Object keys follow the capture order and fixture snapshots sort relative paths.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each case ran twice in two separate disposable roots and the normalized JSON was compared byte for byte.
- The capture generator is not committed.

## Limitations

- Option parser refusals that Node throws as uncaught stack traces are left to the existing source-move option parser fixtures.
- The fixtures exercise the command adapters through a stand-in Git and local check commands only.
- Real Git repository state,
  remotes,
  network and host services stand outside this corpus.
