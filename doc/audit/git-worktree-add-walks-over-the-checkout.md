# Which walks over the whole checkout does git worktree add repeat

Unapproved and non-final.
Written by Claude on 2027-01-01T01:52:10-05:00.
Decided by none.
Owner acceptance,
rejection or edit:
none.
Checked by Claude with the commands and source lines named here.
Read the worktree of branch `docs/git-policy-cli-which-walks-over-the-checkout-a-new-worktree-repeats`.
Read commit `13d45bb30c2`.
Revised by Claude on 2027-01-01T06:26:11-05:00 for commit `46fcbcd9d40`:
rows 1,
2,
3 and 6 now name the one source status the ZFS preflight asks.
No program file was changed in the first writing;
the revision names the program change in its own commit.

## What an ordinary add runs

The wrapper's one Git add is `git worktree add --no-checkout --lock --reason <sentence> <slot> <commit-ish>`,
from `add_git_words.rs:7` and `add_git_words.rs:28`.
`--no-checkout` means Git's own add walks no checkout;
the wrapper fills the mounted clone later.
The rows here are the whole-checkout walks of an ordinary successful ZFS add,
in the order the runner makes them.
The runner's order is `add_route_run.rs:187` (`zfsPreflight`),
`add_route_run.rs:329` (`continue_the_phase`),
`add_route_run.rs:333` (`run_proof_attempts`),
and `add_route_run.rs:354` (`finish_the_add`).
The new order in `add_proof_attempts.rs:132` to `add_proof_attempts.rs:203` is `zfsSnapshot`,
`zfsClone`,
`zfsOriginSnapshotMount`,
`zfsCaptureFromSnapshot`,
`zfsMount`,
and `zfsFill`.
An older root half takes the capture before the snapshot (`add_route_steps_snapshot_and_capture.rs:57`),
which is the one order difference noted at the capture row.

Not counted here are steps that read no checkout directory or tracked path:
configuration and ignore queries,
the registration scan of `<common>/worktrees`,
`git diff-index --cached --quiet` (its measured run had 128 `getdents64` and 230 `newfstatat`),
`git check-attr --all -z --stdin` and `git ls-tree -r -l` (Git reads index and object store,
not checkout entries),
`git checkout-index --force -u -z --stdin` (only fenced paths;
none on a source with no conversion rule),
`check_the_written_paths` (only paths the fill wrote),
`remove_snapshot_placeholders` (only folders holding worktrees),
and the package repair commands (`pnpm`,
`cargo metadata`,
`chromapm`),
which are other programs.
Walks of an interrupted add's kept clone (`add_proof_fresh_clone.rs:301`,
`add_proof_fresh_clone.rs:364`,
`add_proof_untouched_clone.rs:379`) are settling paths,
not an ordinary add,
and are left out.

## How the counts were taken

The subject checkout is this worktree at commit `13d45bb30c2`.
`git ls-files -z` lists 63,941 tracked paths in 10,616 directories including the root.
Its index is `DIRC` version 2 with 63,941 entries and 11,165,871 bytes.
Before the measurements the index carried `UNTR` at offset 10,604,353 and no `FSMN`,
`EOIE`,
`IEOT` or `sdir`.
The repository config has `core.untrackedCache=true` and `core.fsmonitor=false`.
`git version 2.98.0` is the Git under test;
the `git` in `PATH` is `monochromatic-git-policy-cli 0.6.1-alpha.157` forwarding to real Git,
and counts come from all traced forks of commands started in this worktree.
Git counts are `strace --summary-only --follow-forks` runs.
Cold counts use `-c core.untrackedCache=false` or a listing command that never reads the cache.
Program walk counts are derived from the source loops and the 63,941-entry index,
except the leave-out walk,
whose counts come from the wrapper's add timing record `leaveOutFoldersListed` 26,382,
`leaveOutEntriesListed` 183,603,
and `leaveOutEntryLookups` 26,793 in the main checkout's add of 2027-01-01T06:40:50Z.
No wall time is compared here,
because host load and page cache decide it.
Counts are calls,
not times.

## The walks, in order

### 1. Source untracked answer in preflight

- Doing this:
  No separate untracked listing runs in the ZFS preflight.
  `source_by_status` (`worktree_snapshot_source_by_status.rs:90`) calls `changed_paths`
  (`worktree_snapshot_source_changed_paths.rs:297`) once and reads the untracked names from that status output.
  `scan_for_untracked_file_awaiting` (`worktree_clean_untracked_scan.rs:192`) still runs
  for the removal and conversion cleanliness checks and for the ladder's own source check,
  through `check_clean` (`worktree_clean.rs:356`) and `check_clean_parts_awaiting`
  (`worktree_clean.rs:161`),
  but not through `preflight_the_add`.
- Question:
  Does the source hold an untracked file that no ignore rule covers?
- Entries looked at:
  No calls of its own in the preflight.
  The status in row 3 walks the folders once when the repository has no untracked cache;
  when the repository has one,
  its cached folder answers are used.
  `wt-status.c:816` to `wt-status.c:818` sets `DIR_SHOW_OTHER_DIRECTORIES` and `DIR_HIDE_EMPTY_DIRECTORIES`,
  the same collapse `ls-files --directory --no-empty-directory` gives,
  and `wt-status.c:825` sets `dir.untracked = istate->untracked`.
  The old preflight's counted cold run made 21,358 `getdents64`,
  16,440 `openat`,
  10,759 `fstat`,
  252 `statx`,
  228 `newfstatat` and 123 `readlink` calls.
- Earlier answer:
  The status of row 3 answers it in the same run that names every untracked path.
- What could change:
  The source is shared,
  so another session can add an untracked file after this status.
- Why it is here:
  Only Git's ignore rules tell an untracked file that matters from one it ignores,
  and the status of row 3 already asks them.
  `dir.c:2998` returns no untracked cache for `git ls-files`,
  while the status at `wt-status.c:825` uses the repository's `UNTR` cache when present.

### 2. Source tracked answer in preflight

- Doing this:
  No tracked-file stat walk runs in the ZFS preflight.
  `source_by_status` reads the index and the tree of `HEAD` in process through `read_state`
  (`worktree_clean_state.rs:500`),
  keeps the in-memory index/tree and flag refusals `index_differs_from_tree` (`worktree_clean_tracked_proof.rs:72`) and
  `entry_a_reset_cannot_undo_of` (`worktree_clean_tracked_proof.rs:336`),
  and takes whether a tracked file differs from its index entry from the status of row 3.
  `check_tracked` (`worktree_clean_tracked_proof.rs:199`) into `tree_refusal`
  (`worktree_clean_tree_walk.rs:68`) still runs for the removal and conversion checks
  and for the ladder's own source check,
  not through `preflight_the_add`.
- Question:
  Does each tracked file still hold the size,
  times,
  inode,
  owner,
  group and mode its index recorded,
  and does the index differ from the tree of `HEAD`?
