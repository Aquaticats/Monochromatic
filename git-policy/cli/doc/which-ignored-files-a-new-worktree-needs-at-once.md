# Which ignored files a new worktree needs at once, and which can wait

**Written by Claude**.
Unapproved and non-final.
Done and checked:
read the source of `package/git-policy/cli` and of `package/fix-packages-after-copying-a-folder/core-rust` on `main`,
read the repository's own records and the add timing log,
and took cheap directory and file readings in the main checkout.
Changed in commits `80e24b59825` and after:
on the Git checkout and reflink routes a directory named `target` beside a `Cargo.toml` is no longer copied,
a `target` folder with no Cargo manifest beside it and a `target` symlink are still copied,
and for both Cargo layouts an absent build directory is filled from the source by the commit service instead of the add copying it.
The filling of build folders below `~/.cargo/build` is unchanged.
On a rented Beam machine `cargo check --locked --all-targets`,
`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` passed,
and the focused controls passed:
`worktree_copy_prune::tests::a_file_by_file_copy_leaves_out_cargo_build_folders_and_keeps_other_target_folders`,
`the_cargo_repair_of_a_worktree_tests::an_absent_in_tree_state_is_filled_from_the_source`,
`package_repair::an_add_copies_no_cargo_build_folder_and_keeps_another_target_folder` (which now covers both layouts,
`FillFromTheSource` in the end,
and a build started at once),
and `package_repair::a_build_started_at_once_is_correct_and_the_add_starts_no_clean`.
The library modules `worktree_copy_prune`,
`worktree_copy_selection`,
`worktree_copy_manifest`,
`worktree_copy_compare`,
`worktree_copy_settling` and `the_cargo_repair_of_a_worktree_tests` ran 92 tests:
91 passed and one pre-existing environment failure,
`listing_outside_a_repository_fails_with_cause`,
did not;
the source-rules and placement controls ran 311 and 4 tests and passed.
With the leave-out temporarily reverted in a commit of this branch,
the two package-repair binary controls above failed,
and the leave-out was restored in the next commit.
Open:
the throwaway-repository read/write count probe on a rented machine was not run;
the package linter reports pre-existing `rust/max-lines` and file-order findings outside the touched files and could not run `rust/avoidable-closure` because `cargo-dylint` is not installed there;
the Windows and macOS targets were not checked;
no grouping of ignored files into "at once" and "later" is built yet;
the items missing for a background service are listed in Answer 4;
the owner's decision of 2026-12-24 keeps the filling of build folders and filtering it.

## Answer 1: the routes of an add, what brings ignored files, and what the person waits for

The wrapper has two ways into an add.
First the managed ZFS clone route is offered (`add_route_run.rs`).
When that route declines,
the ordinary path runs the ladder,
whose rungs are a btrfs snapshot,
a reflink clone,
or Git's own checkout (`worktree_ladder_run_choose.rs`).
In every route the whole work runs inside the `git worktree add` command,
so the person waits unless a step is handed to the commit service.

### The ZFS clone route

The steps,
in order,
are the record's own names
(`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run.rs`):

1. `zfsPreflight` (`add_route_run.rs:204`).
2. `zfsRegistration` (`add_route_run.rs:372`),
   Git registers the worktree with `--no-checkout`.
3. `zfsSnapshot` (`add_proof_attempts.rs:109`),
   the capture and the ZFS snapshot.
4. `zfsClone` (`add_proof_attempts.rs:110`,
   body `add_route_steps.rs:63`).
5. `zfsMount` (`add_proof_attempts.rs:111`,
   body `add_route_steps.rs:247`).
6. `zfsFill` (`add_proof_attempts.rs:124`,
   body `add_route_steps.rs:330`),
   with nested `zfsReadCapture`,
   `zfsProof`,
   `zfsLeaveOuts`,
   `zfsPrivateIndex`,
   `zfsRestore`,
   `zfsConversions`,
   `zfsCheckWrites` and `zfsExchange`.
7. `zfsFinish` (`add_route_run.rs:390`,
   body `add_route_run_end.rs:62`),
   package repair,
   watch check and the binding record.

