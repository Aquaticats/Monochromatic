# What a failed worktree removal leaves today

**Unapproved and non-final.**
A round measured this;
only the project's owner declares what a removal may delete.
Every number here was read from the main checkout's repository on 2026-12-08,
without writing,
moving or deleting a record or a folder.

The subject is the state the step `src/worktree/worktree_removal_a_folder_a_failed_removal_left.rs` is about:
a whole-worktree removal record stands in the queue's `failed` folder,
the folder the record names still stands,
and no registration of the repository serves that path.
The step keeps such a folder and names it once,
because the proof that the folder is still the worktree's lived beside the registration and inside
the worktree's own Git directory,
and both are gone with the registration.
Whether such a folder may be deleted on the strength of the record is the owner's question,
and this page is its measurement.

## The five folders, by the last component of their path

The condition was the step's own:
a record of kind `subvolume-delete` under `refs/worktree/cli-git-service/worktree-remove` in `failed`,
whose `parent` is an absolute path holding a directory,
whose `.git` pointer does not exist,
and whose path no registration under `<common>/worktrees` names.
Five folders met it.

A file is counted once,
in this order:
covered by the repository's ignore rules,
asked with the path relative to the folder's top (asked with the full repository-relative path,
every file under `.claude/worktrees/` is covered by `.gitignore:194:/.claude/` whatever it holds);
bytes equal to the blob `origin/main` holds at the same path relative to the folder's top;
every other file,
which is the set a deletion could lose.
Sizes are the sum of the files' own bytes.

### `pi-mpm-shadow-cli-a-source-guard-holds-the-process-table-seam-out-of-the-release-and-clippy-judges-both-arms`

- 8532.9 MiB,
  71239 files;
  record written 2026-12-08T16:54:41Z.
- 45865 ignored,
  23886 equal to `origin/main`,
  **1488 every other**.
- Every other,
  examples:
  `monochromatic-lint.config.jsonc`,
  `package/music-player/design/questions/render/search-page-open-results-dark-wide.png`,
  `package/music-player/design/questions/render/command-md3-i2-light-compact.png`,
  `package/music-player/design/questions/render/search-e2-complete-14-results-inner-light-s200.png`,
  `package/music-player/design/questions/render/dark-dynamic-coral-zoned-dynamic.png`.

### `pi-git-policy-cli-a-push-github-refuses-with-gh009-is-tried-again-until-it-lands-and-every-other-hook-decline-stays-final`

- 5795.2 MiB,
  31848 files;
  record written 2026-11-30T07:08:55Z.
- 20085 ignored,
  6081 equal to `origin/main`,
  **5682 every other**.
- Every other,
  examples:
  `toolchain.plan.jsonc`,
  `.gitignore`,
  `rust-catalog.toml`,
  `pnpm-workspace.yaml`,
  `monochromatic-git-policy-cli.config.jsonc`.

### `pi-git-policy-cli-no-wait-in-the-binary-controls-of-the-commit-service-is-given-no-bound`

- 4642.5 MiB,
  76683 files;
  record written 2026-12-08T16:53:49Z.
- 45022 ignored,
  29139 equal to `origin/main`,
  **2522 every other**.
- Every other,
  examples:
  `monochromatic-lint.config.jsonc`,
  `doc/planning/cli-git-source-layout-groups.json`,
  `doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`,
  `doc/troubleshooting/strata-devices-omits-a-drive-mounted-under-var-mnt-because-gvfs-hides-it.md`,
  `doc/troubleshooting/dolphin-window-loses-its-session-bus-connection-and-cannot-open-files.md`.

### `pi-git-policy-cli-mains-tip-builds-for-every-target-and-its-test-targets-run-whole-after-the-merges-of-the-early-afternoon-of-2026-12-08`

- 692.1 MiB,
  17648 files;
  record written 2026-12-08T22:03:16Z.
  429 MiB of disk by `du -sm`.