- Entries looked at:
  No `lstat` calls of its own in the preflight.
  The status of row 3 makes its own tracked stat sweep:
  `run_diff_files` at `wt-status.c:662` calls `ie_modified` (`read-cache.c:580`) for each index entry,
  and `wt-status.c:708` calls `run_diff_index` for the index-against-`HEAD` question.
  The old preflight's walk made 63,941 `lstat` calls on this worktree's clean checkout.
- Earlier answer:
  The status of row 3 answers the file question and the index-against-`HEAD` question.
  The in-memory index flags and gitlinks are read from the same index bytes that source carries,
  before the status answer is used.
- What could change:
  The source is shared,
  so another session can edit a tracked file after this status.
- Why it is here:
  `worktree_clean_tree_walk.rs:42` says the comparison catches a source that changed while a snapshot was taken,
  so the same comparison still runs against the snapshot's files.
  `worktree_clean_tracked_proof.rs:232` says the index and `HEAD` tree are compared first,
  then every tracked file by stat data or content.

### What `git status` answers for each reason the tracked proof had

- Another inode,
  owner or group with equal size and times:
  `match_stat_data` compares inode and owner/group at `statinfo.c:83` to `statinfo.c:89`
  (called at `read-cache.c:481`),
  but `ie_modified` calls `ce_modified_check_fs` at `read-cache.c:626`,
  which hashes a regular file's bytes at `read-cache.c:430` to `read-cache.c:433`
  and returns unchanged when the bytes agree.
  The old proof returned `StatStale`,
  a restorable refusal,
  so the add served the source and printed no source sentence;
  the status's content answer gives the same add outcome.
- A file written within the same second as the index (racy):
  `is_racy_stat` at `read-cache.c:492` to `read-cache.c:501` and `read-cache.c:570` to
  `read-cache.c:575` hashes such a file by content through `ce_modified_check_fs`.
  The old `Racy` refusal was restorable and printed no source sentence;
  the status's answer gives the same add outcome.
- `assume-unchanged` and `skip-worktree`:
  `ie_match_stat` returns 0 for `CE_VALID` and skip-worktree at `read-cache.c:537` to `read-cache.c:540`,
  and `run_diff_files` skips them at `diff-lib.c:226` and `diff-lib.c:243`.
  Status answers nothing for them,
  so the source check keeps the exact in-memory refusals from the index flags
  (`worktree_clean_tracked_proof.rs:72` and `worktree_clean_tracked_proof.rs:336`).
- A submodule:
  `ce_match_stat_basic` treats a gitlink as changed only when its worktree shape or its
  `HEAD` commit differs at `read-cache.c:470` to `read-cache.c:476`,
  and a clean submodule is reported by neither side.
  The source check keeps the exact index and tree gitlink refusal in process.
- A tracked path that became a folder or a link:
  `ce_match_stat_basic` reports a regular file replaced by a non-file at `read-cache.c:457`
  and a link's type change at `read-cache.c:465` to `read-cache.c:468`;
  `check_removed` at `diff-lib.c:42` to `diff-lib.c:74` reports a blob turned into a directory
  as removed,
  so status names the path with ` D` or ` T`.
  The source check keeps the directory question of row 6,
  asking it only of the tracked paths status named.
- `core.trustctime`,
  `core.checkStat` and `core.fileMode` set to something else:
  `environment.c:327` to `environment.c:345` reads them,
  and `match_stat_data` applies them at `statinfo.c:69` to `statinfo.c:101`;
  `ce_match_stat_basic` skips the executable bit when `core.fileMode` is false at `read-cache.c:461`.
  Status can therefore pass over a changed ctime,
  inode,
  owner,
  group or exec bit.
  The old answers those fields refused were restorable and printed no source sentence,
  and the clone fill's content walk compares the strict stat fields and settles the file before reset.
  The flags and unreadable shapes still refuse in process.
- A repository with a split or a sparse index:
  Git reads a split index through `tweak_split_index` at `read-cache.c:1958` to
  `read-cache.c:1978` and a sparse index at `read-cache.c:2211` to `read-cache.c:2220`,
  and status answers both.
  The source check still reads the index through `read_state`,
  whose `parse_index` refuses `link` and `sdir`,
  so both keep the same `Unreadable` refusal as before.

### Calls before and after in the preflight

On this worktree at commit `309273c2ad7` (64,122 tracked paths,
`core.untrackedCache=true`),
`strace --summary-only --follow-forks` over the Git commands plus the derived program `lstat`
loop of the index gave these file and folder calls:
`getdents64`,
`newfstatat`,
`openat`,
`fstat`,
`statx` and `readlink` added together.

- Clean source:
  before 51,983 from the row 1 `git -c core.untrackedCache=false ls-files --others --exclude-standard --directory --no-empty-directory -z`
  and 64,122 program `lstat` calls of row 2,
  116,105 together;
  after 87,285 from the one status,
  and 0 program `lstat` calls,
  87,285 together.
- Source with an untracked file:
  before 51,989 from row 1,
  87,274 from the row 3 status and 64,122 program `lstat` calls of row 2,
  203,385 together;
  after 87,263 from the one status,
  and 0 program `lstat` calls,
  87,263 together.
- Source with a changed tracked file:
  before 51,982 from row 1,
  87,272 from the row 3 status,
  64,122 program `lstat` calls of row 2 and 64,122 program `lstat` calls of row 6,
  267,498 together;
  after 87,272 from the one status and 1 program `lstat` call of row 6,
  87,273 together.

### 3. Source status for every preflight source

- Doing this:
  `changed_paths` (`worktree_snapshot_source_changed_paths.rs:297`) starts
  `git --no-optional-locks status --porcelain=v1 -z --untracked-files=normal --no-renames`
  at `worktree_snapshot_source_changed_paths.rs:304` to `worktree_snapshot_source_changed_paths.rs:312`.
  `source_by_status` calls it once for every source the ZFS preflight checks,
  clean or not,
  through `preflight_the_add` (`add_preflight.rs:134`) and
  `source_or_dirty_with_tracked_proof` (`worktree_snapshot_source.rs:233`).
  The status's output supplies the tracked changed names,
  the untracked names,
  and the tracked paths whose directory shape row 6 asks.
- Question:
  Which tracked paths are changed,
  which paths are untracked,
  and which tracked paths need the directory question?
- Entries looked at:
  The cold command is `git -c core.untrackedCache=false --no-optional-locks status`.
  It runs with `--porcelain=v1 -z --untracked-files=normal --no-renames`.
  Its calls were 74,925 `newfstatat`,
  21,262 `getdents64`,
  16,328 `openat`,
  10,728 `fstat`,
  169 `statx`,
  and 100 `readlink` calls.
  With the `UNTR` cache present the same status made 85,503 `newfstatat`,
  31 `getdents64`,
  278 `openat`,
  169 `statx`,
  125 `fstat`,
  and 101 `readlink` calls.
  The cache removes directory reads;
  it does not remove the tracked stat sweep.
- Earlier answer:
  No.
  The preflight no longer runs rows 1 and 2 before it;
  this one status is the source's first whole-checkout ask.
- What could change:
  The source is shared,
  so another session can change or stage a path after this status.
