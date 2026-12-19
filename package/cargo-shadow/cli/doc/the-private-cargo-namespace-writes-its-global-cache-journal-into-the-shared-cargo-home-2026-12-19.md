# The private Cargo namespace writes its global-cache journal into the shared Cargo home

**Unapproved and non-final.**
Written by an agent in the Pi harness,
which named its model `writer`,
at 2026-12-19T00:33:16-05:00.
This record cites no owner acceptance,
rejection or requested edits.
What was done and checked is below;
what remains open is under "What remains unknown".
No source file was changed.

In the command transcripts,
`$S` is a placeholder for the disposable scratch folder prefix under `${HOME}/temp/agent`;
all other text is as printed.

## Answer

Yes.
On disposable Cargo homes the mechanism happens,
and the same mechanism can damage the shared `.global-cache`.
The findings rest on real invocations of `unshare`,
SQLite,
`cargo` and the installed `cargo-shadow`:

- Inside the private namespace,
  `.global-cache` is bind-mounted to an empty tmpfs file,
  while the Cargo home folder that contains it stays shared.
  SQLite writes its rollback journal at the sibling path `.global-cache-journal` in that shared folder,
  while its database locks stay on the private file's inode.
- A transaction that ends normally removes the journal and leaves the shared database untouched.
- A killed transaction leaves the journal in the shared folder.
  An outside `sqlite3` opening the shared database treats that journal as a hot journal and
  rolls it into the shared database.
  In one mechanism arm the file gained trailing private pages while its header still named two pages,
  so `PRAGMA quick_check` returned `ok` but the database was contaminated.
  In the growing-transaction arm `PRAGMA quick_check` returned status 1,
  `database disk image is malformed`,
  with `btreeInitPage() returns error code 11` on tree pages 3 through 52.
- Real `cargo` through the installed `cargo-shadow` 0.1.5-alpha.56 wrote
  `.global-cache-journal` into the shared Cargo home during `cargo metadata --offline`
  while the shared `.global-cache` stayed byte-for-byte unchanged.
  With the journal's unlink delayed by `strace`,
  an outside `sqlite3` running `PRAGMA quick_check` on the shared database while that
  journal existed truncated the seeded 57344-byte shared `.global-cache` to zero bytes.
- Plain `cargo` outside the namespace wrote the same journal name,
  but paired with its own shared database inode,
  and finished with a healthy 57344-byte `.global-cache`.

## The code path under test

This part rests on the producer's source:

- `src/private_build_home_mount_calls.rs:34` (`shared_cargo_home`) uses a non-empty `CARGO_HOME`,
  otherwise `HOME/.cargo`.
- `src/private_build_home_mount_calls.rs:231` (`mount_private_view`) mounts a tmpfs at the private state folder,
  overlays `registry` and `git`,
  and at `src/private_build_home_mount_calls.rs:352` bind-mounts the private
  `state/global-cache` file over the shared `.global-cache` file.
  It does not bind-mount the shared Cargo home folder or the directory over it.
- `src/private_build_home.rs:329` starts `unshare` for the namespace,
  and `src/shim.rs:340` enters it when `CARGO_SHADOW_PRIVATE_CARGO_STATE` is set,
  the command is a private verb and the workspace root holds a `Cargo.lock`.
- rust-lang/cargo at commit `9b86efbd066fbc0df009f59a90147484d8bb00af`
  says at `src/workspace/global_cache_tracker.rs:68` to `:71` that it does not use WAL,
  because WAL needs shared memory Cargo cannot rely on on network mounts.
  At `src/util/sqlite.rs:84` to `:101` (`migrate`) and
  `src/workspace/global_cache_tracker.rs:1662` to `:1675` (`DeferredGlobalLastUse::save`),
  Cargo writes through SQLite transactions,
  whose default rollback journal is `<database>-journal`.

The mechanism probes used `unshare --user --map-root-user --mount --propagation private`
as the brief's probe rule requires.
The shadow itself uses `--map-current-user --keep-caps --propagation unchanged`
and privatizes only the target mounts;
the file-only bind mount and shared parent folder are the same.

## Mechanism probe

Each arm had a shared folder with a valid `.global-cache` SQLite database created with
`PRAGMA page_size=4096; PRAGMA journal_mode=DELETE;`.
The initial database was two pages,
8192 bytes,
SHA-256 `8647465b2ae7d3563c1174fe3b485694046f0b40fbdfcb0a800c04f5766b5935`,
and its untouched `PRAGMA quick_check` returned `ok`.