Ignored files on this route come with the clone itself.
The clone is a copy-on-write clone of the whole checkout dataset,
so tracked and ignored files are all present as soon as the clone is mounted.
Then `zfsLeaveOuts` sets aside caches,
run records,
stage containers,
wrapper trashes and other checkouts into the clone's trash
(`add_fill.rs:216`,
`worktree_trash.rs:361`,
`worktree_trash_leave_out_walk.rs:400`).
The trash is handed to the service after the command returns
(`worktree_trash_hand_over.rs`).
`zfsRestore` and `zfsConversions` only rewrite tracked paths Git must write.
`zfsFinish` then runs the package repair before the add answers:
it moves in-tree Cargo build state aside,
relinks pnpm and toolchain state,
asks Cargo about each workspace,
and queues the external `~/.cargo/build` filling.
The external build folders are not in the dataset,
so they never come with the clone.

The person waits for all seven steps.
In the add record of 2026-12-25T07:28:04.831Z (`0.6.1-alpha.143`) the total was 199,997 ms,
of which `zfsFinish` was 63,621 ms,
`git ls-files` 39,845 ms,
`zfsLeaveOuts` 32,216 ms and `git checkout-index` 24,440 ms.
The only things that leave the command are:
the trash,
which is a queued `trash` item;
the Cargo filling,
which is a queued `prewarm` item and is not waited for;
and the pnpm and toolchain relink,
which is handed over if the service claims its record within `HAND_OVER_GREETING_WAIT` (2 s,
`longest_waits.rs:107`),
and run inline otherwise.
In the last 25 ZFS add records every `relinkHandOver` is about 2,000 ms and
`repairPnpm` and `repairToolchain` are recorded as work of the add,
so those adds ran the relink inline.
That reading rests on the record and on `package_repair_relink_here.rs:303`.

Why a ZFS add becomes an ordinary add in the first place:
the account companion gets `COMPANION_DEADLINE`,
100 ms (`companion_deadline.rs`),
and a late answer produces the line at `companion_lines.rs:227` naming `THE_FALLBACK_ROUTE`,
"the reflink or ordinary Git route" (`companion_lines.rs:36`).

### The snapshot rung (btrfs subvolume)

This rung does not run on this checkout's ZFS dataset;
it requires a btrfs subvolume source (`worktree_snapshot_source_cheap_refusals.rs`).
Its ignored files arrive with the snapshot:
`take_snapshot` (`worktree_snapshot.rs:162`) snapshots the whole subvolume at a stage name,
and the snapshot replaces the destination that Git registered with `--no-checkout`
(`worktree_ladder_finish_snapshot.rs`).
The lifecycle's own ignored copy is skipped for that destination because
`LadderResult::carried` names it (`worktree_ladder_run.rs`).
It still runs the package repair inline.
The person waits for the snapshot,
the swap and the repair;
the snapshot's trash is queued to the service.

### The reflink rung (the clone rung)

The clone rung is the "reflink" route of the fallback line.
It is offered when the filesystem can share blocks,
the pool's block cloning is on,
and both sides are in one clone domain (`worktree_snapshot_source_cheap_refusals.rs:155`).
Git registers with `--no-checkout` (`worktree_ladder_run.rs:367`).
`clone_one_entry` (`worktree_clone_entry.rs:298`) clones only the tracked index entries,
one `FICLONE` per entry,
so no ignored file comes with it.
The ignored files then arrive in `copyIgnored`,
the ignored-state copy,
after Git returned:
select,
stage,
journal,
install.
The person waits for the tracked clones,
the copy and the repair.

### Git's own checkout route

This route forwards the person's own `git worktree add` (`GitStep::Person`).
Git writes the tracked files only,
then `copyIgnored` runs the ignored-state copy,
then the package repair runs.
The person waits for Git,
the copy and the repair.
The record of 2026-12-25T03:46:03.212Z shows `gitAdd` 13,052 ms
and `copyIgnored` 524,250 ms of 552,084 ms.
The record of 2026-12-25T01:32:18.371Z,
on the `plain` route,
shows `gitAdd` 31,816 ms and `copyIgnored` 454,321 ms of 506,137 ms.
Issue 7309 reports one add that reached "copying the ignored files" after 125 s
and was still there at 2,695 s under load average 110 to 190.
A check of the add timing log found only those two records with `copyIgnored`,
so the 45-minute report is the documented issue report,
not a line of this log.

