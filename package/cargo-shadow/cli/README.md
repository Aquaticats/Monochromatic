# monochromatic-cargo-shadow

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

A shadow for `cargo`,
modeled on `pnpm-shadow`,
that keeps every `Cargo.lock` satisfying its manifests under the trust policy in `rust-catalog.toml`.
It also holds the repository's Rust catalog tools (`install`,
`update`),
which used to be the TypeScript package `package/dependency-catalog/cli-rust-update`.
Run `cargo-shadow install` over a repository to check and repair its lockfiles,
or link the binary first on `PATH` as `cargo` so every cargo command does that before cargo runs.
Design and decisions:
[`doc/decision/rust-dependency-catalog.md`](../../../doc/decision/rust-dependency-catalog.md),
[`doc/planning/cargo-shadow-update.md`](../../../doc/planning/cargo-shadow-update.md).

## The C library the Linux archive needs

The two GNU Linux archives of this tool (`linux-x64` and `linux-arm64`)
are built on the Ubuntu 24.04 runners of its release job,
so they are linked against glibc 2.39 and start on a host with glibc 2.39 or newer
(`doc/decision/container-base-distro.md`,
section "Shipped release binaries keep their glibc floor",
which records `ldd --version` in `docker.io/library/ubuntu:24.04` printing glibc 2.39).

On Alpine and other musl systems,
use the static `musl` archives for `linux-x64-musl` and `linux-arm64-musl`.
The first release with both static archives is `0.1.5-alpha.48`.
Older versions ship GNU archives only.
If your lock selects one of those versions,
run `chromapm update cargo:monochromatic-cargo-shadow` before installing.
See [the published versions and checks](../../../doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md).

## Why it exists

The catalog's `>=` ranges are raised by `catalog:tighten` and rendered into the manifests by `pants --no-pantsd export-codegen //:sync.files`;
nothing regenerated the lockfiles.
A lockfile its own manifest refuses is rewritten by the next plain cargo run,
through cargo's own resolver,
past the release-age and trust policy.
pnpm solves the same problem with `verifyDepsBeforeRun: install` (its default):
"Automatically runs install if `node_modules` is not up to date" ([pnpm settings][pnpm-build],
read 2026-11-03),
and with `frozenLockfile`,
which defaults to true in CI when a lockfile is present
([pnpm settings][pnpm-store],
read 2026-11-03).
The shadow does both for `Cargo.lock`.

## Two modes, one binary

Started as `cargo` (the toolchain plan links it as `.cache/cargo-shadow-bin/cargo`),
it is the shadow.
Started under any other name it is the catalog CLI:
`install`,
`update`,
`--help`,
`--version`.

The binary is named `cargo-shadow` (the owner kept the name,
matching `pnpm-shadow` and `search-shadow`),
so cargo itself also runs it as the subcommand `cargo shadow <command>` (cargo runs any `cargo-<name>` executable on PATH).
The shadow drops the leading `shadow` word,
so `cargo shadow install` and `cargo-shadow install` mean the same.
That is a feature,
not a hazard:
the plugin name is not a command the shadow itself recognizes,
so it passes through to the real cargo,
which finds the binary.

## The name the started program shows

The program this crate starts is started the way every shadow of this family starts one:
through a symbolic link whose own name is the tool's name,
in a folder made for that one start,
pointing at the open descriptor of the file that was checked.
The kernel names a process after the last segment of the path as written,
so the process is called `cargo` there (`/proc/<pid>/comm`),
`pgrep cargo`,
`pkill cargo` and `killall cargo` find it,
and a process list shows its name;
the link still opens the checked file,
so the program that runs is the one that was checked.
`argv[0]` is the name the caller used,
so the program's own messages name it the way a person typed it (issue 6779).

A machine that gives the start no folder this account may write in falls back to the descriptor path itself,
which runs the same file and shows the descriptor's number as the name;
the process is then found by its command line
(`pgrep --full --exact "cargo <the arguments>"`).
Only a folder this account owns is used:
a folder that another account owns,
with mode `0700` or any other,
is passed over as the next candidate is tried,
because that folder's owner could replace the start folder and the link inside it.
A start that runs the tool as a child removes its folder when the real tool has finished;
a start that replaces the shadow's own process cannot,
and the next start removes a folder older than a minute.
A name in that folder that is a symbolic link is left alone,
and nothing in the folder it leads to is removed:
the sweep removes only a real folder this account owns and names like a start folder.
It reads a name's own record before it opens anything,
and it never opens a name whose own record is not a folder,
so a named pipe there is left alone rather than waited on.
A name that is a folder when its record is read and is swapped for a pipe before the open is still waited on:
only a process of this same account can make that swap,
and the doc of `open_start_folder` in `src/shadow_identity/start_name_directory.rs` says why the open does not refuse it.

What the route gives up against the release before it:
the link is a name in a folder this account owns,
so a process running as the same account could replace it in the instant between its creation and the start.
That instant was measured at 191 to 299 microseconds for a start that replaces the shadow's own process and
324 to 491 microseconds for one that starts the tool as a child,
ten rounds for each under a tracer,
which stops the traced process at every call and so makes each reading longer than it is
(`package/search-shadow/cli/doc/start-names/start-folder-life-arms.txt`).
That release started the tool through `/proc/self/fd/<n>` itself,
which no name can change.
Against another account the route gives up nothing:
a folder that is not this account's own is never used.
The lanes,
the kernels and the cost are measured in `package/search-shadow/cli/doc/start-names/` and explained in
`doc/troubleshooting/a-process-is-named-after-the-last-segment-of-the-path-its-start-was-given.md`;
the code is `src/shadow_identity/start_name_directory.rs`,
one of the nine files this crate carries byte for byte with the other two shadows.

## What the shadow does before cargo

For a command that resolves dependencies it runs the install step for the Cargo workspace that holds the working directory
(`-C <dir>` and `--manifest-path` move that place),
and then runs the real cargo with the arguments as typed.
The step edits no argument of its own accord;
the one place the shadow adds an option to your command is the `--locked` described below for an operational failure.
Outside a repository with a `rust-catalog.toml`,
and in a workspace without a `Cargo.lock`,
it does nothing.