Inside the namespace the probe ran:

```sh
# package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md
unshare --user --map-root-user --mount --propagation private -- \
  node "$S/mechanism_child.ts" "$S/mechanism/<arm>/shared" \
  "$S/mechanism/<arm>/state" <mode> <rows>
```

The child mounted a tmpfs on `state`,
created an empty `state/global-cache`,
bind-mounted that file over `shared/.global-cache`,
then used Node's SQLite driver on the path `shared/.global-cache`.
It created table `private_control` with 200 rows of 1000 bytes,
committed that setup,
set `PRAGMA cache_size=1`,
opened `BEGIN IMMEDIATE`,
printed whether `shared/.global-cache-journal` existed,
and either updated every row (`UPDATE`) or inserted rows 201 to 1000 (`insert_grow`).
For the normal arm the child waited for one line on standard input and committed.
For the kill arms the outside process read the ready line,
inspected the shared folder,
and sent `SIGKILL` to the child PID it had started.
The outside process then opened the shared database with `sqlite3`.

### Healthy control and normal commit

The untouched shared database's `PRAGMA quick_check` returned `ok`.
The normal-commit arm printed:

```text
# package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md
before: db_size=8192 db_sha=8647465b2ae7d3563c1174fe3b485694046f0b40fbdfcb0a800c04f5766b5935 journal_exists=false quick_check=ok
outside sees: CHILD_READY journal_exists=true journal_size=255496
during transaction: journal_exists=true journal_size=255496
outside sees: CHILD_COMMITTED journal_exists=false
child exit=0 stderr=
after: db_size=8192 db_sha=8647465b2ae7d3563c1174fe3b485694046f0b40fbdfcb0a800c04f5766b5935 journal_exists=false quick_check=ok
```

So the journal appeared in the shared folder during the private transaction and was removed by a normal commit;
the shared database stayed untouched and healthy.

### Killed transaction with equal page counts

The `UPDATE` kill arm printed:

```text
# package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md
before: listing=.global-cache db_size=8192 db_sha=8647465b2ae7d3563c1174fe3b485694046f0b40fbdfcb0a800c04f5766b5935 journal_exists=false
outside sees: CHILD_READY journal_exists=true journal_size=255496
during transaction: listing=.global-cache,.global-cache-journal journal_exists=true journal_size=255496
child exit=null signal=SIGKILL
after kill: listing=.global-cache,.global-cache-journal journal_exists=true journal_size=255496 db_size=8192 db_sha=8647465b2ae7d3563c1174fe3b485694046f0b40fbdfcb0a800c04f5766b5935
outside quick_check stdout="ok"
after outside open: listing=.global-cache journal_exists=false db_size=212992 db_sha=5fe16e7318424a33b547978053757a8dc0ce3a9e2d7e3450f63730a15878ce6a
```

The outside open removed the journal and grew the shared file from 8192 to 212992 bytes.
A later query showed the shared schema was still `shared_control` with its two rows,
and `PRAGMA page_count` still said 2,
so the trailing private journal pages sat past the shared header's page count and
`PRAGMA quick_check` still returned `ok`.
That is silent contamination,
not a clean recovery.

### Killed transaction that made the shared database malformed

The `insert_grow` kill arm printed:

```text
# package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md
before: listing=.global-cache db_size=8192 db_sha=8647465b2ae7d3563c1174fe3b485694046f0b40fbdfcb0a800c04f5766b5935 journal_exists=false
outside sees: CHILD_READY journal_exists=true journal_size=9728
during transaction: listing=.global-cache,.global-cache-journal journal_exists=true journal_size=9728
child exit=null signal=SIGKILL
after kill: listing=.global-cache,.global-cache-journal journal_exists=true journal_size=9728 db_size=8192 db_sha=8647465b2ae7d3563c1174fe3b485694046f0b40fbdfcb0a800c04f5766b5935
outside quick_check status=1 stdout="*** in database main ***\nTree 2 page 52: btreeInitPage() returns error code 11\nTree 2 page 51: btreeInitPage() returns error code 11\n...\nTree 2 page 3: btreeInitPage() returns error code 11" stderr="Error in 2nd command line argument: database disk image is malformed"
after outside open: listing=.global-cache journal_exists=false db_size=212992 db_sha=13c43361806c993ff650cc27dbdaac81050db7c5a985ff6dae3bf284d1193348
```

