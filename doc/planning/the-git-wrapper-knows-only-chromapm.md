# The Git wrapper knows only chromapm

**Written by Claude**.
Decided on 2026-12-31 at 13:28 by the owner's answer "Build it like this (Recommended)"
to the question in [the decision](../decision/the-git-wrapper-knows-no-package-manager-but-chromapm.md).
The owner also answered on 2026-12-31 at 13:28 "Wait and say so (Recommended)"
to the question of a tool started while still being downloaded.
Every detail beyond that question's three calls,
the plain-Git worktree needing one `chromapm allow`,
and the worktree being made when chromapm is missing or broken is **Claude's**,
not seen by the owner in that question.

What was done and checked:
read the wrapper,
chromapm and the copied-folder repair library,
read issue 7386 with its comments,
read the planning and decision pages listed under "What this plan replaces",
read 143 timing records of wrapper `0.6.1-alpha.154`,
and measured the start of the installed chromapm `0.3.0-alpha.20`.
No code changed,
no test ran,
no rented machine was used.

What is still unknown:
the technical points in "What is not known",
and every measurement of the new commands before code exists.

## The line between the two programs

The wrapper knows Git and worktrees and knows no package manager but chromapm.
Chromapm knows packages and folders and knows no worktrees.
Chromapm runs no Git.
Before a copy the wrapper calls `chromapm leaves-out` for the source folder.
After the fill the wrapper calls `chromapm install --frozen-lockfile` for that folder.
After a merge it calls the same install for the merged folder.
Chromapm reuses installed tools and stores and the source folder's copies first.
It downloads only what it cannot reuse beside the worktree and the worktree is usable at once.
The wrapper calls `chromapm forget <folder>` when it removes a worktree.
A folder gone without that call is judged by the evidence recorded at install.
A worktree made by plain Git needs one `chromapm allow`.
When chromapm is missing or broken the wrapper still makes the worktree.

## What is true today

- Measured on 2026-12-31 on the owner's computer with wrapper `0.6.1-alpha.154`
  and chromapm `0.3.0-alpha.20`,
  by `strace -f -e trace=connect`:
  `git worktree add` opened 0 internet connections,
  `chromapm install --frozen-lockfile` in the new worktree opened 0 in 2.1 s and 2.6 s,
  and `pnpm install --offline --frozen-lockfile` opened 0 in 4.6 s.
- Issue 7386,
  read on 2026-12-31,
  says:
  every TypeScript unit test file since 2026-12-31 starts with an empty home,
  and `git` on `PATH` is still the wrapper;
  a test that runs plain `git` starts the wrapper's commit service for the real repository;
  the service outlives the test and passes its environment on,
  so `chromapm install --frozen-lockfile` in the new worktree finds an empty data folder;
  chromapm then installs every tool the lock names from the network,
  and has no way to be told not to.
  Its correction comment says the owner asked for reuse first,
  download only what cannot be reused,
  automatic and not blocking.
- `chromapm install --offline` cannot be used to say no:
  `package/chromapm/cli/src/toolchain/verb_grammar.rs:145-148` makes `--offline` require `--lockfile-only`,
  and `--lockfile-only` installs nothing
  (`package/chromapm/cli/src/toolchain/commands/the_install_verb.rs:225-235`).
- `chromapm install` builds an HTTP client before it knows whether a tool is missing
  (`package/chromapm/cli/src/toolchain/commands/the_install_verb.rs:182`).
  The client itself makes no connection until a request,
  but every frozen install carries it.
- A missing archive tool downloads through `package/chromapm/cli/src/toolchain/install_archive.rs:439`.
  The archive is unpacked in a hidden staging directory,
  marked complete,
  and published by a rename
  (`package/chromapm/cli/src/toolchain/install_archive.rs:404-480`,
  `package/chromapm/cli/src/toolchain/archive_staging.rs:1-47`).
  A failed unpack leaves no version directory.
- A launcher record is written before the launcher file
  (`package/chromapm/cli/src/toolchain/launcher/making_the_launcher.rs:174-176`),
  so a kill between the two writes leaves a record without its launcher.
- Measured on 2026-12-31 on the owner's computer:
  the timing records `<git-common-dir>/monochromatic-git-policy-cli-worktree-add-timing.jsonl` hold
  143 successful full ZFS adds of `0.6.1-alpha.154`,
  from `2026-12-31T08:12:45.391Z` to `2026-12-31T18:16:57.889Z`.
  Their median `totalMs` is 5,029.6 ms.
  The medians of recorded steps are:
  `zfsPreflight` 407.1 ms,
  `zfsCaptureFromSnapshot` 422.8 ms,
  `zfsProof` 366.0 ms,
  `zfsLeaveOuts` 294.4 ms,
  `zfsRestore` 737.2 ms,
  `zfsFinish` 372.4 ms,
  `relinkHandOver` 42.2 ms,
  `repairCargo` 49.8 ms,
  `cargoMetadataWorktree` 112.0 ms,
  and `originSnapshotUnmount` 368.5 ms.
  The read selected `exitCode == 0` and the full ZFS steps,
  and took each step's median over the selected lines.
- Measured on 2026-12-31 on the owner's computer:
  the start of installed `chromapm 0.3.0-alpha.20`,
  with `hyperfine --warmup 1 --runs 10 'chromapm --version'`:
  mean 4.0 ms,
  standard deviation 0.9 ms,
  minimum 2.8 ms,
  maximum 5.7 ms,
  memory 3.8 MiB.
  A linked function call starts no process;
  no process start time was measured for the old in-process call.

## 1. Everything the wrapper knows about package managers today

### The copy and its leave-outs

- `package/git-policy/cli/src/extra_working_folders_for_one_project/`
  `copying_ignored_files_into_a_stage/worktree_copy_prune.rs:73` names `.pnpm-store`,
  `.gradle`,
  `.kotlin` and `.zig-cache` as cache folders.
  For whom:
  the ignored-state copy of a new worktree.
  Cost:
  part of the copy walk and of `zfsLeaveOuts` (median 294.4 ms).
  Decision:
  move to chromapm's leave-out answer.
- `worktree_copy_prune.rs:85` names `incremental` and `zig-global-cache` inside a Cargo `target` folder.
  Decision:
  move to chromapm's leave-out answer.
- `worktree_copy_prune.rs:425` names `.monochromatic` below `node_modules`.
  Decision:
  stays as a run-record rule,
  not package-manager knowledge.
- `worktree_copy_prune.rs:471-488` skips a `target` folder beside `Cargo.toml` on a file-by-file copy.
  Decision:
  move to chromapm's leave-out answer.
- `worktree_copy_prune.rs:104` and `skips_checkout` at `:449-460` leave out a folder holding `.git`,
  another checkout.
  Decision:
  stays as file knowledge,
  not about a package manager.
- `worktree_copy_prune.rs:101-107` names run records such as `mutants.out`
  and `test-results`.
  Decision:
  stays as run-record knowledge.
- `worktree_copy_symlink_target.rs:1-13` explains pnpm's links in prose,
  while the code at `:38-195` only compares and rewrites relative links.
  Decision:
  code stays as file knowledge;
  rewrite the example.
- `add_fill_leave_outs.rs:1-75` in `package/git-policy/cli/src/the_background_commit_helper/`
  `running_the_steps_of_one_zfs_add_one_after_another/` moves the snapshot's placeholders and trash.
  Its package names come through `Prune` in the walk at
  `package/git-policy/cli/src/extra_working_folders_for_one_project/`
  `making_a_worktree_quickly/worktree_trash_leave_out_walk.rs:302,343`
  and `worktree_trash.rs:227-230`.
  Decision:
  the walk and trash stay;
  the package folders it asks the leave-out rule about come from `chromapm leaves-out`.
- `package/git-policy/cli/src/merging_without_touching_your_files/`
  `reading_the_checkout_where_a_merge_or_pull_would_write/`
  `built_files_in_conflict_folder.rs:205-266,352` copies the root `node_modules`
  and every `package/*/*/node_modules` of the main checkout into a merge build folder.
  Its `:143-149` skips `.cache` and `.monochromatic` inside `node_modules`.
  `built_files_in_conflict_snapshot.rs:176` skips every `node_modules` in a snapshot.
  For whom:
  rebuilding a built file during a conflict.
  Cost:
  the copy of all dependency trees per conflicted merge.
  Decision:
  move to chromapm:
  a merge build folder asks chromapm for its package links and for its leave-outs.

### The copied-folder repair library

The whole crate `package/fix-packages-after-copying-a-folder/core-rust` is package-manager repair.
Only the wrapper uses it as a library
(`package/git-policy/cli/Cargo.toml:164` and `:290-291`).
The wrapper also uses its shell-quoting file,
for example at `package/git-policy/cli/src/the_commit_command/`
`preparing_a_commit_and_running_the_git_it_needs/service_replay.rs:91,99`.
Decision:
move the repair to chromapm and the quoting helper into the wrapper,
then remove the dependency and the crate.

- `package_repair_pnpm.rs:47-63` runs `pnpm install --offline --frozen-lockfile` in a copied folder,
  and after `ERR_PNPM_NO_OFFLINE_META` once runs `pnpm install --frozen-lockfile` online.
  For whom:
  every new worktree and every merged worktree whose pnpm lock moved.
  Cost:
  the trace recorded in `doc/planning/cli-git-worktree-add-package-repair.md` put 49.6 s in pnpm's relink inside an add;
  today the add only hands the work over (`relinkHandOver` median 42.2 ms)
  and the service time is not in the add's record.
  Decision:
  moves to chromapm.
- `package_repair_toolchain.rs:2-23`,
  `package_repair_toolchain_names_and_bounds.rs:88-150` and `package_repair_toolchain_install.rs:89-100,327`
  read `.cache/chromapm-launchers/*.launch`,
  the `lockFile` and `real` keys,
  the worktree's `.cache/chromapm-bin/chromapm` link,
  and run `chromapm install --frozen-lockfile`.
  For whom:
  a copied worktree whose launchers name another checkout's lock.
  Cost:
  the trace recorded in `doc/planning/cli-git-worktree-add-package-repair.md` put 11.8 s in this install;
  today it is one tool in the relink record.
  Decision:
  moves to chromapm;
  the wrapper stops reading chromapm's launcher and lock files.
- `package_repair_cargo.rs:125`,
  `package_repair_cargo_directories.rs:120`,
  `package_repair_cargo_one_workspace.rs`,
  `package_repair_cargo_jobs.rs` and `package_repair_cargo_clean_arguments.rs` run `cargo metadata`,
  plan each workspace's build state,
  and run `cargo clean --offline --package <member>`.
  For whom:
  every tracked Cargo workspace of a copied folder.
  Cost:
  today `repairCargo` median 49.8 ms and `cargoMetadataWorktree` median 112.0 ms;
  43 adds still ran the whole Cargo lane in the add with
  `cargoMetadataSource` median 22,939.7 ms and `cargoRepairWorkspace` median 24,689.1 ms.
  Decision:
  moves to chromapm.