## Answer 2: the ignored kinds, their size, their first command, and where the copy is made

The complete sizes below are the repository's own measurement of the main checkout's ignored state on 2026-11-02
(`doc/planning/cli-git-main-worktree-ignored-copy.md`,
"What the ignored set holds").
The checkout has changed since,
so the cheap readings of 2026-12-25 are given beside them.
No whole tree was walked for this page.

The rules that choose what is copied are `worktree_copy_prune.rs:357` and `worktree_copy_selection.rs:263`.
Caches,
run records,
stage containers,
wrapper trash and other checkouts are never copied.
The copy place named for each group is the place on the routes that actually copy it:
the ZFS clone route brings every in-checkout group with the clone step (`add_route_steps.rs:63`);
the reflink and Git routes bring it through `copyIgnored`
(`worktree_copy_creation_settlement.rs:282`,
`worktree_copy_synchronize_after_git.rs:73`,
`worktree_copy_synchronize.rs:170`).

### Installed dependencies and their links

- Size:
  221 `node_modules` trees,
  321,179 entries,
  about 6,211 MiB apparent on 2026-11-02
  (root 175,713 entries and 3,747 MiB;
  220 per-package trees 145,466 entries and 2,464 MiB).
  Cheap reading on 2026-12-25:
  247 per-package `node_modules` directories,
  root `node_modules` has 15 entries,
  most of them symlinks into `~/.local/share/pnpm/store/v11/links/...`,
  and `node_modules/.pnpm` has one entry.
- First command that needs it:
  any Node or pnpm task in the worktree,
  for example `mise run //package/git-policy/cli:test:unit` in the 2026-11-02 probe,
  or a `pants` TypeScript check in today's workflow.
- When the command comes before the file:
  with nothing copied,
  the 2026-11-02 probe failed with `ERR_MODULE_NOT_FOUND`.
  With copied links that were not relinked for the new path,
  pnpm's links are dead or resolve through a parent `node_modules`
  into the source checkout's packages (`package_repair_pnpm.rs`).
- Where the copy is made:
  Git routes:
  `read_ignored_roots` lists the roots (`worktree_copy_selection.rs:263`),
  `stage_ignored_snapshot_for` (`worktree_copy_stage.rs:162`) stages them through
  `copy_file_exclusive` (`worktree_copy_stage_file_copying.rs:129`,
  `FICLONE` at `:87`),
  and `install_snapshot` (`worktree_copy_install.rs:387`) installs them.
  ZFS route:
  `step_clone` (`add_route_steps.rs:63`) through `clone_the_origin` (`add_zfs.rs:236`).
  Snapshot rung:
  `take_snapshot` (`worktree_snapshot.rs:162`).

### Cargo build trees inside the checkout

`package/*/*/target`,
including `debug`,
`release`,
`dylint` and `verification`:

- Size:
  37 trees,
  290,547 entries,
  63,270 MiB apparent on 2026-11-02.
  Inside them `debug/incremental` was 19,769 MiB,
  `debug/deps` 13,968 MiB,
  `debug/build` 11,016 MiB,
  `verification` 6,007 MiB,
  `release/deps` 5,375 MiB,
  `dylint` 4,269 MiB and `zig-global-cache` 379 MiB.
  Cheap reading on 2026-12-25:
  73 package `target` directories exist.
- First command that needs it:
  the first `cargo build`,
  `cargo check`,
  `cargo nextest` or `pants` Rust test in a package.
- When the command comes before the file:
  if the build directory is absent,
  Cargo compiles everything itself,
  which is correct and slower (measured 2026-11-12).
  If a build directory copied from another checkout is left in place,
  Cargo trusts its fingerprints and a build can answer `Finished` without compiling,
  with a binary that names the source's `CARGO_MANIFEST_DIR` (measured 2026-11-12,
  `doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md`).
  The add therefore moves the worktree's own copied build state aside in one rename before
  it answers (`BuildStatePlan::MovedAside`,
  `package_repair_cargo_build_state_plan.rs:115`).