Every page from 3 through 52 reported `btreeInitPage() returns error code 11`.
This is the same class of damage as the reported `PRAGMA quick_check` failure on 2026-12-19,
caused by an outside process rolling private journal content into the balanced shared database.

### Healthy control: a same-inode hot journal recovers cleanly

The control opened the shared database directly without a private bind mount,
began a transaction that inserted 200 rows with `PRAGMA cache_size=1`,
and was killed by `SIGKILL` while its journal existed.
Here the SQLite locks and the journal belonged to the same shared inode.
The outside `PRAGMA quick_check` restored the database exactly:

```text
# package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md
before: listing=.global-cache db_size=12288 db_sha=964727e0ab2a54bffa0473495d414baf01179b769e11125d26de2da8aad9b248 journal_exists=false quick_check=ok
outside sees: CONTROL_READY journal_exists=true journal_size=9728
during transaction: listing=.global-cache,.global-cache-journal journal_exists=true journal_size=9728
after kill: listing=.global-cache,.global-cache-journal journal_exists=true journal_size=9728 db_size=208896 db_sha=839d68519ca8421dce194fb07715fe4531f228c397fd6540a62e4fae166e6bff
outside quick_check: "ok"
after outside open: listing=.global-cache journal_exists=false db_size=12288 db_sha=964727e0ab2a54bffa0473495d414baf01179b769e11125d26de2da8aad9b248 quick_check="ok"
```

This is the control that must come out healthy,
and it does:
same-inode hot-journal recovery restored the original size,
digest and health.

## Real cargo through the installed shadow

The installed tools reported:

```text
# package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md
cargo-shadow 0.1.5-alpha.56
cargo 1.102.0-nightly (7eba9fe95 2026-12-11)
```

The disposable workspace held `Cargo.toml`,
`src/lib.rs` and `Cargo.lock`;
every Cargo home was a fresh folder under `$S`.
`HOME` stayed the real home for rustup,
and `CARGO_HOME` named the disposable home.
All commands ran offline with `cargo metadata --offline --format-version 1`.

### Plain cargo outside the namespace

Run as `/usr/bin/cargo` with no `CARGO_SHADOW_PRIVATE_CARGO_STATE`,
on a fresh disposable home,
under a Syscall trace:

```text
# package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md
plain fresh exit=0
plain fresh home listing:
-rw-r--r-- 1 user user 57344 .global-cache
-rw-r--r-- 1 user user     0 .package-cache
journal-related trace:
openat(AT_FDCWD, "$S/cargo_home_plain_fresh/.global-cache", O_RDWR|O_CREAT|O_NOFOLLOW|O_CLOEXEC, 0644) = 4
openat(AT_FDCWD, "$S/cargo_home_plain_fresh/.global-cache-journal", O_RDWR|O_CREAT|O_NOFOLLOW|O_CLOEXEC, 0644) = 5
unlink("$S/cargo_home_plain_fresh/.global-cache-journal") = 0
```

Plain cargo writes its journal to the shared folder too,
but its locks are on that same shared database,
and the successful run leaves a valid 57344-byte `.global-cache`.

### Shadowed cargo in its private namespace

Run as `cargo` from the installed shadow link with `CARGO_SHADOW_PRIVATE_CARGO_STATE=$S/cargo_state_shadow`.
On a fresh disposable home the shadow created empty shared `.global-cache`,
`.package-cache` and `.package-cache-mutate` files,
and the real cargo process wrote `.global-cache-journal` in the shared folder:

```text
# package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md
shadow exit=0
shared home listing:
-rw-r--r-- 1 user user   0 .global-cache
-rw-r--r-- 1 user user   0 .package-cache
-rw-r--r-- 1 user user   0 .package-cache-mutate
journal-related trace:
openat(AT_FDCWD, "$S/cargo_home_shadow/.global-cache", O_RDWR|O_CREAT|O_NOFOLLOW|O_CLOEXEC, 0644) = 4
openat(AT_FDCWD, "$S/cargo_home_shadow/.global-cache-journal", O_RDWR|O_CREAT|O_NOFOLLOW|O_CLOEXEC, 0644) = 5
unlink("$S/cargo_home_shadow/.global-cache-journal") = 0
```

