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
A build that makes a hidden folder of another name in its package's own folder therefore still restarts the others.

`package/monorepo-task/pants-build/src/pants-hears-nothing-of-a-folder-a-build-makes.unit.test.ts` fails
when a pattern for such a folder gets its `/` back,
or when builds collect in a folder of a name the patterns do not cover.

## What does not work

- `watch_filesystem = false`.
  Pants then never starts a build again,
  also not when somebody saves a file it is reading,
  and the command ends with a lost digest:
  7 of 9 tries in [the record of that fault](pants-loses-a-digest-when-a-file-changes-while-a-task-starts.md).
  Several agents write in one checkout at any time here.
- `pants_ignore_use_gitignore = true`.
  The root `.gitignore` ends such patterns in `/` too,
  so nothing changes.

## Upstream filing decision

Nothing is filed.
The owner decides later whether anything is posted.
`.out-of-scope/` holds no entry for Pants.
All source links below were opened in `agent-browser` on 2027-01-01 and landed on the quoted lines.
The same lines stand on `main` of `pantsbuild/pants` at commit `a8e32526ce3262c0a274f726428e9c53242ea640`
([lib.rs lines 206 to 236 on `main`][main-watch]).

### The six questions

- Is it really upstream's fault?
   Yes.
   The watcher asks the ignore rules with `/* is_dir */ false` at
   [`src/rust/watch/src/lib.rs`, lines 206 to 220][watch-ignore],
   then adds the parent path at [lines 225 to 236][watch-parent].
   [`src/rust/fs/src/gitignore.rs`, lines 112 to 117][gitignore-match]
   passes that argument to `matched_path_or_any_parents`.
   This is Pants's own watcher behavior,
   not wording or an architectural limit.
- Can upstream fix it?
   Yes.
   The `pantsbuild/notify` inotify backend already reports folder events:
   create sets `CreateKind::Folder` from `ISDIR` at [notify `src/inotify.rs`, lines 274 to 291][notify-create],
   and remove sets `RemoveKind::Folder` at [lines 337 to 341][notify-remove].
   [The prototype patch](pants-starts-its-builds-again-when-an-ignored-folder-is-made.patch)
   changes one boolean and adds three tests in `src/rust/watch/src/tests.rs`.
   Renames are not covered by the prototype:
   the inotify backend emits `Modify(ModifyKind::Name(...))` at [lines 244 to 265][notify-rename],
   without a folder flag,
   and backends that report only `CreateKind::Any`
   or `RemoveKind::Any` do not say either.
   Those need a stat,
   tracking or more event data,
   not an architectural change.