- Why it is here:
  `worktree_snapshot_source_changed_paths.rs:279` says only Git's own status
  tells a real change from a stale record of file times.
  The same comment at `worktree_snapshot_source_changed_paths.rs:284` says the read takes no optional lock,
  so it never disturbs the checkout a person works in.
  The read leaves the repository's own untracked cache in charge
  and writes no index.

### 4. Untracked folder attributes search on the source

- Doing this:
  `an_untracked_folder_may_hold_an_attributes_file` in
  `worktree_snapshot_source_attributes_in_untracked_folders.rs:114`,
  called from `changed_paths` at `worktree_snapshot_source_changed_paths.rs:336`.
- Question:
  May a wholly untracked folder that status named hold a `.gitattributes` file?
- Entries looked at:
  0 on this clean worktree,
  because status names no untracked folder.
  Otherwise one `readdir` per folder and one entry count per file below the status-named untracked folders,
  capped at 66,813 entries by `worktree_snapshot_source_attributes_in_untracked_folders.rs:96`.
  The cap's comment at line 86 records one main-checkout `git ls-files --others`
  visiting 66,813 paths in 10,223 folders on 2026-12-25.
- Earlier answer:
  No.
  Row 3's status names an untracked folder as one name and never looks inside it.
- What could change:
  The source is shared,
  so another session can create `.gitattributes` in the folder.
- Why it is here:
  `worktree_snapshot_source_attributes_in_untracked_folders.rs:4` says status names such a folder and none of its files,
  and the restore refuses an untracked `.gitattributes` wherever it stands.
  The search starts Git again only when a file stands there or the search could not tell.

### 5. Untracked attributes fallback listing on the source

- Doing this:
  `untracked_attributes_files` (`worktree_snapshot_source_changed_paths.rs:365`) starting
  `git --no-optional-locks ls-files --others --exclude-standard -z -- :(glob)**/.gitattributes`
  at `worktree_snapshot_source_changed_paths.rs:373` to `worktree_snapshot_source_changed_paths.rs:384`,
  called at `worktree_snapshot_source_changed_paths.rs:341` only when row 4 returns true.
- Question:
  Does Git's own ignore rule count any untracked `.gitattributes` file?
- Entries looked at:
  0 on this clean worktree.
  When invoked it walks the checkout without `--directory`;
  the measured stand-in with the same flags and no pathspec is
  `git -c core.untrackedCache=false ls-files --others --exclude-standard -z`,
  which made 21,357 `getdents64`,
  16,437 `openat`,
  10,757 `fstat`,
  251 `statx`,
  228 `newfstatat`,
  and 129 `readlink` calls.
  The fallback adds a glob pathspec,
  so its own directory count is not measured here.
- Earlier answer:
  No.
  Row 4 knows no ignore rule and returns only "may hold".
- What could change:
  The source is shared,
  so another session can add or ignore `.gitattributes`.
- Why it is here:
  `worktree_snapshot_source_changed_paths.rs:359` says only Git's ignore rules
  can say whether a file below an untracked folder counts.

### 6. Restore-shape directory check on the source

- Doing this:
  `a_directory_where_the_index_records_a_file` in `add_source_the_restore_cannot_prove.rs:169`,
  called from `reasons_the_restore_cannot_prove_when` at `add_source_the_restore_cannot_prove.rs:126`.
  It reads the tracked paths from the status of row 3 and returns without a walk when none is named;
  otherwise it walks the index entries in order and `lstat`s only those named paths.
- Question:
  Does a tracked path hold a directory instead of the file the index records?
- Entries looked at:
  0 on this clean worktree.
  When status names one changed tracked path,
  it makes at most one `lstat` call per status-named tracked path and stops at the first directory.
  The old preflight made up to 63,941 `lstat` calls and stopped at the first directory.
- Earlier answer:
  The status of row 3 names every tracked path whose file differs,
  including a path that became a directory (`diff-lib.c:42` to `diff-lib.c:74` reports it removed).
  The question remains because status names the path as changed,
  not whether it is a folder.
- What could change:
  The source is shared,
  so another session can replace a tracked path with a directory after status.
- Why it is here:
  `add_source_the_restore_cannot_prove.rs:160` says a directory at a tracked path cannot be removed as a file or link,
  so the restore would end;
  `add_source_the_restore_cannot_prove.rs:101` says a passed tracked proof already compared every entry,
  so asking again would be the same walk a second time.

### 7. Nested repository walk in untracked folders on the source

- Doing this:
  `repositories_the_clean_keeps_untracked` in `add_source_the_restore_cannot_prove.rs:243`,
  calling `repositories_beneath` in `command_clean_nested_repositories.rs:242`.
- Question:
  Does an untracked directory that status named hold a `.git` entry,
  or a bare repository that `git clean --force -d` keeps?
- Entries looked at:
  0 on this clean worktree.
  Otherwise one `readdir` per directory below each untracked folder that status named,
  plus one `symlink_metadata` of `.git` per directory;
  the count is conditional on what row 3 named and was not straced.
- Earlier answer:
  No.
  Row 4 walked the same untracked folders for `.gitattributes` but recorded no `.git` entry.
- What could change:
  The source is shared,
  so another session can create a repository there after row 3.
- Why it is here:
  `add_source_the_restore_cannot_prove.rs:223` says `git clean --force -d`
  keeps every directory with its own `.git` entry,
  and the restore proof would name it as still untracked.
  `add_source_the_restore_cannot_prove.rs:229` says the untracked names
  are the ones status listed and this question starts no Git process.

### 8. Frozen capture of the source or the snapshot

- Doing this:
  `capture_the_source` (`add_capture.rs:387`) into
  `capture_the_source_with` (`add_capture.rs:392`) through the shared walker and
  `examine_one_path` (`add_capture_tree.rs:193`) and `read_facts` (`add_capture_tree.rs:311`).
  In today's order `step_capture_from_the_snapshot` calls it at `add_route_origin_snapshot_capture.rs:116`.
  With an older root half `write_the_capture` calls it at `add_route_steps_capture_before_the_snapshot.rs:92`.
- Question:
  What are every tracked path's kind,
  size,
  times,
  execute bit,
  link target and needed content digest at the capture instant?
- Entries looked at:
  63,941 `lstat` calls through `entry_metadata_at`,
  one per captured entry,
  plus one content read for each path whose stat data does not vouch for it or that is in the racy set.
  The `lstat` count is derived from the source loop and the index;
  the digest count is not counted in this audit.
- Earlier answer:
  No earlier walk kept per-path facts.
  The preflight status and index flags only accepted or refused the source.
- What could change:
  In today's order the captured tree is the read-only snapshot.
  In the older order the captured tree is the live source,
  which another session can change while the walk runs.
- Why it is here:
  `add_capture.rs:8` says a snapshot and a clone are taken after the capture,
  so a write between them would otherwise reach the new worktree unproven.
  `add_route_origin_snapshot_capture.rs:33` says the snapshot is immutable,
  so the capture describes the very bytes the clone was made from,
  and a commit or edit in the live checkout no longer refuses the copy.
  `add_route_steps_snapshot_and_capture.rs:7` records the owner's choice of 2026-12-25
  to read the capture from the snapshot itself.