- Where the copy is made:
  the same three routes as installed dependencies.
  `worktree_copy_prune.rs` leaves out `incremental` and `zig-global-cache` under a target
  and `target/verification`.
  On the Git checkout and reflink routes,
  `Prune::CopyMainCheckout` and `Prune::CopyIgnored` also leave out a directory named `target` beside a `Cargo.toml`
  (`skips_cargo_build_folder`);
  the ZFS clone still carries its `target`,
  and a `target` folder with no `Cargo.toml` beside it or a `target` symlink is still copied.
  Otherwise the package repair moves a copied in-tree `target` aside (`BuildStatePlan::MovedAside`) and the service fills it back,
  or with Cargo's build directory outside the worktree the source's build folder fills it (`BuildStatePlan::FillFromTheSource`).
  Since the copy no longer carries `target`,
  the repair plans `FillFromTheSource` for an absent in-tree build directory too,
  so the service still reuses dependency builds.

### Host Cargo build directories below `~/.cargo/build`

One directory per workspace path,
outside the checkout:
`~/.cargo/build/<two hex>/<fourteen hex>` (`doc/decision/cargo-build-dir-host-cache.md`).

- Size:
  on 2026-12-24 a filling of all workspaces cloned 1,967,003 blocks of 32 KiB,
  about 64.5 GB (60 GiB).
  The largest workspace,
  `package/git-policy/cli.container-tests`,
  had 1,821,483 blocks before filtering;
  one filtered filling asked 20,767 blocks (about 680 MB) in 13.1 s.
  Across all workspaces the filtered filling keeps 47,392 blocks,
  about 1.55 GB.
  Source:
  `doc/decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md`
  and `doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md`.
- First command that needs it:
  the first Cargo build or test in a workspace of the worktree.
- When the command comes before the file:
  Cargo finds no build directory and compiles its dependencies too,
  which is correct
  and slower;
  for the largest workspace 215 s with an empty folder against 76 s filled,
  measured 2026-12-24 with `cargo test --no-run --jobs 8`.
  A build that arrives first keeps its own directory;
  the filling drops its staging copy then (`package_repair_prewarm_job.rs`),
  today without a line saying so.
- Where the copy is made:
  `hand_the_filling_over` (`package_repair_cargo_hand_over.rs:74`) queues a `prewarm` item;
  the service's `prewarm_awaiting_with` (`package_repair_prewarm_job.rs:237`) calls
  `fill_one` (`package_repair_prewarm_job_filling.rs:322`),
  and `what_the_clone_leaves_out` (`package_repair_prewarm_job_what_the_clone_leaves_out.rs:242`)
  filters incremental state and local package folders before the clone
  (`leaves_out` at `:135`).

### Build outputs and generated files

`dist/`,
`build/`,
`output/`,
`jniLibs/` and generated `src/*.js`:

- Size:
  2026-11-02:
  `dist/` had 202 trees,
  4,960 entries,
  601 MiB;
  `build/` 4 trees,
  931 MiB;
  `package/vm-builder/cli/output` 3,783 MiB in 5 entries.
  Cheap reading on 2026-12-25:
  201 package `dist` directories exist;
  the root `dist` holds only an empty `codegen`.
- First command that needs it:
  a task that reads a built or generated file,
  such as a built-artifact test or a site build.
- When the command comes before the file:
  a task that reads it fails or rebuilds it;
  a build that regenerates it overwrites nothing else.
- Where the copy is made:
  kept by the prune rule and copied by the same places as installed dependencies.

### Root `.cache` tool launchers and generated tool inputs

The repository root's `.cache` only;
a nested `.cache` is a cache:

- Size:
  1,248 entries,
  42 MiB on 2026-11-02.
  Cheap reading on 2026-12-25:
  31 top entries,
  160 launcher symlinks under `.cache/chromapm-bin`,
  and two archives `the-rounds-kept-reports-and-the-readers-folders-at-the-handover-2026-12-09.tar.zst`
  (1,383,271,079 bytes) and `the-coordinating-sessions-scratch-at-the-handover-2026-12-09.tar.zst`
  (521,404,403 bytes),
  about 1.9 GB together.
