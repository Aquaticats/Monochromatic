# Single-file move result fixtures

Captured from the live TypeScript source movers before their Rust replacements were compared.
The captured source revision is `0b697af5a5f776069bcaab1e25d8bbf6fbbafc9d`.

## Boundary

The corpus covers the assertions of `package/git-policy/cli/bin/native-source-file-move.unit.test.ts`:

- `readPlacement` and `readFilesLeaving` on the moved-tree fixture,
  including the missing-folder refusal
- `moveSourceFiles` into a standing folder,
  a new folder,
  and a folder whose index merges
- widening of `pub(super) Beta` in a real move and its dry-run report
- `rewriteText` keeping a staying file's shelf path
- `bracedUseRewritesOf` keeping a staying folder's re-exported names
- the parent `shelf_parent` sweep that moves nothing
- the refusal of an unheld target folder row
- the refusal of a braced use list whose leaves land in two folders
- the sweep versus two named-file moves on the nested allow-list fixture
- the parent inner-folder pass versus the single-file form
- the refusal of an allow-list line naming an emptied nested folder

The base tree under `bases/moved-tree` is the exact tree the TypeScript test's `makeMovedTree` built.
Each base file keeps an inert `.fixture` suffix so formatters and discovery do not read it as live input.
`meta.json.fixture` records the base tree's one symlink.

## Capture

The capture ran the live TypeScript module `native-source-folder-move.ts` with Node 26
and a closed inert search path that held only the fixture's Git stand-in and native copies of Node and rustfmt.
The run parent held the repository's `rustfmt.toml` so the formatter output matches the Rust composition inside this repository.
Each case ran twice in separate disposable trees and the two normalized outcomes had to match byte for byte.
The capture script is kept in the run scratch folder;
it is not committed.

The captured Git stand-in was a Node script that logged each argument array and answered `rev-parse` with the fixed hash in `fixture.json`.
The Rust support replaces that TS-only mechanism with an in-process `RecordingGit` backend that records the same argument arrays.
No Node search path or executable stand-in is needed by the Rust suite.
The expected outcomes keep every recorded Git call,
so the commit words and pathspecs are compared directly.

## Cases

- `readers-moved-tree`:
  missing-folder placement refusal and named `alpha`/`alpha_tests` leaving.
- `move-alpha-to-standing-folder`:
  move one file into a standing folder,
  rewrite readers,
  widen `Beta`,
  and commit.
- `move-alpha-to-standing-folder-dry-run`:
  the same move as a dry run with the widened report and no writes.
- `move-delta-to-new-folder`:
  move one file into a new folder and write its index,
  link and crate-root declaration.
- `move-last-file-out`:
  move the last file of a folder,
  merge its index,
  and drop its crate-root declaration.
- `move-shelf-parent-nothing`:
  sweep the parent folder whose rows target its child folder.
- `move-unheld-target-folder-refused`:
  refuse a row naming a target folder the group file does not hold.
- `move-braced-two-folders-refused`:
  refuse a braced use list whose leaves land in two folders.
- `move-missing-link-emptied-refused`:
  refuse an allow-list line naming an emptied folder under the moved one.
- `rewrite-text-shelf-staying`:
  keep a staying file's `crate::` path under its shelf unchanged.
- `braced-use-staying-folder`:
  keep a braced item whose leaves all stay in a standing folder.
- `nested-allow-list-sweep-and-two-files`:
  compare a sweep with two named-file moves on the nested fixture.
- `inner-folder-pass`:
  compare the parent pass and inner-folder pass with the single-file form.

## Normalization

- Every disposable root path is recorded as `<root>`.
- Every forty-character lowercase hexadecimal commit hash is recorded as `<hash>`.
- Every file,
  directory and symlink in the disposable tree is recorded,
  changed or unchanged.
- No other captured text is rewritten.

## Limitations

- Rust tests use the production `PlainRustFormatter`,
  so their output matches the capture only inside a tree that inherits the repository's `rustfmt.toml`.
- The capture records the fixed commit message the TypeScript test's helper supplied,
  not a commit made by real Git.
- The corpus covers one-file moves and the named comparison fixtures;
  it is not a general mutation campaign.