### 9. Frozen proof of the mounted clone

- Doing this:
  `prove_the_clone` (`add_frozen_proof.rs:66`) into
  `prove_the_clone_with_worker_count` (`add_frozen_proof.rs:87`) through the same shared walker,
  called as `prove_clone_beside` (`add_fill_leave_outs.rs:56`) from
  `fill_the_clone_telling_a_proof_refusal` (`add_fill.rs:151`) at `add_fill.rs:193`.
- Question:
  Does the mounted clone's copied index equal the captured index,
  and does every tracked path equal the capture's kind,
  size,
  times,
  execute bit and link target,
  with bytes equal to the captured digest where one was recorded?
- Entries looked at:
  63,941 `lstat` calls,
  one per captured entry,
  plus one content read for each captured digest.
  The digest count is not counted in this audit.
- Earlier answer:
  Row 8 captured the same paths from the snapshot in today's order.
  A ZFS clone of that snapshot inherits those blocks and metadata,
  and the clone is private until it is handed over,
  so nothing between row 8 and this walk changes a clone path.
  This walk repeats row 8's answer for the clone.
- What could change:
  Nothing outside the wrapper,
  while the clone is private.
  The source is shared,
  but the clone was cut from the immutable snapshot and does not read the source again.
- Why it is here:
  `add_frozen_proof.rs:6` says the snapshot is one instant,
  and a write between the capture and the snapshot moves a file after the capture and before the clone exists,
  so only the clone's own bytes can settle it.
  That reason names the older live-capture order.
  In today's order `add_route_origin_snapshot_capture.rs:33` has already removed that window.

### 10. Leave-out walk of the clone

- Doing this:
  `worktree_trash_leave_out_walk::walk_for_left_out` (`worktree_trash_leave_out_walk.rs:400`),
  through `prune_snapshot_beside_destination_with` (`worktree_trash.rs:196`) and
  `prune_snapshot_with` (`worktree_trash.rs:241`) at `worktree_trash.rs:273`.
  It runs inside `leave_out_the_clone` (`add_fill_leave_outs.rs:62`),
  which `add_fill.rs:259` calls as `zfsLeaveOuts`.
- Question:
  Which directories of the clone are other checkouts,
  caches,
  run records or package build state that the new worktree must not carry?
- Since 2027-01-01 (not in the installed build the counts below come from):
  The walk begins at the untracked and ignored folders the clone's own `git status` names,
  asked by `clone_questions` (`add_fill_leave_outs.rs`) before anything in the clone moves,
  and reads those folders,
  the folders that lead to them and the folders inside them.
  A folder that holds only tracked files is not read.
  The restore uses the same answer again instead of asking Git a second time
  (`clone_changed_since_questions`,
  `add_fill_restore_clone_changes.rs`):
  it looks at the change time of each folder that holds a tracked,
  untracked or ignored path,
  lists the changed ones,
  and asks Git again when one holds a name nobody knew,
  or when it cannot look.
  Without that look the clean would delete what somebody writes into the new worktree in between.
- Entries looked at:
  The wrapper's add timing record of 2027-01-01T06:40:50Z reports
  `leaveOutFoldersListed` 26,382 (`read_dir` per folder),
  `leaveOutEntriesListed` 183,603 entries,
  and `leaveOutEntryLookups` 26,793 directory metadata calls.
  The timing record is the counted run;
  no strace of this program walk was made here.
- Earlier answer:
  No.
  Rows 8 and 9 walked tracked paths only and read no directory entries;
  they could not name ignored files,
  build state or another checkout.
- What could change:
  The clone is private until it is handed over,
  so only the wrapper's earlier move steps change its tree.
  The package leave-out answer comes from `chromapm` and the source index.
- Why it is here:
  `worktree_trash.rs:12` says a snapshot carries everything,
  so the leave-out is a removal.
  `worktree_trash.rs:14` records unlinking about 495 thousand entries takes 14 s,
  while renaming 480 directories into one trash takes 1.6 s,
  1.2 s of which is the walk,
  and the rename keeps the new worktree final at once.

### 11. Clean list of untracked paths on the clone

- Doing this:
  `stage_questions` in `worktree_dirty_restore_stage_git_questions.rs:408`,
  through `stage_questions_awaiting` at `worktree_dirty_restore_stage_git_questions.rs:439`,
  starting `git ls-files --others --exclude-standard --directory -z`
  from `UNTRACKED_WORDS` at `worktree_dirty_restore_stage_git_questions.rs:283` to line 289.
  It is the `zfsCleanList` step at `add_fill_restore.rs:125` to line 128,
  inside `restore_and_name_what_was_kept` (`add_fill_restore.rs:112`).
- Question:
  Which untracked paths and empty folders will `git clean --force -d` remove?
- Entries looked at:
  Before this change,
  the counted cold run
  `git -c core.untrackedCache=false ls-files --others --exclude-standard --directory -z` made 21,323 `getdents64`,
  16,404 `openat`,
  10,740 `fstat`,
  253 `statx`,
  218 `newfstatat`,
  and 123 `readlink` calls over all directories of the clone.
  The command and its walk are unchanged;
  its measured count after this change on this worktree at `d7fb360c`
  (64,049 tracked paths,
  wrapper Git in `PATH`) is 21,463 `getdents64`,
  16,548 `openat`,
  10,794 `fstat`,
  357 `statx`,
  151 `newfstatat`,
  and 673 `readlink` calls.
  The untracked cache never applies to `git ls-files`,
  per `dir.c:2998`.
- Earlier answer:
  No.
  Row 10 walked the same directories for the leave-out rules,
  not for Git's ignore rules or clear names,
  and moved directories before this step.
- What could change:
  The clone is private until handed over.
  Between row 10 and this step the wrapper moves left-out directories into trash,
  so the tree is not the tree row 10 read.
- Why it is here:
  `add_fill_restore.rs:115` says what the clean is about to remove is asked and written down before the clean runs,
  so an add cut off anywhere after the clean can be shown untouched.
  It runs beside the status run of row 12,
  so the two overlap in time.

### 12. Clean list of ignored paths and tracked answer on the clone

- Doing this:
  The second run of `stage_questions`
  (`worktree_dirty_restore_stage_git_questions.rs:408`),
  through `stage_questions_awaiting` at `worktree_dirty_restore_stage_git_questions.rs:439` and
  `ask_awaiting` at line 449,
  starting `git --no-optional-locks status --porcelain=v2 --branch -z --no-renames --untracked-files=normal --ignored=matching --ignore-submodules=untracked`
  from `STAGE_STATUS_WORDS` at `worktree_dirty_restore_stage_git_questions.rs:62` to line 72.
  It runs beside row 11's listing at `worktree_dirty_restore_stage_git_questions.rs:448` and line 449.
- Question:
  Which ignored paths does the clone hold under the source's ignore rules,
  to carry through clean and reset,
  and does the index equal `HEAD` with no tracked file differing from the index?