- First command that needs it:
  any command whose tool is reached through `.cache/chromapm-bin`,
  `.cache/chromapm-launchers` or `toolchain.env.json`,
  including a `pants` task.
- When the command comes before the file:
  a launcher is missing,
  or a copied launcher record still names the source checkout's `chromapm.lock.json`,
  so the worktree runs the source's tool versions
  (`package_repair_toolchain.rs`).
  The relink rebuilds the records with `chromapm install --frozen-lockfile`;
  that step was 32,652 ms of work in the 07:28 ZFS add record.
- Where the copy is made:
  kept by the prune rule (`nested_cache` is false only at index 0,
  `worktree_copy_prune.rs:357`) and copied by the same places as installed dependencies.
  The launchers are rebuilt by `repair_toolchain_awaiting`
  (`package_repair_toolchain_install.rs:570`).

### Local settings, secrets and agent state

`.env.local.json`,
`*.local.*`,
`.claude/settings.local.json`,
`.idea`,
`.vscode`,
`.serena/memories`,
`.terraform`,
fuzz `corpus/`:

- Size:
  191 ignored files,
  244 MiB on 2026-11-02.
  Cheap readings on 2026-12-25:
  `.env.local.json` 9,515 bytes,
  `.claude/settings.local.json` 8,322 bytes,
  `forbidden-strings.append.local.txt` 8,350 bytes,
  `.browserslistrc.resolved.local.json` 364 bytes.
  Each is confirmed ignored by `git check-ignore -v`.
  `monochromatic-git-policy-cli.config.jsonc` is tracked,
  not ignored.
- First command that needs it:
  the linter that reads `forbidden-strings.append.local.txt`,
  a session that reads `.claude/settings.local.json`,
  or a script that reads `.env.local.json`.
- When the command comes before the file:
  the tool fails or runs with defaults and misses the owner's local rules or keys.
- Where the copy is made:
  no prune name matches them,
  so the copy carries them
  (same places as installed dependencies);
  the ZFS clone carries them in `step_clone`.

### Caches

`node_modules/.pnpm-store`,
the root `.pnpm-store`,
`.gradle`,
`.kotlin`,
`.zig-cache`,
every nested `.cache`,
and `incremental` or `zig-global-cache` below a `target`:

- Size:
  2026-11-02:
  `node_modules/.pnpm-store` 999 MiB,
  root `.pnpm-store` 991 MiB,
  nested `.cache` 228 trees about 58 MiB,
  `incremental` 19,769 MiB and `zig-global-cache` 379 MiB inside the target trees.
- First command that needs it:
  none;
  the tool that wrote a cache rebuilds it on demand.
- When the command comes before the file:
  nothing fails;
  the tool rebuilds the cache.
- Where the copy is made:
  never copied.
  Left out by `skips_path` (`worktree_copy_prune.rs:357`,
  `CACHE_NAMES` and `TARGET_CACHE_NAMES`);
  on the ZFS route set aside to the trash by `zfsLeaveOuts`.

### Run records and logs

`node_modules/**/.monochromatic`,
`target/verification`,
`mutants.out`,
`mutants.out.old`,
`playwright-report`,
`test-results`,
`.serena/cache`:

- Size:
  2026-11-02:
  `node_modules/.monochromatic` 1,012 MiB at the root and 2,458 MiB across per-package trees,
  `target/verification` 6,007 MiB.
  56 entries were unreadable root-owned log files.
- First command that needs it:
  none.
- When the command comes before the file:
  nothing is lost;
  later runs write new records.
- Where the copy is made:
  never copied (`RUN_RECORD_NAMES` and the record rule in `worktree_copy_prune.rs:357`);
  set aside to the trash on the ZFS route.

### Other checkouts, stage containers and wrapper trash

Registered worktrees and any directory holding `.git`,
`.cli-git-worktree-copy-*` stages,
and `.claude/cli-git-trash/<wrapper trash>`:

