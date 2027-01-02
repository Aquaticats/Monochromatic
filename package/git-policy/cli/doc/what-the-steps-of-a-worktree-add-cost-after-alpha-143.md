# What the steps of a worktree add cost after alpha-143

**Written by Claude**.
Unapproved and non-final.

Read-only analysis of the timing record and the source on `main`.
No worktree,
build,
guest or throwaway-repository timing run was made for this page.
The seconds,
shares and call counts come from the timing record alone.
The file counts come from the record's notes and from read-only listings of this checkout.

## The sample and the command that makes the numbers again

The record is `.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl`.
This page uses the first eleven records whose release is `0.6.1-alpha.143`,
which stood at lines 140 to 150 when this page was written.
The newest of those eleven is at `2026-12-25T06:01:47.094Z`;
the twelfth is at `2026-12-25T06:02:55.696Z`,
so the cutoff below selects exactly eleven.
The record kept growing while this page was written:
five later `0.6.1-alpha.143` records arrived between `06:12:20Z` and `06:19:18Z`,
and the cutoff leaves them out.
The median total of the eleven is 171.463 s,
the same figure the handover quotes.
The median of all 124 standard ZFS adds of `0.6.1-alpha.142`
(route `zfs` and seven `git ls-files` calls) is 147.004 s with the same command.

Run this in the repository root.
The first invocation makes this page's numbers.
The second makes the `0.6.1-alpha.142` comparison numbers.

```sh
# package/git-policy/cli/doc/what-the-steps-of-a-worktree-add-cost-after-alpha-143.md
jq -sr --arg release 0.6.1-alpha.143 --arg until 2026-12-25T06:02:00Z '
def median:
  sort | length as $n
  | if $n % 2 == 1 then .[$n / 2 | floor] else ((.[$n / 2 - 1] + .[$n / 2]) / 2) end;
[.[] | select(.release == $release and .time <= $until
              and (if $release == "0.6.1-alpha.143" then true
                   else (.notes.route == "zfs" and .steps["git ls-files"].calls == 7) end))] as $r
| "adds=\($r | length) total_median_s=\($r | map(.totalMs) | median / 1000)",
  ($r
   | map({total: .totalMs, steps: .steps})
   | map(. as $one | .steps | to_entries[]
         | {name: .key, ms: .value.ms, calls: .value.calls, share: (.value.ms / $one.total * 100)})
   | group_by(.name)[]
   | "\(.[0].name)\t\(map(.ms) | median / 1000)\t\(map(.share) | median)\t\(map(.calls) | unique | join(","))\t\(length)"),
  ($r | map(.notes) | map(to_entries[]) | group_by(.key)[]
   | select(.[0].key | startswith("leaveOut"))
   | "note \(.[0].key)\t\(map(.value | tonumber) | median)")
' .git/monochromatic-git-policy-cli-worktree-add-timing.jsonl

jq -sr --arg release 0.6.1-alpha.142 --arg until 2099-01-01T00:00:00Z '
def median:
  sort | length as $n
  | if $n % 2 == 1 then .[$n / 2 | floor] else ((.[$n / 2 - 1] + .[$n / 2]) / 2) end;
[.[] | select(.release == $release and .time <= $until
              and (if $release == "0.6.1-alpha.143" then true
                   else (.notes.route == "zfs" and .steps["git ls-files"].calls == 7) end))] as $r
| "adds=\($r | length) total_median_s=\($r | map(.totalMs) | median / 1000)",
  ($r | map({total: .totalMs, steps: .steps})
   | map(. as $one | .steps | to_entries[]
         | {name: .key, ms: .value.ms, calls: .value.calls, share: (.value.ms / .total * 100)})
   | group_by(.name)[]
   | "\(.[0].name)\t\(map(.ms) | median / 1000)\t\(map(.share) | median)\t\(map(.calls) | unique | join(","))\t\(length)")
' .git/monochromatic-git-policy-cli-worktree-add-timing.jsonl
```

Notes on what the record's fields mean:
- `steps` are disjoint:
  a step timed inside another is subtracted from the outer one.
- `share` in the command is the median of each add's own `ms / totalMs` ratio.
- `git *` steps are keyed by program and subcommand only.
  Every `begin_step` for such a step is one line,
  `package/git-policy/cli/src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git.rs:101`
  for the synchronous runner,
  and
  `package/git-policy/cli/src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git_awaiting.rs:106`
  for the awaited runner.
  The label comes from
  `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/recording_where_worktree_add_spent_its_time/add_timing_steps.rs:240`.
- The `quiet` field is a load proxy:
  the longest quiet gap of a child,
  not its duration.

## The steps in execution order

Every step name that stands in the `steps` map of the record stands below.
Each entry gives the line that starts the step,
its median seconds,
its median share,
its calls per add and what it asks.
The consumer and the opened or stated files are in the section after this one.
Paths are repository-relative.

### Before the fill

1. `zfsPreflight` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run.rs:204`,
   3.072 s,
   median share 1.4%,
   one call.
   Asks whether the main checkout can be the clone source,
   what the checkout and pool datasets are,
   what the container's properties are,
   that the handler is ready and the slot parent is ours.
   Nested Git steps run inside it (the source checks overlap on the runtime):
   - `git check-ignore` at
     `package/git-policy/cli/src/extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/worktree_trash_ignore_rule.rs:89`
     (arguments at `:39`);
     3.322 s,
     median share 2.7%,
     one call.
     Asks whether `/.claude/cli-git-trash/probe/x` is ignored.
   - `git ls-files` site A at
     `package/git-policy/cli/src/running_the_real_git_program/deciding_whether_one_worktree_is_clean_enough_to_copy_from/worktree_clean_untracked_scan.rs:158`
     (`:140` synchronous face;
     arguments at `:54`).
   - `git status` at
     `package/git-policy/cli/src/extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_snapshot_source_changed_paths.rs:249`;
     0.538 s,
     median share 0.4%,
     one call.
     Asks which paths `git status --porcelain=v1 -z --untracked-files=normal --no-renames --no-optional-locks` lists.
   - `git ls-files` site B at
     `package/git-policy/cli/src/extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_snapshot_source_changed_paths.rs:265`
     (runner at `:192`),
     `ls-files --others --exclude-standard -z -- :(glob)**/.gitattributes`.
   - `git ls-files` site C at
     `package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_source_the_restore_cannot_prove.rs:189`
     (runner at `:226`,
     arguments are shared `UNTRACKED_LISTING_WORDS` at
     `package/git-policy/cli/src/running_the_real_git_program/deciding_whether_one_worktree_is_clean_enough_to_copy_from/worktree_clean_untracked_scan.rs:54`).

2. `zfsRegistration` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run.rs:372`,
   0.366 s,
   median share 0.3%,
   one call.
   Asks Git to register the worktree at the slot with `--no-checkout --lock --reason ...`
   or adopts an existing complete registration.
   The step body is `step_git` at
   `package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_route_steps_slot_and_registration.rs:186`;
   Git itself starts at `:273`.

