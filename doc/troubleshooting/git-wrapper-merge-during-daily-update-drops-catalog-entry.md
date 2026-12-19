# The Git wrapper 0.6.1-alpha.117 lands a merge during the daily update and `catalog:tighten` drops a catalog entry

Recorded 2026-12-19T06:33:39Z by Pi writer `pi-daily-update-merge-race`;
unapproved and non-final until the owner declares it.
This records the incident and its fix;
the fix was built and tested on 2026-12-19 as "What changed" records.

## Symptom

While `toolchain-daily-update.service` ran its dependency group in the main checkout,
a fast-forward merge of `feat/fy-cli-rust` landed on `main` at 2026-12-19T06:25:58Z
(`d88f1281ac5`,
reflog `merge feat/fy-cli-rust: Fast-forward`).
The merge added `package/fy/cli-rust`,
whose manifest uses `cargo_metadata = { workspace = true }`,
and added this line to `rust-catalog.toml`:

```diff
--- a/rust-catalog.toml
+++ b/rust-catalog.toml
@@ -50,6 +50,7 @@
 base64 = ">=0.23.1"
 btf-rs = ">=2.0.1"
 bytes = ">=1.12.2"
+cargo_metadata = ">=0.23.1"
 clap = ">=4.6.10"
```

The daily update's next step,
`sync:files`,
failed at 2026-12-19T06:26:01Z:

```text
# journalctl --user --since '2026-12-19 01:25:40' --until '2026-12-19 01:26:30' --no-hostname --output=short-iso
2026-12-19T01:26:01-05:00 mise[115407]: {"schemaVersion":1,"sequence":0,"type":"error","code":"catalog-sync-failed","message":"The Rust dependency catalog sync found 1 problem(s); nothing was written:\n- package/fy/cli-rust/Cargo.toml dependencies.cargo_metadata: uses `workspace = true` but rust-catalog.toml [catalog] has no cargo_metadata entry.\n  Fix: add cargo_metadata to rust-catalog.toml, or write a version here and run the sync to adopt it.\nSee doc/decision/rust-dependency-catalog.md.","path":"rust-catalog.toml","rule":"rust-catalog"}
```

The daily update's dependency group failed at 06:26:02Z with `0 files committed`,
and the working tree's `rust-catalog.toml` lacked the `cargo_metadata` line.
The coordinating session put `cargo_metadata = ">=0.23.1"` back by hand at about 06:27Z,
after which `file-enforcer check` passed again.
The line is present now at `rust-catalog.toml:53`.

## Root cause

### The daily update snapshots and tightens from the pre-merge tree

The dependency group began at 2026-12-19T06:24:26Z:

```text
# journalctl --user --since '2026-12-19 01:24:20' --until '2026-12-19 01:26:10' --no-hostname --output=short-iso
2026-12-19T01:24:26-05:00 mise[115407]: daily-update: group: dependency locks
```

Before its first command,
`runGroup` reads every tracked file the group owns:

```ts
// package/monorepo-task/core-exec/src/daily-update-run.ts:123-129
  /**
   Tracked files the group may change, and the files outside the repository, with the state each has now.
   */
  const snapshot = await snapshotGroup({
    effects,
    group,
  },);
```

`snapshotGroup` takes paths from `git ls-files` and reads their text
(`package/monorepo-task/core-exec/src/daily-update-restore-files.ts:197-208`).
The dependency group owns `rust-catalog.toml` and every `Cargo.toml` and `Cargo.lock`
(`package/monorepo-task/core-exec/src/daily-update-plan-paths.ts:91-119`).
At that moment the main branch was before `d88f1281ac5`:
its pre-merge tip `37b4aa51261` had no `cargo_metadata` line in `rust-catalog.toml`,
and `package/fy/cli-rust/Cargo.toml` existed only on the feature branch.
The snapshot therefore recorded a catalog without `cargo_metadata`.

At 2026-12-19T06:25:53Z the daily update started `catalog:tighten`:

```text
# journalctl --user --since '2026-12-19 01:25:40' --until '2026-12-19 01:26:30' --no-hostname --output=short-iso
2026-12-19T01:25:53-05:00 mise[115407]: daily-update: running: mise run catalog:tighten
2026-12-19T01:25:53-05:00 mise[115407]: [//:catalog:tighten] $ node package/dependency-catalog/cli-tighten/src/index.ts
```

`tightenRustCatalog` reads `rust-catalog.toml` once into `catalogSource`,
enumerates every manifest glob,
and then writes the whole catalog back from that saved text:

