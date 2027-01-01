# Pants 2.34.0 starts its running builds again when an ignored folder is made, and a large group of builds never ended

**Written by Claude** on 2027-01-01.
The owner has not accepted or rejected it.

## Symptom

One Pants command that builds several packages ends builds it is running and starts them again:

```text
# log of pants --no-pantsd export-codegen with the builds of 166 packages, rented machine, 2027-01-01
18:06:38.36 [INFO] Canceled: Running the `adhoc_tool` at package/mvm/cli:build.js.node (0.8s)
18:06:38.36 [INFO] Canceled: Running the `adhoc_tool` at package/config/pnpr:build.image (0.9s)
18:06:38.41 [INFO] Canceled: Running the `adhoc_tool` at package/ssg/aquati.cat:_build_step_0 (0.9s)
18:06:38.88 [INFO] Starting: Running the `adhoc_tool` at package/config/pnpr:build.image
18:06:38.95 [INFO] Starting: Running the `adhoc_tool` at package/ssg/aquati.cat:_build_step_0
18:06:38.97 [INFO] Starting: Running the `adhoc_tool` at package/mvm/cli:build.js.node
```

Between the two stands:

```text
# the same log
[INFO] Filesystem changed during run: retrying `@rule(pants.backend.codegen.export_codegen_goal.export_codegen())` in 500ms...
```

- On a machine where nothing is built yet,
  each package's first `dist` or `target` folder restarts whatever runs at that moment.
  The command ends,
  later than it has to.
- A group of 166 packages that held `package/ssg/aquati.cat:build` never ended.
  The command in the log started builds 27,939 times in an hour,
  finished 350,
  and was ended by hand.
  The root task `//:build` holds that build too.

## Root cause

`pants_ignore` takes patterns as `.gitignore` does,
and a pattern that ends in `/` speaks of folders only.
When the disk reports a change,
the watcher asks the patterns about the path and always says that it is no folder
([`src/rust/watch/src/lib.rs`, lines 206 to 220][watch-ignore]):

```rust
// pantsbuild/pants src/rust/watch/src/lib.rs, release_2.34.0
// To avoid having to stat paths for events we will eventually ignore we "lie" to
// the ignorer to say that no path is a directory (although they could be if someone
// chmod's or creates a dir).
//
// This maintains correctness by ensuring that at worst we have false negative
// events, where a directory-only glob (one that ends in `/` ) was supposed to
// ignore a directory path, but didn't because we claimed it was a file. That
// directory path will be used to invalidate nodes, but won't invalidate anything
// because its path is somewhere out of our purview.
if ignorer.is_ignored_or_child_of_ignored_path(
    &path_relative_to_build_root,
    /* is_dir */ false,
) {
```

So `dist/` does not cover the event "`package/a/core/dist` was made".
The comment says that this does no harm.
It does,
because a few lines further the watcher adds the folder above the path
([lines 225 to 236][watch-parent]):

```rust
// pantsbuild/pants src/rust/watch/src/lib.rs, release_2.34.0
if !is_data_only_event {
    // If the event is anything other than a data change event (a change to the content of
    // a file), then we additionally invalidate the parent of the path.
    if let Some(parent_dir) = path_relative_to_build_root.parent() {
        paths_to_invalidate.push(parent_dir.to_path_buf());
    }
}
```

The parent,
`package/a/core`,
is a folder Pants has listed for the package's sources.
Its listing counts as changed,
the command's own rule depends on it,
and the graph ends and starts that rule again with every process under it.

What is written inside an ignored folder does no harm,
because the patterns are also asked about the folders above a path,
and those are taken for folders.

### The group that never ended

The website's build collects its files in `.dist.building-<process>-<random>`,
beside `dist` in the package's own folder,
and makes a new one each time it starts
(`package/config/rolldown/src/build-beside-and-move-in.ts`).
The builds of the other packages make theirs inside `dist/final`,
which is ignored.
A pattern for that folder is what ends the group reliably,
see "Verification".

Pants names it in its own log,
`.pants.d/workdir/pants.log` with `-ldebug`,
which also holds what the watcher hears.
In 56 seconds with the old patterns the whole command was started again 19 times and the website's build 20 times,
and the watcher wrote this 20 times for a folder made and 18 times for one removed:

```text
# .pants.d/workdir/pants.log, the process number and the random part replaced
notify invalidating {"package/ssg/aquati.cat/.dist.building-PID-ID", "package/ssg/aquati.cat"} because of Create(Folder)
notify invalidating {"package/ssg/aquati.cat/.dist.building-PID-ID", "package/ssg/aquati.cat"} because of Remove(Folder)
```

