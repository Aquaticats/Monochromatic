# Where the seconds of an ordinary worktree add go

**Written by Claude**,
not decided.
Unapproved and non-final.

What was done and checked:
the source of the installed `git` wrapper (`monochromatic-git-policy-cli 0.6.1-alpha.151`)
was read at commit `31f9d6ec542`,
and three verbose adds of that release in the real repository,
with about 60,000 tracked files,
were read for their timestamps and their steps.
No program change was built,
no worktree was added or removed in the real repository,
no rented machine was used,
and no synthetic load was made.
What is open:
the owner has chosen none of the candidates below,
and this page proposes no program change.

All source paths below are repository-relative where they fit on one line;
the other source files named are under `package/git-policy/cli/src/` or
`package/fix-packages-after-copying-a-folder/core-rust/src/`.

With `0.6.1-alpha.152` the numbers moved:
[measured with `0.6.1-alpha.152`](#measured-with-061-alpha152-at-2026-12-29t202807-0500).
The program's own record names every step,
which this page's first measurement did not have:
[the steps of real adds](#the-steps-of-real-adds-read-at-2026-12-29t213800-0500).

## The answer

An ordinary `git worktree add` that the wrapper makes as a ZFS clone of the main checkout answers in 7,668,
5,795 and 5,711 ms in the three adds measured on 2026-12-29.
Of that time,
the largest measured blocks are:

- restoring the clone to the requested commit:
  1,432,
  1,401 and 1,411 ms;
- the gap that holds the frozen proof and the leave-out walk and moves:
  1,039,
  1,036 and 1,039 ms;
- the gap that holds Git's registration,
  the snapshot,
  the clone,
  the origin snapshot mount and the capture read:
  993,
  1,011 and 911 ms;
- the package repair at the add's end:
  874,
  719 and 739 ms;
- the conversion fence:
  1,916 ms in the first add,
  then 259 and 269 ms in the other two.

The command's answer means the slot is a whole worktree at `phase=filled`:
the copied `.git` has been exchanged for the saved pointer in one rename,
the index is published,
the tracked tree is restored and its conversion paths are written and checked.
A kill at any step keeps the claim,
the slot and whatever Git registered,
and the binding record names the last phase that wrote.
The commit service may continue after the answer with the pnpm and toolchain relink,
the filling of Cargo build directories,
and the emptying of a snapshot's trash.
A ZFS clone's trash is kept until the worktree is removed,
because it shares blocks with the source snapshot,
so the service removes none of it after the answer.
The source's ignored files themselves are already in the clone when the add answers;
what waits is the relink and the filling,
not the files.
The task list item about the relink after the add's answer is already true when the commit service takes its record,
and false when no service takes it,
where the add relinks the worktree itself before returning.
What still waits in every add is the Cargo metadata lane:
each of the three adds ran 108 workspace reads and handed 92 build-directory fills to the service,
while the 16 remaining workspaces needed nothing.
The part that could end after the answer with the least change to what a person sees is the
Cargo metadata and build-state decision after the worktree is whole,
if a build started at once cannot reuse copied build state in the default target layout.
A step that can run beside another is the conversion fence's source read beside the fill,
which keeps the answer and the kill states unchanged.

The coordinating session's reading of `add_fill.rs:271` onward is right:
`the_restore_still_runs` asks only whether the private index or the copied `.git` still stands,
never whether the source's HEAD tree equals the requested tree or whether the files hold it.
All three logs print `Preparing worktree (detached HEAD 31f9d6ec542)`,
the coordinating session reports that commit as the main folder's own HEAD,
and the source line names two uncommitted paths,
the first an untracked folder;
the restore ran anyway.
When the requested tree equals the source's HEAD tree,
every tracked file is proven to hold that tree's bytes at the capture,
and the clone is proved equal to the capture,
the tracked reset and its result proof have nothing to do.
That is the new Candidate 1,
which would save up to the restore's 826,
810 and 805 ms,
with the reset portion alone measured at 420,
419 and 420 ms and the proof portion at 224,
215 and 211 ms;
the 606,
591 and 606 ms before the restore stays for the private index,
the untracked list,
the ignored list and the set-aside of files another writer changed.

## The measured numbers

The three adds were run in the real repository under 0.6.1-alpha.151 on 2026-12-29.
Their whole times were 7,668,
5,795 and 5,711 ms.
A debug line has a timestamp;
the other printed lines do not.
The first timestamp is `sourceOrDirty`,
and the last is the package repair's `findings` line.
The list gives the milliseconds between those printed lines in the three adds,
with add 1,
add 2 and add 3 in that order.

- Start to `sourceOrDirty`,
  including the start before it:
  480,
  457,
  471 ms.
- `sourceOrDirty` to `cloneMountReadinessAdmission`:
  262,
  244,
  244 ms.
- `cloneMountReadinessAdmission` to `cloneSlotWalk`:
  5,
  4,
  5 ms.
- `cloneSlotWalk` to first `attachedMountIdentity`:
  993,
  1,011,
  911 ms.
- First to last `attachedMountIdentity`:
  107,
  108,
  106 ms.
- Last `attachedMountIdentity` to `worktreeTrash`:
  1,039,
  1,036,
  1,039 ms.
- `worktreeTrash` to `worktreeSnapshotPlaceholders`:
  1,
  1,
  0 ms.
- `worktreeSnapshotPlaceholders` to `worktreeDirtyRestore`:
  1,432,
  1,401,
  1,411 ms.
- `worktreeDirtyRestore` to last `worktreeCloneConversionFence`:
  1,916,
  259,
  269 ms.
- Last fence to `addFillLargeFiles`:
  103,
  83,
  84 ms.
- `addFillLargeFiles` to `addFillConversionWrite`:
  72,
  66,
  66 ms.
- `addFillConversionWrite` to `addFillPostRestoreCheck`:
  38,
  35,
  35 ms.
- `addFillPostRestoreCheck` to `addFillRestore`:
  41,
  40,
  42 ms.
- `addFillRestore` to first `packageRepair`:
  335,
  329,
  288 ms.
- First `packageRepair` to final `packageRepair`:
  838,
  719,
  739 ms.
- After final `packageRepair` to the answer:
  6,
  2,
  1 ms.
- Total reported for the add:
  7,668,
  5,795,
  5,711 ms.

The start and end of the first item are bounds:
the log file was written 6,
2 and 1 ms after the last timestamp line,
and the rest of the row's milliseconds lie before the first timestamp.
The last item is the remainder of the balanced sum.
In the first add the package repair's own line says 874 ms:
its start was 36 ms before the two `packageRepair` lines,
inside the preceding 335 ms item.
In the other adds the repair's own line says 719 and 739 ms,
matching the item from first `packageRepair` to final `packageRepair`.

### What each printed line belongs to

1. Start to `sourceOrDirty`
   (`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run.rs:186`
   to
   `package/git-policy/cli/src/extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_snapshot_source.rs:436`):
   the route's gate,
   home and claim,
   and the source checks of `checked_source`.
   The cleanliness check runs one Git `ls-files` for untracked files
   (`worktree_clean_untracked_scan.rs:50` to `:59`),
   and proves every tracked path in process with one `entry_metadata_at` per path
   (`worktree_clean.rs:176` to `:200`,
   `worktree_clean_tree_walk.rs:108` to `:142`,
   the stat at `:136`).
   The trash place is asked once of Git (`worktree_trash_ignore_rule.rs:63` to `:93`),
   and the changed paths come from one `git status --porcelain=v1`
   (`worktree_snapshot_source_changed_paths.rs:288` to `:303`).
   The first line says the source is snapshotted with uncommitted paths,
   so the dirty branch at `worktree_snapshot_source.rs:425` to `:437` ran.
   Disk:
   once per tracked path;
   Git:
   three fixed calls,
   not one per path.
2. `sourceOrDirty` to `cloneMountReadinessAdmission`
   (`worktree_snapshot_source.rs:436` to `clone_mount_readiness_admission.rs:151`):
   the rest of the preflight,
   including `reasons_the_restore_cannot_prove`
   (`what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_source_the_restore_cannot_prove.rs:68` to `:97`),
   which for a dirty source walks every index entry in `a_directory_where_the_index_records_a_file` (`:130` to `:165`,
   the stat at `:163`),
   then opens the ZFS device and checks the checkout,
   pool and container,
   the grants,
   and the readiness record (`add_preflight.rs:213` to `:383`).
   Disk:
   once per tracked path;
   Git:
   none;
   ZFS:
   a fixed number of pool reads.
3. `cloneMountReadinessAdmission` to `cloneSlotWalk`
   (`add_route_run.rs:214` to `:247`,
   `a_slot_that_already_has_a_root_record.rs:113` to `:141`):
   home open and claim,
   the recorded slot identity folder (`slot_identity_store.rs:139`),
   the parent folder's identity (`clone_folder_identity.rs:182`),
   and the held worktrees folder (`clone_slot_walk_to_the_parent.rs:106` to `:126`).
   Disk:
   a fixed number of folder metadata and ACL reads;
   no per-file work.
4. `cloneSlotWalk` to the first `attachedMountIdentity`
   (`add_route_run.rs:231` to `:250`,
   `add_route_report.rs:286` to `:288`,
   `add_proof_attempts.rs:123`,
   `:124`,
   `:140`,
   `:162`,
   `:180`):
   this gap holds several steps and prints nothing except Git's own `Preparing worktree (detached HEAD ...)` line.
   It writes the fresh binding record,
   runs `zfsRegistration`,
   whose one `git worktree add --no-checkout --lock --reason`
   (`add_route_steps_slot_and_registration.rs:266` to `:293`,
   words from `add_git_words.rs:48` to `:71`) prints that Git line;
   runs `zfsSnapshot` (`add_route_steps_snapshot_and_capture.rs:57`);
   runs `zfsClone` (`add_route_steps_clone.rs:48`);
   runs `zfsOriginSnapshotMount` and `zfsCaptureFromSnapshot`
   (`add_route_origin_snapshot_capture.rs:37` to `:123`);
   and starts `zfsMount`,
   whose first mount identity read logs at `attached_mount_identity.rs:234`.
   The capture reads the snapshot's index once and walks every tracked path through
   `add_capture_tree.rs:157` to `:216`,
   reading one path's metadata at `:347` to `:393`,
   with content hashes for the paths its stat data cannot vouch for.
   Git:
   one call;
   disk:
   once per tracked path for the capture;
   ZFS:
   one snapshot and one clone,
   with fixed metadata reads.
5. First to last `attachedMountIdentity`
   (`add_proof_attempts.rs:180`,
   `add_mount.rs:265` to `:282`):
   `zfsMount` polls the slot's mount table for this command's own view of the clone.
   The four log lines in each add are one read at once and then polls about 50 ms apart.
   Disk:
   fixed mount table and folder metadata reads;
   no per-file work.
6. Last `attachedMountIdentity` to `worktreeTrash`
   (`add_fill.rs:170`,
   `:220`):
   this gap holds `zfsProof` and the walk and moves of `zfsLeaveOuts`,
   and prints nothing until the leave-out's last line (`worktree_trash.rs:394` to `:405`).
   `zfsProof` calls `prove_the_clone` (`add_frozen_proof.rs:62` to `:119`),
   which reads and hashes the copied index and walks every captured path
   (`add_capture_tree.rs:157` to `:216`),
   with content hashes for the digest set (`add_frozen_proof.rs:167` to `:199`).
   `zfsLeaveOuts` calls `leave_out_the_clone` (`add_fill_leave_outs.rs:46` to `:66`),
   which takes tracked paths from the captured index in process
   (`worktree_trash_protected_paths.rs:41` to `:62`)
   and runs `prune_snapshot_with` (`worktree_trash.rs:220` to `:405`).
   The walk lists every directory and entry once
   (`worktree_trash_leave_out_walk.rs:248` to `:359`,
   `:400` to `:430`) and renames 449 directories into the clone's trash by rename
   (`worktree_trash.rs:331` to `:355`).
   Disk:
   once per tracked path in `zfsProof`,
   and one listing per folder and entry in the leave-out walk;
   Git:
   none.
7. `worktreeTrash` to `worktreeSnapshotPlaceholders`
   (`add_fill_leave_outs.rs:55`,
   `worktree_snapshot_placeholders.rs:271` to `:321`):
   the stand-in sweep lists the folders that hold worktrees and removes or takes aside stand-ins.
   Here it logged 0 stand-ins and 0 folders taken whole.
   Disk:
   fixed folder listings;
   no per-file work.
8. `worktreeSnapshotPlaceholders` to `worktreeDirtyRestore`
   (`add_fill.rs:271` to `:295`,
   `add_fill_restore.rs:129` to `:161`):
   this gap holds `zfsPrivateIndex`,
   the clean's untracked list,
   the ignored list,
   the move of files another writer changed,
   and `restore_dirty_carrying`.
   The two lists are one Git call each
   (`worktree_dirty_restore_stage_git_questions.rs:135` to `:171`,
   `:186` to `:202`).
   `restore_dirty_carrying` (`worktree_dirty_restore.rs:258` to `:345`)
   runs `git clean --force -d` once (`:290` to `:310`),
   walks the index in `remove_the_files_the_reset_cannot_see`
   (`worktree_dirty_restore.rs:139` to `:177`,
   one entry metadata read per tracked path in `worktree_clean_tree_walk_by_content.rs:258` to `:336`,
   the stat at `:313`,
   content read where `:329`),
   runs `git read-tree --reset -u` once (`:316` to `:330`),
   and proves the result with `git diff-index --cached`,
   `git ls-files --others` and `git diff-files`
   (`worktree_dirty_restore_proof.rs:119` to `:210`).
   Its log line reports clean done at 182,
   176 and 174 ms;
   reset at 602,
   595 and 594 ms;
   and proof finished at 826,
   810 and 805 ms,
   all measured from the start of `restore_dirty_carrying`.
   The rest of this item,
   606,
   591 and 606 ms,
   lies before that start,
   in the private index,
   the two listings and the moves.
   Disk:
   one metadata read per tracked path and content reads for unvouched entries;
   Git:
   two listings,
   clean,
   reset and the proof's calls,
   each fixed.
9. `worktreeDirtyRestore` to the last `worktreeCloneConversionFence`
   (`add_fill_restore.rs:162` to `:170`,
   `add_fill_conversion_write.rs:117` to `:121`):
   `write_the_conversion_paths` calls `fence_the_attributes_however_many_convert`
   (`worktree_clone_conversion_fence_attributes.rs:473` to `:478`),
   which reads the captured index in process and asks Git once for the attributes of every path
   (`attributes_for`:
   `:183` to `:216`,
   one `git check-attr --all -z --stdin`);
   then `decide_the_paths` (`worktree_clone_conversion_fence.rs:105` to `:114`)
   asks Git once for every blob's size with `git ls-tree -r -l -z`
   (`worktree_clone_conversion_git_reads.rs:173` to `:189`) and decides every tracked path in memory
   (`worktree_clone_conversion_fence.rs:132` to `:180`,
   the summary at `:168` to `:175`).
   Here the fence carried 58,327 paths and left 2,105 to Git.
   Git:
   two calls,
   each reading every path in one process;
   disk:
   none in the loop itself,
   but one Git process walks every path.
10. Last fence to `addFillLargeFiles`
    (`add_fill_conversion_write.rs:139` to `:143`):
    `leave_the_large_files_the_clone_holds`
    (`add_fill_large_files_the_clone_already_holds.rs:660` to `:704`) reads the private index,
    checks the 2,105 fenced paths,
    runs one `git check-attr` for the pointer paths (`:616` to `:617`),
    and opens and stats each pointer path (`:484`).
    Here it left 2,088 large files unread,
    hashed 14,
    and kept 3 paths for Git.
    Disk:
    one open/stat per pointer path and 14 file reads;
    Git:
    two settings reads and one attribute query.
11. `addFillLargeFiles` to `addFillConversionWrite`
    (`add_fill_conversion_write.rs:154` to `:169`):
    one `git checkout-index --force -u -z --stdin` writes the 3 paths through Git's conversion
    (`worktree_clone_conversion_fence_write.rs:225` to `:282`,
    the arguments at `:270`).
    Git:
    one call for 3 paths.
12. `addFillConversionWrite` to `addFillPostRestoreCheck`
    (`add_fill_restore.rs:171` to `:174`):
    `check_the_written_paths` (`add_fill_post_restore_check.rs:80` to `:117`) reads both index files,
    finds the entries whose object,
    mode or stat data changed (`:152` to `:174`),
    and stats each written path once (`:105` to `:107`).
    Here it checked 3 paths.
    Disk:
    one stat per written path;
    Git:
    none.
13. `addFillPostRestoreCheck` to `addFillRestore`
    (`add_fill_restore.rs:175` to `:193`):
    writes the restore's change records when the proof is fresh,
    then prints the restore's summary line.
    Disk:
    fixed bookkeeping;
    no per-file work beyond the 3 written paths already checked.
14. `addFillRestore` to first `packageRepair`
    (`add_fill.rs:307` to `:335`,
    `add_route_run.rs:346` to `:348`,
    `add_route_run_end.rs:185` to `:260`,
    `worktree_trash_hand_over.rs:368` to `:405`):
    this gap prints nothing and holds the pointer exchange,
    the result check,
    the capture removal,
    the origin snapshot unmount,
    the start of `zfsFinish`,
    and the manifest list
    (`the_git_facts_a_package_repair_is_given.rs:153` to `:180`,
    one `git ls-files -z --full-name -- *Cargo.toml` at `:162` to `:166`).
    For a kept ZFS trash with no inherited entries,
    `repair_and_hand_over_with` calls the repair without writing a trash record or waking the service
    (`worktree_trash_hand_over.rs:375` to `:387`).
    Git:
    one manifest listing;
    disk:
    fixed record and exchange work.
15. First `packageRepair` to final `packageRepair`
    (`package_repair.rs:237` to `:258`,
    `:297` to `:325`,
    `package_repair_relink_here.rs:310` to `:365`,
    `package_repair_relink_hand_over.rs:215` to `:251`):
    the two `packageRepair` lines at the same millisecond say pnpm and the toolchain are the service's work.
    `hand_the_links_over` decides both tools are needed,
    writes the relink record,
    wakes the service and waits up to 250 ms for its claim
    (`package_repair_relink_hand_over_on_the_runtime.rs:272`,
    `RELINK_CLAIM_WAIT` at `longest_waits.rs:120`).
    The same task runs the Cargo lane (`package_repair.rs:304` to `:307`):
    one Cargo program lookup and one common-directory Git ask
    (`package_repair_cargo.rs:189` to `:230`),
    then 108 manifest directories are read concurrently
    (`:245` to `:271`,
    `cargo metadata --locked --offline --no-deps`).
    Each workspace logs its plan at `package_repair_cargo_one_workspace.rs:226` to `:229`:
    92 `FillFromTheSource` and 16 `Nothing` in every add.
    The 92 are written into one prewarm record for the service.
    The workspace results span 388,
    339 and 355 ms,
    from 97,
    379 and 383 ms after the relink lines.
    The final repair line prints 7 findings,
    and the person's line that follows names the queued relink record and the 92 Cargo fills.
    Git:
    one common-directory ask and one `cargo metadata` per workspace;
    disk:
    Cargo reads each workspace's manifests and lock;
    no walk of the worktree's files.

### The restore when the clone already holds the requested tree

The coordinating session's reading is right.
`the_restore_still_runs` (`add_fill_restore.rs:67` to `:77`) returns false only after the exchange,
after the worktree's own index already stands,
or when the exchange was prepared.
Otherwise it returns true when `index.pending` exists
or the copied `.git` is a directory.
It never reads the source's HEAD tree,
the requested tree,
or the source's changes.
`add_fill.rs:292` to `:295` calls `restore_the_clone` whenever it answers true.
The capture records both `head` and `source_head`
(`add_capture.rs:389` to `:403`),
and the record writes and reads them
(`add_capture_record.rs:95` to `:96`,
`:174` to `:175`),
but no fill step compares them or their trees.

Under three conditions,
the tracked rewrite and its own proof have nothing to do:

- (a) the source's HEAD tree is the requested commit's tree;
- (b) every tracked file of the source holds that tree's bytes at the capture;
- (c) the clone is proved equal to the capture.

The source's index also has to equal that tree for the reset to have nothing to do;
the clean check already proves that before it walks files
(`worktree_clean_tracked_proof.rs:247` to `:253`),
and in these adds the refusal was a file as new as the index,
which comes after that index-against-tree check.

With (a),
(b),
(c) and that index equality,
these parts of `restore_dirty_carrying` have nothing to do:

- `remove_the_files_the_reset_cannot_see`
  (`worktree_dirty_restore.rs:139` to `:177`) has no differing tracked file to remove.
- `git read-tree --reset -u <the commit>`
  (`worktree_dirty_restore.rs:316` to `:330`) has no path to write.
  The logs give these two together as the reset portion,
  from clean done to reset done:
  420,
  419 and 420 ms.
- `prove_restored`
  (`worktree_dirty_restore_proof.rs:119` to `:210`) checks the index against the tree,
  the untracked names,
  and the files against the index.
  Its index and file checks add nothing after (a),
  (b) and (c);
  checking that the removed untracked entries are gone still stays.
  The logs give the whole proof portion as 224,
  215 and 211 ms,
  without splitting those three calls.
- The full-tree `git clean --force -d`
  (`worktree_dirty_restore.rs:290` to `:310`) still has the source's untracked entries to remove,
  so its effect does not vanish;
  only the full-tree scan can shrink to targeted removal.
  Its measured clean portion is 182,
  176 and 174 ms.

Everything else after `worktreeTrash` must still run:

- `worktreeSnapshotPlaceholders`
  (`worktree_snapshot_placeholders.rs:271` to `:321`) sweeps stand-ins when any exist;
  these adds logged 0 and took 1,
  1 and 0 ms.
- `zfsPrivateIndex`
  (`add_fill.rs:271` to `:289`,
  `add_index.rs:89` to `:106`) builds `index.pending` with the derived extensions dropped and the checksum remade;
  its cost is inside the 606,
  591 and 606 ms before the restore and has no timestamp of its own.
- `zfsCleanList`
  (`add_fill_restore.rs:129` to `:132`) lists the clone's untracked entries;
  it is still needed to find files another writer made during the add,
  and its cost is inside the same 606,
  591 and 606 ms.
- `listed_ignored`
  (`add_fill_restore.rs:141` to `:145`) still tells the set-aside walk which ignored entries are carried;
  its cost is in the same row and not split.
- `set_aside_who_wrote`
  (`add_fill_restore.rs:146` to `:149`,
  `add_fill_keep_the_writers_files.rs:37` to `:62`)
  still walks the captured entries and the listed paths and moves every file
  another writer changed since the capture into trash;
  its cost is in the same 606,
  591 and 606 ms.
- The untracked entries of the source still have to leave the clone.
  Today `git clean --force -d`
  (`worktree_dirty_restore.rs:290` to `:310`)
  removes them after `set_aside_who_wrote` leaves the source's own untracked baseline in place
  (`add_fill_keep_the_writers_files.rs:45` to `:48`,
  `:155` to `:169`),
  and `prove_restored`'s untracked listing proves them gone
  (`worktree_dirty_restore_proof.rs:137` to `:203`).
  The source's status already names them in `ChangedPaths.untracked`
  (`worktree_snapshot_source_changed_paths.rs:91` to `:102`,
  `:306` to `:322`),
  and the clone equals the capture.
  The cheapest right way is to remove exactly those named entries through the clone's held handles,
  keeping ignored entries and refusing a replaced object;
  where one is a wholly untracked directory that may hold ignored entries,
  Git can be run on that path alone with a literal pathspec.
  That needs no `git clean` walk of the whole tree;
  the logs give only the full clean's 182,
  176 and 174 ms and do not measure a targeted removal.
- Git's own conversion still has to run:
  the attributes and blob-size fence
  (`add_fill_conversion_write.rs:117` to `:121`),
  the large-file decision (`:139` to `:143`),
  the `git checkout-index` write (`:154` to `:160`) and the post-restore check (`:171` to `:174`).
  Holding the tree's bytes does not prove the checkout's converted bytes,
  and these took 1,916,
  259 and 269 ms for the fence,
  103,
  83 and 84 ms for the large files,
  72,
  66 and 66 ms for the write,
  and 38,
  35 and 35 ms for the check.
- The restore change record still has to be written for the conversion writes
  (`add_fill_restore.rs:175` to `:184`),
  the private index must still be published and swapped with the copied `.git`,
  and the result must still be checked
  (`add_fill.rs:307` to `:335`).

### What makes condition (b) unproven today

The preflight clean check refuses the first tracked file whose stat data cannot vouch for it
without reading its content.
`stat_finding` returns `Racy` when the stored modification time is at or after the index second
(`worktree_clean_stat_verdicts.rs:363` to `:367`),
with the sentence the logs show about a file as new as the index.
The source check calls `check_clean` with no conversion environment
(`worktree_clean.rs:176` to `:200`,
`worktree_clean_tracked_proof.rs:375` to `:378`),
which takes the stat-only walk
(`worktree_clean_tracked_proof.rs:254` to `:260`),
not the content walk (`:262` to `:274`).
After every merge,
pull or commit into the main folder,
the index is written in the same second as the files it updates,
so those files are racy;
the wrapper stops on the first one and takes the dirty-source path
(`worktree_snapshot_source.rs:425` to `:437`).
`git status`,
which the dirty path runs for its changed paths,
settles a racily clean entry by content as Git does
(`worktree_clean_content.rs:350` to `:352`);
the coordinating session's read of that output in these adds is two untracked entries and no tracked change,
and the wrapper still sets `dirty` because it counts the untracked entries as changes.

What it costs to read the content of exactly those files:
Git's own content proof already exists as `ContentJudge::agrees`
(`worktree_clean_content.rs:436` to `:495`):
it reads a bounded file,
hashes `blob <length>\0` plus its bytes in the repository's object format,
and compares that name with the index entry's object name
(`worktree_clean_content.rs:76` to `:87`,
`:482` to `:488`).
It refuses a path whose conversion rule or carriage return makes raw bytes inconclusive
(`:468` to `:481`,
`:489` to `:493`),
and the largest file it reads is `CONTENT_LIMIT`,
32 MiB
(`:67` to `:69`,
`:401` to `:409`).
The capture already reads every tracked path whose stat data cannot vouch for it
or that is racy,
to take its SHA-256 digest
(`add_capture.rs:321` to `:336`,
`:416` to `:449`).
So comparing those files with the tree needs no second file read if that same pass also computes
or checks the repository object name;
it needs the index entry's object name,
which `StatEntry` does not carry today
(`worktree_clean_stat_verdicts.rs:223` to `:230`),
so the index would be parsed for the ids.
The logs name one racy file and give neither the count nor the total bytes of the racy set,
so the reading cost cannot be given in milliseconds from them.
For a racy file that a conversion attribute or carriage return makes inconclusive,
the content judge refuses,
so that file or that source still takes the restore unless Git's own filtered hash settles it.

### What the source's untracked entries need

They are in the clone because the clone is a snapshot of the source working tree.
Today `set_aside_who_wrote` keeps the source's baseline untracked entries
(`add_fill_keep_the_writers_files.rs:45` to `:48`) and moves only entries written since into trash (`:205` to `:219`);
then `git clean --force -d` removes the baseline untracked entries
(`worktree_dirty_restore.rs:290` to `:310`) at the measured 182,
176 and 174 ms,
and `prove_restored` lists untracked names again to prove none remains
(`worktree_dirty_restore_proof.rs:137` to `:203`).
The source's own list is already in `ChangedPaths.untracked`,
from the same `git status` that the dirty path runs
(`worktree_snapshot_source_changed_paths.rs:306` to `:322`);
in these adds it held two entries and the first was a folder.
The cheapest right way is to delete exactly those recorded baseline paths from the clone
through held directory handles after `set_aside_who_wrote` has moved anything newer,
with the object check the restore already uses for paths it removes
(`worktree_dirty_restore.rs:181` to `:207`),
keeping ignored entries;
if a baseline folder can hold ignored entries,
run Git only on that path with a literal pathspec.
Then no whole-tree clean walk is needed,
and checking the baseline names are gone replaces the untracked proof;
neither cost is in the logs.

## What the written rules say

### Why the restore runs on every ZFS add

`SPEC.md` lines 6463 to 6466 describe the route:

> This is plan steps 10 and 11's route:
> the frozen proof of every add,
> the restore that makes the clone equal to a checkout of the commit the caller asked for,
> and the delegation split the owner chose on 2026-11-24.

`SPEC.md` lines 7147 to 7156 state the step as always running:

> - The clone is then restored,
>   through the same restore the snapshot rung runs against a stage:
>   the ignored paths are listed,
>   `git clean --force -d` removes the untracked files no ignore rule covers,
>   the files the index's stat data cannot vouch for are read and those whose bytes differ are removed,
>   `git read-tree --reset -u <the commit the caller asked for>` writes what differs,
>   and the result is proven,
>   so the mounted tree becomes Git's own checkout of that commit whether the source was clean,
>   held uncommitted edits,
>   or its `HEAD` was another commit.

`SPEC.md` lines 1776 to 1781 name the exact case of these adds:

> Git's status listing nothing is an answer,
> not a failure:
> a main checkout whose index was written in the same second as its files (a merge,
> a pull or a landed commit just did that) or whose tracked file was touched without a change is snapshotted
> and restored like any other,
> and says nothing about left-out changes because there are none.

`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md` lines 1578 to 1581 say:

> The restore turns the clone into Git's own checkout of the commit the caller asked for,
> in nine steps.
> The order is this revision's answer to H2:
> nothing under a real name is published before the finished tree is proven.

Its step 6,
lines 1630 to 1636,
runs the whole restore on every add:

> 6. Run the btrfs rung's own `restore_dirty` with the clone's root as its stage and with the private index:
>    list the ignored paths,
>    run `git clean --force -d` (untracked files that no ignore rule covers go,
>    ignored files stay),
>    settle by content the entries the private index cannot vouch for,
>    run `git read-tree --reset -u <the commit the caller asked for>`,
>    and prove the result with `prove_restored`.

The design's proposal quotes the decision
"Verified restore" (`doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 2705 to 2713):

> - Dirty source on rung 1.
>   Decided:
>   "Verified restore (Recommended)",
>   a verified dirty-main restore comparable to Btrfs.
>   The unselected clean-only route would have narrowed the proof but lost clone speed on a dirty main checkout,
>   and the main checkout here usually holds other sessions' uncommitted edits.
>   Dirty support needs a defined Git/index and ignored-state restore,
>   with a frozen proof,
>   and neither route accepts an unproved source.

`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md` lines 208 to 224
record that the route still runs on a very dirty source:

> ### A very dirty main checkout is warned about and still takes this route
>
> Asked:
> this route restores each changed file after cloning,
> so with very many changed files it can be slower than Git's own checkout;
> should it decline above a measured count,
> as the other clone route does.
> The project selected "A:
> decline above a measured count (Recommended)" with the note "warn about a measured count,
> but still do it."
> Asked which of the two readings was meant,
> the project chose "A:
> warn,
> still use the fast route (Recommended)":
> "Above the measured count the add clones and restores as usual
> and prints a warning that Git's own checkout may have been quicker for this many changed files.
> It never declines for dirtiness."

No decision found here rules out this candidate.
The recorded decisions require a verified dirty-main restore,
keep serving dirty sources instead of declining for dirtiness,
and reject the clean-only route that would send a dirty source to Git's own checkout.
None says the tracked reset must run when proof has already shown the source and clone equal the requested tree.
What stands against the candidate now is the implementation's unconditional
`the_restore_still_runs` (`add_fill_restore.rs:67` to `:77`),
the design's step 6,
and `SPEC.md` lines 1776 to 1781,
which explicitly says a same-second merge is restored like any other.
A skip would change that sentence and the design step,
not a decision that was chosen against it.

### What must be true when the add answers

`package/git-policy/cli/SPEC.md` lines 7232 to 7242 say:

> - The result is checked:
>   the slot's `.git` is the pointer this add saved,
>   it names this add's registration,
>   the registration's `commondir` is this repository,
>   and the registration holds the published index.
>   The phase becomes `filled`.
> - The add records any cleanup,
>   requests package repair and then wakes the service for cleanup.
>   The service can finish that work after the command returns.
>
> A record at `phase=filled` means the slot is a whole worktree,

The pointer exchange leaves no gap in `.git`.
Lines 7229 to 7231 say:

> and one `renameat2(RENAME_EXCHANGE)` swaps the pointer with the copied `.git`.
> The slot therefore holds a `.git` at every instant:
> the copied directory before the call and the pointer after it.

The same rule is recorded in
`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md` lines 92 to 94:

> the copied `.git` stays until the last step,
> and the pointer and the copy then change places in one exchanging rename,
> so that no moment and no kill leaves the folder without a `.git`.

Before that exchange,
the clone is proved and its tracked tree is restored and checked.
`SPEC.md` lines 6898 to 6911 say the frozen proof compares the clone with the capture
before any byte is written,
and reads the bytes of paths whose stat data cannot vouch for them.
Lines 7207 to 7225 say the written paths are compared with the file's own facts
before anything is published,
and the check costs one `lstat` for each written path.

### What may come after the answer, and why

The owner's rule after an add copied ignored files for 45 minutes is in
`doc/decision/owner-answers-of-2026-12-25-on-the-overloaded-computer.md` lines 24 to 28:

> - On a worktree add that copied ignored files for 45 minutes:
>   "that looks like another defect of our git wrapper.
>   Some ops can wait and should be async.
>   Some ignored files can't wait;
>   but some can."

The files a worktree needs at once are there from the clone snapshot.
`SPEC.md` lines 11680 to 11689 say:

> The separate ignored-file copy never runs for an add the route serves.
> ...
> Nothing copies the ignored files into a clone because the clone's tree already carries them:
> its dataset is a copy on write of the checkout's,
> taken at the origin snapshot the add recorded.

What already waits,
and where `SPEC.md` says so:

- The pnpm relink and toolchain install are the commit service's work when a service answers.
  Lines 11154 to 11157:

  > The add writes this tool in the `relink` record it hands to the commit service,
  > which runs it after the add returns,
  > and runs it here when no service took the record,
  > because a worktree whose copied links were never relinked resolves the source's packages without an error.

  Lines 11158 to 11165 say a hand-over no service took,
  or whose service did not claim within its wait,
  is the add's own work before it returns.
  Lines 11167 to 11168:

  > A claim a killed add left is requeued by its lease,
  > and a service relinks the worktree then.

- The filling of Cargo build directories is the service's work after the answer.
  Lines 11277 to 11279:

  > The prewarm job's clean,
  > which runs in the service after the add returned and when the person may be working in the worktree,
  > never writes that lock:

- Emptying the trash is queued and never awaited.
  Lines 2351 to 2354:

  > The add records a cleanup job in the common Git directory as soon as the worktree is available.
  > It then requests package repair before sending the wake for cleanup.
  > This gives the service a chance to handle relinking and Cargo preparation before a long deletion starts.
  > The add never waits for that deletion.

  Lines 2338 to 2346 say the leave-out's cache,
  other-checkout and run-record entries "go into the trash by rename only,
  and the command that made it never empties it".
  For a ZFS clone,
  lines 2380 to 2387 add:

  > A ZFS clone's trash is marked kept in its manifest,
  > because its set-aside directories and the copied Git administration the clone's exchange moved there
  > share blocks with the source snapshot and removing any of them frees no space.
  > For a kept trash the service removes nothing of the add's trash:
  > it leaves the trash directory,
  > its manifest,
  > the copied Git administration and the directories the add set aside until the worktree is removed,
  > and the manifest still records the copied administration for the add's resume proof.

  Lines 2396 to 2398:

  > A trash made by a btrfs snapshot or by copying is not marked kept and is emptied as before,
  > and a worktree removal destroys a clone's dataset or removes the worktree folder with its kept trash in one step,
  > also when the service is not running.

  The earlier decision in
  `doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md` lines 314 to 318 says:

  > 5.  The copied `.git` goes to a hidden trash in the new worktree,
  >     emptied after the add returns.
  >     Not taken:
  >     delete it before returning,
  >     a slower add.

  For the ZFS clone the current `SPEC.md` lines 2380 to 2387 keep that trash until the worktree is removed,
  so the service removes none of it after the answer.
  `doc/decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md`
  lines 19 to 20 say `.claude/cli-git-trash` "stands only while the Git wrapper has something in its trash".

- Stand-ins of nested subvolumes are swept by the leave-out before the answer,
  but their deletion is the service's work after the answer.
  `SPEC.md` lines 2222 to 2223:

  > The stand-ins are deleted after the add returns by the same commit service and in the same work item as the rest
  > of the trash,

- The add needs no answer from the service for the trash record.
  `SPEC.md` lines 2404 to 2407:

  > The wake waits `HAND_OVER_GREETING_WAIT` for the service's greeting and never the commit's `START_WAIT`:
  > the record is written before the wake and the add needs no answer to it,
  > so a service that greets nothing costs the record one look or one later wake and never the add's work

- Work handed over may outlive the command.
  `SPEC.md` line 30438:

  > Work handed to the service can continue after the add returns.

### The task list item about the relink after the add's answer

`doc/handover/cli-git-rust-implementation.md` line 136 records the open question
"Whether the relink may go on after the add has answered" (task 114).
What is already so:

- When a commit service takes the relink record,
  the pnpm and toolchain tools already run there after the add returns
  (`SPEC.md` lines 11154 to 11157,
  `package_repair_relink_here.rs:356` to `:365`).
  In all three logged adds the two `packageRepair` lines say pnpm and the toolchain are the service's work,
  and the line after the findings says the pnpm relink and the toolchain install are queued,
  naming the relink record and its queue states.
- The add still writes that record,
  wakes the service and waits up to 250 ms for its claim
  (`package_repair_relink_hand_over.rs:215` to `:251`,
  `package_repair_relink_hand_over_on_the_runtime.rs:272` to `:290`),
  so the hand-over itself is on the waiting path.
- When no service takes the record,
  the add itself runs the relink before returning.
  `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md` lines 21 to 25 record that choice:

  > - The add whose relink request no commit service took:
  >   "Relink in the add (Recommended)".
  >   The add runs the relink itself before it returns,
  >   as the wake branch builds it at `a2f64e8f36`,
  >   so the worktree can build on return and the printed promise is true;

  Its lines 26 to 28 record the cost and that it falls only when no service took the request.
  The same record's lines 75 to 83 keep the separate answer "No wait on the add" for other programs' writes.
- The Cargo lane is not relinked by that service record.
  It still lists every tracked `Cargo.toml`,
  runs one `cargo metadata` per workspace and its source counterpart,
  and writes the prewarm record before the add returns
  (`package_repair_cargo.rs:165` to `:365`,
  `package_repair_cargo_one_workspace.rs:151` to `:245`).
  In the three logs that lane is 719 to 874 ms.

### What a killed add leaves

`SPEC.md` lines 7279 to 7281:

> A kill at any step leaves the claim,
> the slot and whatever Git registered,
> and the record's phase names the last step that wrote.

`SPEC.md` lines 7242 to 7248:

> A record at `phase=filled` means the slot is a whole worktree,
> so a second `git worktree add` at it refuses and prints the slot's state,
> its dataset and the one next safe action
> ...
> a record at an earlier phase resumes the add from that phase,
> and a removal's plan that names the clone refuses before the claim.

`SPEC.md` lines 7302 to 7313 say that with no holder,
at phases `claimed`,
`slot`,
`registered` and `settling`,
a slot whose `.git` file names a registration with an index runs the command,
and any other slot tells the person to run the same `git worktree add` again;
at `snapshotted`,
`cloned` and `mounted` it goes on to the settling.
`doc/decision/cli-git-zfs-step-10-add-time-lock-and-binding-record.md` line 90 records the choice
"A failed add keeps what it made;
next add resumes".
Its lines 58 to 60 record the copied Git administration:

> "...and the copied Git administration,
> kept until the pointer's exchange and then left in the wrapper's trash for the disposal;
> the pointer install as that exchange;
> ...".

A kill after `phase=filled` but during the repair at the end leaves the slot a whole worktree;
the relink or prewarm record already written stands for the service,
and a work the kill happened before is not queued.
A kill during the relink or prewarm service work leaves the queue record,
and the queue's claim recovery takes it again;
for a relink,
`SPEC.md` lines 11167 to 11168 say:

> A claim a killed add left is requeued by its lease,
> and a service relinks the worktree then.

## The candidates

### Candidate 1: skip the tracked restore when the clone already holds the requested tree

How it works on concrete files:
the fill proves (a) the source's HEAD tree equals the requested commit's tree
by comparing the two commit objects' tree ids,
and proves (b) every tracked file of the source holds that tree's bytes at the capture:
stat data for the files Git's fast path vouches for,
and a content hash through `ContentJudge::agrees` for the racy or stat-unvouched files,
which is exactly what Git does for them.
The capture read already reads the racy files for its digest,
so adding the repository object hash there avoids a second read.
With (c) the existing frozen proof shows the clone equals the capture,
and the source index equals the requested tree (`worktree_clean_tracked_proof.rs:247` to `:253`).
Then `restore_the_clone` skips `remove_the_files_the_reset_cannot_see` and `git read-tree --reset -u`,
and its result proof checks only that the removed untracked entries are gone.
It still creates the private index,
lists untracked and ignored entries,
moves files another writer changed since the capture into trash,
removes the source's baseline untracked entries exactly,
runs the conversion fence,
large-file decision,
`git checkout-index` write and post-restore check,
writes the restore change records,
exchanges the pointer and checks the result.

The milliseconds it saves in the three logs:
the reset portion,
from clean done to reset done,
is 420,
419 and 420 ms.
The proof portion is 224,
215 and 211 ms,
of which the untracked-absence check still has to stay or be replaced by a check of the removed entries,
so the whole proof is an upper bound.
The clean portion is 182,
176 and 174 ms,
but the source's untracked entries still need removal;
only the whole-tree scan can shrink to a targeted removal,
whose cost is not measured.
The whole `restore_dirty_carrying` is 826,
810 and 805 ms,
which is the most this candidate can save;
the 606,
591 and 606 ms before it stays.
The conversion work after it stays measured at 1,916,
259 and 269 ms for the fence,
103,
83 and 84 ms for the large files,
72,
66 and 66 ms for the write and 38,
35 and 35 ms for the check.
The 41,
40 and 42 ms after that check includes the restore change record the conversion paths still need,
and the final check and exchange stay inside the 335,
329 and 288 ms before `packageRepair`.

The logs do not name one total saving for the candidate because three parts are unmeasured:
the cost of the content proof for the racy files,
the cost of targeted removal of the source's untracked entries,
and whether the untracked-absence proof can be replaced by checking the removed names.
The measured skippable pieces with no replacement are the reset's 420,
419 and 420 ms,
plus the tracked part of the 224,
215 and 211 ms proof.
Counting the whole proof and the whole clean as saved gives the ceiling of 826,
810 and 805 ms.

What a person or a program sees who enters the folder right after the answer:
nothing different.
The tracked tree still holds the requested commit's bytes,
the untracked entries are gone,
the ignored entries stay,
the conversion paths are still written through Git,
and the record reaches `phase=filled` with the pointer exchanged.

What is left after a kill at each point:
the same claim,
slot,
registration and record phases as today.
A kill before the skip decision is re-evaluated on the next add from the capture and proof,
because the snapshot is immutable and the capture names the requested and source commits.
A kill after the private index and after targeted untracked removal leaves
`index.pending` and the remaining state for the next add,
which repeats the idempotent removal and the conversion steps as today.
A kill after the exchange and pointer move leaves the same state as today.
No new durable record is needed beyond what the fill already writes.

What it gives up:
the proof of condition (b) costs a content hash of the racy files,
and a racy file with a conversion attribute or carriage return is refused by `ContentJudge`,
so those sources or paths still take the full restore unless Git's own filtered hash is
added or the restore is kept for them.
Reading every tracked file instead of the stat-vouched ones would cost the 5 to 9 s per add
that the design's V1 rejected (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`).
The source's untracked entries need a correct targeted removal that keeps ignored entries;
a folder that can hold ignored entries needs Git or an ignore-aware removal.
The `SPEC.md` sentence that same-second merges are restored like any other needs changing.

How often it applies:
an add at the main folder's own HEAD,
or at `origin/main` when the main folder's HEAD is that commit,
meets (a) whenever the requested commit's tree equals the main HEAD tree;
all three logged adds requested `31f9d6ec542`,
the commit the branch started from,
which the coordinating session reports as the main folder's HEAD,
and the source line names two uncommitted paths with an untracked folder first,
so all three meet (a) and the tracked-file part of (b) once the racy file is content-checked,
as the coordinating session read Git's status to list no tracked change;
(b) fails when the main folder has any tracked change against its HEAD,
and (a) fails for an add at another commit or branch whose tree differs,
which is every ordinary add of another commit.
An add at an earlier or later commit with the same tree also meets (a).
A main folder with a conversion-attribute racy file may fail the content judge.

### Candidate 2: run the conversion fence's read beside the fill

How it works on concrete files:
the fence reads the source's attributes with one `git check-attr --all -z --stdin`
over every tracked path (`worktree_clone_conversion_fence_attributes.rs:183` to `:216`),
reads blob sizes with one `git ls-tree -r -l -z`
(`worktree_clone_conversion_git_reads.rs:173` to `:189`),
and decides every path in memory (`worktree_clone_conversion_fence.rs:132` to `:180`).
In the three adds that took 1,916,
259 and 269 ms.
Nothing in those reads changes the clone,
and they need only the source,
the commit and the captured index,
not the restored clone.
Today `add_fill_restore.rs:162` to `:170` runs them after the restore.
They could start after the origin capture stands and run beside the proof,
the leave-out walk and the restore,
with the conversion write and the check still after the restore.

What a person or a program sees who enters the folder right after the answer:
nothing different.
The worktree has the same bytes,
the same index and the same `phase=filled` record as today.

What is left after a kill at each point:
a kill during the fence's read leaves no new state,
because the read writes no file.
The record still names the last phase,
and the next add at the slot reruns the fence as it does today.
A kill after the conversion write and check leaves the same records as today.

What it gives up:
the fence and the restore read the same disk at once,
so the gain may be smaller than the fence's measured time if they contend.
The fence must be decided against the same source state the snapshot carries,
not a later live source;
a changed `.gitattributes` in the source must either be refused or pinned to the capture.

### Candidate 3: move the Cargo package-repair lane after the answer

How it works on concrete files:
the add would stop listing every tracked `Cargo.toml` and running `cargo metadata` in each workspace before returning.
Instead it would write one durable work record naming the worktree,
and the commit service would run the same manifest listing,
workspace reads,
`FillFromTheSource` decisions and prewarm recording after the answer,
as it already does for the relink and the prewarm filling.
In the three adds the Cargo lane took 719,
719 and 739 ms of the package repair,
plus its share of the manifest list before the first `packageRepair` line.
All 108 workspace reads produced 92 `FillFromTheSource` and 16 `Nothing` in each add,
with no workspace needing a clean or a move of build state inside the worktree.

What a person or a program sees who enters the folder right after the answer:
a whole worktree with its restored tracked tree and its copied ignored files.
The pnpm and toolchain relink is already queued,
and the Cargo build-directory fills are not yet named in a prewarm record.
A build that starts at once compiles its dependencies itself and is correct but slower,
as `SPEC.md` lines 11385 to 11388 say for a worktree with no build directory.
If a workspace has a copied build directory inside the worktree,
a build can start before the record and reuse artifacts Cargo would call fresh;
that was the measured wrong result in `doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md`,
so this candidate needs a cheap guard for that layout or must refuse it.

What is left after a kill at each point:
a kill before the add writes the work record leaves the whole worktree with no repair record,
as a kill before the current prewarm hand-over does now;
`phase=filled` is already written at `add_route_steps.rs:205` to `:206`.
A kill after the record is written leaves the service record,
which the existing queue lease retries,
and the service reads the worktree again before acting.
A kill in the service leaves the worktree as the add left it and the record pending or claimed.

What it gives up:
the first build after the answer is slower when the service has not filled the build directories yet.
The default target layout with copied build state inside the worktree can silently
build with the source's paths unless the add still does the metadata read and the move aside before answering.
It adds one more durable work item and its proof against a replaced worktree.

### Candidate 4: run the clone proof and the leave-out walk beside each other

How it works on concrete files:
`zfsProof` walks every captured path in the clone and compares its facts
(`add_frozen_proof.rs:62` to `:119`,
`add_capture_tree.rs:157` to `:216`),
while `zfsLeaveOuts` walks every directory and entry of the clone to find caches,
run records and other checkouts (`worktree_trash_leave_out_walk.rs:400` to `:430`).
Both are reads of the clone and neither writes until the proof is done.
Today `add_fill.rs:168` to `:239` runs the proof first and the leave-out second,
and both fit inside the 1,039,
1,036 and 1,039 ms gap.
The walks could run together,
then the `aside.put` moves could wait for the proof to pass.

What a person or a program sees who enters the folder right after the answer:
nothing different;
the worktree and the record are as today.

What is left after a kill at each point:
both walks are read-only,
so a kill during either leaves the same state as today,
and the next add reruns both from the record's phase.
If the proof refuses,
no move has happened,
so the refused clone still matches the capture.

What it gives up:
both walks read the same clone and disk at once,
so the measured gap may not shrink by the smaller walk.
The logs do not split that gap between proof and leave-outs,
so their savings cannot be named from these three adds.
A failed proof wastes the leave-out walk's work,
and the code gains a second concurrent walk with its own failure order.

### Candidate 5: move the leave-out walk and moves after the answer

How it works on concrete files:
the clone still carries the source's caches,
run records and copies of other checkouts at the answer;
the service would later walk the recorded clone and rename those listed directories into its trash,
using the same kind of durable record and identity checks as trash disposal,
and only when they still are the recorded objects.
The nested `.git` pointers must still be unlinked before the answer,
because a Git command in the worktree would otherwise use another worktree's administration.

What a person or a program sees who enters the folder right after the answer:
a whole tracked tree,
but extra ignored directories from the source still present,
including the copies of other checkouts and caches.
`git status` does not show them because they are ignored,
but tools and builds can see and use them.
The worktree is not the restricted set of ignored state the snapshot route leaves.

What is left after a kill at each point:
a kill before the service record is written leaves those directories in the worktree with no record.
A kill after the record leaves the service record,
and a later service pass moves only entries that still match the recorded identity.
A person's edits or new directories there must be kept,
so the service cannot empty the whole directory.

What it gives up:
a worktree whose ignored state includes caches,
run records and other checkouts until the service catches up.
A service that is off or behind leaves them indefinitely.
A person can write into one of those directories before the service moves it,
so every move needs an identity check and a way to leave changed entries.
This changes what `SPEC.md` lines 2189 to 2211 require before the answer.

### Candidate 6: leave it as it is

How it works on concrete files:
the add runs the source checks,
registration,
snapshot,
clone,
mount,
capture,
proof,
leave-outs,
restore,
conversion fence and write,
check,
exchange,
and package repair,
then answers.

What a person or a program sees who enters the folder right after the answer:
the whole worktree,
restored and converted,
with its relink and build-directory fills queued for the service.
`SPEC.md` lines 7232 to 7242 hold.

What is left after a kill at each point:
the claim,
the slot,
the registration and the phase record,
resumed by the next add from the phase that wrote.

What it gives up:
every add waits for the measured 5.7 to 7.7 seconds,
including the 0.72 to 0.87 seconds of Cargo metadata work whose actual fills already run after the answer,
and the 0.25 to 1.9 seconds of the conversion fence read.

### Candidate 7: move the conversion fence and write after the answer

How it works on concrete files:
the add would answer with the clone's restored files before the fence finds the paths Git's conversion must rewrite
and before `git checkout-index` writes them.
In the three adds the fence,
large-file decision,
write and check took 2,170,
473 and 487 ms.

What a person or a program sees who enters the folder right after the answer:
files whose bytes are not the checkout's for the paths a filter,
line-ending or attribute rule reaches.
A build reads those bytes,
and `git status` can see them changed against the index.
The worktree is not the whole worktree that `phase=filled` promises.

What is left after a kill at each point:
a kill before the job record leaves a worktree with unconverted tracked bytes and no record of the need.
A kill after the record leaves the service job,
but the person can already have read or built from the wrong bytes.

What it gives up:
the correctness of the tracked tree at the answer,
and the guarantee that the slot at `phase=filled` is Git's own checkout of the commit.

## What a merge leaves to read, measured at 2026-12-29T11:24:57-05:00

The coordinating session measured this in the main folder by reading only.

- The last 60 moves of the main folder brought a median of 6 files and 397,736 bytes each,
  and the largest brought 163 files and 53,031,258 bytes.
  Only files of the last move can be as new as the index,
  and only until a `git status` writes the index afresh.
- At that moment none of the 60,432 tracked files was as new as the index,
  because a `git status` had written it at 11:16:31.
- The three worktrees standing then had all been added at the main folder's own tree.
  Three are too few to give a share.

So condition (b) of Candidate 1 costs reading what the last move wrote,
not a read of the whole tree.
The build takes the smaller form of Candidate 1:
`git clean --force -d` and the listing of untracked files stay as they are,
and `remove_the_files_the_reset_cannot_see` still settles by content what the index's stat data cannot vouch for,
so a same-size edit in the index's second is still removed before the reset decision.
Only when that settle removes nothing and no index entry carries a flag or extension the reset would change,
`git diff-index --cached --quiet <the commit the caller asked for>` and `git diff-files --quiet` are asked before the reset;
when both answer 0 the reset is left out and the proof afterwards asks only the untracked files,
and any other answer or a question that could not be asked runs the reset and the whole proof as before.
The two questions are the proof's own tracked checks given earlier,
so nothing new is trusted and the result is proven in every case.
No owner decision stands behind that choice.

## Ranking

Ranking:
**Candidate 1 > Candidate 2 > Candidate 3 > Candidate 4 > Candidate 5 > Candidate 6 > Candidate 7**.

Candidate 1 over Candidate 2:
Candidate 1 removes the measured reset of 420,
419 and 420 ms and up to the proof's 224,
215 and 211 ms from every add whose requested tree equals the main HEAD tree,
with no new durable state and no change to the answer or kill states;
Candidate 2 hides the fence's 1,916 ms in the first add but only 259 to 269 ms in the other two,
adds disk contention and needs the fence pinned to the snapshot's source state.
Candidate 1's cost is the content hash of the racy files,
which the capture already reads,
while Candidate 2's saving is an outlier on one add and small on the other two.

Candidate 2 over Candidate 3:
Candidate 2 keeps every byte,
record and kill state the same at the answer,
and can hide up to the fence's measured 1,916 ms in the first add and 259 to 269 ms
in the other two behind the fill's existing disk work.
Candidate 3 saves 719 to 874 ms in every add,
more in the typical add,
but it needs a new durable record and a guard for the default target layout,
because a build can otherwise reuse copied build state silently.

Candidate 3 over Candidate 4:
Candidate 3 moves measured work off the waiting path and already has the matching
service pieces for relink and prewarm,
while Candidate 4 only overlaps two reads of the same disk whose split inside the
1,036 to 1,039 ms gap the logs do not give,
so its saving is neither measured nor separable from contention.

Candidate 4 over Candidate 5:
Candidate 4 leaves the worktree's final contents unchanged and keeps the leave-out before the answer,
while Candidate 5 leaves caches,
run records and other checkouts in the new worktree until a service runs,
needs identity checks against the person's later writes,
and changes the guarantee of `SPEC.md` lines 2189 to 2211.

Candidate 5 over Candidate 6:
Candidate 5 at least moves part of a measured 1,036 to 1,039 ms gap after the answer
for a worktree that already contains the source's ignored files,
while Candidate 6 leaves the whole wait in place.

Candidate 6 over Candidate 7:
Candidate 6 keeps the worktree whole and correct,
while Candidate 7 answers before Git's conversion writes the tracked bytes,
so a program entering the folder can read bytes that are not the commit's
and `phase=filled` no longer means a whole worktree.

## What would have to be true for Candidate 1 to be wrong

Candidate 1 would be wrong if the main folder has tracked changes against its HEAD often,
or if most adds name another commit whose tree differs,
because then (a) or (b) fails and the reset stays.
It would be wrong if the racy set after a merge holds many files or large files,
making the content read and hash cost more than the 420,
419 and 420 ms reset plus the proof saving;
the logs name one racy file and give neither its count nor its size.
It would also be wrong if the targeted removal of the source's untracked entries costs as much
as the full `git clean --force -d` it replaces,
or if checking the untracked entries are gone costs as much as `prove_restored`,
since the logs give neither targeted cost.
It would be wrong if `ContentJudge` refuses the racy files of this repository because of a
conversion attribute or carriage return,
leaving the full restore on the common path.
It would also be wrong if skipping the reset left the published index's stat data wrong
for a path the conversion fence did not write,
which is why the source index equality must be checked and not assumed.

## What would have to be true for Candidate 2 to be wrong

Candidate 2 would be wrong if the Fence's source reads and the fill's clone writes
share the same disk or Git locks so strongly that running them together slows the fill by as much as the fence took,
because the logs give elapsed times but no contention measurement.
It would also be wrong if the fence cannot be pinned to the source state the snapshot carries:
a `.gitattributes` change or a different tree read after the snapshot could make the fence
decide for bytes other than the clone's.
It would be much weaker if the first add's 1,916 ms fence is an outlier from a cold cache
and the typical fence stays at the 259 to 269 ms seen in the other two adds,
since then the saving is a quarter of a second per add.

## What was not checked

No program change was built,
so none of the candidates is measured.
The three logs carry timestamps only at the printed lines,
so the steps inside the gaps,
including the split of `zfsProof` from `zfsLeaveOuts`,
the split of registration from snapshot,
clone,
origin mount and capture,
and the split of the fill's end from the manifest list,
are not measured here.
The logs do not carry the add's own timing record,
so no step value from that record is quoted.
No killed add was run,
so the kill states are read from `SPEC.md`,
the two decision records and the source.
No commit service was started or stopped for these measurements,
so the service's time and wake latency for the relink and the 92 build-directory fills are not measured.
No build was started right after an add,
so the speed and correctness of a first build under Candidate 3 are read from the cited planning measurement
and not re-run here.
No ZFS pool state,
disk load or page-cache state was recorded beside the three adds,
so the cause of the first add's longer fence read is not named.
The racy set's count and total bytes are not in the logs,
so the cost of the content proof for condition (b) is not measured.
No targeted untracked removal was built or timed,
so the saving over the 182,
176 and 174 ms clean is not measured.
No add at a commit other than the main HEAD was measured here,
and the source's tracked-change state at other times is not surveyed,
so how often Candidate 1 applies is stated from its conditions and these three adds only.
No check was made of whether `ContentJudge` can settle the repository's racy files
that carry conversion attributes,
and no filtered hash was tried for them.

## Measured with 0.6.1-alpha.152 at 2026-12-29T20:28:07-05:00

Five verbose adds in a row in the same repository,
each removed twenty seconds later,
minutes after that release was installed for the account and for root.
The main checkout stood at the wanted commit and had no uncommitted path.

- The whole add took 5,909,
  6,200,
  6,047,
  5,964 and 5,961 ms.
  With `0.6.1-alpha.151` it took 7,668,
  5,795 and 5,711 ms.
  So the half second the change was estimated to save is not visible.
- Restoring the clone and reading the conversion fence together became shorter:
  a median of 1,316 ms against 1,671 ms.
- The package repair at the end became longer,
  by its own line `[packageRepair] … findings in … ms`:
  1,179,
  1,158,
  1,249,
  1,312 and 1,319 ms
  against 874,
  756 and 778 ms.
- Each removal took 2,228,
  3,142,
  2,712,
  2,808 and 3,269 ms,
  against 1,384,
  3,238 and 2,057 ms before.
  The quicker removal of `0.6.1-alpha.152` renames a plain folder and deletes it afterwards;
  a ZFS clone is unmounted and its dataset destroyed,
  so it gains nothing from it.

The package repair is longer by a mistake of `0.6.1-alpha.152`.
The add hands the Cargo look to the commit service and waits up to 250 ms for its claim.
The service never claims a filling while a relink of the same worktree is pending or running,
and in this repository every new worktree gets a relink first.
So in all five adds the claim could not come:
the add waited for nothing,
and then made the look itself.
No work was lost and nothing was done twice.
The mend is on `main` since 2026-12-29 21:26 and goes into the next release.

Not checked:
the two releases were measured nine hours apart and not in turns,
so a small difference in the other steps says nothing.

## The steps of real adds, read at 2026-12-29T21:38:00-05:00

Every add writes the time of each step to `monochromatic-git-policy-cli-worktree-add-timing.jsonl` in the common Git folder.
It held the adds that `0.6.1-alpha.152` made in this repository as ZFS clones between 20:26 and 21:08 on 2026-12-29,
sixteen of them.
The whole add took a median of 6,423 ms,
from 5,474 to 9,459 ms.
The steps with the largest medians,
each with its smallest and largest value:

- `zfsFinish`:
  1,259 ms (717 to 1,445),
  nearly all of it the package repair,
  `repairCargo` 1,249 ms (696 to 1,425);
- `zfsProof`:
  893 ms (804 to 991);
- `zfsCaptureFromSnapshot`:
  875 ms (818 to 945);
- all calls of `git ls-files` together:
  645 ms (600 to 706);
- `zfsRestore`:
  446 ms (430 to 533);
- `zfsPreflight`:
  407 ms (156 to 562);
- `zfsOriginSnapshotUnmount`:
  313 ms (262 to 332);
- `zfsLeaveOuts`:
  258 ms (161 to 471),
  of which the walk is 217 ms (120 to 331);
- `git clean`:
  203 ms (192 to 245).

A step can hold the time of a Git call that is listed beside it,
so the values do not add up to the whole.

### The proof beside the leave-out walk is not built

Candidate 4 runs the proof of the clone and the leave-out walk side by side.
It can save at most the shorter of the two,
which is the walk with a median of 217 ms.
It was built on a branch before these numbers were read,
with 1,196 more lines than it removed,
and was given up:
the capture and the proof offer more for less.
Run [52660671915](https://github.com/Aquaticats/Monochromatic/actions/runs/52660671915) had measured a made-up tree
of 60,000 files,
where the walk took 12 to 13 ms because that tree has almost nothing to leave out;
such a tree says nothing about this repository's walk.

### The capture and the proof examine one path after another

`zfsCaptureFromSnapshot` and `zfsProof` take 1,768 ms together by their medians.
Both go through `walk_paths_through_visitor` (`add_capture_tree.rs`),
which opens each folder and examines each tracked path on the calling thread.
`compare_digest` (`add_frozen_proof.rs`) also searches the list of digests from its start for every path.
Both only read,
so several threads can share the paths.
It is on `main`:
contiguous parts of the ordered paths are read side by side,
and the first refused path in their order is the one named.
Run [52668760920](https://github.com/Aquaticats/Monochromatic/actions/runs/52668760920) measured old and new in turns,
three times each,
on a tree of 60,496 tracked files in 7,557 folders on a GitHub machine.
The proof took a median of 1,004 ms before and 419 ms after.
The snapshot step,
which held the capture on that machine,
and the proof took 1,405 ms together before and 620 ms after.
Its run of the ZFS suite was red in one test,
in which a try of the commit service to settle an interrupted add did not end within a minute
([52671849017](https://github.com/Aquaticats/Monochromatic/actions/runs/52671849017)).
The same test then passed eight times of eight with the change
([52674691477](https://github.com/Aquaticats/Monochromatic/actions/runs/52674691477))
and eight times of eight without it
([52674694599](https://github.com/Aquaticats/Monochromatic/actions/runs/52674694599)).
The service does not run the changed code:
only `run_a_zfs_add` reaches the capture and the proof,
and only a typed add calls it.
The cause of the red test is not known.

### Two listings of the restore are asked at once

Before the restore cleans and resets the clone,
it asks Git for the untracked and for the ignored paths,
one after the other.
Neither needs the answer of the other.
In a worktree of this repository the two took 377 to 423 ms in turn and 190 to 209 ms together,
in each of seven rounds on 2026-12-29.
The change is on `main`,
together with the next one.

### The origin snapshot is unmounted beside the package repair

`zfsOriginSnapshotUnmount` waits for the answer of root's half,
which the add looks for every 50 ms,
and nothing in the finish needs the snapshot to be gone.
So the unmount is asked on a thread of its own while the repair runs.
The repair stays on the calling thread,
because the timing record keeps only the steps of that thread.
It can save at most the 313 ms of that step;
no pair of old and new was measured.

### The preflight reads the tracked files of a source once

The preflight proves that every tracked file of the source is as the index says,
and asks Git beside it for files Git does not know.
When only those unknown files stood in the way,
it read all tracked files again and walked them once more for folders.
Now it keeps the first proof.
On a rented machine with 60,000 tracked files in 7,500 folders the preflight took 679 to 711 ms before and 363 to 412 ms after,
in turns,
with a median difference of 325 ms in five pairs.
A clean source and a source with changed tracked files ask what they asked before.

The same work found a fault of the timing record:
two Git steps awaited together can take each other's label.
`git check-ignore` is recorded with a median of 246 ms in 26 adds and takes 2 to 4 ms;
the time belongs to `git ls-files`.

### The conversion fence is not read earlier

Candidate 2 reads the attributes and the sizes for the conversion fence beside the earlier steps of the fill.
In the sixteen adds the time of `git check-attr` and `git ls-tree` had a median of 239 ms together,
which is the most it can save.
A draft took 855 more lines than it removed and was given up.