```ts
// package/dependency-catalog/cli-tighten/src/cargo/run.ts:255-279
  const catalogSource = await readOptionalFile(catalogPath,);
  if (catalogSource === ABSENT_FILE) {
    console.info(`\nNo ${RUST_CATALOG_FILENAME}; skipping the Cargo catalog.`,);
    return [];
  }
  /**
   Validated catalog.
   */
  const document = parseRustCatalog({
    source: catalogSource,
    sourcePath: catalogPath,
  },);
  /**
   Every first-party manifest path.
   */
  const manifests = (await Promise.all(MANIFEST_GLOBS.map(async function collect(pattern,): Promise<readonly string[]> {
    return await Array.fromAsync(glob(
      pattern,
      { cwd: root, },
    ),);
  },),)).flat()
```

```ts
// package/dependency-catalog/cli-tighten/src/cargo/run.ts:311-317
    await writeFile(
      catalogPath,
      rewriteCatalogFloors({
        source: catalogSource,
        results,
      },),
    );
```

`rewriteCatalogFloors` keeps every line of `source` except the `TIGHT` floors
(`package/dependency-catalog/cli-tighten/src/cargo/tighten.ts:323-366`).
The journal shows that this run read the pre-merge tree:
at 06:25:59Z it reported `rust-catalog.toml (50 crates with a Cargo.lock)`
and printed no `cargo_metadata` entry,
while the merged tree has 51 crates with `Cargo.toml` and `Cargo.lock`
and the catalog has the `cargo_metadata` line.
It wrote `4 tightened floors` at 06:25:59Z from the pre-merge `catalogSource`,
so the merged-in `cargo_metadata` line was not in the text it wrote,
and the write removed it:

```text
# journalctl --user --since '2026-12-19 01:25:40' --until '2026-12-19 01:26:30' --no-hostname --output=short-iso
2026-12-19T01:25:59-05:00 mise[115407]: rust-catalog.toml (50 crates with a Cargo.lock):
...
2026-12-19T01:25:59-05:00 mise[115407]: Wrote 4 tightened floors to rust-catalog.toml; run `mise run sync:files` to update the crates, then any cargo command that resolves dependencies (or `cargo-shadow install`; pnpm install's counterpart) to bring their lockfiles in line.
2026-12-19T01:25:59-05:00 mise[115407]: daily-update: running: mise run sync:files
```

### The Git wrapper lands the main-checkout fast-forward without seeing the daily update

The main checkout's reflog records the wrapper's fast-forward at 06:25:58Z:

```text
# git reflog show --date=iso-strict --format='%H %gd %gs' main -5
d88f1281ac5c61061141fed8a3e76b4f54dde016 main@{2026-12-19T01:25:58-05:00}: merge feat/fy-cli-rust: Fast-forward
37b4aa51261d63083ec93adbe53d2b0800678d95 main@{2026-12-19T01:24:45-05:00}: commit: docs(handover): gate reviews held piece one and blocked the first namespace fix
```

For a merge in the main checkout,
the wrapper reads the paths the merge touches
and the paths Git's status reports before the merge:

```rust
// package/git-policy/cli/src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_round.rs:354-363
    let mut dirty: Vec<Vec<u8>> =
        dirty_paths(&session, root, touched.as_slice(), repository.as_slice())?;
    // Git's status reads an entry marked assume-unchanged or skip-worktree as one not to compare, so an edit there is work the
    //  person's, listed here so the capture carries it and Git's own update of the checkout never meets it unjudged.
    dirty.extend(paths_the_status_hides(
        &session.context,
        root,
        touched.as_slice(),
    )?);
    let carrying: bool = !overlapping_paths(dirty.as_slice(), touched.as_slice()).is_empty();
```

The main checkout is always judged by this path (`main_checkout`,
`merge_isolation_round.rs:372-373`),
so it computes a merge tree and hands it to `write_the_rounds_merge`,
then `apply`.
`apply` writes an intent record and looks only at Git's `index.lock`
before running Git's own fast-forward:

```rust
// package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_apply_record.rs:214-227
    // Git's fast-forward takes `index.lock` before it changes anything and dies when another program holds it. The look names a
    //  dead owner whose lock this command may clear, and a live one it does not wait for: waiting on another agent's command is
    //  what the owner forbids, and the save below is the answer that needs no wait. The record is written first, so a merge that
    //  saves itself leaves the next command the work of finishing this very merge.
    let looked: IndexWait =
        look_at_the_index_before_a_merge(git_dir.join("index").as_path(), &mut std::io::stderr());
    let mut why: Option<WhyTheMergeIsSaved> = None;
    match looked {
        IndexWait::NotHeld | IndexWait::Released(_) => {}
        IndexWait::GaveUp(waited_for) => why = Some(WhyTheMergeIsSaved::TheWaitEnded(waited_for)),
        // The look never waits, so a holder it met is one this merge leaves for the next command rather than wait for.
        IndexWait::HeldByAnotherCommand(holder) => {
            why = Some(WhyTheMergeIsSaved::AnotherProgramHoldsIt(holder))
        }
```

```rust
// package/git-policy/cli/src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_apply.rs:256-268
    let mut overlay: Vec<(OsString, OsString)> = input.overlay.to_vec();
    overlay.push((
        OsString::from("GIT_REFLOG_ACTION"),
        OsString::from(format!("merge {reference}")),
    ));
    let mover: Session = Session {
        context: GitContext {
            overlay,
            ..session.context.clone()
        },
    };
    // A start failure is handled like a refusal: the record settles whatever Git began.
    let moved: GitOutput = match mover.run(&["merge", "--ff-only", "--no-edit", new_oid]) {
```

The `GIT_REFLOG_ACTION` overlay is what writes `merge feat/fy-cli-rust: Fast-forward`.
The clear before Git's update touches only captured paths,
those already dirty at capture time
(`merge_isolation_apply.rs:200-213`,`merge_isolation_apply.rs:203` checks `plan.carried`).
At 06:25:56Z to 06:25:58Z `rust-catalog.toml` was clean in the main checkout,
so the merge had no capture for it and no guard that could notice another program writing it.

The daily update does not hold Git's `index.lock` while it edits files.
It holds its own run lock,
`.cache/chromapm-daily-update.lock`,
for the whole run:

```ts
// package/monorepo-task/core-exec/src/daily-update-process.ts:65-73
  await using lock = await takeRunLock(join(
    repository,
    DAILY_UPDATE_LOCK_FILE,
  ),);
  if (!lock.acquired) {
    process.stderr
      .write('daily-update: another run holds the lock; this one does nothing.\n',);
    return 1;
  }
```

```ts
// package/monorepo-task/core-exec/src/cache-folder-paths.ts:66-69
/**
 The run lock of the daily update.
 */
export const DAILY_UPDATE_LOCK_FILE: string = '.cache/chromapm-daily-update.lock';
```

The lock file names the live holder process (`package/monorepo-task/core-exec/src/daily-update-lock.ts:158-181`).
The wrapper's merge path reads no such file;
it checked only `index.lock` and whether another wrapper merge held the worktree's install mark.
So the fast-forward landed while the daily update was mid-run,
and `catalog:tighten`'s later whole-file write replaced the merge's `rust-catalog.toml`.

### `sync:files` catches the missing entry, and the failed group restores the pre-merge snapshot

The hard tail runs `catalog:tighten` and then `sync:files`
(`package/monorepo-task/core-exec/src/daily-update-plan.ts:248-258`).
`sync:files` runs `file-enforcer write`;
`RustCatalogRule::plan` reads the current catalog and every manifest:

```rust
// package/file-enforcer/cli/src/kind_rust_catalog.rs:242-255
    fn plan(
        &self,
        view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        let catalog_source = self.read_catalog(view)?;
        let manifests = self.read_manifests(view)?;
        let input = SyncInput {
            catalog_path: &self.catalog,
            catalog_source: &catalog_source,
            manifests: &manifests,
        };
        let output = match sync(&input) {
            Ok(output) => output,
            Err(error) => return Err(diagnose(&error, &self.catalog, &self.id)),
        };
```

The catalog sync reports an issue when a workspace dependency has no catalog entry
and writes nothing on that error (`package/dependency-catalog/core-native/src/sync.rs:311-316`,
`package/file-enforcer/cli/src/kind_rust_catalog.rs:257-263`).
That produced a `catalog-sync-failed` line at 06:26:01Z.
The step is hard,
so `runSteps` restores every snapshot file for the group:

```ts
// package/monorepo-task/core-exec/src/daily-update-run-steps.ts:393-412
      await restoreFiles({
        effects,
        snapshot,
      },);
      /**
       What the night says about the install: the sentence about the install that ran, or about one that failed too.
       */
      const said = install.hasRun ? await installAgainFromTheRestoredLock({
        effects,
        group,
      },) : '';
      return {
        problem: problemText({
          failure: alreadySaid
            ? ''
            : `${group.name}: "${step.name}" failed, so nothing from this group was landed and its files were put back. ${run.problem}`,
          install: said,
        },),
        ended: true,
      };
```