- Entries looked at:
  Before this change,
  the counted cold run of
  `git -c core.untrackedCache=false ls-files --others --ignored --exclude-standard --directory -z`
  made 21,403 `getdents64`,
  16,465 `openat`,
  10,782 `fstat`,
  1,597 `newfstatat`,
  251 `statx`,
  and 123 `readlink` calls over all directories of the clone.
  After this change the status run replaces it and row 16's two tracked questions;
  measured on this worktree at `d7fb360c`
  with `strace --summary-only --follow-forks git --no-optional-locks status --porcelain=v2 -z --no-renames --untracked-files=normal --ignored=matching --ignore-submodules=untracked`,
  that one run made 21,421 `getdents64`,
  16,506 `openat`,
  10,806 `fstat`,
  270 `statx`,
  76,440 `newfstatat`,
  and 624 `readlink` calls.
  Its `newfstatat` calls include the tracked stat sweep row 16 used to ask in a separate program.
- Earlier answer:
  No.
  Row 11 visited the same directories for untracked paths without `--ignored`;
  its answer names no ignored path.
- What could change:
  The clone is private until handed over,
  and the wrapper's row 10 moves change the tree before this step.
- Why it is here:
  `worktree_dirty_restore_stage_git_questions.rs:53` says `--ignored=matching` names
  an ignored directory matched by a directory rule as one name,
  and an ignored file matched by a file rule as the file alone.
  For a folder holding only `*.log` files,
  `ls-files --directory` named the folder and the file,
  while status names the file alone;
  the folder entry made `is_ignored_path` treat every later path below that folder as ignored,
  leaving a writer's new file there for the clean to delete,
  where the file-only list makes `set_aside_who_wrote` move it to the trash
  (`add_fill_restore::tests::a_file_rule_ignored_folder_keeps_its_file_and_moves_a_new_file`).
  `worktree_dirty_restore_stage_git_questions.rs:400` says the restore asks all three before the clean,
  and line 401 says one status walk answers the ignored paths and the tracked-file question.

### 13. Writer set-aside walk on the clone

- Doing this:
  `set_aside_who_wrote` (`add_fill_keep_the_writers_files.rs:211`) into
  `differing_paths` (`add_fill_keep_the_writers_files.rs:40`) and
  `differing_paths_between` (`add_fill_keep_the_writers_files.rs:67`).
  It runs at `add_fill_restore.rs:136` to `add_fill_restore.rs:144`.
- Question:
  Which paths were written into the mounted clone since the capture,
  so they can be moved to trash before restore?
- Entries looked at:
  63,941 `lstat` calls and link reads for the captured tracked paths at
  `add_fill_keep_the_writers_files.rs:88` to line 157;
  plus,
  only when `listed` names an untracked path or folder with ignored content,
  a `readdir` walk of that listed folder through `walk_a_listed_folder` (`add_fill_keep_the_writers_walk.rs:44`)
  or `written_below_inherited` (`add_fill_keep_the_writers_walk.rs:120`).
  On this clean worktree the untracked list is empty,
  so the second part is 0.
  The tracked `lstat` count is derived from the source loop and the index.
- Earlier answer:
  Yes for the tracked loop.
  Row 9 compared every tracked path with the capture and passed,
  and row 10 moves no tracked path.
  `worktree_trash.rs:21` says nothing the main checkout tracks is ever moved.
  The clone is private until handed over,
  so the tracked loop finds the capture's own facts again.
- What could change:
  A writer in another session could change a tracked path after row 9,
  but the clone is private until handed over.
  The code's own premise says a writer can be there:
  `add_fill_post_restore_check.rs:6` names `git restore .`,
  `git checkout .`,
  `git stash` and `git reset --hard` run by another session in the slot.
  That premise contradicts the brief's private-clone premise and decides whether this repeat is safe to remove.
- Why it is here:
  `add_fill_keep_the_writers_files.rs:1` says it moves each path written into
  the mounted clone since the capture into a new trash entry by one rename.
  `add_fill_keep_the_writers_files.rs:2` says the untracked list is the clean's,
  so a file made between that list and `git clean` gets no second look.

### 14. Git clean of the clone

- Doing this:
  `restore_dirty_carrying` (`worktree_dirty_restore.rs:271`) starting
  `git clean --force -d` at `worktree_dirty_restore.rs:303` to `worktree_dirty_restore.rs:313`.
- Question:
  Which untracked files and directories does the restore remove while keeping ignored paths?
- Entries looked at:
  The counted dry-run stand-in `git clean --dry-run --force -d` made 21,439 `getdents64`,
  1,591 `newfstatat`,
  320 `statx`,
  16,525 `openat`,
  10,800 `fstat`,
  and 124 `readlink` calls over all directories of the checkout.
  A real clean makes the same directory reads and adds unlink calls.
- Earlier answer:
  No exact answer.
  Row 11 walked the same directories but its listing does not hold Git clean's deletion set.
  On a small fixture with `.gitignore` holding `ignored`,
  and an untracked `dir/` holding `dir/untracked.txt` and `dir/ignored`,
  `git ls-files --others --exclude-standard --directory -z` printed `dir/`,
  while `git clean --dry-run --force -d` printed `dir/sub/` and `dir/untracked.txt` and kept `dir/`.
  Git 2.98.0 `builtin/clean.c:958-964` sets `DIR_SKIP_NESTED_GIT` at one force,
  and `builtin/clean.c:997-1010` sets `DIR_SHOW_IGNORED_TOO` and `DIR_KEEP_UNTRACKED_CONTENTS`;
  `builtin/clean.c:887-917` drops an untracked directory that contains an ignored path,
  `dir.c:2186-2233` keeps the ignored path and continues with its untracked siblings,
  and `builtin/clean.c:176-186` with `setup.c:453-468` skips a nested repository.
  The one status and both listings cannot hold this set;
  the measured differences are under item 6.
- What could change:
  The clone is private,
  but row 13 may move listed untracked paths into trash before this clean runs,
  so the set row 11 wrote is not the set clean meets.
- Why it is here:
  `worktree_dirty_restore.rs:293` says ignored paths are listed and clean runs
  while the stage still carries the source's ignore rules,
  so an ignored untracked file stays a person's file even when the new commit removes its ignore rule.

### 15. Content and stat walk before reset

- Doing this:
  `remove_the_files_the_reset_cannot_see` (`worktree_dirty_restore.rs:146`) into
  `paths_whose_content_differs` (`worktree_clean_tree_walk_by_content.rs:324`),
  called at `worktree_dirty_restore.rs:328` to line 329.
- Question:
  Which tracked files of the clone must be removed so `git read-tree --reset -u` writes the commit's bytes,
  either because their content differs or because their stat data cannot prove them?
- Entries looked at:
  63,941 `lstat` calls through `entry_metadata_at`,
  one per index entry;
  content is read only where `matches_stored_exactly` fails at `worktree_clean_tree_walk_by_content.rs:387`.
  On a clean source whose clone keeps the index's inode and times,
  all entries match exactly and 0 files are read.
  The `lstat` count is derived from the source loop and the index;
  the number of content reads on a dirty source is not counted in this audit.
