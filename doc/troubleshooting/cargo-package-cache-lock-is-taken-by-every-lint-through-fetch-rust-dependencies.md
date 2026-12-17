# Cargo package cache lock is taken by every lint through fetch rust dependencies

Note 2026-12-16T23:25:58-05:00:
`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` left the tree on 2026-11-23 in `f0f870e305`.

## Status

Moved on 2026-11-23 from the old handover,
then edited into a record of its own on 2026-12-16;
the sections before "Established and changed on 2026-12-16" stay verbatim.

## Moved from the old handover

From lines 24954 to 24957 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- **A cargo home of its own,
  a second run's reading**:
  a clean `cargo check` took 67 s with no wait on the lock.
  It needs the `[build] build-dir` line copied from `~/.cargo/config.toml`,
  or builds land in the worktree's own `target/`,
  and a fixture made there is inside this repository,
  which fails one control for a reason of its own.

From lines 25073 to 25080 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- **The cargo lock,
  measured by that run**:
  with a cargo home of its own in its scratch folder
  (`registry` and `git` linked to the shared ones,
  `config.toml` copied) no command waited on the lock;
  the whole-package lint that never started the round before (a wait of 529 s,
  killed) finished in 36.95 s,
  and compiles took 11 to 29 s "against 8m49s–3250s under the shared lock".
  This corrects the section of 13:08:25,
  whose heading said builds do not wait on each other:
  compiling does not hold the exclusive lock,
  but every `cargo build` starts with a resolution that takes it,
  so a build queues behind every fetch and resolution going.
  What is not shown:
  that two cargo homes sharing one `registry` stay sound when both unpack a crate neither has yet.

From lines 25115 to 25146 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

### The cargo lock agents wait on is taken by every lint, through `fetch:rust-dependencies` (2026-11-13T13:08:25-05:00)

Not complete:
the cause of the one long wait is not found and no remedy is chosen.
Corrected at 13:14:
this section first said builds do not wait on each other.
Compiling holds only the shared lock,
but each build starts with a resolution under the exclusive one,
so builds do queue to start;
a run's measurement is in the section of 13:14:14.
Read and measured by the coordinating session.

- Cargo's source (`src/util/cache_lock.rs` on its `master`) names two lock files in the cargo home.
  `.package-cache` is taken exclusively "while downloading packages and doing resolution";
  `.package-cache-mutate` is taken shared "while a build is running",
  and the exclusive one "does not interfere" with it.
  So two builds compile side by side;
  only resolution,
  download and `cargo fetch` queue.