- Size:
  2026-11-02:
  139 nested worktrees,
  about 3.1 million entries and 160 GiB apparent.
  Cheap reading on 2026-12-25:
  116 directories under `.claude/worktrees`.
- First command that needs it:
  none;
  a new worktree must never carry another checkout's state.
- When the command comes before the file:
  not applicable;
  copying one would make the new worktree a second claimant of the other checkout's Git administration
  (`worktree_copy_prune.rs`,
  `worktree_copy_stage_left_out_paths.rs`).
- Where the copy is made:
  never copied (excluded by `source_exclusions`,
  `worktree_copy_stage_left_out_paths.rs`,
  by `skips_path` and `skips_checkout`,
  `worktree_copy_prune.rs`;
  on the ZFS route set aside by `zfsLeaveOuts`).

## Answer 3: which cannot wait, which can, and which need a wait or a word

Cannot wait,
because the worktree is not usable without them:

- Installed dependencies and their links.
  A first Node or pnpm command fails with `ERR_MODULE_NOT_FOUND`,
  or resolves into the source checkout through links made for another path.
  The pnpm relink has the same reason.
- Local settings,
  secrets and agent state.
  They are tiny,
  and the tools that read them fail or silently use defaults without them.
- Root `.cache` launchers and their records.
  A command started through a copied launcher runs the source checkout's tool versions.
- Build outputs and generated files that a task reads before it builds anything.
  A task reading one fails if it has not arrived.

Can wait,
because a missing or late copy is correct and only slow:

- Host Cargo build directories below `~/.cargo/build`.
  Cargo compiles its dependencies itself and is correct.
  This already waits today:
  `hand_the_filling_over` queues a `prewarm` item and does not wait,
  and `fill_one` publishes only where the destination does not exist
  (`package_repair_prewarm_job.rs`).
- Caches and run records.
  They are never copied and the tools that own them rebuild them.
- Other checkouts,
  stage containers and wrapper trash.
  They must never be copied.

Can wait only if something makes the first command wait,
or gives a word:

- Cargo build trees inside the checkout (`target/`).
  A build started before the folder arrives compiles everything again.
  That is correct,
  but the owner called "agents frequently rebuild everything or declare blocked"
  the worse outcome (owner answers of 2026-12-24).
  The other failure is worse still:
  a copied tree left in place lets a build trust artifacts naming the source path.
  The add avoids that today by moving the copied state aside
  (`BuildStatePlan::MovedAside`),
  and no clean runs where the build directory is absent.
  If the copy of `target/` is deferred,
  the first command must either wait on a marker
  until the folder lands,
  or print a line saying it is compiling because the folder has not arrived.
  Nothing does either today.
- The host Cargo build directory has the same gap in a lighter form:
  a build that starts before the queued filling arrives compiles the dependencies itself,
  and the filling then silently drops its staging copy.
  No line tells the person that.
- `dist/` and generated files on a route that defers them have the same choice:
  a wait or a word,
  otherwise a build quietly rebuilds them.

## Answer 4: what the service needs to finish the rest, what exists and what is missing

### What exists already

#### A durable queue that outlives the terminal and a restart

Every service job is a record under `<common-dir>/monochromatic-git-policy-cli/work` with the states `pending`,
`claimed`,
`done` and `failed`
(`work_item_record.rs:43`,
`work_item_state_directories_and_claim_names.rs:33`).
In this checkout on 2026-12-25 the directory holds 438 pending,
11 claimed
and 53,761 done records,
which shows it survives and is drained by the commit service.

#### Kinds of work and an order

`WorkKind` names review,
push,
maintenance,
trash,
prewarm,
relink,
subvolume delete,
snapshot ahead and landed sweep (`work_item_kinds_and_their_names.rs`).
One drain round runs them in this order
(`service_work_drain_pending_claims.rs`):
pushes,
then snapshot ahead (`:251`),
then upkeep,
then relink (`:281`),
then prewarm (`:308`),
then review,
then subvolume deletes and sweeps (`:365`),
then trash last (`:385`).
Width is up to four items at once per work directory (`service_work_items_side_by_side.rs`),
and one round starts at most 30 s of housekeeping (`HOUSEKEEPING_OF_ONE_ROUND`,
`housekeeping_of_one_round.rs:61`).