- Earlier answer:
  Not complete today.
  Row 8 captured kind,
  size,
  times,
  execute bit and link target,
  and row 9 compared them with the clone,
  but neither records the inode,
  owner,
  group or device fields that `matches_stored_exactly` compares at `subvolume_index_file_stat_fields.rs:114`.
  Row 2 checked the source against the index,
  but a source can change before the snapshot and the clone is private only after it is cut.
- What could change:
  The clone is private,
  and row 14 changed untracked paths only.
  The missing answer is fields the earlier walks did not keep.
- Why it is here:
  `worktree_dirty_restore.rs:130` says `git read-tree --reset -u` rewrites a path whose file it can see changed,
  and an edit that keeps size,
  modification time and change-time second is not one it can see,
  so removing the file makes the reset write it again.

### 16. Tracked questions before deciding the reset

- Doing this:
  No Git run of its own.
  The status run of row 12 answers both tracked questions,
  and `status_questions_of` (`worktree_dirty_restore_stage_git_questions.rs:326`) reads its `1 `,
  `2 ` and `u ` records and checks `# branch.oid` against the requested commit;
  `restore_dirty_carrying` reads `questions.tracked_agrees` at `worktree_dirty_restore.rs:309`
  and decides the reset at `worktree_dirty_restore.rs:344`.
- Question:
  Does Git say the index equals the commit's tree and no tracked file differs from the index?
- Entries looked at:
  Before this change,
  `git diff-index --cached --quiet <commit>` read index and tree only,
  and `git diff-files --quiet` made 74,848 `newfstatat`,
  126 `getdents64`,
  348 `openat`,
  251 `statx`,
  129 `readlink`,
  and 127 `fstat` calls in the counted cold run.
  After this change,
  its tracked stat sweep is part of the status run of row 12,
  whose 76,440 `newfstatat` calls are counted there,
  and it runs before the clean rather than after it.
- Earlier answer:
  Yes.
  Row 12's status run now answers it before the clean,
  which removes only untracked files and empty folders and leaves every tracked file and the index as they were,
  so the answer still holds when the reset is decided,
  and a removal of tracked files forces the reset.
- What could change:
  Row 14 removed untracked paths only,
  and row 15 removed no tracked path when it returned empty.
  The clone is private.
- Why it is here:
  `worktree_dirty_restore_reset_questions.rs:6` says the restore may leave
  `git read-tree --reset -u` out only when the reset would write nothing
  and leave the same index.
  `worktree_dirty_restore.rs:340` through line 343 say the status ran before the clean,
  whose removal of untracked files and empty folders leaves tracked files and the index unchanged,
  so its tracked answer still holds at the reset decision at line 344.

### 17. Reset of the clone

- Doing this:
  `restore_dirty_carrying` starts `git read-tree --reset -u <commit>` at
  `worktree_dirty_restore.rs:335` to `worktree_dirty_restore.rs:343` when `worktree_dirty_restore.rs:332` is true:
  a removal happened,
  the index forces reset,
  or row 16 answered false.
- Question:
  Set the index and working tree to the commit the add checks out and write the paths that differ.
- Entries looked at:
  up to 63,941 `lstat` calls when it runs.
  On the ordinary add the reset target equals the index's tree,
  so every entry reaches the `lstat` and `ie_match_stat` at Git 2.98.0.
  That code is `unpack-trees.c:3095` to `unpack-trees.c:3100`.
  The count is derived from that source and the 63,941-entry index.
  This walk was not straced in this audit.
  It runs no `readdir`.
- Earlier answer:
  No complete answer.
  When row 16 ran and answered false,
  its `diff-files --quiet` already stat'ed every tracked file,
  but it returned only a status and no path list.
  Row 17 asks each entry's stat again in Git.
  When row 15 removed files or the index forces reset,
  row 16 was skipped by short-circuit and no earlier walk exists.
- What could change:
  The clone is private;
  row 14 removed untracked files and row 15 removed the files row 17 cannot see.
- Why it is here:
  `worktree_dirty_restore.rs:325` says the reset rewrites the paths whose files its own stat check sees changed,
  and `add_fill_restore.rs:10` says the tree must be made equal to Git's own checkout before any name is published.

### 18. Post-restore untracked proof of the clone

- Doing this:
  `prove_restored` (`worktree_dirty_restore_proof.rs:270`) into `prove_restored_asking`
  (`worktree_dirty_restore_proof.rs:310`) at `worktree_dirty_restore_proof.rs:331` to line 343,
  starting `git ls-files --others --exclude-standard --directory --no-empty-directory -z`.
  It is the `zfsRestore` proof at `worktree_dirty_restore.rs:353` when reset ran,
  or line 355 when reset was left out.
- Question:
  After clean and reset,
  does Git name any untracked file besides the carried ignored paths?
- Entries looked at:
  21,358 `getdents64`,
  16,440 `openat`,
  10,759 `fstat`,
  252 `statx`,
  228 `newfstatat`,
  and 123 `readlink` calls over all directories of the clone.
  This is the counted cold run.
  The command is `git -c core.untrackedCache=false` with
  `ls-files --others --exclude-standard --directory --no-empty-directory -z`.
- Earlier answer:
  No.
  Row 11 listed untracked paths before clean and reset changed the clone;
  row 14 removed untracked paths and row 17 wrote the commit's tree.
- What could change:
  The clone is private,
  but the wrapper's clean and reset changed its tree after row 11.
- Why it is here:
  `worktree_dirty_restore_proof.rs:258` says the restore trusts Git's reset and clean,
  so the proof asks Git again from the other side and refuses a path the reset skipped,
  or a directory clean could not remove.

### 19. Expanded untracked proof of collapsed carried directories

- Doing this:
  `prove_restored_asking` starts `git ls-files --others --exclude-standard -z`
  at `worktree_dirty_restore_proof.rs:370` to line 376,
  only when row 18 found no first untracked path and `collapsed` is non-empty.
- Question:
  Inside a collapsed untracked directory that holds a carried ignored path,
  which names are carried and which are new?
- Entries looked at:
  0 on this clean worktree when no carried rule changed,
  because no collapsed directory needs opening.
  When invoked it walks all directories without `--directory`;
  the counted expanded run `git -c core.untrackedCache=false ls-files --others --exclude-standard -z`
  made 21,357 `getdents64`,
  16,437 `openat`,
  10,757 `fstat`,
  251 `statx`,
  228 `newfstatat`,
  and 129 `readlink` calls.
- Earlier answer:
  No.
  Row 18 with `--directory` collapsed that directory to its one name and returned no inner names.
- What could change:
  The clone is private,
  and row 18 is the state this proof checks.
- Why it is here:
  `worktree_dirty_restore_proof.rs:368` says a whole directory that holds carried paths is decided by its content,
  which the collapsed listing does not carry.

### 20. Post-restore tracked proof of the clone

- Doing this:
  `prove_restored_asking` starts `git diff-files --quiet` at `worktree_dirty_restore_proof.rs:399`,
  only when `ask_tracked` is true,
  which is when row 17 ran.