- Are they supporting this use case?
   Yes.
   Their docs say `pants_ignore` uses the same syntax as `.gitignore`
   and mention ignoring `dist/` by default
   ([`troubleshooting-common-issues.mdx`, lines 65 to 74][pants-ignore-syntax]).
   They also give `/ignore_this_dir/`,
   with its trailing slash,
   as an example
   ([`project-introspection.mdx`, lines 385 to 395][pants-ignore-example]).
   A maintainer called watcher over-invalidation "one of our most reported issues"
   and "good low hanging fruit" on [issue #17642][issue-17642],
   which is open.
- Would the repo welcome our contribution?
   No,
   for a filing by this agent.
   AI/LLM assisted code contributions are welcome if the PR description discloses
   the extent of generation and a human understands,
   tested and can discuss the change
   ([contributions `index.mdx`, line 24][ai-code]).
   The same notice says:
   "All community interactions,
   including comments,
   discussion,
   issues,
   PR titles,
   and descriptions *must be composed by a human*" ([line 48][human-composed]).
   Their guide also asks contributors to discuss the plan first by opening a GitHub issue
   ([lines 14 to 18][discuss-first]).
   An issue or comment written by this agent cannot truthfully meet that rule,
   so the draft in the `Draft issue (do not file as-is)` section is a reference for a human to rewrite,
   not a fileable body.
   The bug report form asks for description,
   Pants version,
   OS and additional info
   ([`bug_report.md`, lines 1 to 20][bug-template]);
   blank issues are enabled ([`config.yml`, lines 1 to 8][issue-config]).
   No rule bans AI-assisted code with disclosure;
   the ban is on program-composed text.
- Will they likely fix it?
   Likely yes.
   No documented won't-fix appeared and no open or merged PR on these lines appeared.
   The last commits touching `src/rust/watch/src/lib.rs` are old
   (latest `aa6a4fcf998d`,
   2026-05-21,
   docs links),
   and no upstream branch name matches.
   The maintainer comment on #17642 shows interest in reducing watcher invalidation.
   No maintainer has seen this specific report.
- Have we prototyped a minimal fix compatible with their architecture?
   Yes.
   The patch changes only the `is_dir` argument to the existing matcher and adds tests.
   It was tested on a rented Google Cloud spot machine with 16 vCPUs and Ubuntu 26.04,
   in a shallow clone at tag `release_2.34.0`,
   commit `a174b8e950d2ca828c353f5353a6dd75129815de`,
   with `cargo test --locked -p watch --lib`.
   With the new tests and the old `lib.rs`:

   ```text
   # cargo test --locked -p watch --lib, tests only, no fix
   test tests::ignore_creating_and_removing_folder_matching_directory_pattern ... FAILED
   test result: FAILED. 5 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s
   panicked at watch/src/tests.rs:164:5:
   Ignored folder creation and removal invalidated [{"foo", "foo/dist"}, {"foo/dist", "foo"}]
   ```

   With the patch applied:

   ```text
   # cargo test --locked -p watch --lib, fixed
   test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s
   ```

   The three new tests cover a folder under `/foo/dist/` made and removed with no invalidation,
   a folder with no matching pattern still invalidating its parent `foo`,
   and a file named `foo/dist` still invalidating itself.

   Folder renames,
   and any backend whose event kind does not distinguish folders,
   still pass `false` and keep the old extra invalidation.

### Searches on 2027-01-01

The earlier empty results came from `gh` 2.108.0 handling one query argument with several qualifiers.
With one argument,
`gh search issues --repo pantsbuild/pants 'is:issue label:bug' --limit 3 --json number,title` printed `[]`,
while the same qualifiers as two arguments returned issues #23854,
#23832 and #23822,
and the query `pants` returned #23836,
#23854 and #23834.
`gh search prs --repo pantsbuild/pants watch --limit 3` also returned results.
The searches below used `gh api --method GET search/issues -f q=...` and `gh api`.

Same report,
issues (open and closed):

- `repo:pantsbuild/pants is:issue "Filesystem changed during run"`:
  21 hits.
  Nearest were #17116 (panic),
  #14466 (fmt edits),
  #18888 (goal depends on changed file),
  and #19748 (missing digest);
  none names a directory-only ignore pattern.
- `is:issue "Filesystem changed"`:
  30 hits;
  same nearest,
  plus #15867 and #20836.
- `is:issue pants_ignore`: 53 hits; nearest #17642 (gitignore versus pants_ignore),
  #16223 and #18686.
- `is:issue pants_ignore folder`:
  10 hits;
  none matched.
- `is:issue "directory-only"`:
  76 hits;
  top results unrelated (for example #16534 on WSL).
- `is:issue inotify watch`:
  5 hits;
  old #4999 notify prototype and limit errors,
  none matched.
- `is:issue notify invalidate`:
  19 hits;
  nearest #17642,
  #19170 (closed,
  `.tmp` events) and #10705.
- `is:issue "ignored folder" watch`:
  0 hits.
- `is:issue watch ignore directory`:
  12 hits;
  nearest #17642,
  #19860 and #9758.

Same report,
pull requests (open and closed):

- `is:pr "Filesystem changed"`:
  12 hits;
  #18654 nested gitignores and others,
  none matched.
- `is:pr pants_ignore`:
  24 hits;
  #22411 (open,
  nested `.gitignore`),
  #18654 (closed),
  none matched.