3. `zfsSnapshot` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_attempts.rs:109`
   (body `step_snapshot` at
   `package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_route_steps_snapshot_and_capture.rs:45`),
   1.700 s,
   median share 0.8%,
   one call.
   Asks for the frozen capture of every tracked path,
   the ZFS snapshot of the checkout dataset,
   and its origin inventory.

4. `zfsClone` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_attempts.rs:110`
   (body `step_clone` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_steps.rs:63`),
   0.442 s,
   median share 0.3%,
   one call.
   Asks the pool for the clone dataset,
   its GUID and creation transaction group,
   sets its slot property and records its inventory.

5. `zfsMount` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_attempts.rs:111`
   (body `step_mount` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_steps.rs:247`),
   0.564 s,
   median share 0.2%,
   one call.
   Asks for the mount request to be written,
   waits for the clone to show at the slot,
   and records the verified mount and origin mount proof.

6. `zfsFill` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_attempts.rs:124`
   (body `step_fill` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_steps.rs:330`),
   0.287 s,
   median share 0.2%,
   one call.
   It wraps the fill steps below and its own residual time holds the untimed publication of the private index,
   the `RENAME_EXCHANGE` of the `.git` entry,
   the final result check and the capture removal.

   Nested inside `zfsFill`:

   a.
      `zfsReadCapture` at
      `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_steps.rs:345`,
      0.082 s,
      median share 0.0%,
      one call.
      Reads and parses the capture record the add itself published.

   b.
      `zfsProof` at
      `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill.rs:170`
      (body `prove_the_clone` at
      `package/git-policy/cli/src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_frozen_proof.rs:62`),
      6.605 s,
      median share 2.9%,
      one call.
      Asks whether the mounted clone's copied index and every captured tracked path still match the capture.

   c.
      `zfsLeaveOuts` at
      `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill.rs:216`,
      15.354 s,
      median share 14.4%,
      one call.
      Asks which folders the new worktree must not carry and moves them into the clone's trash.
      The walk median is 14.087 s and the moves median is 1.011 s (545 moves).
      The walk is `walk_for_left_out` at
      `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash_leave_out_walk.rs:400`,
      called at
      `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash.rs:361`.

   d.
      `zfsPrivateIndex` at
      `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill.rs:267`,
      0.029 s,
      median share 0.0%,
      one call.
      Asks for the captured index bytes to become the fill's private index bytes with derived extensions dropped.

   e.
      `zfsRestore` at
      `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_restore.rs:130`,
      2.569 s,
      median share 2.2%,
      one call.
      Asks that the clone's tree and private index equal Git's own checkout of the commit the add names.
      Nested Git runs and their order:
      - `git ls-files` site D at
        `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_restore.rs:120`
        through
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_stage_git_questions.rs:156`
        and `:121`.
        This call is conditional:
        only when the proof is fresh and the dirty source has untracked paths.
        Its time is outside the timed `zfsRestore` region and sits in the `zfsFill` residual.
      - `git ls-files` site E at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore.rs:259`
        through
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_stage_git_questions.rs:190`
        and `:121`.
      - `git clean` at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore.rs:273`;
        0.590 s,
        median share 0.4%,
        one call.
      - one untimed `git read-tree --reset -u <commit>` started at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore.rs:290`
        through the route runner,
        so its time is inside the `zfsRestore` time and has no record name of its own.
      - `git diff-index` at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_proof.rs:125`;
        0.070 s,
        median share 0.0%,
        one call.
      - `git ls-files` site F at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_proof.rs:137`.
      - `git ls-files` site G at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_proof.rs:177`,
        conditional when a collapsed untracked directory holds a carried path.
      - `git diff-files` at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_proof.rs:204`;
        0.204 s,
        median share 0.1%,
        one call.
      `git ls-files` is one record name with seven calls per add:
      25.478 s,
        median share 9.7%.
      The seven sites A to H are the ones listed here and under `zfsPreflight` and `zfsFinish`.
      Sites A,
        B,
        C,
        E,
        F and H run unconditionally;
        the record shows exactly seven calls in every add,
      so the source had untracked non-ignored paths in every sampled add and site D ran,
        while site G did not.

   f.
      `zfsConversions` at
      `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_restore.rs:141`,
      0.502 s,
      median share 0.3%,
      one call.
      Asks which tracked paths Git's checkout would write other bytes for and writes those through Git.
      Nested Git steps:
      - `git check-attr` at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_attributes.rs:188`
        (arguments at `:191`);
        0.277 s,
        median share 0.2%,
        one call.
      - `git ls-tree` at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_git_reads.rs:178`
        (arguments at `:181`);
        10.995 s,
        median share 5.1%,
        one call.
      - `git update-index` at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_write.rs:158`
        (arguments at `:161`);
        0.208 s,
        median share 0.1%,
        one call.
      - `git checkout-index` at
        `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_write.rs:267`
        (arguments at `:270`);
        31.599 s,
        median share 14.6%,
        one call.

   g.
      `zfsCheckWrites` at
      `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_restore.rs:150`,
      0.231 s,
      median share 0.2%,
      one call.
      Asks whether every path the reset or conversion write changed still has the exact stat data
      the private index recorded.

   h.
      `zfsExchange` at
      `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill.rs:303`,
      0.642 s,
      median share 0.5%,
      one call.
      Asks for the trash manifest and pointer entry to be prepared before the `.git` exchange.
      Body at
      `package/git-policy/cli/src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_exchange_preparation.rs:97`;
      the exchange itself at
      `package/git-policy/cli/src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_exchange.rs:93`
      runs untimed inside `zfsFill`.

7. `zfsFinish` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run.rs:390`
   (body `finish_the_add` at
   `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run_end.rs:62`),
   22.764 s,
   median share 13.0%,
   one call.
   Asks the package repair to fill the new worktree's build folders and filter them,
   then checks the slot watches and writes the final binding record.
   Nested Git steps:
   - `git ls-files` site H at
     `package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/the_git_facts_a_package_repair_is_given.rs:156`
     (runner at `:161`),
     `ls-files -z --full-name -- *Cargo.toml`.
   - `git rev-parse` at
     `package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/the_git_facts_a_package_repair_is_given.rs:226`
     (runner at `:230`),
     `rev-parse --path-format=absolute --git-common-dir`;
     0.018 s,
     median share 0.0%,
     one call.

## What each step asks, who uses the answer, and what it opens or stats

### `zfsPreflight`
Asks:
whether the source is clean or restorable,
whether the trash location is ignored,
the dataset identities and container properties,
the account's grants,
the handler's readiness and the slot parent.
Consumers:
every later step receives `Preflight`
(`source`,
`device`,
`checkout_guid`,
`pool_guid`,
`warnings`) from
`package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_preflight.rs:111`.
Opens or stats:
- `.git/index` once,
  9,863,520 bytes at the time of reading,
  parsed in process.
- one `fstatat` per tracked path,
  55,355 paths,
  in the tracked proof
  (`worktree_clean_tracked_proof.rs`,
  the stat walk called from `the_tracked_proof_of`).
- one `fstatat` per tracked path again,
  55,355 paths,
  in `a_directory_where_the_index_records_a_file` at
  `package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_source_the_restore_cannot_prove.rs:124`
  (entry check at `:157`).
- one `read` per registered worktree under `common_dir/worktrees/*/gitdir` in `registered_roots`.
- the Git configuration files through the config snapshot,
  `/proc/sys/kernel/random/boot_id` once,
  the handler readiness report once,
  and two `symlink_metadata` calls for the worktrees parent.
- Git runs:
  three `git ls-files` (sites A,
  B,
  C),
  one `git status`,
  one `git check-ignore`.
- ZFS ioctls through `/dev/zfs` for dataset identities,
  facts,
  pool GUID and grants.
`git check-ignore` asks whether `.claude/cli-git-trash/probe/x` is ignored.
Its answer is `source.trash_ignored`,
  used to decide whether leave-outs move into a trash
or are removed in the foreground (`worktree_trash.rs:258`).
It opens no tracked file and stats no working path;
  Git reads the ignore files.
`git status` asks for changed and untracked names.
Its answer is `ChangedPaths` (`count`,
  `tracked`,
  `first`,
  `attributes_changed`),
used by the dirty-source branch to refuse a changed `.gitattributes`,
to report the count,
  and to set `has_untracked` for site D.
Git compares the index stat cache with the worktree and hashes only entries that do not match;
it stats every tracked path whose cache record is stale.
`git ls-files` sites A and C list untracked paths with
`--others --exclude-standard --directory --no-empty-directory -z`;
site A decides whether the source is clean,
site C decides whether an untracked directory holds a Git repository the clean keeps.
Site B lists untracked paths filtered to `:(glob)**/.gitattributes` and sets `attributes_changed`.

### `zfsRegistration`
Asks Git to register the worktree at the empty slot without checkout,
or adopts a complete registration and clears an incomplete one.
Consumer:
`record.registration`,
`registration_identity`,
`pointer` and phase `registered`,
used by every step that needs the administrative directory or the pointer bytes.
Opens or stats:
every entry under `common_dir/worktrees` (hundreds registered),
reading each entry's lock and `gitdir` files,
the slot's `.git` pointer,
and the slot directory;
then one `git worktree add --no-checkout --lock --reason ...` process,
which writes the new administrative directory and the slot's `.git` file and checks out no tracked file.
No tracked worktree file is opened or stated.

### `zfsSnapshot`
Asks for the frozen capture and the snapshot.
Consumers:
the capture is read by `zfsProof` and `zfsFill`;
the snapshot name and GUID are the clone origin and the origin inventory.
Opens or stats:
reads `.git/index` again (9,863,520 bytes) in `write_the_capture`;
hashes its bytes;
stats every tracked path once in `capture_the_source`
(55,355 `fstatat` calls through `walk_paths_through_visitor`),
opens and SHA-256 hashes every path whose index stat does not vouch for it
or that is in the racy set (none of the other 55,355 files is opened);
takes the ZFS snapshot by ioctl,
reads the dataset facts,
and writes the capture record file under the wrapper's home with one file write.

### `zfsClone`
Asks the pool to create or verify the clone dataset and its inventory.
Consumers:
`zfsMount`,
`zfsFill`,
the exchange and the final record.
Opens or stats:
no working file and no Git file;
ZFS ioctls for identity,
facts,
clone creation,
slot property and clone inventory,
and one inventory record file written under the wrapper's home.

### `zfsMount`
Asks for the mount request and the verified mount at the slot.
Consumer:
the fill may proceed only after this phase is `mounted`.
Opens or stats:
writes one request entry and the durable mount intent,
then opens the slot directory and reads its mount identity every 50 ms until the slot shows the clone
(`wait_for_the_mount` at
`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_mount.rs:129`;
one look at `:220`).
The median 0.564 s is about eleven looks.

### `zfsFill`
Asks nothing itself;
it holds the fill order.
Consumer:
the fill's result and phase.
Opens or stats:
the untimed residual inside its 0.287 s includes the private index write and `fsync`,
the `RENAME_EXCHANGE` of `.git`,
the result check against the pointer,
and the removal of capture records.

### `zfsReadCapture`
Asks for the capture record.
Consumer:
`zfsProof` and the fill checks.
Opens or stats:
one capture file under the wrapper's home is opened and read whole
(about 10 MB for 55,355 entry lines and the digest lines),
then parsed into 55,355 entries and the digest list.

### `zfsProof`
Asks whether the clone equals the frozen capture.
Consumer:
a refusal settles the attempt and may retry or fall back;
success lets the fill write.
Opens or stats:
opens and reads the clone's copied `.git/index` (9,863,520 bytes),
hashes it,
then walks all 55,355 captured entries with one `fstatat` each,
comparing kind,
size,
mtime,
ctime,
execute bit and link target,
and opens and SHA-256 hashes every captured digest entry (the unvouched and racy paths).

### `zfsLeaveOuts`
Asks which folders the new worktree must not carry:
registered nested worktrees that are ordinary directories,
other checkouts,
caches,
run records,
stage containers and wrapper trashes.
Consumer:
the trash manifest handed to the exchange and the fill record.
Opens or stats:
the walk lists 64,921 folders and 252,718 directory entries,
makes 65,346 metadata calls (`entry.metadata()` on directory entries),
and moves 545 folders by rename.
It writes one trash manifest file.
`remove_snapshot_placeholders` lists only the worktree folders that can hold stand-ins,
which on ZFS hold none.
The rules leave out caches and run records,
never the filled build folders themselves;
the owner's answer of 2026-12-24 keeps the filling of build folders and its filtering.

### `zfsPrivateIndex`
Asks for the private index bytes.
Consumer:
the restore,
conversion write and post-restore check read `index.pending`.
Opens or stats:
no file is opened in the timed region;
the 9,863,520 index bytes are rewritten in memory (derived extensions dropped,
checksum remade).
The 9.86 MB write and its `fsync` fall in the untimed `zfsFill` residual.

### `zfsRestore`
Asks for the clone's tree and index to equal Git's checkout of the add's commit.
Consumer:
the conversion fence and the exchanged worktree rely on a proven tree.
Opens or stats:
Git runs D,
E,
`git clean`,
one untimed `git read-tree --reset -u`,
and the proof runs `git diff-index`,
F,
`git diff-files` (G only when collapsed).
In process,
`remove_the_files_the_reset_cannot_see` reads `index.pending` (9.86 MB),
parses 55,355 entries,
stats each entry once with `entry_metadata_at`
(`worktree_clean_tree_walk_by_content.rs:313`),
and opens and compares content only for entries whose strict stat check fails or that are racy.
`git clean --force -d` reads the same index and walks the untracked paths of the stage.
The untimed `git read-tree --reset -u` writes the paths whose stat differs from the target tree
and updates `index.pending`.
`git diff-index --cached --quiet` compares two index and tree records and stats no file;
`git diff-files --quiet` compares the index with the stage files and stats them;
`git ls-files` site F (and G) walks untracked paths with `--directory` (or expanded).

### `zfsConversions`
Asks which tracked paths Git's checkout would write other bytes for,
and writes them.
Consumer:
the exchanged worktree must hold Git's converted bytes for every tracked path.
Opens or stats:
- `git check-attr --all -z --stdin` feeds 55,355 paths and parses 55,435 `text` and `eol` answers,
  2,246 `merge` answers and 1,845 `filter` and `diff` answers in this checkout.
  Git reads the tracked `.gitattributes` files and resolves attributes per path and stats no working file.
- `git ls-tree -r -l -z <commit>` lists all 55,355 tree entries and reads every blob's size.
- the fence decision loops over 55,355 entries and compares each entry's recorded file size with the blob size;
  in this checkout 1,845 paths have a `filter` attribute (`filter=lfs`
  for png,
  jpg,
  jpeg,
  gif,
  webp,
  heif,
  avif and jxl files in `.gitattributes`).
- `git update-index -z --index-info` reads and rewrites `index.pending` (9.86 MB) for 1,845 zeroed entries.
- `git checkout-index --force -u -z --stdin` reads `index.pending` (9.86 MB),
  stats and writes the 1,845 paths on stdin (250.7 MB in the checkout at the time of reading),
  reads the LFS objects through the filter,
  and updates the index again (9.86 MB).
- the residual `zfsConversions` time holds parsing the attributes,
  the 55,355-entry decision loop,
  reading and parsing `index.pending` in `zero_the_entries`,
  and the stdin construction.

### `zfsCheckWrites`
Asks whether the changed paths still hold what Git wrote.
Consumer:
a mismatch refuses the fill,
so another session's write during the fill is caught.
Opens or stats:
reads the clone's copied index and `index.pending`,
both 9.86 MB,
parses 55,355 entries of each,
and `lstat`s every path whose object,
mode or stat differs
(here the 1,845 conversion paths plus any path the reset rewrote).

### `zfsExchange`
Asks for the trash entry and manifest that the `.git` exchange will use.
Consumer:
the untimed `exchange_the_git_entry` and the trash manifest.
Opens or stats:
opens the clone root,
`.claude`,
the trash parent and the trash directory;
stats the `.git` entry and the trash entry;
reads the pointer bytes;
writes one small pointer entry file and one manifest file atomically.
No tracked file is written or stated.

### `zfsFinish`
Asks the package repair to fill and filter the new worktree's build folders after recording the trash,
then checks slot watches and writes the final record.
Consumer:
the person,
and the prewarm and relink hand-overs the repair records.
Opens or stats:
one `git ls-files` (site H) for the manifest listing,
one `git rev-parse`,
then the package repair:
86 to 94 `cargo metadata` calls on the worktree manifests,
80 to 88 on the source,
80 to 88 workspace repairs,
one pnpm repair and one toolchain repair,
opening and stating the listed `Cargo.toml` paths (94 paths under the checkout),
their package folders and build-folder entries,
and writing the filled build folders and relink records.
The `work` medians of these worker-thread sums are 18.11 s (`cargoMetadataWorktree`),
13.83 s (`cargoMetadataSource`),
14.76 s (`cargoRepairWorkspace`),
10.21 s (`repairPnpm`) and 10.72 s (`repairToolchain`);
they overlap,
and the 22.764 s is the wall time of `zfsFinish`.
The trash is a kept clone trash with no removal target on this path,
so the synchronous call at
`package/git-policy/cli/src/extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/worktree_trash_hand_over.rs:385`
goes straight to `repair.repair()` and writes no trash work item and wakes no service.

### `git ls-files` (seven calls)
Asks seven listings,
listed in the order the add runs them:
- Site A:
  source untracked listing,
  clean proof.
  Used by `check_clean`.
- Site B:
  source untracked `.gitattributes` listing.
  Used by `changed_paths`.
- Site C:
  source untracked listing again.
  Used by `repositories_the_clean_keeps_untracked`.
- Site D:
  stage untracked listing before clean.
  Used by the restore record for absent paths.
- Site E:
  stage ignored listing.
  Used as the carried list by the proof and the restore record.
- Site F:
  stage untracked listing after reset.
  Used by `prove_restored`.
- Site G:
  expanded stage untracked listing,
  conditional on collapsed carried directories.
- Site H:
  new worktree tracked manifest listing.
  Used by the package repair.
Site G is the eighth possible call and did not run in the eleven sampled adds.
Sites A,
  B,
  C,
  E,
  F and H run unconditionally in this sample;
  D runs because the dirty source had untracked non-ignored paths.
Each call starts one Git process that reads the index it is pointed at and walks the worktree paths its flags select;
  each stats or opens no tracked file except through Git's own untracked scan.

### `git checkout-index`
Asks Git to write the paths the fence left to it with the destination's own conversion and to record their stat data.
Consumer:
the exchanged worktree and the private index.
Opens or stats:
reads `index.pending` (9.86 MB);
stats and rewrites each path on stdin,
1,845 paths and 250.7 MB here;
invokes the configured `filter=lfs` smudge filter,
reading the LFS objects;
rewrites `index.pending` with the new stat data.
It does not stat all 55,355 tracked files,
and it does not read the 53,510 paths that are not on stdin.

### `git ls-tree`
Asks for the size of every blob in the commit's tree.
Consumer:
`decide_the_paths` compares each entry's recorded file size with its blob size.
Opens or stats:
walks the tree objects of the commit and reads the size of every blob
(55,355 entries);
it stats no working file.

### `git check-attr`
Asks for the attributes of every tracked path.
Consumer:
the fence's `PathAttributes` map and the count that can decline the rung.
Opens or stats:
reads the attribute files and resolves 55,355 paths;
it stats no working file.

### `git update-index`
Asks to zero the stat data of the 1,845 fenced entries in `index.pending`.
Consumer:
makes `git checkout-index` write those paths despite their matching stat data.
Opens or stats:
reads and rewrites `index.pending` (9.86 MB),
nothing in the worktree.

### `git clean`
Asks to remove the untracked paths of the stage before the reset.
Consumer:
the restored tree the proof checks.
Opens or stats:
reads the stage index,
walks the untracked paths under the stage's ignore rules,
and removes them.

### `git diff-index`
Asks whether the private index equals the tree of the add's commit.
Consumer:
`prove_restored`.
Opens or stats:
reads `index.pending`,
the tree and its objects;
no worktree file.

### `git diff-files`
Asks whether any tracked file differs from its index entry.
Consumer:
`prove_restored`.
Opens or stats:
compares the index with the stage files;
stats every tracked file
and hashes the ones the index cannot vouch for.

### `git rev-parse`
Asks for the absolute common Git directory of the new worktree.
Consumer:
the package repair's prewarm record location.
Opens or stats:
reads the worktree's `.git` pointer,
one file.

## The five most expensive steps and cheaper ways, ranked by seconds saved at the median

The five most expensive record steps by median seconds are `git checkout-index` (31.599 s),
`git ls-files` (25.478 s),
`zfsFinish` (22.764 s),
`zfsLeaveOuts` (15.354 s) and `git ls-tree` (10.995 s).
The proposals below are ranked by the seconds each would save from the add's wall time at the median.
Every proposal keeps the owner's decision that build folders are filled into every new worktree
and filtered ([owner answers](../../../../doc/decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md)).

### 1. Skip rewriting the LFS files the clone already holds: about 30 s

Cost today:
`git checkout-index` 31.599 s at the median.
What it writes:
only the 1,845 paths on stdin,
the LFS-filtered files (250.7 MB).
The clone already holds those 1,845 files as the source's checked-out bytes,
and its copied index records their exact stat data,
because ZFS kept the inode and times.
The fence hands them to Git only because `decide` treats any `filter` attribute as possibly changing bytes
(`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_rules.rs:342`),
and `add_fill_conversion_write` then zeroes their entries and forces the rewrite.
Lines to change:
- `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_write.rs:158`
  (`zero_the_entries`,
  the zeroing that defeats Git's unchanged check);
- `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_write.rs:267`
  (`checkout_paths`,
  the `--force` checkout);
- `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_rules.rs:342`
  (the filter branch that sends all filter paths to Git).
A narrower change keeps the guarantee:
  keep zeroing and writing only paths whose copied index entry does not match the clone file's stat,
  and for `filter=lfs` paths verify the file's SHA-256 against
the pointer oid (LFS oids are content addresses) before treating the carried file as the checkout's output.
A hash mismatch still sends the path to Git.
Saved:
  the 1,845 writes and the LFS smudge pass disappear;
the hash read of 250.7 MB remains,
  so about 29 to 30 s of the 31.599 s at the median,
ranked first.
What could go wrong:
  a filter other than LFS whose output changes with configuration
or whose file matches the index stat but not the filter output would be carried wrong;
the safer hash check covers LFS only and must refuse any other filter to Git.
Test or measurement:
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_tests.rs`
and `worktree_clone_conversion_fence_write_tests.rs`
must keep a control where a converted path whose stat matches the index still reaches Git,
and a new control where an LFS path with a wrong pointer oid still reaches Git.
Measure on a guest ZFS pool with interleaved before and after adds (`TVC`),
recording `git checkout-index` and `zfsConversions`,
and compare the worktree file hashes against a control `git checkout-index` run.

### 2. Hand the package repair to the commit service after the add returns: about 22 s

Cost today:
`zfsFinish` 22.764 s at the median,
of which the repair is almost all.
The worktree is whole before the repair runs:
`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run_end.rs:62`
says neither the repair nor the hand-over can fail the add.
The repair is the owner's build-folder filling and filtering;
the page proposes only moving when it runs,
never dropping it.
Lines to change:
- `package/git-policy/cli/src/extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/worktree_trash_hand_over.rs:385`,
  where the add's thread calls `repair.repair()` synchronously;
- `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run_end.rs:170`,
  `repair_the_worktree`,
  which would become a queued work item like the trash hand-over,
  with the manifest listing and common-directory ask taken inside the service.
Saved:
  about 22 s of the add's wall time at the median,
ranked second,
  because the worktree is already usable after `zfsExchange` and the result check.
What could go wrong:
  an agent can start a build immediately and race the filling,
or rebuild everything and block,
  which is exactly the cost the owner chose to pay filling for;
the queue must still fill every new worktree and filter it,
  and the first build should either wait for the fill or be proven harmless when it races.
Test or measurement:
a guest ZFS add control that starts a `cargo check` immediately after the add returns,
repeated with the repair synchronous and deferred,
  comparing build result and wall time;
the existing package repair controls under
`package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/`
and `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/`
must still see every manifest directory and every filled build folder.

### 3. Precompute the leave-out list in a snapshot the service owns, then check its diff: about 13 s

Cost today:
`zfsLeaveOuts` 15.354 s at the median,
the walk 14.087 s,
the 545 moves 1.011 s,
listing 64,921 folders and 252,718 entries.
The list depends on the exact source tree at the snapshot instant,
so a list made once while nobody waits cannot be trusted alone:
another session can create a stage container,
a `node_modules/.monochromatic` folder,
or a `target/.../incremental` folder between the list and the add's snapshot.
A safe way keeps the list with the snapshot it describes:
the commit service takes a cheap ZFS snapshot of the checkout and walks it ahead of time,
and the add takes its own snapshot and asks ZFS for the paths that changed between the two snapshots
(`zfs diff`),
applies only those changed paths to the list,
then checks each listed path still exists and is not tracked.
Lines to change:
- `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash.rs:361`,
  where the add calls `walk_for_left_out` on the whole snapshot;
- `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash_leave_out_walk.rs:400`,
  `walk_for_left_out`,
  which would become the service's ahead-of-time walk plus the add's diff check.
Saved:
  the 14.087 s walk becomes a diff over changed paths plus existence checks,
so about 13 s at the median,
  ranked third,
  while the 1.011 s of moves stays.
What could go wrong:
  a stale or missing ahead snapshot leaves no list and must fall back to the full walk;
a changed path that is a rename or a newly created nested directory must be classified exactly as the walk does;
snapshots kept for the list would hold blocks and need an expiry;
a path tracked by the index must still never be left out.
Test or measurement:
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash_leave_out_walk_tests.rs`
with a control that creates a new `target/.../incremental`,
  a stage container and a tracked path between the service snapshot and the add snapshot,
asserting the new cache and stage container are left out and the tracked path is not;
measure `notes.leaveOutWalkMs` with interleaved guest runs before and after.

### 4. Stop running the same untracked listing three times and answer the manifest listing in process: about 11 s

Cost today:
`git ls-files` 25.478 s at the median over seven calls,
which is about 3.64 s per call by share and call count.
Which calls duplicate earlier answers:
- Site C repeats site A exactly:
  same `git ls-files --others --exclude-standard --directory --no-empty-directory -z` in the same main checkout,
  with no write between them.
  Pass A's answer into `reasons_the_restore_cannot_prove` instead of starting Git again.
- Site B lists untracked paths under a pathspec,
  which is a filtered read of the same untracked tree site A already walked;
  a `.gitattributes` inside a wholly untracked directory cannot sit above a tracked path,
  so A's collapsed directory names plus A's listed files decide B.
- Site H asks for `*Cargo.toml` in the new worktree;
  the wrapper already parses this index in process for other questions,
  so filter the index entries ending in `Cargo.toml` instead of starting Git.
- Site D lists the stage's untracked paths before clean;
  the dirty source's untracked names are already in hand from A,
  and the leave-out manifest names what was moved out,
  so D can be derived without another Git start
  when it runs.
Lines to change:
- `package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_source_the_restore_cannot_prove.rs:189`,
  site C;
- `package/git-policy/cli/src/extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_snapshot_source_changed_paths.rs:265`,
  site B;
- `package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/the_git_facts_a_package_repair_is_given.rs:156`,
  site H;
- `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_restore.rs:120`,
  site D.
Saved:
  three of seven calls unconditionally (C,
  B,
  H),
  3 times 25.478 s divided by 7,
about 10.9 s at the median;
  a fourth when D runs,
  about 14.6 s.
Ranked fourth with the conservative three-call figure.
What could go wrong:
  an untracked directory collapsed by A hides a file inside it;
the argument above says such a directory holds no tracked path,
  so B only needs A's uncollapsed file names or a directory that cannot be above a tracked path;
a stale listing taken before the source changed must be discarded if the source check's
own state is not the same instant;
site H must read the same index the started Git would read,
  including the worktree's `.git` pointer.
Test or measurement:
the controls of
`package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_source_the_restore_cannot_prove_tests.rs`
and
`package/git-policy/cli/src/extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_snapshot_source_changed_paths_tests.rs`
must keep a case with an untracked `.gitattributes` in a directory that holds a tracked file,
and a case with an untracked directory holding no tracked path;
measure the `git ls-files` call count and `ms` in the timing record with interleaved guest runs.

### 5. Start the fence's size read beside the source check instead of inside the fill: about 10.5 s

Cost today:
`git ls-tree` 10.995 s at the median,
one call inside `zfsConversions`.
The read asks for blob sizes of the source's `HEAD` commit and depends only on that commit.
The ladder already has this early read and its guard:
`start_beside_the_check` at
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_size_read_start.rs:111`
starts it on a thread of its own,
and `fence_the_clone_with_the_read_beside_the_check` at
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_size_read.rs:108`
joins it only when the read's commit equals the proved commit.
The ZFS route does not use it:
it calls `decide_the_paths` at
`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_conversion_write.rs:93`,
which runs `blob_sizes` at
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence.rs:107`
inside the fill.
Lines to change:
- `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_conversion_write.rs:93`,
  to use the fence with the started read;
- `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run.rs:204`,
  or just before it,
  to start `start_beside_the_check` for the proved source;
- `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder_run_choose.rs:141`
  is the existing ladder pattern to copy.
Saved:
  the read is hidden behind the preflight,
  registration,
  snapshot,
  clone,
  mount,
  proof and leave-out steps,
  which together exceed 10 s at the median;
so up to 10.995 s of add wall time at the median,
  ranked fifth,
against an earlier step being slowed by the extra I/O under host contention.
The read is not removed,
  so its disk work still competes with those steps.
What could go wrong:
  the source `HEAD` moves before the read starts or while it runs;
the existing guard compares the commit and abandons the read,
  falling back to the serial read,
so a moved `HEAD` is correct but pays both reads;
a thread or ref-store failure refuses the start and falls back;
the read must keep `GIT_NO_LAZY_FETCH=1` on a partial clone.
Test or measurement:
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_size_read_tests.rs`
already arms a held read,
  an abandoned read and a moved commit;
add a ZFS-route control that asserts the early read is used for a stable `HEAD`
and abandoned for a moved `HEAD`;
measure add wall time with the timing record's total and `git ls-tree` in interleaved guest runs.

Ranking of the five proposals:
1. `git checkout-index` rewrite skip,
   about 30 s.
2. `zfsFinish` repair deferred to the commit service,
   about 22 s.
3. `zfsLeaveOuts` precomputed list checked by snapshot diff,
   about 13 s.
4. `git ls-files` duplicate listings removed and manifest listing answered in process,
   about 11 s.
5. `git ls-tree` size read started beside the source check,
   about 10.5 s.

## The questions pressed

### Which of the seven `git ls-files` ask the same thing, or something an earlier step has already read?

The seven calls in every sampled add are sites A,
B,
C,
D,
E,
F and H,
with site G as an eighth conditional call that did not run.
Site C asks exactly what site A asked,
on the same root with the same six arguments,
and nothing writes the source between them.
Site B asks a filtered subset of the same untracked walk site A read.
Site D and site F both list untracked paths in the stage,
with `--directory --no-empty-directory`,
once before `git clean` and once after the reset;
site E lists the ignored paths of the same stage.
Site H asks the new worktree's index for tracked `Cargo.toml` paths,
which the wrapper's own index reader can answer without a Git process.
The two trunk source listings (A and C) alone are one redundant Git start per add.

### What does `git checkout-index` write when the clone holds the tree of the same commit, and does it stat all 55,000 tracked files to find out?

It writes only the paths the conversion fence put on its stdin.
In this checkout that is the 1,845 files whose `filter` attribute is `filter=lfs` from `.gitattributes` (png,
jpg,
jpeg,
gif,
webp,
heif,
avif,
jxl),
250.7 MB,
plus the index stat data Git records with `-u`.
It does not stat or rewrite the other 53,510 tracked files.
The two reads that walk all 55,355 names are the fence's `git check-attr --all -z --stdin`
and `git ls-tree -r -l -z HEAD`;
the fence compares recorded file sizes with blob sizes,
and the LFS files fail that comparison by construction
(their blob is a short pointer,
their worktree file is a large image),
while the filter branch also sends every filter path to Git regardless of size.

### Can Git's own index of the clone, with the change times ZFS kept, answer that?

Partly yes,
and with one limit.
The clone's copied index records the source's stat data for each path:
size,
inode,
mtime and ctime.
ZFS keeps those values across the snapshot and clone,
so the copied index does answer that each of the 1,845 files is still the file the source index recorded
and that the source's clean proof already found unchanged.
That is why the fence has to zero the entries before `git checkout-index --force`:
otherwise Git's `entry.c` `checkout_entry_ca` sees `!changed` and writes nothing.
The limit is that index stat data never proves the bytes equal what a filter would produce:
that is why the fence compares blob size with file size and sends all filter paths to Git.
For `filter=lfs` the pointer oid gives a content check the wrapper can run itself:
hash the 250.7 MB of LFS files and compare each with its pointer's oid,
which keeps the guarantee without 1,845 filter-assisted writes.
For any other filter the stat data cannot answer the question,
so that path must stay with Git.

### Can the commit service keep the list of folders that are left out, made while nobody waits, so that an add only checks it?

Not as a bare list made once,
because the list depends on the exact tree the snapshot captures.
The commit service can walk a snapshot of the checkout while nobody waits and keep the list for that snapshot;
the add must then take its own snapshot and apply the changed paths between the two
(from ZFS's own diff of the two snapshots) before it moves anything,
and check that every path on the resulting list still exists,
is a directory and is not tracked by the index.
Without that check a new stage container,
a new `target/.../incremental` folder,
or another session's `node_modules/.monochromatic` created between the walk and the snapshot
would be carried into the new worktree.
With that check the 14.087 s median walk becomes a diff and a list check.
This keeps the owner's build-folder decision:
the walk leaves out caches,
run records,
stage containers,
other checkouts and wrapper trashes,
never the filled build folders themselves.

### Which steps must the person wait for, and which could the commit service do after the add has returned, with the folder already usable?

Wait for:
`zfsPreflight` (route,
source,
identity and grants),
`zfsRegistration` (Git's administrative directory and slot pointer),
`zfsSnapshot`,
`zfsClone`,
`zfsMount` (the clone must exist and be mounted at the slot),
`zfsProof`,
`zfsPrivateIndex`,
`zfsRestore`,
`zfsConversions`,
`zfsCheckWrites`
(the worktree must hold the proven bytes and the verified index),
`zfsLeaveOuts` moves (the worktree must not hold other checkouts,
caches or stage containers),
and `zfsExchange` with its untimed result check (the folder is whole and usable there).
Could be done by the commit service after return:
the package repair now inside `zfsFinish` (22.764 s at the median),
which fills and filters the build folders and repairs pnpm and toolchain links;
the worktree is already a usable Git worktree before it runs,
and the owner's decision requires the filling to happen for every new worktree and to be filtered,
so the proposal moves the time of the repair,
not its existence.
The emptying of an ordinary trash is already deferred;
on this ZFS clone path the trash is kept with no removal target,
so the add writes no trash work item and wakes no service.
The walk that finds leave-outs can also be prepared by the service as described above,
while the 1.011 s of moves must stay before the exchange.

### Which steps could run side by side?

Already side by side:
the source check runs the configuration read,
`git check-ignore` and the cleanliness check together;
inside the cleanliness check `git ls-files` site A and the tracked proof run together on separate work;
the leave-out walk runs up to eight reader threads per depth
(`WALK_MAX_WORKERS` in `worktree_trash_leave_out_walk.rs:205` region).
Could run side by side without changing what is proven:
the conversion fence's `git check-attr` and `git ls-tree` depend only on the source index and source `HEAD`,
not on the cloned tree,
so they can start when the source is proven
(the ladder already does this with `start_beside_the_check`);
`zfsPrivateIndex`'s in-memory rewrite can overlap `zfsLeaveOuts`,
since one touches the administrative copy of the index and the other moves clone working-tree folders;
the package repair cannot start before the exchange makes the worktree whole,
so it cannot overlap the fill steps that precede the exchange.

## What alpha-143 asks compared with alpha-142, and whether load explains it

The command above gives these figures for `0.6.1-alpha.142` (124 ZFS adds) and `0.6.1-alpha.143` (the eleven):

- `git ls-files`:
  7 calls in both;
  median 9.037 s and 6.5% share in alpha.142,
  25.478 s and 9.7% share in alpha.143.
  Median quiet gap 543 ms and 909 ms.
- `git checkout-index`:
  1 call in both;
  median 15.553 s and 13.2% share in alpha.142,
  31.599 s and 14.6% share in alpha.143.
  Median quiet gap 634 ms and 917 ms.
- `git ls-tree`:
  1 call in both;
  median 1.673 s and 1.4% share in alpha.142,
  10.995 s and 5.1% share in alpha.143.
  Median quiet gap 527 ms and 727 ms.

The call count of each of the three is the same in both releases,
and the call sites and arguments named in this page did not change between the two tags:
`git diff --name-only monochromatic-git-policy-cli-v0.6.1-alpha.142 monochromatic-git-policy-cli-v0.6.1-alpha.143 -- package/git-policy/cli/src`
names neither the conversion fence files,
nor the restore files,
nor the untracked scan or changed-paths files,
nor the manifest-listing file.
What changed nearby is `worktree_trash_leave_out_walk.rs`,
which is why `zfsLeaveOuts` fell from 47.1 s to 15.354 s,
not a Git call.
So alpha.143 does not ask more of `git ls-files`,
`git checkout-index` or `git ls-tree`.
The load proxies are 1.2 to 1.7 times higher in the eleven records:
total median 147.0 s to 171.462 s,
median overlapping adds 2 to 3,
quiet gaps 543 to 909 ms for `git ls-files`,
634 to 917 ms for `git checkout-index`,
527 to 727 ms for `git ls-tree`,
and the median `cargo metadata` quiet gap 137 to 179 ms.
The seconds rose more than the load proxies for two reasons.
The records are bimodal under contention:
`git ls-tree` tenth percentile stayed near 0.16 to 0.19 s,
while its median moved from 1.67 to 11.0 s
because eight of the eleven alpha.143 adds sat in the slow mode,
against about half of the alpha.142 adds;
a page cache or drive held by concurrent adds turns its small cached read into a long one.
`git ls-files` and `git checkout-index` also have tails from minutes-long host contention
spread over their seven and one calls,
so a median of sums rises faster than the median total.
The fair reading is:
same asks and same call counts,
a higher loaded share for `git ls-files` (1.5 times) and `git checkout-index` (1.1 times),
and a `git ls-tree` share three times higher
that is the one figure not fully covered by the measured load proxies
but whose fast tail and command line are unchanged,
which points at cache and disk contention not recorded in the record.
A guest run of the same add under controlled load would settle that last point.

## Other walks of a worktree add, and the step that already knows their answer

**Written by Claude**.
Unapproved and non-final.
Read from the source on this branch;
no timing run below was made for this list,
and changing none of these walks is part of it.
Each entry names the walk,
what it asks again,
and the earlier step that already holds an answer to it.
Paths are repository-relative.

- The source check's bounded search for `.gitattributes` in untracked folders
  (`package/git-policy/cli/src/extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_snapshot_source_attributes_in_untracked_folders.rs`).
  It walks untracked folders to find an attributes file the one source `git status` already answered around.
  Already knows:
  the source status (`worktree_snapshot_source_changed_paths.rs`),
  which lists the untracked paths a bounded search then has to narrow by hand.
- `repositories_beneath`
  (`package/git-policy/cli/src/running_the_real_git_program/what_clean_deletes_and_which_config_file_is_read_or_written/command_clean_nested_repositories.rs`).
  It looks below the status names for a repository of its own.
  Already knows:
  that same source status,
  and the stage's untracked listing,
  which lists the folder a repository stands in by its collapsed name.
- The capture's stat of every tracked path (`capture_the_source` in
  `package/git-policy/cli/src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_capture.rs`).
  It stats each path from the index and hashes only the ones the index cannot vouch for.
  Already knows:
  the source check,
  which read the same index and statted the same paths to decide the source clean or restorable.
- The clone's frozen proof (`prove_the_clone` in
  `package/git-policy/cli/src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_frozen_proof.rs`).
  It stats every captured path in the clone.
  Already knows:
  the capture above,
  which statted those paths in the source at the snapshot instant;
  the proof is skipped when the capture reads from the origin snapshot.
- The stage questions (`stage_questions` in
  `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_stage_git_questions.rs`).
  `git ls-files --others --exclude-standard --directory -z` and the porcelain-v2 status beside it both list untracked paths.
  Already knows:
  the status,
  whose untracked records name the same paths except empty folders,
  which only the listing names;
  the listing is also the candidate folders the leave-out walk below is bounded by.
- The leave-out walk (`walk_for_left_out` in
  `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash_leave_out_walk.rs`,
  candidates from `candidate_folders_of` in
  `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_leave_outs.rs`).
  It walks the candidate folders for folders the new worktree must not carry.
  Already knows:
  the stage listing above,
  which named every untracked folder it may hold.
- The writer set-aside (`differing_paths` in
  `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_keep_the_writers_files.rs`,
  `written_below_inherited` in
  `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_keep_the_writers_walk.rs`).
  It stats every capture entry,
  then walks only the listed untracked folders.
  Already knows:
  the capture and the frozen proof,
  which statted the capture entries in the source and in the clone.
- The content settle between the clean and the reset (`remove_the_files_the_reset_cannot_see` in
  `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore.rs`).
  It stats the index entries it cannot vouch for and reads only those files.
  Already knows:
  the status beside the stage questions,
  which answered whether any tracked file differs from the index,
  and the capture,
  which hashed the paths the index could not vouch for.
- The proof after the reset (`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_proof.rs`).
  `git diff-index --cached`,
  `git ls-files --others --directory --no-empty-directory` and `git diff-files` ask the stage again.
  Already knows:
  the stage questions before the clean,
  whose untracked and ignored answers the proof re-reads after the reset.
- The conversion fence read beside the restore (`git check-attr --all` and `git ls-tree -r -l` in
  `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_attributes.rs`
  and `worktree_clone_conversion_git_reads.rs`).
  It asks the attributes and blob sizes of every tracked path.
  Already knows:
  the index the capture parsed in process,
  which holds every tracked path and its recorded size;
  a started-beside-the-check size read already exists for the ladder route.
- The conversion write and the check of its written paths (`git update-index` and `git checkout-index` in
  `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_write.rs`,
  `check_the_written_paths` in
  `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill_post_restore_check.rs`).
  It writes the fenced paths through Git,
  then stats the paths it wrote.
  Already knows:
  the private index Git updates as it writes,
  whose stat entries the check compares the files against.