The shared `.global-cache` stayed zero bytes because real cargo's writes went to the private bind-mounted file.
On a seeded disposable home holding a 57344-byte valid `.global-cache`
(SHA-256 `e75e8a0b7e0628d99825a166cb0415f41b08c008954980082cbbd585d881f6e6`),
the same run also opened and unlinked `.global-cache-journal` in the shared folder
while the shared database stayed byte-for-byte identical and `PRAGMA quick_check` returned `ok`.

To observe the short journal window from outside,
the next run traced only `openat`,
`unlink` and `unlinkat` and delayed `unlink` entry by 8 seconds with `strace -e inject=unlink:delay_enter=8s`.
An inotify watcher on the shared folder saw `.global-cache-journal` created.
The outside inspection and `PRAGMA quick_check` printed:

```text
# package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md
before: db_size=57344 db_sha=e75e8a0b7e0628d99825a166cb0415f41b08c008954980082cbbd585d881f6e6 quick_check=ok journal_exists=false
watcher sees first journal event: EVENT mask=0x100 name=.global-cache-journal
outside 300ms after journal event: journal_exists=true journal_size=512
outside quick_check while journal exists: "ok"
outside after quick_check: db_size=0 db_sha=e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 journal_exists=false
shadow exit=0 stdout_bytes=1692 stderr="warning: failed to save last-use data\nThis may prevent cargo from accurately tracking what is being used in its global cache. This information is used for automatically removing unused data in the cache.\n\ndisk I/O error\n\nCaused by:\n  Error code 5898: disk I/O error"
after: db_size=0 db_sha=e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 quick_check=ok journal_exists=false
```

The 512-byte journal held the empty private database's initial page count,
so the outside hot-journal rollback truncated the shared seeded database to zero bytes.
The delay changed only when the unlink took effect;
the journal was Cargo's own and appeared in the shared folder without the delay too,
as the trace showed.

## Where SQLite writes while the folder is shared

The namespace binds only the database file `.global-cache`.
The shared Cargo home directory remains shared,
so SQLite creates and removes the rollback journal at `<Cargo home>/.global-cache-journal` in the shared directory.
That journal is not private to the namespace and is not covered by the bind mount.
Its paired locks are on the private tmpfs inode,
so an outside process that opens the shared `.global-cache` sees an unlocked database
beside a hot journal and rolls the journal into the shared file.

## What remains unknown

Later changes on 2026-12-19 close the journal-path mechanism this record found;
the first is described under "The change that closes the journal path" below,
and the gate-reviewed replacement of that whole-home overlay is described under
"The tmpfs Cargo home after the gate review" below.
The unknowns in this section were recorded before those changes and remain open where the later sections say so.

- The cause of the actual 2026-12-19 damage to `~/.cargo/.global-cache` was not investigated directly:
  the real home was not touched.
  The mechanism here can produce both silent trailing-page contamination and
  `PRAGMA quick_check` malformed-database errors,
  and the real-cargo path reproduces the shared-folder journal and outside rollback.
- The frequency of the natural window was not measured.
  Cargo's journal existed briefly in the normal runs,
  and the real-cargo outside rollback used an 8-second delayed unlink to widen the observation window.
  A kill or an outside cargo running inside the natural window was not timed.
- The exact `invalid page numbers` wording reported on 2026-12-19 was not reproduced;
  the mechanism probe produced `database disk image is malformed` with
  `btreeInitPage() returns error code 11` on tree pages 3 through 52.
- No test was made with concurrent outside Cargo processes beyond the single outside `sqlite3` open in the probes.

## Decisions made in this run

No question could be asked,
so the run decided these and records them:

- Use `--propagation private` for the mount probes,
  as the brief's probe rule requires,
  while preserving the shadow's file-only bind mount and shared parent folder.
- Leave `HOME` unchanged and set `CARGO_HOME` to disposable folders,
  because the shadow reads `CARGO_HOME` first and rustup needs the real home for its toolchain.
- Use a local SQLite transaction to reach both normal commit and kill arms,
  and use `strace`'s unlink delay only in the real-cargo observation arm to keep the
  short journal window open for an outside open.
- Make no fix proposal in code,
  as the brief requests.

## Checks

- `mise run lint:monochromatic-lint -- <this record>` ended status 0 with no findings.
- No test suite was run;
  the checks are the mechanism and real-cargo probes recorded in this page.