- Question:
  After reset,
  does Git say every tracked file equals its index entry?
- Entries looked at:
  74,848 `newfstatat`,
  126 `getdents64`,
  348 `openat`,
  251 `statx`,
  129 `readlink`,
  and 127 `fstat` calls in the counted cold run.
- Earlier answer:
  No.
  Row 16 asked the same question before row 17 changed the tree;
  the answer was false or was skipped because the reset was forced.
- What could change:
  The clone is private,
  but row 17 rewrote the index and the paths it saw changed.
- Why it is here:
  `worktree_dirty_restore_proof.rs:130` says `git diff-files` compares the file
  through its clean filter with the recorded blob,
  and `worktree_dirty_restore_proof.rs:126` says a path it reports is accepted
  only when the file's mode and bytes are what Git's checkout writes.

### 21. Untracked attributes on the source before conversion write

- Doing this:
  `first_untracked_attributes` in `worktree_clone_conversion_fence_attributes.rs:91`,
  called from `read_the_attributes` at `worktree_clone_conversion_fence_attributes.rs:502`.
  `read_the_conversion_fence` (`add_fill_conversion_write.rs:109`) runs this beside the restore at
  `add_fill_restore.rs:203` to line 212.
- Question:
  Is there an untracked or ignored `.gitattributes` above any tracked path of the source?
- Entries looked at:
  10,603 `lstat` calls through `symlink_metadata` at `worktree_clone_conversion_fence_attributes.rs:157`.
  That is 10,616 unique ancestor directories including the root,
  minus 13 directories whose `.gitattributes` the index tracks and which the test at line 153 skips.
  The count is derived from the source loop and the 63,941-path index.
- Earlier answer:
  No.
  Row 3's status checks the attributes files it names,
  and an ignored `.gitattributes` is named by neither status nor the preflight.
- What could change:
  The source is shared,
  and this walk reads the live source root;
  another session can add or ignore `.gitattributes` after preflight.
- Why it is here:
  `worktree_clone_conversion_fence_attributes.rs:79` says Git reads such a file for the paths beneath it,
  the new worktree will not have it,
  and the source's files may have been made under a rule that is gone.
  `worktree_clone_conversion_fence_attributes.rs:494` says the index is read once
  here for both the untracked-attributes refusal and the attributes walk.

## What `core.untrackedCache` and `core.fsmonitor` do in a fresh clone

A fresh clone's index from this route has no `UNTR` or `FSMN` extension.
`subvolume_index_bytes.rs:40` lists both in `DROPPED`,
and `add_index.rs:80` says the private index has the derived extensions dropped and the checksum remade.
The source comment at `converting_the_main_checkout/subvolume_index.rs:15` says
those extensions record stat-derived state or entry offsets,
and Git rebuilds them.

`core.untrackedCache=true` makes Git create an empty untracked cache on reading an index without `UNTR`.
`repo-settings.c:107` to `repo-settings.c:118` turns the true value into `UNTRACKED_CACHE_WRITE`.
`read-cache.c:1977` calls `tweak_untracked_cache` after reading the index,
and `read-cache.c:1944` to `read-cache.c:1945` calls `add_untracked_cache`.
`dir.c:2969` to `dir.c:2978` creates a fresh cache,
sets its location identifier with `set_untracked_ident` at `dir.c:2925`,
and sets `UNTRACKED_CHANGED`.
No directory entry is cached yet.
The first `git status` that writes the index can then write `UNTR` at `read-cache.c:3098` to `read-cache.c:3125`.
`dir.c:2998` returns no cache when `dir->untracked` is unset,
and only `wt-status.c:825` assigns `dir.untracked = istate->untracked`.
`builtin-ls-files.c:410` and `builtin-clean.c:1027` call `fill_directory` without it,
so `git ls-files --others` and `git clean` never use the untracked cache.
The warm status measurement shows the cache's effect:
31 `getdents64` calls against the cold status's 21,262,
while `newfstatat` rose to 85,503 from 74,925,
about one directory `lstat` for each of the 10,616 directories.
The cache saves directory reads for a later status in a worktree that wrote `UNTR`,
not the first status of a fresh clone and none of the `ls-files` or `clean` walks.

`core.fsmonitor=false` decides mode `FSMONITOR_MODE_DISABLED`.
`fsmonitor-settings.c:119` to `fsmonitor-settings.c:126` reads `core.fsmonitor` as a boolean;
false calls `fsm_settings__set_disabled` at line 125,
which sets mode disabled at `fsmonitor-settings.c:213`.
`fsmonitor.c:528` to `fsmonitor.c:530` makes `refresh_fsmonitor` return
without querying a hook or daemon when mode is disabled or lower.
`fsmonitor.c:795` to `fsmonitor.c:821` makes `tweak_fsmonitor` call `remove_fsmonitor`,
which clears `fsmonitor_last_update` at `fsmonitor.c:783` to line 789.
A fresh clone has no `FSMN` extension anyway,
since `subvolume_index_bytes.rs:40` drops it,
and `read-cache.c:3127` to `read-cache.c:3131` writes `FSMN` only when `fsmonitor_last_update` stands.
So every status and diff run does its own stat sweep,
and no hook or daemon starts.
The wrapper additionally passes `core.fsmonitor=false` to its own Git starts,
so a repository that configures a hook still starts none for the wrapper.

## Repeats ordered by calls saved

These are steps whose earlier walk already holds the answer,
or can hold it with a recorded field,
so removing or folding the later walk is a repair of its own.

1.  The tracked loop of `set_aside_who_wrote` (row 13) repeats the frozen proof (row 9).
    Row 9 compared every tracked path with the capture and passed,
    `worktree_trash.rs:21` protects every tracked path from the leave-out moves,
    and the clone is private until handed over.
    Saving:
    63,941 `lstat` calls.
    What would prove removal safe:
    record that the proof passed in the fill state,
    guarantee no tracked path is moved before restore,
    and run a fixture where leave-out moves an ignored directory and the counter shows no tracked `lstat` loop.
    If the code's premise is true that another session can run in the slot before hand-over,
    this row must stay instead.
2.  The frozen proof (row 9) repeats the snapshot capture (row 8) in today's order.
    The capture was read from the immutable snapshot and the clone was cut from that snapshot.
    Saving:
    63,941 `lstat` calls plus the captured digest reads.
    What would prove removal safe:
    show by a pool measurement or a control that the clone's written space and tree stay the snapshot's
    until the first write of the fill,
    and run a fixture where a clone cut from the snapshot reports no written object and needs no path walk.
3.  The content and stat walk before reset (row 15) walks the same 63,941 paths as capture and proof (rows 8 and 9).
    Today the earlier records omit inode,
    owner,
    group and device,
    so the answer is not held yet.
    Saving:
    63,941 `lstat` calls,
    with content reads only for racy or unproven entries.
    What would prove removal safe:
    record those fields in the capture,
    prove them in row 9,
    have row 9 return which entries match the index exactly,
    and test a file with the same size,
    times and content but another inode.