#### The durable records of the ignored copy

The add writes a stage claim and the owed-copy record before real Git runs
(`claim_stage_for_creation`,
`worktree_copy_stage_claim.rs:415`,
`worktree_copy_creation_settlement.rs`).
A journal names a staging that is part way through
(`worktree_copy_journal.rs:69`,
root `<common>/monochromatic-git-policy-cli-worktree-copy/v1`).
An unfilled record names a worktree that got no copy or part of one
(`remember_unfilled`,
`worktree_copy_unfilled_record.rs:53`).
Every wrapper command run in that worktree first runs recovery
(`recover_pending_worktree_copies`,
`worktree_copy_recovery.rs:443`,
called at `worktree_copy_settles_one_invocation.rs:184`).

#### The copy an interrupted add still owes

`finish_owed_worktree_copies` (`worktree_copy_owed_copy.rs:100`) makes it,
when the add's owner is dead and a command runs in the worktree that lost the copy.
It is bounded by `OWED_COPY_CEILING`,
six minutes (`worktree_copy_ceiling.rs`),
prints a finishing line,
a finished line or a still-owed line
(`worktree_copy_owed_copy_notices.rs`),
and turns a copy that cannot finish into the durable unfilled record.
A command in another worktree never makes it.

#### The build folder filling and the relink as service work

`package_repair_prewarm.rs` and `package_repair_prewarm_job.rs` fill `~/.cargo/build` directories in the service;
`package_repair_relink.rs` and `package_repair_relink_job.rs` relink pnpm and the toolchain.
The Cargo look is a `prewarm`-kind record too,
and the service does not claim it while a relink record of its worktree is pending,
claimed or recovering.
`package_repair_cargo_look_hand_over.rs` hands the look over at once when a live service holds a relink claim of the same worktree:
the look record stays pending,
the add waits for no claim of it and makes no look itself,
and the service looks and fills when the relink has ended,
whether it succeeded or failed.
When no service answers or no live service holds the relink claim,
the add makes the look itself before it answers and leaves no record for a second look.
Both prove the directory is still this repository's registration before each step
(`package_repair_relink_job_worktree_proof.rs`,
`package_repair_prewarm_job.rs`),
so a removed worktree is left alone and its folder is not put back.

#### `git worktree remove` while records wait

A removal proves the worktree clean and renames its subvolume out of the way,
then queues a `subvolume-delete` or a Git removal item
(`worktree_remove_hand_over.rs`,
`worktree_remove_hand_over_queue_and_wake.rs`,
`worktree_remove_hand_over_service_removal.rs`).
It refuses when a conversion journal lies beside the worktree
(`worktree_remove_reports.rs:130`).

### What is missing

- A service work kind for the deferred ignored groups.
  `WorkKind` has no kind for "copy the rest of the ignored state".
  The existing owed copy is made by the first command in that worktree,
  only when the add's owner is dead,
  in that command's foreground under a six-minute ceiling.
  It is not a queued item and it does not distinguish groups.
- A written split of the selection into groups.
  `read_ignored_roots` selects the whole ignored listing in one pass,
  and `skips_path` is one rule.
  Nothing names an at-once group and a later group,
  or an order among the groups.
- A wait or a word for a build that starts before a later group.
  No marker makes the first build wait for a filled folder,
  and no line tells the person the build is compiling because the filling has not arrived.
  The prewarm job today drops its staged copy when a build won the destination,
  without a line.
- A pace that does not fill the disk.
  The service has a width of four and a 30 s round start slice,
  which bound time and concurrency,
  not bytes.
  No free-space reading or rate limit exists in the service.
  The copy's own bound is `CopyCeiling`,
  a time bound.
  `statvfs` is used only for folder identity and migration preflight.