`restoreFiles` writes the snapshot text back whenever it differs from the current file
(`package/monorepo-task/core-exec/src/daily-update-restore-files.ts:151-167`).
Because the snapshot was taken before the merge,
that restore also wrote a catalog lacking `cargo_metadata`,
so both `catalog:tighten`'s stale write and the restore left it missing.
The journal confirms the group landed nothing:

```text
# journalctl --user --since '2026-12-19 01:25:40' --until '2026-12-19 01:26:30' --no-hostname --output=short-iso
2026-12-19T01:26:02-05:00 mise[115407]: daily-update: group dependency locks: failed (0 files committed)
```

Would the daily update have committed a catalog without the entry?
Its commit list is computed only by comparing the current owned files with the pre-merge snapshot:

```ts
// package/monorepo-task/core-exec/src/daily-update-run.ts:204-207
  const changed = await changedOwnedPaths({
    effects,
    snapshot,
  },);
```

```ts
// package/monorepo-task/core-exec/src/daily-update-restore-files.ts:251-267
  const changed = await Promise.all(snapshotFilesOf(snapshot,)
    .map(async function changedPath({
      absolutePath,
      text,
    }: SnapshotFile,): Promise<readonly string[]> {
    /**
     Repository-relative path, empty for an external file.
     */
      const repositoryPath = relativeOf({
        repository: effects.repository,
        absolutePath,
      },);
      if ((repositoryPath !== '') && (await effects.readText(absolutePath,) !== text))
        return [repositoryPath,];
      return [];
    },),);
  return changed.flat();
```

```ts
// package/monorepo-task/core-exec/src/daily-update-run.ts:250-255
  try {
    await effects.commit({
      message,
      paths: changed,
    },);
```

The commit runs `git commit --message <message> -- <paths>` with exactly those paths
(`package/monorepo-task/core-exec/src/daily-update-effects.ts:354-367`).
So,
had `sync:files` not failed,
`rust-catalog.toml` would differ from its snapshot by the four tightened floors and would be in `changed`;
the commit would have carried that catalog without `cargo_metadata`,
because the snapshot and `catalogSource` both lacked it.
`package/fy/cli-rust/Cargo.toml` was not in the snapshot and is committed in `HEAD`,
so it would not be in `changed`;
nothing in the commit path would have added the missing catalog entry back.
In the actual run the hard failure stopped the commit and restored the old snapshot instead,
so no daily-update commit landed.

## Where a fix belongs

`AGENTS.md` rule `NHW` says:

```text
NHW:
Never hold a commit,
merge or round start for another writer of the branch (a session,
a release run,
the daily update);
fix a collision as the Git wrapper's defect.
```

The fix belongs in `package/git-policy/cli`,
in the merge-apply guard.
Before `apply` runs `git merge --ff-only --no-edit <new_oid>`
(`merge_isolation_apply.rs:268`),
the wrapper should treat a live holder of the worktree's
`.cache/chromapm-daily-update.lock` as another program that owns the checkout's files,
the same way it treats a live `index.lock` at `merge_isolation_apply_record.rs:214-227`.
It would read that lock file,
check whether its process id is alive,
and if so set the merge's `not_now` reason instead of writing the checkout.
The existing `not_now` path (`merge_isolation_apply.rs:152-165`) already saves the merge on a side ref,
exits 0,
and leaves the checkout for a later Git command to finish;
the next command applies the merge after the daily update releases its lock.
That changes the wrapper's merge path only:
it does not wait for the daily update,
as `NHW` forbids,
and it does not put the check on the daily update's own `git commit` path,
which is called while the daily update itself holds the lock.
A more general worktree writer lease could carry the same fact,
but the daily update's existing lock already names the live writer and needs no new protocol.

The source adds one correction to that proposal:
a fast-forward merge of the default and `--no-ff` shapes is forwarded to native Git by
`merge_isolation_round.rs` before the isolated apply runs,
so the lock is read on that path too and the fast-forward is saved on a side ref as the same
record;
recovery does not install that record while the run lock lives either.
The lock path is `DAILY_UPDATE_LOCK_FILE` of
`package/monorepo-task/core-exec/src/cache-folder-paths.ts`,
its holder is tested with the crate's process probe,
and a lock naming no live process holds nothing,
which is the daily update's own `takeRunLock` rule.