## The change that closes the journal path

This whole-home overlay was replaced after the gate review described in the last section;
its child-mount bind failed with EINVAL when the shared Cargo home had locked mounts below it,
and its overlay lost a plain `build` folder under the Cargo home to the tmpfs.
A later run on branch `fix/cargo-shadow-private-global-cache-journal`
replaced the file-only bind mounts with an overlay of the whole shared Cargo home.
That run was made at 2026-12-19T00:53:25-05:00.
The overlay's lower layer is a bind copy of the shared Cargo home,
its upper and work layers sit on the tmpfs mounted over the private state folder,
and the upper layer starts with empty `.package-cache`,
`.package-cache-mutate` and `.global-cache` files.
Cargo therefore sees the same Cargo home path and private empty files,
while SQLite creates `.global-cache-journal` beside the private database in the tmpfs upper layer;
nothing it writes for the private database reaches the shared Cargo home,
and an outside process sees neither the private database's locks nor its journal.
Child mounts below the shared Cargo home are saved as bind copies before the whole-home overlay hides them;
a child mount named `registry` or `git` gets its own copy-on-write overlay over its saved copy,
and every other child mount,
such as the shared `build` cache,
is bound back unchanged at its shared path.
The shared home's paths stay unchanged for build fingerprints,
the shared registry and git stay untouched,
and no empty lock or cache file is created in the shared home by the shadow.

Tests added beside this record (`tests/private_cargo_namespace.rs`) drive the built `cargo-shadow` as `cargo`
with a disposable Cargo home seeded with a valid `.global-cache`,
widen the journal window with `strace`'s delayed `unlink`,
and kill the process group while the journal unlink is pending.
One test asserts that a namespaced Cargo leaves no file in the shared Cargo home;
the other asserts that an outside `PRAGMA quick_check` stays `ok` and the shared database bytes stay unchanged
after both a normal namespaced run and a killed one.
Both tests fail with the file-only bind mounts restored and pass after this change;
what still is not known is the cause of the actual 2026-12-19 damage to the real `~/.cargo/.global-cache`,
and concurrent outside Cargo processes beyond the single outside SQLite open remain unmeasured.

## The tmpfs Cargo home after the gate review

A gate review blocked the whole-home overlay for three confirmed faults:
the non-recursive bind and the overlay with a lower folder holding locked child mounts both fail with EINVAL in a user
namespace,
so the namespace could not start with `registry` and `build` mounted below the real Cargo home;
no test put a mount below its disposable Cargo home;
and a plain `build` folder under the Cargo home was hidden by the overlay and lost to its tmpfs.
It also found a colon in the state folder breaking overlay options,
and that the README did not state overlayfs's undefined behaviour when a lower layer changes.
The probes were rerun before the redesign:
the whole-home binary exited 1 with
`could not bind .../shared over .../state/shared-home-lower ... Invalid argument (os error 22)` on a private-namespace
fixture with two bind-mounted child directories,
the earlier file-only binary exited 0 on the same layout,
and the whole-home binary failed a plain-folder build with `Invalid cross-device link`.
The colon state path failed with `could not mount overlay from overlay at .../shared: No such file or directory`.

Cargo's source at commit `9b86efbd066fbc0df009f59a90147484d8bb00af` shows that no setting removes the need for a private
database.
`GlobalCacheTracker::new` (`src/workspace/global_cache_tracker.rs:357`) opens and migrates `$CARGO_HOME/.global-cache`,
`DeferredGlobalLastUse::save_no_error` calls `save_with_gctx` (`src/workspace/global_cache_tracker.rs:1683`),
and `save_with_gctx` calls `gctx.global_cache_tracker()` before `save` checks whether there is anything to write
(`src/workspace/global_cache_tracker.rs:1706`).
`ops/resolve.rs:532` calls `save_no_error` after resolution,
and `workspace/package.rs:395` calls it after downloads.
`cache.auto-clean-frequency = "never"` only disables automatic deletion in `Gc::auto` (`src/workspace/gc.rs:270`) and does
not stop the last-use database writes.