- `is:pr is_ignored_or_child_of_ignored_path`:
  1 hit;
  #12648 (closed,
  digest subset ignores).
- `is:pr "src/rust/watch/src/lib.rs"`:
  0 hits.
- `is:pr notify watch`:
  12 hits;
  all closed older watcher PRs (#9741,
  #11734,
  #9318 and others).
- `is:pr "directory-only"`:
  131 hits;
  top results unrelated.

Read near-miss issues #17116, #14466, #19170, #17642, #18888 and PRs #11734, #12648,
#18654 and #9741: none reports this symptom or claims or assigns this fix.

Work on the same lines:

- Commits touching `src/rust/watch/src/lib.rs`:
  4 commits,
  `aa6a4fcf998d` (2026-05-21,
  docs links),
  `45bc6cf113ac` (2025-09-24,
  flatten),
  `c4b15ebde3c2` (2025-09-24,
  Rust 2024) and `347903a414ed` (2025-07-16,
  workspace move).
- Upstream branch names matching `watch|ignore|folder|notify`:
  none.
- `main` head commit `a8e32526ce3262c0a274f726428e9c53242ea640` still has the same lines 206 to 236.

Trust or blocklist systems in `pantsbuild/pants` at commit `a174b8e950d2ca828c353f5353a6dd75129815de`:

- File names matching `vouch|blocklist|block-list|denounc|trust|ban|allowlist`:
  only `bandit` files.
- The pattern `vouch|blocklist|block.list|denounc|trust.?system|banned user|blacklist`
  found no match in the files under `.github` and `docs/docs/contributions`,
  nor in `CONTRIBUTING.md`,
  `README.md`,
  `CODE_OF_CONDUCT.md` and
  `MAINTAINERS.md`.
- `gh api --method GET search/code -f q='org:pantsbuild vouch OR VOUCHED'`:
  0 hits.
- `gh api repos/pantsbuild/.github/contents`:
  HTTP 404.
- Automation:
  [`nudgebot.yaml`, lines 17 to 31][stale-workflow] labels issues older than 366 days
  stale when they lack the `bug` label,
  and never closes issues (`days-before-issue-close: -1`).
  No auto-close or trust workflow was found.

No trust or blocklist was found on 2027-01-01;
the filer must check the live repository again on the day of posting.

### Draft issue (do not file as-is)

Constraint 4 fails:
Pants requires community text to be composed by a human.
A human may use this draft as reference and write the issue in their own words.
If a human later opens a PR with the patch,
the PR description must disclose the LLM generation.

Title:
Pants 2.34.0 restarts running builds when an ignored folder is created or removed

Labels:
bug

~~~markdown
<!-- doc/troubleshooting/pants-starts-its-builds-again-when-an-ignored-folder-is-made.md -->
**Describe the bug**

Pants 2.34.0 cancels and restarts running builds when a folder matched by a
`pants_ignore` pattern ending in `/` is created or removed. A build that writes
a first `dist/` or `target/` folder restarts whatever is running at that moment.

In the watcher, the ignore rules are always asked with `is_dir = false`
([`src/rust/watch/src/lib.rs`, lines 206 to 220](https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/watch/src/lib.rs#L206-L220)),
so a directory-only pattern such as `/foo/dist/` does not match the folder event.
The watcher then adds the parent path
([lines 225 to 236](https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/watch/src/lib.rs#L225-L236)),
so `foo` is invalidated even though `foo/dist` is ignored.
The matcher takes `is_dir` at
[`src/rust/fs/src/gitignore.rs`, lines 112 to 117](https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/fs/src/gitignore.rs#L112-L117).

`pants_ignore` uses `.gitignore` syntax, including trailing slashes
([docs](https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/docs/docs/using-pants/troubleshooting-common-issues.mdx?plain=1#L65-L74)).
The `notify` inotify backend already reports `CreateKind::Folder` and
`RemoveKind::Folder`
([create](https://github.com/pantsbuild/notify/blob/276af0f3c5f300bfd534941386ba2f3b3a022df7/src/inotify.rs#L274-L291),
[remove](https://github.com/pantsbuild/notify/blob/276af0f3c5f300bfd534941386ba2f3b3a022df7/src/inotify.rs#L337-L341)).

**Pants version**

2.34.0 (tag `release_2.34.0`, commit `a174b8e950d2ca828c353f5353a6dd75129815de`); the same lines are on `main` at `a8e32526ce3262c0a274f726428e9c53242ea640`.

**OS**

Linux (reported on Ubuntu 24.04; the unit test below ran on Ubuntu 26.04).

**Additional info**

Reproduction in the `watch` crate: add this test to `src/rust/watch/src/tests.rs`
and run `cargo test --locked -p watch --lib` from `src/rust`.

```rust
#[tokio::test]
async fn ignore_creating_and_removing_folder_matching_directory_pattern() {
    let (tempdir, _file_path) = setup_fs();
    let build_root = tempdir.path().to_path_buf();
    let watched_dir = build_root.join("foo");
    let invalidatable = Arc::new(TestInvalidatable::default());
    let ignorer = GitignoreStyleExcludes::create(vec!["/foo/dist/".to_string()]).unwrap();
    let watcher = InvalidationWatcher::new(Executor::new(), build_root.clone(), ignorer).unwrap();
    watcher.watch(watched_dir).await.unwrap();
    watcher.start(&invalidatable).unwrap();
    let folder = build_root.join("foo/dist");
    create_dir(&folder).unwrap();
    remove_dir(&folder).unwrap();
    sleep(Duration::from_millis(500));
    assert!(invalidatable.calls.lock().is_empty());
}
```

Without the fix it fails with
`Ignored folder creation and removal invalidated [{"foo", "foo/dist"}, {"foo/dist", "foo"}]`.

**Suggested fix**

At `src/rust/watch/src/lib.rs` lines 206 to 220, pass whether the event kind says
the path is a folder:

```rust
let is_folder_event = matches!(
    &ev.kind,
    EventKind::Create(CreateKind::Folder) | EventKind::Remove(RemoveKind::Folder)
);
```

and pass `is_folder_event` to `is_ignored_or_child_of_ignored_path`.
Keep the tests for an uncovered folder still invalidating its parent and for a file
named like the pattern still invalidating itself.
Renames and backends that report only a catch-all kind still use `false` and would
need separate handling.
~~~

[gitignore-match]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/fs/src/gitignore.rs#L112-L117
[notify-create]: https://github.com/pantsbuild/notify/blob/276af0f3c5f300bfd534941386ba2f3b3a022df7/src/inotify.rs#L274-L291
[notify-remove]: https://github.com/pantsbuild/notify/blob/276af0f3c5f300bfd534941386ba2f3b3a022df7/src/inotify.rs#L337-L341
[notify-rename]: https://github.com/pantsbuild/notify/blob/276af0f3c5f300bfd534941386ba2f3b3a022df7/src/inotify.rs#L244-L265
[pants-ignore-syntax]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/docs/docs/using-pants/troubleshooting-common-issues.mdx?plain=1#L65-L74
[pants-ignore-example]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/docs/docs/using-pants/project-introspection.mdx?plain=1#L385-L395
[issue-17642]: https://github.com/pantsbuild/pants/issues/17642
[ai-code]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/docs/docs/contributions/index.mdx?plain=1#L24-L24
[human-composed]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/docs/docs/contributions/index.mdx?plain=1#L48-L48
[discuss-first]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/docs/docs/contributions/index.mdx?plain=1#L14-L18
[bug-template]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/.github/ISSUE_TEMPLATE/bug_report.md?plain=1#L1-L20
[issue-config]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/.github/ISSUE_TEMPLATE/config.yml#L1-L8
[stale-workflow]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/.github/workflows/nudgebot.yaml#L17-L31
[main-watch]: https://github.com/pantsbuild/pants/blob/a8e32526ce3262c0a274f726428e9c53242ea640/src/rust/watch/src/lib.rs#L206-L236