- At 13:06:00 the kernel's lock table (`lslocks`) showed two cargo processes holding the shared lock at once and nobody on the exclusive one.
- Every wait in the feeds of the runs of 2026-11-13 up to 13:05 (thirteen lines,
  in four runs) reads `Blocking waiting for file lock on package cache`,
  which is the exclusive one.
  Those read in context (the index-lock run's) were printed inside the root task `fetch:rust-dependencies`.
- That task (`mise.toml`) runs `cargo fetch --locked` once for each tracked `Cargo.lock`,
  thirty-five of them at `9f6f8312c4`,
  and `lint:monochromatic-lint` depends on it (decision of 2026-11-07,
  "Fetch then warn",
  in the comment beside the task).
  So each lint in each worktree takes the exclusive lock thirty-five times.
- One fetch of the wrapper's lock file with everything already downloaded:
  0.89 s (one reading,
  13:06).
  One whole pass of the task with sixteen agents going:
  22.1 s,
  with two waits on the lock (one reading,
  13:06:45 to 13:07:07).
- Not explained:
  the wait of 529 s one run reported at 12:16.
  Twenty-two seconds a pass does not make it unless many passes queue or one holder kept the lock for minutes.
  A recorder,
  started at 13:07:58,
  writes who holds and who waits on the lock every fifteen seconds for four hours
  (unit `record-who-holds-the-cargo-package-cache-lock-20261113`,
  log `~/temp/agent/cargo-package-cache-lock-measured-with-a-cargo-home-of-its-own-2026-11-13/keep/who-held-and-who-waited-from-2026-11-13T1310.jsonl`).
  (scratch,
  deleted on 2026-11-27;
  not kept).
- The earlier plan (a cargo home for each run) is not shown to be needed for builds;
  one run made itself a cargo home in its scratch folder,
  which costs it a download of every crate.
- Next:
  read the recorder's log for the longest holder,
  then choose between making the fetch skip a lock file whose packages are all unpacked
  (read without the lock) and leaving the task as it is.
  A change of order between fetch and lint is the owner's (the decision of 2026-11-07).

## Established and changed on 2026-12-16

### Cargo's shared home and the unsafe private-home links

Cargo source read at `rust-lang/cargo` commit `4260226109e0479cb88e1cb655cd19dded940c9f`:
`src/util/cache_lock.rs` takes `.package-cache` exclusively while resolving and downloading and
`.package-cache-mutate` shared while a build runs.
`src/sources/registry/download.rs` writes the tarball through a temporary file and rename,
but
`src/sources/registry/mod.rs` and `src/sources/registry/index/cache.rs` write the index and unpacked source under the home
with no cross-home coordination.
A trial with a small sparse HTTP registry of its own showed two homes whose `registry` and `git` were links to one shared directory
downloaded the same crate twice and one failed with `failed to unpack package probe-dep v0.1.0` and
`File exists (os error 17)` while the other succeeded.
The same two commands on one shared home serialized on the lock,
downloaded once,
and both succeeded.

A private `CARGO_HOME` with its own `registry/src` path also changed Cargo's fingerprint:
`src/compiler/fingerprint/mod.rs` hashes
the dependency source path,
so the shared build folder recompiled the dependency.
That is why the chosen mechanism keeps the shared Cargo home's path and build folder and only makes the lock files private inside a
mount namespace.

### Chosen mechanism

The subagent driver gives each Pi run `CARGO_SHADOW_PRIVATE_CARGO_STATE`,
a folder inside its run folder.
`cargo-shadow` sees every cargo command,
so it decides by verb:
build,
test,
check,
clippy,
doc,
metadata,
tree,
rustc,
rustdoc,
nextest,
dylint and the other local build-like verbs enter a user and mount namespace under `unshare` with
`--map-current-user --keep-caps --mount --propagation private`,
then drop capabilities with `setpriv`.
Inside that namespace the shared Cargo home keeps its path,
`.package-cache`,
`.package-cache-mutate` and `.global-cache` are
empty private tmpfs files,
`registry` and `git` are copy-on-write overlays over the shared directories,
and Cargo runs
offline.
`fetch`,
`update`,
`add`,
`remove`,
`vendor`,
`package`,
`publish`,
`info` and the other online or registry-writing commands
stay on the shared Cargo home and its lock.
A person running cargo without the driver variable keeps the shared home and the old behaviour.

### Fetch judgment

`fetch:rust-dependencies` keeps Fetch then warn but reads each tracked lock file against Cargo's own markers before starting cargo:
registry `config.json`,
the cached summary with Cargo's cache version,
the `.crate` tarball,
the `{"v":1}` `.cargo-ok`
marker when a source folder exists,
and for git sources the URL recorded in `FETCH_HEAD`,
a ready checkout and a revision the
database holds.
The judgment is stricter than the offline reader,
so a missing or suspicious marker fetches as before.
A lock file whose crates are all present is left alone and takes no package-cache lock.
On this host's shared home the pass left 44 of 44 locks alone;
the pass still reads the home's registry listings,
which took 16 to 18 s under the host's load against 37.6 s before.

### Verification and rejected paths

Holding the shared `.package-cache` lock on purpose for two seconds in three alternating rounds made the same command wait
2.007 to 2.029 s with `Blocking waiting for file lock on package cache` on the shared path,
while the private path finished in
0.075 to 0.120 s with no wait line.
A private build with the shared source folder missing unpacked the crate into its overlay,
succeeded,
and left the shared source
folder absent.
Two private runs with different state folders but one shared build folder compiled the dependency once and the second finished in
0.03 s.
A private command inside a namespace whose process stayed inside the user namespace was tested for systemd-run;
systemd-run works
from the namespace when this process has the mapped user's id and capabilities before `setpriv` drops them.
`bwrap` was rejected because it failed to start `systemd-run --user --scope` from its user namespace,
and a private `CARGO_HOME`
with symlinked `registry/src` was rejected for the changed fingerprints that "Cargo's shared home and the unsafe private-home links" describes.

Upstream filing decision:
nothing to file.
Cargo's shared-home lock is by design,
and the fix is at this repository's boundary.

### The private-namespace way is parked, not in use

The private-namespace way is implemented on branch `feat/cargo-shadow-a-private-lock-for-each-agents-build`,
not on this landing branch.
A run of the agent driver sets `CARGO_SHADOW_PRIVATE_CARGO_STATE` to a folder inside the run's own folder;
`cargo-shadow`,
which sits first on the agent's `PATH`,
sees each cargo command and re-executes the
build-like verbs inside a user and mount namespace.
There the shared Cargo home path stays the same,
so the shared build folder's fingerprints do not change,
while `.package-cache`,
`.package-cache-mutate` and `.global-cache` are private empty files and
`registry` and `git` are copy-on-write overlays over the shared directories.
Online and registry-writing verbs such as `fetch`,
`update` and `add` stay on the shared home.
The runs shown on 2026-12-16:
holding the shared lock on purpose for two seconds made the shared path wait
2.007 to 2.029 s with `Blocking waiting for file lock on package cache`,
while the private path finished in 0.075 to 0.120 s with no wait line;
two private runs sharing one build folder compiled a dependency once,
the second finishing in 0.03 s;
a private command whose shared source folder was moved aside unpacked into its overlay,
succeeded,
and left the shared source folder absent.

The private-namespace way is not in use for three reasons recorded on 2026-12-17:

- `--propagation private` copies every mount,
  including worktree clones.
  A clone with a copy elsewhere cannot be destroyed,
  which is issue 6992;
  with many agents one always holds a copy,
  and following the host's unmounts would need the shared checkout the next alpha brings.
- Its tests run inside a user namespace with one account mapped,
  where rootless containers,
  ZFS commands and reads by other processes behave differently.
  A whole `git-policy/cli` suite would have to pass inside that namespace as it does outside before the way could be trusted.
- Whether it is needed at all is known once waits are counted again without the 44 package-cache locks each lint used to take.
  The fetch judgment already removes those holds,
  so waiting measurements after that change decide whether any lock conflict remains to solve.