- A line that says when it is done.
  The add prints one line naming where progress shows:
  `<common>/monochromatic-git-policy-cli/work/{pending,claimed,done,failed}` and the service's
  journal (`package_repair_cargo_hand_over.rs`).
  The service logs a done line for a relink
  (`the package state of ... was relinked relink_ms=`,
  `service_work_drain_waves_of_one_kind.rs`) but not for a prewarm.
  Nothing prints a line to the person who ran the add when a deferred copy finishes;
  only the owed-copy pass prints its finished line.
- Removal handling for a queued or running deferred copy.
  Removal today only knows the other kinds.
  A copy kind would need the same registration proof before each group,
  and the removal of the copy's stage and journal when the worktree is gone,
  so no pending record names a folder that was taken away.

## Answer 5: pieces of work of at most an hour each, in order, with what each shows

1. Write the group split in the copy source.
   Add one list in `worktree_copy_selection.rs` (or beside `worktree_copy_prune.rs`)
   naming the at-once groups and the later groups,
   each with its reason.
   Show:
   a test fixture holding a file of each group selects group 1 and group 2
   as the list says,
   and caches,
   run records and other checkouts stay left out.
2. Add the deferred copy as a service work item.
   Add a `WorkKind` and a record carrying the worktree,
   the source and the groups not copied yet,
   written before the add returns.
   Place it after relink and prewarm and before trash in `service_work_drain_pending_claims.rs`.
   Show:
   the record is in `work/pending` after a killed terminal and a service restart,
   the add still returns,
   and the drain starts it after relink and prewarm and before trash.
3. Copy the at-once groups inside the add and queue the later ones.
   On the Git route,
   `copyIgnored` selects only group 1 and writes the record for the rest;
   on the reflink rung the same;
   on the ZFS route,
   leave-outs stay as they are and the fill of the external build folders is queued where it is not already.
   Show:
   the add returns after group 1,
   the add record's `copyIgnored` falls to the smaller selection,
   a first Node command in the worktree works,
   and one pending record stands for group 2.
4. Make the first command before a later group right.
   Add a per-worktree marker carrying the queued groups.
   Either the first Cargo or build command waits on it,
   bounded,
   or prints one line saying it is compiling itself because the folder has not arrived.
   The prewarm job uses the same marker so it does not drop its staging copy silently when a build won.
   Show:
   a test that starts a build immediately after the add returns gets a right result,
   either by waiting and then using the filled folder,
   or by one printed line;
   no silent wrong binary,
   no failure,
   and a build that arrives first keeps its own folder
   as it does today.
5. Pace the service's copy and print its end.
   Read free space before each group,
   pause and requeue the record when it is below a bound,
   and write one line when the copy finishes,
   with a `done` record a later command prints.
   Show:
   on a fixture filesystem (or an injected free-space answer) the copy pauses below the bound,
   resumes when asked,
   and writes the done record and the line;
   a later command in the worktree prints it once.
6. Handle `git worktree remove` while a copy waits or runs.
   Prove the directory is still this repository's registration before each group,
   as relink and prewarm do;
   when it is gone,
   drop the record and remove the stage and journal.
   Show:
   removal while the record is pending and removal while a group is being copied leave no worktree folder,
   no stage,
   no journal and no pending record,
   and the service puts no folder back.

## What each claim rests on

- Behaviour and file locations in the routes and the copy:
  producer source at the paths and lines quoted,
  read on `main`.
- Durations of ZFS and Git adds:
  records of `.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl` read on 2026-12-25;
  the two `copyIgnored` records and the 07:28:04.831Z ZFS record.
- The 2,695 s copy:
  the issue text of [issue 7309](https://github.com/Aquaticats/Monochromatic/issues/7309),
  not a line of the timing log.
- Sizes of ignored kinds:
  the repository's own measurement of 2026-11-02,
  `doc/planning/cli-git-main-worktree-ignored-copy.md`,
  and the 2026-12-24 decision and
  `doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md` for the build folders.
- Sizes and counts marked cheap reading on 2026-12-25:
  `ls`,
  `stat` and `wc` on named folders only;
  no tree was walked.
- What a build does before a repair step:
  the probes recorded on 2026-11-12 in `doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md`.
- Queue order and limits:
  producer source in `service_work_drain_pending_claims.rs` and `housekeeping_of_one_round.rs`.