- 17618 ignored,
  30 equal to `origin/main` (`SECURITY.md`,
  `.idea/fileColors.xml`,
  `.idea/kotlinc.xml`,
  `.idea/mise.xml`,
  `.idea/gradle.xml`),
  **0 every other**.

### `pi-git-policy-cli-no-wait-in-the-binary-folders-test-support-files-is-given-no-bound`

- 571.5 MiB,
  15662 files;
  record written 2026-12-08T17:05:31Z.
- 11161 ignored,
  4501 equal to `origin/main`,
  **0 every other**.

### Totals

- **5 folders,
  20234.2 MiB by their files' bytes,
  213080 files.**
- 139751 covered by the ignore rules,
  63637 holding the bytes `origin/main` holds at the same path,
  **9692 every other file**.
- 9682 of those 9692 stand in the three largest folders;
  the folder the found state names (the fourth above) holds none of them.

## The line the commit service writes, by day

`journalctl --user --identifier=monochromatic-git-policy-cli-service --no-hostname --output=cat`,
asked day by day,
for the line `could not be deleted: the worktree was left in place`:

- 2026-12-02:
  none.
  2026-12-04,
  05,
  06 and 07:
  none.
- 2026-12-03:
  17 lines naming 17 folders,
  all of them `ssg-aquati-cat-…` (16) and `music-player-android-app-playback-resumption-on-the-device-2026-12-03`.
- 2026-12-08:
  8 lines naming 8 folders,
  among them the third,
  fourth and fifth folders above.

So the line was written on **2 of the last 7 days,
25 lines and 25 folders in all**.
Today's queue holds 5 records that meet the step's condition,
because a folder removed later,
or one whose record was settled another way,
leaves the journal's count higher than the folders that stand.

## What one speaking command decodes in `failed`

These counts describe 2026-12-08.
At 2026-12-13T03:54:50+00:00,
Codex recorded the change to the retry in `fd3c0f842c`.
It too selects `subvolume-delete-` names before opening files.
The notice and retry still read the candidates separately.
See the [retry measurements](../../../../doc/troubleshooting/git-status-opens-unrelated-failed-jobs.md).
Owner review remains open.

The folder holds 1439 records on this machine (relink 1123,
push 125,
review 83,
subvolume-delete 46,
trash 30,
prewarm 22,
maintenance 10),
and nothing trims it.
One speaking command decodes:

- **before this step read by name:
  2878 records** — `requeue_removals_an_earlier_release_refused` reads every record,
  and this step read every record a second time;
- **after:
  1485 records** — the requeue's 1439,
  and the 46 whose name begins `subvolume-delete-`,
  which is what the record names allow:
  the name separates a removal from a relink,
  a push,
  a review,
  a trash,
  a prewarm and a maintenance item,
  and only the reference inside a `subvolume-delete-`
  record separates a whole-worktree removal from a renamed subvolume's leaving.

## A pipe counts as a reader, so an agent's command spends the sentence

The step runs only on a command whose standard error "carries its words":

- `src/invocation/wrapped_command_notices_snapshots_and_manual_push.rs:226-227` computes
  `silent` from `is_machine_read(...)` and `standard_error_carries_its_words()`,
  and `:243` returns
  before the step,
  which is called at `:315-321`;
- `src/foundation/standard_error_a_reader_can_read.rs:50` asks `carries_its_words(&std::io::stderr())`,
  `:69` answers `!is_the_null_device(&fstat)`,
  and `:90-98` answers true only for a character device whose `st_rdev` equals `/dev/null`'s.

A pipe is a FIFO,
not a character device,
so an agent's command counts as a reader:
it prints the sentence into its captured standard error and the record goes with it,
and a person then sees nothing on any later command.
This is named for the owner's question;
the step now also keeps the
sentence in the journal (`foundation/a_line_a_command_printed_once_kept_in_the_journal.rs`),
so the line survives a capture that nobody reads.