**Known issue**:
the added `--locked` also reaches `cargo fetch`,
so the fetch its own advice names fails on an uncached crate
([issue 7213](https://github.com/Aquaticats/Monochromatic/issues/7213)).

A stale lockfile is repaired offline before cargo builds and runs the program:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cargo-shadow/cli/asset/readme/shadow-fixes-lockfile-before-cargo.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/shadow-fixes-lockfile-before-cargo-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/shadow-fixes-lockfile-before-cargo-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/shadow-fixes-lockfile-before-cargo-still-light.svg">
<img src="asset/readme/shadow-fixes-lockfile-before-cargo-animated-light.svg" width="1024" height="332" alt="Terminal recording: cargo run --offline --quiet through the cargo-shadow link repairs the stale Cargo.lock and runs the app.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The scenario's sample files place the install,
update and run repositories under `~/example-repo`,
the lean checkout under `~/Projects/demo`,
and date the lean record before the first prompt.
The install,
update and run recordings print the container's `no delegated control group` notice
because the container has no user manager;
[Limits](#limits) describes that weaker containment.

### The last-use database check

Before a cargo command runs,
the shadow checks Cargo's SQLite last-use database in its own process,
`$CARGO_HOME/.global-cache` or `$HOME/.cargo/.global-cache`.
This check runs before a Pi run enters its private Cargo namespace,
and a process inside that namespace carries `CARGO_SHADOW_PRIVATE_NAMESPACE_ACTIVE`
and skips the check,
so it never reads the private `.global-cache` inside the private tmpfs Cargo home.

A missing database is left missing,
without creating its lock file.
An existing database is opened only when it is a regular file,
without waiting,
so a named pipe or device at `.global-cache` is left alone with a warning line.
A journal beside the database is opened by SQLite only when it is absent or a regular file;
a named pipe or link at `.global-cache-journal` is refused with a warning before SQLite can open it.
The read-only SQLite open leaves a journal and database byte-for-byte untouched;
a database SQLite will not read because its journal needs rolling back is left alone with no line,
and Cargo's next open rolls it back.

Otherwise the check compares the database's device,
inode,
size,
modification time and change time with the record at `$CARGO_HOME/.cargo-shadow-global-cache-verified`.
A match skips the SQLite read and takes no lock.
On a mismatch it takes only Cargo's `.package-cache` lock,
the `DownloadExclusive` lock Cargo's global cache tracker requires
(`src/workspace/global_cache_tracker.rs:364` at `9b86efbd066fbc0df009f59a90147484d8bb00af`),
without waiting,
and checks again under that lock.
A held lock is the normal state of a running Cargo and prints nothing.
Unsupported locking,
an NFS mount and a read-only Cargo home are treated as Cargo's own `src/util/flock.rs` and `src/util/cache_lock.rs`
treat them:
the check runs without taking the lock and prints no lock warning.
When such a skipped lock meets a healthy database it prints nothing;
when it meets a damaged database it leaves the database in place and prints one warning line,
because deletion happens only under the held lock.

The read-only SQLite connection sets its busy timeout to zero and runs `PRAGMA quick_check`.
SQLite errors are never turned into a read-write open.
Only `SQLITE_CORRUPT`,
`SQLITE_NOTADB`,
or a `PRAGMA quick_check` row other than `ok` removes the database.
When it is removed,
the journal `.global-cache-journal` goes first and the database second,
only while the lock is held and only when the path still names the assessed device and inode,
so a replacement file is not deleted unseen and a stop between the removals leaves the damaged database
for the next check.
Neither a healthy,
missing,
locked,
busy nor recovering database is deleted.
A database that cannot be opened,
a non-damage SQLite error and a failed journal removal leave the database in place.
The check does not stop cargo and does not wait on a pipe,
a device or a held lock.

The check prints one line on standard error when it removes a database,
beginning `cargo-shadow: removed damaged Cargo last-use database`,
and one warning line when it refuses with a non-damage failure,
a failed deletion or a damaged database without a lock,
beginning `cargo-shadow: warning: left`,
naming the database path and the condition or SQLite's words.
A healthy or missing database,
a held Cargo lock and a journal waiting for rollback print nothing.
SQLite's `PRAGMA quick_check` report holds many rows in one value;
every line that prints SQLite's words leaves SQLite's database heading out
and names the first damage row SQLite printed and how many more damage rows followed.
The removal line ends by saying that Cargo makes a fresh database on its next save.
A closed standard error is ignored so writing the line cannot abort the shadow.

After a healthy check the shadow records the database's device,
inode,
size,
modification time and change time in `$CARGO_HOME/.cargo-shadow-global-cache-verified`.
The record is read only when it is a regular file,
within the length of its identity line,
and is written only to a regular file and never through a symbolic link.
A later command whose database has the same identity skips the SQLite read and Cargo's lock.
A write or replacement that changes any of those fields runs the check again;
a same-size in-place write within the filesystem's timestamp quantum can keep them equal.
The record is removed with the database.
A command that enters the private Cargo namespace neither writes nor removes this record,
so it leaves the shared Cargo home unchanged.
The measurement of what the check adds to a cargo command is in
[the cost of the last-use database check](./doc/the-cost-of-the-cargo-last-use-database-check-2026-12-19.md).

### A private package-cache lock for a run's build commands

When `CARGO_SHADOW_PRIVATE_CARGO_STATE` names a folder,
which the subagent driver sets to `cargo-shadow-private-cargo-state` in the run folder,
build-like verbs such as `build`,
`check`,
`test`,
`clippy`,
`doc`,
`metadata` with dependency resolution,
`nextest`,
`rustc`,
`rustdoc` and `dylint` re-execute inside a user and mount namespace under
`unshare --user --map-current-user --keep-caps --mount --propagation unchanged`,
then drop capabilities with `setpriv`.
The shared Cargo home keeps its path,
so build folder fingerprints stay the same,
while inside the namespace a private tmpfs is mounted at that path:
first a recursive bind of the shared Cargo home is saved under a tmpfs mounted over the state folder,
then the shared path becomes a tmpfs home holding empty private `.package-cache`,
`.package-cache-mutate` and `.global-cache` files.
SQLite's rollback journal for the private `.global-cache` database is created in that tmpfs beside the private database,
so no database or journal write reaches the shared Cargo home.
Cargo runs with `CARGO_NET_OFFLINE=true` in that namespace;
`fetch`,
`update`,
`add`,
`remove`,
`vendor`,
`package`,
`publish`,
`info` and other online or registry-writing verbs stay on the shared Cargo home and its lock.
The state tmpfs and private home leave no files in the state folder after the command ends.

The private home is populated from a plan resolved on the real shared path before the tmpfs hides it,
and the saved recursive bind is detached with `MNT_DETACH` once the view is built,
so no namespaced path can reach the shared home through it.
A folder named `registry` or `git`,
whether a child mount,
a plain folder,
or a symbolic link to a folder,
becomes a copy-on-write overlay over its resolved shared copy;
every other shared folder,
including `build` whether it is a child mount or a plain folder,
is recursively bound live at the same path so Cargo's build output reaches the shared build folder;
and every top-level shared regular file is copied into the private home so Cargo can read `config.toml` and `credentials.toml` without writing them shared.
Top-level symbolic links are recreated with the same target,
including dangling,
relative and into-home links;
FIFOs,
sockets and other special entries are omitted from the view.

A configured build directory under the shared home creates its literal top-level folder in the shared home before the view is planned.
`CARGO_BUILD_BUILD_DIR` takes precedence over the shared Cargo config,
and a `CARGO_HOME` spelled through a symbolic link resolves to its real path.
A build folder that does not exist is created only when that configured directory points under it.

Limits of this view:

- The recursive bind is a snapshot of the shared Cargo home's top-level entries:
  entries created there after the namespace starts are invisible to the namespaced command,
  and changes to a copied top-level file after the snapshot are not seen.
  New top-level entries written by a namespaced Cargo command land in the private tmpfs and disappear when it ends.
- A missing top-level build folder is created before the view only when the configured build directory resolves under the shared home with a literal first folder name;
  a relative build directory or a first component holding Cargo's placeholder is not pre-created.
  An absent `CARGO_TARGET_DIR` or another new folder under the home is not pre-created and its writes land in the private tmpfs.
- When `build` is a plain folder under the home,
  `build` is a separate bind mount in the namespace,
  so Cargo's uplift into the target directory may copy instead of hard-link and a no-op build may change the executable's inode;
  on a host where the build folder is its own filesystem,
  both plain and namespaced builds report one link.
- The private home is a tmpfs mounted with mode `700`,
  not the shared home's original mount and permissions.
- The `registry` and `git` overlays read their lower layer from the shared folder;
  changing a lower layer while an overlay is mounted has undefined behaviour in overlayfs
  (`Documentation/filesystems/overlayfs.rst`,
  "Changes to underlying filesystems").
- Every path placed into overlay mount options,
  the state folder and the overlay lower,
  upper and work folders,
  is refused with a message naming the path and the character when it holds `:`,
  `,` or `\`.
- Writes to shared folders other than `registry` and `git`,
  including `build`,
  reach the shared folder.

If mountinfo reports the deepest mount holding the state folder or the shared Cargo home as shared,
the shadow calls `MS_PRIVATE` on that mount without recursive descent.
In a user namespace inherited shared mounts normally arrive as slaves,
so this is defensive;
inherited worktree mounts keep their propagation and follow the host's unmounts (issue 6992).
Without the variable,
or with `--help` or `--version`,
the shadow keeps the shared Cargo home and its old behaviour.

The lockfile it reads is the one your cargo command resolves:
the workspace's own for a crate whose folder is the catalog root,
for a member of a workspace whose root is the catalog root,
and for the root of such a workspace,
and the crate's own for a crate that the root workspace's `exclude` list keeps out of itself.

The install step:

- A lockfile that satisfies its manifests is left byte for byte as it is.
- A stale lockfile is updated offline,
  keeping every locked release the manifests still allow (`cargo update --workspace --offline`,
  then `cargo metadata --locked --offline` confirms).
- Every registry version the update newly locked is checked against the release-age and trust policy,
  and so is every version already in the lockfile that the policy covers:
  all of them when `trustLockfile = false` (pnpm's default),
  the ones new since the base revision when `trustLockfile = true` (the repository's setting).
  This runs on every local (not frozen) install,
  as pnpm's lockfile verification runs on every install that is not frozen
  (`pnpm11/installing/deps-installer/src/install/mutateModules.ts:314-343`).
- A release the policy refuses is set aside:
  the lockfile is changed to the newest older release that passes and fits the manifests (`cargo update --package <name>@<version> --precise <older>`),
  one line names both releases,
  and cargo runs.
  This is what pnpm does with `minimumReleaseAge` (its resolver picks the newest release older than the cutoff;
  `resolving/npm-resolver/src/pickMatchingVersion.ts`,
  `pickRespectingMinReleaseAge`),
  and the owner's decision of 2026-11-03 for a committed lockfile:
  a merge that brings `serde 1.0.230` published three hours ago under a one day limit gives `serde 1.0.229` in `Cargo.lock`,
  and a trust downgrade gives the earlier release with the earlier trust level.
  The refused release never runs;
  the older copy does.
  Under `trustLockfile = true` this fires for the versions new since the base revision;
  a local run's base is the upstream branch of the current branch (`@{upstream}`,
  else `origin/main`,
  else `origin/master`,
  else `HEAD`),
  so a merge that is committed but not pushed is still new,
  and CI keeps `HEAD` (or `CARGO_SHADOW_TRUST_BASE`,
  which wins everywhere).
  The release age and the trust policy both apply to those versions,
  on the local and the frozen path.
- If no older release passes and fits,
  the refusal stands:
  nothing is left changed and your cargo command is not run.
  That is the only case in which the step stops the command because of the policy,
  local or frozen.
- In CI (`CI` set to anything but empty,
  `0` or `false`),
  or when the user's own command carries `--locked` or `--frozen`,
  the install is frozen:
  a failed lockfile check stops the step.
  The shadow lists the affected roots and shows the command and first Cargo reply.
  [A configuration error][frozen-diagnostic] can stop Cargo before it knows whether a lockfile is stale.
  A release the policy refuses stops the command.
  The frozen step leaves the lockfiles as it found them.
  That is `pnpm install --frozen-lockfile`.
  In CI the check also drops `--offline`,
  because a fresh runner has no cached registry index,
  unless your own command asked cargo to stay offline (`--offline`,
  `--frozen`,
  or `CARGO_NET_OFFLINE=true`).
- A command that asked cargo to stay offline (any of those three,
  read before any `--`) keeps the wrapper's own cargo calls offline in CI too,
  and its policy lookups read only the local history cache under `.cache/cargo-shadow/crates-io/`.
  A crate whose history the cache does not list is a registry lookup failure,
  which the operational-failure rule below warns about and answers with `--locked`;
  it is never fetched,
  and a partial cache is never read as a pass.
  The publish-time list,
  the yanked list and the owner list are not cached,
  so an offline command cannot check the release age and knows of no yanked release or listed owner
  (see `doc/an-explicitly-offline-command-keeps-the-wrapper-off-the-network.md`).
- For an explicit `cargo-shadow install --frozen-lockfile` over multiple workspaces,
  the cold roots can [reuse Cargo's compiler version check][frozen-compiler].
  Each still gets a separate locked check.
  The shadow asks Cargo to use a private build directory inside Cargo home for that install.
  It removes the directory on return and never reuses it on another install.
  Killing the process can leave that directory behind.
  Workspaces with an existing `target` directory,
  a `[build]` table or a configuration include keep their usual settings.
  Explicit compiler,
  cache and directory choices also take precedence.
  When the shadow cannot confirm the configuration or create its directory,
  Cargo chooses its own directory as usual.
- When the step fails for an operational reason (no network,
  a registry lookup that fails,
  a cargo error,
  an unreadable catalog,
  a base-revision lockfile the read could not answer for),
  or a frozen step finds a stale lockfile,
  it prints a warning naming what failed and why,
  and then runs your cargo command with `--locked` added (before any `--`) unless you already passed `--locked` or `--frozen`;
  the warning says so.
  This is pnpm's behavior:
  for `verifyDepsBeforeRun: install` pnpm says "If that install fails,
  for example because the store is read-only or there is no network,
  pnpm prints a warning and runs the command anyway" ([pnpm settings][pnpm-build],
  read 2026-11-03).
  pnpm can do that because `pnpm run` never rewrites the lockfile;
  cargo does rewrite a stale lock,
  so the faithful form of "run it anyway" is `--locked`:
  cargo runs when the lock is current and stops with its own lock error when the lock would change.
  `--locked` keeps cargo from rewriting the lock;
  it does not check publisher trust,
  which is why a local policy refusal stops the command instead.

### The fast path

The check is on every cargo call,
so it resolves nothing when nothing changed.
After a pass,
the step saves a SHA-256 digest and file identity for the lock and each workspace manifest
(members and path dependencies) in `.cache/cargo-shadow/stamps/`,
in a file named from the crate directory after escaping `%` as `%25` then `/` as `%2F`,
so every crate directory has its own stamp file (`package/a/b` is `package%2Fa%2Fb.json`,
where the older naming made `package/a/b` and `package/a__b` both `package__a__b.json`).
A stamp written under an older name is never read:
a crate whose name changed takes the authoritative check once and writes a stamp under the new name,
and an old file that no crate names any more is left in the directory unused.
An in-place rewrite can retain the same timestamps,
inode and size on ZFS.
Reading the bytes catches that edit without starting Cargo.
The first run after an upgrade rechecks a stamp that lacks digests.
That stamp certifies one thing:
the lockfile satisfies its manifests.
It says nothing about the policy,
so a call takes the fast path only when the stamp is fresh and the policy check of the same mode,
the same settings and the same base revision has passed for this exact lockfile text
(a remembered pass under `.cache/cargo-shadow/verified/`).
Otherwise the policy check runs again and only the staleness check (a cargo call) is skipped.
A missing stamp,
an unreadable file or any difference runs the authoritative check again.
The Git ignore guard runs whenever the call will do policy or lock-writing work:
when the stamp is missing or stale,
when the remembered policy pass is missing for this mode,
the same settings or the moved base,
or for `cargo update` and `cargo generate-lockfile`.
Only the true fast path skips it,
so the ignore guard starts no Git process on such a cargo call.
A fresh stamp whose remembered policy pass is missing for a moved base or changed settings rechecks the policy without
another `cargo metadata` call,
because the stamp already names the same lockfile and manifests.
Limits:
a change to `.cargo/config.toml` `[patch]` tables,
or a change to a manifest outside the recorded list is not noticed until a recorded file changes,
a change to Git's ignore rules is not noticed while a crate takes the true fast path with its lockfile,
manifests,
remembered pass and base unchanged,
and the remembered pass is keyed by the commit the base resolves to,
so a base that moves is a different base.
The base is read from the repository's files without starting git
(owner rules of 2026-11-01:
"Invoke real git as rarely as possible."
and "embed instead of spawning"):
`HEAD`,
including a linked worktree's own directory and its `commondir`,
`branch.<name>.remote` and the first `branch.<name>.merge` from the system,
user and repository configuration,
the fetch refspecs of the remote,
the remote-tracking reference from loose files or `packed-refs`,
and the type of the object it names,
from a loose object header or a pack index and pack entry.
The configuration is read with the lexer of Git's `config.c`
(a comment never continues onto the next line,
a quoted subsection runs to its closing quote,
a key without `=` has no value),
in Git's order:
the system file,
the XDG or home file,
`~/.gitconfig`,
the repository's own `config`,
and,
when that file turns `extensions.worktreeConfig` on,
the working tree's own `config.worktree`
(`git-config(1)`,
FILES and EXTENSIONS;
`git-worktree(1)`,
CONFIGURATION FILE:
the file is `$GIT_DIR/config.worktree`,
which is the shared directory for the main working tree and `$GIT_COMMON_DIR/worktrees/<id>/` for another,
and it is read after `config` and overrides it).
Git reads the extension from the repository's own `config` alone
(`setup.c` reads that one file's format,
and a global `extensions.worktreeConfig` leaves the file unread),
so an `extensions.*` variable in any other file is still Git's to judge,
and so are `core.bare` and `core.worktree` read from the working tree's own file.
A `config.worktree` that cannot be read or parsed is Git's to judge as well,
and the reader says which file it was.
When the reader declines the default base,
it says so on standard error with the file it read and the setting that made it decline,
so a run that starts Git can be explained from its own log.
When `CARGO_SHADOW_TRUST_BASE` names a full SHA-1 commit,
the same reader checks its loose or packed contents.
[A warm lookup in a supported repository](./doc/an-explicit-commit-id-and-the-cost-of-verifying-it-2026-12-14.md)
needs no Git process to verify that ID.
For a revision expression,
abbreviated ID,
tag or unconfirmed object,
`git rev-parse --verify` checks that exact revision.
This explicit lookup preserves the existing quiet fallback.
If verification fails,
the shadow reports the failure without choosing another base.

For the default local choice,
one `git cat-file --batch-check` answers all candidates when the reader encounters
a configuration `include` or `includeIf` in any of the configuration files,
an `extensions.*` variable this reader does not follow (reftable,
other object formats,
extensions it has never seen,
and any extension in a file other than the repository's own `config`),
a repository format other than 0 or 1,
a `GIT_DIR`,
`GIT_COMMON_DIR`,
`GIT_WORK_TREE`,
`GIT_NAMESPACE`,
`GIT_CONFIG*`,
`GIT_CEILING_DIRECTORIES`,
`GIT_DISCOVERY_ACROSS_FILESYSTEM`,
`GIT_OBJECT_DIRECTORY`,
`GIT_ALTERNATE_OBJECT_DIRECTORIES`,
`GIT_REPLACE_REF_BASE`,
`GIT_NO_REPLACE_OBJECTS` or `GIT_REF_PARANOIA` variable,
a symbolic-link `HEAD` or reference (`core.preferSymlinkRefs`),
a reference outside `refs/heads`,
`refs/remotes` and `refs/tags` (worktree-private references),
an invalid,
negative or unusual fetch or push refspec of any remote,
a `remote.*` or `branch.*` key that is written without a value,
is not a boolean where it must be,
or has no class here,
a missing upstream of the remote `.` (Git expands such names),
a repository,
`.git` entry or Git directory that another user owns,
or a `.git` link (Git's own safe-directory decision,
inspected with `lstat`),
an empty `commondir`,
a Git that cannot report its system configuration,
a symbolic reference where a commit is expected,
an object that is not seen to be a whole commit accepted by Git's commit parser,
rebuilt from the pack when Git stored it as one offset delta over a complete commit of the same pack
(a tag,
a malformed `parent` line,
a zlib stream without its end,
a pack that disagrees with its index,
a non-regular file,
a missing object,
a delta whose base is named by object or is itself a delta),
`objects/info/alternates`,
`info/grafts` or a `refs/replace/` reference,
a legacy `remotes/` or `branches/` remote file,
and a short name that a tag or branch shadows (`origin/main`),
or that also resolves through `refs/remotes/<name>/HEAD`.
A commit Git stored as differences from another object,
and stored as one offset delta whose base is a complete commit of the same pack,
is confirmed from the pack alone:
the base's whole stream and the delta's whole stream are inflated within the reader's size bound,
the delta is applied,
and the result must be a whole commit Git's parser accepts whose SHA-1 is the name the index lists.
That case starts no Git process to answer the object's type.
Every other delta leaves the answer to Git:
a base named by object (`REF_DELTA`),
a base that is itself a delta,
a stream that does not end or holds fewer bytes than its header declares,
a result above the reader's size bound,
and a rebuilt body that is not a well-formed commit of that name.
When the answer is left to Git,
the warning names the object,
the pack file,
the byte offset and the delta type,
and the batch result decides whether to use the commit.
A [delta warning](../../../doc/troubleshooting/cargo-shadow-packed-delta-commit.md) by itself calls for no repair.

The system configuration is the file the Git that will answer reports (`git var GIT_CONFIG_SYSTEM`):
that one question is a Git start,
asked once per Git program and remembered in `.cache/cargo-shadow/git-system-config`
(keyed by the program's canonical path,
size and modification time);
a Git that cannot report it makes the reader decline.
The reader is tested against git itself
(`src/git_differential_tests.rs`:
each case builds a disposable repository with an isolated home,
asks `/usr/bin/git` which base it chooses,
and requires the reader to decline or to agree;
`src/git_fallback_tests.rs` runs the whole choice,
fallback included,
with the same Git and home).
When the batched start stops before every candidate was answered,
each candidate is asked on its own,
so an unanswered query is never read as a missing revision.
Measured on 2026-11-03 (a throwaway repository with an upstream,
`cargo metadata --offline` through the release binaries,
4 arms alternated per round,
40 rounds each,
medians in ms with the standard deviation):
with `git` on PATH being the system git,
cargo alone 40.9 (2.6),
the build that started git 44.7 (2.1),
this build 43.2 (2.2) and the same build again as the control 43.1 (2.3);
with `git` being the repository's wrapper in front of the system git,
cargo alone 40.0 (1.4),
the build that started git 45.8 (1.6),
this build 42.0 (2.1) and its control 41.3 (1.8).
The saving is 1.5 to 4 ms per call;
the control arms agree within a quarter of a millisecond.
The figures in the list below were measured before this change.

Measured on 2026-11-03 in a throwaway worktree (release build,
up-to-date workspaces,
alternating arms,
20 to 30 runs each,
a second direct arm as the same-binary control):

- `cargo metadata --offline --format-version 1` in `package/pnpm-shadow/cli`:
  direct 33.4 ms (sd 1.7) and 33.1 ms (sd 1.4),
  through the shadow 34.4 ms (sd 1.6).
  The shadow added about 1.2 ms.
- The same in `package/music-player/android-app/rust` (the largest lockfile):
  direct 114.9 ms (sd 5.5) and 114.7 ms (sd 5.5),
  through the shadow 117.1 ms (sd 7.9).
  The shadow added about 2.3 ms,
  inside the run-to-run spread of the control arms.
- `cargo metadata --no-deps` (not a resolving command,
  so the shadow only starts and execs):
  about 0.7 to 1.1 ms added to 14.5 ms.
- What the stamp avoids:
  `cargo update --workspace --locked --offline` took 72 ms (sd 2.3) in `package/pnpm-shadow/cli` and 221 ms (sd 5.6) in the android-app workspace,
  on every call.

## Which commands trigger the install step

Read from `cargo --list` and `cargo --help` of cargo 1.101.0-nightly (3960fa69b 2026-10-12),
then measured:
in a workspace whose lock lacked a dependency its manifest declares,
each of these rewrote the lock,
and these did not.

Install step first (they resolve dependencies),
with aliases:

- `build` (`b`),
  `check` (`c`),
  `clippy`,
  `doc` (`d`),
  `run` (`r`),
  `test` (`t`),
  `bench`,
  `fix`,
  `fetch`,
  `metadata`,
  `tree`,
  `vendor`,
  `rustc`,
  `rustdoc`,
  `package`,
  `publish`,
  `info`.
- Measured to rewrite the lock:
  `check`,
  `build`,
  `metadata`,
  `tree`,
  `fetch`,
  `clippy`,
  `doc`,
  `vendor`,
  `package`,
  `rustc`,
  `rustdoc`,
  `test`,
  `bench`,
  `info`,
  `nextest`,
  `dylint`,
  `ndk`.
  `run` and `fix` stopped on their own errors in the fixture (no binary target,
  nothing to fix) before a write could be observed;
  they run the same build path.
- Installed cargo plugins that compile the workspace:
  `nextest`,
  `dylint`,
  `miri`,
  `mutants`,
  `mutants-parallel`,
  `mutants-gate-slot`,
  `fuzz`,
  `ndk`,
  `ndk-test`,
  `bloat`.
- `metadata --no-deps` resolves nothing (measured:
  lock kept),
  so it passes through even if the private build home is unavailable.

Answered as the pnpm commands they stand for:
`update` and `generate-lockfile` (next section).

Warn after cargo,
never block:
`add`,
`remove` (`rm`).
After a successful run the shadow reads the nearest `Cargo.toml` (or the `--manifest-path` one) and warns on standard error about each dependency that is not `workspace = true`,
`path` or `git`,
the way `pnpm-shadow` warns about specifiers that are not `catalog:`.
The warning names `pants --no-pantsd export-codegen //:sync.files`,
which adopts the literal into `rust-catalog.toml`.

Straight to cargo,
nothing done (measured to keep the lock,
or no workspace involved):
`fmt`,
`clean`,
`locate-project`,
`pkgid`,
`read-manifest`,
`verify-project`,
`config`,
`new`,
`init`,
`search`,
`login`,
`logout`,
`owner`,
`yank`,
`install`,
`uninstall`,
`report`,
`version`,
`help`,
`about`,
`binstall`,
`deny`,
and every unknown word (including aliases from `.cargo/config.toml`).
A help or version word before `--` (`-h`,
`--help`,
`-V`,
`--version`) cancels everything,
and everything after `--` belongs to the program cargo runs.
The command word is found past a leading `+toolchain` and past the value-taking global options `-C <dir>`,
`--color <when>`,
`--config <kv>`,
`-Z <flag>` and `--explain <code>`.
After a successful `cargo --version` or `cargo --help` the shadow prints on standard error one line naming itself and
the real cargo for a version request,
or a short section with that line for a help request,
the way `pnpm-shadow` does.
Standard output stays byte for byte what cargo printed.

## Mapping `cargo update` to `pnpm update`

The owner's rule (2026-11-03):
`cargo update` under the shadow behaves like `pnpm update`,
pnpm's own policy-aware command
([pnpm update][pnpm-update],
[pnpm install][pnpm-install],
read 2026-11-03);
cargo's resolver never chooses freely.
Each flag maps to the nearest pnpm behavior:

- `cargo update` (no names) is `pnpm update`:
  the full catalog update of this workspace.
  Each crate root is re-resolved with `cargo -Zunstable-options generate-lockfile --publish-time <now minus minimumReleaseAge>`
   (only `generate-lockfile` accepts `--publish-time`),
  crates exempt from the release age move to their newest release,
   every newly locked version is checked,
  and a version the policy refuses is set aside for the newest older release in the same caret class that passes
   (`cargo update --package <name>@<version> --precise <candidate>`,
  in at most five rounds).
  Everything is kept only when nothing is refused;
  otherwise every lockfile is restored.
- `cargo update <name>` or `-p <name>` is `pnpm update <name>`:
  cargo runs the command as typed,
  then the same checks and set-aside apply.
- `--recursive` is `pnpm update <name> --depth Infinity`:
  cargo's resolver picks which dependencies move,
  then the policy decides.
- `--precise <version>` is `pnpm update <name>@<version>`:
  still subject to the policy,
  so a refusal fails and nothing is set aside in its place.
  pnpm refuses it for a package that is not a direct dependency (`ERR_PNPM_UPDATE_VERSION_ON_INDIRECT_DEP`),
  and so does the shadow.
- `--breaking` is `pnpm update --latest`:
  cargo's own breaking update runs
  (it rewrites the requirements in the manifests as well as the lockfile,
  so the manifests are part of the transaction:
  a refusal or a dry run puts them back with the lockfiles,
  while a manifest another process changed meanwhile is left alone with a warning;
  the manifests are journaled,
  so a killed run is recovered for them too;
  and a failure of the `file-enforcer` sync after the catalog write restores the catalog,
  the manifests and the lockfiles),
  then the policy decides,
  and then the same thing pnpm does with a `catalog:` dependency happens.
  In pnpm 12.16.1 the resolver collects the updated range of every catalog dependency of an update that saves
   (`pnpm11/installing/deps-resolver/src/index.ts:280-322`,
  `getUpdatedCatalogs`;
  `wantedDepShouldUpdateCatalog.ts:3-5`,
  false under `--no-save`) and writes it to the catalog entry in `pnpm-workspace.yaml`,
  leaving `catalog:` in `package.json`.
  Here every default-catalog `>=` floor in `rust-catalog.toml` whose crate's highest locked version rose is raised to that version,
   and `file-enforcer write` (the `//:sync.files` task) renders the manifests.
  A plain `cargo update` is `pnpm update --no-save`:
  the lockfile moves,
  the catalog does not.
- `-n`,
  `--dry-run`:
  pnpm update has no dry run.
  The nearest is this tool's own:
  run,
  report,
  restore every lockfile.
  A kept journal is settled first,
  so a dry run keeps or replaces the lockfile an interrupted or refused run left.
  The help of `install --dry-run` and `update --dry-run` carries that as a paragraph of its own,
  and clap treats a second paragraph as long help:
  `install --help` and `update --help` print the long layout for every option of the subcommand,
  each option on two lines with a blank line between,
  and `Print help (see a summary with '-h')`,
  while `install -h` and `update -h` print the summary and end `Print help (see more with '--help')`
  (measured 2026-11-27 on a release build).
- `-w`,
  `--workspace` is `pnpm install`:
  the install step.
- `--locked`,
  `--frozen` is `pnpm install --frozen-lockfile`:
  check,
  fail naming the lock,
  change nothing.
- `-m`,
  `--manifest-path` is pnpm's `--dir`:
  it selects the workspace.
- `--offline`,
  `--ignore-rust-version`,
  `--config`,
  `-Z`,
  `--color`,
  `-q`,
  `-v`:
  cargo-only options,
  forwarded to every cargo call the procedure makes.
  The policy checks still ask crates.io,
  so `--offline` makes cargo offline,
  not the checks.
  Global options are read before the command word as well as after it
  (`cargo --locked update` is the frozen check,
  `cargo --offline update` forwards `--offline`),
  and `-m <path>` selects the workspace like `--manifest-path`.
  An option that has no mapping is refused by name instead of being dropped from a full update or passed on to a targeted one,
  and `--package=<name>`,
  `--package <name>` and `-p<name>` all name the package.
- `cargo generate-lockfile` is `pnpm install --lockfile-only`:
  with a lockfile present it is the install step (locked versions kept,
  not re-resolved from scratch);
   without one it is the full update,
  which creates the lockfile under the policy.

## The catalog CLI

```sh
# package/cargo-shadow/cli/README.md
cargo-shadow install                       # every first-party Cargo.lock; frozen in CI
cargo-shadow install --frozen-lockfile     # fail naming the stale roots, write nothing
cargo-shadow install --no-frozen-lockfile  # update stale lockfiles even in CI
cargo-shadow install --dry-run             # report which lockfiles are stale, then restore every Cargo.lock; settles a kept journal first
cargo-shadow update                        # pnpm update for every first-party Cargo.lock under the policy
cargo-shadow update --dry-run              # report what would change, then restore every Cargo.lock; settles a kept journal first
```

`cargo-shadow install --frozen-lockfile` refuses a stale lockfile,
and the plain `cargo-shadow install` then repairs it offline:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cargo-shadow/cli/asset/readme/install-repairs-stale-lockfile.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/install-repairs-stale-lockfile-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/install-repairs-stale-lockfile-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/install-repairs-stale-lockfile-still-light.svg">
<img src="asset/readme/install-repairs-stale-lockfile-animated-light.svg" width="1024" height="508" alt="Terminal recording: cargo-shadow install --frozen-lockfile refuses a stale lockfile, then cargo-shadow install repairs it offline and prints the repaired Cargo.lock.">
</picture>
</a>

A full update re-resolves a stale workspace offline and keeps the new lockfile:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cargo-shadow/cli/asset/readme/update-rewrites-the-lockfile.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/update-rewrites-the-lockfile-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/update-rewrites-the-lockfile-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/update-rewrites-the-lockfile-still-light.svg">
<img src="asset/readme/update-rewrites-the-lockfile-animated-light.svg" width="1024" height="354" alt="Terminal recording: cargo-shadow update resolves a stale Cargo.lock offline, keeps the new lockfile, and prints the updated Cargo.lock.">
</picture>
</a>

The commands that were the old `rust:install`,
`rust:update` and `rust:verify` tasks are `install` and `update`;
the third task is folded in.
The crate roots those commands work on are the folders exactly two and three levels below `package/`
that hold a `Cargo.lock` (`CRATE_ROOT_DEPTHS` in `src/crates.rs`),
found by a walk that enters a folder a file system is mounted at below `package/` as it enters any other,
so a crate root such a mount shows is checked like the repository's own and nothing is removed by that reading
(`src/crates.rs`,
`collect_at_depth`).
The catalog root itself is a crate root too when it holds both `Cargo.toml` and `Cargo.lock`,
which is the layout of a repository that is a single crate;
that crate is named `.` in every line these commands print,
is listed before the crates under `package/`,
and has its lockfile checked,
updated and restored beside theirs
(`catalog_root_is_a_crate` in `src/crates.rs`).
A catalog root holding only one of those two files is not a crate root:
a lockfile with no manifest beside it describes no crate of that folder,
and a manifest with no lockfile has nothing for these commands to hold to the policy.
There is no `--reconcile` and no `verify` command,
because pnpm has neither.
pnpm 12.16.1 checks every entry already in the lockfile against `minimumReleaseAge` and `trustPolicy` whenever it installs,
frozen or not,
unless `trustLockfile` is set,
and remembers a passing lockfile by its hash
(`pnpm11/installing/deps-installer/src/install/mutateModules.ts:314-343`,
`verifyLockfileResolutionsCache.ts`;
[pnpm dependency resolution settings][pnpm-resolution]).
`cargo-shadow install --frozen-lockfile` follows both settings of `trustLockfile`,
which `rust-catalog.toml` carries with pnpm's name (default false):

- `trustLockfile = true`,
  the repository's setting by the owner's decision of 2026-10-29 (`doc/decision/rust-dependency-catalog.md`:
  the owner never accepts pull requests that change a lockfile,
  so committed lockfiles are part of the trusted base):
  only the registry versions that no `Cargo.lock` held at the base revision are checked,
  for trust.
  The base is the environment variable `CARGO_SHADOW_TRUST_BASE`:
  CI sets the pushed range's previous commit or the pull request's base,
  and without it the base is `HEAD` in CI.
  A local run without it compares with the upstream branch (`@{upstream}`,
  else `origin/main`,
  else `origin/master`,
  else `HEAD`),
  so the lockfile changes that are not pushed yet are the ones checked.
  For several roots still to check,
  the reader asks Git for their base lockfiles together.
  It uses one [Git process](./doc/reading-a-group-of-base-lockfiles-during-cargo-install-and-update-2026-12-13.md)
  and matches the answers to the roots in order.
  A lone root,
  an unsupported batch command,
  a malformed reply or a missing object goes through the individual read.
  A lockfile that did not exist at the base counts as new in full,
  and only a `git ls-tree` that succeeds and prints nothing shows that absence.
  A read of the base lockfile that shows no sign of work for its quiet window or passes its ceiling stops,
  in the grouped `git cat-file`,
  the individual `git show` or its follow-up `git ls-tree`,
  and a read that stops or does not answer any other way leaves the versions new since the base unchecked:
  `cargo-shadow install --frozen-lockfile` names that crate root,
  says that no version new since the base was checked against the release-age and trust policy,
  and ends `1`;
  a cargo command then runs under the shim with `--locked` added,
  and `cargo-shadow update` ends `1`.
  The owner chose that answer for both stops on 2026-12-11
  (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
  "Read the base lockfile only when Git can answer"),
  so a slow read of an unchanged lockfile no longer checks every version it holds.
  This is the base check the former `rust:verify --base` made,
  now inside the frozen install.
- `trustLockfile = false`,
  pnpm's default:
  every registry version of every lockfile is verified against the release age and the trust policy,
  and a lockfile that passed is remembered under `.cache/cargo-shadow/verified/` by a SHA-256 of its text and the policy settings.

A non-frozen install and `cargo update` check every version they newly resolve while choosing it,
whatever `trustLockfile` says,
as pnpm's resolver does.
The crates.io histories come from the database dump when more than a hundred crates are uncached (one streaming pass),
and from the API otherwise.
The dump reader refuses a table that is cut off inside a quoted field,
has text after a closing quote or a quote inside a bare field,
has a row of another width than its header,
or has a field,
row or crate history over the bounds in `csv.rs` and `dump.rs`,
and nothing is cached from a table it refused.
The bounds are chosen ceilings,
not measured on a real dump.
Only crates.io is supported:
a package from any other registry (`registry+` or `sparse+` with another URL) is refused by name,
because every lookup asks crates.io and would approve it by an unrelated release of the same name and version.
The owner list of a crate is asked whenever it can change a trust verdict (an earlier release or the checked one ranks as a first-time publisher without it).
A full update whose strict release-age cutoff cannot resolve (a manifest needs a young release of a crate in `minimumReleaseAgeExclude`)
resolves without the cutoff and then holds every crate that is not exempt to it,
setting its young releases aside or refusing.
After a floor raise the order is the pnpm one:
edit the catalog (`cargo-shadow update` and `pants --no-pantsd run //:catalog.tighten`),
render the manifests (`pants --no-pantsd export-codegen //:sync.files`),
then any cargo command,
or `cargo-shadow install`,
makes the lockfiles satisfy them.

## Toolchain and registry settings

The step's own cargo calls run the first `cargo` on PATH that is not the shadow,
under the toolchain the repository's toolchain lock pins (`.tools.rust.version`).
The pin comes from `chromapm.lock.json`.
The pin wins over an inherited `RUSTUP_TOOLCHAIN` (a warning says so,
and names the file it read),
so every lockfile the step writes has one format.
The user's own cargo command is not changed:
the shadow starts the PATH candidate under its own name,
so rustup's `+toolchain`,
`RUSTUP_TOOLCHAIN` and `rust-toolchain` files select the toolchain as before.
The search skips every candidate that resolves to the shadow,
and every candidate that is a toolchain launcher whose record (`<launcher>.launch`,
its `real` binary) names the shadow,
directly or through further launchers,
before it is run:
the shadow does not start itself a second time.
A `real` field written as a relative name is read in the folder the record lies in,
as `0.1.5-alpha.35` and later read it (issue 6768);
`0.1.5-alpha.34` and older read it against the working folder,
so from another folder such a record led nowhere and the launcher started by its own path.
A shadow of any other version (or of another crate:
`pnpm-shadow`,
`search-shadow`) is skipped the same way,
by what the file is and not by its path:
A shadow never starts a shadow of any version as its real tool,
whatever the path or the version of the candidate
(owner,
2026-11-07:
"We should never invoke ourselves recursively.
That's bad design.").
Every shadow program (`cargo-shadow`,
`pnpm-shadow` and `search-shadow`) carries the same identity text in the ELF section `.monochromatic_shadow_identity`
(`src/shadow_identity.rs` and its parts under `src/shadow_identity/`,
byte-identical copies in each crate,
and `tests/shadow_identity_copies.rs` is one of the copies;
each crate's copy of that test reads its own `src/shadow_identity/`
and the same folder in each other crate,
so a part added to one crate alone,
a part renamed there,
and a part whose bytes differ each fail,
and a change to any crate's copy fails all three suites).
The lookup skips a candidate that carries it,
or a launcher whose record leads to one,
without starting it,
and the start checks the open file again.
A shadow that finds `MONOCHROMATIC_SHADOW_STARTED_BY` left for its own process or its direct parent
was started by a shadow,
and the marker says which tool that start looked up and how many shadow starts its chain has made.
It stops before doing anything,
with one line and exit status 2,
in four states:
the marker names the tool this shadow runs as
(`cargo`),
so looking that tool up again would reach this program once more;
the chain has made eight shadow starts
(`MAX_ARRIVAL_HOPS` in `src/shadow_identity/arrival_marker.rs`),
which is what ends a chain that changes its name at every start;
the marker names no tool,
which is the shape every release from `0.1.5-alpha.3` to `0.1.5-alpha.27` wrote;
and the count of a marker handed on through a program in between has reached eight,
which stops this start whoever the marker was written for
(the reason `TooManyHopsThroughAnotherProcess`,
and the sentence about a marker left for another process below says what it ends).
A marker that names another tool and counts fewer than eight starts
is a script of the family that handed this shadow another name,
as GNU's `/usr/bin/egrep` ends in `exec grep -E "$@"`,
and this shadow then runs the real cargo of the name it runs as,
writing the next count of the same chain.
Every release from `0.1.5-alpha.28` on writes a marker that ends with two keyed fields,
` hop=<n> tool=<name>`,
and the marker grows by one named field at a time:
a later release may add one after these two,
and this release still reads both by name
(`a_field_a_later_release_appends_after_the_tool_name_still_names_this_tool`).
The full description,
the measurement and the cost are in `package/search-shadow/cli/README.md`,
section "Never starts a shadow",
and the incident in `doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md`.

A marker that names no tool is the one stop this release cannot classify.
Every cargo-shadow from `0.1.5-alpha.3` to `0.1.5-alpha.27` wrote that shape for every start
(`0.1.5-alpha.1` and `0.1.5-alpha.2` wrote no marker at all),
so it may be a loop under this shadow's own name or a chain from an older shadow of another tool.
The line names the shadow that started this one,
and the repair for the second source is to update that shadow:
a release that names the tool it looked up lets this chain run.
The repair for the first source is the one the line's PATH advice gives.

A marker left for another process is not an arrival:
a real tool's own children inherit the one this shadow wrote,
and they run.
The count that marker holds survives that hand-off,
and every start reads it whoever the marker was written for,
so a chain that has made as many starts as one chain may stops even where the name never repeats.
That is what ends a hand-off that runs this shadow as a child of its own:
the marker names the process the start began,
the shadow the program after it starts is a process past that one,
the name the marker holds is not that shadow's to stop on,
and the count is.
Measured 2026-11-30T21:12:58-05:00 against the built shadow,
in a scope with a process limit so a ring the rule does not end is cut short:
a `cargo` script on `PATH` that ran this shadow as its child made the shadow start itself 62 times,
every start's marker counting `hop=1`,
until the scope refused another process.
With the count carried,
the same script ends the ring at the eighth start of the program on `PATH`,
and the shadow that start begins prints one line and exits with status 2.
That line is taken from the run:
"monochromatic-cargo-shadow 0.1.5-alpha.28:
stopped at once,
before doing anything,
because a program in between handed it the marker written by monochromatic-cargo-shadow 0.1.5-alpha.28 (process 3465265) for the real `cargo`;
a shadow never starts a shadow,
and this chain of starts has made as many shadow starts as one chain of starts may,
and a program between its shadows handed the marker on."
The count a real tool's own children inherit bounds them the same way:
a chain of programs that keep handing the call on,
whether by an `exec` or by a child start,
reaches no ninth shadow,
because every start writes the next number into the marker the next start reads
(`mark_start` in `src/shadow_identity/arrival_marker.rs`,
which counts the marker it inherited and writes that count plus one).
A program between the shadows that clears the environment hands on no marker,
and the shadow it starts begins a count of its own,
so a chain that loses the marker that way is bounded again from that start.
The quote is what `0.1.5-alpha.28` printed;
the line has changed since,
and a stop at the cap now names the tool the marker was written for as well as the name this shadow runs as,
lists the programs of both names,
and says that a count of starts reached the cap,
that the count rides in `MONOCHROMATIC_SHADOW_STARTED_BY`,
and what a chain a person meant to run does about it
(`package/pnpm-shadow/cli/doc/the-stop-at-the-cap-names-the-tool-the-count-and-the-way-out.md`).

The vetting of the chosen program (`vet` in `src/shadow_identity/vetted_program.rs`)
is the one check every shadow crate of this repository makes,
and its three copies are held byte for byte equal (`tests/shadow_identity_copies.rs`).
It refuses a program that is a shadow while the file is open,
and the shim's own start goes through that open file:
a link named after the tool in a folder of that start,
or the descriptor's own path where this machine gives no such folder
("The name the started program shows").
The running image is no case of its own:
every program of this crate carries the shadow identity in its own file
(`src/shadow_identity/identity_text.rs`),
so a path a swap made name this program itself is refused as a shadow like any other.
The install step is this crate's own exception:
its contained runner (`src/cargo_run.rs`) starts the real cargo by the path it was chosen under
(`Vetted::spelled`),
because it starts it inside a delegated scope of the user manager
(`systemd-run --user --scope --unit=<name> --property=Delegate=yes --collect`),
whose launcher starts the program from a process of its own (see "Limits"):
a descriptor of this process would name nothing there.
That start carries the same two values the shim's starts carry,
and a `cargo` it reaches that turns out to lead back here is stopped at its first instruction:
by the guard when it is a cargo-shadow,
and by the marker when it is a shadow of another crate or of a release that wrote no tool name.
Two arrival stops exist,
and both exit with status 2.
A shadow that finds the guard value `CARGO_SHADOW_GUARD` meant for its own process (after an `exec`)
or for its direct child (after a child start)
was started by a cargo-shadow whose start had already picked the file this one runs as,
so it prints a message of its own:
what happened,
the chain and which of those two ways the file was started,
the PATH it saw,
every `cargo` on it,
and two fixes with lines that can be copied as printed:
put the real cargo's folder first on PATH,
or write the `.launch` record beside the launcher.
`tests/shim.rs` prints that message in full,
and pastes its two fix lines back into a shell.
The second is the marker above,
which any shadow of any crate writes,
and it prints one line naming both shadows and the tool.

Settings (`minimumReleaseAge`,
`minimumReleaseAgeExclude`,
`minimumReleaseAgeStrict`,
`trustPolicy`,
`trustPolicyExclude`,
`trustPolicyIgnoreAfter` and the prune flags) live in `rust-catalog.toml`.
The trust levels are heuristics from crates.io data:
Trusted Publishing,
then a publisher who published an earlier release or is a listed individual owner,
then any other account.
Version histories are cached under `.cache/cargo-shadow/crates-io/` (gitignored);
the API is called at most once per 1.1 seconds,
and an HTTP 429 is retried after its `Retry-After`.

### A candidate whose identity cannot be read

The identity check answers with a shadow's identity,
or with nothing,
and "nothing" covers two different files:
one that carries no identity text,
and one the check could not open.
The second is no verdict on the file at all (issue 6767).
`shadow_behind` opens the candidate to read the section that carries the identity
(`src/shadow_identity/launcher_chain.rs`),
a file of mode `0100` can be run and cannot be read,
so that open fails and the check answers what it answers for a real tool.
Its own TSDoc names that answer "cannot tell",
and says the arrival marker is the backstop for what this check cannot see.

The lookup skips a candidate only when the check names a shadow,
so a candidate that came back "cannot tell" is not skipped:
being the first of that name on `PATH`,
it is chosen as the real cargo and started
(`src/real_binary.rs`).
The start reaches the same answer for the same reason:
the file is opened `O_PATH`,
a read of an `O_PATH` descriptor fails,
and a program that cannot be read is started by the path it was found under
(`src/shadow_identity/vetted_program.rs`).
That program is a `cargo` again,
and it is stopped by whichever of this crate's two messages the start it inherited asks for.
A start by a `cargo-shadow`'s own lookup carries `CARGO_SHADOW_GUARD`,
so the copy prints the long message of `src/arrival.rs`,
whose note beside the file that lookup chose says that `cargo-shadow` chose it,
could not read it,
and so could not see that it is a shadow.
Every other start,
such as one by another crate's shadow or by a wrapper script that narrows `PATH`,
carries only the shared marker,
and the copy prints the one line every shadow of the family prints.
That line says,
in a sentence of its own,
that the program's own file cannot be read by the account that ran it,
that a search meeting a file it cannot read cannot see what that file is,
and that this is one way to reach the stop,
and it never says a search chose the copy,
because a wrapper script reaches the same stop with no search having chosen anything (issue 6766).
The stop is the backstop,
never a verdict the lookup reached.

Measured 2026-12-01T10:34:34-05:00 against the binary built from this branch,
in a folder of the round's own with a `HOME` and a `PATH` of its own:
`PATH` = a link named `cargo` to that binary,
then a copy of it at mode `0100` named `cargo`,
then a stand-in for the real `cargo`.
`cargo fmt --check` and `cargo --version` each ended at status `2` with nothing on standard output,
printed the long message with the note above,
and the stand-in never ran.
The same `PATH` with the copy at mode `0755` ran the stand-in and ended `0`.
The sentence on the shared line is held by `tests/never_start_another_shadow/a_copy_that_cannot_read_its_own_file.rs`,
which runs it on the route a wrapper script reaches,
with the copy readable and with it unreadable.

A person has four ways out of that stop:

- Remove that program,
  or the `PATH` entry that holds it,
  from whatever put it there.
  Both messages name the file that stopped,
  and the shared line lists every program called `cargo` on the `PATH` the stopped shadow was given,
  so the entry to remove is on the line.
- Make that file readable,
  with `chmod u+r` and the path the message gives,
  which makes the lookup see that it is a shadow and skip it.
- Put the real `cargo` before that entry on `PATH`,
  which is what both messages say.
- Write a `.launch` record beside the file,
  naming the real `cargo`,
  which is the long message's second fix and makes the lookup follow the record instead of reading the file.

The pick here is the coordinating session's,
with the owner's veto open:
the decision record of 2026-12-01 says what a lookup chooses does not change in any of the four shadow tools
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
the section "A lookup candidate whose identity cannot be read"),
and the one way the owner may still choose instead,
passing such a candidate over only when a readable real tool stands later,
is in `doc/handover/questions-for-the-owner.md`.

## The list the shadow searches, and the entry that is not text

The shadow reads `PATH` as operating-system text and splits it with the platform's own splitter
(`std::env::split_paths`),
so an entry whose bytes are not valid UTF-8 is an entry like any other:
the value is never decoded,
an entry that names no folder is passed over,
and the rest of the list is still searched.
Measured 2026-12-01T09:01:30-05:00 against the build of this branch,
started under its shadowed name by its full path,
with a `PATH` whose first entry ends in byte `0xFF` and a stand-in real `cargo` in the entry behind it:
the shadow ran the stand-in and ended with the stand-in's own status,
where the same shadow before the mend (2026-12-01T07:41:02-05:00) printed
`cargo-shadow: no real cargo found on PATH` and ended `127`
(issue 6802,
`tests/shim.rs`:
`runs_the_real_tool_after_a_path_entry_that_is_not_valid_text`).
The same entry is nothing to `bash` either,
which skips it and runs the tool;
`env`,
which uses `execvp`,
refuses the whole list on it with `EILSEQ` and status `126`,
which is not the behaviour the shadow copies (measured the same minute,
bash 5.3.20,
coreutils 9.12).

With `PATH` not set at all there is no list to search:
the shadow prints one line saying so,
names the variable,
is explicit that it keeps no default path of its own,
and ends `127`,
the status `bash` and `env` give a program they cannot find
(measured 2026-12-01T08:10:08-05:00:
both answered `127` about a program no machine here has).
A shell does not behave that way:
`bash` and `env` fall back to a list of their own that still finds `/usr/bin/cargo`
(measured 2026-12-01T08:10:08-05:00 with `env --ignore-environment --unset=PATH`).
The catalog CLI and the install step say the same thing in their own sentences,
which name what needed the real cargo.

An entry that is empty is skipped on purpose,
which is a deliberate difference from a shell.
A shell and `execvp` read an empty entry as the folder the command stands in,
so a plain file named `cargo` there would become the program that runs the cargo command;
the shadow does not let the folder a command was pointed at choose that program either.
The one case this loses is a real `cargo` reachable only through the empty entry.
Measured 2026-12-01T08:10:08-05:00 in a folder holding an executable file named `cargo`,
with `PATH=:/usr/bin`:
`env` ran the file in the folder and ended with its status `7`,
and the shadow ran the real `cargo` from `/usr/bin` instead,
which answered rustup's own line about a missing default toolchain
(`tests/shim.rs`:
`an_empty_path_entry_is_skipped_on_purpose`).

When the list was read and holds no real `cargo`,
the shadow prints `cargo-shadow: no real cargo found on PATH` and ends `127`.
That sentence is true of every list the shadow can read,
including one whose entries are not text,
because such an entry is searched like any other (issue 6802).

## A start that did not happen

The lookup can choose a `cargo` that then cannot be started.
The check of the chosen file refuses it:
it is or leads to a shadow,
the running image included,
or it cannot be opened.
Or the kernel refuses the start:
the file went between the lookup and the start,
a script's interpreter is not there,
a compiled program's loader is not there,
the file's own mode,
a folder on the way to it,
a `noexec` mount,
or a file another process holds open for writing.

A start that did not happen prints three parts on standard error,
each on its own line,
in that order:

- `cargo-shadow: <what the check found>`,
  `cargo-shadow: the check could not open <the program it was given>: <what the system answered>`,
  or `cargo-shadow: could not start <the program the lookup chose>: <what the kernel found>`,
  which names the program and what refused it;
- `cargo-shadow: what to do: <the repair>`,
  which names the way out of the state the first part describes;
- `cargo-shadow: exit status: <what the number means>`,
  which says that the command reports `126` rather than an exit status of cargo's own,
  and that nothing of cargo ran.

This page says what `cargo-shadow` prints,
and nothing of what another shadow of this repository prints.
Each of the other two says its own parts in its own README:
`package/pnpm-shadow/cli/README.md` and `package/search-shadow/cli/README.md`.
A sentence about a sibling's output has no check behind it in this crate,
so none is kept here.
Where the kernel's words cannot say which file is missing,
this crate keeps the kernel's cause and names the file in the repair.
`126` is the shell's convention for a program that was found and could not be started,
and every site of the shadow mode that reports a refused start returns it and prints that part,
so a script that keys on a status reads a start that did not happen as one
(`src/refused_start.rs`).
A message that is not a start's keeps its own words and its own status.
The install step's own start failure is an operational failure of that step,
so the shadow prints `could not start <the real cargo>: ...`,
warns that `--locked` is added to your command when you passed neither `--locked` nor `--frozen`,
and runs it with that option,
and the run ends with a status of your command's own and not `1`
(`src/install_step.rs`,
`src/shim.rs`).
The commands whose install step is followed by no cargo command of yours print the step's text and end `1` on it:
`cargo update`,
`cargo-shadow install` and `cargo-shadow update`
(`src/commands.rs`,
`src/shadow_update.rs`).

The repair is chosen by the state,
and the arms are these:

- a program that is,
  or leads to,
  a shadow,
  including the path a swap made name this program itself:
  put the real `cargo` before the shadows on `PATH`,
  or remove the program on `PATH` that is or leads to a shadow,
  then run the command again.
- a program the check could not open because it went,
  or a folder on the way to it went:
  run the command again,
  and if the line comes back,
  install the real `cargo` again or put the folder that holds it before this one on `PATH`.
- a file the check may not open,
  even by path alone:
  let this account search every folder above it and read the file,
  and `ls -ld` on each names the mode that denies it.
- a script whose first line names an interpreter that is not there:
  the part names that interpreter,
  and the repairs are an interpreter that is there on that line,
  or a file this machine can run.
- a compiled program whose loader is not there:
  a build of the program made for this machine,
  or the loader it was built against.
- a program the kernel refuses for its mode
  (`Permission denied`):
  the file's own mode,
  every folder on the way,
  a script's interpreter,
  and a `noexec` mount all answer it,
  and `chmod u+x` on whichever denies this account is the repair.
- a file another process holds open for writing
  (`Text file busy`):
  wait for that write to end,
  which is what an install or an upgrade writing that file does,
  and `lsof` on the path names the process holding it open.
- a file this program may not read,
  so it cannot name what the program needs:
  `chmod u+r` on the file,
  which lets the next run name the interpreter or loader that is missing,
  or install the real `cargo` again,
  which writes a whole new copy of the program into place.
- any other answer of the system,
  such as too many open files or an input/output error:
  the first part is the system's own words,
  and freeing or repairing what they name is the way out.

The kernel answers `No such file or directory` for a program that went,
a script whose interpreter is not there and a program whose loader is not there,
so the first part names the program file in all three and only the repair part says which of them it is
(`src/refused_start.rs`,
`the_what_to_do_when_the_kernel_found_nothing`).
The check's answer is a value rather than a sentence
(`src/shadow_identity/vetted_program.rs`,
`VetRefusal`),
so the repair for a check's refusal is chosen by what the check found;
on the spawn path that value rides inside the error the start hands back,
and the print reads it there instead of printing the check's sentence as the kernel's,
which named the path twice
(`src/shim.rs`,
`run_program`).

## Limits

- A workspace that has no lockfile is passed through,
  and cargo creates one with its own resolver;
  `cargo generate-lockfile` through the shadow creates it under the policy instead.
- Linux only,
  by the owner's word ("Ignore Win and mac until I say so."):
  the crate does not compile elsewhere,
  because the replace protocol uses `renameat2` with `RENAME_EXCHANGE` and the journal uses `flock`.
- Lockfile writes use as few locks as possible,
  as the owner asked ("never discard user data",
  "Use as few locks as possible.").
  The pinned nightly has no `--lockfile-path` (checked 2026-11-03),
  so cargo writes the live lockfile.
  What decides the outcome is not attribution.
  A restore never unlinks an inode that was live at a path:
  the file it displaces,
  and the replacement it exchanged in,
  each get a surviving name first
  (`.cache/cargo-shadow/displaced/` or beside the target),
  so a write through a descriptor opened earlier still lands in a named file,
  and a file that was misattributed is moved aside with a warning,
  not lost.
  The inode change time (`ctime`) of a file against the window of the cargo call
  (a window that ends before it starts counts as the call's)
  only chooses between "put the snapshot back and keep the displaced file" and "leave the file alone";
  it is a hint,
  not proof of authorship,
  and a clock step or a coarse file system can make it wrong in either direction.
  Wrong one way,
  a foreign file is kept under a named copy.
  Wrong the other way,
  cargo's output stays live and the step stops the command (`Unsettled`) instead of building it.
  A filesystem that cannot exchange fails the restore visibly and overwrites nothing;
  a file that vanished after the comparison stays vanished.
  A lockfile or manifest that cannot be read as text is an error and is left alone,
  never an empty file.
  Each lockfile is recorded as this run's output the moment its cargo call returned (even a failing one);
  a rollback that cannot complete stops the command whether cargo failed or its output was refused,
  so the `--locked` fallback never builds it.
  Every run that changes lockfiles takes one exclusive `flock` on `.cache/cargo-shadow/lock`,
  for the whole workspace,
  without waiting,
  and holds it until it finishes:
  a second run fails at once with the holder's process id and the command to run again,
  and a recovery takes the same lock for its whole duration,
  so no transaction starts while files are being put back.
  This is the one lock,
  a pick open to the owner's veto;
  its visible cost is that two lockfile-changing runs in one workspace do not run side by side.
  The lock is close-on-exec,
  so a program that cargo starts (a compiler cache daemon,
  say) cannot keep it held forever.
  What the wrapper promises,
  what it assumes,
  and which test shows each:
  `doc/planning/cargo-shadow-guarantees.md`
  (guarantees,
  assumptions a to e,
  the weaker path,
  the acceptance list and the coverage map).
  A killed wrapper's cargo is found another way,
  by the delegated scope it ran in (round 8;
  round 7 used a group the wrapper entered around each spawn,
  and rounds 5 and 6 a process group and a subreaper,
  which failed to show that every process had stopped):
  the program is started as
  `systemd-run --user --scope --unit=<name> --property=Delegate=yes --collect --property=RuntimeMaxSec=<deadline> -- <program>`,
  so the user manager,
  not a thread of this program,
  moves it into a scope of its own before it runs,
  and the wrapper never changes its own group.
  The deadline is the manager's own end for that scope
  (guarantee A5 of `doc/planning/cargo-shadow-guarantees.md`):
  the call's bound plus the waits the end of that call spends (`Bound::scope_runtime_max`),
  which no run has to ask the manager about and which no other run's scope is touched by.
  The name carries a 128-bit random token and the manager is asked where its slice is (`systemctl --user show app.slice`),
  once per process.
  Before the program starts the wrapper writes the scope's path,
  its cgroup namespace and the mount id and inode of the directory that
  holds it to the journal's `groups` file and syncs it (a program whose record cannot be written is not started).
  A recovery or a new transaction stops while any journal of the workspace names a scope with a thread left (`populated 1`),
  or a record it cannot read or understand,
  or a journal that lost its record while other files remain,
  or a journal or a scope seen
  with another mount id or inode or in another cgroup namespace than the record was made in (assumption c);
  it names the journal.
  A recorded scope counts as gone only when the run also recorded its end (or its launcher is recorded and gone) and the directory that held it is seen as it was
  recorded,
  because the manager removes a scope only when it is empty (probed).
  The end is a `settled <scope path>` line that the run appends to the journal after it reaped the launcher and showed the scope
  empty.
  Until then neither an absent scope nor an empty one counts:
  the manager creates a scope's control group and attaches the launcher in two steps,
  and a look that finds the scope absent or empty says nothing about a launcher that has not finished entering it.
  Right after the wrapper spawns the launcher (which becomes the program) it appends
  `launcher <pid> <start time> <pid namespace> <scope path>` to the journal,
  without a sync (a lost or torn line is only a missing proof).
  The question is answered through one procfs descriptor that is opened once and checked (a procfs root that numbers this process
  as its own namespace does),
  a pidfd and the `Pid:` line of its `fdinfo`,
  which show that the procfs numbers the launcher's process
  as the launcher's id,
  and an `openat2` lookup beneath that descriptor that crosses no mount and follows no link;
  a procfs of another namespace,
  a lookup that cannot be made (a kernel before 5.6) and any number other than the `-1` of an ended process give
  "unknown",
  never "gone".
  A program that deliberately changes mounts or `/proc` while a run or a recovery is in progress is outside what the wrapper
  promises (assumption a of the contract),
  like a same-user process that writes `Cargo.lock` directly.
  A recovery asks about that process before it reads the scope:
  a launcher that no longer exists (no process has its id,
  in the recorded process id namespace) can never join the scope,
  so an absent or empty scope is final and the journal recovers by itself;
  a launcher classified alive (the id with the recorded start time) blocks,
  and no acknowledgement overrides that.
  The id with another start time is unknown,
  not gone:
  the start time in the stat file is relative to the reader's time namespace,
  and nothing recorded can show that the reader is in the writer's (namespace numbers are eligible for recycling after the namespace's last reference is released),
  so a reused id whose start time differs from the record waits for the acknowledgement like the cases below.
  What the line cannot prove waits for `cargo-shadow acknowledge <journal directory>` (a person's assertion that every process of
  that run has stopped):
  another process id namespace,
  a journal with no launcher line (an older version,
  a failed append,
  a wrapper killed between the spawn and the append),
  a line for a scope the journal does not list,
  a torn line,
  a launcher that cannot be inspected (including a procfs of another namespace),
  a recovery in another process id namespace than the line,
  and an id that a process has with another start time.
  A scope that has a member blocks even then.
  Nothing waits in-process.
  A record that cannot be written leaves the journal unsettled,
  which is the safe side.
  The journal's view record also holds the machine id (`/etc/machine-id`) and the boot id
  (`/proc/sys/kernel/random/boot_id`) of the system that made it,
  written before any record of a scope or a process group.
  Both ids must have their format (the boot id a lowercase UUID,
  the machine id 32 lowercase hexadecimal digits),
  a record with a repeated field or an unknown line has no identity,
  and the boot id file must be the kernel's own:
  opened without following a link,
  served by procfs and not the root of a mount of its own (checked and read on one descriptor),
  because a bind mount can put another file over it without a reboot (`systemd-nspawn` does it on purpose).
  An identity that fails any of this is no identity and keeps the refusal.
  A recovery on the same machine id with a different boot id treats the run's process liveness as discharged,
  because a reboot ended every process of the run (assumption e:
  one machine at a time,
  no checkpoint and restore);
  it then does not compare the mount and cgroup views,
  which belong to the boot that ended,
  and it asks for no acknowledgement for the containment.
  Journal enumeration,
  snapshot validation,
  preservation and the mandatory finish still run,
  and a recorded scope that has a member
  after the reboot still blocks.
  A different machine id,
  an unreadable or malformed identity on either side,
  a journal without one,
  or the same boot id (suspend
  and resume keep it) keep the refusal.
  A journal directory that holds nothing at all is what a cut-off `begin` leaves and is removed.
  The scope is stopped by killing the direct child,
  reaping it,
  and writing `cgroup.kill`,
  and then each listed process gets `SIGKILL` through a pidfd,
  because `cgroup.kill` alone left a thread group alive whose leader had already exited (measured on Linux 7.2.15);
  the stop ends only when the kernel says `populated 0` or the absence of the scope is verified,
  and every failure on this path after the program started is "not quiescent".
  The warning about signalling members individually appears only when the stop reaches that step
  after a failed write.
  A write returning `ENODEV` can race the removal of a group.
  The warning stays quiet only if a separate read proves that group empty or confirms its absence.
  Other write errors remain visible even then.
  If the population or the absence cannot be verified,
  the stop reports the failure and keeps the original write error.
  After the stop of the containment,
  whatever that stop answered,
  a refusal included,
  the run makes one last look at the unit it started
  (`src/control_group_retire.rs`),
  on every path that ends a run,
  and it asks the manager to stop that unit only when the group never held a process,
  or when its peak read cannot tell what the group held:
  a scope whose process was already exiting when the manager wrote its id into the scope's
  `cgroup.procs` never becomes populated,
  so the kernel sends no empty notification and the unit would stay `active (running)` with no member
  (issue 6578;
  [the census, the reproduction and the count](../../../doc/troubleshooting/systemd-scope-adopting-an-exiting-pid-stays-running-empty.md)).
  The last look at the scope is answered from the kernel,
  and it is what keeps the ordinary run free:
  a member keeps the unit,
  and the run says so;
  a member that joins the group after that look is not in it,
  so a stop this step makes for a stuck scope would kill it with nothing printed,
  because the contract models no process of the same account that writes itself into another run's scope;
  an absence counts only when `absence_is_verified` holds,
  and a `populated` read that failed is reported;
  and `pids.peak` says whether any process was ever counted in the group.
  A group that held one changed its `populated` line,
  which is the change the manager watches and ends the unit on,
  so that run asks the manager nothing;
  a group the manager removed was collected,
  and asks nothing either;
  but an absent directory is the same answer for a group that was never made,
  which is left loaded with nothing printed
  (the troubleshooting file's section on a directory that was never made).
  The notification the ordinary run relies on can be lost,
  and then a scope that has held a process stays loaded with no member and no warning.
  The three paths that lose it are in the manager this host runs (systemd 262.2,
  cited by its own `src/core/...` lines):
  an inotify queue overflow is skipped without a rescan (`src/core/cgroup.c:3234` to `3236`);
  a watch that could not be added is logged and its failure is ignored by the caller
  (`src/core/cgroup.c:2038` to `2045`,
  `(void) unit_watch_cgroup(u)` at `src/core/cgroup.c:2161`);
  and a re-execution or reload drops the watches,
  reads `cgroup.events` once when it catches up (`manager_catchup` at `src/core/manager.c:1905`,
  called at `src/core/manager.c:2128`,
  which calls `unit_catchup` at `src/core/unit.c:3850` to `3857`,
  reading through `unit_cgroup_catchup` at `src/core/cgroup.c:4020` to `4033`),
  and adds the watch back only when the unit is realized again,
  from a queue the event loop dispatches after that read (`src/core/manager.c:3667`),
  through `unit_realize_cgroup_now` and `unit_update_cgroup` at `src/core/cgroup.c:2594`
  and `(void) unit_watch_cgroup(u)` at `src/core/cgroup.c:2161`
  (`unit_invalidate_cgroup` at `src/core/cgroup.c:3981` to `3999`,
  queued from `src/core/unit-serialize.c:367` to `380`).
  So a scope whose catch-up read saw it populated,
  and that empties before its watch is added again,
  changes its `populated` line with no event queued for it,
  and this path never ends that unit.
  None of those three paths has been reproduced here:
  they were read in the manager's own source,
  at the lines cited,
  and what this step buys is the ordinary case,
  never a promise that the manager always ends an empty scope.
  Only a group that never held a process is the leftover this step exists for,
  and that run asks the manager,
  once:
  `systemctl --user --no-ask-password stop <name>.scope`.
  A `pids.peak` read that fails for any other reason than the group's directory going away takes the same question:
  the file is not there,
  or it cannot be read or parsed,
  and the safe side of a file this run could not read is one program start.
  The answer is the manager's exit status,
  and a stop of a unit it no longer loads answers 5 (`EXIT_NOTINSTALLED`),
  which is a collected unit and not a refusal,
  so the second question the alpha.12 release asked (`show <name>.scope --property=LoadState --value`) is gone.
  A stop the manager refuses for another reason is a warning that names the exact command that ran,
  because the run's own proof that no writer is left has already held.
  `pids.peak` is a non-root group's file and exists only where the group's parent enables the pids controller.
  It arrived in Linux 6.1:
  `kernel/cgroup/pids.c` holds `pids_peak_read` and the `peak` file of the pids controller at v6.1,
  and the same file has no mention of a peak at v6.0.
  On an older kernel,
  or a group whose parent does not enable the pids controller,
  the look cannot tell a group that never held a process from one it cannot see,
  so every scoped run asks the manager once,
  and a manager that hangs costs that run up to `RETIRE_BOUND`.
  A `pids.peak` read that fails because the group is gone is not that case:
  the group is the manager's to free,
  and nothing is asked.
  `ENODEV` says that by itself:
  the kernel has already taken the group's own files away,
  which it does only for a group that holds no task,
  on its way to removing the group.
  That was read in the kernel's own source at `v7.3.5` on 2026-12-01,
  not recalled:
  the removal refuses to start while a task is in the group
  (`kernel/cgroup/cgroup.c:6329` to `6334` at `v7.3.5`) and while an online child is there (`:6342`),
  clears the group's own files (`css_clear_dir` at `:6361`),
  and removes the directory's node (`kernfs_remove` at `:6362`);
  a write into `cgroup.procs` refuses a group that is already dead
  (`:5481` to `5492`),
  so no task enters one after that check;
  a read of a deactivated node answers `ENODEV`
  (`fs/kernfs/file.c:166` and `:612` at `v7.3.5`);
  and a name that is not there answers `ENOENT`
  (`fs/kernfs/dir.c:786` at `v7.3.5`).
  Measured on rented machines on 2026-12-01,
  in a delegated scope of its own:
  on kernel 6.8.0-136 (Ubuntu 24.04.4),
  with the pids controller enabled for the group's parent,
  a group holding one live task read `populated 1` in 200 of 200 rounds,
  1000 fresh reads of `cgroup.events`,
  `cgroup.procs`,
  `cgroup.stat`,
  `pids.current` and `pids.peak` every one of them answered ok,
  and `rmdir` answered `EBUSY` 200 of 200 times;
  on kernel 6.8.0-136 and on kernel 7.1.5-201 (Fedora 44),
  the same arm read ok 200 of 200 times each of `cgroup.events`,
  `cgroup.procs` and `cgroup.stat`,
  with the events line `populated 1`,
  and `rmdir` answered `EBUSY` 200 of 200 times;
  after the task ended the group read `populated 0`,
  the removal succeeded,
  and all five files then answered `ENOENT`;
  60 removals of an empty group,
  under a `cgroup.events` descriptor opened before each of them,
  answered `ENODEV` through that descriptor 60 of 60 times
  and `ENOENT` on a fresh open 60 of 60 times.
  `pids.peak` is a controller's own file and has a second way to go away:
  a controller disabled in an ancestor removes it under a live task
  (`kill_css_sync` at `kernel/cgroup/cgroup.c:6210` at `v7.3.5`,
  whose `css_clear_dir` is at `:6238`,
  called from `cgroup_apply_control_disable` at `:3509`,
  and `cgroup_subtree_control_write` refuses a disable only where a live child still has the controller enabled,
  at `:3673` to `3679`).
  Measured:
  with a task alive and `populated 1`,
  `-pids` was accepted in the group's parent,
  `pids.peak` then answered `ENOENT` on a fresh open
  and `ENODEV` through a descriptor held from before it,
  and both the task and the directory were still there.
  That is why the look opens `pids.peak` afresh and reads it only after `populated 0`:
  the one `ENODEV` it can meet there is the removal.
  The page
  `doc/what-enodev-on-a-control-group-file-says-and-whether-descriptor-200-survives-a-scope-start-2026-12-01.md`
  holds every reading these sentences rest on,
  with the kernel's lines and the machines they were measured on.
  `ENOENT` needs the group's directory to be gone as well,
  and that is where the directory check stays live:
  a group whose parent does not enable the pids controller has no `pids.peak` at all,
  so that read is a name that is not there inside a directory that is,
  and the question goes to the manager.
  The `populated` read cannot meet that second state on this host.
  Measured 2026-11-27,
  in a delegated scope of its own on kernel 7.3.5-2-cachyos,
  three hundred iterations an arm:
  of 3090 reads raced against 300 group creations,
  none answered `ENOENT` while the directory was there,
  and every first sight of a new directory held `cgroup.events`
  (a listing of the directory in 88 of the 300 iterations,
  and the successful read itself in the other 212).
  The control group root is created deactivated
  (`KERNFS_ROOT_CREATE_DEACTIVATED` at `kernel/cgroup/cgroup.c:2184` at v7.3.5,
  the stable release this host's kernel is built from),
  and a new group's directory and its files become visible together
  (`kernfs_activate` at `:6157`,
  after the base files at `:6146`).
  A directory that is there without its `cgroup.events` is still read as a scope nothing was read from,
  and keeps its unit:
  that is the answer for a kernel that shows the state,
  and this one is not seen to.
  What the `populated` read does answer is the removal,
  and that is the live row:
  300 removals raced by that read answered `ENODEV` 24 times,
  the files being taken before the directory in the same removal
  (`css_clear_dir` at `kernel/cgroup/cgroup.c:6361`,
  `kernfs_remove` at `:6362`),
  and a check of the directory made right after the read found it there in 20 of the 24.
  So that row is read as the collected unit it is,
  and nothing is printed about a unit the manager is freeing.
  A look that reads that row and cannot verify the absence keeps the unit and says so,
  with a sentence built from the read and not from the expectation:
  `the kernel has taken the group's own files away, so the scope's directory ... may still be there`,
  which is what the 20 of 24 says,
  where the sentence it printed before that said the directory was gone.
  The question keeps one bound (`RETIRE_BOUND`,
  five seconds),
  and a request the bound kills is given a measured grace to be reaped before the warning is built.
  Measured 2026-11-27 on this host:
  before this change a trivial shadow call asked four stop questions and up to one `LoadState` question,
  one per scoped run;
  after it,
  none,
  and the call cannot be told from alpha.11's release binary:
  its ratio to alpha.11 (0.874,
  0.518 to 2.115) and the control's (0.993,
  0.916 to 1.271) in the table of the troubleshooting file overlap,
  with the control's whole range inside the arm's,
  so the gap between those two medians (0.119) is smaller than the control's own range,
  0.355 wide.
  That is the resolution of those four arms and six rounds,
  and what leaves alpha.14 indistinguishable from alpha.11 there;
  a null result at that resolution is no promise that the two cost the same.
  The next run in the same workspace stops a leftover unit that the killed run's own open journal names.
  A recovery reads that journal,
  and where it records the launcher and shows that process gone,
  and the scope's directory is still there with its `populated` line reading 0,
  the recovery runs `systemctl --user --no-ask-password stop <the unit the journal records>` once,
  bounded at five seconds (`ABANDONED_SCOPE_STOP_BOUND`;
  the span is the owner's answer of 2026-11-30,
  and the measurement beside it is that stop's 3.8 ms median on this host).
  Exit status 5 ("not loaded") counts as done,
  because that is what the manager answers for a unit it already collected,
  and that answer prints nothing:
  this recovery stopped no unit in it;
  a manager that cannot be started,
  refuses the stop,
  or does not answer inside the bound prints one warning naming the unit and the command that ran,
  and says the stop is not shown to have happened,
  because a request killed at its bound may have reached the manager all the same.
  The recovery goes on with the journal after any of those.
  One line names a unit that was stopped,
  and nothing is said when the journal shows no abandoned scope,
  when the scope holds a member,
  when its directory is the manager's to free,
  when the manager no longer loads the unit,
  or when what it shows cannot be told.
  A stop that does not answer holds the recovery for its bound while the workspace lock is held,
  once for each scope the journal names,
  so a manager that stops answering can hold a recovery for five seconds a scope,
  and the whole step for one journal is bounded at `ABANDONED_SCOPE_TOTAL_BOUND`,
  ten seconds:
  once that is gone the recovery stops asking and prints one line naming the scopes it did not ask about.
  The journal is not kept for them:
  the recovery goes on with it as it goes on with any other journal its assessment cleared,
  settling it,
  making it durable and removing it.
  A journal that cannot be settled stays open,
  with a line saying what failed,
  and the next recovery reads its records and asks about those units again.
  A journal the recovery settled but could not remove carries the completion marker,
  so a later run only finishes and removes that one and reads no record from it.
  So for an ordinary journal no later run reads a record of those units,
  and what ends them is the sweep below,
  the unit's own deadline,
  or a manager reload.
  What the recovery reaches is what an open journal names:
  a run that finished settled its journal,
  and a journal marked done is only finished and removed,
  with no record read from it,
  so that run's scope is out of the recovery's reach;
  a scoped call made outside a journal records nothing for a later run to name;
  and a workspace nobody runs again keeps its leftover unit until the sweep below stops it,
  or until its own deadline,
  which the manager enforces (guarantee A5),
  or until the manager is reloaded,
  re-executed or restarted,
  or the machine reboots,
  whichever comes first.
  So a leftover scope is now a unit nobody will use again,
  with no member in it and no process of its own:
  it holds its name and about 130 KiB of the manager's memory,
  it shows in `systemctl --user list-units --all` as `loaded active running` beside the description of the program it
  ran,
  and it lives until the deadline its launcher gave it,
  at most the call's bound plus `REAP_BOUND` and `QUIESCE_BOUND`,
  which is 1810 s for a cargo call while those two are five seconds each.
  `systemd-run` reads the command it starts as a unit's command line (it turns two dollar signs into one and replaces a braced
  variable name),
  so every argument is encoded for that before it is handed over,
  and a command with a cleared environment runs through `env --ignore-environment`.
  The scope keeps the resource limits of the control group that started the run.
  The manager makes the scope under its own slice,
  not under the caller's group,
  so a build inside a capped `systemd-run --user --scope` would otherwise run uncapped (found by an audit of every `systemd-run`
  builder in the repository;
  repository rule:
  every command that is not trivial runs under CPU,
  memory,
  process-count and disk-weight limits,
  in every agent).
  Once per process,
  the discovery reads `MemoryMax`,
  `CPUQuota`,
  `TasksMax` and `IOWeight` (from `memory.max`,
  `cpu.max`,
  `pids.max`
  and the `default` line of `io.weight`) on the caller's own group and on each ancestor up to,
  and not including,
  the deepest ancestor it shares with the slice,
  whose limits reach the scope through ancestry anyway.
  The launcher passes the tightest finite value of each as `--property=` arguments.
  A limit nobody sets stays absent,
  and no size is ever invented.
  An I/O weight at or above the kernel default is not carried,
  so the scope may be throttled more than its caller and never less.
  A quota is passed as a percent with two decimals,
  rounded down,
  because `systemd-run` refuses `CPUQuotaPerSecUSec=` as a property.
  A limit file that cannot be read refuses the route:
  the run takes the weaker path below,
  which stays in the caller's own group,
  so its limits still apply,
  and the one-line notice names the limits.
  The precedent is `package/wg/cli-quicker-exempt/src/inherited_limits.rs`;
  `src/inherited_limits.rs` is a port of its four limits,
  not a dependency (that crate is a binary without a library,
  and each crate stands on its own),
  and it leaves out `memory.high`,
  `memory.swap.max` and the per-device `io.max` limits.
  Assumption a of the contract:
  the run's processes do not leave the scope and do not arrange workspace writes through a service outside it;
  a same-user process that does is outside what any wrapper can stop.
  The scope also carries a deadline of its own,
  which the manager enforces rather than this program
  (`--property=RuntimeMaxSec=`,
  built by `runtime_max_property` in `src/control_group.rs` from `Bound::scope_runtime_max`).
  Its value is the call's own bound and the two waits the end of that call already spends:
  `REAP_BOUND` for the killed child and `QUIESCE_BOUND` for the group to become empty,
  so no number is typed for it and a healthy run ends at its own bound first.
  A cargo call's bound is 1800 s today,
  so its scope's deadline is 1810 s.
  At the deadline the manager ends the scope and puts it into a failed state with `Result=timeout`,
  and the `--collect` every run already passes unloads it,
  so the failed unit does not stay in the manager's table either;
  the manager's own words for that are `Scope reached runtime time limit. Stopping.` and
  `Failed with result 'timeout'.`,
  and a guest that made the state the "Limits" heading describes showed both
  (`doc/the-scope-deadline-shown-in-a-guest-under-a-user-manager.md`).
  A span the manager's parser cannot hold is clamped to the largest it takes,
  so a call with no finite bound of its own still gets a deadline rather than none.
  A program left in a scope whose shadow was killed alone keeps running there,
  as the control group is meant to keep its members,
  and the deadline is what ends it:
  that is the one behaviour this changes for such a run.
  Where no scope can be had (no `systemd-run`,
  no reachable user manager,
  a manager whose scopes take no deadline
  (`systemd` before 244),
  no cgroup v2 mount,
  an unknown slice,
  a kernel before 5.14),
  the run goes on in a process group of its own and prints one line naming the missing capability.
  Both `systemd-run` and the user manager need to understand the scope deadline.
  A version 237 launcher rejected the setting even with a version 259 manager.
  Other settings such as `MemoryMax=` also depend on the systemd version.
  See the [property list and Ubuntu results][scope-versions].
  `systemd.scope(5)` dates `RuntimeMaxSec=` to version 244.
  An older manager refuses a property no setter of a scope knows
  (`src/core/dbus-unit.c` at v243,
  "Cannot set property %s,
  or unknown property.
  "),
  so the transient scope is refused before any job is queued,
  which is `src/core/dbus-manager.c` at v243,
  and every command a run started in one would fail.
  No run asks the manager its version first:
  the refusal is read from the launcher's own answer
  (`src/bounded_run_deadline_refusal.rs`),
  and it is one of two sentences.
  A newer `systemd-run` prints the manager's sentence after `Failed to start transient scope unit: `
  (`src/run/run.c` at v243,
  line 1409).
  A `systemd-run` of the same vintage as an old manager refuses the assignment itself,
  before it asks anything,
  with `Unknown assignment: RuntimeMaxSec=<the deadline>`
  (`src/shared/bus-unit-util.c` at v243,
  line 1853),
  because a scope of v243 knows no `RuntimeMaxSec=` at all
  (`src/shared/bus-unit-util.c`,
  lines 1797 to 1810) while a service does
  (`src/core/dbus-service.c`,
  lines 104 and 308).
  Neither sentence decides anything by itself,
  because a launcher and the command it starts write on one standard error:
  a command that prints those words as a whole line is read as them too.
  What a second run rests on is the start's own mark
  (`src/scope_start_mark.rs`).
  The launcher is given `/bin/sh` with one line in front of the command,
  and that line writes one byte on a pipe this program made,
  closes the pipe,
  and replaces itself with the command.
  The byte is written after the scope exists and before the command's first instruction,
  and the command never holds the descriptor it is written on,
  so no output of the command can stand where that byte does
  (`the_command_does_not_hold_the_mark_channel` is the control of that).
The line is `printf x 1>&<number> || exit 1; exec <number>&-; exec "$@"`,
run by `/bin/sh` (`src/scope_start_mark.rs`,
`the_marker_script` and `THE_MARKERS_PROGRAM`),
and what it needs of the host is a shell that accepts a redirection to a one-digit descriptor.
That limit is the shell's,
and it is why the number sits from 3 to 9:
a POSIX shell names a descriptor in a redirection with one digit,
bash reads a longer number and dash refuses it,
and dash is `/bin/sh` on Debian and Ubuntu.
Measured 2026-12-01 on a rented Ubuntu 26.04 machine
(systemd 259,
kernel 7.0.0-28,
`/bin/sh` a link to dash),
with the line at descriptor 200:
dash answered `sh: 1: Syntax error: Bad fd number` and exited 2,
the mark's pipe received no byte,
and the crate's own binary,
built there from the same sources,
ran the install step over a stale `Cargo.lock` and printed `the install step did not complete, so --locked is added to your cargo command`
under that shell's error,
so on such a host every bounded call failed before its program started.
The same line at any number from 3 to 9 writes its byte under dash and under bash,
and the manager passes it through:
measured 2026-12-01 on rented machines,
one at a time,
with a marker line through a real `systemd-run --user --scope`,
systemd 239 (AlmaLinux 8.10,
kernel 4.18.0-553),
systemd 255 (Ubuntu 24.04.4,
kernel 6.8.0-136),
systemd 259 (Fedora 44,
kernel 7.1.5-201) and systemd 259 (Ubuntu 26.04,
kernel 7.0.0-28) each kept the calling shell's inherited descriptor open into the marker,
and on each of those managers a bash given the line wrote its one byte and answered 0 inside the scope.
No manager measured closes an inherited descriptor.
The number is held to that grammar by a control that needs no dash
(`every_descriptor_the_marker_line_names_is_one_a_posix_shell_may_name`),
and the line is run under a real dash by a control where the host has one
(`the_line_runs_under_dash_and_writes_the_byte`,
  which says in its output that it did not run,
 and why,
where none is installed).
Which number of that range the mark is given:
the lowest one this process does not hold when the start is made,
taken with `F_DUPFD_CLOEXEC` from 3 (`src/scope_start_mark.rs`,
`a_channel`),
which picks the number and installs the descriptor in one call under the kernel's own descriptor-table lock,
so no other thread of the process is handed that number in between.
The channel's own reading end is moved above 9 before that call,
and the run's own standard-stream pipes are made after it,
so nothing of this tool takes a number the mark could use.
A caller that holds descriptor 9 (the ordinary `( flock 9; cargo build ) 9>/path/to/lock` idiom)
therefore still leaves the mark the next free number of the range,
and the command of a refused start runs once
(`a_refused_start_where_descriptor_nine_is_held_runs_the_command_once`,
the control of the state issue 6879 names).
What the command inherits is unchanged:
the marker closes the mark's descriptor before it becomes the command,
and no descriptor the caller handed down is closed,
replaced or left open by the mark
(`a_command_holds_every_descriptor_the_caller_handed_it_and_not_the_marks` reads that inside the command).
The one state left is every number from 3 to 9 held:
there is no number left to write the mark on,
so the start has no mark at all,
which is `Unknown`.
Where the host takes the deadline the command still runs once;
where the manager refuses the deadline the command runs no time:
the run prints the one line about a start that cannot be told and gives the launcher's failure back.
`a_refused_start_where_every_number_a_mark_may_be_given_is_held_runs_the_command_no_time` holds that sentence.
What a process limit of open files below 11 does:
the reading end sits at 10 or above while the mark's number sits below it,
so `F_DUPFD` is refused,
and the start has no mark,
which costs the evidence and not the command.
The page that holds the marker's readings,
the four managers they were taken on and the kernel's lines for a control group is
`doc/what-enodev-on-a-control-group-file-says-and-whether-descriptor-200-survives-a-scope-start-2026-12-01.md`,
and the mend this paragraph describes is
`doc/the-scope-starts-mark-and-the-descriptor-a-posix-shell-can-name-2026-12-01.md`.
The number being taken from the free ones of that range,
and the one state left,
are `doc/the-mark-takes-a-descriptor-the-process-does-not-hold-2026-12-02.md`.
Whether a refusal that comes back from a start with no mark is remembered for the later calls of the process
is laid out,
and not built,
in `doc/whether-a-refusal-from-a-start-with-no-mark-is-remembered-2026-12-02.md`.
  A channel that ends without a byte is a launcher that never reached the marker:
  the program did not run,
  so the run keeps the refusal for the rest of the process,
  prints the one line of the weaker path,
  and runs the command once more in a process group of its own.
  The runs after it in that process start no launcher at all.
  A byte is the command starting:
  its exit status and its words are the run's answer,
  the warning quotes the matching line and says the command itself printed those words and ran once,
  and nothing is started again.
  A channel still open after the launcher ended,
  and a channel that could not be made at all,
  is a start that cannot be told:
  the run keeps the first status,
  quotes the line and says its source is uncertain.
  Check whether the command changed anything before repeating it.
  Only a confirmed refusal before launch is remembered and used to select the process group.
  Every other failure of a start does what it did,
  including a start that ran the program and then failed.
  What the marker costs is measured:
  about 1.0 ms of a program start
  (`/bin/true` 2.284 ms against 3.294 ms by median,
  40 interleaved rounds),
  which is 1.1 percent of this host's 89 ms scope start,
  and below what 25 interleaved rounds of that start can resolve
  (`doc/the-cost-of-the-mark-a-scope-start-writes-measured-2026-12-01.md`).
  What that costs is measured:
  a discovery that asked the version read `127.0` ms against `66.0` ms for one that reads the refusal instead
  (20 interleaved rounds on this host on 2026-12-01,
  a ratio of 1.92 with a per-round range of 1.69 to 2.33,
  `doc/the-discovery-of-a-route-timed-2026-12-01.md`),
  so the discovery is back to the one question it asked before the gate existed,
  and a host that refuses the deadline pays one refused start per process.
  One answer is not on that list and stops the call instead:
  a path the manager reports beside a job after a start that did not succeed at all,
  whether it spent its bound or lost its client before the bound,
  which is a stop that outlasts this tool's bound and would hold the scope launcher with no bound of its own
  (`RunError::RouteRefused`).
  The start's own answer does not decide it:
  a start that failed inside its bound leaves a job queued exactly as one that spent it does,
  and both are refused
  (amended 2026-11-28,
  `doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`).
  A program that outlives its run is killed on the scope path.
  On that process-group fallback,
  one that stays in the group is killed with the run,
  and one that leaves the group is left alive.
  A program that carries a `setsid` of its own leaves the group;
  what a process group holds is what the kill reaches.
  Its journal holds `pgroup starting` before the child starts and the process group after,
  and every recovery and every new transaction refuses such a journal,
  naming it,
  until a person runs `cargo-shadow acknowledge <journal directory>`,
  which asserts
  that every process or worker of that run that can modify the workspace has stopped.
  The acknowledgement is written under the workspace lock to that one journal;
  it overrides only the uncertainty of the containment
  (a weaker-path record,
  a record that is damaged or missing,
  a view that differs),
  never a recorded group that is observed to have a member,
  and the recovery's other checks still run.
  It is the file `acknowledged` in the journal,
  published whole by an atomic rename (a header line,
  the process id and the time of the acknowledging command,
  each ended by a line feed) with its directory synced;
  a reader counts it only as that whole record and only after making the file and its directory entry durable itself,
  so a partial file,
  or one the reader cannot make durable,
  does not count.
  The command tries the workspace lock and never waits for it,
  and an unfinished publication leaves the journal unacknowledged.
  The discovery of the manager's slice is bounded (the answer of `systemctl` is read under a deadline,
  a descendant that holds its pipes does not extend it,
  and the killed program is reaped within what is left of that same deadline),
  the route cache and the registry of unsynchronized directories are consulted without blocking,
  and the answer when either is busy is the conservative one.
  When a crate root or the central folder of kept files cannot be listed,
  the run prints that the number of kept files is unknown
  and where to look;
  it never refuses and never takes an unreadable place as small.
  A trivial run took 23.6 ms median in the test build,
  which asks the manager every time (18.4 minimum,
  33.5 maximum,
  30 runs),
  and 6.3 ms in the weaker path;
  the production build asks once per process,
  so its figure is lower by the cost of the question,
  which was not measured separately.
  Every run keeps a journal under `.cache/cargo-shadow/journal/<unique name>/`,
  created exclusively (a journal is never reused or truncated),
  with the snapshots synced and a `ready` record written last that lists every file with its length;
  a ready transaction's payload is frozen.
  A recovery decides every root of the journal:
  it keeps the leftover lockfile when its new versions pass the policy,
  and otherwise saves it as `Cargo.lock.refused` (or the first free `Cargo.lock.refused.N`)
  before putting the snapshot back.
  A root that failed and a root with no decision are never restored,
  so a lockfile and its manifests are never split.
  A `--breaking` run's manifests are in the journal (lossless path bytes,
  a versioned record,
  required by the ready record):
  a ready journal with a missing,
  short or unlisted file is kept.
  A journal with no ready record is removed only when every lockfile equals its snapshot (the copies are then redundant);
  otherwise it is kept and named,
  because a lost ready record looks the same.
  Before such a journal goes,
  each live file it stands for is made durable by the path the journal recorded,
  byte for byte:
  a manifest whose name is not UTF-8 is synced itself,
  never through the text a lossy conversion spells for that name,
  and a barrier that fails keeps the journal and names the file.
  That is what release `0.1.5-alpha.11` changed in this behaviour beyond issue 6528 (issue 6550,
  `1c0303a1ba`):
  `0.1.5-alpha.10` carried those live files as `String`,
  so such a manifest was skipped as absent (or another file under the spellable name was synced in its place)
  and the journal was removed while the live manifest had never been made durable.
  The control is
  `journal_recover::journal_recover_tests::an_unready_journal_of_a_manifest_that_is_not_utf8_is_kept_when_that_manifest_cannot_be_made_durable`:
  it arms the manifest's own data barrier and holds a file under the spellable name beside it,
  and on alpha.10's code it fails here:

  ```text
  the live manifest's own barrier was never reached, so the recovery asked for a name this file does not have: []
  ```

  (measured 2026-11-27 on this host,
  the red quoted in `doc/the-journal-control-that-makes-a-name-which-is-not-utf8.md`).
  A replacement temporary left by a killed run is reported and never deleted.
  Finishing a run has three phases that fail differently (round 7):
  the outputs are forced to disk (the owner's "Force at leaving";
  each lockfile and journaled manifest and its directory are synced);
  the completion marker is published (the journal is renamed to `.done` and the parent is synced);
  the journal is removed.
  A failure of the first two stops the command and is never hidden behind another error (an operational error of the install
  step,
  which would let the shim run the command again with `--locked`,
  is joined with it);
  only the removal of a journal that is already marked done is a warning.
  "Force at leaving,
  else background" has no background carrier in a command that exits,
  so cargo-shadow forces what must be
  durable at its exit barrier and syncs nothing else (the coordinator's pick of round 7,
  open to the owner's veto).
  A removal that stopped partway is finished by the next recovery,
  which syncs the parent before it deletes anything.
  The removal itself is the standard library's `remove_dir_all` over the journal folder,
  which asks no question about devices or mounts,
  so a file system mounted inside a journal folder is removed through as any folder's contents are;
  the folder is this tool's own,
  written by its own `begin` and renamed to `.done` by the same run a few instructions before this removal,
  so a mount inside it needs a run ended between the rename and the removal and a mount then made there,
  which is two faults,
  and it is a stated limit rather than a control
  (`src/journal_done_marker.rs`,
  `remove_done`).
  Data is synced before it is relied on:
  the displaced file (a failed data barrier is an error,
  never a settled outcome),
  every directory from the resolved kept directory up to the first directory that existed before the transaction (assumption b of
  the contract),
  every time a file is linked into it
  (the directory that holds the replaced file is not an anchor just because the file is there,
  since its own entry in its parent may not be durable;
  the path is resolved first,
  so a symbolic link and a relative path name the directories that really hold the entries;
  a pre-existing directory and its path are assumed durable,
  except one this process knows it left unsynchronized after a failed sync,
  which the walk goes through;
  nothing above the anchor is opened).
  Power-loss behavior depends on the filesystem honoring `fsync` and is not tested by fault injection.
  The kept directory is never capped and never emptied by the tool.
  Owner answer of round 6,
  "Warn past a count,
  never refuse":
  past 1,000 files every run prints how many files are kept there,
  their total size and the folder to review,
  and cargo keeps working.
  The 1,000 is the warning point,
  kept from round 5 and open to veto;
  the rate at which files are kept has not been measured.
  Before removing a kept file,
  make sure no program still has it open,
  because a program that holds it keeps writing to the inode,
  and a copy made earlier misses those writes.
- Nothing waits forever
  (owner rule of 2026-11-03:
  "nothing should ever wait forever or indefinitely").
  Locks are tried,
  never waited for.
  Every child process runs in a delegated scope of its own under a bound (above,
  "A killed wrapper's cargo";
  the weaker path is a process group).
  Every wait this program controls has a deadline:
  the question to the manager,
  the lifetime of a command,
  the draining of its pipes,
  the reaping of its child,
  the stop of a scope,
  and every lock (tried,
  never waited for).
  An ordinary blocking call of the operating system (`read`,
  `write`,
  `fsync`,
  `rename`) has no deadline of its own;
  the contract assumes such calls make progress,
  as the owner's "Assume the final disk save would never be cut short."
  does for the disk.
  At the bound the group and every process in it are killed and the run waits for `populated 0`;
  the error names the call and the command the user ran (quoted so it can be copied);
  after a normal exit any process left is killed too.
  A process that cannot be killed (an uninterruptible wait) is "not quiescent":
  install and update then stop with the lockfiles neither rolled back nor accepted and the journal kept,
  and the command is not run.
  Past that bound the stop keeps waiting while every member it lists has the stop pending and is in an
  uninterruptible disk wait,
  and refuses at a ceiling instead (the owner's answer of 2026-11-29;
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "How long `cargo-shadow`'s stop waits for a killed unit's members").
  The two facts are read from the kernel's own record of each member and of each of its threads:
  the state letter of `stat` (`D` is an uninterruptible disk wait),
  and the pending-signal masks of `status`,
  `SigPnd` for the thread and `ShdPnd` for the process,
  both of which carry `SIGKILL` (signal 9,
  bit `0x100`) while a stop has arrived and has nowhere to act
  (`proc_pid_stat(5)`,
  `proc_pid_status(5)`;
  `src/control_group_stop_report_members.rs`).
  A member in any other state ends the longer wait,
  and the run is refused at the bound it already had:
  a member that is running,
  sleeping where a signal wakes it,
  or stopped can act on the stop,
  and one that has exited can write nothing.
  A member whose record cannot be read is its own case and is never read as either held or gone:
  a member that went away between the listing and the read is proved ended by its descriptor and read as one that can
  write nothing,
  the account's own `EACCES`,
  a `/proc` entry another pid namespace or a mount hides,
  a descriptor that cannot be opened,
  and a listing bound that passed mid-read are all a record nobody read,
  so the stop refuses at its bound instead of waiting on a guess,
  and the refusal says the record could not be read and why.
  The ceiling is `STALL_CEILING`,
  five minutes,
  sized from what this machine's records hold:
  the kernel's own detector reported two tasks "blocked for more than 123 seconds" on 2026-11-22,
  a `linkat` on this pool waited 31.1 s on 2026-11-29,
  and two steps `git-policy` waits for were held for 37.153 s and 47.978 s on 2026-11-11
  (`src/bounded_run.rs`,
  where the derivation is written beside the constant).
  While it waits,
  the stop says one line on standard error every few seconds
  (`STALL_NOTICE_INTERVAL`) that names the stop,
  the time it has waited,
  the reason,
  the ceiling,
  and every member with its state;
  the refusal at the ceiling carries the same members and states and the whole time it waited.
  That refusal says how long the stop waited for `populated 0` and what it was waiting for:
  every process the scope and the groups below it still listed,
  with the group below the scope a member stands in and the state of its threads,
  so a reader can tell a member that has exited and only waits to be reaped (it can write nothing)
  from one that is alive,
  from a leader that exited behind a live thread (which can still write),
  and from one the kernel is holding with the stop pending.
  The members are named in one order,
  which the walk gives and the file system does not:
  the scope's own group first,
  then each group below it depth first with the greatest name first,
  and the processes of one group in ascending process id order
  (`Listing` in `src/control_group_stop_report.rs`;
  `doc/directory-listing-order.md`).
  The listing has a bound of its own (`LISTING_BOUND`),
  and it is looked at between reads,
  at the top of each group and before each member of it,
  so a scope with many threads is listed no further than that bound allows;
  the bound is never looked at inside a read,
  so a read that blocks delays a refusal past the bound by as long as it blocks:
  `cgroup.procs`,
  a group's directory,
  `/proc/<pid>/task`
  and one thread's `stat` are blocking calls of the operating system with no bound of their own,
  and the kept measurement beside the constant
  (`control_group_stop::measure_tests::the_listing_of_a_scope_with_this_many_threads_takes`)
  times a whole walk of such reads,
  never one of them.
  A listing that hit its bound,
  one that could not be read at all,
  and one that stopped at a group below the scope it could not read are said to have done so,
  and the members read before that are still named,
  rather than read as a scope whose members can write nothing.
  The listing reads the cgroup file system and enters a folder mounted below one of the scope's groups as it enters
  any other,
  where it reads a `cgroup.procs` file and a list of subfolders and no other kind of entry,
  so the processes such a file names are signalled with the rest;
  nothing of that reading removes a file,
  and making that state needs a mount inside this machine's own cgroup tree,
  which this account cannot make
  (`src/control_group_stop_listing.rs`,
  `listings`;
  `src/control_group_stop.rs`,
  `signal_members`).
  A member that has exited is never what refuses a command:
  the `populated` line of a group's `cgroup.events` counts no process whose last thread has ended,
  and `cgroup.procs` does not list one (measured on this host 2026-11-27,
  issue 6528;
  `doc/troubleshooting/a-cgroup-does-not-count-a-member-that-has-exited.md`),
  so a `git` left as a zombie does not fail an install.
  A later run settles the journal such a refusal kept,
  and which runs those are is a rule rather than a list of kinds:
  a run that checks or updates a lockfile of the catalog repository
  reads the kept journal before it does anything else,
  keeps the leftover lockfile when its new versions pass the policy
  (otherwise it saves it as `Cargo.lock.refused` and puts the snapshot back),
  removes the journal,
  and goes on to its own work.
  Measured 2026-11-27 at a refusal staged on a test build:
  `cargo check`,
  `cargo metadata`,
  `cargo update`,
  `cargo-shadow install`,
  `cargo-shadow update`,
  `install --dry-run` and `update --dry-run` settle it
  (`refusal_journal_next_runs_tests`).
  The journal belongs to the catalog repository's root and not to the crate the refused run was made in,
  so any of those runs anywhere in the repository settles it.
  A command that resolves nothing (`cargo fmt`,
  `cargo --version`),
  a run that is frozen (`--locked`,
  `--frozen`,
  `CI`,
  or `install --frozen-lockfile`),
  a run whose lockfile and remembered policy pass are already fresh (the fast path),
  and a run outside the catalog repository never read that journal,
  so they leave it for one of those runs and print nothing about it
  (`a_pass_through_after_a_refusal_leaves_the_kept_journal_and_says_nothing`,
  `a_frozen_run_after_a_refusal_leaves_the_kept_journal_and_says_nothing`,
  `a_frozen_install_after_a_refusal_leaves_the_kept_journal_and_says_nothing`,
  `a_run_on_the_fast_path_after_a_refusal_leaves_the_kept_journal_and_says_nothing`,
  `a_run_outside_every_catalog_repository_after_a_refusal_leaves_the_kept_journal_and_says_nothing`,
  measured 2026-11-27).
  Both `--dry-run` forms settle it before they look:
  each keeps or replaces the leftover lockfile,
  then restores what it snapshotted.
  No run reminds the person of a kept journal it leaves:
  that would be a change of what those runs print,
  which nobody has decided.
  Output is returned only when it is complete,
  and the pipe workers are cancelled when the call ends.
  Two runs of one process do not wait for each other and share no lock:
  each has its own scope.
  The bounds,
  with what was measured in this repository on 2026-11-04 (load average 6.2 to 6.9 on 32 CPUs,
  3 runs each):
  a cargo call 30 minutes (offline `cargo update`/`cargo metadata` took 0.05 s to 0.91 s;
  the cold-index case is unmeasured),
  a Git call shows no sign of work for 60 seconds and runs no longer than 11 minutes:
  the quiet window is 60 seconds (0.006 s to 0.018 s warm on 2026-11-04;
  the four calls took 46.6 ms to 194.6 ms on 2026-11-29 at one-minute load average 20.62,
  six rounds of five arms alternated,
  against a `git --version` control of 34.2 ms to 59.8 ms,
  and those readings carry the repository wrapper's own work because the calls start `git` from `PATH`;
  under the 2026-11-27 load of one-minute load average 103 to 232 the base read took 130.6 s and `git show` 1.2 s to 22.7 s,
  which stopped 49 working calls in 29 round folders of 2026-11-26 and is why a wall clock no longer ends one,
  issue 6555),
  and its ceiling is 660 seconds:
  five times the longest of those 2026-11-27 readings (130.6 s)
  rounded up to a whole minute by the rule the repository's Git wrapper uses for its copy ceiling
  (`package/git-policy/cli/SPEC.md`,
  "The command that makes a copy it did not start holds a ceiling on it").
  A stop of either call says what it waited for and for how long:
  the quiet window and the elapsed time,
  the bytes moved,
  the processor time used and the state its task was last seen in.
  The base picker reads this repository's configuration and references from the files with no Git start
  (`extensions.worktreeConfig` is followed),
  so the base read is off the path of every command here;
  this rule covers a declined base choice and the base lockfile reads,
  a `git check-ignore` that runs past that bound says what was stopped,
  for which path and after how long,
  and that the crate is then treated as not ignored,
  `file-enforcer write` 5 minutes (about 0.6 s),
  the dump download 1 hour (the dump is 2.0 GiB,
  so an assumed floor of about 595 KB/s),
  a registry request 120 seconds (unmeasured),
  a pause for an HTTP 429 at most 2 minutes (unmeasured:
  no `Retry-After` was observed),
  name searches 10,000 (kept names) and 100 (journals,
  taken names;
  collisions not counted).
  A per-call bound is not an end-to-end bound:
  five registry requests with four pauses can take about 18 minutes.
  The owner's rule justifies that a bound exists,
  not its number;
  each number is a measurement named beside it in the source,
  or a
  delegated pick under the owner's "Pick options as if I had picked them and invite veto when I say I'm back" (handover "Picks made
  under the owner's delegation"),
  open to veto.
  The one exemption is the user's own command that the shim starts after the checks (`cargo build`,
  `cargo run` and the like):
  it runs as long as the user lets it,
  and cargo-shadow does nothing while it runs.
- `cargo add` and `cargo remove` run cargo first and then only warn about dependencies that skip the catalog.
  They run no code of the dependency,
  and the policy is enforced by the install step of the next command that resolves or builds,
  which checks the lockfile they left.
  The policy is not applied at the moment of the edit;
  that is a decision,
  not an oversight.
- Until the checks pass,
  cargo's output is in the live lockfile,
  so a plain cargo that is not the shadow can build on it.
  A second shadow call never takes that lockfile for approved:
  only a remembered pass of the exact text approves it,
  so the second call checks it itself.
  A private lockfile that the checks approve before it is published is not possible with the pinned nightly,
  and the window is accepted and documented here (owner rule "Use as few locks as possible";
  delegated pick of 2026-11-03).
- The lean pass sizes an entry by the disk blocks it holds
  (`allocated_bytes_of` in `src/lean_removal/deletion_walk.rs`),
  and a file system need not have accounted the blocks of a fresh file yet:
  on this host's ZFS pool a file written a moment ago reports one 512-byte block
  until a transaction group commits
  (measured 2026-11-27:
  8192 bytes of one repeated byte reported 1 block written and 9 blocks eight seconds later,
  and 100000 random bytes reported 1 and then 217;
  `doc/troubleshooting/zfs-reports-one-block-for-a-file-written-moments-ago.md`).
  No entry the pass may remove is that fresh:
  a run record written within a day is never removed (`RECORD_PROTECT_SECONDS`)
  and only records past the retention age go (`RECORD_RETENTION_SECONDS`),
  a unit is kept until its last invocation is older than `GRACE_SECONDS`,
  and a tree until it has been idle for `TREE_IDLE_SECONDS` or `UNIDENTIFIED_TREE_IDLE_SECONDS`,
  so everything it deletes was written days before it read the sizes.
  What a fresh entry can do is understate one directory's total,
  which makes a cap reachable one pass later than it would be otherwise
  (the service runs a pass a minute,
  `PAUSE_BETWEEN_PASSES_SECONDS`).
  It changes no decision about what to remove:
  every decision is taken from an entry's own age against one of those windows.
- The step needs the network only for the policy checks of newly locked versions and for a frozen install's verification of a lockfile it has not seen;
  the lock check and the update run offline (the check drops `--offline` in CI,
  where no registry index is cached,
  unless your own command asked for offline).
- Before a run asks for a scope of its own,
  and once in the life of the process,
  it stops the empty `cargo-shadow-*.scope` units of this account
  whose control group is shown spent (`sweep_scopes` in `src/control_group_sweep.rs`).
  The owner chose this sweep on 2026-11-30 as one of three clean-ups
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "What clears a scope a `cargo-shadow` run leaves"),
  and its own words say what it costs:
  nothing proves such a scope abandoned,
  so this is an exception to "stop only what you started",
  and the grace it uses is a guess.
  What the exception reaches is every loaded unit of that name in this account,
  whatever made it:
  the sweep asks the manager for the pattern and judges what comes back,
  so a unit of that shape that a person's own `systemd-run --unit=cargo-shadow-...` made,
  that a probe of this repository's rounds made,
  or that this crate's own suite planted under this account's manager
  is judged beside this package's own leftovers and stopped by the same rules.
  A unit of that shape whose own directory is not in the slice this run is about to write in is listed and left:
  the kernel's two files are read beside that slice and nowhere else.
  The exception is cut as narrow as the kernel and the manager let it be cut,
  and it has two arms:
  a scope whose control group once held a process and holds none now has run and ended,
  so its unit is stopped at once,
  with no clock in the decision;
  and a scope whose group never held one is told from a run filling its own group by the manager's own state,
  not by time:
  `scope_enter_running` attaches the process and only then makes the unit active
  (`src/core/scope.c` at v262.2,
  the version this host runs,
  attaching at line 399 and setting the state at line 412),
  so a scope that is empty and whose unit the manager does not report `active` is a run filling its own group,
  and it is left whatever its age.
  A run that has just ended is one of these units too:
  its group holds none once its program has ended,
  and the manager has not collected its unit yet,
  so another run's sweep stops it at once and says so.
  Nothing is harmed by that stop
  (the group is empty and the manager was about to free the unit),
  and the line does not claim to know which run left the unit,
  because the kernel's files cannot say.
  What is left is a unit the manager made active with a group that never held a process,
  which is the state it leaves when it adopts a process that has already exited
  (`doc/troubleshooting/systemd-scope-adopting-an-exiting-pid-stays-running-empty.md`),
  and only its age decides that:
  a sweep stops it once it has been active for `SWEEP_GRACE`,
  which is 10 s,
  and its age is read on `CLOCK_MONOTONIC`,
  which is the clock the manager's own `ActiveEnterTimestampMonotonic` is on
  (`man 5 org.freedesktop.systemd1`),
  and never from `/proc/uptime`,
  whose first number counts the time the machine spent suspended
  (`man 5 proc_uptime`,
  `man 2 clock_gettime`):
  a sweep that subtracted one clock's stamp from the other's reading would spend the grace of every unit
  that became active and was empty after any suspend.
  A stamp of `0` is one no clock can place:
  it is what the manager answers for a unit that never became active,
  so it is no unit's age,
  and the sweep leaves such a unit instead of reading it as one that became active at boot
  (`doc/troubleshooting/systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once.md`).
  The measurement beside that constant is 300 real scope starts on this host on 2026-11-30:
  the group was seen empty in 299 of them and became populated 0.47 ms to 15.1 ms after that first sight
  (median 1.03 ms,
  9 in 10 under 10.1 ms,
  a look every 15.2 µs),
  while a whole start took 4.3 ms to 163 ms,
  so the grace is 660 times the slowest empty period measured and 61 times the slowest whole start
  (`doc/the-empty-window-of-a-healthy-scope-measured-2026-11-30.tsv`).
  The second is 200 real scope starts on the same host the same day,
  150 of a half-second program and 50 of a program that ends at once,
  with the manager's `ActiveState` asked 1370 times and every answer read beside the group's
  `cgroup.events` and `pids.peak`:
  not one of those pairs was `active` with a group that held nothing and had never held anything,
  which is the pair the second arm stops on.
  The manager's own `ActiveEnterTimestampMonotonic` lay after the group had been seen holding its process
  in 124 of the 200 starts,
  a median of 56.5 µs after it,
  and at most 545 µs,
  and its own broadcast of `ActiveState=active` arrived after that in 190;
  in the other 76 and 10 the change fell in a span no reading of the group covered,
  the machine having kept this process away for up to 23.5 ms,
  so those readings say what they saw and not when,
  and none of them said active-and-empty either.
  Those reads do see that state where it exists:
  a scope the manager adopts an already exiting process into answers `active`,
  with `populated 0` and `pids.peak` 0 beside it,
  six reads over a second and a half,
  and it is stopped afterwards
  (`doc/the-managers-state-beside-a-starting-scopes-group-measured-2026-11-30.tsv`,
  `doc/the-managers-state-beside-a-starting-scopes-group-that-ends-at-once-measured-2026-11-30.tsv`,
  `doc/the-readings-around-a-starting-scopes-first-process-measured-2026-11-30.tsv`,
  `doc/a-scope-made-active-with-a-group-that-never-held-a-process-measured-2026-11-30.tsv`).
  The sweep asks the manager one thing,
  and it is a read:
  `systemctl --user --no-ask-password show cargo-shadow-*.scope --property=Id --property=ActiveState --property=ActiveEnterTimestampMonotonic`,
  so the manager's own pattern keeps a unit of another name out of the answer
  (`SCOPE_GLOB` in `src/control_group_sweep.rs`);
  each unit's two kernel files are then read out of the slice the run is about to make its own scope in.
  A unit whose `pids.peak` cannot be read is left and nothing is said about it:
  that file exists only where the group's parent enables the pids controller,
  so an older kernel or such a parent leaves a group this step cannot judge,
  and it says nothing rather than guessing
  (the end-of-run step,
  above,
  asks the manager once in that state instead,
  because there the run has its own proof that no writer is left).
  A unit is stopped only through `retire_unit`,
  the same one-question stop the end of a run asks,
  bounded at `RETIRE_BOUND`,
  and exit status 5 counts as a unit the manager had already collected.
  The lines are the whole of what a person sees:
  one line per scope the manager stopped,
  naming it and the fact it was judged by
  (`its control group held a process and holds none now`,
  or its age against the grace);
  one line for a manager that cannot be reached,
  saying that no scope was looked for and what the manager answered;
  one line for a unit whose stop the manager refused or did not answer,
  naming the exact command that ran;
  and nothing at all otherwise,
  which is the ordinary run.
  The whole step is bounded too,
  at `SWEEP_TOTAL_BOUND`,
  ten seconds:
  one bound per question leaves the number of leftover units deciding how long a run is held,
  and a manager that answers the listing and then stalls on every stop held one for five seconds a unit.
  The measurement beside the ten seconds is the one question's 4.4 ms to 18.8 ms (median 5.7 ms,
  forty calls,
  2026-11-30) and the 0.7 ms to 307 ms a removal of an empty group's unit took on the same host,
  so the budget is 32 times the slowest removal measured,
  and it leaves the smallest bound in the tool,
  a Git call's 60 s quiet window,
  fifty seconds of its own.
  A sweep still meeting unanswered stops when the ten seconds are gone stops asking and prints one line saying
  how many scopes it left unjudged;
  those are cleared by a later run,
  by their own deadline or by a manager reload.
  A scope whose `pids.peak` cannot be read,
  which an older kernel or a parent without the pids controller gives,
  is left without a word:
  the arm that needs no clock is the only one that file decides,
  and a group whose past cannot be read is not proved to have run.
  A manager that cannot be reached never stops a run:
  the control group is used where available and its absence may not stop a cargo command.
  What the exception still risks:
  nothing in the kernel says an empty scope is abandoned,
  so a unit that became active and then waited out the grace with nothing in its group is stopped,
  and two states reach that:
  a unit of this name another tool made,
  which the sweep cannot tell from this package's own and which the name is the only guard against;
  and a unit a killed launcher left behind after the manager made it active and before the program was ever attached.
  A healthy start cannot be in the second state:
  the manager attaches the launcher and only then makes the unit active
  (`scope_enter_running` at `src/core/scope.c` at v262.2),
  so a first run filling its own group is never a unit that became active with nothing in it,
  and the sweep leaves it whatever the clock says.
  A scope whose processes all left before they could be attached is refused outright
  ("No PIDs left to attach to the scope's control group,
  refusing."),
  so a unit that is active with an empty group has no program left to run.
  The lines,
  read in the manager's own source at the tag of the version above (`v262`):
  `src/core/scope.c:387` is `scope_enter_running`,
  `:399` is the attach,
  `:405` is the refusal,
  and `:412` is the state set to running.
  The one state the grace arm was written for is the one the section above names:
  a process that was already exiting when the manager wrote its id into the scope's group
  (issue 6578),
  which leaves the unit active with an empty group and with no empty notification ever arriving,
  and it is a leftover of a run that has ended.
  The decision of 2026-11-30 names that arm from the other side
  ("two shells that start in the same second under load"),
  and the manager's order is why the second shell's sweep cannot meet the first one's start.
  What neither kernel file answers is whether a group ever held a process where that file is not there at all,
  and such a unit is left.
  Measured on this host on 2026-11-30,
  200 real scope starts never showed a unit active while its group held nothing and had never held anything,
  and the counts and their tables are in the section above.
  The kernel's files cannot narrow the first state further;
  a marker in the unit's name could tell another tool's unit from this package's own,
  and it would separate nothing of the second state the manager's own order has not,
  and nothing in the package writes one today.
  Measured 2026-11-30 against a build of `main` without the sweep,
  the same shadow call making four scoped cargo calls in a fixture,
  twelve passes alternating the two arms:
  median ratio 1.0045 with a range of 0.713 to 1.661
  (the median of the twelve ratios,
  the mean of the two middle readings 1.003 and 1.006;
  the arm's own medians are 385.7 ms with the sweep and 391.6 ms without it),
  and one question to the manager measures 4.4 ms (shortest) to 18.8 ms (slowest) with a median of 5.7 ms over
  forty calls on the same machine at load average 21 on 6 CPUs.
  The ratio's range is the machine's own spread,
  not a cost that appears in it:
  a positive control that made the sweep's own question sleep 300 ms moved the median to 1.092 with a range of
  0.923 to 1.406,
  and the control's whole range sits inside the sweep arm's,
  so by range the two arms cannot be told apart,
  although the control added 300 ms to a call of about 357 ms.
  That is what the ratio table can say:
  the sweep's own cost is smaller than the spread of one caller's four cargo calls on this machine,
  and this measurement therefore bounds the sweep's cost above at one manager question and its two file reads
  per scope,
  which is where the separate question table comes in:
  one question is 5.7 ms at the median here,
  measured on its own rather than through a ratio.
  Both medians are recomputed from the committed tables by taking the middle value of each table's own ratio column,
  twelve passes of the sweep table and six of the positive control.
  The tables are `doc/the-cost-of-the-sweep-measured-2026-11-30.tsv`,
  `doc/the-cost-of-one-manager-question-measured-2026-11-30.tsv`,
  `doc/the-positive-control-of-the-cost-measured-2026-11-30.tsv` and the empty-window table above.
  The controls are over a stand-in manager and a stand-in slice with the clock handed in
  (`src/control_group_sweep_tests.rs`,
  `src/control_group_sweep_reports_tests.rs`):
  a scope that held a process is stopped at once,
  one that never held one and is young or not yet active is left,
  one that never held one and is older than the grace is stopped,
  one that holds a member is never stopped,
  a unit of another name is never listed,
  a manager that cannot be reached stops nothing and says one line,
  a unit the manager had already collected is asked for and not claimed as stopped,
  two runs that start together leave the first's young scope alone,
  and the sweep asks the manager once per process.
  Six more hold the branches this paragraph's own claims rest on:
  a group with no `pids.peak` is left and nothing is said,
  a unit whose stamp this machine's clock cannot place is left,
  an uptime file that holds no number stops only the groups the kernel proves have run,
  a stop the manager refuses is one warning naming the command that ran,
  a member the last look before the stop finds is not stopped over,
  and the settings the binary sweeps with are the route's manager and slice with the two shipped constants.
  The last look is the only read a control hands in instead of the kernel's own,
  because a fixture's kernel files cannot change between two reads of one sweep
  (`SweepSettings::last_look`).

## Keeping the build folders lean

`cargo-shadow lean` removes what nothing needs from the build folders of this machine.
Plan,
measurements and the owner's decision of 2026-11-07 ("A to F,
B allowed (Recommended)"):
[`doc/planning/lean-build-dirs.md`](../../../doc/planning/lean-build-dirs.md).
The numbers (grace periods,
idle periods,
retention,
caps) are in `src/lean_policy.rs`,
each beside the measurement it rests on,
and are coordinator picks with the owner's veto open.

A dry run previews one kind of cleanup in a checkout without removing anything:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cargo-shadow/cli/asset/readme/preview-lean-run-records.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-lean-run-records-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-lean-run-records-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-lean-run-records-still-light.svg">
<img src="asset/readme/preview-lean-run-records-animated-light.svg" width="1024" height="134" alt="Terminal recording: cargo-shadow lean run --dry-run --only records, piped through head --lines=2, lists one old verification record it would remove.">
</picture>
</a>

`cargo-shadow lean run --dry-run --only records` also reports free space on `/` and the home folder before and after;
the recording pipes the output through `head --lines=2`,
so those figures of the machine stay out of the cast and pictures.

Six mechanisms
(the order a run takes them in is its own section below):

- A,
  toolchain-keyed build folders.
  For a host cargo run the shadow sets `CARGO_BUILD_BUILD_DIR` for the child cargo only,
  to `<base>/toolchain/<toolchain>/<xx>/<14 hex>`,
  where `<base>` is what precedes `{workspace-path-hash}` in `build.build-dir` of `$CARGO_HOME/config.toml`,
  the toolchain is a leading `+name` argument or `RUSTUP_TOOLCHAIN`,
  and the key is SHA-256 of the canonical workspace root.
  It sets nothing when the user already set `CARGO_BUILD_BUILD_DIR`,
  when no `build.build-dir` template ends in `{workspace-path-hash}`,
  or when no toolchain is known.
  A ledger file `.cargo-shadow-workspace` in the folder names the workspace.
  Runs that bypass the shadow (an IDE starting cargo itself) and container builds keep their own location
  and are reached by B to F.
  The container runners (`package/ide/app`,
  `package/nested-wayland-session/cli`) are not changed.
- B,
  the sweep of units an older compiler built.
  In each profile directory the newest compiler group (the `rustc` field of the fingerprints) and every group invoked within the grace period stay;
  the rest,
  with the incremental directories written before the newest group first ran,
  goes.
  A profile directory with one compiler group is left alone.
  The reader of fingerprint files is the one the owner allowed
  (`doc/decision/cargo-build-dir-host-cache.md`,
  amendment of 2026-11-07T22:19:43-05:00);
  a layout it does not know is left untouched and reported,
  and a fingerprint whose `rustc` field cannot be read is a unit nothing is judged from:
  it is left untouched and named in the pass's refusals,
  so a profile directory of unreadable fingerprints does not read as one with nothing to do.
  Every name of a build tree that reader opens is opened by the rule that never waits,
  a name that is not a regular file is refused rather than opened,
  and the read of a profile directory obeys the run's deadline:
  a walk the deadline stopped is reported as a skip and nothing in that directory is judged,
  because a list a walk did not finish is not the list of what the directory holds.
  A checkout target with an unreadable directory or a profile beyond the search depth stays intact,
  including any profiles already found in that target.
  The sweep still reads the other targets.
  Its report shows the total excluded and a sample of the paths with the reason for each.
  If the listing deadline expires,
  the sweep preserves its starting position and judges no profiles.
  See [why the sweep used to report a timeout for a deep profile][profile-timeout].
  Both mechanisms of this pass read the same profile directories,
  so the same skip or the same refusal is named once in the report rather than once per mechanism:
  a real pass logged 48 lines of `left alone ... unknown layout` where 24 folders were meant,
  and two notes are the same only when the whole line is,
  so a distinct reason for one folder still appears.
- C,
  verified-idle trees of the host build base.
  A tree goes only when its workspace is confirmed gone (ledger,
  or a lead from dependency information),
  or its toolchain is retired
  (and that line says which of three states the workspace it knows is in:
  that it exists,
  that it is gone,
  or that the tree's own files name one and it is not confirmed gone,
  and the last of the three also covers a tree nothing names at all,
  so a dry run tells a live workspace's tree from a gone one's and from one whose workspace the pass cannot place,
  Low 4 of the second-pass read of `0.1.5-alpha.23`,
  completed in the second-pass read of `0.1.5-alpha.24`,
  and made true of the line in the read of `0.1.5-alpha.25`),
  or nothing identifies it and it has been idle longer;
  no other tree's workspace lies inside it;
  every profile directory yields its build locks;
  and no process uses anything under it.
  A directory below a shard of the base that holds no profile directory,
  no `.rustc_info.json`,
  no ledger and no `CACHEDIR.TAG` that is an ordinary file beginning with the Cache Directory Tagging signature,
  a link at that name being no tag and the bytes behind one never read in its place,
  is not a build tree:
  the pass names it as one it left alone,
  and neither judges nor removes it.
  A lead is a prerequisite that a rule of a dependency-information file lists after its colon,
  never the head of a rule:
  a tree copied from another tree names the tree it was copied from in its rule heads,
  and a head is an output the build wrote,
  not a source anything was built from,
  so a head read as a lead named a file that never existed and made a live tree look abandoned
  (issue 6676).
  A prerequisite under the build base is no lead either,
  and that is the second half of the same defect:
  a copy's rule lists the files its origin's build wrote into the origin's own tree
  (an `OUT_DIR` file a build script generated and a unit includes),
  the copy's own tree is not the origin's,
  so such a path became the copy's lead and said nothing about the copy.
  While the origin was there the copy was kept for the wrong reason,
  and once the origin tree or that one file went,
  the copy read as abandoned
  (Medium 1 of the alpha.20 read,
  amended 2026-11-28).
  A prerequisite is a lead only when it names a source a tree could have been built for,
  so the registry under this run's `CARGO_HOME`,
  its git checkouts,
  `rustlib` and the toolchains are no lead whatever they are called.
  The reasons a tree is kept or removed name the prerequisite and the file it was read from,
  each quoted,
  so a space or a colon inside a name cannot be read as the end of it.
  A copy is a tree of the base whose dependency information lists a file another tree of the same base wrote:
  it is not the origin's tree,
  its rule heads name the origin's outputs,
  and nothing it lists names its own workspace,
  so it is judged as a tree nothing identifies and waits twenty-one days.
  Every dependency-information file of every profile directory of a tree is read,
  in one sorted order the file system's listing cannot change,
  nothing counts them,
  and one lead that exists keeps the tree:
  a tree whose first file lists a source that is gone and whose last lists one that is there is a live tree
  (Medium 3 of the alpha.20 read,
  and Medium 1 of the alpha.21 read,
  where a tree was removed after the reader had read only its first three hundred files).
  The read keeps three bounds:
  one file's bytes,
  the pass's own deadline,
  and a folder it could not read.
  A file longer than `DEPENDENCY_FILE_BYTES` (4 MiB,
  thirteen times the largest one this account's base held on 2026-11-28),
  a read the deadline stopped,
  and a folder the reader could not list each leave the tree kept under its own reason,
  which names the file or the folder and why it was not read,
  because a removal is decided only by leads every file of the tree was read for.
  The folders that bound it are the `deps` folder of a profile directory,
  a unit's `out` folder,
  the package folder above a unit,
  and a profile directory the walk cannot enter;
  a listing that fails part of the way is the same case,
  because the standard library ends a directory stream at the first error and the files after it are read by nothing
  (Medium 1 of the second-pass read of `0.1.5-alpha.22`).
  A profile directory is a directory that holds a Cargo lock file or one of the five directories Cargo writes inside one,
  and the walk enters three levels below the tree (`PROFILE_DEPTH`),
  asking the children of the deepest directory it stops at for a lock file or a marker:
  a profile directory four levels down keeps the tree and is named,
  and one five levels down is still not seen,
  which Cargo does not write.
  The activity read answers a folder it could not list the same way,
  so a tree whose writes nobody could see is skipped rather than timed:
  the tree's own folder,
  the profile directory,
  the five folders Cargo writes inside one
  (`build`,
  `deps`,
  `incremental`,
  `.fingerprint`,
  `examples`),
  and each unit's folder all answer a listing that failed,
  and the line names the folder
  (Medium 3 of the second-pass read of `0.1.5-alpha.23`).
  A tree whose ledger is there and cannot be read is kept under the same kind of reason and the ledger is named,
  because the folder's own name proves it was made for some workspace and a ledger nothing could read is no evidence that the
  workspace is gone;
  a ledger that is not there at all is a tree from before the record or one whose record was removed,
  and its dependency information decides it as it always did
  (Medium 4 of the second-pass read of `0.1.5-alpha.23`).
  That arm is asked of a tree of either layout and before the retired-toolchain arm,
  so a tree whose ledger could not be read is not removed on a retirement;
  it has no age limit and its line names the ledger,
  which is what it keeps and for how long (Low 3 of the second-pass read of `0.1.5-alpha.24`).
  A tree whose dependency information could not be read whole,
  or whose folder could not be listed,
  is asked after the retired-toolchain arm,
  so under a toolchain nothing pins it is removed on `its toolchain is retired and its workspace is unknown`:
  its toolchain cannot be built again whatever its leads name,
  and the keep it would have had is worth nothing then
  (Low 4 of the second-pass read of `0.1.5-alpha.25`,
  which is the state the sentence above was read as denying).
  A symbolic link at the ledger's name that names nothing is that state and not an absent record,
  because the record is there and nothing read it
  (Medium 3 of the same read),
  and a folder whose `fingerprint` name holds a plain file is a folder that could not be listed,
  which keeps the tree for good with the folder named in the line
  (Low 3 of the same read).
  A tree that was gone before the pass judged it counts as judged,
  so the pass is finished rather than read as cut by its deadline.
  A file's length and modification time are read before it and after it,
  and a file that moved between the two answers as one the pass did not read whole,
  because a build script writing it can leave a path cut in the middle that names nothing and reads as a gone lead
  (Low 4 of the same read).
  A tree whose one file is over the bound keeps its tree for good and reads that file again on every pass:
  the bound is thirteen times the largest such file this account held on 2026-11-28,
  so no tree here is affected,
  and a reader that skipped the file instead would remove a tree on leads it never weighed
  (Low 5 of the same read).
  A folder of the base that is there and cannot be listed hides the trees inside it,
  so those trees are neither judged nor counted and a line of the summary names the folder and why:
  the count that follows says how many trees the pass judged of the trees it was given,
  which are the trees it could read
  (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
  Idleness is read from the file times and the pass's own clock,
  so a clock stepped weeks forward would put every tree past its bar at once.
  The pass weighs the times against the wall clock less any step it was set forward by,
  which it keeps in `lean-clock` beside its other records,
  and a record it cannot read keeps every tree for that pass and says so in one line:
  the fourth record below and `doc/how-a-pass-tells-its-own-clock.md` describe that record and that rule,
  and this paragraph sits in the units section of this file,
  the one on removal by age.
  The High 4 of the second-pass read of `0.1.5-alpha.29` is that record,
  and the High 1 and the High 3 of the same read are the ages it missed.
  (Low 6 of the second-pass read of `0.1.5-alpha.26`.)
  The prerequisite is read with every producer's escaping:
  a backslash and a space are one space in a path,
  and a tab or a no-break space is part of the name it is inside,
  because rustc escapes neither and a cut at it answers a fragment of a path;
  `$$`,
  `\#` and a backslash before a tab are answered as the readings a C compiler's own escaping gives the same bytes,
  and so is every backslash that stands directly before a space,
  which both compilers write twice and then escape the space after:
  GCC's `munge` (`libcpp/mkdeps.cc:131-186` at `d2ad1dba8cb9d4f2a6a585bf3abca6502300c393`) and clang's `quoteMakeTarget`
  (`clang/lib/Basic/MakeSupport.cpp:14-38` at `2768887e5a7482cc8e372ffcbda7a64137076539`,
  whose comment at `:66-82` spells out that the folder `a\ b` is written `a\\\ b`).
  The joined reading of those bytes holds two backslashes where the path holds one,
  so a run of an even number of backslashes that a space follows is read as half as many and the space,
  and the bytes as written stay the first reading,
  so a path that really holds them is still named
  (Low 1 of the second-pass read of `0.1.5-alpha.25`).
  A rule a compiler broke after a backslash is read as one rule.
  A reading of those bytes that does not start at the file system's root is a fragment of the path and names no lead:
  the space written as a backslash and a space is one path,
  and the token after the backslash,
  `bar/src/lib.rs`,
  is what the same bytes spell and not what any rule listed as a prerequisite,
  so a tree nothing identifies is not removed at seven days on a name no build listed
  (High 1 of the second-pass read of `0.1.5-alpha.23`).
  A token a rule broke into at an escaped space is a lead only where something is there at it:
  a file,
  a folder,
  a symbolic link that names nothing,
  or a path whose absence cannot be read,
  because the test is that the entry is not confirmed gone and not that it is a file,
  and every one of those is what the token would name if it is the other reading of the same bytes
  (Low 4 of the second-pass read of `0.1.5-alpha.25`),
  whichever end of the path the token is:
  the leading token of an escaped-space path is an absolute path ending in a backslash,
  and with a space in `HOME`,
  `CARGO_HOME`,
  `RUSTUP_HOME` or the build base the exclusions sit after the space,
  so that fragment became a lead and a tree nothing identifies went at seven days
  (High 1 of the second-pass read of `0.1.5-alpha.24`).
  A token with nothing at it names no lead,
  so a tree whose only evidence is one waits twenty-one days;
  a token a file is there at is the other reading of the same bytes,
  the path whose own last character is a backslash,
  and a rule whose last token is that path names it too
  (Medium 2 of the alpha.20 read,
  Low 6 of the same read).
  The other readings that are whole paths stay:
  the path the producer wrote,
  and a C compiler's escaping of the same bytes.
  The bytes are kept as they are,
  so a path reaches the file system as the file holds it.
  A name that is not UTF-8 cannot be read out of such a file on this account's ZFS pool,
  where such a name cannot exist,
  and rustc writes the replacement character for one before the bytes ever reach the file
  (`to_string_lossy`,
  `compiler/rustc_interface/src/passes.rs`),
  so the reader's byte-for-byte answer is a property of the reader and not a case this account can reach.
  A token that ends in a backslash is read both ways,
  as the first half of an escaped space and as a path whose own last character is a backslash,
  and the file system says which of the two names a file
  (Medium 2 of the alpha.20 read).
  What that costs:
  a tree whose only evidence was a prerequisite under the base now waits twenty-one days where it waited seven,
  and a tree that lists any existing source outside the base is kept while that file exists,
  which both err toward keeping.
  A prerequisite that is not absolute is one the reader cannot resolve,
  because it is named against the directory the compiler ran in,
  so it names no lead and the tree stays at the twenty-one-day bar.
  That is an asymmetry when the same tree's files also list a gone absolute prerequisite:
  the seven-day bar applies on that one gone path
  although the tree's own sources are the relative names nobody read.
  It is stated here because it is a bar an owner weighs and not a defect of the reader,
  and every dry run and real pass counts it:
  `judged on a gone absolute lead while the same files also list relative prerequisites, which name no lead because the reader cannot resolve them: N tree(s) judged on that evidence, whether they went, were kept inside their period, or were skipped; the seven-day bar reaches these and the twenty-one-day bar does not`
  (Medium 3 of the second-pass read of `0.1.5-alpha.22`).
  A workspace counts as gone only when its absence is confirmed:
  a path whose metadata cannot be read,
  an entry under a directory this user may not search,
  or an I/O error,
  may be a live workspace,
  so the tree stays,
  and the ledger that names such a workspace keeps the tree holding it.
  A workspace on a file system that is not mounted is the other such state,
  and it is the one a person meets:
  an unmounted file system leaves its mount point as an ordinary directory,
  and every path below it answers `NotFound`,
  so the workspace,
  the source a dependency file lists and the registered checkout all read as confirmed gone
  and the tree went at the seven-day bar while the nightly their lock pins was retired
  (Medium 2 of the second-pass read of `0.1.5-alpha.25`).
  Five facts are what the pass can tell that state by,
  without mounting anything
  (`src/lean_mounts.rs` and the rule in `src/lean_mounts/absence.rs`):
  a folder at or above the path is the root of a mount now,
  which the kernel answers about one folder
  (`statx(2)` and `STATX_ATTR_MOUNT_ROOT`,
  `src/lean_mounts/is_a_file_system_mounted_there_now.rs`),
  so a file system is mounted there and what is missing below it is missing;
  the mount table this pass read named such a folder and the kernel says no file system is mounted at it now,
  so that file system left while the pass ran and what is missing below it may be on it;
  a register of mounts (`/etc/fstab`) names such a folder,
  so a file system is meant to be there;
  a pass of this tool saw a file system mounted at such a folder,
  which is what the record `lean-mount-points` in its state directory holds;
  or the folder that held the path holds nothing,
  so a file system that is not mounted there answers exactly as the folder does.
  After the first of those,
  an absence is gone only when no other fact names the folder that held the path or a folder above it,
  and the line names the workspace,
  the folder the fact is about,
  which fact leaves it open,
  and what a person does about it:
  mount the file system and run again,
  or remove the line in the record,
  the register's row or the empty folder the line names
  if nothing will be mounted there again.
  The mount point is the fact and the folder the pass happens to stop at is not,
  because an unmounted file system leaves an empty folder and two things then put other folders in the way:
  something that writes into the bare mount point itself (cargo recreating its registry,
  a tool recreating a cache folder),
  and something that writes a folder below it and then a workspace below that
  (`~/.cache` holding `monochromatic-dev/test-scratch/<run>/package/...`)
  (Medium 2 of the second-pass read of `0.1.5-alpha.26`,
  and Medium 2 of the second-pass read of `0.1.5-alpha.27`,
  where the deepest folder that was there was a stray folder below the recorded mount point,
  so trees under it went at the seven-day bar and a registered worktree below it was dropped with the nightly it pinned).
  So every folder at or above a path is asked about,
  deepest first,
  and a folder the kernel says a file system is mounted at now is passed over:
  what is missing below a mounted file system is missing.
  A folder the mount table named when the pass started and that the kernel says has no file system mounted at it now
  is the state a pass cannot see from its own reading:
  the file system was unmounted while the pass ran,
  a pass may last five hours (`RUN_DEADLINE_SECONDS` in `src/lean_policy.rs`),
  and what is missing below such a folder is kept by that pass and named in its line,
  with the remedy that the next pass reads the mount table when it starts.
  Every pass asks the kernel about a folder at the moment it would otherwise answer on the table alone,
  which costs one `statx` of one path:
  a pass over 40,000 trees costs 1.0251 times the pass before this one,
  measured on a rented machine
  (`doc/the-file-system-that-left-during-a-pass-2026-12-01.md`,
  section "Step 4").
  Two arms of that question cannot be asked at all,
  and each of them answers that a file system is mounted there,
  so the reading of the table stands on that arm:
  a refusal other than `ENOENT`,
  which is a kernel before `statx` (`ENOSYS`) or a folder this account may not search (`EACCES`);
  a kernel or a file system whose mask does not report the mount-root attribute.
  On such a host the mend of issue 6842 does not reach:
  a file system that left during a pass is not seen to have left.
  An automount point is no arm of that kind:
  the kernel does answer about it,
  and the answer is that a file system is mounted there,
  which `AT_NO_AUTOMOUNT` leaves as the mount that is there rather than following it to what a trigger would mount,
  and which is the root of a mount whether or not anything is mounted over it,
  because the trigger is a mount of its own.
  The folders below such a point are the daemon's and not a mounted file system's,
  so an absence below a point the table names once,
  whose own line is an `autofs` mount,
  is kept,
  and its line says that an automount whose daemon is gone answers as an absent folder does
  (`src/lean_mounts/an_automount_point_nothing_is_mounted_over.rs`;
  L-1 of the second-pass read of `0.1.5-alpha.32`,
  issue 6892);
  a file system the trigger mounted over its own point names that point a second time,
  and an absence below a mount point of any other kind is the deletion the arm answers `Gone` for.
  A mount point the table names answers `Mounted` there whatever became of its file system,
  the folders where a bind mount of it leads are asked of the register and of the record,
  and when the register names no folder there and the record can be read and names none either,
  the arm answers `Gone`:
  a tree whose ledger names a workspace under that mount point,
  idle past the seven-day bar,
  is removed on that arm's account,
  which is what `0.1.5-alpha.30` did with it,
  and the removal's own last look asks the kernel the same question about the same folder,
  so it also answers that a file system is mounted there and the tree goes then too,
  while the same state on a kernel that reports the attribute answers `MaybeNotMounted` and keeps the tree.
  The decision over what `statx` returned stands in two functions of that file,
  one over a whole return value and one over the two attributes,
  so a control hands in an answer and needs no kernel of another age:
  the refusals and the missing folder by an error code,
  the mask by clearing the mask of a real answer,
  and the automount point by holding the flag the one lookup is made with
  (`src/lean_mounts/is_a_file_system_mounted_there_now.rs`,
  and its tests beside it).
  A further control asks about a real folder of mode `0o000` below which this account may not search,
  and it is the one control of them that depends on the account it runs as:
  root holds `CAP_DAC_OVERRIDE`,
  so the fixture is a folder root may search,
  and the control takes the crate's skip there rather than asserting
  (`doc/the-round-that-holds-three-arms-of-the-question-about-a-mount-2026-12-01.md`).
  A lookup below an automount point does trigger it,
  because the flag covers the last component only;
  this question is asked about folders the mount table names and never about a folder below one,
  and a read of a workspace below such a point is such a lookup.
  What is closed is the window between that question and the removal:
  a tree the rule qualified carries the mount points its reason rests on,
  which are the folders at or above its workspace,
  under the spelling the path has and the one its links lead to,
  that this pass's mount table names as a mount point,
  and the removal asks the kernel about every one of them as the last act before its rename
  (`src/lean_idle_trees/qualified_tree_removal.rs` and `src/lean_mounts.rs`,
  `mount_points_an_absence_rests_on` and `the_mount_point_whose_file_system_left`).
  A file system that left inside the locks,
  the second activity read,
  the process scan or the identity read is then seen,
  the entry stays where it is,
  and the line names the folder a person mounts
  (`doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`).
  What that costs:
  one `statx` of each mount point the reason rests on per removal,
  which over a pass that removed two thousand trees is nothing this machine can measure,
  while the other way,
  a second read of the whole mount table at every removal,
  costs four per cent of the same pass
  (the three arms and their paired ratios:
  `doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`,
  step 5).
  What is left is the instant between that last look and the rename,
  which no lookup covers,
  and one unmount reaches it:
  a lazy unmount (`umount -l`,
  `MNT_DETACH`) detaches at once,
  while an ordinary unmount is refused with `EBUSY` for as long as any process holds a descriptor on the file system.
  So the removal also holds one `O_PATH` descriptor on every mount point its reason rests on,
  from before it takes the locks to after its rename
  (`hold_the_mounts_at`),
  and an ordinary unmount cannot reach any step of the removal;
  the only way past both halves is a lazy unmount inside that one instant
  (what a descriptor does to an ordinary and to a lazy unmount,
  measured on a rented machine:
  `doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`,
  step 2).
  No state built reaches a wrong removal through that instant:
  the state the page measured has a workspace that was never inside the file system mounted above it,
  so the pass read that workspace as gone before the unmount and after it,
  and the wrong removal the instant is about needs the workspace to be on that file system,
  which no state built
  (`doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`,
  "What this round answers").
  A workspace that is gone from inside a file system that stays mounted is still removed,
  and the control of that is `a_tree_whose_workspace_is_gone_under_a_file_system_mounted_now_is_still_removed`.
  A path whose entry is there is asked about the same way,
  because a bare mount point is an ordinary folder that holds whatever a build wrote into it while its file system was away,
  and `Present` there would be the copy the outage made and not the file system:
  that is why the folder the ledgers live in is not read as present in a base a pass saw mounted
  (Medium 1 of the second-pass read of `0.1.5-alpha.27`).
  A missing path or a long absence never expires a mount line.
  A real pass can retire one newly observed ZFS clone when the Git wrapper confirms that it destroyed that exact clone.
  The ordinary line remains readable by older versions.
  The following `# git-zfs-v1` comment ties the observation to a boot,
  the unique checkout and clone mount numbers,
  the creation digest and the pathname.
  Losing that comment leaves the ordinary protection in place.
  A dry run can record a new observation and cannot retire a mount.

  Cargo needs the same live checkout and a matching private Git receipt.
  An offline checkout,
  a different boot,
  a surviving registration,
  a configured mount or a path that is back keeps protection.
  Once a pass sees a different occupant it drops the old evidence and keeps the mount line.
  A pass in a different mount namespace cannot replace the original checkout's observation.
  A pass during unmount keeps the observation while the same binding still accounts for the empty folder.
  A plain line that already existed stays plain.
  A dry run reports `mount record: would retire` only for a complete proof.
  It preserves the mount.
  If the declaration list is unreadable,
  neither a preview nor a retirement is allowed.
  A real pass that reports `mount record: retired` still uses its starting mount table for pin checks.
  The next pass sees the change.
  Follow the [worktree removal guide][retired-mount] for older or ambiguous entries.

  Updated writers coordinate through `lean-mount-points.lock` beside the record.
  One writer holds the kernel lock from the read through the atomic rename.
  The kernel releases it when the descriptor closes.
  A competing pass reports the skipped update.
  Run another pass while any new mount is still online.
  Leave the lock file in place.
  [Older writers](doc/the-record-of-mount-points-written-with-no-lock-2026-12-02.md) ignore the lock,
  so avoid simultaneous updates with an older binary.
  A record a build that bounded the record wrote is read:
  a line `mount <ten digits> <path>` names the folder after its second,
  and the pass writes the file again as one line a folder,
  so a copy of an older release on the same state directory names every mount point a newer copy saw.
  A record this pass cannot read keeps every absence it would have qualified open,
  with one line naming the record.
  A dry run writes the record too,
  because a dry run reads the same table and the pass after it is the one that needs the memory
  (Low 2 of the second-pass read of `0.1.5-alpha.27`),
  and a pass with no state directory at all cannot keep one and says what that costs the rule.
  What the record closes:
  every path at or below a mount point a pass of this tool saw a file system mounted at,
  whatever folders stand on the bare mount point and however deep the path below it lies,
  and whether the mount point's own folder is still there or went with its dataset.
  What it does not close:
  a mount point that neither the register nor the record names,
  where a file system was mounted once and no pass of this tool ever saw it mounted,
  still reads as gone with whatever stands on it;
  and a mount point whose folder went with its dataset and that no line of the record names reads as gone
  for a path a pass asks about only through a folder below it.
  What an earlier pass left open is answered:
  a path reached through a symbolic link is matched with the record by the folder rather than by the bytes of its spelling,
  so a mount point that holds strays and that the record names keeps the trees whose workspaces lie under a link to it;
  a link to a folder below the mount point keeps them too,
  because the folders above the folder a link leads to are asked about as well as the folders the path spells,
  and a link that stands beside the mount point and points into a stray folder below it is answered by the mount point
  (H-2 of the second-pass read of `0.1.5-alpha.29`);
  a path reached under another spelling through a bind mount is matched with the record by where the bind leads:
  the table's line for a mount of a folder of a file system names that folder in its fourth field,
  the folders at or above that folder of every mount of the same file system are asked about,
  and a workspace below a bind mount of a folder the record names is kept while the file system it lies in is away
  (`src/lean_mounts/where_a_bind_mount_leads.rs`,
  H-2 of the second-pass read of `0.1.5-alpha.30`);
  that question is one a record this pass could not read is asked of,
  so such a workspace is kept then too,
  and the arm that answers for a folder the table names asks the record before it answers `Gone`
  (H-1 of the second-pass read of `0.1.5-alpha.31`);
  a bind mount of a folder of a file system that is mounted now answers nothing new,
  so a workspace deleted from inside such a folder is still removed,
  and one whose line no other mount of its file system places answers nothing either,
  because a bind holds the file system it shows alive and what is missing below it is missing;
  one bind is followed and no second one inside its folders,
  so a bind mount that stands among the folders above where another bind leads is passed over as mounted;
  a link that leads nowhere keeps what lies under it and names the link;
  and the one folder a pass asks about on purpose,
  the build base,
  is kept when its own folder is not there at all,
  with one line naming the base.
  Asking about both spellings costs one resolution of the path and one of the folder that held it,
  each kept for the rest of the pass,
  and the folders the two spellings share are asked about once.
  Asking about where a bind mount leads costs one lookup of the mount point in the table the pass read,
  and five `statx` calls for a path a bind mount stands above:
  one resolution of the folder where the bind leads,
  and the kernel's answer about the folders above it,
  each kept for the rest of the pass.
  What building the table costs is measured rather than reasoned:
  one build compares every line of the mount table with every other line,
  which is what places the folders a bind mount leads to,
  and a text of 4,000 lines in which every line after the first is a bind of one file system costs 24.8 times
  the same 4,000 lines with no bind in them (22.2 to 25.8 over seven alternating rounds),
  606 ms against 24 ms,
  and the cost grows with the square of the line count,
  while this account's own table of 41 lines costs about a thirteenth of a millisecond
  (`doc/the-cost-of-building-the-mount-table-2026-12-02.md`,
  L-5 of the second-pass read of `0.1.5-alpha.31`).
  The pass that keeps the mount points it saw asks only for those points,
  so it does not build the folders a bind leads to and then throw them away.
  A dry pass over 4,001 trees on a rented machine made the same `statx` calls before and after,
  because no bind mount stood above any of those trees,
  and the pass with the match was 0.9256 to 1.0387 times the pass before it,
  which is inside the spread of that machine's own arm against itself,
  which was 593 to 645 ms
  (`doc/the-workspace-reached-through-a-bind-mount-2026-12-01.md`,
  section "Step 4").
  The record closes the first of those on any machine whose passes ran while the file system was mounted,
  which is every pass but the first after an outage here,
  and it does not close it for that first pass:
  a person mounts the file system,
  or removes the strays it wrote,
  before the pass runs.
  The part of the first of those that the record cannot close is an accepted limit:
  a folder that holds entries where a file system was mounted once and that no pass of this tool ever saw mounted
  still reads as a deleted workspace,
  because no pass holds a line to close it with.
  The owner kept the rule and accepted that state on 2026-12-01,
  and nothing about the rule changes.
  The decision is in
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "Four answers of the morning of 2026-12-01",
  recorded at 2026-12-01T06:15:07-05:00:
  the question was whether the cleanup may remove a build tree when its workspace looks deleted from a folder
  that nothing names as a mount point,
  and the owner chose `B: keep the rule, accept the limit`.
  What it can cost is a build tree a build makes again.
  Two further states need two faults each and are stated here as limits,
  and neither is mended:
  a file system mounted over an automount trigger when the pass read the mount table,
  whose file system then expires during the pass and whose daemon is then killed;
  and a mount point this account may search and not list (mode `0o111`) that no reading names,
  whose file system is away.
  On the first the table's line still names the point as a mount,
  the kernel answers that a file system is mounted there because a trigger is a mount of its own,
  and the arm answers `Gone` for a workspace below it;
  on the second the folder that held the path holds something,
  and a listing this account may not make cannot tell that from a file system that is away,
  so the arm answers `Gone` there too
  (`src/lean_mounts/absence.rs`,
  `holds_nothing`;
  `doc/every-answer-of-gone-and-what-makes-each-certain-2026-12-01.md`).
  A tree below either goes at its seven-day bar,
  and a build makes it again.
  Every other wrong removal still counts against the bar for turning the cleanup service on.
  Each of the four states the second-pass read of `0.1.5-alpha.29` names is answered by a branch and none is accepted.
  Three are answered by the round whose record is
  [doc/every-age-the-lean-pass-weighs-survives-a-stepped-clock-2026-12-01.md](doc/every-age-the-lean-pass-weighs-survives-a-stepped-clock-2026-12-01.md).
  They are a dated nightly weighed against the raw wall clock,
  which is H-1 of that read,
  a clock put back by less than the step counted,
  which is H-3,
  and a clock record that cannot be read,
  which is H-4.
  H-2 of that read is answered by the mount rule above,
  where a link to a folder below the mount point asks about both spellings.
  That record's section "The cleanup timer's bar" says every finding gets a fix round.
  An absent filesystem keeps its recorded mount protection until a person reconciles it or
  [Git confirms destruction of a specific managed clone][retired-mount].
  If the mount record or table cannot be read,
  the pass keeps the affected data and names the file.
  A register it cannot read supplies no additional protection.
  One line names the register,
  and a folder that holds entries and that only the register's row would have named then reads as a folder a workspace was deleted from.
  [doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md](doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md)
  says what each way of asking a host about its mounts costs and what each one reads wrongly.
  The same state reaches the toolchains pass through the pin files:
  the pin files of a checkout or a workspace whose folder is not confirmed gone are files the pass could not read,
  so every dated nightly is kept and one line says so,
  and the trees of that base are then judged by their own evidence alone.
  A build base that the configuration names and that a register or the record names as a mount point,
  and that no file system is mounted at now,
  keeps every dated nightly whatever it holds,
  and one line names the base:
  that is what a base whose dataset is away looks like once a build has recreated the folder the ledgers live in
  (Medium 1 of the second-pass read of `0.1.5-alpha.27`,
  which is Medium 1 of the read of `0.1.5-alpha.26` one step on).
  The same question is asked about a base that exists and holds nothing,
  where a base nothing was built in and a base whose file system is away answer alike
  (Medium 1 of the second-pass read of `0.1.5-alpha.26`,
  where the base's dataset mounted by its own property and no register named it,
  so a guard that asked only the register never fired).
  It is asked about the folders above the base under both spellings too,
  so a base a person configured through a link to a folder below a mount point is kept as a base spelled at the mount point
  (H-2 of the second-pass read of `0.1.5-alpha.29`).
  A base the mount table names is judged as before,
  and so is a base that holds what a build wrote into it while no fact said a file system belongs there.
  A mount point that is not there at all is kept when the record names it,
  and the build base is kept even when its own folder is not there and no line names it,
  because its ledgers are then out of reach rather than empty
  (Medium 3 of the second-pass read of `0.1.5-alpha.28`).
  What that costs:
  an account whose base folder is gone on purpose keeps its dated nightlies until a build makes the base again.
  A mount point no line names and that a pass asks about only through a path below it is read as gone:
  a unit that requires the mount,
  or a person who mounts it before the pass runs,
  is what covers that state
  (`RequiresMountsFor=` in `systemd.unit(5)`,
  section `[Unit] Section Options`,
  which adds `Requires=` and `After=` for the mount units a path needs;
  the unit this tool writes names no mount).

  "Other tree" means every tree of the base,
  including the ones a pass that continues after a recorded position does not judge again.
  A tree is also kept while the workspace its own ledger names lies inside another tree of the base and still exists,
  even when its toolchain is retired:
  that ledger is the only thing that keeps the other tree from being removed,
  and the ledger goes with the tree,
  so removing it first would let a later pass delete the live workspace inside that other tree.
  A ledger is believed only when the workspace it names hashes to the key its own folder's name carries,
  because a record written for another workspace says nothing about this one
  (Low 3 of the alpha.20 read),
  and a folder whose ledger disagrees is judged as a tree nothing identifies.
  A tree that went between the listing and the judgement is kept as one that was gone before it was judged,
  rather than read as idle since the epoch
  (Low C of the same read).
  What a deletion inside the build folder leaves is named under "What a deletion inside the build folder changes";
  the account's twenty-four-hour cleanup of that folder is suspended.
- D,
  retention of verification run records under `target/verification`:
  records (`RECORD_PREFIXES` in `src/lean_run_records.rs` names every program of this repository that writes one,
  with its prefix:
  `campaign-`,
  `clippy-`,
  `container-`,
  `coverage-`,
  `embedding-fuzz-`,
  `fuzz-clippy-`,
  `git-image-`,
  `guard-observer-`,
  `guard-protected-`,
  `guard-without-`,
  `mutation-`,
  `native-`,
  `pathname-mutation-`,
  `planted-`,
  `processors-mutation-`,
  `release-test-`,
  `startup-mutation-`,
  `test-`,
  `windows-`) older than the retention age go,
  and the oldest go while the directory is over its cap.
  Anything else in the directory is never touched:
  a rendered handover,
  a manifest,
  a cache directory,
  and a log a person redirected there by hand,
  which has no producer here and so no prefix.
  The sweep runs from `cargo-shadow lean run` over every checkout's directory,
  and from `cargo-shadow lean records <directory>...` over the directories one producing task names:
  the task that writes records calls that first,
  so the directory is bounded without the task reimplementing the retention.
  A sweep of one package's directory costs a read of that directory and one `/proc` scan;
  the machine-wide pass measured 398 s on 2026-11-08 (359 checkouts,
  119 verification directories,
  nothing due for removal),
  which is why a producing task names its own directory instead of running the whole pass.
- E,
  size caps per profile directory with oldest-first eviction.
  Entries touched within the grace period are never evicted.
  The figure is the profile directory's own:
  the walk that measures enters no directory a mount begins at and nothing on another device than the entry it was given,
  and where the kernel cannot say whether a directory is the root of a mount it counts as one
  (`src/lean_sizes.rs`,
  `add_tree_bytes`;
  L-1 of the second-pass read of `0.1.5-alpha.33`,
  issue 6895).
  Two limits stand.
  The walk asks that question of directories only:
  a file mounted over a file of a unit is not looked for,
  its bytes count toward the figure although no removal frees them,
  and the cap can remove older units on that figure.
  That is L-1 of the second-pass read of `0.1.5-alpha.34`,
  and the owner decided on 2026-12-02 that a mount placed inside a build tree is no state the cleanup's bar counts
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "The bar of the `cargo-shadow` cleanup does not count a mount placed inside a build tree").
  And on a host whose kernel cannot say,
  every path of a unit that is a directory measures nothing,
  so the cap sees only the files that sit directly in `deps`,
  a profile directory can grow past its cap,
  and nothing is evicted for size
  (L-3 of the same read).
- F,
  a systemd user service that runs the cleanups continuously.
  The owner,
  2026-11-11:
  "Make the cleanups a systemd service that runs continuously."
  `cargo-shadow lean service-install` writes `cargo-shadow-lean.service` into `~/.config/systemd/user` and enables it
  without asking the user manager to reload:
  a manager that holds no copy is given `enable --no-reload --now`,
  and one that holds an older copy is asked to let go by clearing the service's last run,
  stopping it,
  and waiting bounded for the manager to list none,
  before the same enable;
  a manager that keeps the copy because another loaded unit references it
  has the service started again on those older words,
  prints one sentence naming them,
  when the written file is read,
  and the reload a person may run with its recorded cost,
  and ends one
  (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
  The old timer is disabled with `--no-reload` as well.
  Each pass of `lean run` ends on its own deadline while the next starts a minute after it,
  for as long as the user's manager runs.
  It replaces the once-a-day timer of the first install:
  the install stops and disables `cargo-shadow-lean.timer`,
  removes its unit file and writes no timer again,
  because on 2026-11-11 the build volume held 6.5 MB free at 13:13,
  hours before the daily pass,
  and a manual pass hit its own deadline before it reached every profile directory.
  `cargo-shadow lean timer-install` still works and says what it does now.
  The service has `Restart=always`,
  `RestartSec=60s` and `StartLimitIntervalSec=0`,
  so a pass that finds nothing never stops the loop,
  and `RuntimeMaxSec` kills a pass that outlasts the run's own deadline.
  It is installed for `default.target`,
  so the user's manager starts it at login,
  and nothing in cargo-shadow starts itself:
  the unit runs only after a person installed and enabled it.
  It runs `<repository>/.cache/chromapm-bin/cargo-shadow lean run` with disk weight 5,
  two threads of CPU,
  4 GiB of memory and 512 tasks,
  and shows nothing on the desktop.
  The minute between passes is sized from a measurement of a pass that finds nothing
  (`PAUSE_BETWEEN_PASSES_SECONDS` in `src/lean_policy.rs`):
  measured 2026-11-11,
  such a pass over a world with nothing to clean cost 0.052 s at best and 0.054 s at the median of five runs,
  and over 500 in-tree profile directories it kept,
  0.177 s,
  so a minute keeps the loop at work under a thousandth of the time there,
  where systemd's default 100 ms restart delay would put it at work about a third of the time.
  On this machine an idle pass costs at least 27 minutes
  (398 s for the run records on 2026-11-08,
  334 s for Podman and 880 s to list 68,755 profile directories on 2026-11-10),
  so the pause is a twenty-seventh of the shortest one.

Beyond the build folders,
`lean run` also retires dated nightly toolchains that nothing pins
(`chromapm.lock.json`,
`.cache/chromapm.env.json`,
`rust-toolchain` and `rust-toolchain.toml` files,
rustup's default and overrides),
and removes Podman images and volumes that no container uses and no current source names,
as the user and never as root,
each after `GRACE_SECONDS`.
A `rust-toolchain` file pins what rustup reads from it,
in both file names and in both of its forms:
a one-line file is that line as the channel,
and a file of more lines is TOML whose `[toolchain] channel` is the pin
(`rust-lang/rustup` commit `c2a1d19eb11d`,
`src/config.rs:713-744` and `:811-839`;
`doc/how-rustup-reads-a-pin-file.md`).
The TOML form of an extension-less `rust-toolchain` stopped being read in `0.1.5-alpha.22`,
so a nightly pinned only that way was retired and its keyed trees went at seven days although their workspaces exist
(High 1 of the second-pass read of that release);
both forms are read again.
Which directories a pin is read from is rustup's own walk,
as far as a pass can see it:
the root of every registered checkout,
every folder above every registered checkout,
the workspace every keyed folder's ledger names,
with the same four kinds of pin file a registered checkout has
(its toolchain lock,
under both of its names,
its `.cache` environment record,
under both of those names,
and the two `rust-toolchain` names),
the member directories of that workspace and of every registered checkout,
and every folder above it,
rustup's `settings.toml` read as the TOML rustup reads
(so an override whose key holds `=` keeps its nightly),
and the fallback settings file named by `RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS` or `/etc/rustup/settings.toml`.
An unregistered clone of this repository is known to the pass only this way,
and its lock or its environment record is the pin it has,
read both at the workspace its ledger names and in every folder above it up to the folder that holds the project's
`.git` (High 2 of the second-pass read of `0.1.5-alpha.24`,
and High 1 of the read of `0.1.5-alpha.25`,
because this repository has no manifest at its root and a build in `package/<category>/<name>` takes its toolchain
from the lock at the copy's root,
which the ledger's workspace is a folder below);
the walk stops there so a record of another project above a copy is read neither as a pin nor as a file that keeps
every dated nightly,
and a copy whose `.git` was left behind has none,
so the walk reaches `/` and keeps rather than retires;
a build of a workspace member runs in the member's directory,
which is where rustup reads that member's pin
(Medium 1 of the same read),
and each workspace root is read once for the whole base rather than once per tree.
A member pattern is read with the pattern language cargo reads it with:
`*`,
`?`,
`**`,
`[...]` and `[!...]` with ranges,
an absolute pattern read from the root of the file system,
and a `?` that is one character and not one byte.
The directories a pattern names,
and the path dependencies cargo makes members without the manifest naming them,
are each read for the same four pin files a checkout root is,
so a member's own lock or environment record pins the nightly it names.
What the member reading cannot see is listed where the pin document says it,
with the cost of each entry:
`doc/how-rustup-reads-a-pin-file.md`,
section "What the member reading cannot see".
Where a pass cannot know of a pin it says so rather than pretending the nightly is unpinned:
a `+toolchain` argument and a `RUSTUP_TOOLCHAIN` a future build names by hand are not records;
a folder no record names holds a workspace the pass never learns of;
and a build with neither of those two variables leaves Cargo's own build folder,
in which the shadow writes no ledger,
so a workspace only such a tree knows has built here and its pin is never read:
its nightly may be retired and the tree itself stays on its live source,
and the cost is the toolchain's download
(`doc/how-rustup-reads-a-pin-file.md`,
Medium 1 of the second-pass read of `0.1.5-alpha.23`,
and Low 6 of the read of `0.1.5-alpha.25`).
The pin files of another name are read under a bound of their own:
the toolchain lock is 65,049 bytes for 67 tools at `2026-11-29`,
so the three records other tools write are read up to 1 MiB and a `rust-toolchain` file up to 64 KiB
(Medium 2 of the same read).
A pin file that is there and that the reader cannot read as rustup reads it keeps every dated nightly,
and the line that keeps them names the file,
its size,
the bound it passed and why:
what the pass could not prove unwanted is kept.
A ledger that is there and could not be read is the same case for the same reason,
because the pin files of its workspace are read through it,
and the line names the ledger and says it is one
(Medium 2 of the second-pass read of `0.1.5-alpha.24`);
what that keeps is every dated nightly and every tree the retired-toolchain arm would remove,
for as long as the record cannot be read,
and a folder the pass may not search is the same freeze through the pin files inside it
(Medium 4 of the same read).
The pin reading runs only when a run reaches the first of the trees and toolchains passes it selects,
after Podman and the run records when those are selected.
Its walk stops at the run's deadline and reads no pin file after it,
and the incomplete pins keep every dated nightly and remove no tree for a retired toolchain,
with the line naming the deadline.
A run that selects only the records,
Podman or units mechanisms reads no pin file,
and lists no blocked folder.
The line that counts the nightlies says how many files froze them,
`toolchains: 4 dated nightlies judged; would retire 0 (0.00 GiB); retirement frozen by 1232 pin file(s) or ledger(s) this pass could not read`,
so a pass that retired nothing because it could not read a file is not read as a pass with nothing to retire.

Use `cargo-shadow lean run --only toolchains --dry-run` to see which folders blocked the checks.
When the pin reader cannot confirm a mount,
the report groups those checks by folder and cause.
For example,
a removed clone and an empty test directory can both block retirement in one pass.

```text
  177 pin checks blocked by remembered mount "/work/repo/.claude/worktrees/retired"
  192 pin checks blocked by empty folder "/work/repo/package/cli/node_modules/.monochromatic/scratch"
```

The rows count checks.
Several checks can concern the same workspace.
The report shows up to eight entries in path order and gives the number omitted.
Selecting both `trees` and `toolchains` prints the list once.
The first detailed failure and the full count of unreadable pin files and ledgers are still available.
A malformed pin file also stops retirement and can make that total larger than the sum of the mount rows.

Check that the pool is online and the key is loaded before treating a mount as retired.
A missing path alone cannot establish that it was removed.
Keep any directory that might still be a mount point.
The [worktree removal guide][retired-mount] shows how to verify a completed removal and compare private dry runs.

[retired-mount]: ../../../doc/troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md

Cargo protects an empty folder even when neither a register nor the mount record names it.
It can look exactly like an unmounted filesystem.
A test once left such a directory above 154 ledger workspaces on this account
(Medium 5 of the second-pass read of `0.1.5-alpha.27`).
If the directory is verified as unused test scratch,
`rmdir` can remove it while it is still empty.
The next pass can check the missing paths again.

A toolchain folder or a shard folder of the base that is there and cannot be listed is that freeze one folder up,
because the ledgers behind it are never read and the pin of a live workspace would vanish with no line:
every dated nightly is kept and the line names the folder,
a folder that is not there is an empty answer,
and what ends the keep is a person making the folder listable or removing it,
so it has no age limit
(Medium 3 of the second-pass read of `0.1.5-alpha.25`).
The line that keeps a nightly for a pin names the file that wrote it as well as the nightly,
so a pin file left behind above a gone workspace is found without searching four kinds of place
(Low 2 of the same read).
A channel that is commented out pins nothing,
and this is checked rather than assumed.
A container in any state uses its image,
so an image a container holds is kept,
and that includes a Buildah working container,
which only `podman ps --external` lists.
A Buildah working container from a build that ended is the exception:
one past the same grace period is removed when no running build of this account holds it,
and it then stops counting as a user of its image.
`podman ps --all --external --format json` lists the image id,
creation time,
state and command of every container:
a working container is the row whose state is `storage` and whose command is `buildah`,
and a container Podman itself made is never touched whatever its state.
A working container stays when it is young,
when a build of this account is running,
or when that cannot be told,
and it is removed with `podman rm --force` because a leftover can stay mounted after its build ended
while Podman's plain `rm` refuses a mounted container.
An image is asked for by every tag it carries,
because Podman refuses an image with more than one tag when it is named by its id,
and a refusal that says the image is not known counts it as gone,
because removing one image also removes an ancestor that only it referenced.
An image's age is its own creation time,
and `podman images --format json` reports that time in an image's `Created` field
(`src/lean_podman_real.rs`).
For an image built here that is when it was built,
and for an image pulled from a registry it is when that image was built upstream,
not when it arrived here:
an image pulled today that was built a month ago is past the grace period the moment it is pulled,
and is removed if no container holds it,
no current source names a tag of it,
and a newer image of its repository exists.
A volume's age is when it was created and never when anything last used it:
the account keeps no access times,
so a data volume an occasional `--rm` container mounts looks dangling between two runs,
and the line that removes one names its creation time and says that creation and not last use is what was read
(Medium 4 of the alpha.20 read,
amended 2026-11-28).
A removed volume takes its contents with it,
and nothing makes those again:
a volume is Podman's own record of a folder that holds whatever a container wrote into it,
so what it holds is the one thing of this pair whose loss a rebuild does not undo,
where an image is a build or a pull that a command makes again.
`podman volume rm` is given no `--force` (`src/lean_podman_real.rs`),
so only a volume no container mounts goes,
and what it goes for is its creation time and nothing else
(Low 2 of the second-pass read of `0.1.5-alpha.32`,
issue 6891).
The names that protect a volume or an image are read from the main checkout and from no other folder:
every file below it whose extension is `toml`,
`ts`,
`rs`,
`sh`,
`yml` or `yaml`,
and every file whose name begins `Containerfile` or `Dockerfile`,
none larger than 512 KiB,
and none inside a folder named `node_modules`,
`target`,
`.git`,
`dist`,
`.claude`,
`.cache`,
`doc`,
`.pnpm-store` or `LICENSES`
(`src/lean_container_references.rs`,
`collect_references`,
`READ_EXTENSIONS`,
`LARGEST_FILE_BYTES` and `SKIPPED_DIRECTORIES`;
`src/lean_run_steps.rs`,
`run_podman`).
A file a symbolic link names is not read at all,
because the scan asks each entry what kind of entry it is and follows no link,
so a name a Markdown page,
a JSON file or a script under `doc` spells out protects nothing,
and a volume nothing else names goes once its creation time is past the grace period
(Low 2 of the second-pass read of `0.1.5-alpha.33`,
issue 6895).
Every reference of an image is asked again with `podman image inspect` just before a line about it is printed,
and only the references that still name the judged id are asked for:
the listing a judgement is made from may be up to `LIST_LIMIT` old,
and a build that moved a tag in between would have made `rmi repo:tag` remove the fresh image
(Low 9 of the alpha.20 read).
The question reads and changes nothing,
so a dry run asks it too:
its image lines are the ones the real pass prints for the same listing,
and an image whose tag moved is named as kept rather than as one the pass would remove
(Low 7 of the alpha.21 read).
A pass whose list Podman could not be asked for says so in its summary and removes nothing of that kind,
rather than counting nought as though it had looked.
The removal loop stops at the run's deadline before it starts another removal,
and the summary says so:
a removal already begun is allowed to finish,
because Podman is asked plainly and a call cut in the middle leaves its own storage part done,
and the next run judges the rest again from Podman's own lists.
Measured 2026-11-12 with a stand-in Podman that sleeps 20 s per `rmi` over five unused old images under `--deadline-minutes 1`:
without the bound the removals started at 1.9,
21.9,
41.9,
61.9 and 81.9 s,
two of them after the 60 s deadline,
and the run lasted 101.9 s;
with it they started at 0.1,
20.1 and 40.1 s,
the run ended at 60.1 s and the cut line was printed.

### What a dry run says, and what it cannot

`lean run --dry-run` removes nothing,
so it takes no build lock,
scans no process,
empties no trash folder and finishes no earlier run's deletion.
`would remove` is therefore an upper bound:
a real pass takes the locks and scans `/proc` and may keep a tree this list names.
Every kept tree is counted by the kind of reason it was kept for,
and a tree nothing identifies has a count of its own rather than the phrase a tree whose workspace is gone has
(`kept by reason: 9 what names it is gone or retired, and its period has not passed; 2 nothing identifies its workspace, and its period has not passed; 4 its workspace is there, ...`;
Low 6 of the alpha.21 read).
A tree whose own directories were last written within its idle period says so in its own sentence,
`the newest write among its own directories was N s ago, within the M s period`,
rather than the sentence a tree the walk over every unit judged,
because that walk was not made for it:
the time of a directory is a lower bound of the tree's newest write,
so the tree cannot be old enough whatever its units say.
A tree kept only because a pin file or a ledger could not be read switched retirement off has a count of its own,
`its toolchain would be retired, and a pin file or a ledger this pass could not read may name it`,
rather than the count a tree whose workspace is there has:
a person reading the counts of a frozen base saw nothing to remove
(Low 5 of the second-pass read of `0.1.5-alpha.25`).
One line of the summary counts the trees judged on a gone absolute lead whose files also listed relative prerequisites,
whether they went,
were kept inside their period,
or were skipped,
in a dry run as in a real pass,
because that count is what the seven-day bar's asymmetry is weighed from
(Medium 3 of the second-pass read of `0.1.5-alpha.22`,
Low 1 of the read of `0.1.5-alpha.23`,
and Low 5 of the read of `0.1.5-alpha.24`).
`--why-tree <path>` prints that one tree's own sentence
(`why <path>: kept, because ...`),
for any spelling of the path a shell completes:
a link,
a trailing slash and a `..` all name the tree the pass judged,
a tree a dry run would remove says `would remove` where a real pass says `removed`,
a tree the deadline stopped the pass before says so rather than that it is no tree of the base,
and a path that is no tree of the base says that
(Low 4 of the alpha.20 read,
Low 5 of the alpha.21 read).
It cannot show what a real pass does after it removes an origin:
a dry run claims nothing,
so a tree it keeps because another tree is still there can read as abandoned in the pass that removes that other tree,
which the trees pass says whenever it would remove something
(Medium 1 of that read).
The units pass sizes a profile directory the sweep has not emptied in that same run,
so its two counts can name the same unit,
and `profile directories with a running or queued build` is always zero there because a dry run takes no locks.
It records no position for the next run to continue from,
which is why its last line never offers one.

### What a deletion inside the build folder changes, and why nothing deletes on a timer now

**The account's twenty-four-hour cleanup of the build folder is suspended,
and it never ran.**
The owner allowed it on 2026-11-28 (recorded at 2026-11-28T19:16:37-05:00)
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The 24-hour cleanup of cargo's build folder is allowed its lock")
and suspended it the same evening at 2026-11-28T20:11:29-05:00,
before its first run,
in the answer "Suspend,
propose it in lean" of the same record
(section "The 24-hour rule is suspended,
and age-based removal is to be proposed inside the cleanup tool").
`~/.config/user-tmpfiles.d/cargo-build.conf` holds only that answer's comment,
so nothing empties `~/.cargo/build` on a timer,
and two dry runs made on either side of that date meet the same trees,
their records and their ages.
Removal by age is behaviour now,
in the units pass of the shared build folder only,
and its rule and evidence are in
[doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md](doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md);
the page that proposed it is `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md`,
and its text predates the two owner answers that shaped this build.
Since 2026-12-03T22:17:06-05:00 the user service `cargo-shadow-lean.service` is enabled and running on the owner's workstation,
by the owner's answer of that evening
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The `cargo-shadow` cleanup is turned on,
and its first pass removes what the dry run listed"),
so `lean run` now removes by itself what this file says it removes.
The rule in `~/.config/user-tmpfiles.d/cargo-build.conf` that this section is named for stays suspended.

The section below is kept because a file can still go from a build folder without a timer,
and because the states it names are what `lean run` does with a tree it meets in one:
a person deleting an old folder,
another tool,
or a rule decided later.
Read "the rule" below as any such deletion.
A case it does not decide is `lean`'s own removal:
`lean` still removes the trees this file's sections above say it removes,
decided by a ledger and by every dependency-information file of the tree,
never by a file's age,
while the units pass of the shared build folder removes a unit whole by access time,
as the section above states
(Low 3 of the second-pass read of `0.1.5-alpha.26`).

- A tree whose ledger and dependency-information files are gone is one nothing identifies,
  and it goes twenty-one days after its last write
  (states `s1`,
  `s2`,
  `s6`,
  `s8` and `s10` of the alpha.20 read).
  The folder is mostly a skeleton by then,
  so what a pass removes is far less than it would have been.

- A ledger a deletion took is written again by the next cargo run through the shadow,
  because `leave_ledger` skips the write only when the record already names this workspace
  (`src/lean_keyed_folder.rs`;
  state `s1` and Medium A of that read).
  A ledger file such a deletion emptied is written again for the same reason,
  and one left by another workspace is replaced
  (state `s4`).

- A tree whose ledger names a folder that exists and is empty is kept while that folder is there
  (state `s3`,
  Low B of that read).
  With the ledger gone the state ends and the tree becomes one nothing identifies.
  The same holds for the guard a ledger gives another tree:
  the tree that records a workspace inside another tree is kept while the record is there,
  and with the record gone both are judged on idleness
  (the two `guard-` bases of that read).
  What guards a live workspace inside a tree once every record is gone is the process scan of a running build and nothing else,
  which is why the next run through the shadow rewriting the record matters.

- A tree whose dependency-information files survive lists the sources its builds were made from,
  and every one of those files is read:
  a source that exists keeps the tree,
  and a file that cannot be read whole keeps it too,
  with a line naming the file
  (states `s6` and `s9`,
  Medium 1 of the alpha.21 read).

- A deletion inside a tree can refresh the tree directory's own time,
  and idleness is read from that time,
  so a tree can wait for one pass after the last deletion in it
  (state `s7`,
  Low C of that read).

- Two dry runs are comparable as long as nothing was deleted between them:
  with the rule suspended,
  a count that moves between two runs made a day apart is this tool's change or a build's,
  not a timer's
  (Medium B of that read,
  and Medium 2 of the alpha.21 read,
  which found this section still saying the rule was in force).

### Removal by age: a unit goes once nothing read it for the bar

The units pass carries a third planner between the older-compiler sweep and the size caps,
and it removes a build unit whole,
`fingerprint/` and `out/` with it,
once nothing read it for the bar.
The owner's words asked for this
("remove a build unit whole (fingerprint and outputs together) once it was not built for a day",
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`)
and then chose what the day reads:
"Turn on relatime for the dataset.",
so the time is the file system's own record that something read the unit,
and no cargo setting and no shadow run has to keep it
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`).
The rule,
its evidence and what it cannot see are recorded beside this file in
[doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md](doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md).

What a person needs from this section:

- The file the rule reads is the unit's fingerprint hash file,
  the extensionless file beside the fingerprint JSON
  (`lib-zerovec` beside `lib-zerovec.json`).
  A build that finds the unit fresh reads exactly that file to compare the hash it just computed,
  which real cargo was measured doing on 2026-11-29 for a registry dependency,
  a path dependency,
  a build script's compile and run units,
  and a proc-macro's unit.
  No pass of this tool opens it:
  the units pass reads the `*.json` head,
  and the idle-trees pass reads dependency-information files,
  so a pass cannot be the use it measures.
- The bar is two days (`UNIT_AGE_BAR_SECONDS` in `src/lean_policy.rs`):
  the day the owner named plus the day `relatime` may hold a read unrecorded
  (`man zfsprops`,
  the entry `relatime`:
  "if the existing access time hasn't been updated within the past 24 hours").
  A read is recorded at most once a day,
  so a unit whose access time is between one and two days old may have been read an hour ago and is kept.
- The time the rule weighs is the newer of that access time and the file's status-change time,
  which is the owner's chosen floor:
  a copied tree's units count as fresh for the bar after the copy.
- Nothing is removed by age until the bar has passed since this tool first saw the build folder's file system record reads.
  The moment is kept in `lean-access-times` under `$XDG_STATE_HOME/cargo-shadow`
  (or `$HOME/.local/state/cargo-shadow`),
  written by an atomic rename into a staging name the pass makes for itself and creates,
  and a record that cannot be read starts the wait again.
  A dry run writes that record:
  it is a reading of the mount,
  not a change to the build folder,
  and the wait it starts is the wait a real pass needs
  (Low 2 of the second-pass read of `0.1.5-alpha.26`).
  The mount's own options are read from `/proc/self/mountinfo`:
  under `noatime` no read is recorded at all,
  so nothing is removed by age there and one line says so.
  A control of that line and of the waiting one makes its own mount:
  where the fixture root's mount records no read,
  `src/test_scratch/a_folder_whose_mount_records_reads.rs` starts the same test again
  inside a user and mount namespace with a tmpfs at the fixture's build folder,
  so the arm that needs reads recorded runs on such a host instead of failing for its mount
  (issue 6738,
  and [Which host each check runs on](#which-host-each-check-runs-on)).
- Every access time on the build folder from before 2026-11-29T19:31:16-05:00 is a leftover from a mount that recorded none,
  which is why the wait exists and why a pass in that window prints what is left of it.
- Whatever reads a file refreshes its access time:
  a search over the build folder,
  a backup,
  a container that mounts it.
  The direction is to keep,
  which is the safe one.
- A unit whose fingerprint directory holds no such hash file is kept,
  and the line says so,
  because no read of it can be seen and an age rule that guessed would remove a unit a build may use every day.
- It cannot see a ZFS snapshot or clone,
  which keeps the origin's status-change time,
  and it cannot see any read on a mount that records none.
- Its bar is the shortest in the tool,
  two days,
  so a wall clock stepped two days or more forward would put every unit past the bar at once,
  which is the same gap the idle-trees pass states for its own bars
  (Low 7 of the second-pass read of `0.1.5-alpha.26`).
  The times it weighs are the wall clock's,
  and the pass weighs them against the clock its files were written on:
  every pass keeps in `lean-clock` beside its other records the wall second it read
  and this machine's own boot second it read,
  and the difference of the two moves is the wall clock's own step.
  A step forward is subtracted from every age the pass judges,
  and every mechanism of the run reads that one clock,
  the dated nightlies' seven-day grace and the idle trees' bar included,
  the step stays counted until the clock is put back,
  and one line says which clock the pass weighed.
  A clock put back subtracts that move from the step:
  put back by the whole step the step is gone and every age is weighed against the clock again,
  and put back by less the rest of the step stays counted,
  because those files are still written on a clock that is behind.
  What a pass cannot tell:
  a clock set forward across a reboot,
  because two clocks cannot be compared across a boot;
  a machine with no state directory to keep the record in;
  a machine whose `/proc/uptime` cannot be read,
  where the step the last pass found is kept without being judged again;
  and a record at `lean-clock` that is there and cannot be read,
  which is not a first pass:
  a step it held would be dropped on the strength of one unreadable file,
  so that pass weighs no age,
  judges nothing in any mechanism,
  prints one line naming the file,
  and leaves the record as it was,
  because no later pass reads a record cut short:
  a text a power cut stopped inside the last line ends without a line feed,
  and this version reads no such text as the record,
  so every pass keeps every age unweighed until a person removes that file,
  which is the High 4 of the second-pass read of `0.1.5-alpha.29`.
  A record an older release wrote ends with a line feed,
  which is what a whole record ends with here,
  so the step a write that finished left is weighed as it was written.
  A record that is not there at all is the ordinary first pass,
  which trusts the clock and says nothing.
  A first pass cannot tell whether the clock was stepped before it,
  and keeping everything on one would not help:
  it would still write the record with the wall second and the boot second it read,
  so the pass after it compares the same already-moved clock and trusts it,
  and the removal would only come one pass later.
  Three of those states are stated limits of the bar for turning the cleanup service on:
  a first pass on an account,
  or the pass after the file `lean-clock` was removed by hand;
  the first pass after a reboot;
  and a machine with no state directory to keep the record in,
  because in each of them no earlier reading of the clock exists to compare with.
  The owner accepted them on 2026-12-01,
  as they accepted the mount-point state,
  and nothing about the rule changes.
  What they can cost,
  in the owner's own words:
  "a clock set forward by days before the tool's first pass,
  before a reboot,
  or on a machine with no state folder can make a pass delete things that look old only because of the step,
  and no line says so."
  An unreadable record is not among them:
  it still withholds a pass.
  The decision is in
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "One answer of 2026-12-01T09:11:48-05:00",
  whose title goes on "the clock states no pass can tell are stated limits of the cleanup's bar",
  recorded at 2026-12-01T09:12:32-05:00:
  the question was whether these clock states count against the bar for turning the cleanup service on,
  and the owner chose `Accept as stated limits`.
  [doc/how-a-pass-tells-its-own-clock.md](doc/how-a-pass-tells-its-own-clock.md) says what each of those costs.
  A fourth state is a stated limit too:
  a wall clock set back by days and set forward by the same amount before the next pass starts cancels inside the tolerance,
  so files written in between carry the earlier time and can be weighed as older than they are.
  It needs two clock steps and a stretch with no pass at once,
  nobody has met it,
  and nothing is built for it.

The status-change floor reads on the two rules the units pass already has,
as the owner's option stated,
and that is worth knowing before a copy:
a tree copied with `cp --archive`,
or placed the way the wrapper clones one,
keeps the origin's modification times and carries a status-change time of the copy,
so its units read as fresh to the older-compiler sweep and to the size caps for the grace period
(`GRACE_SECONDS`,
seven days) after the copy.
The sweep therefore keeps units of an older compiler that it used to remove at the first pass,
and a copied profile directory that is over its cap loses nothing until that grace period passes.

### The order a run takes its mechanisms in

One deadline covers the whole run,
so the run takes the short mechanisms first and the two long passes last:
Podman,
run records,
toolchains,
idle trees,
then the older-compiler sweep and the size caps.
Podman comes first of the short mechanisms because it frees the drive space the other steps need (issue 7254),
and the pin read the toolchain and tree passes share happens only when the first of them is reached,
so no long pass or pin preparation keeps Podman from running.
Measured in the first run (2026-11-07T23:52:28-05:00 to 2026-11-08T01:24:39-05:00):
2.5 minutes for records and toolchains together,
20.5 minutes for Podman,
29 minutes for the idle trees,
and hours for the units pass,
which reached about 700 of several thousand profile directories in 40 minutes.
In the plan's order that pass came second and starved the Podman pass of the deadline.
What a deadline cuts off waits for the next run,
and each of the two long passes continues where it stopped:

- The idle-trees pass reads two things of every tree of its window before it judges one,
  and then judges the whole window oldest write first.
  The first read is the ledger of every tree of the base,
  which is the guard against removing a tree that holds another tree's workspace;
  the second is one age per tree,
  the newest time among its root,
  its profile directories and their working directories.
  A deadline that ends either read judges nothing and says which read it ended,
  because a removal needs the whole base's records as its guard,
  and a window cut short would spend the next pass on the front this one already read.
  The order is that age,
  which is a lower bound of the tree's newest write:
  a tree whose own directories were written within its idle period cannot be old enough,
  so it is kept without the walk over every unit it holds,
  and a tree with an older age is walked as before.
  Measured 2026-11-12 on this host,
  a pass in the file system's own order judged 12,555 of 56,521 trees in 1,190 s,
  freed 5.36 GiB in two trees,
  and reached the first of them 610 s in,
  while the ordered pass reached the two trees that would have gone within 610 s.
  The count of judged trees no longer indexes a place in that order,
  so the position a cut pass records is the last tree it reached along the path order,
  and a pass that judged its whole window leaves no position.
  The line that says how far a cut pass got,
  `the deadline passed after J of N trees`,
  counts a tree that was gone before the pass judged it as judged,
  so a pass another run emptied reads as finished rather than as cut
  (Low 3 of the second-pass read of `0.1.5-alpha.23`),
  and the line `read the recorded workspace of N trees in S s` counts the trees whose recorded workspace was read rather than the
  trees the pass was given
  (Low 2 of the same read).
  A pass that reads every tree's workspace before judging any of them judged nothing when its deadline went on reading,
  recorded no position and read the same trees again next time
  (Medium 2 of the second-pass read of `0.1.5-alpha.22`).
- The three reads that reach past one tree carry the same deadline and answer a cut of their own,
  so no count and no removal rests on a read the bound ended:
  the listing of the base answers no listing at all,
  and the trees pass or the units pass says that the deadline passed while listing rather than report a part of the base as the base;
  the walk that finds a tree's profile directories answers that the deadline passed while finding them,
  so the tree stays and no lock nothing took is counted as a proof;
  and the scan of `/proc` answers nothing at all rather than the report of the processes it read,
  so the guard,
  the tree removal,
  the run-record retention and the toolchain retirement remove nothing,
  and the run-record summary names the directories it left.
  A partial scan is the one answer that must never be read as "no process uses this":
  the processes it never reached are exactly the ones that could hold the entry.
  The deletion walk of a claimed tree still has no bound of its own,
  which is the decision recorded below.
- The idle-trees pass and the units pass record the last tree and the last profile directory they judged,
  in one line each,
  in `lean-progress` under `$XDG_STATE_HOME/cargo-shadow`,
  or under `$HOME/.local/state/cargo-shadow` when the variable is unset.
  The next run starts after that key,
  and a pass that finished its list leaves no key,
  so the run after it starts at the front.
- A record that is missing,
  unreadable,
  or of a shape this version does not know means the front of the list,
  never a failed run,
  and the run says which of the two happened.
- The key is a path,
  not a count,
  because the list changes between runs:
  a key whose tree was removed in the same pass still orders the list.
- The file is replaced by an atomic rename and a dry run never writes it,
  so a run killed in the middle leaves the position it last recorded,
  and `lean run --dry-run` never moves it.
- Neither name of the record is ever followed through a link or waited on as a pipe.
  The record is written into a staging name this run makes for itself
  (`lean-progress.<process>-<count>.new`) and creates in one open that cannot open a name that is already there,
  so no link and no second name of a file is written through,
  and no open waits for the other end of a pipe.
  A file a killed run of another version left at `lean-progress.new` is neither opened nor removed.
  The record is read as a regular file and never through a link,
  and at most 64 KiB of it are read,
  so a link,
  a pipe or a device at `lean-progress` means the front of the list and says so.
  Both files are created readable and writable by this user alone (`0600`).
  A staging name that cannot be created is reported once and costs the run its position,
  never the run itself.
  A write that fails after it created its staging name takes that file away again,
  and a rename that fails does too,
  so no failed write leaves one behind:
  the name was made for that process and opened with `O_EXCL`,
  so the file it removes is the file it created and never another program's.
  A pass that was killed between its open and its rename leaves its staging file,
  and no reader of a record opens one,
  so the next pass that writes a record removes every staging file of the four records whose process the kernel
  does not have any more (`/proc/<number>` is not there).
  A file a process is still writing is not removed:
  a staging file is a name its writer created with `O_EXCL` and named after its own process number,
  so the file a live writer holds is a name whose number the kernel has.
  That holds inside one PID namespace:
  a pass in another namespace that shares this state directory does not see the writer's number,
  so it can remove a staging file a live writer holds;
  that writer's rename then fails,
  it says that the record could not be kept,
  and the older record stays.
  Nobody has met it,
  so it is a stated limit and is not mended (issue 6865).
  What that leaves:
  a staging file whose number a live process has taken since its writer died,
  which stays for ever because nothing here can tell a number that was taken from one that was kept;
  `lean-progress.new`,
  which an older version staged the record under and which this version neither opens nor removes;
  and one window the check cannot close,
  between the kernel's answer about a number and the removal,
  where a number given out in that moment belongs to a new process when the file goes.
  That process cannot be writing the file the removal reaches,
  because it only ever writes a name it created itself,
  and a writer whose name went under it answers a failed rename and reports it as a record it could not write.
- The third record is `lean-mount-points` in the same directory,
  one mount point a line,
  holding the mount points a pass of this tool has seen a file system mounted at:
  `mount ~/.cargo/build`.
  It is written the same way,
  into a staging name the pass makes for itself and creates,
  and a pass adds the mount points it reads and drops none.
  So the file is a memory of mounts and not a second reading of a table,
  and it grows by every mount point a pass met that no earlier pass did,
  a container run's overlay folders included.
  That growth is the record's stated limit:
  a line keeps a folder that will never hold a file system again named until a person removes it,
  and removing a line is a person's decision about a file system the tool cannot see
  (Low 4 of the second-pass read of `0.1.5-alpha.27`).
  A pass that saw nothing new writes nothing,
  and a record that cannot be read is named in one line and nothing is removed on an absence it would have qualified.
  The record is read as a regular file and never through a link,
  as the three records above it are,
  so a link at `lean-mount-points` is not the tool's file:
  it is named in that one line,
  its lines are no folder a pass saw a file system mounted at,
  and nothing is written over it.
  That line also says what a person can do about the state the pass met,
  because the states are not one and no later pass reads any of them differently
  (`src/lean_mounts/remembered_mount_points.rs`):
  a link may lead to a file the person can read,
  and then its text is copied into a file at the record's name and the link is taken away;
  a folder,
  a pipe,
  a device,
  a socket or a file whose bytes are not text is not a record,
  so it is moved away or removed and the next pass writes a new record from the mount table it reads;
  a file this user may not read is made readable or moved away;
  and a read that failed for a moment,
  with no descriptor left or an input error,
  is read again by the next pass,
  which asks nothing of a person.
  One line of a pass is a stated limit here:
  under a path whose absence the record would have qualified,
  the pass says of every one of these states that the next pass reads the record again
  (`src/lean_mounts/absence.rs`,
  the remedy of `TheRecordCouldNotBeRead`),
  which is true only of a read that failed for a moment.
  For a link,
  a folder,
  a pipe or a file this user may not read,
  the record's own line is the one that says what to do.
  No pass has met such a record but the one made to show it,
  and nothing is removed or retired in any of these states
  (issue 6872).
  A text a write cut short is the one state whose repair the line has always named:
  the last line is removed if the record should not hold it,
  and the mark of a whole record is added at the end of the file.
  A folder that cannot stand on one line is left out of the record and named in one line instead:
  a path that holds a line feed,
  a path whose own last character is a carriage return,
  which the reader of a line takes for part of the line's end,
  and a name that is not valid UTF-8,
  which no file of text can hold.
  The line about it writes the path in a quoted form that turns that character into an escape,
  so the very character the record cannot hold is not in the line that says the record cannot hold it.
  Leaving it out is the only shape that keeps every other line one this release and `0.1.5-alpha.29` read as the folder
  it was written for:
  a line holding an escape would name,
  to that release,
  a folder whose name holds the escape,
  which is a folder no pass saw mounted.
  The last line of the file is a line of its own,
  `# end of the record: every line above it was written by one pass`,
  so a text a write a power cut stopped inside its last line ends without a line feed,
  and a text a write stopped exactly between two lines cannot be told from a record an older release wrote:
  both are read,
  and the pass writes the mark into the file,
  so the file says it is whole from that pass on and a write that stops in it afterwards ends without the mark.
  What that leaves open is the line a write stopped at before this version ran:
  it is gone from the file,
  and the mark the pass writes says the rest of it was written whole.
  The owner accepted that state on 2026-12-01 as a stated limit of the bar for turning the cleanup service on,
  and nothing about the rule changes.
  The decision is in
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "An older release's record of mount points that a power loss cut between two lines",
  recorded at 2026-12-01T16:05:08-05:00.
  What it can cost,
  in the owner's own words:
  "on an account whose older record a power loss cut between two lines,"
  trees below the lost folder can be removed while its file system is away,
  and no line says so."
  The section's own example of the state and of what it costs:
  "a record lost its line for a drive's mount point in a power cut last month;
  the drive is unplugged;
  a tree whose workspace is on it has been idle eight days and is removed;
  its next build compiles from scratch."
  The bar for turning the cleanup service on now reads with one more exception,
  beside the mount-point state and the three clock states.
  A record a build that bounded the record wrote is read as well:
  a line `mount <ten digits> <path>` names the folder after its second,
  and the pass writes the whole file again as one line a folder,
  in the shape `0.1.5-alpha.29` reads,
  so a copy of that release on this state directory names every mount point this build saw.
- The fourth record is `lean-clock` in the same directory,
  three lines:
  the wall second this pass read,
  this machine's own boot second it read,
  and the step of the wall clock the pass is counting.
  It is written the same way,
  into a staging name the pass makes for itself and creates,
  and the staging file's bytes are forced to the disk before the rename gives them the record's name,
  so a power cut between the two cannot leave a record cut short there,
  and a pass that could not read the boot clock leaves it as it was rather than writing a moment it does not have.
  A pass whose record is not there trusts the clock the machine reports and says nothing:
  that is the ordinary pass.
  A record older than a boot is that pass with one thing forgotten:
  two clocks cannot be compared across a boot,
  so the pass trusts the clock the machine booted with and drops the step the last pass was counting,
  and it prints one line saying so whenever there was a step to drop
  (`src/lean_clock.rs`,
  the arm that reads a boot clock smaller than the record's,
  which is silent only when the record counted no step).
  A record that is there and cannot be read,
  or was read and is not one this version writes,
  may hold a step this tool is counting:
  that pass weighs no age,
  so no mechanism of it removes or retires anything,
  one line names the file and says this pass weighs no age and removes nothing,
  and the record is left as it was.
  What the line then asks of a person depends on what the tool knows about the failure,
  and it tells three cases apart (`src/lean_clock_record_reading.rs`):
  a record cut short,
  a file whose mode or kind refuses the read,
  and a file read whole that is not this record cannot be read by any later pass,
  so the line tells a person to check the machine's date,
  put the clock right if it is wrong,
  and then remove the file;
  a read that failed because the process was out of descriptors or out of memory,
  or because it was interrupted,
  or because the file system asked to be tried again,
  is a failure of the moment and not of the record,
  so that line says what happened and that the next pass reads the record again,
  and asks nothing of a person;
  and a read that answered any other number,
  among them a file system's input error (`EIO`),
  a stale network file handle (`ESTALE`),
  and a socket at the name (`ENXIO`),
  is one this tool knows neither way,
  so that line says what this pass does,
  that a later pass printing the same line is the sign to look at the file,
  and what to do in each of the two states a look at it finds.
  All three withhold every age,
  and none writes over the file.
  A record an older release wrote ends with a line feed,
  which is what a whole record ends with here,
  so a record a write that finished left is read as it wrote it,
  and no release's record is refused for this.
  What makes a record unreadable is one of three things,
  the same two the read of `0.1.5-alpha.29` counts as the High 4,
  and the one this version adds to them:
  the file is at the name and could not be read at all,
  because it is a folder,
  a link,
  a pipe,
  or a file this user may not read;
  or it was read whole,
  and is not this record,
  because its first line is another tool's or another version's,
  or because one of the three lines the rule reads is missing or is not a number;
  or its text does not end with a line feed,
  which is what a write a power cut stopped inside its last line leaves,
  and no release before this one looked for.
  A line whose tag this version does not know is not a fault:
  it is skipped,
  and the pass weighs the clock as the record says.
  An account the state never happens on reads one small file and `/proc/uptime` once a pass,
  and weighs every age exactly as before.
- Every pass reads the ledger of every tree of the base before it judges the first,
  and a resumed pass holds the whole base's workspaces as guards the same way.
  The trees before the recorded position are not judged again,
  but their ledgers are read,
  because a tree this pass judges may hold the workspace one of them records.
  The trees after the one the deadline stops the pass at are not judged either,
  and their ledgers are guards for the trees it does judge:
  without them a resumed pass removed a tree that a pass from the front keeps,
  and the live sources inside it with it.
  Only the ledger is read for those trees,
  never the dependency information,
  so the guard costs one small file read each:
  measured 2026-11-11 in a fixture base on this host,
  4,000 trees with a ledger on every one took 62 ms
  against 33 ms for the same base with no ledger (best of seven alternating runs),
  which is 29 ms for 4,000 reads and about a second for the 33,804 trees of the real base.

The bound is set from what each mechanism costs,
measured 2026-11-10 on this machine:

- The idle-trees pass judged 14,850 of 33,804 trees in 10,475 s of the run that ended 2026-11-10T07:37:24-05:00,
  0.71 s per tree including the removal of 511.49 GiB,
  so a pass over every tree costs about 6.6 h at today's size.
  That build read every tree's recorded workspace before it judged any of them,
  and under the load of that day
  (a load average of 70 to 148,
  a build base with 18 GiB free) that fixed read alone ran past an hour;
  the pass now reads one tree's workspace and judges it before it reads the next,
  and says how long the reads of a pass took.
- The units pass judged 1,782 of 68,755 profile directories in the 921 s a planning pass had left after
  listing them (0.52 s each,
  `lean run --dry-run --only units --deadline-minutes 30`),
  so a pass over every profile directory costs about 9.9 h,
  and listing them costs 880 s before the first one is judged.
- Run records,
  toolchains and Podman took 24 s,
  under a second and 334 s in the journaled run above,
  and 193 s,
  6 s and 1,944 s in the one before it.

A pass over both lists is therefore about seventeen hours today,
so no bound a person would accept makes one run cover it.

`RUN_DEADLINE_SECONDS` is 5 h (`src/lean_policy.rs`),
the service's `RuntimeMaxSec` is that plus thirty minutes,
both written by the next `cargo-shadow lean service-install`,
while the unit installed on this account holds `RuntimeMaxSec=19800`,
read on 2026-11-28 from `~/.config/systemd/user/cargo-shadow-lean.service`;
the older words here said 12,600 s and were stale
(Low 6 of the alpha.20 read).
A pass that runs out of its own deadline ends there,
or up to thirty minutes later when one large tree's deletion outlasts it,
and the next pass starts a minute later.
The trees pass at 6.6 h then needs a second pass,
whose last 3.4 h the units pass takes,
and the two continue that way while a whole pass costs more than the bound.
What the bound costs a person is small:
systemd recorded `2min 22s CPU time over 3h 30min wall clock` and a 517 MiB peak for the run that ended
2026-11-09T08:00:00-05:00,
the unit holds `IOWeight=5` against the default 100 on a disk whose scheduler is BFQ (which honours that weight)
and `IOSchedulingClass=idle` with `Nice=15`,
and under a load average near 100,
with the trees pass reading the same btrfs volume,
a commit of fourteen files in this repository took 2.69 s.
`lean run --deadline-minutes <n>` overrides the bound for one run;
the tree deletion itself has no deadline of its own,
so a run can pass its bound while it finishes one large tree,
which the service's extra thirty minutes covers.

The proof of "not in use",
recorded in the log line of every removal:

- The profile directory's build locks (`.cargo-build-lock`,
  `.cargo-artifact-lock`,
  `.cargo-lock`) are taken exclusively without waiting
  (through a container's bind mount too,
  probed 2026-11-04);
  a busy lock,
  a waiter queued in `/proc/locks`,
  a file system that cannot lock and a directory with no lock file all skip it.
  A lock file that is not a regular file is refused and never opened:
  opening a pipe at that name waits for a writer nothing promises,
  and the profile directory is skipped with a reason that names it.
  A profile directory is a directory holding one of those lock files or one of the five directories Cargo writes inside one
  (`build`,
  `deps`,
  `incremental`,
  `.fingerprint`,
  `examples`),
  and the walk stops at the first one it finds;
  one with no lock file cannot be locked,
  so its tree is skipped whatever its age,
  and a dry run says the same sentence about the same directory
  (Low 1 of the second-pass read of `0.1.5-alpha.22`).
- A scan of `/proc` finds no process whose working directory,
  program,
  open file or mapped file lies under the entry.
  Every root is compared twice:
  as the run spelled it,
  and with its symbolic links resolved,
  because `/proc` names a held file the way the kernel holds it and no link is left in that name.
  Without the second spelling a base reached through a linked path matched none of those names
  (measured 2026-11-11 in a throwaway build folder:
  the unit holding the program a live process was running went with `0 uses under the roots`,
  and the same fixture spelled without the link kept it with `pid N uses ... as exe`).
  Processes in another mount namespace are judged by the device and inode of what they hold,
  by the paths that namespace spells,
  and by the program they run and the files they mapped;
  a use matched by device and inode is one of the entry's own build locks,
  which a container's cargo holds while it builds,
  so it keeps the whole entry and not only one path under it.
  A process whose entries cannot be read is classified from its `/proc/<pid>/status`,
  which every process shows:
  a kernel thread (`Kthread: 1`) and an ended process (`State: Z`) hold no file and are counted as such,
  and what is left is counted as uninspectable,
  split into the processes of another user that `other_uids_can_reach` shows the path lets in
  (one directory between `/` and the entry that grants its group and every other user nothing stops every other user)
  and those of this user or of root,
  whose descriptors the kernel hides from a plain user.
  Neither kind stops a removal:
  the kernel shows a plain user no descriptors of either,
  and refusing every removal while another user's system daemon exists would stop the sweep wherever the build base is
  world-searchable (the host base here is on a `0777` mount with a `uid 70` daemon running,
  measured 2026-11-08).
  On this host that count is always zero:
  the account's home folder is mode `700`,
  so every build base below it denies another user the way in,
  whatever the base's own mode is
  (measured 2026-11-27 with `~` at `700` and `~/.cargo/build` at `755`,
  issue 6551;
  the reading is `other_uids_can_reach` in `src/lean_proc_scan.rs`).
  The limit is therefore narrowed and named,
  not closed:
  the proof line says how many processes it could not judge and which kind,
  and closing the rest needs `CAP_SYS_PTRACE` or root,
  which this tool never takes.
- Each cleanup claim records the device,
  inode and a SHA-256 fingerprint of the Linux file handle.
  An inode number can be reused immediately after removal on ext4.
  The wrapper reads all three values through one descriptor opened without following the final link.
  It checks them before the move,
  after the move and at the start of deletion.
  If a lookup fails,
  the wrapper names the path and keeps it.
  An entry that is already gone can drop out of the unit.
  If the filesystem cannot provide a handle,
  no new claim is made.
  A mismatch after the move keeps the entry in the trash for inspection.
  The check identifies the entry even when its contents change.
  It cannot exclude a change after the last lookup or protect a subtree against a concurrent writer.
- The atomic rename into the trash never replaces an entry.
  Its destination name records the judgement as `h1-<pid>-<nanoseconds>-<serial>-<device>-<inode>-<digest>-<name>`.
  When the filesystem rejects the length,
  the wrapper retries with `entry` for the display name and all the original evidence.
  The next sweep compares this record to the live entry.
  It does not repeat the process scan or the idle check.
  It names the entries it removes and any it leaves.
  Old names without a handle fingerprint,
  incomplete names and mismatches stay in place.
  Inspect those entries before manually removing anything.
  See [why a reused inode can match another entry][reused-claim].
  The sweep runs before the pass decides whether it has anything of its own to remove,
  so the claim a killed pass left in a quiet profile directory is finished and its disk freed rather than kept forever,
  and it stops at the run's deadline with the rest of the trash left to the next pass,
  reading the trash in sorted order so the point it stopped at is the same one on the next pass.
- A directory inside the claimed entry that this user owns and may not write
  (`0500`,
  `0555`,
  `0000`) gets this user's read,
  write and search before the walk removes what it holds,
  because unlinking what a directory holds needs the first and last of those and listing it needs the second.
  The removal's line names every directory whose mode it changed,
  as it names the locks it took,
  and a tree that could not be emptied whole is reported as partly removed with a reason for each part that stayed,
  never as skipped (issue 6282).
  A directory that belongs to another user is left exactly as it is and named:
  this removal changes no mode it does not own.
  Only a directory the walk enters is changed and a symbolic link is removed as a link,
  so nothing outside the claimed entry is touched.
  A directory a file system is mounted at is not entered:
  the walk leaves it and everything under it,
  whatever device the mount is on,
  and the line names it.
  The device alone does not find such a mount,
  because a bind mount of a folder of the claimed tree's own file system carries the tree's own device number,
  so the walk asks the kernel about each directory it would enter,
  with the question this tool already asks about a folder,
  and one `statx` of each directory is what that costs
  (M-1 of the second-pass read of `0.1.5-alpha.32`,
  issue 6891).
  Where the kernel cannot say whether a directory is the root of a mount
  (a kernel before Linux 5.8,
  a refusal such as `EACCES`,
  or an answer whose mask does not report that attribute),
  the walk leaves the directory too,
  because leaving a directory removes less than entering one.
  The first directory it asks about is the claimed entry's own folder,
  so on such a host every claim stays where it is:
  a tree the pass judged removable is already in the trash,
  nothing of it is freed,
  the removal's line names the one part that stayed,
  and every later pass's sweep leaves it again for the same reason
  (`src/lean_removal/deletion_walk.rs`,
  `delete_entry`;
  `src/lean_removal/trash_sweep.rs`,
  `empty_trash`;
  L-3 of the second-pass read of `0.1.5-alpha.33`,
  issue 6895).
  The other walks of `lean run` that enter a build tree ask that question of nothing and lose nothing by it,
  because each of them only keeps more or reads a tree's own files:
  the scan for the names that protect a Podman volume or an image reads what a mount shows as well,
  which keeps more of them and costs a slower pass
  (`src/lean_container_references.rs`,
  `collect_references`);
  the walk that finds a tree's profile directories enters a mount below the tree,
  so a tree whose profile directory is reached through one is judged on that directory's own locks and files
  (`src/lean_build_trees/profile_directories.rs`,
  `profile_dirs_read`);
  the listing of a build base enters a mount at a shard or a toolchain folder,
  where a tree is claimed by a rename that refuses a mount point and a file system of another device,
  and then removed by the walk above,
  which leaves every mount inside it
  (`src/lean_build_trees/list_trees.rs`,
  `list_trees_with_the_folders_not_listed`);
  the walk over the keyed layout that reads pin files enters a mount the same way,
  and a workspace it finds there pins its nightly,
  which keeps that nightly
  (`src/lean_rustup_toolchains/pins/pin_sources.rs`,
  `folders_read`);
  and the activity read asks one folder and its children,
  so a mount there can only raise the newest write and keep the tree
  (`src/lean_build_trees.rs`,
  `newest_in`).
  The pin reading's own two walks cross a mount the same way and lose nothing by it:
  a `**` member pattern descends into a folder a mount shows below a workspace,
  and every folder it adds is one whose pin files are read,
  which keeps its nightly
  (`src/lean_rustup_toolchains/pins/pin_sources/workspace_members/member_paths.rs`,
  `descend`);
  and the walk over the folders a `path` dependency names reads that folder's `Cargo.toml`,
  whose dependencies name more members to read the pins of
  (`src/lean_rustup_toolchains/pins/pin_sources/workspace_members/implicit_members.rs`,
  `implicit_member_directories`).

Nothing waits without end:
every walk obeys the run's deadline and every `podman`,
`rustup` and `systemctl` call has its own.
`lean` never starts `cargo`,
never starts itself,
and takes no lock of its own (the claim is the rename).

### What a refused route does to a pass

Every program a pass starts goes through the one bounded call that asks the user manager for a delegated scope,
and one answer refuses that call instead of running it:
a path the manager reports beside a job after a start that did not succeed at all,
whether it spent `DISCOVERY_BOUND` or lost its client inside it
(the route question is the section above,
and `doc/the-route-question-that-is-asked-again-when-one-ask-fails.md` holds the states).
The call then prints the refusal's own sentence and not its debug form:

> no delegated control group can be had now:
> the manager's own answer;
> this call ran none of your command and left the lockfiles as it found them

What that means for a pass:

- The program the refusal stopped never ran,
so nothing of that mechanism was listed,
judged or removed by that call.
A mechanism whose list could not be asked says so in its summary instead of counting nought
(`podman: this pass judged no images and no volumes at all, because Podman could not be asked for the list; ...`),
and the failure's own words follow it.

- The mechanisms that make no bounded call run as usual:
the idle trees,
the older-compiler sweep and the size caps.
Ones that make a call each are refused one at a time,
so a pass of this kind removes less and never half of one thing:
a toolchain line reads `asking rustup to uninstall toolchain <name> ...` and then `skipped <name>: no delegated control group can be had now: ...`,
and no line says `retired` for a toolchain nothing touched.

- The pass still ends,
and `cargo-shadow lean run` exits 0.
Its status says whether the pass ran,
not whether every mechanism could be asked:
a run that skipped a mechanism for an environment that is not there is a pass that did its other work.

- Under the service,
`Restart=always` with `RestartSec=60s` starts the next pass a minute later,
so `systemctl --user status` of the unit reads the same:
`active
(running)` while a pass runs,
`activating
(auto-restart)` for the minute between two,
and never `failed`.
What a person watching the loop sees is the refusal's lines in the journal once a minute and no change of state.
A refusal needs a job queued on `app.slice`,
which is the slice the unit itself lands in when it sets no `Slice=`,
so a stop of that slice stops this pass too,
and the case is narrow.

Nothing in this package's records decides that a refused route should give a `lean` pass a failing status,
so it does not.
A status of 1 would tell the manager to count a restart failure,
would say nothing a person could not read in the refusal's own words,
and would make `lean run --dry-run` a failing command on a host whose manager is busy.

### What still takes a binary a run is using

The proof answers one question at one moment:
what a process holds now.
It cannot keep a file that a runner will ask for next,
and it is not the only writer in a build folder:

- A test runner holds no build lock.
  `cargo nextest` lists the test binaries,
  then starts one process per test,
  each with `--exact`.
  Nothing it holds when the scan runs names the binaries it has not started yet,
  and one started a moment after the scan finds its file gone.
  Measured 2026-11-11 in a throwaway workspace:
  `nextest run` over thirty generated tests,
  with one shadowed `cargo build --tests` of the same workspace during it,
  26 passed and four failed with `error: [double-spawn] failed to exec ... No such file or directory`.
- A cargo run of the same workspace relinks in place.
  Cargo replaces `deps/<unit>-<hash>` and `build/<package>/<hash>/out/...` by rename when a source,
  a flag or the compiler behind a toolchain name changed,
  and a process that already has the old file mapped keeps running while the path names the new one
  (its `/proc/<pid>/exe` then ends in ` (deleted)`).
  Mechanism A keys a build folder by the toolchain's name,
  so two dated nightlies both called `nightly` share one folder,
  and every unit of it is relinked the first time the newer one builds.
  That is what mechanism B sweeps afterwards,
  and it is what replaced a test binary under a run:
  the sweep's pass of 2026-11-11 ended by 07:31:34,
  and the build folder the failing run used was first written at 09:16:55 the same day,
  so no lean pass had ever judged it.
- A container that mounts the base somewhere else is judged by the device and inode of the build locks,
  never by path:
  this tool cannot translate one mount namespace's spelling into another's.
  A container's build is protected by the build lock it holds;
  a test binary that container runs from a bind mount at another path is not protected,
  and the same holds for any process of another namespace whose view of the base is not the base's own path.
  Closing that needs the namespace's own spelling of the entry,
  which is not read here today.

What a person can do about the first two:
run the tests before a second build of the same workspace,
or give that build its own `CARGO_BUILD_BUILD_DIR`,
or pin the toolchain by its date (`nightly-2026-11-11`) so a nightly update cannot relink in place.

```sh
# package/cargo-shadow/cli/README.md
cargo-shadow lean run --dry-run
cargo-shadow lean run --only units,records
cargo-shadow lean records target/verification --dry-run
cargo-shadow lean service-install
```

## Containers and the tasks that run cargo outside the shadow

The shadow is on PATH only where the toolchain plan's links are,
in the checkout's environment on a development machine.
Containers do not have it:
the podman builds of `package/ide/app`,
`package/music-player/desktop-app` (and its Alpine and Windows GNU variants) and `package/terminal/app` run the image's own cargo,
so a lockfile is not checked there and a stale one would be rewritten by cargo.
Run a cargo command on the host first,
or `cargo-shadow install`,
before building in a container.
Release workflows that build with `cargo build --locked` fail on a stale lockfile instead.

## Development

```sh
# package/cargo-shadow/cli/README.md
pants --no-pantsd export-codegen //package/cargo-shadow/cli:test
pants --no-pantsd export-codegen //package/cargo-shadow/cli:lint.clippy
pants --no-pantsd run //package/cargo-shadow/cli:format.rust
```

`format:rust` lays the crate's Rust out as the root `rustfmt.toml` says,
and `pants --no-pantsd run //package/cargo-shadow/cli:format.rust -- --check` prints every file it would rewrite,
changing nothing.
As of 7a3f027ca7 the crate's Rust is laid out by it:
that commit holds the formatter's output for 118 files and 646 hunks.
The check above exits 0 on it.
The reformat was issue 6877's round,
which changed no line by hand.
What the check printed before it is kept,
at `doc/planning/the-format-task-in-each-shadow-crate-and-what-its-check-prints.md`.

Unit tests sit beside the modules as `*_tests.rs`,
declared by the module they test:
`#[cfg(test)] #[path = "<name>_tests.rs"] mod <name>_tests;`.
So `src/lib.rs` lists subjects,
not controls,
and a module that brings its own tests costs it one line rather than three.
A test file that belongs to no single module (a round's suite,
the fixtures several test files share) is declared in `src/lib.rs`.
`tests/shim.rs` starts the built binary as `cargo` against a fake cargo.
One install case runs the real cargo against a path-only workspace and skips with a message when no cargo is on PATH.

Four guards read this crate's own sources:
the ban on a lean tool starting cargo or itself (`src/lean_no_recursion_tests.rs`),
the guard of the lazy trace (`src/bounded_run_trace_guard_tests.rs`),
the check that every warning takes its lead from one constant (`src/one_warning_lead_tests.rs`),
and the ban on reading `PATH` as text (`src/path_read_as_text_guard_tests.rs`).
The fourth is the rule that the list is read once,
as operating-system text,
in `src/real_binary.rs`,
and that every other place takes it from there;
it fails on a line of shipped code that reads an environment variable as text while naming the variable,
and its own search text is assembled from pieces so the guard is not the copy it forbids.
The third is the rule that the words `cargo-shadow: warning: ` are typed once,
in `src/constants.rs`,
and that every other place prints `WARNING_LEAD` from there;
it fails on any line that spells them again,
and its own search text is assembled from pieces so the guard is not a second copy.
All three read them through `src/test_scratch/source_tree_files.rs`,
which visits each file once and never enters a symbolic link,
because `AGENTS.md` rules `LYD`,
`LYL` and `LYF` put a `uses/` folder of links in a crate's source folders.
The first two compare what they read with what the tree holds:
a `.rs` file that is not a test and whose own name or a folder above it starts `lean_`,
at any depth,
fails the lean guard when it was not read,
and a production source that writes a trace event and is not one of the trace guard's files fails that guard.
The last two need no list of their own:
they judge every file the walk answers.
The comparison is what closed the blindness the release read of 0.1.5-alpha.11 found (Medium 4,
2026-11-27):
the splits moved lean code into `lean_idle_trees`,
`lean_podman_cleanup`,
`lean_removal` and `lean_run`,
and a guard that listed `src` itself kept reading 30 files while 18 more,
2,174 lines,
stood beside it unread.
A control that lists a fixture folder it made itself is not a source walk and may list it directly,
saying what it does about a link it meets there.

A control that sizes a fixture it wrote a moment earlier counts by the fixture's length
(`length_bytes` in `src/lean_test_support.rs`),
not by the disk blocks it holds (`allocated_bytes_of`),
and sets that rule through `lean_sizes::ByteCount`:
`sweep_run_records`,
`SizeCap` and `delete_claimed` all take it.
On this host's ZFS pool a fresh file reports one block until a transaction group commits,
and once it has,
the pool's compression alone can put an 8192-byte file at 4608 bytes,
so a control that read those blocks would decide on a number neither it nor the tool produced
(measured 2026-11-27,
issue 6552;
`doc/troubleshooting/zfs-reports-one-block-for-a-file-written-moments-ago.md`).
The tools pass `allocated_bytes_of` as the same rule,
because their caps and their freed-byte reports are about the disk (the "Limits" heading).
That seam changed no production call when `0.1.5-alpha.11` added it
(issue 6552,
`7a609527d9`):
every tool of this package passes `allocated_bytes_of`,
which is what it counted by before,
so what the lean tools count and report is unchanged by the release,
and only a control passes `length_bytes`.
The production call sites are the size walks of `lean_idle_trees` (its own and the qualified tree's removal),
the trash sweep and the unit removal in `lean_removal`,
the run-record sweep and its steps,
and the rustup toolchain removal.

The library's visible surface was counted by paths,
not by members and signatures.
`0.1.5-alpha.12`'s commits quote 663 paths at `0.1.5-alpha.10`,
710 at `0.1.5-alpha.11`,
and 663 again after the twenty split modules went `pub(crate)` (`c2bb0fd6e8`,
`c361bd9212`),
read over `pub` items and `pub use` leaves.
That count says which paths a consumer can name.
It does not see a member or a signature that changed while its path stayed,
and between alpha.10 and alpha.12 these did,
all of them with `0.1.5-alpha.11`'s seam of issue 6552:
the field `SizeCap::count_bytes`,
`writers_may_remain_reason` on `RunScope` and on `Transaction`,
and a `count_bytes: ByteCount` parameter on `add_tree_bytes`,
`delete_claimed`,
`sweep_run_records`,
and `tree_bytes`.
`tests/shim.rs` is the only consumer in the repository,
and it reads `cargo_run::CARGO_CALL_SECONDS` and two names from `journal`
(`KEPT_FILES_WARNING_COUNT` and `QUARANTINE_DIR`),
none of which changed.

The containment tests (`bounded_run_tests`) measure how long stopping a contained payload takes and require it inside
its bound plus twice `QUIESCE_BOUND` (5 s).
A stop that has to refuse then lists the members it found,
inside the listing's own bound (`LISTING_BOUND` in `src/control_group_stop.rs`),
so the window those tests allow a refusal is its bound plus twice `QUIESCE_BOUND` and that listing bound,
and a read that blocks pushes a refusal past it.
The end of a run adds the retirement's own bound only where the scope is the leftover of issue 6578:
the manager is asked once there (`RETIRE_BOUND`,
five seconds,
in `src/control_group_retire.rs`),
and the ordinary run asks nothing and waits for nothing.
On this host under a load average near 100,
two of them failed that window once (`the judged run ended after 15.294850135s, not at its bound of 1.6s` and
`the call answered after 12.513946534s, not within its bound 10s`),
and the same controls passed in a later run of the whole suite;
the stop is bounded every time,
a few seconds past the window.
The task runs the whole suite (`--no-fail-fast`),
so one such window does not hide the other 800 results,
and it takes no arguments:
`cargo nextest run --release <filter>` runs a subset.

A script a test starts that waits at a gate file counts the looks it takes and gives up after `gate_patience`
(`gate_looks` and `gate_patience` in `src/cgroup_test_support.rs`),
so it ends by itself where the test that would make the gate fails first.
Issue 6576 is why:
the program of `a_killed_wrapper_recovers_by_itself_once_its_launcher_is_gone` waited at its release gate with no bound of its
own,
its only bound was the 600 s of the bounded runner **in the process the control kills on purpose**,
and twenty-five such shells were left on this host on 2026-11-27,
the oldest twelve hours old,
each polling every 50 ms in a `cargo-shadow-*.scope` of its own under `app.slice` that outlives the run.
A gate wait inside a bounded run has that run's bound as well,
but that bound lives in the test's own process,
so the script's own count is what ends it where the test process dies.
That control also holds its program in a guard (`ProgramInItsScope`),
which releases the program and stops its scope when the control's scope ends,
a panic included,
and the control's last lines assert the program's process and the scope gone;
`a_control_that_fails_before_its_release_line_leaves_no_program_and_no_scope` is the control for that guard,
and it judges only what it started,
because other tests' programs and scopes are alive while it looks.

Most of these tests need a delegated control group,
which every run of the shadow makes for its child with
`systemd-run --user --scope --unit=<name> --property=Delegate=yes --collect`.
A test that needs one **never passes without it**:
it asks the route first,
and where the host has none it panics with a line that names the test,
so a run outside this task,
by name,
on such a host fails instead of passing quietly:

```text
cargo-shadow tests: not run [bounded_contain_tests::nested_transactions_keep_their_own_records]: this host cannot give it a delegated control group (...)
```

A control that fails in about ten milliseconds has not failed at anything it measures:
it failed at that question,
and the words after `not run [<the test>]` say which ask of the manager answered no,
which is the ask of where the slice is:

```text
cargo-shadow tests: not run [<the test>]: this host cannot give it a delegated control group (the user manager cannot be asked where app.slice is (systemctl failed (Failed to connect to user scope bus via local transport: Connection refused)))
```

The question is put five times,
two hundred milliseconds apart,
before an answer of no is taken for this host's answer
(`ASKING_AGAIN_ATTEMPTS` and `ASKING_AGAIN_PAUSE` in `src/control_group_route_discovery.rs`),
because one `systemctl` that failed to run is not a host without a control group.
On 2026-11-27 a whole run of this suite failed ten such controls in about ten milliseconds each,
and a `systemctl` that refuses the first ask of each control reproduces exactly that
(`doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`).
A run of the ten beside another round's scope tests does not produce it.
Those five attempts span 0.800 s,
which is the longest reexec of a user manager measured across which asks fail
(0.588 s in a container of its own,
0.393 s in a guest,
2026-11-27,
Linux 7.3.5 and 6.8,
systemd 262 and 255),
not the second after one,
where no ask failed and the ten of that run did.
The span is the discovery's,
and not the call's:
a reexec that begins after the discovery has answered fails everything after it,
and no wait in this package covers that.
A same-vendor second read of `0.1.5-alpha.17` on 2026-11-27 fired a container manager's reexec
0 to 110 ms after each of its 24 calls began.
In 12 of those 24 the window opened while the discovery was still asking,
and every one of the twelve exited 0:
the asking again rode through it.
The 11 calls that exited 1 met the window after the discovery had answered
(7 of `0.1.5-alpha.16`'s 12 and 4 of `0.1.5-alpha.17`'s 12,
every one on the delegated route),
with the scope launcher's `Failed to connect to user scope bus via local transport: Connection refused`
and `cargo update --workspace --offline failed` in the output of the calls whose standard error that read kept.
The two releases differ only in where the reexec fell inside each call,
and the code that makes the scopes is the same,
so neither release tried a scope's creation again.
Whether a scope's creation that meets a reexec is tried again is not decided.
Where a manager answers,
the asking again costs nothing:
the first ask answers and no wait is spent.
The span is spent where an ask fails and a manager may be there that did not answer.
Measured 2026-11-27 in a container with no user manager of its own,
five rounds of every state,
with `0.1.5-alpha.16`,
a byte-identical copy of it and the binary of the branch that became `0.1.5-alpha.17`:
five asks and 0.85 s to 0.88 s a call in each of these states,
against one ask and about 0.03 s a call where the read finds nothing.

- a socket with nothing listening on it,
  at `$XDG_RUNTIME_DIR/systemd/private`,
  at `$XDG_RUNTIME_DIR/bus`,
  or at a path a `unix:path=` entry of `$DBUS_SESSION_BUS_ADDRESS` names;
- `$XDG_RUNTIME_DIR/systemd` still there with no socket at it,
  plain and through a symlink,
  which is what a manager's unlink and rebind looks like between two samples,
  and what a manager that died leaves;
- plain files at the socket names,
  which is a runtime directory whose sockets were replaced by something not a socket;
- a live session bus with no systemd on it,
  reached by the runtime directory or by the address;
- a bus address whose entry this process cannot look for,
  an abstract socket,
  an escaped byte or another transport,
  where nothing is claimed about the transport and the asking is kept.

A manager that is there and answers with a refusal of its own is not one of those,
and neither is an answer that is not a control group path:
the discovery asks where the slice is first,
and that one ask reads two properties in one program start,
the slice's control group and the job queued on the slice.
The slice is started where the manager reports no control group **or a job queued on it**,
and where it is a path and no job stands,
the path is the route.
A start that fails is followed by one more ask,
and what that ask answers decides the asking (`the_manager_answered_a_start`):
a path is the route and is used,
whatever the start's words were;
an empty answer ends the asking only where the start's own words are the manager's answer about the slice,
which is what `Failed to start app.slice: Unit app.slice is masked.` is and no wait changes;
and an empty answer after words of a transport,
or after words that name neither the slice nor a transport,
is a moment,
and the whole question is put again inside the same span.
Two answers are not a route at all.
A path beside a job queued on the slice,
after a start that did not succeed,
is the stop that start was waiting out,
or the job that start itself left queued:
a scope made there is refused while the job stands,
or its launcher waits for that job with no bound of this tool's,
so the call stops with the words instead of waiting for another unit's stop.
What the start's own clock said does not decide that:
the same stop and the same queued job stop the call whether the start spent `DISCOVERY_BOUND`
or lost its client before it (`Medium 1` of the alpha.19 read).
The call runs none of the person's command and leaves the lockfiles as it found them,
which is not the same as asking the manager for nothing:
the discovery's own `systemctl --user start` may still be queued on the slice,
and the person's stop it was queued beside is already replaced by it (`Low 1` of the alpha.19 read).
(measured 2026-11-28 in a container of its own:
29.375 s to 29.584 s a call on the released `0.1.5-alpha.18` against 10.026 s to 10.036 s on the branch that became `0.1.5-alpha.19`,
2.93 to 2.95 times).
The bound is one program's and not the whole discovery's:
the refusal follows three program starts
(the ask,
the start,
and the ask after the start),
each with that bound of its own,
so a refusal comes after the bound,
or after at most two more when the manager stalls
(the alpha.19 read measured 7 of its 28 refusals over 11 s,
the longest 28.02 s;
`Low 6`).
And a path whose last component is not the slice's own name is an answer about another unit,
so it is refused rather than planned under:
a stand-in answering `/system.slice` or `/init.scope` for `app.slice` gave that release a delegated route
it did not have.
An answer that is not a control group path ends the asking the same way,
after the ask that followed the start,
because the manager answered twice.
Measured 2026-11-27 in a container whose own manager had `app.slice` masked and stopped:
**3 asks and 56.5 ms a call against the released `0.1.5-alpha.16`'s 5 asks and 883.1 ms**,
with the same refusal words;
and through a stand-in that answers every ask of where the slice is with an empty value,
**3 asks and 41.8 ms against 10 asks and 890.4 ms**.
This branch's binary made 3 asks in each of the 12 calls of that run,
and the released `0.1.5-alpha.17` and its byte-identical copy made 3 in each of theirs,
where `0.1.5-alpha.16` made 5.
A slice with a stop job queued is one of the states a start waits out:
the manager keeps the slice's path while the job stands,
and a scope made in the slice then is refused (`Transaction for cargo-shadow-....scope/start is destructive (app.slice has 'stop'
job queued, but 'start' is included in transaction).`,
measured 2026-11-27 in a container),
so the discovery starts the slice,
which returned 0 after 3.68 s to 3.78 s behind a planted four-second stop and left nothing queued on the slice.
The slice is active afterwards:
the start's job replaces the person's stop (`replace` is the job mode `systemctl start` uses),
so a person who stopped the slice for a configuration change finds it running again.
Measured 2026-11-28 by a same-vendor second read of `0.1.5-alpha.18`,
nine seconds after two such calls an arm:
the slice was active where `0.1.5-alpha.17` left it inactive.
Whether a call should do that is in the package document's Open list.
Measured 2026-11-27 in that container's own manager with a service that ignores SIGTERM holding the stop open,
three rounds of each arm,
one call each:
the binary of the branch that became `0.1.5-alpha.18` exited 0 and took the delegated route in 3 of 3 calls,
in 3 asks and 3.8 s to 6.1 s,
where `0.1.5-alpha.16` did the same in 2 asks and 3.6 s to 5.7 s,
and the released `0.1.5-alpha.17` and its byte-identical copy exited 1 in the four calls that met the state,
each taking one ask and under 0.2 s,
with the manager's words above under "Cargo output".
What a start behind a queued stop does is in systemd's own source at v262 and v255,
and the document below reads it there (`src/core/job.c`,
`src/core/transaction.c`,
`src/run/run.c` and `src/systemctl/systemctl.h` at both versions):
a start and a stop of one unit cannot merge,
a transaction is refused as destructive only in `fail` or `lenient` mode or against a job marked irreversible,
and `systemd-run` puts a scope's transaction in `fail` while `systemctl start` puts its own in `replace`.
Where no user manager can be reached at all,
the question is asked once:
the discovery reads in its own process that nothing on this host could carry an ask
(`src/control_group_route_manager_reach.rs`),
and the first failed ask is that host's whole answer.
Measured 2026-11-27 in a container with no user manager,
in both ways of having none,
nine rounds of the binary of the branch that became `0.1.5-alpha.17` beside `0.1.5-alpha.15` and a byte-identical copy of each:
every call made one ask,
and that branch's call no longer than the released binary's by more than the rounds themselves vary,
**1.01 to 1.28 times it per round where neither variable is set (median 1.11)**
and **0.87 to 1.05 times it where the runtime directory holds no socket (median 1.00)**,
with a byte-identical copy of each moving by as much (0.83 to 1.43 and 0.87 to 1.15),
about 40 ms a call for both binaries where the round before this one measured about 43 ms,
and every call took the weaker path and exited 0.
Before this change the same harness measured 12.9 to 29.7 times as long (median 20.6),
which is what five asks cost a call there.
The task keeps the whole output of a failing run in `target/test-runs` under this package,
which `.gitignore` excludes,
and its last lines name the file.

Before it starts the suite,
the task asks that question alone,
through `cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope`,
and reads the answer from the exit status.
Where the answer is yes,
the suite runs as the gate always did,
and every test runs.

Where it is no,
the answer a container or a check without a user manager gives,
a run that let those tests in would count them as passed,
because a test runner has no status for a test that did not run.
So the task runs the suite **twice**:
the first run finds them by their own `not run [<name>]` lines and its output is not reported,
and the second run leaves them out by nextest's own filter,
so its total is of the tests that ran,
and the task prints the reason,
every name,
and this closing line:

```text
cargo-shadow tests: 805 tests ran here (805 passed, 0 failed), and nextest counted the 67 that did not run as skipped, not as passed.
cargo-shadow tests: this run is a degraded run: it is no evidence for the tests named above.
cargo-shadow tests: ending: the tests named above were left out, and none of the tests that ran failed; sysexits' EX_UNAVAILABLE says a support program these tests need is not here, so this is neither success nor a failed test, and a caller that can accept it must name this status itself (status 69).
```

The task then checks that accounting before it exits:
no per-test line may name a test that did not run,
and every count in the report run's summary must be the first run's summary minus the tests left out.
A run that fails that check exits non-zero rather than reporting a pass nobody earned.
`cargo nextest list` cannot be asked which tests need a scope,
so there is nothing cheaper than the first run,
and the cost is one more pass over the suite on a host that cannot delegate.
A run that left tests out and failed none ends `69`,
and one in which a test ran and failed ends nextest's `100`;
every ending prints a last line naming its status and what it means,
and the list of statuses is under [What the test task's status says](#what-the-test-tasks-status-says).

### The Pants `test` task's own runtime and container

The Pants `test` target sets `CARGO_SHADOW_TESTS_OWN_RUNTIME=1`.
`bin/test-suite.ts` then runs every host `cargo nextest` child with a disposable `XDG_RUNTIME_DIR`
under `target/test-runs`
and without `DBUS_SESSION_BUS_ADDRESS`,
so no host test reads this account's `/run/user/<uid>` or its session bus.
Where the question has no host answer,
the task runs the tests it left out in a rootless `podman` container
(`docker.io/cachyos/cachyos-v4:latest`,
4 CPUs,
6 GiB memory,
8,192 processes,
disk weight 10;
the limits are the recipe of [the route question document][route-question-doc])
whose system manager is PID 1 and whose own user manager runs as uid 1000
with `/run/user/1000` and a private session bus.
Each contained test runs as its own `systemd-run --user` service,
with the binaries and test scratch under `/opt/cargo-shadow-tests`,
a path the host's AppArmor profile for `systemd-run` allows executing (`/opt/*/**`).
One contained test is bounded by 300 s,
ten times the 30.741 s longest test of the 2026-12-19 host run.
The task prints the host count and the contained count in one closing line and ends 0 when all pass;
if `podman` cannot run,
it prints why and keeps the degraded ending `69` above.
A contained failure names the failed tests and keeps their output in `target/test-runs`.

The same command measured on 2026-12-19 before this change printed
`Summary [  74.466s] 1557 tests run: 1557 passed, 205 skipped`,
listed the 175 tests it left out,
and ended `69` in the suite's own words (Pants reported failure).
After the change it printed:

```text
# package/cargo-shadow/cli/README.md
cargo-shadow tests: 1733 tests ran (1558 on the host and 175 in a container with its own user manager): 1733 passed, 0 failed, 30 skipped.
```

and ended `0`.

The same line is used by a control that needs more than a scope.
`journal::journal_tests::a_manifest_path_that_is_not_utf8_is_recovered_exactly` makes a directory whose name is not UTF-8,
and the test fixture root (three levels above the test binary,
so `test-scratch` in the crate's build folder) may sit on a dataset that refuses such a name under `utf8only=on`,
answering `EILSEQ`;
this host's `zpcachyos/nosnap/cargo-build` does,
which is where cargo writes artifacts here (`~/.cargo/config.toml`).
`src/test_scratch/fixture_root_taking_any_name.rs` asks that root whether it takes the name and,
where it does not,
runs the same test again for that one test inside a user and mount namespace of its own with a tmpfs at the root,
so the control runs here instead of failing for the file system's refusal.
Where a host refuses both the name and an unprivileged user namespace,
the control prints `cargo-shadow tests: not run [<name>]: ...` and a degraded run leaves it out rather than counting it as passed.
Why it is not simply skipped is the same reason as above:
a control that returns green without making the name proves nothing about the recovery it guards.
The record is `doc/the-journal-control-that-makes-a-name-which-is-not-utf8.md` (issue 6550).

`acceptance_rows_tests::kept_entries_with_huge_sparse_lengths_are_summed_exactly_and_never_refuse`
needs three sparse entries of `i64::MAX` bytes.
ext4 caps a file at `ext4_max_size` (`fs/ext4/super.c`),
`((1 << 32) - 1) << blkbits`,
which is 16 TiB less one 4 KiB block,
while tmpfs uses `MAX_LFS_FILESIZE` (`include/linux/fs.h:1325`),
`(loff_t)LLONG_MAX` on 64-bit.
`src/test_scratch/fixture_root_taking_a_huge_sparse_length.rs` asks the fixture root whether it takes that length and,
where it does not,
runs the same test again inside a user and mount namespace of its own with a tmpfs at the root,
so the overflow schedule runs there instead of being skipped.
Where a host refuses both the length and an unprivileged user namespace,
the control prints `cargo-shadow tests: not run [<name>]: ...` and a degraded run leaves it out rather than counting it as passed.

The recycled time-namespace control (`round_fourteen_tests::a_recycled_time_namespace_number_never_reads_a_live_launcher_as_gone`)
needs a namespace number the kernel hands back:
the writer's time namespace must be destroyed and the recovery's must be handed the number it had.
It used to free that number and only then plant its journal and start its reader,
which is the window in which another session on this host takes it (issue 6599).
An armed reader now holds the writer's namespace by an open descriptor while the test ends its processes,
and then gives the number back and takes the numbers the kernel hands it,
holding each,
until the writer's number is the one it is handed.
`CARGO_SHADOW_ROUND_FOURTEEN_PLANT_FOREIGN_NAMESPACE=1` plants the allocation that other session makes,
and the control must pass with it.
The record is `doc/the-recycled-time-namespace-control-builds-its-own-schedule.md`.

Before the own-runtime change of 2026-12-19,
the tests ran where this account has a user manager on a cgroup v2 mount:

```sh
# package/cargo-shadow/cli/README.md
systemd-run --user --scope --property=Delegate=yes -- pants --no-pantsd export-codegen //package/cargo-shadow/cli:test
```

Measured 2026-11-14 in a scope without `Delegate=yes` and with `$DBUS_SESSION_BUS_ADDRESS` and `$XDG_RUNTIME_DIR` unset:
exit status 0,
`Summary [  20.375s] 805 tests run: 805 passed, 88 skipped`,
67 names listed,
and no per-test line naming any of them.
A run in that state now ends `69` where every test that ran passed,
which is the status of the tests it left out and not a failure;
the runs of the mended task are under [The real runs of the mended task](#the-real-runs-of-the-mended-task).
Before this change that host reported `872 tests run: 872 passed` with the same 67 tests never executed.

Two controls of the `/proc` scan (`lean_proc_scan_tests`) build a tree that a process of another user must be able to
walk to,
and the answer they check is read from every folder between `/` and that tree.
On this host the account's home folder is mode `700`
(measured 2026-11-27,
issue 6551),
so no tree below the build folder can be reached by another user whatever the fixture does to its own bits.
The fixtures therefore stand in a temporary folder of their own below a folder every user can walk to
(`/dev/shm` first,
then `/var/tmp`),
and where the host has neither,
each control prints the `not run` line above with its reason and the `test` task leaves it out of its totals.

### What the test task's status says

Every ending of the `test` task prints one last line saying what its status means,
and the endings differ in the status itself,
so a caller that reads only the status cannot take a run which left tests out for a run of all of them:

- `0`:
  every test this host can run ran here or in the container the `test` task starts with its own user manager,
  and all of them passed.
- `69`:
  tests were left out because neither this host nor a container could run them,
  and none of the tests that ran failed.
  It is sysexits' `EX_UNAVAILABLE` (`/usr/include/sysexits.h`),
  which says that a support program the run needed is not here,
  so it is neither success nor a failed test.
  The owner chose that answer on 2026-11-15
  (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
  "cargo-shadow's test task on a machine with no user service manager:
  'Its own non-zero status (Recommended)'"),
  and issue 6439 carries it.
- `100`:
  a test failed.
  That is nextest's own status for it (`TEST_RUN_FAILED`),
  and a degraded run in which a test did run and failed ends with it too,
  because a failed test outranks the tests that were left out.
- `1`:
  the task's own error:
  either its accounting did not check out,
  or it found no test that said it did not run.
- any other status the run ended with,
  where the question itself could not be asked:
  such a run left nothing out.

The old task runner passed a task's status through unchanged,
measured 2026-12-02:
a task whose own command ended `69` ended the run at `69`,
one that ended `100` at `100`,
and a task naming no such task at `1`.
nextest's own documented statuses are `0`,
`4`,
`5`,
`10`,
`70`,
`80` to `82`,
`90`,
`92` to `96`,
`100` to `106` and `110`,
with `1` for any failure it did not expect
([`NextestExitCode` in `nextest_metadata`](https://nexte.st/rustdoc/nextest_metadata/enum.NextestExitCode.html),
read 2026-12-02),
so `69` is none of them either.

The endings are held by `src/test_task_endings_tests.rs`,
which runs the target's own program out of `BUILD` with a stand-in for the suite:
a whole run that passed ends `0`,
a degraded run whose tests passed ends `69` and says how many tests it left out,
and a run in which a test failed keeps the failure's status.

A caller that can treat a run with tests left out as acceptable says so itself,
by name,
instead of reading the task's success as a run of every test:

```sh
# package/cargo-shadow/cli/README.md
pants --no-pantsd export-codegen //package/cargo-shadow/cli:test || [ $? -eq 69 ]
```

The repository's root `test` task does not accept it:
its package fanout names every package whose task ended non-zero as a failed package
(`BUILD`,
the `test:packages` task),
so on a host without a user manager a root run names `//package/cargo-shadow/cli:test` as failed,
where before it passed with the tests that need a scope never executed.

### The real runs of the mended task

Measured 2026-12-02 against the build of this branch,
three runs of the whole `test` task,
each output kept for the round that measured them.

On this machine,
which can give the tests a delegated control group
(`systemd-run --user --scope`,
no `Delegate=yes`):
`Summary [ 110.257s] 1456 tests run: 1456 passed, 29 skipped`,
and the task ended `0` with
`cargo-shadow tests: ending: every test this host can run ran here, and all of them passed (status 0).`

On this machine with neither `$XDG_RUNTIME_DIR` nor `$DBUS_SESSION_BUS_ADDRESS` set,
the state a check with no user manager has,
measured 2026-12-06 before the change:
170 tests were left out,
`Summary [  48.961s] 1289 tests run: 1288 passed, 1 failed, 199 skipped`,
and the task ended `100` with the ending line that names a failed test,
`FAIL [   1.120s] ( 107/1289) monochromatic-cargo-shadow control_group::sweep::tests::a_run_sweeps_before_it_asks_for_its_own_scope`.
So the ending this section is about,
`69`,
was not reached by that run:
`control_group::sweep::tests::a_run_sweeps_before_it_asks_for_its_own_scope`
asked `bounded_run::contain()` for this host's own route,
a host with no manager gave it the weaker arm,
which sweeps nothing,
and the assertion that the leftover was swept named the control failed,
with its own message,
`the run did not sweep the leftover before it asked for its own scope`.
It carried no guard line of the other controls,
so on such a host it was named failed rather than left out,
and the control stands at `src/control_group_sweep_tests.rs:759`.

Measured 2026-12-06 after the change,
two runs of the whole `test` task,
each output kept for the round that measured them.
With neither variable set,
171 tests were left out,
and among them is that control:
the run names it once in its list of the tests left out,
under the one reason line that list shares.
Run alone,
the control says why in a line of its own:

```text
cargo-shadow tests: not run [control_group::sweep::tests::a_run_sweeps_before_it_asks_for_its_own_scope]: this host cannot give it a delegated control group (the user manager cannot be asked where app.slice is (systemctl failed (Failed to connect to user scope bus via local transport: Argument list too long))); it runs where a user manager answers on a cgroup v2 mount, for example inside `systemd-run --user --scope --property=Delegate=yes -- pants --no-pantsd export-codegen //package/cargo-shadow/cli:test`
```

`Summary [  51.085s] 1288 tests run: 1288 passed, 200 skipped`,
and the task ended `69`:
`cargo-shadow tests: ending: the tests named above were left out, and none of the tests that ran failed; sysexits' EX_UNAVAILABLE says a support program these tests need is not here, so this is neither success nor a failed test, and a caller that can accept it must name this status itself (status 69).`
So `69` is reached by a real run:
the control begins with the guard line the crate's other scope controls carry,
`crate::cgroup_test_support::this_test_needs_a_delegated_scope()`
(`src/control_group_sweep_tests.rs:760`),
so a host with no manager leaves it out by name,
with the reason and the command that runs it elsewhere.
Where a manager answers,
the control arms its stand-in sweep,
`contain()` takes its scope arm and the leftover is swept:
on this machine with its user manager,
`Summary [  70.440s] 1459 tests run: 1459 passed, 29 skipped`,
with this control's own line
`PASS [   0.203s] ( 147/1459) monochromatic-cargo-shadow control_group::sweep::tests::a_run_sweeps_before_it_asks_for_its_own_scope`,
and the task ended `0`.
The `69` ending is no longer held only by `src/test_task_endings_tests.rs`,
which drives the task's own program with a stand-in for the suite.

On a rented `b3-8-flex` machine of Ubuntu 26.04,
put there for this round and destroyed after it,
the same two states were measured:
with the account's user manager,
inside `systemd-run --user --scope --property=Delegate=yes`,
`Summary [  81.748s] 1456 tests run: 1418 passed, 38 failed, 29 skipped`
and status `100`;
and with that manager stopped and masked,
170 tests left out,
`Summary [  40.599s] 1286 tests run: 1241 passed, 45 failed, 199 skipped`,
and status `100`.
The failures there are the image's and not this branch's:
the file system refuses a length of `9223372036854775807` bytes (`E27`),
one control that moves a wrapper reports `PermissionDenied`,
and 27 controls more fail there once no scope can be had at all,
by their names ones about a folder or a record this account may not read
(that cause is read from their names and not measured).
So a degraded run whose tests all passed was not reachable on that machine either,
and the `69` ending rests on the controls above.

### Replay a test archive on another host

A build worker can compile the release tests once,
even if only the replay host can run the delegated control group checks.
Use a checkout of the same revision on both machines with the same operating system,
architecture and compatible runtime libraries.
Keep the repository's scripts,
task files,
`chromapm.lock.json`,
and sibling shadows in the replay checkout.

Run the archive task on the worker after fetching the locked dependencies.
It builds offline and writes `target/verification/cargo-shadow-tests.tar.zst` under this package.

```sh
# package/cargo-shadow/cli/BUILD on the build worker
pants --no-pantsd export-codegen //package/cargo-shadow/cli:test.archive
```

Transfer the trusted archive to the same package-relative path in the other checkout
and compare its SHA-256 with the worker's copy.
The replay task uses the installed `cargo-nextest` and the current package as the workspace root.
It has no build dependency.
It runs the selected tests directly and reports nextest's exit status.
Run it on a host with a working user manager and delegated control groups.

```sh
# package/cargo-shadow/cli/BUILD on the replay host
pants --no-pantsd export-codegen //package/cargo-shadow/cli:test.replay
```

See the [path diagnosis][test-archive-paths] for missing source files or a reference to the worker's directories.

[test-archive-paths]: ../../../doc/troubleshooting/cargo-shadow-nextest-archive-refers-to-the-build-machines-files.md

### Which host each check runs on

- This machine's home dataset records no access time,
  where its build folder's dataset records them:
  `findmnt --target "$HOME" --output TARGET,FSTYPE,OPTIONS` answers
  `/home zfs rw,noatime,xattr,posixacl,casesensitive`,
  and the same command on `~/.cargo/build` answers `rw,relatime,xattr,posixacl,casesensitive`
  (measured 2026-12-10).
  Cargo writes this crate's artifacts under `~/.cargo/build` here (`~/.cargo/config.toml`),
  which is why the age rule's controls find a fixture folder whose mount records reads.
  A test binary under a mount that records none,
  which is what the fixture root becomes when the build folder sits on the home dataset,
  runs four controls of the age pass on a tmpfs of their own:
  `src/test_scratch/a_folder_whose_mount_records_reads.rs` starts each of them again
  inside a user and mount namespace with a tmpfs at the fixture's build folder
  (issue 6738,
  and the age rule's subsection of "Keeping the build folders lean").
  Where a host lets no unprivileged user namespace,
  each of those controls prints `cargo-shadow tests: not run [<name>]: ...`
  and a degraded run leaves it out rather than counting it as passed.
- This machine runs the `test` task,
  and it can give the tests a delegated control group:
  `cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope` passes here
  (`cargo nextest run --release -E 'test(=cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope)'`,
  exit status 0,
  measured 2026-11-27),
  so the suite runs as the gate always did and no run here is a degraded one.
  The rounds that wrote this release ran the whole suite here,
  each arm beside another
  (`doc/the-journal-control-that-makes-a-name-which-is-not-utf8.md`).
- The release workflow's runner runs no test of this package,
  so it never meets the question and no answer of it is recorded.
  Run `46000914401`,
  the crate-release workflow for `0.1.5-alpha.11`
  (2026-11-27T12:42:42Z,
  runner image `ubuntu-26.04`),
  prints no line of the `test` task,
  and its bump step says in its own words:

  ```text
  no cargo check: an alpha is committed without compiling here, and cargo-publish.yml builds the binary of the pushed commit on both Linux targets
  ```

  `.github/workflows/cargo-publish.yml` builds this crate with `cargo package` (which verifies by compiling)
  and `cargo build --release --locked` for its two Linux targets,
  and runs `cargo nextest` nowhere.
  So the release's test evidence is no test run rather than a degraded run:
  there is no test that such a run leaves out
  (read from that log,
  2026-11-27).
  Whether the release gate should run this package's tests at all is the owner's to decide.
- The push-checks workflow runs this package's test suite on Linux
  through the `cargo-shadow-suite` check of `.github/workflows/push-checks.yml`,
  as the package task `//package/cargo-shadow/cli:test:push-check` in the heavy Linux job.
  The workflow gives the job a lingering user manager with `sudo loginctl enable-linger "$USER"`,
  publishes its `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` to later steps,
  and `test.push-check` forwards both variables.
  With that manager the 172 tests that need a delegated control group run on the hosted runner;
  164 of them pass,
  and the other 8 fail with a `cargo-shadow tests: not run [<name>]: <reason>` line,
  which the task reads to leave them out of its totals and count them skipped for the stated reason:
  seven controls cannot move a process into the scope's `cgroup.procs`
  (the six controls in `control_group_stop::leftover_tests` and
  `round_sixteen_tests::a_wrapper_moved_before_the_spawn_puts_the_launcher_in_the_wrong_group_which_the_boundary_test_sees`,
  each naming `this host refuses writing a member's process number into the scope's cgroup.procs (Permission denied (os error 13))`),
  and `inherited_limits::inherited_limits_tests::a_real_scope_carries_the_limits_of_its_route`
  says the runner's cgroup subtree does not enable the io controller and quotes what the scope's `io.weight` reads.
  The remaining 30 skipped tests are marked `#[ignore]`;
  none of them is run on any host.
  The tests that need the delegated control group are the ones that call `delegated_route`,
  `this_test_needs_a_delegated_scope` or `start_in_scope`:
  `cgroup_probe_tests`,
  `bounded_contain_tests`,
  `bounded_run` (`bound_and_error_tests` and `bounded_run_tests`),
  `bounded_run_deadline_refusal`,
  `bounded_run_end`,
  `contain_counterexample_tests`,
  `containment_record_tests`,
  `control_group` (`retire`,
  `sweep`),
  `control_group_route_discovery` (`asking_again_tests` and `reexec_tests`),
  `control_group_route_manager_reach`,
  `control_group_stop` (`leftover_tests`,
  `report_tests` and `stall`),
  `inherited_limits`,
  `install_step` (its tests of a real run and a real recovery),
  `journal_abandoned_scope`,
  `quiescence_failure_tests`,
  `refusal_journal_next_runs_tests`,
  `round_eleven_tests`,
  `round_fourteen_tests` (its time namespace tests),
  `round_nine_tests`,
  `round_sixteen_tests`,
  `round_ten_tests` (its bind mount test and recovery tests),
  `round_thirteen_tests`,
  `round_twentyone_tests`,
  and `scope_start_mark`.
  29 of the 30 `#[ignore]` tests are helper processes that a parent control starts as a child:
  27 say `the helper process of ...`,
  one is the armed reader of a recycled time namespace,
  and one starts as a child of the control beside it,
  so running any of them alone does nothing.
  The last is the manual measurement `the_listing_of_a_scope_with_this_many_threads_takes`,
  which starts thousands of threads and is run by hand.
  The push-check task also sets `CARGO_SHADOW_PUSH_CHECK=1`,
  and nextest runs with `--success-output=final`,
  so a control whose schedule the runner cannot build fails with the line `cargo-shadow tests: not run [<name>]: <reason>`,
  which the task reads to leave that test out of its totals and count it skipped for the stated reason;
  the task collects that line only from a test nextest reports as failed,
  so a passing control of the wording and a helper process whose output appears inside a failing control's output do not enter the list.
  `acceptance_rows_tests::kept_entries_with_huge_sparse_lengths_are_summed_exactly_and_never_refuse`
  asks the scratch root whether it takes a sparse length of `i64::MAX` bytes and,
  where the root's file system refuses it as ext4 does,
  starts itself again inside a user and mount namespace with a tmpfs at the scratch root,
  whose maximum file size is `MAX_LFS_FILESIZE` (`include/linux/fs.h:1325`,
  `LLONG_MAX` on 64-bit).
  Where the host lets no unprivileged user namespace either,
  it says by the package's not-run line that it cannot build the schedule.
  The private Cargo namespace tests in `tests/private_cargo_namespace.rs` need `strace`,
  `sqlite3` and an unprivileged user and mount namespace;
  the workflow keeps both programs installed (the Ubuntu 26.04 image already ships them)
  and disables Ubuntu's AppArmor restriction on unprivileged user namespaces
  with `sudo sysctl --write kernel.apparmor_restrict_unprivileged_userns=0` when the kernel has that setting;
  the namespace tests fail loudly if `unshare` is refused.
  The hosted runner's build directory lies inside the checkout,
  so where the build directory lies inside a catalog repository the test scratch root falls back to
  `cargo-shadow-test-scratch-<uid>` under `/var/tmp` or `/dev/shm`,
  preferring the one on the build directory's file system so tests can hard-link the running test executable,
  and `bin/test-suite.ts` removes that fallback after the run;
  the tests that need a directory outside every catalog repository also use `/dev/shm` or `/var/tmp`
  when the runner gives no `XDG_RUNTIME_DIR`;
  they still run instead of skipping.
  The check runs `pants --no-pantsd export-codegen //package/cargo-shadow/cli:test.push-check` as its own step:
  that task and `test` both run `bin/test-suite.ts`,
  and `test:push-check` reports status 0 after printing every left-out test and its reason,
  while a test that ran and failed still ends 100 and the task's own error still ends 1.

[pnpm-build]: https://pnpm.io/settings/build
[pnpm-store]: https://pnpm.io/settings/store
[pnpm-resolution]: https://pnpm.io/settings/dependency-resolution
[pnpm-update]: https://pnpm.io/cli/update
[pnpm-install]: https://pnpm.io/cli/install
[scope-versions]: doc/what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md
[frozen-compiler]: doc/the-cost-of-asking-rustc-for-its-version-in-a-frozen-install-2026-12-13.md
[frozen-diagnostic]:
  ../../../doc/troubleshooting/cargo-shadow-reports-a-configuration-failure-as-stale-lockfiles.md
[profile-timeout]: ../../../doc/troubleshooting/cargo-shadow-checkout-target-reported-as-profile-listing-timeout.md
[reused-claim]: ../../../doc/troubleshooting/cargo-shadow-reused-inode-matches-a-trash-claim.md
[route-question-doc]: doc/the-route-question-that-is-asked-again-when-one-ask-fails.md

## Owner answers of 2026-11-10

- Asked whether `cargo-shadow lean` may remove a run record another user's process might hold,
  when that process cannot be inspected,
  the owner answered at 2026-11-10T08:24:33-05:00:
  "Keep removing and logging (Recommended)".
  So the sweep keeps removing and logs each record it removes.