With the new patterns it wrote neither,
and nothing was started again.

Not known:
why a small group is spared.
The website with two other builds gave the same two lines and was not started again,
in six trials,
two of them with a folder left behind by an ended build.

[watch-ignore]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/watch/src/lib.rs#L206-L220
[watch-parent]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/watch/src/lib.rs#L225-L236

### A reading that was wrong

The website's build was first taken to be at fault for where it puts its folder,
and a change moved that folder into `dist`.
That would have ended the endless run and left the restarts of every first `dist` and `target`.
It was taken back before it reached `main`.

## Verification

Pants 2.34.0,
tag `release_2.34.0`,
commit `a174b8e950d2ca828c353f5353a6dd75129815de`,
on rented Google Cloud machines with Ubuntu 24.04.

### 164 packages without the website, on a machine where nothing is built

Three rounds in turns on 16 processors,
each with an empty store of Pants and without any `dist` or `target` folder:

- With `dist/`,
  `target/` and `node_modules/`:
  60.2,
  59.5 and 59.3 seconds,
  34,
  44 and 53 builds ended and started again.
- With `dist`,
  `target`,
  `node_modules` and `.*.building-*`:
  51.1,
  50.0 and 49.8 seconds,
  1,
  2 and 2 builds.

### 166 packages with the website

The same machine size,
ended from outside when the time in brackets was over:

- Old patterns:
  never ended,
  102 restarts of the whole command in 110 seconds,
  67 in 70.
- Only `target` without its `/`:
  never ended (80 seconds),
  71 restarts.
- Only `node_modules`:
  never ended (80 seconds),
  67 restarts.
- `dist`,
  `target` and `node_modules`:
  never ended (80 seconds),
  74 restarts.
- Only `dist`:
  ended after 54 seconds,
  1 restart.
- Only `.*.building-*` added:
  ended in three of three runs,
  after 57,
  72 and 76 seconds,
  with 4,
  4 and 7 restarts.
- All four:
  ended in three of three runs,
  after 48,
  62 and 64 seconds,
  without a restart.

That `dist` alone ended and `dist` with two others did not shows that chance has a part in it without the last pattern.

### How to repeat it

```sh
# on a fresh machine, from the repository root, once with the patterns of pants.toml and once with a / at the end of each
git ls-files 'package/**/BUILD' | xargs grep --files-with-matches '^    name="build",' | sed 's#\(.*\)/BUILD#//\1:build#' > targets
timeout 120 xargs pants --no-pantsd export-codegen < targets > pants.log 2>&1
grep --count 'Filesystem changed during run: retrying' pants.log
```

Leave out the Rust packages,
which need their own tools.
In all these runs the website's build ended red,
because the machine was not signed in at GitHub,
where it asks for dates.

## Verified workarounds

Leave the `/` off every pattern for a folder that something makes while Pants runs.
`pants.toml` does so since 2027-01-01:
`dist`,
`target`,
`node_modules`,
`.*.building-*` for the folders builds collect in,
and the folders of fuzz runs and of Gradle.

What it gives up:
such a pattern also hides a *file* of that name.
No tracked file of the repository is called `dist`,
`target` or `node_modules`.

`.*/` keeps its `/`,
because hidden files such as `.gitignore` and `.browserslistrc` are inputs of many tasks.
A build that makes a hidden folder of another name in its package's own folder
therefore still restarts the others.

`package/monorepo-task/pants-build/src/pants-hears-nothing-of-a-folder-a-build-makes.unit.test.ts` fails
when a pattern for such a folder gets its `/` back,
or when builds collect in a folder of a name the patterns do not cover.

## What does not work

- `watch_filesystem = false`.
  Pants then never starts a build again,
  also not when somebody saves a file it is reading,
  and the command ends with a lost digest:
  7 of 9 tries in
  [the record of that fault](pants-loses-a-digest-when-a-file-changes-while-a-task-starts.md).
  Several agents write in one checkout at any time here.
- `pants_ignore_use_gitignore = true`.
  The root `.gitignore` ends such patterns in `/` too,
  so nothing changes.

## Upstream filing decision

Nothing is filed.
`.out-of-scope/` holds no entry for Pants.
The same lines stand on `main` of `pantsbuild/pants` on 2027-01-01.
The prototype of a fix and the six questions are not done yet;
`doc/handover/ci-defects-and-the-work-that-fixes-them.md` names them as open work.