- `package_repair_cargo_lock.rs`,
  `package_repair_cargo_lock_keeping_the_bytes.rs`,
  `package_repair_cargo_lock_never_replacing.rs` and `package_repair_cargo_lock_names.rs`
  save and put back `Cargo.lock` around a clean,
  under `monochromatic-git-policy-cli-displaced-locks`.
  For whom:
  preserving a checked-out lock while Cargo resolves.
  Decision:
  moves with the Cargo repair to chromapm.
- `package_repair_cargo_look_request.rs` and `package_repair_cargo_look_split.rs`
  group tracked manifest folders by Cargo configuration and probe a group with `cargo metadata`.
  The wrapper's `package_repair_cargo_look_hand_over.rs` and `package_repair_cargo_look_job.rs`
  hand the rest to the commit service as a `prewarm` record and run that look there.
  For whom:
  keeping Cargo's metadata starts off the add's waiting path.
  Cost:
  `cargoLookHandOver` median 0.9 ms and `cargoMetadataWorktree` median 112.0 ms.
  Decision:
  moves to chromapm's own background worker;
  the wrapper's commit service keeps no Cargo look record.
- `package_repair_prewarm_job_filling.rs`,
  `package_repair_prewarm_job_lock_packages.rs`,
  `package_repair_prewarm_job_newest_unit_folders.rs`,
  `package_repair_prewarm_job_staged_state.rs`,
  `package_repair_prewarm_job_unit_fingerprint.rs`,
  `package_repair_prewarm_job_what_a_filling_answers.rs`,
  `package_repair_prewarm_job_what_the_clone_leaves_out.rs:75-83,151-185`
  and `package_repair_tree_clone*.rs` clone a source build directory into a staging directory,
  clean it with `cargo clean --locked`,
  leave out `incremental` folders,
  local package unit folders and stale unit folders,
  and publish it with a rename.
  The wrapper's `package_repair_prewarm.rs`,
  `package_repair_prewarm_job.rs`,
  `package_repair_prewarm_job_fill.rs`,
  `package_repair_prewarm_job_pause_for_a_removal.rs` and `package_repair_cargo_hand_over.rs`
  write the `prewarm` record,
  prove the worktree and pause for a removal.
  For whom:
  making a new worktree's first Cargo build faster.
  Cost:
  the trace recorded in `doc/planning/cli-git-worktree-add-package-repair.md` put 111 s in one workspace's clone;
  today the add hands it over (`cargoPrewarmHandOver` median 2.4 ms).
  Decision:
  goes to `cargo-shadow`,
  which copies one package's build folder at its first build
  ([the owner's decision](../decision/a-build-folder-is-copied-at-the-first-build-of-its-package.md)).
- `package_repair.rs:380` is the repair's entry point,
  called by the wrapper at `package/git-policy/cli/src/the_background_commit_helper/`
  `running_the_steps_of_one_zfs_add_one_after_another/add_route_run_end.rs:350`
  and `running_one_command_and_cleaning_up_the_worktree_it_made/worktree_copy_after_lock.rs:163`.
  Decision:
  both call sites call chromapm instead.

### The wrapper's records and service work for the repair

- `package/git-policy/cli/src/the_background_commit_helper/`
  `repairs_the_service_runs_for_a_new_worktree/package_repair_relink_record.rs:19,74,133-134`
  carries `RelinkTool` as `pnpm` or `toolchain`,
  and records the add's search path and worktree proof.
  `package_repair_relink_job.rs:8-33,93` runs pnpm's repair or chromapm's repair.
  `package_repair_relink_hand_over.rs:123-126,319-330` words and returns the lines.
  `package_repair_relink.rs:5-11,67` queues the relink.
  `worktree_packages_follow_the_lock_a_merge_brought.rs:239-254,365,401,580`
  checks that a merge changed `pnpm-lock.yaml`
  and queues `pnpm` relink after a merge.
  It is called at `package/git-policy/cli/src/what_happens_when_you_type_a_command/`
  `reading_a_typed_command_and_deciding_what_runs/index_writer_forward.rs:413,433`.
  For whom:
  a new worktree,
  and a worktree or main checkout whose merge changed the pnpm lock.
  Cost:
  the add waits 42.2 ms for the hand-over and runs the rest in the service;
  the merge waits for the queue write only.
  Decision:
  moves to chromapm;
  after a merge the wrapper calls `chromapm install --frozen-lockfile` for the merged folder,
  and that command decides from its recorded lock digest whether anything is stale.
- `the_git_facts_a_package_repair_is_given.rs:58,164,234` lists tracked `Cargo.toml` files with
  `git ls-files -z --full-name -- *Cargo.toml`
  and asks `git rev-parse --path-format=absolute --git-common-dir`.
  For whom:
  giving the repair Git facts without giving chromapm Git.
  Decision:
  the wrapper keeps the Git listing,
  passes the tracked paths to chromapm in a file,
  and keeps the common directory for its own queue.
- `package_repair_prewarm_job.rs:124-128` names Cargo's build environment variables `CARGO_TARGET_DIR`,
  `CARGO_BUILD_TARGET_DIR`,
  `CARGO_BUILD_BUILD_DIR` and `CARGO_HOME`.
  Decision:
  moves to chromapm.
- `package/git-policy/cli/src/a_hidden_copy_of_git_data_for_preparing_commits/`
  `keeping_the_queue_of_work_a_landed_commit_leaves/work_item_recovery_of_a_gone_claimant.rs:144-145`
  explains a lease by pnpm writing `node_modules`.
  Decision:
  rewrite the comment;
  chromapm's background worker holds the folder lock.

### Other places in the wrapper

- `package/git-policy/cli/src/running_the_real_git_program/`
  `the_git_repository_and_worktree_one_command_works_on/effective_target.rs:128-220,288-425`
  resolves uv's cache directory per platform,
  reads Cargo's build-directory variables,
  and exempts those folders from the wrapper's worktree rules.
  For whom:
  allowing Git calls that build scripts and uv make inside their caches.
  Cost:
  a few environment reads per Git command.
  Decision:
  moves to chromapm as a folder question:
  `chromapm cache-folders --folder <folder>` prints the cache and build folders for this environment.
- `package/git-policy/cli/src/the_doctor_report_of_your_setup/`
  `the_facts_of_this_machine_the_zfs_route_report_reads/the_sanoid_coverage_read.rs:43-44`
  hardcodes `.local/share/pnpm/store` as the store Sanoid must cover;
  `decided_coverage.rs:151-152` names `cargo-build` and `cargo-registry` datasets.
  For whom:
  the doctor's coverage check.
  Decision:
  the store paths come from chromapm's folder answer;
  the dataset names stay host configuration names.
- `package/git-policy/cli/src/running_every_check_in_order/`
  `the_built_in_policies/policy_catalog_specifiers.rs:1-18,197,254`
  and `policy_catalog_specifiers_snapshot.rs:61,255-277`
  read `pnpm-workspace.yaml` and its catalog for the catalog-specifier policy;
  `the_repository_facts_the_transforms_and_the_events_of_a_check/`
  `hints_after_a_finding.rs:208,215,234` prints pnpm workspace wording.
  For whom:
  the commit-time policy that requires `catalog:` references.
  Decision:
  move the pnpm workspace reading to chromapm as a query about the folder's catalog,
  or move the whole check to chromapm;
  the wrapper keeps no pnpm file format.
- `package/git-policy/cli/src/extra_working_folders_for_one_project/`
  `removing_a_linked_worktree/worktree_removal_deletions.rs:19,46`,
  `the_trash_a_worktree_removal_sets_aside/` `worktree_trash_sweep_containers_in_worktree_folders.rs:8,63,111`,
  `worktree_remove_reports.rs:42,584` and `worktree_removal_a_folder_a_failed_removal_left.rs:171,240`
  name `node_modules` and `target` only in examples and comments.
  Decision:
  no behavior moves;
  reword the examples when the file is next edited.
- `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/`
  `how_long_the_program_waits_for_git_steps/longest_waits.rs:670-673,883,890` names pnpm,
  Cargo and chromapm in comments for shared tool limits.
  Decision:
  the repair bounds move to chromapm with the repair code.
- `package/git-policy/cli/src/running_the_real_git_program/`
  `deciding_whether_one_path_entry_is_the_real_git/deciding_if_a_path_is_real_git.rs:469-470,513`
  explains a launcher record in a comment and checks the wrapper's own tool id.
  Decision:
  comment only;
  no package-manager knowledge in behavior.

## 2. The commands of chromapm the wrapper calls

The wrapper passes the folder it is acting on and,
where reuse needs it,
the folder that already has copies.
Every command that reads a scope says `--folder`,
and `forget` takes the folder as its argument;
none says "worktree".
The folder commands take `--tracked-paths <file>` when they need the tracked paths:
the wrapper writes the NUL-separated output of `git ls-files -z --full-name` to a file
and chromapm reads that file.
Chromapm runs no Git.

The wrapper calls three folder commands:
`leaves-out` before the copy,
`install` after the fill and after a merge,
and `forget` when it removes a worktree.
The install command is also the manual command a person is shown.

### The install command

Command:

```sh
# doc/planning/the-git-wrapper-knows-only-chromapm.md
chromapm install --frozen-lockfile --folder <folder> \
  --same-allowance-as <source> \
  --tracked-paths <file> --background
```

Its synchronous face does only local work:

- It reads the lock and probes every tool in the current data home
  and the account's default data home before deciding a tool is missing.
- It links or reuses every present tool,
  repairs copied toolchain links and launchers,
  and writes the folder's allowance record that says this folder may do what the source folder may.
- It records what must be relinked or prewarmed in its own background worker.
- It starts a download only for a tool whose locked version is in none of those places.
  The download runs beside the add,
  never inside its answer.

It prints:

- `chromapm install: reused <id> <version>` for each tool it took from an existing copy.
- `chromapm install: fetching <id> <version> in the background; status: chromapm fetch status --folder <folder>`
  for each tool it must download.
- `chromapm install: relinking packages in the background; status: chromapm fetch status --folder <folder>`
  when copied package state needs its relink or prewarm.
- `chromapm install: nothing to reuse and nothing to fetch` when nothing remains.

It exits 0 once the folder's tool links are in place,
even when a download or package relink is still running.
It exits 1 only when the plan and lock disagree,
a lock cannot be read,
or the folder has no plan.
A missing tool is not an error of the answer.

Called after a merge for a folder that already exists,
the same command runs as `chromapm install --frozen-lockfile --folder <folder> --tracked-paths <file> --background`,
without `--same-allowance-as`.
It compares the folder's locks with the digest it recorded at its last install.
When nothing is stale it changes nothing and exits 0;
otherwise it records and runs the repair in the background.

A tool still being downloaded has a complete pending launcher and record:
the launcher prints one line,
waits for the download and then runs the real tool.
If the download fails,
it ends with the reason.
The wait has no fixed ceiling of its own;
it ends when the download ends.
A download that makes no progress is ended by chromapm and is then a failed one,
so nothing waits forever.
A failed install never writes a record that names a missing program.
A publish writes the launcher and its record as a pair;
a failure leaves the previous pair or no pair.

The background worker keeps its records under `<data home>/monochromatic-dev/chromapm/fetches/`,
one record per folder and lock digest,
under one lock per record.
It downloads missing tools one by one into the existing staging directory,
publishes them with the existing complete-marker rename,
and runs the package repair and prewarm.
It writes the failure and its cause into the record.
A failed or offline fetch is tried again by the next `chromapm install` of any form;
`fetch status` only tells and starts nothing.

### The leave-outs

Command:

`chromapm leaves-out --folder <folder> --tracked-paths <file>`

It reads only and uses no network.
It writes NUL-terminated paths relative to `<folder>` on standard output,
one path for each file or folder a copy may leave out.
An empty output means none.
It exits 0,
or exits 1 with one `chromapm leaves-out: <reason>` line on standard error
when a manifest or lock it needs cannot be read.

Its answer covers the package-manager and build-tool state that chromapm rebuilds or reuses:
the names now in `worktree_copy_prune.rs:73,85,471-488`,
the incremental and local-package folders now named in
`package_repair_prewarm_job_what_the_clone_leaves_out.rs:75-83,151-185`,
and each later package manager's own cache and store names.
It does not list the wrapper's stage,
trash,
other checkouts or tracked files.

### The forget command

Command:

`chromapm forget <folder>`

It uses no network and deletes no file.
Under the record's lock it removes the entry whose physical path is `<folder>`'s path,
and writes the record atomically.
It prints `chromapm forget: forgot <folder>` or `chromapm forget: <folder> was not recorded`,
and exits 0 for both.
It exits 1 when the record cannot be read or written.

### When chromapm is absent, old, or wrong

- Absent:
  the wrapper still makes the worktree,
  fills it,
  and leaves the ignored files copied.
  It prints one line saying chromapm is missing
  and that package and tool state was not repaired.
- Old:
  `chromapm leaves-out` is unknown,
  so the wrapper uses its own generic leave-outs.
  `chromapm install` with the new options fails with an unknown option.
  The wrapper then tries the old command `chromapm install --frozen-lockfile` in the folder,
  so a toolchain that relinks through the old command still does.
  It does not know pnpm or Cargo itself,
  so it prints one line that the folder's package state was not repaired
  and names `chromapm install --frozen-lockfile`.
- Answers an error:
  the wrapper prints chromapm's own reason and the command it tried,
  and the worktree is left made and usable.
  No package files are deleted and no download is started by the wrapper.

### Old wrapper with new chromapm, and the reverse

- Old wrapper with new chromapm:
  new chromapm keeps `chromapm install --frozen-lockfile`,
  the current working-folder root lookup,
  and the old `MONOCHROMATIC_WORKTREE_ROOT` override as a deprecated spelling.
  The old wrapper's own pnpm and Cargo repair keeps working beside new chromapm.
- New wrapper with old chromapm:
  the fallback under "When chromapm is absent,
  old,
  or wrong" makes the worktree,
  runs the old command when it exists,
  and prints what was not repaired.
  Nothing in the worktree is left half made.

## 3. The network and reuse

### What is reused first

Chromapm looks for every locked tool,
in this order,
and uses a copy only when its version matches the lock:

- The current scope's two toolchain roots,
  `<data home>/monochromatic-dev/toolchain` and `toolchain-global`
  (`package/chromapm/cli/src/toolchain/scope.rs:535-541,598-601`).
  Both are already read by `across_roots.rs:50-101`.
- The account's default roots under `$HOME/.local/share/monochromatic-dev/toolchain`
  and `toolchain-global`,
  also when `XDG_DATA_HOME` names another data folder.
  Today `data_home` replaces the default entirely
  (`package/chromapm/cli/src/toolchain/scope.rs:476-486`),
  so a wrong `XDG_DATA_HOME` finds nothing and downloads everything.
- The machine-wide lock at `$HOME/.config/monochromatic-dev/toolchain/chromapm.lock.json`
  and the locks of folders chromapm installed for,
  to learn what the account already holds.
- The source folder is not looked through.
  It holds links and launcher records and no program:
  each launcher record of the main checkout names a program in one of the two roots
  (read on 2026-12-31),
  so a `--reuse-from <source>` option was built,
  found nothing the roots do not already give,
  and was taken out before it reached `main`.
- The package stores the pinned managers name,
  including the pnpm store under `$HOME/.local/share/pnpm/store`,
  Cargo's registry cache,
  and uv's cache,
  read through the pinned manager's own answer where one is installed.
  A store outside the caller's data folder is used read-only.

When the caller's data folder is empty or wrong,
chromapm can still find the account's real tools in the default roots,
and in the machine-wide lock.
It may read them,
run them through a link,
or hard link them into the configured root when both are on one file system.
It may not delete or rewrite a copy outside the configured root.
Only a locked version found in none of these places is downloaded.

### A worktree's add and the network

- The add itself opens no connection.
  It calls only the folder commands,
  which use no network in their synchronous face.
- The repair command opens no connection when every tool it needs is reusable.
  It starts the background worker only for a missing version or for package repair.
- The background worker uses the network only for a version it could not reuse.
  It never downloads a tool whose version is already on the machine.
- A download that fails or finds the machine offline records the cause,
  such as a refused connection or a name that did not resolve,
  and does not damage a version directory or a launcher.
  The next `chromapm install` tries again.
  `chromapm fetch status --folder <folder>` prints the last cause.

### Every `install --frozen-lockfile` when nothing is missing

For every `install --frozen-lockfile`,
with or without the new options:

- Probe all locked tools before building any network client.
  Build the HTTP client only when the first download starts.
  Today it is built at `package/chromapm/cli/src/toolchain/commands/the_install_verb.rs:182`
  before probing.
- Run no download,
  no package-manager install command and no package-manager prompt
  when every tool already matches.
- Do not move a version,
  do not rewrite a launcher or record that already matches,
  and do not change a link that already matches.
- Keep the launcher and its record a pair:
  stage the pair under hidden names and publish both,
  so an ended install leaves neither a record without a launcher nor a launcher without its record.
- End 0 and report how many tools are unchanged.

Proof is one `strace -f -e trace=connect` run of
`chromapm install --frozen-lockfile --folder <folder>` with every tool present:
zero `connect` calls and exit 0.
A second run with the data folder empty must show reuse from the default roots and the source,
and no download for versions found there.

### What the leave-out and the copy do with each other

The wrapper calls `chromapm leaves-out` before its copy walk
and passes the returned paths to the copy and to the ZFS leave-out walk.
It still leaves out its own stage containers,
its trash,
its leaving names,
another checkout's `.git` marker,
and tracked paths.
If chromapm is missing or old,
the wrapper leaves out only those own and generic paths,
so more ignored state is copied and the worktree is still made.
The wrapper never names `.pnpm-store`,
Cargo's `target` or another manager's folder itself.

## 4. Time, step by step

### An ordinary add today

From the 143 full adds of `0.6.1-alpha.154` on 2026-12-31:

- `zfsPreflight`:
  407.1 ms median.
  Includes the source checks in
  `extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/`
  `add_route_steps.rs` and `add_preflight.rs`.
- `zfsClaim`,
  `zfsRegistration`:
  6.0 ms and 22.0 ms.
- `zfsSnapshot`,
  `zfsClone`:
  59.8 ms and 42.0 ms.
- `zfsOriginSnapshotMount`,
  `zfsCaptureFromSnapshot`,
  `zfsMount`:
  119.4 ms,
  422.8 ms and 162.9 ms.
- `zfsReadCapture`,
  `zfsProof`:
  31.1 ms and 366.0 ms.
- `zfsLeaveOuts`:
  294.4 ms.
  Part of it is the package-name walk this plan moves to `chromapm leaves-out`.
- `zfsPrivateIndex`,
  `zfsRestore`:
  14.4 ms and 737.2 ms.
- `zfsConversions`,
  `zfsCheckWrites`,
  `zfsExchange`,
  `zfsFill`:
  102.3 ms,
  56.5 ms,
  56.3 ms and 72.3 ms.
- `zfsFinish`:
  372.4 ms.
  The add waits for the relink hand-over (`relinkHandOver` 42.2 ms)
  and for the Cargo look probe (`cargoMetadataWorktree` 112.0 ms,
  `repairCargo` 49.8 ms),
  beside the origin snapshot unmount (`originSnapshotUnmount` 368.5 ms).
- Whole add:
  5,029.6 ms median.

### What another process start adds

Calling chromapm instead of a linked Rust function adds process starts.
On the installed `chromapm 0.3.0-alpha.20` the measured start is mean 4.0 ms,
range 2.8 to 5.7 ms,
memory 3.8 MiB,
by the command and result under "What is true today".
The wrapper calls two new commands around one add:
`leaves-out`,
and `install`.
Two starts therefore add about 8 ms before their own work;
`leaves-out` is read-only,
and `install` does only the local reuse work on the add's path.
The repair command's own answer must stay under the current hand-over wait
(`relinkHandOver` median 42.2 ms):
it does only reuse probes,
link checks and one record write;
the package relink,
Cargo prewarm and any download run in the background worker.
The leave-out answer must not make the copy slower than its current rule:
the wrapper replaces an in-process name check with one process start plus the list read,
and the measure is the paired add timing recorded in the repository before landing.
No new work is added to the add path:
the old wrapper's pnpm,
Cargo and chromapm waits leave it.

## 5. Chromapm knows no worktrees today

### Every place in chromapm that knows Git worktrees

- `package/chromapm/cli/src/toolchain/worktrees.rs:161-204` runs `git -C <folder> worktree list --porcelain`
  and parses its blocks.
  `:225-443` `worktree_lock_files` reads a lock from each worktree
  and gives special states for locked and prunable Git registrations.
  `:524-585` `known_locks` returns this folder's lock,
  every worktree's lock,
  `--lockfile` files and unreadable locks.
  For whom:
  `store prune`,
  the manager-install retirement,
  and old-copy cleanup.
  Cost:
  the traced `chromapm install --frozen-lockfile` started `git -C <folder> worktree list --porcelain` once.
  Callers:
  `prune_cargo/the_prune_itself.rs:327`,
  `manager_installs/the_plan.rs:376,507`,
  `old_copy_places.rs:205`,
  `manager_installs/the_record/the_records_a_run_judges.rs:75`.
  Goes:
  becomes a folder question.
  Chromapm keeps a record of folders it installed for under its state directory,
  written by `install` and by `allow` when it writes a list,
  holding each folder's path,
  its parent folder's device and inode,
  and the tool id and version pairs of its lock.
  `store prune` and manager retirement read each recorded folder's lock.
  No Git command and no worktree list.
- `package/chromapm/cli/src/toolchain/old_copy_places.rs:192-288` `visible_checkouts` asks `listed_worktrees`
  and scans `.cache/*-bin` under every worktree to find links to old copies.
  For whom:
  removing old copies of this repository's tools without leaving dangling links.
  Goes:
  reads the recorded folder list instead;
  a missing recorded folder keeps only the tool versions its recorded lock names,
  and does not block old-copy removal by itself.
- `package/chromapm/cli/src/toolchain/worktrees/the_locks_this_tool_has_read.rs`
  records lock paths this tool read or wrote,
  so a missing machine-wide lock behind an unmounted folder is not read as naming nothing.
  For whom:
  keeping shared installs when the machine-wide config folder is away.
  Goes:
  stays,
  and moves out of the `worktrees` module into a lock-paths module.
  Its entries are lock files,
  not checkout folders,
  so it is a start for the folder record's mechanism only.
- `worktrees/the_machine_wide_lock_that_is_not_there.rs`,
  `the_mounts_this_process_sees.rs`,
  `the_records_a_machine_wide_run_leaves.rs` and `the_state_of_a_lock_that_cannot_be_read.rs`
  decide what a missing or unreadable lock means.
  For whom:
  every removal that must not delete a version a lock may name.
  Goes:
  stay as lock-file knowledge;
  drop the worktree examples and move to the lock-paths module.
- `package/chromapm/cli/src/toolchain/the_linked_worktree_of_a_checkout.rs:1-211`
  reads a `.git` file and `.git/worktrees/<name>/gitdir` back pointer to find a main checkout.
  For whom:
  folder-list rules 3 and 4,
  so a linked worktree may borrow its main checkout's allowed folders.
  Callers:
  `the_lists_a_person_allowed.rs:250`,
  `the_rule_that_holds_where_a_person_stands.rs:158`,
  `commands/the_allow_and_forbid_verbs.rs:145,282`.
  Goes:
  the caller passes what it knows.
  The wrapper tells chromapm "this folder may do what that other folder may" when it creates a worktree;
  see the next subsection for the record and the check that replaces the back pointer.
- `package/chromapm/cli/src/toolchain/the_worktrees_a_person_forbade.rs:1-189`
  writes a `forbidden` marker beside an allowed copy and reads it.
  For whom:
  `chromapm forbid` typed in a linked worktree stops rules 3 and 4 there.
  Goes:
  becomes a per-folder "do not borrow" marker.
  `forbid` in a folder removes that folder's own allowance
  and writes the marker for that folder.
  It names no worktree.
- `package/chromapm/cli/src/toolchain/the_shell_hooks_of_a_checkouts_folder_list/chromapm.bash:237-316,490-541`,
  `chromapm.zsh:165-245,372-418`,
  `chromapm.fish:178-244,375-426` and `chromapm.ps1:100-160,620-682`
  have their own copy of the `.git` file and back-pointer check,
  named `__chromapm_linked_worktree_main`,
  and their own `forbidden` marker read.
  For whom:
  the `cd` hook puts a folder's folders on `PATH` without starting a program.
  Goes:
  the hook reads a small state record that names the folder and the donor folder it may borrow from.
  It parses no `.git` file.
  A downloaded folder cannot create that record because it stands in the person's private state folder,
  not in the checkout.
- `package/chromapm/cli/src/toolchain/postinstall_links.rs:247-275`
  treats a folder holding `.git` between the scope root and a link as another checkout,
  and `:12,247` explains a copied worktree.
  For whom:
  not removing a link another checkout owns.
  Goes:
  stays as knowledge about a folder boundary,
  not Git worktrees;
  no Git command runs.
- `package/chromapm/cli/src/toolchain/scope.rs:688-711` and `the_command_a_remedy_prints.rs:12`
  read and print `MONOCHROMATIC_WORKTREE_ROOT`.
  For whom:
  the wrapper's `chromapm install` in a chosen folder.
  Goes:
  a `--folder <folder>` option on every folder command;
  the old variable stays readable for one release for an old wrapper.
- `published_archive/what_a_lock_names.rs:10,102`,
  `observe.rs:126`,
  `commands/the_doctor_verb.rs:120`,
  `tool_env.rs:6` and `a_path_in_a_printed_line.rs:11,21` mention worktrees in comments or examples only.
  Goes:
  no behavior moves;
  reword when touched.

### Proposal 1: the folder list instead of the worktree list

Keeping a list of folders chromapm installed for is right.
Dropping an entry merely because its folder is gone is wrong:
a missing folder can be a disk that is not mounted.
`worktrees.rs:208-214` says an unmounted disk looks exactly like a deleted folder to Git,
so today a lock that cannot be read refuses deletion and keeps what it may name
(`worktrees.rs:225-443`,
`prune_cargo/the_prune_itself.rs:327`).

The plan gives each entry evidence and its lock's versions:

- `install` and `allow` add an entry under `<data home>/monochromatic-dev/chromapm/installed-folders`,
  with the existing atomic record style of `worktrees/the_locks_this_tool_has_read.rs`.
  The entry holds the folder's physical path,
  its parent folder's device id and inode,
  and every tool id and version its lock named.
- `chromapm forget <folder>` removes the entry.
  The wrapper calls it when it removes a worktree.
  A person may run it too,
  but no person has to.
- A recorded folder that exists is read for its lock,
  its `.cache/*-bin` directories and its install record.
- A recorded folder that is missing and was not forgotten is judged by evidence:
  when its parent folder exists,
  is readable,
  and has the recorded parent device id (the same file system),
  the folder is taken as deleted and the entry goes.
- When the parent folder is missing too,
  or is on another file system (a disk that is not mounted),
  the entry stays and keeps only the tool versions its recorded lock named.
  It blocks no other version,
  no other folder's cleanup,
  and no old-copy removal.
- On the first run without the folder record,
  chromapm seeds entries from folders that have an allowed copy under
  `<state home>/monochromatic-dev/allowed-lists/<path>/list`,
  plus the machine-wide config folder.
  A folder installed for before the list existed and not found that way is unknown,
  so no version not named by a seeded entry is deleted;
  the first later `install` in that folder adds its entry.
  No version in use is deleted and no person has to act.

### Proposal 2: the borrowed allowance

The second proposal is right that the wrapper can tell chromapm "this folder may do what that other folder may".
The back-pointer check today protects against a downloaded folder writing a `.git` line
that claims an allowed checkout as its main checkout
(`the_linked_worktree_of_a_checkout.rs:1-16,130-211`).
The replacement keeps that protection:

- The wrapper passes `--same-allowance-as <source>` on the repair command.
- Chromapm writes `<state home>/monochromatic-dev/allowed-lists/<destination path>/same-allowance-as`
  with the source folder's physical path,
  only after proving the source folder's own list has a matching allowed copy.
- The file is in the person's private state folder with the existing owner-only mode
  (`where_a_persons_allowances_stand.rs:58-66`).
  A downloaded folder cannot write it,
  so it cannot borrow another folder's allowance.
- The shell hooks read that record and use the donor's allowed copy.
  A `do not borrow` marker in the destination folder wins over the record.
- `chromapm forbid` in the destination removes its own allowed copy and any `same-allowance-as` record,
  and writes the per-folder `do not borrow` marker.
  `chromapm allow` clears the marker.
- `chromapm doctor` prints the same rule from the record and the folder list,
  not from a `.git` file.

A worktree made by plain `git worktree add`,
without the wrapper,
has no such record.
Its own `.chromapm/environment.list` is not allowed for its path
unless its person allows it.
The person runs `chromapm allow` in that folder,
or `chromapm allow --same-allowance-as <main folder>` to borrow,
or `chromapm install --frozen-lockfile --folder <folder>` which writes and allows its own list.
Until then no borrowed folders are put on `PATH` there.
That is the one thing a person using chromapm without the wrapper loses:
the automatic borrow of a main checkout's allowance,
which is replaced by one explicit allowance command.

## 6. The order of the parts

Decision:
build it like this (owner's answer of 2026-12-31 at 13:28).
Each part has one result and one proof and can be given to one person alone.
"Parallel" names parts that can be built at the same time.
Each release named is a chromapm or wrapper release;
none is published here.

### Part 1, first: reuse on an empty or wrong data folder

Result:
a frozen install with an empty or wrong data folder reuses the account's tools from the default roots
and the package stores,
probes before building any HTTP client,
and opens no connection when every tool is reusable.
Nothing stands against it,
so it is first.
Proof:
`strace -f -e trace=connect chromapm install --frozen-lockfile` with an empty and with a wrong
`XDG_DATA_HOME` finds the tools in the default roots and opens 0 connections;
a missing version still downloads after the probe.
Depends:
nothing.
Parallel:
parts 2,
3,
4,
9,
10 and 11.
Release:
chromapm.

### Part 2: the folder record with evidence, forget and kept versions

Result:
chromapm keeps a folder record with each entry's path,
parent device id and inode,
and lock tool versions;
`chromapm forget <folder>` drops an entry;
a missing folder whose parent exists,
readable on the recorded device drops its entry,
and a missing parent keeps only the recorded versions;
`store prune`,
manager retirement and old-copy cleanup read the record and run no Git.
Proof:
`rg 'git worktree|worktree list' package/chromapm/cli/src` finds no command;
a missing-parent entry keeps its versions while another version deletes;
a present readable parent on the same device drops the entry;
a removed worktree with `forget` leaves no entry;
an old wrapper that removes a worktree without `forget` is judged by the evidence;
no version in use is deleted.
Depends:
nothing.
Parallel:
parts 1,
3,
4,
9,
10 and 11.
Parts 1 and 2 each edit `the_install_verb.rs` lightly.
Release:
chromapm.
The old wrapper keeps working because old commands stay.

### Part 3: the borrowed allowance as a folder record

Result:
`chromapm allow --same-allowance-as <source>` and the install option write a private `same-allowance-as` record;
the four shell hooks and `doctor` read it;
`forbid` writes the per-folder `do not borrow` marker;
the `.git` back-pointer check is gone;
a plain-Git worktree needs one `chromapm allow`.
Proof:
a downloaded folder with a forged `.git` file cannot borrow;
a shell hook borrows only after the record exists;
a plain-Git worktree has no borrowed folders until `chromapm allow`;
`rg 'linked_worktree|git/worktrees' package/chromapm/cli/src` finds no code.
Depends:
nothing.
Parallel:
parts 1,
2,
4,
9,
10 and 11.
Release:
chromapm.

### Part 4: `chromapm leaves-out`

Result:
`chromapm leaves-out --folder <folder> --tracked-paths <file>`
prints NUL-terminated relative paths of package and build state a copy may leave out,
with no network,
including the names now in `worktree_copy_prune.rs` and the Cargo clone leave-outs.
Proof:
a fixture lists its store,
cache and Cargo leave-out paths;
`strace` opens 0 connections;
a missing manifest exits 1 with one named line.
Depends:
nothing.
Parallel:
parts 1,
2,
3,
9,
10 and 11.
Release:
chromapm.

### Part 5: background missing downloads, pending launcher and paired publish

Result:
`--folder`,
`--tracked-paths` and `--background` on `install`,
`chromapm fetch status`,
a background worker that downloads only missing versions,
and a pending launcher that prints one line,
waits with no fixed ceiling for the download,
then runs,
or ends with the reason when it fails;
launcher and record publish as a pair.
Proof:
a repair with one missing version returns 0 and opens its connection in the worker;
an offline worker records the cause and the next install tries again;
a stalled download is ended by chromapm and reported failed;
a failed install leaves no record naming a missing program;
old wrapper with new chromapm still installs a fixture.
Depends:
part 1.
Parallel:
parts 2,
3,
4,
9,
10 and 11 once part 1 lands.
Release:
chromapm.

### Part 6: the copied-folder repair in chromapm's worker

Result:
the pnpm relink moved from `fix-packages-after-copying-a-folder`
into chromapm's background worker under `install --background`,
sharing the library's pnpm relink as it stands;
chromapm queues it when the folder has `pnpm-lock.yaml` and `node_modules`
and a symbolic link directly under `node_modules` leads outside the folder and outside pnpm's store,
prints `chromapm install: relinking packages in the background; status: chromapm fetch status --folder <folder>`,
and records its state and cause in the fetch record,
so a killed worker leaves the relink for the next install
and a folder whose links already lead inside it is only read.
The Cargo look and Cargo clean did not move to chromapm:
a new folder brings no Cargo build folder along,
and `cargo-shadow` fills and cleans build folders itself
([the owner's decision](../decision/a-build-folder-is-copied-at-the-first-build-of-its-package.md)).
The old `install --frozen-lockfile` stays as it is.
Done by Claude unapproved and non-final on 2027-01-01T09:14:37-05:00.
Proof:
`package/chromapm/cli/tests/background_package_relink.rs`
relinks a copied fixture's pnpm links in the background worker,
finishes a killed worker's relink on the next call,
and leaves a folder whose links already lead inside it only read;
the old command stays unchanged
(`package/chromapm/cli/tests/a_worktrees_folders_follow_cd.rs`
calls `chromapm install --frozen-lockfile` the installed wrapper's way).
Depends:
parts 3 and 5.
Parallel:
part 7 and parts 9,
10 and 11 once parts 3 and 5 land.
Release:
chromapm.

### Part 7: the wrapper leaves out and forgets through chromapm

Result:
the wrapper calls `leaves-out` before the copy
and `chromapm forget <folder>` when it removes a worktree,
drops the package names from `worktree_copy_prune.rs`,
and keeps the worktree made when chromapm is absent or old.
Proof:
`rg -i 'pnpm|cargo|node_modules|uv'` over the copy module finds no active package-manager name;
a fixture add with no chromapm still makes the worktree;
a fixture add with old chromapm copies more and still makes the worktree;
a fixture removal calls `forget`.
Done by Claude unapproved and non-final on 2026-12-31:
`leaves-out` was already called before the copy on this branch.
Every removal that took a worktree from Git now calls `chromapm forget <folder>` after its answer,
through the stand-in `bin/chromapm` that records the call:
an ordinary removal,
a forced removal,
a landed worktree's service sweep,
a folder deleted by hand,
and a removal finished after a kill.
The call changes no answer or exit status,
and a missing,
old or failing chromapm gives one line in the service's log or on standard error,
at most once per folder.
`chromapm forget` resolves the folder through its physical path,
which matches the stored entry after the folder is renamed or deleted while its parent exists.
Depends:
parts 2 and 4.
Parallel:
parts 6,
9,
10 and 11 once parts 2 and 4 land.
Release:
wrapper.

### Part 8: the wrapper installs through chromapm after fill and merge

Result:
the wrapper calls `chromapm install --frozen-lockfile` after the fill
and after a merge,
shows that install command as the manual command,
drops the `fix-packages-after-copying-a-folder` dependency
and its relink,
prewarm and Cargo look service work,
and leaves the worktree made when chromapm is absent,
old or broken.
Proof:
a fixture add copies,
makes and repairs through chromapm;
a fixture merge calls the same install and runs nothing when the folder is not stale;
new wrapper with old chromapm and with no chromapm still makes the worktree;
old wrapper with new chromapm still adds and repairs a fixture;
paired timing runs of new and old wrapper add show no slower add.
Depends:
parts 1,
3,
5 and 6.
Parallel:
parts 9,
10 and 11 once those parts land.
Release:
wrapper.
Checked by Claude,
unapproved and non-final,
on 2027-01-01T12:07:51-05:00:
no code changed,
because two cases would leave a new worktree worse than today.
The old add relinks pnpm whenever the worktree has `pnpm-lock.yaml` and a root `node_modules` inside it:
see `package_repair_pnpm.rs:237-278`
in `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/`,
and `package_repair_relink_here.rs:318-326` beside it.
Chromapm queues a relink only when a symbolic link directly under `node_modules` leaves the folder and pnpm's store
(`package/chromapm/cli/src/toolchain/background_package_relink.rs:153-211`).
1.
A module below the root keeps its stale links.
`repair_pnpm` runs one `pnpm install` in the root and rewrites every package's `node_modules`,
but `a_link_leaves_the_folder` reads only the direct entries of `<folder>/node_modules`
(`background_package_relink.rs:163-185`).
A probe with `node_modules/dep -> .pnpm/dep` inside the folder and
`package/one/node_modules/dep -> ../../../../outside/node_modules/dep` outside it
gave no `relinking packages` line and ran no stand-in pnpm.
2.
A copy on a filesystem other than ZFS keeps a stale `.modules.yaml`.
The copy rewrites a link leaving the source tree to its absolute target:
see `worktree_copy_symlink_target.rs:189-199` in
`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/`.
Thus links from the main checkout's `node_modules` to `<HOME>/.local/share/pnpm/store` become absolute store links.
Chromapm treats a target under pnpm's home as not leaving the folder
(`background_package_relink.rs:162,178-181`),
so it queues no relink,
while the copied `.modules.yaml` still names the main checkout's relative `virtualStoreDir`
(`node_modules/.modules.yaml:175` in the main checkout reads `../../.local/share/pnpm/store/v11/links`,
and in the relinked worktree `../../../../../.local/share/pnpm/store/v11/links`).
The planning record measured that copy failing `pnpm run` with `ERR_PNPM_UNEXPECTED_VIRTUAL_STORE`
until `pnpm install --offline --frozen-lockfile` repairs it
(`doc/planning/cli-git-main-worktree-ignored-copy.md:2753-2755`).
A probe with a root `node_modules` link to pnpm's store gave no `relinking packages` line and ran no stand-in pnpm.
A link directly under the root that leads into another checkout does queue a relink:
the probe printed `relinking packages in the background` and ran pnpm once.
The chromapm tests show a killed worker is finished by the next `chromapm install`
(`package/chromapm/cli/tests/background_package_relink.rs`),
though only that next install retries it.
A removal still waits only for the wrapper's own commit service:
see `worktree_removal_own_service_work.rs:59-108` in
`package/git-policy/cli/src/extra_working_folders_for_one_project/removing_a_linked_worktree/`.
The chromapm worker is a detached process outside that service
(`package/chromapm/cli/src/toolchain/start_the_fetch_worker.rs:1-16`),
so calling chromapm for the add needs the requested bounded wait through `chromapm fetch status --folder <folder>`.
Left:
the wrapper's call to `chromapm install --background`,
the removal wait for chromapm's worker,
and the tests planned for this part.
No test ran and no rented machine was used.
Closed by Claude,
unapproved and non-final,
on 2027-01-01T12:59:32-05:00:
the two missed cases above are seen now.
`the_folder_needs_relinking`
in `package/chromapm/cli/src/toolchain/background_package_relink.rs`
asks
`the_copy_names_a_moved_virtual_store`
in `package/chromapm/cli/src/toolchain/the_virtual_store_a_copied_folder_names.rs`,
which reads `node_modules/.modules.yaml`,
resolves `virtualStoreDir` from `node_modules` as pnpm reads it,
and asks for the relink when that path leaves the folder,
leaves pnpm's store,
and names no directory that stands there.
It lists no folder below the root and starts no program;
the relink itself stays the repair library's `pnpm install --offline --frozen-lockfile`.
The reading follows pnpm 12.31.0:
`pnpm/crates/modules-yaml/src/lib.rs` writes `virtualStoreDir` relative to `node_modules`
with `pathdiff::diff_paths` on non-Windows and keeps an absolute value on Windows,
reads an empty value as `node_modules/.pnpm`,
an absolute value as it stands,
and a relative value joined onto `node_modules` and lexically normalized;
`pnpm/crates/config/src/layout.rs` puts the virtual store at `<store_dir>/v11/links` under the global store
and at `<modules_dir>/.pnpm` by default otherwise;
`pnpm/crates/package-manager/src/install/modules_state/settings_diff.rs` raises
`ERR_PNPM_UNEXPECTED_VIRTUAL_STORE` when the recorded value disagrees with the current config.
A probe with pnpm 12.31.0 and `nodeLinker: hoisted` wrote `virtualStoreDir: .pnpm`
inside `node_modules`,
and a virtual store inside the folder moves with the copy at any depth.
Copies the look does not see:
one whose `.modules.yaml` is missing,
unreadable,
unparsable,
or holds no value,
which keeps the old direct-link check alone and never refuses the install;
one whose stale path names another existing directory outside the folder and store;
and one whose `.modules.yaml` already resolves right while a link below the root still leaves the folder,
which pnpm's own install does not leave because it rewrites both in one pass.
An absolute `virtualStoreDir` is read as it stands,
so an absolute path to an existing outside directory is left alone.
An install with nothing to do made 5 more calls after the change than before:
`strace -f -c` in a private PID namespace gave 551 calls before (old source at `4c80f098c95`)
and 556 after (`ad94c42dd22`),
differing by one `openat`,
two `read`,
one `statx` and one `close` of the one file.
The two new tests are:
- `a_background_install_relinks_a_copy_whose_modules_file_names_an_old_virtual_store`
- `a_background_install_relinks_a_copy_whose_links_only_below_the_root_leave_it`
They stand in `package/chromapm/cli/tests/background_package_relink.rs`.
Both failed on `4c80f098c95` and passed on `9f6fc5e283a`,
and the first also checks that the relinked copy schedules no second relink,
that an unparsable file is no refusal,
and that an existing outside directory is only read.
A real locked pnpm 12.31.0 probe on a two-package workspace with `virtualStoreType: global`
and `verifyDepsBeforeRun: error`,
below scratch with its own home and data folder,
found `pnpm --dir <copy> run hello` failing before the install
with `ERR_PNPM_VERIFY_DEPS_BEFORE_RUN: The workspace structure has changed since last install`
and printing `42` after `chromapm install --frozen-lockfile --background` ran its relink
and rewrote `.modules.yaml` from `../../data/pnpm/store/v11/links` to `../../../data/pnpm/store/v11/links`.
Without `verifyDepsBeforeRun: error`,
pnpm 12.31.0 warned
`The modules directory ... has to be recreated. Unexpected virtual store location`
and recreated it itself.
The crate suite on a rented machine ran 1819 tests:
1815 passed,
4 failed,
7 skipped;
the 4 failures are in `init_puts_its_hook_into_every_shell` and name no file this change touches.
Remaining for this part:
the wrapper's call to `chromapm install --background`,
and the removal wait for chromapm's worker.

Done by Claude unapproved and non-final on 2027-01-01T13:55:13-05:00:
the new worktree half of part 8 is built.
After the fill the add writes one relink record naming its folder and the source folder it may borrow from,
and the commit service calls
`chromapm install --frozen-lockfile --folder <folder> --same-allowance-as <source> --background`
once there;
the add runs no relink of its own and starts no library repair.
A missing chromapm,
a chromapm that exits 2 for the unknown `--background` option,
and one that fails each leave the worktree made,
write one notice in that worktree naming the wrapper's command
`pants --no-pantsd run //:chromapm.install` and the chromapm folder command,
and settle the record once without a retry.
The wrapper adds no lock around the service call;
chromapm's own lock covers its worker.
The merge still uses the library in `worktree_packages_follow_the_lock_a_merge_brought.rs`
(`RelinkTool::Pnpm`,
`manual_command`,
`is_inside_the_worktree`,
`RepairEnvironment`,
`hand_over_to_the_service`)
and its old relink record runs the library's pnpm tool in `package_repair_relink_job.rs`.
Controls changed because their subject moved to chromapm:
`pnpm_runs_in_the_new_worktree_only` and `real_pnpm_relinks_a_global_virtual_store_install` were removed
(the copied-folder relink now lives in `package/chromapm/cli/tests/background_package_relink.rs`);
`pnpm_runs_after_the_snapshot_rung` became `an_add_after_the_snapshot_rung_calls_chromapm`;
`a_failing_pnpm_never_fails_the_add` and `a_missing_pnpm_never_fails_the_add` became
`a_failing_chromapm_never_fails_the_add`,
`a_missing_chromapm_never_fails_the_add` and `an_old_chromapm_never_fails_the_add`;
the common-directory controls became `no_add_asks_git_for_the_common_directory`;
`quiet_runs_the_repair_and_says_nothing_about_success` became
`quiet_hands_the_worktree_to_chromapm_and_says_nothing_about_success`;
the two wake controls that checked the add relinking the worktree itself were removed
because the add relinks nothing now.
The new controls are `a_new_worktrees_record_calls_chromapm_once_with_the_folder_and_flags`,
`a_new_worktrees_record_where_nothing_is_stale_settles_done`,
the three failing-case controls in `package_repair_relink_job_tests.rs`,
`an_add_calls_chromapm_once_with_the_folder_and_flags_after_the_fill`
and `an_add_where_nothing_is_stale_still_calls_chromapm_once`.
Left for part 8:
the merge's call to the same install,
the removal wait for chromapm's worker (another writer),
and the paired timing runs of new and old wrapper add.

### Part 9: the guard asks chromapm for cache folders

Result:
chromapm answers the uv,
Cargo and other cache and build folders for the environment,
and the wrapper guard exempts only those answers.
Proof:
a policy fixture exempts the folders chromapm names and no hardcoded uv or Cargo path remains.
Depends:
nothing.
Parallel:
any other part.
Release:
chromapm and wrapper.

### Part 10: the doctor gets store paths from chromapm

Result:
the doctor asks chromapm for the package store paths it checks for Sanoid coverage.
Proof:
a fixture prints the pnpm store path from chromapm and names no hardcoded store path.
Depends:
nothing.
Parallel:
any other part.
Release:
chromapm and wrapper.
Done by Claude unapproved and non-final on 2027-01-01:
`doctor` asks `chromapm cache-folders --folder <checkout>` for the store folder when its Sanoid check reaches the store,
and no store path is spelled in `package/git-policy/cli/src`.
A made-up answer from a stand-in chromapm proves the path reaches the comparison,
and missing,
old,
failing or malformed answers each leave the check out in one unknown line while the other checks run.
The turns measurement of one `chromapm cache-folders` start and the red and green test runs are in the run's report.

### Part 11: the catalog-specifier policy asks chromapm

Result:
chromapm reads its workspace file and catalog for the catalog-specifier policy,
or the whole check moves to chromapm.
Proof:
a policy fixture finds a literal dependency and accepts `catalog:` and `workspace:*` without a pnpm file in the wrapper.
Depends:
nothing.
Parallel:
any other part.
Release:
chromapm and wrapper.

### Part 12: the merge build folder gets links from chromapm

Result:
the merge build folder asks chromapm for package links and leave-outs,
and the wrapper's `copy_node_modules` is gone.
Proof:
a conflict fixture builds its file with links from chromapm,
and `copy_node_modules` no longer appears in the wrapper.
Depends:
parts 4,
5 and 6.
Parallel:
parts 9,
10 and 11 once those parts land.
Release:
chromapm and wrapper.

#### Design of part 12: the merge build folder asks chromapm for links

**Written by Claude**,
unapproved and non-final,
on 2027-01-01T12:06:17-05:00.
What was done and checked:
read the merge build folder and chromapm at `0.3.0-alpha.25`,
ran `leaves-out`,
`install --background`,
the copied-folder relink and `install --same-allowance-as` on throwaway fixtures under my own scratch,
each with its own `HOME`,
data,
state and config folders,
and counted this checkout's dependency entries.
No code changed,
no GitHub workflow started and no machine rented.
What is open:
the new verb does not exist yet,
and the wrapper change waits for it.

##### What the build folder is

- The folder holds:
  a checkout of the merge tree in `built-files-<uuid>`,
  with `built-files-<uuid>.index` and `built-files-<uuid>-build-state` beside it,
  all under the per-user scratch directory
  (`package/git-policy/cli/src/merging_without_touching_your_files/`
  `reading_the_checkout_where_a_merge_or_pull_would_write/` `built_files_in_conflict_folder.rs:323-328`).
  `checkout_tree` writes the tree from Git objects into the root
  (`built_files_in_conflict_folder.rs:337-344`,
  `built_files_in_conflict_folder_checkout.rs:226-238,274-309`),
  and `copy_node_modules` then copies the main checkout's dependencies into it
  (`built_files_in_conflict_folder.rs:351-359`).
- `copy_node_modules` copies the root `node_modules`
  and every `package/*/*/node_modules`
  (`built_files_in_conflict_folder.rs:206-268`).
  `copy_dependencies` walks each tree and copies folders,
  regular files with their modes,
  and symbolic links
  (`built_files_in_conflict_folder.rs:154-203`).
  It skips `.cache` and `.monochromatic` at any depth
  (`built_files_in_conflict_folder.rs:142-150,178-180`).
- The link kinds and why each kind is copied:
  a link whose target resolves inside the main checkout is rewritten to the build folder's matching path,
  so a workspace package link makes the build read the merged tree,
  not the main checkout
  (`built_files_in_conflict_folder.rs:102-122,126-140`);
  a link whose target resolves outside the main checkout,
  such as a pnpm store link,
  keeps its resolved target and stays shared
  (`built_files_in_conflict_folder.rs:118-121`).
  Regular files are copied for the small launcher and `.bin` entries.
- Who makes it:
  `resolve_built_file_conflicts` calls `materialize_build_folder` once per merge
  (`built_files_in_conflict.rs:179`),
  then runs the configured task once per matched entry,
  looping over entries and not over conflicts
  (`built_files_in_conflict.rs:206`).
  It is called from the merge tree conflict branch
  (`merge_isolation_merge_tree.rs:212-221`) and from merge recovery
  (`package/git-policy/cli/src/merging_without_touching_your_files/`
  `finishing_or_saving_a_merge_another_command_left/` `merge_isolation_recovery_the_merge_tree_made_again.rs:109-117`).
  One merge folder therefore serves one conflicted built file and ten alike.
- What a build reads and writes:
  `task_command` runs `pants --no-pantsd export-codegen <task>` with the build folder as its current directory
  (`built_files_in_conflict_task.rs:253-265`).
  The task reads the checked-out merge tree and the copied dependency entries,
  and writes its built files under the root;
  its time,
  memory and process bounds are 120 s,
  4 GiB and 64 processes
  (`built_files_in_conflict_task.rs:104-108`).
  The snapshot before and after the task skips every folder named `node_modules`
  (`built_files_in_conflict_snapshot.rs:145-177`),
  so a write under `node_modules` is not judged,
  while any other write outside the configured pattern fails the rebuild
  (`built_files_in_conflict_selection.rs:118-145`,
  `built_files_in_conflict.rs:247-266`).
- How long it lives and what removes it:
  it lives from `materialize_build_folder` until `tree_with_files` succeeds,
  when `remove_root_now` removes the tree before the resolved tree is returned
  (`built_files_in_conflict.rs:312-324`,
  `built_files_in_conflict_folder.rs:67-86`).
  Any failure or early return drops `BuildFolder`,
  whose `Drop` removes the root,
  index and state
  (`built_files_in_conflict_folder.rs:89-96`).
  A killed program leaves the entries for the next `prepare_user_scratch`,
  which sweeps entries older than a day
  (`private_scratch_places.rs:159-192`,
  `a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs:104`).
- What happens today when a package is missing:
  no package manager runs in the build folder;
  `copy_node_modules` only copies what the main checkout has
  (`built_files_in_conflict_folder.rs:206-268`).
  A missing package or a link that cannot be resolved therefore reaches the task,
  which fails under its bounds,
  returns `BuiltFilesOutcome::Failed` with one `git merge: rebuilding built files failed:` line,
  and leaves the merge on its ordinary conflict path
  (`built_files_in_conflict.rs:123-127,226-228`,
  `merge_isolation_merge_tree.rs:222-228`).
  A dangling link takes `link_destination`'s `read_link` branch and keeps its raw target,
  which can point elsewhere at the build folder's depth
  (`built_files_in_conflict_folder.rs:107-121`).
- Measured on 2027-01-01 by a Node walk of this checkout's root `node_modules`
  and every `package/*/*/node_modules`,
  skipping `.cache` and `.monochromatic`:
  249 roots,
  1,313 symbolic links,
  175 regular files,
  408 folders,
  1,796,887 bytes.
  An existing merge checkout also starts `git read-tree`,
  `git ls-tree`
  and up to four `git checkout-index` workers
  (`built_files_in_conflict_folder_checkout.rs:43,226-238,300-309`),
  and one `pants` per matched task;
  the costs under each way are what the way adds to those.

##### What chromapm already does on such a folder

Each try used the installed `chromapm 0.3.0-alpha.25`,
with `HOME`,
`XDG_DATA_HOME`,
`XDG_STATE_HOME` and `XDG_CONFIG_HOME` pointing at folders of my own under my scratch.
Paths in the quoted lines are shortened to `<fixture>`.
The no-tool fixtures wrote an empty plan and lock through `chromapm install --lockfile-only --folder <folder>`.

- `leaves-out`:
  `chromapm leaves-out --folder <folder> --tracked-paths <file>` on a fixture holding `.pnpm-store`,
  `node_modules/.cache`,
  `node_modules/.monochromatic`,
  `target/debug/incremental`,
  and package-level `node_modules` links exited 0 and printed the NUL-separated paths `.pnpm-store`,
  `node_modules/.cache` and `target/debug/incremental`.
  It named neither `node_modules` itself nor `node_modules/.monochromatic`.
  This matches the cache rule (`leaves_out/shared.rs:23,158-166`)
  and the walk that emits each match (`leaves_out.rs:234-235`).
- `install --background`:
  `chromapm install --background --frozen-lockfile --folder <fixture>` on a folder with a plan and lock,
  a `pnpm-lock.yaml`,
  and a root `node_modules` link pointing at the source folder exited 0 and printed
  `chromapm install: relinking packages in the background; status: chromapm fetch status --folder <fixture>`
  and `chromapm install: wrote the folders list <fixture>/.chromapm/environment.list`.
  A stand-in `pnpm` on `PATH`,
  labelled a stand-in and not the real program,
  recorded one call in that folder with `install --offline --frozen-lockfile`,
  and rewrote the link to point inside the fixture.
  After the detached worker ended,
  `<data>/monochromatic-dev/chromapm/fetches` was empty:
  the worker removes its record,
  log and lock only when every item is done
  (`fetch_worker.rs:245-267`).
  The install also wrote an installed-folder entry,
  the allowed-list copy,
  the store marker and the in-folder list
  (`the_install_verb.rs:323-380`).
  When links already point inside the folder,
  `a_link_leaves_the_folder` is false
  and no worker starts (`background_package_relink.rs:153-210`).
- The relink of a copied folder:
  the same run's worker called `relink_the_copied_packages`
  (`fetch_worker.rs:216-241`),
  which asks the repair library for pnpm
  (`background_package_relink.rs:229-240`) when the folder has `pnpm-lock.yaml`,
  `node_modules` and pnpm on `PATH`
  (`package/fix-packages-after-copying-a-folder/core-rust/src/`
  `repairing_installed_packages/package_repair_pnpm.rs:237-280`).
  The check that queues it reads only the root `node_modules` for links that leave the folder
  (`background_package_relink.rs:153-186`).
  The build task starts immediately and does not wait for this worker.
- `install --same-allowance-as`:
  `chromapm install --frozen-lockfile --folder <fixture> --same-allowance-as <source>`,
  where the source was already allowed,
  exited 0 and wrote `<state>/monochromatic-dev/allowed-lists/<physical fixture path>/list`
  and `same-allowance-as` holding the source's physical path.
  It also wrote the fixture's installed-folder entry.
  It refuses a donor whose own list is not allowed
  (`the_borrowed_allowance_of_a_folder.rs:259-280`),
  and writes the record with mode 0600 (`the_borrowed_allowance_of_a_folder.rs:310-325`).
- What a short-lived folder leaves and who takes it away:
  the install writes an entry at `<data>/monochromatic-dev/chromapm/installed-folders/<physical path>.json`
  holding its folder,
  parent device,
  parent inode and lock tools
  (`installed_folders.rs:405-417`),
  the allowed copy and optional `same-allowance-as` record under the state home,
  and the store marker `<data>/monochromatic-dev/toolchain/an-install-finished`
  (`the_marker_an_install_leaves.rs:102-146`).
  The in-folder files it writes go with the folder when `BuildFolder` removes it
  (`built_files_in_conflict_folder.rs:89-96`).
  A relink record stays only when its worker did not finish
  (`fetch_worker.rs:134-150,245-267`).
  After I removed a fixture folder without `forget`,
  another install in the source left both its entry and its allowance files in place.
  `chromapm forget <fixture>` after the folder was gone exited 0,
  printed `chromapm forget: forgot <fixture>; removed its allowance`,
  and removed the entry and both allowance files
  (`the_forget_verb.rs:93-118`,
  `installed_folders.rs:434-449`,
  `the_lists_a_person_allowed.rs:339-412`).
  Without `forget`,
  a later prune with `evidence_of(..., true)` removes only a provably deleted entry
  (`installed_folders/the_entries_it_reads.rs:502-527`,
  `installed_folders/the_entry_provably_deleted.rs:48-91`,
  `prune_cargo/the_prune_itself.rs:325-326`),
  and the marker goes only when a cleanup pass removes it
  (`the_marker_an_install_leaves.rs:164-185`).

##### Ways to get the links

##### Way 1: no change, because the folder is no package folder of a person

- Stores and changes:
  nothing outside the build folder.
  The wrapper keeps `copy_node_modules` and chromapm gains no verb.
  The build folder is a short-lived scratch checkout with no person running installs in it,
  so chromapm keeps no record or allowance for it.
- Gives up:
  the owner's binding sentence "The wrapper should have no knowledge of any pm other than chromapm",
  and part 12's result that `copy_node_modules` is gone.
  The wrapper keeps the `.cache` and `.monochromatic` names and the link rewrite.
- Cost in a merge:
  with one conflicted built file and with ten alike,
  this adds 0 process starts and copies the measured 1,313 links and 175 files
  (the folder is made once per merge).
- Absent or old chromapm:
  works unchanged,
  because no chromapm command is called.

##### Way 2: a new small verb of chromapm, `package-links`

- Stores and changes:
  chromapm gains one folder verb that writes only inside its destination:
  `chromapm package-links --folder <destination> --from <source> --leave-out <relative>`.
  It needs no plan or lock,
  reads no Git and writes no record,
  no allowed list,
  no marker and no fetch record,
  so a short-lived folder leaves nothing in the account's state.
  It copies the same dependency roots the wrapper copies now,
  rewrites links inside the source to the destination tree,
  keeps store links pointing at the store,
  copies regular files with their modes,
  and skips its leave-out rules plus the repeatable `--leave-out` paths.
  The wrapper passes only its own run-record path `node_modules/.monochromatic`.
- Gives up:
  still copies the same 1,313 links and 175 files per merge,
  still needs a new chromapm release before the wrapper drops its copy,
  and a merge whose chromapm is absent or old cannot rebuild its built-file conflict.
- Cost in a merge:
  with one conflicted built file and with ten alike,
  this adds 1 chromapm process start and copies the measured 1,313 links and 175 files
  (one build folder per merge).
  If the verb itself applies the package leave-out rules,
  no separate `leaves-out` start is needed.
- Absent or old chromapm:
  the wrapper prints one line naming chromapm and the verb,
  returns a failed rebuild before starting the task,
  parks the merge on its ordinary conflict path,
  removes the build folder,
  and leaves the main checkout unchanged.

##### Way 3: ask for a way to build without copying links at all

- Stores and changes:
  nothing in the wrapper or chromapm yet.
  The build task or its package manager would gain a supported way
  to resolve dependencies from the main checkout's store or dependency folder
  without writing `node_modules` in the build folder.
  This needs a change outside part 12's two programs and a proof
  that workspace packages still resolve to the build folder's merged source.
- Gives up:
  the current working rebuild when the build task has no such way,
  the one-to-two-hour build this part plans,
  and any guarantee that a path-based answer does not read the main checkout's packages.
  It creates no account state and copies no links.
- Cost in a merge:
  with one conflicted built file and with ten alike,
  this adds 0 process starts and 0 copied links and files.
- Absent or old chromapm:
  no change,
  because no chromapm command is involved;
  the new build-tool capability decides whether a rebuild can run.

##### Way 4: use the existing `install --background --same-allowance-as` in the build folder

- Stores and changes:
  the wrapper still copies the links,
  then calls the existing install,
  which writes the installed-folder entry,
  allowed list,
  borrowed record,
  in-folder list and store marker,
  and starts a detached worker and pnpm when a root link leaves the folder.
  The wrapper must remember to call `forget` after deleting the folder,
  and a worker still running when the folder goes can leave a failed fetch record.
- Gives up:
  `copy_node_modules` stays in the wrapper,
  the short-lived folder writes records into the person's account state,
  and the relink runs in the background while the task starts at once on the copied links.
  The relink check reads only the root `node_modules`,
  not package-level links.
- Cost in a merge:
  with one conflicted built file and with ten alike,
  this adds 1 install start,
  plus 1 worker start and 1 pnpm start when a relink is queued,
  and copies the measured 1,313 links and 175 files.
- Absent or old chromapm:
  an absent chromapm leaves the wrapper's copied links but adds no records or relink;
  an old chromapm without `--folder`,
  `--background` or `--same-allowance-as` refuses the command,
  so the folder gets no record and no relink.

##### Ranking

Ranking:
Way 2 > Way 3 > Way 1 > Way 4.

- Way 2 over Way 3:
  Way 2 is buildable now as one small folder verb and keeps the current dependency layout;
  Way 3 has no known mechanism and needs an external build-tool change,
  so it cannot land part 12's result in an hour or two.
- Way 3 over Way 1:
  Way 3 keeps the wrapper free of package-manager knowledge and copies no links;
  Way 1 works today but keeps `copy_node_modules` in the wrapper,
  against the owner's sentence and part 12's result.
- Way 1 over Way 4:
  Way 1 writes no account state and works with any chromapm;
  Way 4 still keeps the wrapper copy,
  writes per-folder records for a scratch folder,
  needs `forget`,
  and races the task with a background relink.

##### What one person builds for Way 2

1. Add the `package-links` subcommand to chromapm's grammar next to `leaves-out` in
   `package/chromapm/cli/src/toolchain/verb_grammar_of_questions_other_programs_ask.rs`,
   with required `--folder <FOLDER>` and `--from <SOURCE>`
   and repeatable `--leave-out <RELATIVE>`.
   Dispatch it with the other folder questions in `package/chromapm/cli/src/toolchain/commands.rs:159-160`,
   so it reads no plan or lock and resolves no checkout scope.
   Reject a missing destination or source and a leave-out path that climbs out,
   with one `chromapm package-links: <reason>` line on standard error and exit 1.
2. Implement its tree copy by moving the logic in
   `built_files_in_conflict_folder.rs:99-268` into a new chromapm module,
   keeping the same source roots,
   skip rules,
   link rewrite and file copy,
   and using chromapm's cache names from `package/chromapm/cli/src/toolchain/leaves_out/shared.rs:23,158-166`
   instead of spelling any package-manager name in the wrapper.
   It writes only inside `--folder`,
   calls no Git,
   opens no connection,
   and prints nothing on success.
3. In the wrapper's `materialize_build_folder`
   (`built_files_in_conflict_folder.rs:298-361`),
   replace the `copy_node_modules` call with one run of `chromapm package-links`,
   finding and bounding the program the way `leaves-out` already does
   (`worktree_copy_chromapm_question.rs:99-145`).
   Pass `--folder <build folder> --from <main checkout>`
   and `--leave-out node_modules/.monochromatic`.
   On success continue as today;
   on a missing,
   old or failing chromapm print one line and return an error from `materialize_build_folder`,
   so `resolve_built_file_conflicts` returns `Failed` and the merge takes its ordinary conflict path.
4. Delete `copy_node_modules`,
   `copy_dependencies`,
   `copy_one_link`,
   `link_destination` and `skipped_dependency_name` from the wrapper
   (`built_files_in_conflict_folder.rs:99-268`),
   update its tests (`built_files_in_conflict_folder_tests.rs:70-137`) to call chromapm's verb or a stand-in chromapm,
   and add a proof that a conflict fixture builds its file with links from chromapm
   and that `rg 'copy_node_modules' package/git-policy/cli/src` finds nothing.

##### What is done

**Written by Claude**,
on 2027-01-01T13:15:00-05:00,
unapproved and non-final.
The owner's answer of 2026-12-31 at 13:28,
"Build it like this (Recommended)",
accepted Way 2.
This revision of the chromapm half is Claude's and has no owner acceptance of its own.

- The verb `chromapm package-links --folder <destination> --from <source> [--leave-out <relative>]...`
  exists in `package/chromapm/cli` on branch
  `feat/chromapm-cli-package-links-gives-a-folder-the-links-of-another`
  in commits `a0ccb719d2e` to `39e19281ab2`.
  Its code is in `package/chromapm/cli/src/toolchain/package_links.rs`,
  `package/chromapm/cli/src/toolchain/package_links/the_package_folders.rs`,
  `package/chromapm/cli/src/toolchain/package_links/the_copy_of_dependency_trees.rs`
  and `package/chromapm/cli/src/toolchain/commands/the_package_links_verb.rs`.
  The package folder question is `WorkspaceCatalog::directory_reach` in
  `package/catalog-specifier/core-rust/src/workspace/the_reach.rs`,
  with compiled prefixes in `package/catalog-specifier/core-rust/src/workspace/the_patterns.rs`.
- Its controls are `package/chromapm/cli/tests/package_links.rs` with its module files.
  They were red on commit `a0ccb719d2e` before the verb existed:
  every control failed with `unrecognized subcommand 'package-links'`.
  On commit `0d9e7bd3903` the new controls were red:
  15 tests ran,
  13 passed and 2 failed.
  The failure control reported `nothing was left` missing and listed every entry;
  the unreachable folder control saw 430 strace lines against 170.
  They passed on commit `210c41cf3e0`:
  15 tests ran,
  15 passed.
  The controls show:
  inside links rewritten to the destination tree,
  outside links keeping their target,
  a dangling link keeping its text on one line,
  file modes kept,
  the cache list shared with `leaves-out` and every `--leave-out`,
  package folders read from `pnpm-workspace.yaml` at any depth,
  only folders a positive pattern can reach opened,
  `**` opening below its fixed beginning and negated patterns opening nothing,
  a source with 20 unreachable folders adding no strace line,
  refusals for a destination equal to or inside the source,
  a missing folder,
  a climbing leave-out and a destination holding `node_modules`,
  no write through a link leaving the destination,
  a failure halfway removing the folders it filled and saying nothing was left,
  the whole account folder unchanged,
  no program started and no connection opened under `strace`,
  the help naming the verb in two lines,
  and twice as many packages giving twice the entries and calls and no more.
- The cache rule is shared:
  `package/chromapm/cli/src/toolchain/leaves_out/shared.rs` exposes
  `matches_cache_rule` as `pub(crate)`,
  and `package/chromapm/cli/src/toolchain/leaves_out.rs` re-exports it.
- For this repository today's fixed `package/*/*` matched 248 package `node_modules` folders.
  `pnpm-workspace.yaml` lines 535 and 539 also name `package/ssg/aquati.cat/fastly-serve`,
  which has a `node_modules` folder,
  so the result differs at that one folder,
  which the old copy missed.
  Root `node_modules` is copied as before.
  Measured with `find package -name node_modules -type d` and `pnpm-workspace.yaml:535,539`.
- `package/wg/cli-quicker-exempt/src/update_entry_points_source_tests.rs`
  lists `package-links` among the offline verbs,
  and `package/chromapm/cli/README.md` documents the verb and its exit code.
- On commit `39e19281ab2` on one rented Beam machine as the normal user (prefix `lk-final2`),
  `cargo fmt --check` and
  `cargo clippy --all-targets --all-features -- -D warnings` answered 0
  for both `package/chromapm/cli` and `package/catalog-specifier/core-rust`.
  The whole chromapm suite ran 1836 tests:
  1832 passed,
  4 failed and 7 skipped.
  The 4 failures are in `init_puts_its_hook_into_every_shell`
  and also failed on base commit `4a651d27336` on the same image;
  their message is
  `chromapm: /root/mvm-run-commit/repository: no allowed folders list applies here`.
  The catalog-specifier suite ran 37 tests:
  37 passed.
  The wg update-entry-point tests ran 20 tests:
  20 passed,
  and `cargo fmt --check` there answered 0.
- `monochromatic-lint` over the changed files had 0 errors.
  `quick-checks-before-main.ts` passed every check it chose,
  and `pants --no-pantsd export-codegen //:check.files` answered 0
  with `check: every committed generated file is up to date`.

What is open:

- The Git program is not changed in this branch:
  `package/git-policy/cli/src/merging_without_touching_your_files/`
  `reading_the_checkout_where_a_merge_or_pull_would_write/built_files_in_conflict_folder.rs`
  still calls `copy_node_modules`,
  and that replacement and its deletion are the next task.
- The installed wrapper `0.6.1-alpha.154` was not run here with this chromapm;
  the flow it calls (`chromapm install --frozen-lockfile`) is unchanged
  and its tests passed in the suite above.

##### Part 12 done

**Written by Claude**,
unapproved and non-final,
on 2027-01-01T14:25:07-05:00:
the wrapper's merge build folder now runs `chromapm package-links`
with the build folder and the main checkout,
from `materialize_build_folder` in `built_files_in_conflict_folder.rs`,
under the same time,
memory and process bounds as the built-file task,
with the command output captured unless it failed.
`copy_node_modules` and its `copy_dependencies`,
`copy_one_link`,
`link_destination` and `skipped_dependency_name` are gone.
A missing,
old or failing chromapm leaves the build folder as it is,
so a task that needs no package still builds its file quietly,
while a task that needs a package fails and its failure line names chromapm's reason beside the task's,
which parks the merge on its ordinary conflict path.
The controls that guarded the copy stand now in chromapm's own tests:
links rewritten and kept and file modes in
`package/chromapm/cli/tests/package_links/a_tree_of_links_and_files.rs`,
and caches and the `node_modules/.monochromatic` leave-out in
`package/chromapm/cli/tests/package_links/leave_outs_and_refusals.rs`.
The new wrapper controls in
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_built_files_in_conflict_tests.rs`
were red on the tested base and green after the change on a rented machine,
with `tests` over the touched modules and `checking_the_source_tree_against_the_rules`,
`FMT 0` and `TESTS 0`.
A test with the real built chromapm was added to
`package/chromapm/cli/tests/package_links/a_tree_of_links_and_files.rs`;
the compile,
`siblings` and `container-tests` calls ran green on rented machines,
and the chromapm package test was not run.

##### Does the choice need the owner

No question is needed to build Way 2.
The owner's words already rule out Way 1 and Way 4,
because both keep package-manager knowledge in the wrapper,
and the same words allow chromapm to do more than it does now.
"chromapm should not know worktrees" fixes its arguments as folders,
with no worktree word or Git call.
Part 12's result already asks chromapm for links and leave-outs,
so Way 2 is the settled direction;
Way 3 remains a later saving that needs its own mechanism.

Parts 1,
2,
3,
4,
9,
10 and 11 can start together.
Parts 5,
6,
7,
8 and 12 become startable as their dependencies land.

## 7. What is not known

- The time of `chromapm install --frozen-lockfile` with an empty data folder today
  was not measured on this computer beyond issue 7386's statement that it downloads every tool.
- The time of the new commands is not measured:
  no code exists.
  The start cost is known,
  the reading and linking cost is not.
- The cost of the tracked-paths file is not measured.
- The exact error clap prints for an old chromapm given the new options was not run.
- The no-progress bound that ends a stalled download is not sized or measured.
- How a shell's already installed hook is upgraded after a chromapm release was not checked.
- No Rust test or container check was run,
  because no code changed.

## What this plan replaces

- `doc/planning/cli-git-worktree-add-package-repair.md`
  for the pnpm relink,
  toolchain install and Cargo prewarm design now owned by chromapm's folder repair.
- `doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md`
  for which package steps run in the add and which in the service.
- The package-manager parts of `doc/planning/cli-git-main-worktree-ignored-copy.md`:
  the cache names and the leave-out list of a copy.
- The package-manager repair parts of `package/git-policy/cli/src/the_background_commit_helper/`
  `repairs_the_service_runs_for_a_new_worktree/`,
  as listed in section 1.
- The previous "Install online during the add" choice cited in `package_repair_toolchain.rs:18-21`.
  This plan replaces its online blocking behavior with reuse first and background fetching.