A private tmpfs Cargo home was therefore chosen over the whole-home overlay and over leaving the last-use database
alone:
first a recursive bind of the shared Cargo home is saved under a tmpfs mounted over the state folder,
then a tmpfs is mounted at the shared Cargo home path itself and filled with empty private `.package-cache`,
`.package-cache-mutate` and `.global-cache` files.
Top-level entries from the saved recursive bind are placed into the tmpfs view:
a `registry` or `git` folder,
whether a child mount or a plain folder,
gets its own copy-on-write overlay over the saved copy;
every other shared folder,
including `build` in both its mounted and plain-folder layouts,
is recursively bound live at the same path so build output reaches the shared build folder;
and top-level regular files are copied into the tmpfs so Cargo reads them and writes stay private.
A missing `build` folder is created in the shared home when `CARGO_BUILD_BUILD_DIR` or the shared Cargo config points
under it.
A state folder whose path holds `:`,
`,` or `\` is refused with a message naming the state folder and the character.

The limits that remain are stated in the package README:
top-level entries created in the shared Cargo home after the snapshot are invisible and copied top-level files are a
snapshot;
changes to the lower layer of the `registry` or `git` overlay while mounted are overlayfs undefined behaviour;
and writes to other shared folders such as `build` reach the shared folder.

The integration tests now make the mounted layout for real inside the test's own
`unshare --user --map-root-user --mount --propagation private`:
bind mounts are created at `registry` and `build` below a disposable Cargo home,
then the built shadow runs inside it.
They also test a plain `build` folder layout,
the layout with nothing mounted below the home,
the refusal of a colon state path,
and the journal kill arm in the mounted layout.
With the earlier file-only shadow all five integration tests failed;
with the whole-home overlay the mounted layout and plain build folder tests failed while the two no-child-mount journal
tests passed.
In 12 alternating paired rounds of `cargo metadata --offline` against the released 0.1.5-alpha.56 shadow,
the median new-over-released ratio was 0.922 in the layout with nothing mounted (range 0.612 to 1.348),
0.905 with a plain `build` folder (range 0.739 to 1.130),
and 1.040 with mounted `registry` and `build` (range 0.658 to 1.732).
The full cargo-shadow suite ended status 0 with 1674 tests run across 7 binaries,
1674 passed,
30 skipped.

## The second gate review fixes

A second gate review of `cde1f13d1ec` found three important faults:
the saved recursive bind at `<state>/shared-source` stayed mounted and gave namespaced programs read-write
access to the shared Cargo home;
top-level symbolic links,
FIFOs and sockets made every private verb exit 1,
because they were read through that saved path;
and three behaviours had tests that could not fail.
Its probes were rerun before the fixes:
with `cde1f13d1ec`,
a build script reading `<state>/shared-source` deleted a shared top-level marker and wrote a file
into the shared registry,
and a dangling top-level link made `cargo metadata --offline` exit 1 with
`could not read the Cargo home entry .../state/shared-source/dangling`.

The saved recursive bind is now detached with `umount2(..., MNT_DETACH)` after the private view is placed,
and a build script test tries to delete shared top-level and registry files and write new files through that path;
the shared home stays unchanged.
Top-level entries are planned on the real shared path before the tmpfs hides it:
regular files are staged and copied privately,
symbolic links (including dangling,
relative,
folder and into-home links) are recreated with their target text,
a `registry` or `git` link to a folder is resolved into a copy-on-write overlay lower layer,
folders are bound live or overlaid as before,
and FIFOs,
sockets and other special entries are omitted without stopping the build.
A new test creates each of those entries in a disposable Cargo home and runs a namespaced build.

The three behaviours now have tests that fail when their code is removed:
`registry` and `git` writes from a build script stay out of the shared folders,
a top-level regular file is read from a private copy and its rewrite stays out of the shared file,
and a missing configured `build` folder under the shared home is created and receives the build output.
The configured build folder check now names any literal top-level folder under the shared home from
`CARGO_BUILD_BUILD_DIR` (which wins over the shared config) or the shared config template,
resolves missing parts through a symlinked `CARGO_HOME`,
and creates that folder before planning the view.
Every path placed into overlay options,
the state folder and the lower,
upper and work folders,
is checked for `:`,
`,` and `\` and refused with a message naming the path role and character.
The README now states the remaining limits,
including the hard-link change for a plain build folder,
the tmpfs mode `700`,
snapshot staleness,
and omitted new top-level entries or folders.
The mount-privatization comments and README now say the `MS_PRIVATE` call is defensive because inherited shared
mounts normally arrive as slaves in a user namespace.