4.  The tracked question inside the status run (row 16) walks the same paths as row 15.
    Today row 15 does not return Git's stat-only and racy answer.
    Saving:
    76,440 `newfstatat` calls in the status run.
    What would prove removal safe:
    row 15 returns the stat-match decision for each entry,
    uses the capture digests for racy entries,
    and matches real `git diff-files --quiet` on exact match,
    stale same content,
    racy same and changed content,
    assume-unchanged and gitlink fixtures.
5.  The reset's `oneway_merge` lstat walk (row 17) repeats row 16's stat sweep when row 16 ran and answered false.
    Saving:
    up to 63,941 `lstat` calls in that branch.
    What would prove removal safe:
    take the changed path list from a raw `git diff-files --raw -z` or from row 15,
    prove the reset still writes exactly the paths that differ,
    and show on fixtures with changed,
    removed and mode-changed files that `read-tree --reset -u` writes the same tree.
6.  `git clean --force -d` (row 14) walks the same directories as the clone clean lists (rows 11 and 12).
    The earlier listings do not hold clean's deletion set today,
    and no set computed from them is exact or safe on Git 2.98.0.
    The stage status keeps `--untracked-files=normal` (`worktree_dirty_restore_stage_git_questions.rs:62-72`),
    so it collapses an untracked folder to `dir/`,
    and `status_questions_of` discards `?` records (`worktree_dirty_restore_stage_git_questions.rs:346-372`).
    `wt-status.c:816-818` sets `DIR_HIDE_EMPTY_DIRECTORIES`,
    so status never names an empty directory,
    while `dir.c:2230-2231` makes clean remove it even under a folder that holds an ignored path;
    `ls-files --others --exclude-standard --directory -z` collapses the same parent and hides `dir/empty_sub/`.
    On one fixture with `dir/u.txt`,
    `dir/ignored`,
    `dir/empty_sub/` and `empty_dir/`,
    status named `? dir/` or the files but not `dir/empty_sub/`,
    `ls-files --directory` named `dir/` and `empty_dir/`,
    and clean dry-run named `dir/empty_sub/`,
    `dir/sub/`,
    `dir/u.txt` and `empty_dir/`.
    A folder without read permission is named by clean dry-run (`builtin/clean.c:188-200`)
    but status omits it after warning `could not open directory`,
    and below an untracked folder neither status nor a listing without `--directory` names it.
    A nested repository is named by status with a trailing slash,
    `? outer/inner/`,
    while clean skips it (`builtin/clean.c:958-962`,
    `setup.c:453-468`) and removes its untracked siblings.
    Status also runs before row 13 moves writer files and before clean reads live ignore rules:
    with status showing `! ignored.txt`,
    making the tracked `.gitignore` absent makes clean dry-run remove `ignored.txt`.
    So a deletion set built from the one status and the listings is not Git clean's set;
    matching clean needs a live walk of untracked directories or another answer Git does not give before clean.
    Saving:
    21,439 `getdents64` and 1,591 `newfstatat` calls only if a safe deletion set exists.
    What would prove removal safe:
    one traversal the status already made returns everything clean removes,
    or a separate walk proves on every fixture named here that it removes the same paths,
    keeps every path status did not name,
    and follows no symbolic link.
7.  The untracked listing and status run (rows 11 and 12) are two complete traversals of the same clone.
    They already run side by side,
    but each makes its own directory reads.
    Saving:
    about 21,400 `getdents64` calls if one traversal or one Git run returns both sets.
    What would prove removal safe:
    one Git invocation or one program traversal returns the same untracked and ignored sets byte for byte,
    on fixtures with an ignored directory,
    nested ignore rules,
    an ignored file inside an untracked directory,
    and an empty directory.

### Calls before and after on one worktree

On this worktree at `d7fb360c` (64,049 tracked paths,
wrapper Git in `PATH`),
`strace --summary-only --follow-forks` over the four Git programs the restore used before
(`ls-files --others --exclude-standard --directory -z`,
`ls-files --others --ignored --exclude-standard --directory -z`,
`diff-index --cached --quiet HEAD`,
and `diff-files --quiet`) totalled 76,767 `newfstatat`,
43,388 `getdents64`,
34,033 `openat`,
21,927 `fstat`,
1,445 `statx`,
and 2,692 `readlink` calls.
The two programs after the change
(`ls-files --others --exclude-standard --directory -z`
and `git --no-optional-locks status --porcelain=v2 -z --no-renames --untracked-files=normal --ignored=matching --ignore-submodules=untracked`)
totalled 76,591 `newfstatat`,
42,884 `getdents64`,
33,054 `openat`,
21,600 `fstat`,
627 `statx`,
and 1,297 `readlink` calls.
The restore asks two Git programs instead of four,
and one status walk answers the ignored and tracked questions.
The file questions hardly fall:
76,767 `newfstatat` before and 76,591 after.
The gain is not a quicker add:
it is that a folder that held only ignored files is named by its file alone,
so a new file a writer puts in that folder is moved to the trash instead of being deleted (row 12).

## Walks that must stay

- The source status (row 3) is the preflight's first whole-checkout ask.
  A clean source pays it too,
  and another session can write into the source before or after it.
- The preflight source untracked scan (row 1) and tracked proof (row 2) no longer run through `preflight_the_add`.
  They still run through `check_clean` for a removal or conversion and through the ladder's `source_or_dirty`,
  whose own callers keep their answers.
- The untracked folder attributes search and fallback (rows 4 and 5) ask
  whether an untracked or ignored `.gitattributes` can hide under a status-named folder.
  The status names that folder alone and does not look inside it.
- The directory check and nested repository walk (rows 6 and 7) answer questions the status
  and row 4 did not keep,
  and the source is shared.
  Row 6 asks only the tracked paths the status named,
  so it is no longer a walk over every index entry.
  Row 7 can share row 4's traversal,
  but the two ask different questions.
- The capture walk (row 8) is the reference facts the proof and the trash's leave-out use.
  Even in today's snapshot order it records the facts the later proofs compare.
- The leave-out walk (row 10) is the first directory walk of the clone and names ignored,
  build and other-checkout paths no tracked walk records.
- The clean lists (rows 11 and 12) answer different sets;
  neither can be dropped alone while the other stays.
- The post-clean and post-reset proofs (rows 18,
  19 and 20) run after the wrapper changed the clone.
  The untracked proof,
  expanded proof and tracked proof each answer a set the earlier pre-clean lists cannot answer.
- The conversion fence's attributes ancestor walk (row 21) reads the shared live source.
  An ignored `.gitattributes` passes row 3's status,
  and another session can add one after preflight.

## What is left open

The digest reads of capture and proof were not counted.
The conditional untracked folder walks in rows 4 and 7 were not straced,
because this worktree has no untracked files and status names no untracked folder.
The reset lstat count in row 17 is derived from Git 2.98.0 `unpack-trees.c` and the index,
not straced.
The private-clone premise of the brief and the premise about another session in
`add_fill_post_restore_check.rs:6` must be settled.
Row 13's tracked loop cannot be removed before that is settled.
The timing record's leave-out counts are from the main checkout's tracked count and untracked folders,
not this worktree's clean tree.