## What changed

- The wrapper reads `.cache/chromapm-daily-update.lock` under the checkout root before writing a merge:
  a live holder makes the merge save its commit on `refs/cli-git/kept/<n>`,
  exit 0,
  and state in its line that
  the daily update holds the run lock and the merge does not wait for it.
- A fast-forward merge,
  which native Git would otherwise run,
  takes the same save path while the lock lives.
- A later command does not finish a saved merge while the lock still names a live process;
  once the update removes its lock,
  the next command finishes the merge with the catalog entry in place.
- `a_merge_while_the_daily_update_holds_its_run_lock_keeps_the_catalogs_entry` in
  `package/git-policy/cli/src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_repository_tests.rs`
  interleaves the live lock,
  the merge,
  the update's stale catalog write,
  a recovery while the lock lives,
  and the recovery after the lock is released;
  it failed before the fix (`Forward { notice: None }`)
  and passes after.
- The fix was checked,
  linted with Clippy and tested on a rented Beam machine (crate check,
  Clippy,
  the touched merge modules and the source guards);
  no wrapper release was made.

## Verification

Versions read in this checkout:
`monochromatic-git-policy-cli 0.6.1-alpha.117` (`package/git-policy/cli/Cargo.toml:3`,
and `git monochromatic-git-policy-cli --version`),
with `git version 2.56.1`.
The incident occurred at commit `d88f1281ac5` on 2026-12-19.

Evidence checked:

- `journalctl --user --since '2026-12-19 01:25:40' --until '2026-12-19 01:26:30' --no-hostname --output=short-iso`
  showed the 06:25:53Z `catalog:tighten` start,
  the 06:25:59Z `50 crates` list and write,
  the 06:26:01Z `catalog-sync-failed` line,
  and the 06:26:02Z failed dependency group.
- `git reflog show --date=iso-strict --format='%H %gd %gs' main -5`
  showed `main@{2026-12-19T01:25:58-05:00}: merge feat/fy-cli-rust: Fast-forward`
  to `d88f1281ac5c61061141fed8a3e76b4f54dde016`.
- `git diff 37b4aa51261d63083ec93adbe53d2b0800678d95 d88f1281ac5c61061141fed8a3e76b4f54dde016 -- rust-catalog.toml package/fy/cli-rust`
  showed `cargo_metadata = ">=0.23.1"` added to `rust-catalog.toml`
  and the new `package/fy/cli-rust/Cargo.toml` with `cargo_metadata = { workspace = true }`;
  `git show 37b4aa51261d63083ec93adbe53d2b0800678d95:rust-catalog.toml` had no `cargo_metadata` line,
  and that commit had no `package/fy/cli-rust/Cargo.toml`.
- `find package -mindepth 3 -maxdepth 4 -name Cargo.toml | wc -l`
  and the same for `Cargo.lock` both answered 51,
  matching that the 50 crates printed by the tightener was the pre-merge manifest set.
- `rg -n '^cargo_metadata' rust-catalog.toml` answered line 53 now,
  and `rg -n cargo_metadata package/fy/cli-rust/Cargo.toml` answered lines 26 and 41.

The incident evidence is the live journal,
reflog,
tree differences and source trace above;
the reproduction harness and its red and green runs are in "What changed".

## Verified workarounds

The incident repair was to restore `cargo_metadata = ">=0.23.1"` in `rust-catalog.toml`.
That fixes the symptom and is present now,
but only repairs this occurrence:
a later merge landing while the daily update has already read the catalog can repeat it.
No preventive workaround was verified.

## What does not work

- Restoring the catalog line alone does not stop a later `catalog:tighten` write from
  replacing a concurrent merge's catalog entry from an older read.
- Making `catalog:tighten` write through a temporary file and rename does not fix the lost update:
  the text it would atomically write still came from its read before the merge.
- Relying on Git's `index.lock` does not exclude the daily update's edits:
  the daily update writes tracked files with its own file writes and takes Git's index lock
  only when it runs `git commit` at the end
  (`package/monorepo-task/core-exec/src/daily-update-effects.ts:354-367`).
  The wrapper's existing `index.lock` look therefore sees nothing while `catalog:tighten` runs.
- Making the wrapper wait for the daily update is ruled out by `NHW`;
  the wrapper already has the no-wait side-ref save path for a held checkout,
  which is the route the fix should use.

## Upstream filing decision

Nothing to file:
this concerns the repository's own Git wrapper and daily update,
not an upstream project.
