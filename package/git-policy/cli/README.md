# monochromatic-git-policy-cli

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

A Git wrapper that enforces repository-owned policies.
It is installed as `git` ahead of the real Git on `PATH`,
forwards every command to the real Git,
and checks the commands and the commits that pass through it against policies the repository configures as data.

The executable a caller runs is `monochromatic-git-policy-cli`.
The release holds that one executable,
and the ZFS worktree route's root modes are modes of it.
The root half mounts a new worktree add's origin snapshot read-only at a private place for a moment
(owner's words),
at `/run/git-worktree-clone-mount-sweeps/origin-snapshots/<nonce>/snapshot` below a root-owned `0710` folder that only the checkout's account and root reach through a named-user ACL entry,
so other accounts cannot enter even when they share the account's primary group and the account cannot exchange what stands in it;
the kernel's mount point check in a rename is local to the caller's mount namespace,
so an exchange through a private mount namespace made before the mount works at any time,
not only in a race window,
and the root-owned folder together with the recorded mount id and `UMOUNT_NOFOLLOW` keep it from unmounting another filesystem,
with records as `0640` files in a `0750` folder read by root and that account alone through the same kind of ACL entry (they name the nonce;
the person's own `doctor` reads them),
and takes the mount away by the recorded mount id without following a link,
proves the request against the pool,
answers it with a receipt,
and when it never answers the add still gives the worktree through Git's own checkout,
with its ignored files copied from the main checkout through the same stage route an ordinary add uses,
under the main checkout's leave-out rule (caches and run records left out,
Cargo build folders filled after),
and its package-manager state repaired as after a clone,
while the attempted clone and snapshot stay for the commit service and a late mount is taken away by the next sweep,
and the last line says what the worktree has,
naming `node_modules` at the root and in every package only when the worktree has it
and otherwise saying the ignored files of the main checkout are there,
and what still comes,
the copy running before the add's records go so a kill leaves the next add to finish it,
keeping every differing entry of the staged kind that already stands there and naming kept entries in one line (three by name and how many more),
and takes the mount away on its own request or the next sweep
(`SPEC.md`,
"The single executable and shipped policies").
The library inside the crate is named `git_policy_cli`.

The local AppArmor rules the root half needs under the `zed` profile live in `doc/apparmor-zed-local-rules`,
with placeholders for the checkout and the account's home,
which whoever installs them fills in;
the ZFS guest suite installs the apparmor.d `zed` profile with those rules in enforce mode,
starts the handler under it,
and refuses the suite when the guest logged a refusal of that profile.
See [the AppArmor tuning record](../../../doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md).

How the owner wants this package designed and judged is in [DESIGN.md](DESIGN.md).

## Names before the rename of 2026-11-04T22:23:58-05:00

The owner renamed the program,
and the rename is recorded in `doc/planning/git-policy-cli-program-rename.md`.
The program was `cli-git-native` and is `monochromatic-git-policy-cli`,
the crate's name.
Every earlier name keeps working in this release:

- The command word.
  `git cli-git <command>` is answered like `git monochromatic-git-policy-cli <command>`,
   with one line on standard error before the output that names the new spelling.
  A service that an older program started runs the earlier word,
  and the service answers it.
- The settings file.
  `monochromatic-git-policy-cli.config.jsonc` is read when it exists.
  A repository that has only `cli-git.config.jsonc` is read from it,
  with one line on standard error that names the new file;
   the wrapper never renames a committed file.
  When both exist,
  the new file is read,
  and one line says the earlier one is ignored.
- The folders and files the wrapper keeps in the Git directory (the data folder with saved copies,
  notices and work records,
   the discard audit log with its numbered older copies,
  the commit timing,
  worktree-add timing and push trigger logs,
   the merge records and the ignored-state copy records).
  The first command that needs one after the rename finds only the earlier name,
  and renames it in place with one atomic rename that never replaces;
  nothing is copied,
  nothing is left behind,
  and a process that loses a race finds the result.
  When both names exist (a development build of the renamed wrapper and an earlier release ran side by side),
  the new one is used
   and the earlier one is folded into it,
  losslessly,
  by the first command that finds no earlier program running:
   a log gets the earlier log's bytes added after its own lines,
  in the earlier log's order,
  and the earlier log is removed;
   a folder gets every entry of the earlier folder (folders that exist in both are merged one level at a time),
  and an entry
   whose name exists in both is kept twice,
  the earlier one as `<name>.from-earlier-release`.
  Nothing prints after a fold.
  The fold waits while a process has the start arguments of the earlier commit service of the Git directory's worktree
   (a socket that only listens does not hold it),
  says one line per process what to do in plain words,
  and folds on a later command.
  A kill at any instruction leaves each byte under one of the two names,
  and the next command finishes the fold.
  A program of an earlier release that opened a log before the fold moved it may still write a line to it,
  so the fold removes
   the moved log only when no process on the machine has it open for writing (a read lease that is taken and given back at once
   answers that,
  for any user and any namespace,
  and takes nothing from anyone).
  While one does,
  the fold leaves the moved log and a journal beside the current log,
  says nothing,
  and each later command adds only the lines written since and tries again,
  until that program has closed the log;
  no line is lost or added twice.
   Each such command also looks at the running processes once (about 10 ms) while the moved log waits.
  Logs are not interleaved by time stamp:
  the current log is never rewritten,
  because other programs append to it without a lock.
  If a rename fails (a read-only Git directory),
  the earlier name is used for that run and the next command tries again.
- The commit service.
  This release writes no unit file:
  a worktree's service listens at an address under `$XDG_RUNTIME_DIR/monochromatic-git-policy-cli/`
  and writes the note that names its process beside it,
  and the command that needs the service starts the process it runs.
  So an upgrade or a downgrade changes no file a service manager reads,
  and nothing has to make the user manager re-read what it holds.
  The link the releases before this one named (`service-program` in the notes folder) is pointed at the running
   executable too,
  so an instance whose loaded text is one of theirs starts this release instead of a program the install removed.
  That repair never costs a commit:
  a service still landing a batch,
  a manager that stops answering,
  a stop it does not take,
  and a unit another command starts again inside the wait are each one line,
   the units are left as they are,
  and the commit lands through the service that is running.
  The one failure a commit outlives rather than mends is the program link:
   pointing it never ends a commit,
  but what the link still names decides whether that commit lands.
  A link that leads nowhere,
   such as a release folder a toolchain update removed,
  is pointed at this release's program before the first connection,
  so the manager starts this release and the commit lands on its first attempt (since `f2d1327193`).
  A program of this release (a link a build of this release left at another path) greets as this release and the commit
   lands;
  another release's program that will not step aside ends the commit with the message that names the link and the runtime
   directory that could not hold it;
  and a path that cannot be executed starts nothing,
  so the commit ends saying the service did not start.
  A service that an older program started under `cli-git@<instance>` keeps running from its own install folder
   and lands the commits that older programs send it;
  this release neither stops it nor removes the old units.

These names are not renamed,
because an older program or an interrupted run may still need them:
`--cli-git-keep-going`,
the Git configuration keys `hook.cli-git-lfs-pre-push.enabled` and `user.cli-git-test`,
the reference names under `refs/cli-git/` and `refs/worktree/cli-git-service/`,
the temporary file and folder prefixes that start with `.cli-git-` or `cli-git-`,
the index lock marker `cli-git-service`,
the conversion and migration journals,
the trash folder `.claude/cli-git-trash`,
and thread names.
The link folder `.cache/cli-git-bin` is `.cache/monochromatic-git-policy-cli-bin` from the release that carries the new name,
and the toolchain lock names it.

## What it does

The recordings run `monochromatic-git-policy-cli` as `git`,
the way [Install](#install) links it,
in a fresh repository at `~/Projects/example-repo`.
Before the first prompt,
each recording prepares that repository and makes its initial commit.

Both notes are edited and staged with `git add .`,
which the repository configuration allows by turning `add-explicit` off.
A commit without a pathspec is refused;
the same commit with `-- notes.txt` succeeds,
`git show --stat` lists only `notes.txt`,
and `git status --short` and `cat todo.txt` show `todo.txt` still staged.
`--no-only` commits the whole index instead.

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/git-policy/cli/asset/readme/commit-named-files.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/commit-named-files-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/commit-named-files-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/commit-named-files-still-light.svg">
<img src="asset/readme/commit-named-files-animated-light.svg" width="1024" height="662" alt="Terminal recording: after git add . stages both edited notes, a commit without a pathspec is refused, and the same commit with -- notes.txt commits only notes.txt while todo.txt stays staged.">
</picture>
</a>

The JSON line is the wrapper's finding on standard error,
and the refused commit is not made.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

With `linked-worktree-only` listed in `monochromatic-git-policy-cli.config.jsonc`,
`git restore notes.txt` is refused.
Following the refusal's advice,
`git diff -- notes.txt > backup.patch` saves the edit,
`git restore --no-enforce-worktree -- notes.txt` discards it,
and `git apply backup.patch` brings the edit back:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/git-policy/cli/asset/readme/refuse-discarding-edit.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-discarding-edit-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-discarding-edit-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-discarding-edit-still-light.svg">
<img src="asset/readme/refuse-discarding-edit-animated-light.svg" width="1024" height="816" alt="Terminal recording: git restore notes.txt is refused in the main worktree, git diff -- notes.txt &gt; backup.patch saves the edit, git restore --no-enforce-worktree -- notes.txt discards it, and git apply backup.patch brings the edit back.">
</picture>
</a>

Every Git command goes through the wrapper first.
Read-only commands,
and commands the wrapper has no rule for,
run the real Git unchanged.

- Rules before forwarding.
  `require-root` demands the repository top level as the working directory.
  `linked-worktree-only` keeps every command form that can discard uncommitted work out of the main worktree,
   and out of a linked worktree while it holds uncommitted work,
  except a `git checkout` that overwrites in a main worktree whose status lists nothing at all,
   which runs there (see "Discarding commands").
  `branch-worktree-only` sends branch creation through `git worktree add`,
   and allows a plain `git branch <name> <start-point>` that only gives a surviving name to a commit no branch,
  tag or remote-tracking branch reaches,
  while any spelling of the force option (`-f`,
  `--force`,
  their prefixes and clusters,
  and `--no-force`) stays refused.
  `add-explicit` refuses a `git add` whose pathspec selects every path of the repository or of the
   directory it runs in,
   however that pathspec is spelled (`git add .`,
  `git add *`,
  `git add .//`,
  `git add sub/..`),
   and says how many paths it selected.
  A `git add` that names its paths starts no process for this.
  `forced-push`,
  where listed,
  refuses a push that asks Git to force `main` on a remote,
   while a forced push to another branch,
  a deletion,
  a tag or a dry run passes.
  The rule does not look at deletions.
  `shallow-fetch` refuses a `git fetch` or `git pull` that would make a repository with linked worktrees shallow.
- Closing words in commit and merge messages.
  A commit or merge message in which one of GitHub's closing keywords
  (`close`,
  `closes`,
  `closed`,
  `fix`,
  `fixes`,
  `fixed`,
  `resolve`,
  `resolves`,
  `resolved`) stands before an issue reference prints one warning on standard error
  for each closing word found and the commit or merge goes through,
  wherever in the message it stands,
  a quotation included.
  GitHub's documentation names the three reference forms:
  `#N`,
  `OWNER/REPOSITORY#N`,
  and a GitHub issue or pull link;
  it allows uppercase and an optional colon,
  and it is silent on a keyword inside a code span,
  which the stricter reading also warns about.
  The warning names the word,
  the reference,
  that GitHub closes that issue when the commit reaches the default branch,
  and that `Refs #N` names it without closing it.
  It holds on the command line,
  in a file,
  in an editor,
  through the commit service,
  and for the merge commits the wrapper writes itself.
  Existing commits are never rewritten or read for this rule.
- Commits landed by a service.
  A `git commit` is prepared in a private index,
   the content policies check the exact bytes,
   and only then does the commit service of the worktree land it on the real index and branch by compare-and-swap.
  That private index is a copy of the real index,
  so the `git commit` built from it reads no file whose entry it copied;
   an intent-to-add entry copies as it is and carries no stat data to lose,
   and an assume-unchanged or skip-worktree entry sends the build to the preparation base instead
   (`SPEC.md`,
  "Explicit-path commit").
  A command that finds that copy gone when it goes on to read what it staged refuses the commit,
   names the file and says the commit was not made:
   `git write-tree` answers with the empty tree for an index that is gone,
   and the change list read from it would name every path of the base as deleted,
   so the commit would land as a deletion of the whole checkout and report success
   (`SPEC.md`,
  "Private preparation").
  Every read that builds what the commit lands asks at its own start,
   so a copy taken after an earlier question is still refused by the read it was asked for,
   whether the commit is built by the service or amends the branch's last commit.
  The service is started by the first command that needs it,
   which runs the release it belongs to,
   and the service inherits that command's environment;
   where this session has a service manager of its own the server gets a scope of its own from it,
   which is an improvement and never a condition,
   and on a machine where no service can be reached or started a commit stops with a plain message and changes nothing.
  When another commit lands first,
   the wrapper prepares its own commit again on top of the new state.
  The commit that concludes a merge,
   a cherry-pick or a revert is made again the same way on the branch as it is now,
   with the parents its state names,
   and an amend whose branch moved becomes a new commit on top of the branch,
  with the amended message and authorship,
   leaving the commit it named and the commit that moved the branch as they are,
  and a line says what it became
   (`SPEC.md`,
  "Retry after a moved branch").
  Concurrent commits from several worktrees or sessions therefore never overwrite each other,
   and none waits for another.
  The wrapper takes no lock of its own:
  a commit meets only Git's `index.lock`,
   which the service holds for the branch move and the index build only (a median of 5 ms in the measurement in `SPEC.md`).
  A commit the service was landing when it died is settled by the service from its journal when it starts again.
  A stale `index.lock` that a killed service left (its marker names a process that is gone) is removed by one reclaimer at a time,
   on every file system:
  reclaimers take their place in a chain of numbered claim files (`cli-reclaim-*`) beside the lock and check that
   the name still refers to the file they judged before they unlink,
  so no `flock` is involved.
  A killed reclaimer can leave inert claim files,
  which `SPEC.md` ("The claim chain") says how to remove.
  On a file system that supports neither a rename that does not replace nor a hard link (a FUSE server such as `s3fs-fuse`),
  the service takes `index.lock` the way Git does,
  by exclusive creation,
  and writes its marker into the file afterwards,
  so a commit lands there as it does with plain Git.
  A kill between the two steps leaves a lock without its marker,
  as plain Git leaves one:
  and it is judged like any other `index.lock` that holds no whole index and carries no marker (the removal described under this list's
  entry about locks that cannot be proven stale):
  a commit,
  a merge or a `git add` in the computer's first process and user namespaces that finds no living record naming it and
  no live Git using this index holding it removes it and goes on,
  and one it may not remove is waited for until the lock ceiling,
  where a commit is held and not withdrawn,
  and the words name the file and the command that removes it (`SPEC.md`,
  "Placement and its refusals").
  A killed service's lock with its whole marker is removed by the next landing only where a claim file can be placed;
  on such a file system the notice names the file to remove.
  A marker carries the machine ID of its host:
  a reboot of the same machine ends the holder,
  and a lock or claim of a service on another machine (a repository on a shared file system) is never taken for stale.
  Neither is a marker of an earlier release,
  which names no machine and is reclaimed by that release's own exclusion:
  such a lock,
  or a claim that cannot be judged,
  stays,
  the commit waits as for any held lock,
  and the notice names the file and gives `rm -- '<path>'` for a person who knows the service is gone.
  A stale lock that a service of an earlier release left is removed by hand once after the upgrade;
  every lock this release writes reads `cli-git-service v2 ...`,
  which an earlier release leaves alone.
  A lock that cannot be proven stale is never removed (a running Git's lock,
  or one held by a process of another PID namespace),
  with one exception the owner chose (2026-11-07,
  "Service removes it"):
  an `index.lock` that holds no whole index (empty,
  or content that is not a whole index) with no marker,
  no Git lock PID file naming a living process
  (one that names nobody does not keep the lock),
  no process that a complete scan of every readable process finds holding it open for writing,
  and no live Git that uses this very index is removed,
  and what met it goes on:
  the service that waits for it lands the commit,
  and a merge and a forwarded command that writes the index (`git merge`,
  `git add` and the rest) ask the same removal once,
  before they wait or start Git;
  a merge that finds the lock already gone goes on whoever removed it.
  Only a live Git that uses this very index keeps the lock:
  one whose nearest `.git` entry upwards from its working directory or path options resolves to this Git directory,
  or that holds the lock or a file directly in this Git directory open;
  a Git of a linked worktree does not,
  and neither does the commit service itself.
  A descriptor keeps a lock only when it was opened for writing:
  whoever makes a lock has it open for writing,
  a reader of the lock is no holder,
  and a descriptor record that cannot be read keeps nothing.
  The look for a live Git is bounded like the holder scan and compares paths outside this worktree by the text
  `/proc` reports,
  without walking them;
  a descriptor's link text and record are read through the bounded descriptor reader.
  A lock placed between the last look and the move is compared with the judged file after it is moved:
  another file is linked back whole when its name is free,
  and when a third Git's lock took the name meanwhile the moved lock stays at its set-aside path,
  so the third lock and nobody's index are written over.
  On a filesystem that refuses a rename that never replaces
  (`EINVAL`,
  `ENOSYS` or `EOPNOTSUPP`) the file is hard-linked to its set-aside name,
  checked again,
  and the old name is unlinked;
  a path that sets no file aside removes its empty set-aside folder.
  Identity comparisons include the birth time where the filesystem reports one,
  so a new file that reused a freed inode number is never moved or removed.
  A command that is already waiting does not ask again,
  because the proof reads every process's open files.
  The scan runs on Linux only,
  and its bound is `HOLDER_SCAN_TIME_BUDGET`;
  a scan that did not finish removes nothing.
  What cannot be read keeps nothing:
  a process whose descriptors the scan may not read is counted as unreadable in the proof and does not keep the lock,
  while a descriptor whose record names the lock and which the scan cannot identify still keeps it.
  The removed lock and any PID file that named nobody are set aside in the common Git directory's
  `monochromatic-git-policy-cli/discarded/<stamp>` folder as `index.lock-inode-<inode>`,
  and the removal is journaled with the lock's device,
  inode and size,
  and the person is told in the waiting notices,
  or by a forwarded command on its standard error.
  Limit:
  a process in another user namespace,
  or one the scan may not read,
  cannot be seen.
  A forwarded command removes such a lock only when it runs in the computer's first process namespace
  and its first user namespace.
  In a process namespace of its own it cannot list the processes outside,
  and from a user namespace of its own the kernel refuses it their open files,
  so in a sandbox or a container,
  and where it cannot read which namespaces it runs in,
  it leaves the lock.
  The service's removal for a commit does not ask this,
  so a service inside a container can remove a lock holding no whole index left by a Git outside it that wrote no PID file naming a living process.
  A lock with content is proof that its writer died when nobody has it open for writing:
  Git closes the lock's descriptor only after the last byte,
  so a cut file with no descriptor open is what a killed writer leaves.
  Whole index is judged from the lock file alone,
  in one linear pass and with bounded memory:
  its trailing hash of everything before it verifies (SHA-1,
  or SHA-256 after the repository's object format),
  or with `index.skipHash` its last hash-length bytes are all zero and its header,
  entry count,
  entries,
  extensions and trailer parse to the end.
  What cannot be judged (an unknown index version,
  a read error,
  or a split index the reader is not sure of) keeps the lock as before,
  and the waiting notice says why.
  A lock that is a whole index is left,
  because a native `git commit --all`,
  `--only` or with paths keeps `index.lock` with the whole index written into it through its editor,
  with no descriptor open and no PID file unless `core.lockfilePid` is on
  (measured with Git 2.56.0,
  `src/waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/service_index_unheld_removal.rs`);
  a lock whose content is not a whole index is removed on the same proof as an empty one,
  by the service and by a forwarded command that writes the index,
  and a lock that changed in size,
  time or inode between the two looks is kept.
- A record from another PID namespace that is older than two minutes (`FOREIGN_OWNER_PATIENCE`) is never taken over (the owner,
  2026-11-04:
  "Refuse and name it (Recommended)").
  The owner chose the two minutes (2026-11-10:
  "Two minutes (Recommended)"),
  which is twice the one minute a merge waits for another program's `index.lock`;
  the record's age is the whole hold of its owner,
  so a hold that runs longer is refused as this paragraph says instead of being waited for.
  A merge recovery,
  a conversion claim or a worktree add that finds one stops with an error that names the record file,
  its owner's process number and namespace,
  its age,
  that the owner may be a live command in another container,
  and the exact `rm -- '<path>'` to run when no monochromatic-git-policy-cli command and no Git that monochromatic-git-policy-cli left running is working
   on the repository in any container;
  it changes nothing.
  Commits are outside this and never fail on it.
- Merges that do not fail (the owner's rules of 2026-11-03:
  "Auto merging should never fail."
  and "Manual merge should never fail too.").
  Native Git's merge stashes first and dies when another process holds `index.lock`,
   changes the checkout before it moves the branch,
  and refuses every `git merge` that creates a commit
   while the index holds any staged change,
  even when the merge touches none of the staged files.
  The wrapper waits for the lock,
  lands the merge on a branch that moved meanwhile,
   and computes the merge from Git objects,
   commits it with the parents,
  message and signing native Git would use,
   and lets Git's own fast-forward update move the checkout to it.
  Every staged entry,
  unstaged edit and untracked file that the merge does not change stays byte for byte as it was.
  A merge that changes a path someone else has staged or modified is completed,
  and that work is carried across it (see "Carrying the person's own work").
  A merge that conflicts over that work,
  in the main checkout as over any checkout,
  is parked on a side ref when no resolution settles every one of it,
  and the command exits 1 with nothing in the branch,
  the index or a file changed;
  a linked worktree keeps Git's way,
  where a conflict stops and leaves its markers in the worktree (see "A merge in conflict is parked").
  Shapes the wrapper cannot make exact (`--squash`,
  `--no-commit`,
  `-s`,
  `-X`,
  several branches,
  an editor) run in native Git unchanged;
  see "Merging" for the full list.
- Package-manager state in a new worktree.
  After `git worktree add` has filled a worktree and copied its ignored files,
   the wrapper repairs that state at its new location:
   a clone of the source's external Cargo build directory followed by `cargo clean --package <member>` for each workspace member,
   and,
   where the wrapper can reach a commit service,
   one record that hands the two tools rewriting link layouts in place to that service:
   `pnpm install --offline --frozen-lockfile` for the copied `node_modules`
   and the toolchain install for toolchain launchers that still name another checkout's lock
   (`chromapm install --frozen-lockfile`) run there after the add returns.
  The pnpm install is offline first.
  Only when it fails because pnpm's offline metadata mirror lacks a package
  (`ERR_PNPM_NO_OFFLINE_META`),
  the wrapper runs `pnpm install --frozen-lockfile` once with the network and goes on;
  the frozen lockfile and pnpm's release-age and supply-chain checks still decide what is accepted.
  One line on standard error and the record's `note` field say the wrapper did and name the package.
  Any other failure of the offline install uses no network.
  When the online install fails too,
  the record's `lastFailure` names both failures,
  and the worktree's next command names the missing package and `pnpm --dir <worktree> install --frozen-lockfile`.
  Where no commit service can be reached,
   or a service answers the wake without claiming the record,
   the add runs those two tools itself,
   because a worktree whose copied links were never relinked holds the source's links for your next command there.
  Before it starts them,
  one line on standard error says the add is relinking the worktree itself,
  and the add returns only when they finish.
  A service that answers the wake must claim the record within the hand-over's wait to have taken it;
  a record the add claims instead is settled as `done` when its own run finishes.
  A repair never fails the add:
  when a tool is missing,
  offline data is incomplete or a lock disagrees,
   one line names the command to run (see "Repairing package-manager state in a new worktree").
- Hooks.
  monochromatic-git-policy-cli supports no external hook program:
  not a traditional hook (an executable script in `.git/hooks` or in a
   `core.hooksPath` directory) and not a hook configured with `hook.<name>.event` and `hook.<name>.command`.
  Every real Git the wrapper starts,
  forwarded commands and its own children alike,
  runs with `-c core.hooksPath=/dev/null/cli-git-no-hooks`,
  a directory that cannot exist,
  and `-c hook.<event>.enabled=false`
   for every hook event Git knows,
  after your global options and before the subcommand,
  so no `-c` of yours brings a hook back.
  One kind of start goes without them:
  a `git config` that only reports or changes configuration,
  because it must report what the repository configures,
  and the wrapper reads the repository's `core.hooksPath` that way for the commit warning and for `doctor`
   (`SPEC.md`,
  "External hooks").
  `git config --edit` starts an editor,
  and the Git that editor starts inherits the switches,
  so a Git edited in runs with hooks off too.
  The wrapper injects no hook of its own,
  so `pre-push` is switched off like every other event.
  A script that starts `/usr/bin/git` directly,
  outside any Git the wrapper started,
  still runs hooks.
  The wrapper runs no program that any configuration names:
  what a hook checked is a monochromatic-git-policy-cli policy under `policies`
   in `monochromatic-git-policy-cli.config.jsonc`,
  and there is no setting that brings a hook back.
  A `postCommit` key in `monochromatic-git-policy-cli.config.jsonc` is a configuration error that says so.
  A commit in a repository that configures hooks prints one non-blocking `configuration-warning` event
   (code `external-hooks-unsupported`) naming the keys,
  the events and the ways forward,
   and `git monochromatic-git-policy-cli doctor` lists the same hooks.
  A commit in a repository that sets `core.hooksPath` prints one such event too (code `traditional-hooks-unsupported`).
  The shims `git lfs install` writes are the expected case:
  see "Git LFS" for what replaces them.
- Git LFS.
  Every push the wrapper starts uploads the LFS objects it publishes pointers for,
  before any ref moves,
   in a repository whose own Git configuration (local,
  worktree or `-c`;
  not the global file) has a `filter.lfs.*` or `lfs.*` key.
  When the pushed commits add pointers the step is `git-lfs push`,
  which the wrapper runs itself as a child before it starts the push;
   the push carries no hook,
  the wrapper never starts itself and writes no shell text.
  The remote and refs come from the push's arguments (everything for `--all`,
  `--tags`,
  `--mirror` and glob refspecs;
  the branch Git would send for a bare push),
  and a failed upload stops the push before it starts.
  The wrapper,
  as the parent that ran the upload,
  prints the explanation.
  The wrapper first reads the pushed commits itself,
  with its in-process readers,
  and finds the pointer files they add
   (compared with each parent,
  so a pointer added and removed again inside the push still counts).
  A changed file is read only as far as a pointer can be long,
  under 1024 bytes,
  so a large file that is no pointer costs a few hundred bytes and starts no `git-lfs`.
  A push that adds no pointer starts no `git-lfs` and sends no request to the LFS server;
  a push that adds some runs `git-lfs push --object-id <remote> <oid>...` for exactly those objects.
  The remote's tracking refs say what the destination already has only while the destination itself says so:
  the wrapper asks it for its branch heads (`git ls-remote --heads <remote>`,
  through the same URL and rewrites the
   push resolves) and keeps each ref only where it reports the same branch at the same commit,
  so one ref the destination moved on or no longer has is dropped on its own
  instead of making the push read the whole history.
  Where `git-lfs` has to scan after all,
  a branch the destination no longer has leaves its scan bounded too,
  because `git-lfs` leaves that ref out itself;
  a branch standing at another commit there,
  or a destination naming none of the tracked branches,
  makes it scan the whole history (`--all`).
  A typed push pays no connection for that question when the manual-push policies run:
  their discovery confirms the pushed refs with one `git ls-remote --refs <url>`,
  which now lists every branch head too,
  and the upload reads that answer.
  A configuration that disables or escapes every manual-push policy runs no discovery,
  so its upload asks the destination itself.
  The commit service's own push runs no discovery,
  so its upload asks the destination itself,
  one connection more than `main` charged it.
  A question that cannot be answered,
  a push URL,
  a `pushInsteadOf` rewrite,
  a URL or path destination,
  a remote Git writes to more than one URL,
  a mirror push or an unconfigured remote makes the wrapper read the whole history of the pushed refs instead;
  a clone with no tracking refs for the remote asks nothing.
  `remote.<name>.mirror` is read through Git (`git config --type=bool --get`),
  never by a list of spellings kept here,
  so `2`,
  `-1` and `0x10` are the mirror Git performs and an unreadable value stops the push Git would stop.
  The commits to read are listed by Git (`git rev-list <tips> --not <confirmed tracking refs>`)
  when the destination's refs are confirmed,
  so Git's commit-graph finds the stops in one pass;
  the in-process walk remains for the other cases.
  Three seconds is not a fallback:
  a scan that runs past it says once,
  in plain words,
  how many seconds it has taken and how many commits it still looks at,
  and goes on to its end.
  A repository the readers decline,
  an object missing from the history or unreadable,
  or a walk past 100000 commits falls back to `git-lfs push <remote> <refs>`
   (with `--all` in the untrusted cases),
  which scans itself;
  the awaiting push runs the scan as a blocking-pool job,
  so it holds up no other task of the service's runtime;
  a clone whose `.git/lfs` lacks an old object then
   refuses the push with `git-lfs`'s words instead of publishing pointers nobody can fill.
  When `git-lfs push` fails,
  the wrapper does not run it again,
  whatever the cause.
  A server error (an HTTP 5xx answer other than 501,
  507 and 509,
  which `git-lfs` reports on a line starting `Fatal error: `) is outside our control,
  like a network that is down.
  That is pick 12 of `doc/planning/cli-git-shipped-limits-audit.md`,
  made by the coordinator under the owner's delegation
   and open to the owner's veto.
  The commit service's push retry plan (`CLI_GIT_PUSH_RETRY_SECONDS`,
  doubling to 600 seconds) tries the auto-push again by itself,
  and a push whose words name a connection refused or reset before any data moved waits at most 16 seconds
  on the connection's own short schedule instead of the 80 seconds the doubling schedule reached on 2026-12-18,
  and a typed `git push` ends at the first server error,
  with `git-lfs`'s own words,
  so that you push again.
  The wrapper reads the standard error of `git-lfs` through a private temporary file and relays it with the secrets
   of every URL replaced by `<credentials>`:
  the userinfo,
  every path segment of 20 characters or more or carrying a percent encoding or another punctuation mark
  (a shorter segment of letters,
  digits and `-`,
  `.`,
  `_` and `~` alone prints,
   which is what `lfs`,
  `objects`,
  `batch`,
  `Org` and `Repo.git` are),
  and every query and fragment value,
  with a key kept only while it is a plain label.
  The punctuation that ends a URL in a sentence stays after the mask.
  The owner's rule,
  quoted:
  "Never print or commit secrets".
  The same mask covers the wrapper's own diagnostic lines and the service's journal,
  and a token shorter than 20 characters with no percent sign reads as a label and is not hidden,
  which the owner accepted on 2026-11-24
  (`doc/decision/memory-settings-persist-and-lfs-url-mask-shows-short-segments.md`).
  It covers a typed `git push` (including the merge push of a lost race),
  the auto-push after a commit and its reconcile pushes.
  The typed push's upload is bounded like the auto-push's:
  a program that shows no sign of work for the push's stall window
   (`CLI_GIT_PUSH_DEADLINE_SECONDS`,
  30 seconds by default) is stopped,
  everything it started is ended,
  and the push
   says the upload "made no progress for N seconds and was stopped" instead of waiting for an answer that never comes;
  a program whose connection to the server is open is waited for while it works,
  and one that keeps it open for the connected window (150 seconds) while the connection carries fewer
   bytes than the minimum rate (`CLI_GIT_PUSH_MINIMUM_RATE_BYTES`,
  1024 bytes in that window,
  about 7 bytes per second) is stopped,
  with `git lfs push --all <remote>` and a smaller floor as its ways forward.
  A connection that only moves a byte now and then is what the floor exists for:
  it is judged as a connection that moved nothing (see "The least traffic that counts as progress" in the SPEC).
  The plan's own Git questions are bounded the same way,
  so a Git that never answers is stopped and named.
  Every push uploads with `GIT_ASKPASS` set to the empty string,
   `GIT_TERMINAL_PROMPT=0`,
   `SSH_ASKPASS` set to `false` and `SSH_ASKPASS_REQUIRE=force`,
  whether or not its process has a controlling terminal,
  so a login it does not have fails at once instead of opening a desktop password window for nobody to answer,
  and the refusal names the server,
   says the wrapper never lets a command ask for a credential,
   and says how to store a login in a credential helper (see "Git commands that may need a login").
  `--dry-run` pushes and the wrapper's own probes never upload.
  `--no-verify`,
  `GIT_LFS_SKIP_PUSH` and `-c hook.cli-git-lfs-pre-push.enabled=false` skip it.
  Without `git-lfs` in the folders the push searches the push stops before anything starts and the message names
   the program,
  every folder searched and where that list came from,
  then says to put the program on that list,
  install Git LFS,
  remove the LFS configuration or use `git push --no-verify`.
  The commit service keeps its usual retry schedule for such a refusal,
   and for an upload plan it cannot work out;
  the record it leaves names what was missing and where the push looked when the program is the cause,
   and says the push goes by itself at a later try once the program is found or the plan can be worked out,
  so no new commit is needed.
  A push the commit service runs searches the list the command that asked for it gave:
  the five values it needs (`PATH`,
  `GIT_EXEC_PATH`,
  `GIT_SSH`,
  `GIT_SSH_COMMAND`,
  `GIT_PROXY_COMMAND`) travel with the request and live only in the service's memory,
  never as a setting of a file,
  because two of them can hold a password
  (the one value that reaches a file is the folder list the message names when a program is missing);
  the service's own `PATH` is searched only when no list came (a service that restarted holds none),
  and the message then offers a push by hand once from a shell that holds the program,
  which searches that shell's own `PATH`.
  A push whose command chose `GIT_SSH`,
  `GIT_SSH_COMMAND` or `GIT_PROXY_COMMAND`,
  and whose settings a restart took away,
  stops instead of speaking another transport and prints the one command that pushes.
  The other three hooks `git lfs install` writes (`post-checkout`,
  `post-commit`,
  `post-merge`) only keep lockable files read-only,
  do nothing without the `lockable` attribute,
  and are not run.
  See the SPEC section "Git LFS upload before a push" for the evidence and the limits.
- Content policies.
  `final-newline`,
   `markdown/autofix`,
   `mono/forbidden-root-context`,
   `mono/dependent-version-bump`,
   `mono/changed-package-version-bump`,
   `mono/catalog-specifiers` and `security/forbidden-strings` check or rewrite what a commit contains.
  Two of them add content:
   a hand-raised workspace manifest makes `mono/dependent-version-bump` bump every dependent it reaches
   and put those manifests in the same commit,
   while a package absent from the first parent is never raised as a dependent
   and a merge whose version rises all match a side parent leaves the packages that parent brought alone,
   and an enabled `mono/changed-package-version-bump` raises a registry package whose shipped content changed
   in a commit or merge landing on `main` when its version is not higher than the first parent's,
   then the dependent rule raises the dependents in the same commit or merge.
  The worktree copies follow the committed bytes while they still hold what the bump was computed on.
  A dependent whose copy holds anything else is left out of the commit and named on standard error,
   so the commit lands and nobody's work is overwritten.
  The same content policies scan what a manual `git push` newly publishes,
   and a push from a bare repository runs them too:
   such a repository names no top of a working tree,
   so each pushed candidate is asked for its own pathname.
- After a landed commit.
  The wrapper checks the committed bytes again,
   then pushes the branch.
  A branch whose `branch.<name>.remote` and `branch.<name>.merge` name no upstream at all
   is pushed to its own name on the push remote and takes that remote branch as its upstream
   (a commit the push remote already holds under another name is not pushed,
  and nothing is said),
   unless a post-commit verdict stops it before the branch's tip:
  that push sends the commit below the refused one,
  and the upstream is set by the first push that can name the branch.
   The remote is the one Git's own order names (`branch.<name>.pushRemote`,
   `remote.pushDefault`,
   then `branch.<name>.remote`),
   and `origin` when they name none;
   a repository that holds no `origin` and names no remote is skipped silently,
   and `push.default=upstream` or `nothing` makes such a branch a skip instead,
   because those settings push a branch only to the branch it tracks.
  A branch with an upstream is pushed to it,
   and a branch whose upstream has another name is not pushed,
  as Git's own default refuses it:
   such a branch is usually a linked worktree branch created from `origin/main`,
  which Git gave `main` as its upstream but which is no branch of `main`.
   Nothing is pushed,
  the commit stays where it is,
   and the note names the branch,
  the branch it tracks,
   and the two commands a person can choose between:
  `git push <remote> HEAD:<tracked>` sends it to the branch it tracks,
   and `git push <remote> HEAD` sends it to a branch of its own name.
   A person who wants either for good sets `push.default` to `upstream` or to `current`,
  and `push.default=upstream` is the setting under which the wrapper does push a branch to a differently named upstream.
  The resident service pushes the branch its record names and never reads `HEAD`.
   It sends the branch only where a plain `git push` of that branch would send it,
   and the upstream it reads is the pair `branch.<name>.remote` and `branch.<name>.merge`,
   never the remote-tracking ref:
  a ref a fetch or a prune removed leaves the branch with the upstream its settings name,
  so it goes where a plain `git push` of it goes and never to a remote nobody named:
   a `remote.<name>.push` refspec is applied to the local refs the way Git applies it
   (an explicit refspec before a pattern,
  the first matching pattern,
  a negative refspec last),
   and `push.default` decides otherwise.
   Under `push.default=matching` the service runs the plain `git push <remote>` and lets Git match,
   so every local branch whose name exists on the remote is pushed,
  not only the recorded one,
   and a branch deleted on the remote is not recreated.
   One such push can be refused for a sibling branch while the recorded one arrived,
   so after a matching push that failed the service asks each URL that remote pushes to
   what the recorded branch's ref names there,
   and a branch every one of them holds at the commit it sent is reported as pushed:
   the sibling's refusal is no failure of that branch and does not delay it,
  and the service log names the refused sibling from Git's own line,
  since nothing else would.
   A push remote that is a URL rather than a name the repository holds
   (`branch.<name>.pushRemote` or `remote.pushDefault`) is asked as that URL,
   since `git remote get-url` answers nothing for one.
   It runs only while the recorded branch still names the commit the push read:
  a branch that moved sends nothing,
  says so once,
  and its retry plan tries it again.
   When Git refuses the setting or would push the branch nowhere
   (several `branch.<name>.merge` values under `simple` or `upstream`,
  `push.default=nothing`,
   a triangular `upstream`,
  two refspecs that send different branches to one destination,
   a refspec that names a ref that does not exist,
  a refspec that does not cover the branch),
   nothing is pushed and the note names the branch,
  the setting and the way forward.
  The same push is handed over after a `git merge`,
  a `git pull` that merges,
  a `git cherry-pick`,
  a `git revert` and a `git am`
   that succeeded,
  when the branch tip moved forward and the branch is now ahead of its upstream and not diverged from it,
   and when one of them moved forward a branch with no upstream at all,
   which is then pushed like a landed commit of such a branch.
  A merge saved or parked for later,
   or left by a killed command,
   is handed over by the command that finishes it,
   and the push is queued before the merge's record goes,
   so killing that command does not lose it.
  The check reads the branch,
  the upstream tracking ref and the commit parents from the files and starts no Git.
  A rebase is not handed over (a rebased branch would need a forced push),
  `git pull --rebase` and `pull.rebase` included,
   and neither is a diverged branch,
  a conflict,
  or a command that moved nothing.
   `--continue` of a stopped cherry-pick,
  revert,
  am or merge is the command that adds the commit,
  so it is handed over.
  Every decision,
   handed over or not,
   leaves a line with its reason in `monochromatic-git-policy-cli-push-trigger.jsonl` in the common Git directory
   (`"reason":"not-ahead"` and the like),
   so a push that did not happen can be explained from the file.
   A full file moves aside to the next free generation there too,
   and the generations are kept up to 32 MiB together like every other log.
   The file is shared by every worktree,
  so each line names its `worktree`,
  `gitDir` and `instance`,
   and the branch when it is known;
   a failed command's line carries the branch and the tip it was at before the command.
   `level` is `warn` for a step that could not decide or a hand-over that failed and `info` otherwise,
   and the secrets of a URL in `detail` are masked.
  When the remote refuses that push because its branch moved after the commit landed,
   the wrapper merges the remote tip into the branch tip from Git objects alone and pushes the merge without force,
   at most ten times.
  The merge's message names the branch whose tip is its first parent
  (`Merge origin/main into feature`),
  as `git merge` names the branch it is on,
   and it names the ref the merge is published to when that ref's name differs from the branch's.
  While the merge is computed and pushed,
  the local branch,
  the index,
  the worktree and untracked files are not read
   or changed,
  so another session's uncommitted files cannot block the push.
  Afterwards the local branch follows the published merge by a fast-forward when nothing can be lost:
   a worktree with uncommitted work follows too,
  as long as the move writes none of the files that work touches,
   and the report says the work was left as it is.
   Otherwise the branch stays behind and the report names the overlapping files.
  A conflict that the word-level second merge pass cannot resolve in every file is reported with the conflicting paths
   and publishes nothing;
  when it resolves every conflicted file,
  the merge is published and its commit message and the report
   list each part merged by word (see "Word-level second merge pass").
  An amended or rebased branch is not merged,
  and its rejection is shown as before.
  When a post-commit policy kept one of the branch's commits local,
   the push stops at the commit before the first of them:
  it publishes the newest commit that no such verdict forbids,
  which is the merge base of the blocked commits' parents,
   and it is never reconciled,
  because the merge a reconcile publishes is made above the local tip and would carry the blocked commit.
  The branch is then tried again by itself,
   so the push resumes once the blocked commit is off the branch's way out.
  Every command in that worktree says so in one line while it holds,
   naming the branch,
  the commit and the words of its verdict,
   and the line goes once the commit is off the branch's way out or Git already holds it in the branch's remote.
  The refusal is read from the held record as well when its own verdict record could not be written,
   because the verdict goes into that record first,
   so a commit your gate refused still stops the push.
  A person's own `git push` is unchanged and still sends the branch whole,
   and a commit whose command died before its check ran holds nothing back:
  it has no verdict,
   so the next push of the branch carries it.
  The line such a record prints says exactly that:
  it says the record pushes nothing,
  that the next automatic push of the branch carries the commit if it is not published yet,
  and that a push the person makes sends it the same way.
  A record that names no command prints the same shape of line,
  whether an earlier release wrote it or a batch wrote it before recording a command,
  so no line ever claims a commit stays local while nothing stops a push of its branch.
  When Git delivered a push but was refused the update of the branch's remote-tracking reference,
  because another Git held that reference's lock,
  the wrapper writes the reference itself once the push is over,
  with the reflog message `update by push`,
  the same bounded retries and the value it read,
  so a write never replaces another writer's value.
  The write names the reference's full name:
  `git update-ref origin/main <commit>` is accepted and changes nothing
  (measured with Git 2.56.0),
  so a write from the name a branch's upstream is reported as would leave the reference behind.
  A lock that refuses the write through every retry is not cleared,
  because nothing may clear another Git's lock without a proof that its holder is gone:
  the push then says that it delivered the commit and that the reference names an older commit until a push or a fetch writes it.
  The line about a commit that is not published yet reads the same reference,
  so it never claims a publication state:
  a reference that lags a remote Git already holds changes nothing about what the line says.
   A commit whose check is still running holds the push back the same way a refusal does,
  because that check may refuse it:
  the push stops before it,
   the line says it waits for those checks,
  and the push resumes by itself when they answer.
   A command a program reads its output from settles the held records and prints no line,
  so an approved push never waits for a command only a person would type.
  A failed push never fails the commit,
   and no configuration key turns the push off.
  Automatic maintenance,
   as native Git runs it after a commit,
   runs after each landing as work of the commit service,
  so a commit returns before it.
- A manual push that lost a race.
  When another session pushes to the same branch between your commit and your `git push`,
   Git rejects the push as non-fast-forward.
  The wrapper runs a plain push of one branch as a child process with your terminal,
   so Git's own output is unchanged.
  When that push fails and the remote branch has commits yours lacks,
   the wrapper merges them in from Git objects alone and pushes the merge by running itself,
   so every push policy reads the integrated result,
   at most ten times.
  A conflict is reported with the conflicting paths and publishes nothing,
  after the same second pass.
  The branch the push updated follows the published merge when this worktree has it checked out at the pushed tip
   and no uncommitted change is on a path the merge writes;
   any other branch stays where it is,
  and the report says so,
   naming the command that brings it to the merge from a checkout of that branch.
  Forced,
  deleting,
  mirroring,
  tag,
  `--all`,
  `--set-upstream`,
  `--porcelain` and `--dry-run` pushes,
   and pushes of a `+refspec`,
  are never integrated,
   and a failure that is not a divergence (authentication,
  offline,
  a refusing hook) keeps Git's own report.
- A typed push that another push overtook.
  Your commit's own auto-push publishes the branch while your `git push` is on its way,
   so Git can refuse the push for an expectation it alone outran
   (`remote: error: cannot lock ref ...: is at <commit> but expected <commit>`).
  When the remote is then seen to hold everything your push asked for,
   the push ends with status 0 and one line saying that nothing is left to push,
   below Git's own words.
  This covers several branches,
   another remote,
   tags and forced pushes.
  A push that records an upstream (`--set-upstream`,
   `push.autoSetupRemote`) runs once more so that Git records it.
  Git's refusal and status stand when the remote lacks anything the push asked for,
   for `--porcelain` and `--dry-run`,
   for a push that asks about submodules,
   sends push options or signs,
   and for a push that records an upstream and also forces or removes something.
- Linked worktrees.
  When a Git command creates a linked worktree,
   the wrapper copies the ignored state of the source worktree into it without any lock:
  the destination comes from the command line,
  the copy is a transaction of its own whose journal and stage claim name the process that owns them,
  and a copy a dead process left is recovered by the next command run in the worktree the copy fills,
  because staging that state costs what the source's ignored tree costs and a command in another worktree gains nothing
  from it;
  such a command names the worktree whose files are missing instead,
  while a registration of this repository still names that worktree:
  a worktree that is gone and that nothing registers has no command left to run in it,
  so no line speaks of a copy it was owed,
  and one command names a worktree once,
  however many of its records it reads.
  A destination,
  source or stage whose path holds bytes that are not text is named in every record by those bytes,
  so recovery fills and reaps exactly that directory and no other,
  and a record written by an earlier release is still read.
  A claim is released only once its stage folder is gone or a pending journal names that folder,
  so a kill inside a release leaves the folder's records and the claim for the next command
  rather than a claim whose records went first;
  the next command then keeps that folder and names the entry a person put in it.
  A stage a killed `git worktree add` left beside its destination is removed by the next command
  that runs the recovery,
  with one line saying what went,
  when the record written beside the stage's claim names the object still standing at that name
  and the folder holds nothing that record cannot account for;
  a stage nothing proves is named,
  left whole,
  and keeps its claim,
  with the reason it was kept,
  so a folder holding something you added there is never removed.
  Concurrent adds in one repository never wait for one another,
  and each worktree receives exactly its own copy.
  A copy settles itself against the source:
  a file the source removed meanwhile has nothing to copy and leaves the stage,
  a file that changed is copied again twice at most,
   and a file that keeps changing stays untouched in its source,
  is not installed,
  and is named on one line.
  A file that cannot be copied at all fails the copy with its own path in the message.
  A record of that copy that a crash left empty or cut short is not a reason to stop a command:
  the command that meets it moves it aside into the journal root's `unreadable` folder,
  never over another record and never deleting one,
  writes a stage claim again where the records beside it name the stage folder so the copies that settle it still run,
  and goes on,
  with one line naming what may stand on disk because of it.
  Nothing you made is removed on the strength of a record that cannot be read.
  A worktree whose own ignored-state copy is still running is no source:
  a second add run from it creates its worktree,
  writes one line saying that the worktree received no ignored state and why,
  and names the commands that have the copy made once the first add has finished.
  `git worktree add -h` and `git worktree add --help` print Git's usage without a copy warning.
  A lock reason or a destination spelled `--help` still belongs to a real add.
  The wrapper reads the destination of every form Git's option parser accepts (abbreviated long options resolved as Git
   resolves them,
  bundled short options,
  `--git-dir` and `--work-tree`,
  a destination below directories Git creates);
   a form Git rejects keeps Git's own error,
  and a form the wrapper cannot read is made by Git alone with one line on
   standard error saying the worktree received no copy.
  `git worktree add` with one path,
  at most one commit-ish and any option of Git's own list but `--no-checkout` and `--orphan`,
  which leave nothing to clone,
  is served by the first rung of a ladder that applies and otherwise falls to the next;
  when the add succeeds without being a snapshot because of a cause the person can change,
  one line on standard error (unless `--quiet`) and one journal entry say why,
  in plain words,
  and what makes the next add quick (each step leaves a line in the diagnostic log,
  `MONOCHROMATIC_VERBOSE=true`):
  An add that is not served is plain Git's checkout followed by a copy of the ignored files,
  build folders included,
  and unless `--quiet` it first says why,
  how much will be copied and which form is cloned.
  On a checkout that is the mount of the ZFS dataset named `monochromatic-git-checkout`,
  an add at `.claude/worktrees/<name>` takes a different route before any rung:
  the slot is registered in Git first and locked with one sentence computed from the add's random nonce,
  the checkout is snapshotted and cloned with `mountpoint=legacy`,
  the clone is mounted at the slot,
  its copied index and tracked files are compared with a frozen capture taken
  before the snapshot,
  the capture carrying a SHA-256 of every path its index stat data cannot vouch
  for and every path written in the index's own millisecond tick,
  the clone is reset to the commit you asked for through the same restore the snapshot rung uses,
  with the index the fill owns under a private name,
  the copied Git administration is exchanged with the saved pointer in one `renameat2(RENAME_EXCHANGE)`,
  and the result is checked before the record says the worktree is usable.
  A main checkout with uncommitted edits is served like a clean one:
  a tracked file or link it deleted,
  alone or with its whole folder,
  or swapped for the other of the two,
  stands in the new worktree as the commit has it.
  A tracked path whose folder stands as a link or as a file refuses the add when the capture is taken,
  and the refusal says the same command can be run again once the folder is back.
  So is one whose `index.lock` another command holds:
  Git writes a whole new index into the lock and renames it over `index`,
  so the copied index is whole,
  the copied lock goes with the copied Git administration into the trash,
  and the restore's proof decides the finished tree;
  the add waits for no holder.
  An add whose commit is not the checkout's `HEAD` is served the same way:
  the new worktree holds what Git's own checkout of that commit holds,
  plus the ignored files the snapshot carried.
  A large file (Git LFS) the clone already holds as that checkout would write it is left alone
  rather than written again through the filter,
  and every doubt about it (another filter command,
  a fetch filter,
  `GIT_LFS_SKIP_SMUDGE`,
  a pointer text in place of the content,
  a changed file) sends the path to Git
  (the SPEC's ZFS add section lists the conditions).
  A run whose environment sets `GIT_LFS_SKIP_SMUDGE` therefore leaves none:
  every large file goes to Git,
  which writes the pointer text that setting asks for.
  When the frozen proof refuses because the main checkout changed between its capture and its snapshot,
  the add settles only the clone and origin snapshot it made and recorded,
  resets the record at the same slot,
  and takes a new capture,
  snapshot,
  clone and proof once more,
  trying the proof twice in all.
  Only a proof refusal retries;
  a full pool,
  a refused mount or a source the route declines keeps its answer.
  The person sees each attempt,
  its reason and which route finishes the worktree.
  Each settle prepares the wrapper's staging folder and takes its claim before its unmount request,
  through the same protocol a removal uses,
  and cleans that folder and claim after it;
  the handler unmounts the clone at its slot;
  nobody waits while the refused clone is read.
  When the written space and the pool cannot say at once that nobody wrote into it,
  the add sets the clone aside,
  takes a new snapshot and a new clone under another dataset name (`<slot>-<12 hexadecimal digits>`),
  and goes on.
  The add's binding keeps naming that set-aside clone until the worktree stands or a removal drops it,
  so a rerun or a removal recognises the clone as already set aside.
  The commit service looks through a set-aside clone once the worktree stands,
  one at a time at low priority:
  it destroys a clone that holds only what the add made it with and that clone's origin snapshot together,
  and keeps a clone that holds anything else with its origin snapshot.
  A clone the service cannot compare is tried a few times,
  then left as it is for `git monochromatic-git-policy-cli doctor`,
  which also names a set-aside folder whose record cannot be read.
  A kept clone is named in one short line by a `git worktree` command,
  or a command in that worktree,
  and `git monochromatic-git-policy-cli doctor` says why it is kept,
  how to read it and how to remove it.
  Each settle enters its timing step before it scans for a holder or digests the tree,
  so a long digest is named rather than standing between two steps.
  When the clone is mounted and answers the record's GUID,
  the add first reads this account's own tasks' `/proc/<pid>/task/<tid>/mountinfo`;
  a mount of the exact clone dataset in another mount namespace of this account
  that does not follow the host's unmount (a mount with neither `shared:` nor `master:`)
  answers that the clone is held before the add asks the handler for an unmount.
  A process of another account is skipped by that read,
  and its holder still reaches the handler's root scan and refusal.
  If both attempts are refused,
  the add settles the second clone and snapshot and finishes the same slot with Git's own checkout,
  copies the ignored files of the main checkout into the worktree through the same stage route an ordinary add uses,
  before its records go,
  under the main checkout's leave-out rule,
  repairs its package-manager state as after a clone,
  and its last line names that route,
  the last refusal,
  what the worktree has,
  naming `node_modules` only when the worktree has it,
  what still comes,
  and what to do at that name,
  including a new name such as `<slot>-2` for a later ZFS clone.
  Git writes the worktree's index at the end of its checkout,
  so a second add that finds the index there,
  files in the slot and no standing `index.lock` removes only the add's records
  and never runs the checkout again over a person's edits,
  staged state,
  commit or untracked file.
  A slot with no finished checkout that holds files beside its `.git` pointer is finished without overwriting:
  a dead `index.lock` goes on the package's proof that no live Git holds it,
  a live one is refused unchanged,
  the index is written from the commit without touching files,
  and only the missing tracked files are created,
  so every standing file stays byte for byte and one line says how many were already there and that `git status`
  shows those that differ;
  a folder holding only the pointer is completed by Git's own checkout.
  When a program holds the copy as the add is about to throw it away
  (a working folder or an open file in it,
  a mount of it in another mount namespace,
  or anything else the pool calls busy),
  the add says that it waits and asks again for as long as a removal does,
  so a holder that leaves costs the add only that time.
  A holder that stays is not ended,
  its mount is left alone and nothing is destroyed:
  the clone stays,
  or is mounted at its slot again,
  and the add finishes the worktree from it with Git's own checkout,
  checking the same tree,
  keeping the clone and its snapshot as the worktree's own,
  and naming the holder and the route in one line;
  the next ordinary removal takes the clone later.
  A copy that counts more written space after a wait is not destroyed,
  and goes the same way.
  A kill during either settle leaves a marker the next add at the same name finishes,
  including the marker at `next=fill` of a kept clone's fill.
  A next add that names the branch a stopped add made continues that add's record,
  where the record holds a new-branch request for that same branch name.
  A refused settle leaves the slot for the next add or `git worktree remove`.
  A mounted settling binding is served by the removal,
  which takes the clone,
  its snapshots and its records,
  and the refusal names both.
  Once the clone was set aside,
  the add's binding no longer names a clone of that slot:
  the next add finishes the interrupted checkout without clone work,
  keeps a person's work when the registration already has its index with files beside its pointer and no standing
  `index.lock`,
  finishes a slot holding files without overwriting them,
  and a `git worktree remove` without `--force` is refused,
  changes nothing and names the add again and `--force`.
  A `git worktree remove --force` drops the binding and lets Git remove the half-filled slot,
  while the set-aside copy and its records stay for the commit service.
  A kill at any step leaves the claim,
  the slot and the registration,
  and the next add at the slot resumes from the phase the record names.
  Until the add has ended,
  a Git command typed in the new folder does not run,
  except the add or removal of that slot and `git worktree list`:
  one line says what state of the add it met.
  While a running `git worktree add` holds the slot's claim,
  the line says the worktree is still being made,
  by which process and since when,
  and it is ready when `git worktree add` has ended with 0
  (`git rev-parse HEAD` answering is no sign of that).
  When the add was cut off and the commit service holds the claim to settle it,
  the line says that the commit service is settling it,
  and what a person can do meanwhile:
  wait for it to finish,
  type the same `git worktree add` again,
  or remove the slot from the main checkout,
  each typed from there,
  which makes the try let go at its next level of folders or group of objects.
  In the folder a failed add left with nobody holding it,
  the line names `git worktree add` to finish it,
  and for a registered slot also `git worktree remove` to remove it,
  typed from the main checkout.
  A settling add names only the add again,
  which finishes its settle.
  Commands the add itself or the commit service starts run as usual.
  A filled clone whose mount is gone is not treated as the bare folder below its slot:
  a Git command typed in its folder first checks whether the bare folder holds entries besides `.git`;
  if it does,
  the command looks at the mount again before refusing;
  a mount that landed meanwhile answers as usual,
  and otherwise it refuses in one line naming those files,
  saying none is lost,
  and naming `git monochromatic-git-policy-cli cancel-worktree-removal -- <slot>`,
  which moves them aside whole and mounts the clone.
  Otherwise it takes the slot's claim as a removal does and reads its binding record again;
  if the record is gone or names another clone,
  it says in one line that the worktree was removed while the command waited,
  asks root for nothing and leaves no record.
  When the record still names the clone,
  it looks at the mount once the claim is held,
  takes a plan that witnessed nothing out of effect first,
  asks for the mount back under a fresh nonce,
  waits for that request's receipt within a bound so root's refusal returns at once with its step and reason,
  and runs in the mounted worktree after entering it from the command's start folder.
  A command finding another command's claim writes no request:
  it goes on once the clone is mounted,
  whoever's request it was,
  takes the claim and asks for itself once the holder ends,
  refuses in one line naming that other command and the standing destruction plan
  when a plan names the clone and the same holder holds the claim at two looks one second apart,
  and names what it waits for after a few seconds.
  A command that finds the clone already mounted compares the device its working folder stands on with the mount,
  one stat only when its folder lies in the slot,
  and enters the mounted folder when a shell still stands in the bare underlay below it;
  `-C <slot>` from outside and an ordinary checkout cost and change nothing.
  The commit service and its detached helpers follow the same rule before writing a worktree:
  saved-merge install,
  fast-forward worktree update,
  relink and prewarm jobs,
  landing index and worktree update,
  and owed-index settle and stat refresh.
  While the clone is unmounted they leave the work whole and pending,
  name it in the service journal,
  and go on in a later round once the mount is back,
  with no unbounded wait and no other worktree held up.
  When a live removal holds the slot,
  or the mount does not come back within the bound,
  the command fails with one line that says the worktree is not mounted,
  that no file is lost,
  and what to type;
  `git worktree list`,
  `git worktree remove`,
  the add or removal of that slot,
  `doctor` and `cancel-worktree-removal` keep their own routes.
  An unfinished add whose clone already stands costs the commands of other worktrees one record read:
  they take no claim,
  open no folder of it and wait for no settle.
  The first such command asks the commit service to settle it;
  the service makes one try after its upkeep.
  Only a `git worktree` command (`list`,
  `add`,
  `remove`,
  `prune` and the rest) prints anything about it there,
  and every other command says nothing.
  A `git worktree` command may say that the service was asked,
  and says once how a settle ended.
  An add the service cannot settle stays,
  and each later `git worktree` command names it in one short line:
  the slot,
  the `git worktree remove --force` command that removes it,
  and that `git monochromatic-git-policy-cli doctor` names the reason.
  `doctor` prints the whole reason,
  also on a machine where it can read no pool,
  and a command inside that worktree prints it too.
  It is tried again only after its records,
  its clone's mount or the installed release changed,
  after a person undid the one difference that kept its tree (noticed after the next commit),
  or when a person asks with an add or a removal at that path.
  A removal a person types does not wait behind a try,
  and neither does an add typed again:
  the add or the removal asks the try to let go,
  the try stops within one level of folders of a walk or one group of objects it asks the pool about,
  and the add or the removal takes the slot when it has.
  Before the try gives the slot back after unmounting its clone it writes `cloned` in the record,
  so the add resumes from the phase the record names.
  A try that was asked to let go is forgotten wherever in its proof the word reached it,
  and stops there rather than starting a comparison.
  A repeated add that mounts a record whose fill marker is this add's proves the tree
  and keeps it when a person changed it,
  instead of cleaning or resetting it.
  A command that stands inside the unfinished worktree,
  or names it with `-C`,
  `--git-dir` or `--work-tree`,
  still settles it before Git runs.
  A record a tried add left at `snapshotted` without a clone GUID is finished by a retry settle:
  it clears the clone fields,
  destroys the origin snapshot,
  returns the record to `registered` and removes the add's records.
  A new origin snapshot clears an origin inventory of another snapshot GUID or creation transaction group,
  and a standing registration is removed by rollback only when its live inode and birth match the record.
  The pool's absence of an object is decided by its error number (`ENOENT`),
  never by words of an error message.
  A typed removal whose settle rolls the add back prints that the add was removed and ends successfully without starting Git;
  when the rollback fails,
  its line is printed and the removal goes on to Git as before.
  A settle,
  by the service or by such a command,
  takes the slot's claim and re-reads the binding under it,
  so a completed add or a removed record between scan and claim is left alone;
  when the record reached the mounted phase and the fill prepared the exchange,
  or the exchange already ran,
  it finishes the exchange,
  verifies the worktree and marks the record filled;
  before that it rolls the add back,
  checking the live clone's GUID,
  creation transaction group and origin snapshot against the record,
  unmounting the clone when it stands at the slot only while its proof accepts the tree,
  destroying the clone and its origin snapshot by the identities the record carries,
  clearing the lock,
  the registration and the empty underlay,
  and removing the add's records.
  A changed clone,
  a missing,
  damaged or different proof record,
  and a person's edit in the mounted tree keep the tree,
  clone,
  snapshot and records.
  A normal add records no digest of the tree.
  At mount it writes `<slot>.fill-tree` naming the origin snapshot.
  After leave-outs it writes `<slot>.left-out-changes` naming the trash and its manifest hash.
  A later add can follow the kept leave-out list an earlier add wrote at `<slot>.leave-out-list.<guid>.<txg>` beside the slot's binding record.
  The list records the folders the earlier full walk left out and the walk's duration,
  keyed by the origin snapshot's GUID and creation transaction group.
  An add follows the newest matching list while the time spent asking the pool about changed objects stays under a quarter of that walk time.
  Asking needs the `diff` permission on the checkout dataset's snapshots,
  granted with `zfs allow -d -u <account> diff <dataset>`.
  Without it the add walks every folder,
  adds one timing note,
  and `doctor` reports the missing permission as a hint with the same command.
  After restore it writes `<slot>.restore-changes` naming removed paths and written paths with the stat data Git recorded.
  Right after a clone is made,
  before anybody can mount it,
  the add syncs the pool and writes what the clone counts as written since the origin snapshot to `<slot>.clone-written`
  (it need not be zero:
  [why a fresh copy counts as written to](doc/why-a-fresh-copy-counts-as-written-to.md)).
  A retry,
  a fallback,
  the rollback of a killed add and the settle of a clone whose worktree is gone first unmount the clone,
  sync and read that value again.
  The same value means nobody wrote:
  the clone is destroyed at once,
  with no watch on its folders and no second clone.
  ZFS raises the value on its own as well:
  mounting a clone frees the files that were removed while a program held them open at the snapshot
  ([why a fresh copy counts as written to](doc/why-a-fresh-copy-counts-as-written-to.md)).
  So a higher value asks a second question:
  whether the change time of anything in the clone is as new as the clone.
  Where the account may,
  the pool is asked for the objects it rewrote since the origin snapshot,
  and only those are read,
  once while the clone is mounted and once after its unmount.
  That needs root,
  or the `diff` permission on the clone container's descendants,
  where the clones are,
  which no step of the add requires and `doctor` does not ask for:
  `zfs allow -d -u <account> diff <clone container dataset>`.
  Without it a refused add sets the clone aside,
  and the rollback of a killed add walks the mounted clone on several threads,
  which takes tens of seconds for a checkout of two million entries.
  The walk puts a write watch on each folder before it reads that folder.
  The clone is destroyed with no second clone when nothing is that new,
  by the pool's second answer or by the walk's watch holding nothing after the unmount.
  Anything else goes to the proof that follows,
  and the add's timing record names the reason as `zfsCompareReason`:
  a changed entry with its path,
  a read that fails,
  a clone with no such record (made by an older release,
  or killed before the record was written),
  a computer restarted or its clock set back since the clone was made.
  A clone another mount namespace holds is handled as before.
  A clone whose mount a killed add asked for is mounted first,
  so the root handler cannot mount it behind the destroy.
  Snapshots taken of either clone of an add since it was made (by a timer,
  as sanoid does every hour) are destroyed with it,
  once it is proven the add's own,
  because the pool answers busy to the destroy of a clone that has one.
  When a second clone that a comparison left of the add will not go,
  Git's own checkout finishes a refused add,
  and the commit service removes that clone and the origin snapshot later.
  A second clone the root handler has not yet answered about is not one that will not go:
  the add then ends,
  says so,
  and keeps what it made,
  and running it again finishes it as a ZFS clone.
  Before the add's origin snapshot is destroyed,
  a second clone that a killed comparison left of it is removed,
  also when the add's own clone is already gone.
  On a pool that records access times (`atime=on`),
  the frozen proof's own reads write into the clone,
  which moves no change time,
  so a retry after such a proof asks about the change times.
  An unmounted clone that reaches the proof is mounted at its slot first,
  always;
  a slot folder holding anything other than an empty folder or the one expected `.git` pointer is refused by both the add and the root handler's sweep,
  naming the folder,
  a bounded escaped list of its entries and the ways forward,
  and nothing is mounted,
  overwritten or removed;
  mounting replays the dataset's intent log,
  whose blocks written space does not count and a destroy would discard,
  and a mount the handler cannot make keeps the tree and says how to go on.
  Before rolling back a mounted clone the wrapper syncs the clone's file system and then the pool,
  and reads the space written since the origin snapshot.
  Before either proof it arms a write watch on every folder of the clone and keeps it through the unmount.
  Zero written space proves nobody wrote,
  and any other result compares the clone with a fresh clone of the same origin snapshot.
  After the unmount and before the clone is destroyed it reads the watch:
  a write,
  creation,
  deletion,
  move or metadata change after the watch was armed keeps the tree,
  mounts the clone again at its slot,
  and names the changed path or the reason,
  while reads and access-time updates are not changes and the unmount's own events are ignored.
  When this add has no mount record at `<slot>.fill-tree` (missing or another add's nonce),
  the proof uses `record.origin_snapshot` from the binding and makes that comparison directly,
  even when written space would answer zero;
  a damaged mount record or one naming another snapshot keeps the tree as before.
  It accepts only differences the add's records explain:
  a directory moved into the manifest's trash at the path its identity matches,
  a removed path the restore record names,
  or a written path whose stat data matches the restore record.
  A missing,
  unreadable,
  damaged or other add's change record explains nothing,
  and so does a record of an older format.
  An older add with its whole-tree digest record is still checked by that digest as before.
  A failed sync or space read goes on to the comparison with the fresh copy,
  because the shortcut only saves work and the comparison is the proof.
  A failed fresh clone,
  a comparison that cannot be made,
  a changed clone,
  an unexplained difference and a person's edit keep the tree,
  clone,
  snapshot and records.
  The fresh clone is mounted through the root handler at a private slot under the worktrees folder,
  and removed after the comparison or on failure;
  before its mount the recovery refuses a private slot folder holding any entry beside its own pointer,
  writes the pointer whole or not at all,
  completes an empty or partial pointer an earlier killed write left,
  and removes its own abandoned staging file;
  before its unmount is requested the recovery makes its staging claim and folder and writes its destruction plan under the clone's GUID with the request's nonce,
  and keeps the plan until the handler answers and the clone is destroyed;
  after the answer the recovery cleans its staging claim and after the destroy it removes the plan,
  then the compare-clone record;
  a handler-served unmount ends the slot's identity record before the recovery removes the private slot folder by its held identity,
  only when it holds nothing but the pointer written for it;
  a recovery killed at any point between the compare-clone record and the handler's answer leaves its `<slot>.compare-clone` record,
  the plan or the claim for the next recovery of that slot to remove its clone first,
  and that recovery clears the plan,
  the claim,
  the slot folder and the record itself;
  the next command also clears those leftovers before the kept-path shortcut or zero-written-space answer,
  and a cleanup that fails while the trees differ or the tree is kept is named in the same sentence.
  A comparison that refuses records the one path and its facts in `<slot>.kept-tree`:
  while that path still holds those facts the next command keeps the tree without a sync,
  a clone or a walk,
  clears any leftover comparison clone first,
  and the record never removes anything.
  A second mount reply for the same attempt refuses another origin snapshot,
  so it cannot adopt a new draft as the initial state.
  Missing evidence or a changed file stops the retry before it writes.
  A prepared exchange can finish publishing the pointer.
  It compares the index by staged entries,
  modes,
  flags and extensions other than rebuildable caches.
  It compares unrecognized index formats byte for byte.
  A whole-tree digest record of an earlier release records each file's length,
  mode,
  modification time and change time,
  so writing the old bytes back after an in-place edit still differs;
  moving out an added file restores the tree,
  and after an edit a person saves the work elsewhere and removes the worktree with `git worktree remove --force -- <slot>`.
  One line on standard error says which ending happened.
  A command started inside such a slot is settled before Git runs there,
  and refuses when the slot still holds a copied administration after its record is missing or unreadable;
  a command that meets a live claim neither waits nor runs Git against the copy.
  `doctor` reports a slot whose `.git` is a directory,
  the clone's copied administration,
  as a registration finding and names the repair.
  Any unmount the handler serves ends the slot's record after the unmount,
  whether a removal or the account asked for it,
  because root cannot tell the two apart;
  the account gains nothing a fresh name would not give it,
  since root reaches the folder only through the walk that follows no link and crosses no mount.
  The end runs after the answer to the request and still under the slot's claim,
  so a slow drive cannot make the waiting command give up on an unmount that is done,
  and only once the live slot folder is the one the record names,
  so a name used,
  removed and used again is a ZFS clone again.
  The compare that refuses a folder put in place of the recorded one holds while the record stands,
  from the first observation that publishes it to the unmount that ends it;
  after the record has ended,
  a replacement folder at that name is recorded on first observation and root mounts there inside the checkout.
  A removal killed between the unmount and the end of the record leaves the record standing,
  and that one name gets an ordinary checkout until a later removal that root serves ends it;
  a removal run again after such a kill answers from the unmount the handler finished at the slot
  and ends the record.
  A record whose folder is gone without such an unmount,
  including one an earlier release left,
  still keeps the slot off the clone route:
  an add to that vacant name uses ordinary Git if no binding,
  destruction plan or clone dataset remains,
  and a folder put in the place of the recorded one is refused.
  This ordinary add keeps Git's own lock and checkout options.
  For a ZFS clone use a fresh folder name such as `topic-2`.
  Use lowercase ASCII letters and digits with hyphens only inside the name.
  The handler reserves room for `@ready`,
  leaving 249 bytes for the full dataset name including the parent and slash.
  The Git branch name is independent of the folder name.
  A name such as `releaseT2` can use ordinary Git when the folder is vacant and no binding,
  removal plan or dataset stands in the way.
  An older interrupted add at such a name needs
  [a separate check](../../../doc/troubleshooting/git-zfs-worktree-name-accepted-by-the-client-and-refused-at-mount.md).
  See [the two cases of a locked add](../../../doc/troubleshooting/git-zfs-first-mount-and-repeated-worktree-name.md).
  A main checkout holding an untracked Git repository of its own,
  which the restore's `git clean --force -d` keeps,
  or a directory where its index records a file,
  which the restore cannot unlink,
  takes the ordinary ladder instead of this route,
  because this release has no way to clean up after a restore that fails at a slot;
  that decline ends when plan step 16's settle lands.
  Every other source the route cannot copy stops the add before it writes anything.
  `SPEC.md`,
  "The add that registers a ZFS clone before it fills the slot",
  states every step,
  what each kill leaves,
  and what this release does not do yet.
  Before that route writes anything it runs one check as your own account,
  not as root:
  the wrapper forks a small child that gives itself a user namespace and a private mount namespace,
  mounts a temporary filesystem under your session's runtime directory,
  and exercises the same walk and attach calls the route will use,
  then throws it all away.
  It never touches ZFS,
  your key,
  or `/dev/zfs`,
  so it cannot speak for the root-run attach.
  On a machine that refuses it a user namespace,
  the capabilities inside one,
  or a mount the setup makes
  (Ubuntu 24.04's default AppArmor profile is one such machine),
  it prints one line naming the call and the error,
  and the names and values of the three kernel settings that decide it,
  and your add goes ahead as usual:
  a skipped check is not a failed one.
  Any other failure prints
  `managed add refused: the account companion's ... failed: ...; this slot takes the reflink or ordinary Git route.`
  and that add takes the same reflink or Git route every other add takes,
  with nothing removed and nothing bound.
  The check usually answers in a few milliseconds
  (`doc/planning/cli-git-zfs-account-companion-cost.md`),
  and your add waits for it however long it takes:
  a busy computer makes it late,
  and a late answer is no reason to give up the clone.
  A wait of more than a few seconds prints a line saying so,
  which names the check's process;
  a check that ends without answering is noticed at once and refused.
  To stop waiting,
  end the command,
  which ends the check too.
  1. A btrfs snapshot of the worktree the command is run from (the main checkout included) when it is a clean subvolume
     on the destination's filesystem.
     Real Git runs with `--no-checkout`,
     the snapshot is made beside the destination,
     gets the new worktree's `.git` pointer and the source's index with refreshed stat fields,
     has the difference between the source's tree and the new `HEAD` applied by `git read-tree -m -u`,
     has the paths the conversion fence below leaves to Git written by one `git checkout-index --force -u`,
     and is swapped into place with `RENAME_EXCHANGE`.
     The conversion fence decides this rung too,
     before the snapshot and before its stage name is claimed:
     the index the snapshot installs holds the paths Git must write with no stat data,
     so no path is recorded clean before Git's own write records the bytes it checked out,
     and a fence that cannot read its inputs,
     or its decline rule,
     ends the rung and Git's own checkout completes the worktree.
     The size read starts before the source check on this rung,
     on a thread of its own,
     and is joined at the fence under a ceiling,
     so the check and the attribute read hide most of it;
     only that join waits.
     Every early read carries `GIT_NO_LAZY_FETCH=1`,
     so a partial clone fetches nothing,
     whatever route the promisor remote's flags arrive by;
     the global `--no-lazy-fetch` is not used,
     because an older Git refuses it before reading anything and would send a plain source to Git's whole checkout.
     The variable is honoured from the May 2024 maintenance releases
     (`v2.39.4`,
     `v2.40.2`,
     `v2.41.1`,
     `v2.42.2`,
     `v2.43.4`,
     `v2.44.1`;
     the commit `7b70e9efb`),
     by `v2.45.0` and later
     (which set `fetch_if_missing = 0`,
     and from `v2.45.1` also read the variable in `promisor-remote.c`),
     and by Ubuntu 24.04's `2.43.0-1ubuntu7.1` and later.
     The maintenance releases and Ubuntu's package refuse the lazy fetch and the read exits 128,
     so the rung declines to Git's checkout;
     `v2.45.0` and later never attempt it,
     so an unavailable size prints `BAD` and the run exits 0,
     and only that path goes to Git's writing.
     A Git older than the fix that does not carry it ignores the variable and can fetch a missing blob,
     which is the recorded limit of this read there.
     The read's answer is used only when it listed the commit the check proved,
     and when no path needs a size it is not used at all;
     either case ends the read where the fence decides,
     and the fence reads the proved commit itself when it needs sizes.
     A snapshot copies everything anyway,
     so this rung is the only one where the read needed moving:
     rung 2 keeps it beside its copies.
     An add that ends before that join states the read as `fenceSizesBesideTheCheck` work when it has answered,
     and as started and not joined when it has not,
     and it never waits;
     a read an add will not use is ended at the refusal or the decline,
     a read abandoned before its child was published has that child ended the moment it is published,
     and the thread and child end with the process.
     A refused-at-once add pays about a millisecond of a child;
     a declined add runs the read in the background beside `git check-attr`,
     and the abandon hands the answered map to a thread of its own to free,
     so the free is off the adding thread (its take step measures 0.002 ms) and the parse stays on the read's thread,
     where `main` had it.
     The integration pass's twelve-round shapes of 2026-11-23,
     position-balanced on Git 2.56.1 in a btrfs guest with an identical-binary control,
     give a median ratio of an add's whole time
     (this build to `main`,
     then the twin to this build):
     a served loose add 0.962 (0.928 to 1.001),
     packed 0.985 (0.955 to 0.995);
     a dirty loose one 1.007 (0.914 to 1.026),
     packed 0.982 (0.940 to 1.042);
     a declined loose one 0.989 (0.910 to 1.083),
     packed 1.017 (0.959 to 1.067);
     the twins 0.981 to 1.022.
     No add's total is resolved slower;
     the rounds,
     the twin's spread and the rows are in `doc/planning/cli-git-fence-size-read-beside-source-check.md`,
     "The parse on the adding thread,
     tested again".
     The snapshot shares every data block with its source and carries the source's whole ignored state
     (`node_modules` included),
     so the ignored-state copy is skipped for it,
     and the add says in its place,
     also under `--quiet`:
     `monochromatic-git-policy-cli: copied the ignored files of "<source>" into 1 new worktree with a snapshot of it.`
     A main checkout with uncommitted changes (staged,
     edited,
     deleted,
     renamed,
     mode-changed or untracked files) is snapshotted too:
     in the new worktree only,
     `git read-tree --reset -u` and `git clean --force -d` make it equal to what
     `git worktree add` makes from a clean checkout,
     the result is proven before the worktree is handed over,
     and the changes stay in the main checkout,
     which is never written.
     The status that lists those changes writes no index and leaves Git's own untracked cache as the repository
     configures it;
     a stale cache can hide an untracked `.gitattributes` file from its names,
     and the restore's proof then refuses the snapshot and loses nothing.
     It names every untracked file itself except below a wholly untracked folder,
     which it names alone;
     those folders are searched for `.gitattributes` without following links,
     and Git's attributes listing runs only where one stands or the search cannot tell.
     Ignored paths of the source that the new commit does not ignore are carried through the clean and the reset,
     and the proof accepts them:
     the same name,
     a file below a carried directory,
     or a whole directory Git collapsed into one name whose every path below it is carried.
     One path the restore did not carry refuses the rung.
     A failed proof falls to Git's own checkout and says why.
     A main checkout whose `index.lock` another command holds is snapshotted and restored the same way:
     Git writes a whole new index into the lock and renames it over `index`,
     so the copied index is whole,
     the copied lock goes with the copied Git administration into the trash,
     and the restore's proof decides;
     the add waits for no holder.
     A merge or other operation in progress,
     a skip-worktree or assume-unchanged entry,
     a submodule
     and a changed `.gitattributes` file still send the add the slow way,
     and so does a dirty linked worktree.
     Every add takes its own snapshot on its own path,
     which is the btrfs call that forces a transaction commit of the whole filesystem
     (5,413.0 ms at the median on this volume,
     and the owner allows an add 60 s).
     An earlier release installed a copy its commit service had made ahead of the add
     and then named every ignored entry that changed after that copy;
     the owner answered a request to keep that with "Fresh snapshot every add" (2026-11-11),
     measured at 5.4 s at the median and 26 s at worst in the fixture that asked him,
     so nothing is taken from that pool now and the pool receives nothing from an add.
     A source with uncommitted changes takes the same snapshot:
     its snapshot carries its own index,
     which is one instant with its files.
     The ignored files the new worktree carries are the source's as of that snapshot,
     which is what "the moment of the add" means:
     a file you write into an ignored directory between the snapshot and the swap is not in the new worktree,
     and the source keeps it.
  2. Clones (`FICLONE`) of every tracked file the source's proof settles,
     with the index the rung builds from the tree of the source's `HEAD`,
     while Git writes the paths a change or the conversion fence reaches,
     on btrfs,
     XFS with reflink,
     overlayfs and ZFS.
     A clone crosses subvolumes of one btrfs filesystem and nothing else,
     and on ZFS it stays inside one dataset,
     which the wrapper proves from the dataset name the mount table reports and the device of that name's mount,
     reading no ZFS ioctl:
     a slot a mounted clone already occupies,
     a mounted clone used as the source of a slot in the checkout's dataset,
     and any slot on another dataset than the source get Git's own checkout instead.
     A source with uncommitted changes is cloned the same way:
     every tracked path its proof settles is a clone,
     and only the paths a change or a conversion rule reaches are Git's.
     Three provisional limit rules send an add to Git's own checkout instead:
     a source with changes whose clones would copy fewer than 762,000,000 bytes on ZFS
     (and on a filesystem nobody measured),
     a source with more changed tracked files than a quarter of its tracked paths on ZFS,
     and than a hundredth of them,
     and more than 500,
     on every other filesystem,
     and a source with no tracked change whose mean tracked file is under its filesystem's measured edge,
     which is 8,001 bytes on ZFS and 26,001 on every other filesystem.
     Every one of them is judged by the ratio to the checkout a declined add runs,
     which is Git with the wrapper's own `-c checkout.workers=0`,
     and the ratio to plain Git is reported beside it
     (`doc/planning/cli-git-clone-rung-limits-judged-by-the-declined-adds-checkout-measured.md`,
     and the project's answer of 2026-12-02,
     `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
     "The run a clone limit is judged against").
     The whole-tree sum counts the bytes the fence would carry and leaves out every path an attribute rule hands to Git,
     so a `filter=lfs` path's own bytes are not in it.
     A source whose only difference is an untracked file,
     or whose recorded times are stale with no change in `git status`,
     takes the mean rule and not the whole-tree one.
     The whole-tree limit was measured on ZFS,
     and the changed-file cut applies on every filesystem.
     btrfs has no whole-tree rule,
     because the guest round that measured the dirty shapes there found the clone no slower than Git's own
     checkout on every one (0.41,
     0.55,
     0.73,
     0.54 and 0.24 of it,
     `doc/planning/cli-git-clone-rung-dirty-shapes-on-btrfs-measured.md`),
     so a btrfs source with changes is cloned whatever its size.
     These are the four answers of `doc/decision/cli-git-clone-rung-four-answers-after-the-alpha-45-release-pass.md`.
     btrfs has no mean rule:
     a clean btrfs source clones as `main` does,
     whatever its files average.
     All are pinned in `src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_rung_limits.rs` with the measurements they rest on,
     and the measurement of 2026-12-02 against the declined add's own checkout moved the mean edge and the cut
     on every filesystem but ZFS,
     where the round measured up to an eighth of the tree's paths changed and the quarter it keeps is the value that
     stood before,
     with the span between them unmeasured,
     and left the whole-tree size where it was,
     and all are open to the project's veto,
     and the edge an unmeasured filesystem takes is itself open to the project's veto.
     It shares disk,
     and it is measured:
     on this host (2026-11-19) an add of 24,313 tracked files through this rung took 0.51 to
     1.57 times as long as Git's own checkout through the same wrapper,
     median 0.69 over twenty-three interleaved rounds in five runs,
     once the source's data had been written out,
     the slowest round being a first round on a cold fixture;
     with the clones on one thread it took 1.76 to 2.23 times as long,
     its five rounds measured against the same build of `main` through the same wrapper,
     where `doc/planning/cli-git-btrfs-worktree.md` measured a
     prototype of this rung at parity on btrfs (median 2.1 s against 2.1 s to 2.4 s),
     a different arm in a different comparison.
     A source whose data was written moments before the add can wait once for the pool to write it out
     (while the pool's `zfs_bclone_wait_dirty` is 1,
     its default),
     by up to the pool's transaction timeout.
     A ZFS destination whose pool has block cloning off (`zfs_bclone_enabled` reads 0) is declined before the proof,
     because every clone into that dataset would be refused.
     Two costs of this rung on ZFS are waived in `doc/decision/cli-git-zfs-clone-rung-dirty-source-waiver.md`
     until the partial-clone proposal that record names lands or is rejected:
     a source with uncommitted changes pays the proof and ends in Git's own checkout,
     about 0.2 s more than on `main` (1.16 times at the median over 24,383 files),
     and a clean add of a tree of many small files is slower than on `main`,
     because cloning a small file costs more than Git's write of it
     (1.33 times at 10,001 files of about 2.6 KB,
     1.18 times at about 8.8 KB,
     parity at about 26 KB,
     and 0.64 times on this repository's own tree).
     The conversion fence decides which of those paths the clones may carry
     (GitHub issue 6323:
     a clone keeps the source's bytes where Git's checkout would convert line endings or `ident`),
     so that no path is ever recorded clean while its bytes are not Git's own checkout's.
     A path is carried only where Git's checkout of its blob is the blob itself and the source's file is proven to hold
     that blob,
     from Git's own attribute rules (`text`,
     the legacy `crlf`,
     `eol`,
     `filter`,
     `ident`,
     `working-tree-encoding`),
     `core.autocrlf` and `core.eol`,
     read in `convert.c`'s order;
     every other path is written by Git,
     through one `git checkout-index --force -u`.
     A path the fence carries is taken as its blob's bytes when its file is stat-clean and the size its index records
     is the blob's size,
     which one `git ls-tree -r -l` reads.
     One case is beyond that proof:
     a file an earlier conversion left the same length
     (a clean filter that masked a token at its own length,
     a case-folding rule removed after the add) is carried while Git's own checkout writes the stored blob,
     and Git's own `git status` reports that source clean as well,
     because neither the stat data nor a size comparison reads the bytes.
     Hashing each carried file against its blob would see it and costs a read of every byte the rung copies,
     which is most of what the copies save;
     the limit is the project's answer "Document the limit"
     (`doc/decision/cli-git-clone-rung-four-answers-after-the-alpha-45-release-pass.md`,
     "A file an earlier conversion left the same length (D4)").
     The attributes are read and the decline decided before the copies,
     the rest of the fence (`git ls-tree` and the decision) runs while the clones copy,
     and the index is written under a name of its own until that write is done,
     so a process killed in between leaves no index in the worktree at all,
     which the next command reports as an add that is possibly incomplete and follows with the commands that finish it,
     and it removes the index's waiting name and the lock a killed Git left beside it.
     An add is compared with the source's index before the add's record is claimed and before the first copy:
     the tree read is the one `git worktree add` checks out,
     the local branch a commit-ish names when the add neither creates a branch nor detaches,
     and the branch its destination is named after when it names no commit at all,
     which one `git for-each-ref` answers,
     so the read is one `git diff-tree --name-only` of that branch or commit,
     and an add whose tree changes a path the attributes convert,
     or a tracked link the copies make again,
     is skipped there,
     so it is Git's own checkout and those reads;
     an add whose rung hands Git no path at all pays no read.
     A path only the size proof hands to Git is not in that answer and can still end the rung at the tree difference,
     and Git's own checkout then completes the worktree against that waiting index,
     so the worktree equals Git's and nothing the clones copied stays behind.
     A source whose attributes convert more than a quarter of its tracked paths,
     and more than a thousand of them,
     is declined before anything is copied,
     and the line on standard error is the fence's own count and rule in place of
     `the add ended after it had read the source (<reason>), so Git's own checkout wrote the worktree.`
  3. Git's own checkout,
     then the ignored-state copy.
  The `git read-tree` of a rung and the fallback `git reset --hard` are Git steps the wrapper starts itself,
     and each has a ceiling of its class (`LADDER_READ_TREE_CEILING`,
     `LADDER_CHECKOUT_CEILING` in `src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`):
     a smudge filter,
     a Git LFS process or a filesystem that never answers must not hold the add.
     The person's own command has no ceiling.
     Such a step keeps the process group and the terminal the wrapper has,
     which is what a Git the person starts themselves keeps,
     so a conversion filter that reads `/dev/tty` runs in the foreground and `Ctrl-C` reaches Git as usual.
     When the ceiling is reached the wrapper sends `SIGKILL` to Git and nothing else,
     which is what killing a Git the person started also leaves behind:
     the filters and helpers Git started are not signalled and may still run,
     the add returns,
     and the line says that Git ended (or that it has not exited,
     when it cannot be collected inside `STOP_GRACE`),
     that a helper may still be running,
     and that a caller reading the command's standard error to its end waits for that helper,
     because a parent cannot close a child's inherited stream.
  A source is clean when no operation is in progress,
     its index equals the tree of its `HEAD`,
     every tracked file has the size,
     times and inode its index entry recorded,
     and Git lists no untracked file that it does not ignore.
  Rungs 1 and 2 are declined for a sparse checkout,
     a worktree-specific configuration,
     a submodule,
     `.gitattributes` files that differ between the source and the new `HEAD`;
     rung 1 from a linked worktree is also declined while a nested linked worktree is
   an ordinary directory (`git monochromatic-git-policy-cli migrate-to-subvolume` or `git monochromatic-git-policy-cli convert-worktree-to-subvolume` makes them
   subvolumes).
     A snapshot of the main checkout does not decline for one:
     it sets those worktrees,
     other checkouts,
     caches
   and run records aside in a trash directory under `.claude/`,
     and the add hands that trash to the commit service and returns without waiting for it.
   A directory set aside whole is swept for those containers first,
     in the folders that hold worktrees:
     the source's own worktree folders and the same folders inside a copied worktree,
     one worktree down as well,
     a nested worktree and another checkout among them,
   so nothing of another command's reaches the trash through that route either;
     the sweep does not list every `target` and `node_modules` of a copied worktree,
     reads no file and follows no link,
     and a folder it cannot look inside
   stops the leave-out with that path named instead of counting as one with nothing to sweep.
   Another command's stage container is not put in that trash at all:
     it is removed before the worktree is installed,
     so those bytes never reach a worktree,
     not even an ignored trash directory
     (a container of 20,000 one-kilobyte files takes about half a second to remove on this host,
     against a tenth of a millisecond to rename).
   A standing trash cannot be staged,
     whatever the target commit ignores:
     before the leave-out asks Git whether the trash place is ignored,
     the wrapper adds `/.claude/cli-git-trash/` to the repository's common `info/exclude`,
     which no commit writes.
     Measured with Git 2.56.0:
     a linked worktree reads that file and never its own worktree's,
     `git add --all` stages nothing of a trash standing there,
     and a target commit that ignores nothing under `.claude/`,
     or that tries to re-include the trash parent,
     does not change that.
     A directory of that name outside the trash parent is no trash and is never touched.
     When that file cannot be read or written the question falls back to the rules the repository has,
     and a `false` answer removes the directories in the foreground instead.
   The record the hand-over writes names the new worktree,
     the common directory it is read from,
     the trash and the identities of everything moved into it,
     and it sits under the common directory,
     so one repository's service empties one worktree's trashes one at a time and different worktrees' side by side;
     the claim the drain takes is the lease every other kind of work already uses,
     so no lock is added.
   A ZFS clone's trash is marked kept in its manifest,
     because its set-aside directories and the copied Git administration the clone's exchange moved there
     share blocks with the source snapshot and removing any of them frees no space.
     The service removes nothing of the add's trash:
     it leaves the trash directory,
     its manifest,
     the copied Git administration and the directories the add set aside until the worktree is removed,
     and a kill between the add's writes leaves the same manifest and copies to prove the resume.
     A copied worktree set aside whole carries its own ignored files into that same trash,
     because setting it aside is one rename of the directory;
     in a kept trash they stay there until the worktree is removed,
     which is the meant lifetime,
     and they reach no commit because the trash parent is excluded.
     The manifest records that copy apart from the set-aside entries,
     and counts apart any leading entries moved out of an earlier add's trash the source carried,
     which the service still empties so the next add does not inherit them.
     A trash made by a btrfs snapshot or by copying is emptied as before,
     and removing a worktree takes a kept trash with it even when the service is not running.
     Each removal runs at I/O priority class `idle`,
     the lowest Linux offers,
     on the thread that removes,
     and the class is put back as that thread finishes;
     nothing carries the putting-back to another thread.
   Unless `--quiet` is given the add prints one line saying how many directories were set aside,
     which worktree they were left out of,
     and that the commit service empties them after the command returns.
     A wake that fails is a warning
   that names the worktree,
     the trash and the record,
     which still empties it when the repository's service next runs,
     and never the add's failure:
     the worktree is whole either way.
     A path that is not valid UTF-8 cannot be named by a record,
   so the hand-over writes none and says so,
     and only the person removes that trash.
   A work item of kind `trash` that an earlier release wrote is emptied by the same handler with the same checks,
     so a repository that ran one keeps its promise,
   and a trash an earlier add left in the source is moved into this add's trash and covered by its record.
   A trash the service's round does not reach in the thirty seconds it gives its upkeep and removals together is not
   dropped:
   its record goes back to pending,
   the service writes one line naming it and the time the round spent,
   and the round that follows (five seconds later) claims it again
   (`HOUSEKEEPING_OF_ONE_ROUND`,
   `src/the_background_commit_helper/landing_commits/housekeeping_of_one_round.rs`).
   A trash the service cannot empty is reported by the service with its reason and its record settles as failed;
     every later command run in that worktree,
     unless its output is read by a program,
     then names each directory in `.claude/cli-git-trash` that no pending or claimed record accounts for,
     with its path,
     and deletes nothing.
   A kept trash whose inherited entries are gone is ordinary state of the worktree and is not named or recorded again.
   It does decline when a registered nested worktree holds a file the main checkout tracks.
     A copy of the ignored state leaves the trash parent out of its source as well,
     so no copied worktree carries another command's trash.
     Another process that
   replaces or relinks directories of the new worktree while this runs is a risk the person accepts by using the
   command:
     only the cheap checks (no followed links,
     identities compared on opening) guard against it.
     The installation proves the directory it fills is still the worktree the copy was made for before every batch of
   entries it writes,
     so a removal of that worktree that lands between two of them stops the copy there instead of writing entries into
     a directory that stands at the path afterwards;
     a copy that stops this way rolls nothing back,
     because the names it would remove were made in the directory that is gone.
     The Cargo prewarm's filling proves the directory its record names is still a registration of the repository
   before it makes any directory there and again before every workspace it fills,
     and settles as skipped when it is not,
     so a worktree a removal took between the queue and the drain does not get its folder put back.
     The filling also holds its worktree's turn while it runs,
     and the service's removal items and landed sweeps take the same turn,
     so a service removal and a filling of one worktree do not overlap,
     a filling folder is not made in a removed worktree,
     and a filling's marker or open file does not keep a landed worktree.
     A removal run by another process still only meets the next registration proof.
  Unless `--quiet` is given the snapshot also prints one line of its own saying the worktree was made as a snapshot of the
   main checkout and that nested worktrees,
     caches,
     run records and the stage containers of other commands were left out.
  The line reads like `monochromatic-git-policy-cli: this worktree was not made as a snapshot, so it took longer, because the main checkout has
   uncommitted changes in 2 paths (for example notes.md). Commit or stash them, and the next add is a snapshot that
   takes seconds.` It tells uncommitted changes,
     a running Git command,
     an unfinished operation,
     an index that cannot yet vouch for its files (`git status` once fixes it),
     a source that is no subvolume,
     and a snapshot that started and failed;
   `journalctl --identifier=monochromatic-git-policy-cli` finds the same entry afterwards,
     with the fields `CLI_GIT_WORKTREE`,
   `CLI_GIT_SLOW_CAUSE` and `CLI_GIT_SLOW_DETAIL`.
     On a filesystem that is not btrfs it says nothing.
  A rung that declines before it copies anything says which checkout wrote the worktree instead of saying the add
   took longer:
     its line starts with `monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because ` and names
   the input and the numbers the limit was decided on.
  Each of the three clone limits has its own sentence after that lead,
   and every one of them says a copy of the tracked files would have been slower than Git writing them,
   so a person reading it knows the add succeeded and knows why nothing was copied:
    the whole-tree limit says `copying the tracked files of <source> would have been slower than Git writing them:
   they come to <n> bytes, and a copy needs <limit> bytes or more to be quicker (an edge measured on ZFS)`;
    the mean-file limit says the same with `they average <mean> bytes a file, and a copy needs <edge> bytes a file or
   more to be quicker (an edge measured on ZFS)`,
     and names the filesystem whose measurement the edge is,
   which is `XFS with reflink` for every source that is not on ZFS;
    and the changed-path cut says `<changed> of its <tracked> tracked files have changes, and a copy needs no more
   than <cut> of them changed to be quicker`.
  Such an add exits 0 and its worktree is whole:
   it stands at the source's commit,
   Git's own status there is empty,
   and the source registers it.
   A person reads them as an account of what happened and never as a failure,
   and no word of them is a step of the wrapper's own ladder.
  The ladder does not read `--force`,
     `--no-checkout`,
     `-B`,
     `--orphan`,
     `--track`,
   any `-c` option,
     or `--no-worktree-copy`:
     Git makes such a worktree alone,
   as an ordinary directory,
     and `--no-worktree-copy` skips the ignored-state copy with it.
     An add run from such a worktree says it is not a subvolume and names
   `git monochromatic-git-policy-cli convert-worktree-to-subvolume`.
  Every worktree the ladder makes on btrfs is a subvolume,
     whatever rung served it,
     so rung 1 needs no migration after the first one.
  Git's `post-checkout` hook runs on no rung,
     because every real Git start of the wrapper switches hooks off.
  `git worktree remove <directory>` whose force Git counts as zero or one
   (the plain spelling,
     `--no-force`,
     a prefix such as `--forc`,
     or combinations whose count is zero or one);
   it destroys an unlocked subvolume worktree with one
   ioctl and deletes its administrative directory when the mount has `user_subvol_rm_allowed`
   (the doctor prints the commands that set it);
   in every other case,
   a second force among them,
   Git removes it.
  Every removal,
     whether this wrapper destroys the tree or hands it to Git,
   names each ignored entry it is about to delete in `monochromatic-git-policy-cli-worktree-deletions.jsonl`
   under the common Git directory before anything of the worktree goes.
   A whole ignored directory is one entry,
   and one holding a repository of its own adds one line per branch with the reference and the object it names.
   A line written for a removal handed to Git is evidence of intent before deletion:
   it stays when Git refuses the worktree or deletes nothing,
   and it does not claim the command finished.
   A failed write never blocks the removal.
  The line the removal prints for a destroyed subvolume says where the destroy ran:
     one that was handed to the commit service names the delete still to come,
     and one the command made itself,
     because another command took the hand-over first,
     says every file is gone now and that nothing waits for the service.
  A subvolume or a mount point below the worktree's root that this wrapper did not make is removed around:
     the wrapper removes every other entry of the worktree,
     leaves the volume and the directories that lead to it exactly as they stand,
     deletes the administrative directory so Git forgets the worktree,
     prints what was left and what frees the path,
     and exits 0,
     because the worktree is gone from Git's records.
     A nested worktree of this repository that stands inside it stays with its registration,
     its branch and its files.
  A removal without `--force` whose tree holds such a volume is never handed to Git,
     whose own removal would delete what is mounted at a mount point;
     when Git would also refuse what is untracked or modified there,
     the wrapper refuses with its own report,
     which names the volumes and words the way on by what the tree in front of it is,
     and `--force` removes everything around a volume and still leaves it.
     A tree whose only trouble is entries missing from it is the shape a removal left:
     the wrapper writes a record of the worktree,
     its registration and its path before it deletes the first entry,
     and the same unforced command reads it and finishes the removal,
     so a command killed in that pass costs the person one more run of what they typed.
     The record is written over the one an earlier attempt left,
     so the same command run again after a kill writes it again rather than warning that the pass is unrecorded;
     a landed removal whose volume had gone by the time its pass ended says so,
     and never that its own deletions freed the space the snapshot held.
     Without such a record the report says what the command itself did,
     names `--force`,
     and says that moving a volume out cannot finish a tree whose tracked entries are gone.
     A removal reports success only for a folder that is gone.
     A program of this wrapper writes into a new worktree after its add returned,
     and a write whose own directories are made again puts the folder back at the name a destroy or Git's own walk
     freed,
     so the removal looks at that name once more through the descriptor of the directory that holds it.
     What stands there goes only when every name in it is one a record of the wrapper says one of its own writers writes
     at the top of that worktree,
     and it goes with the same walk the trash uses:
     the copy's journal names the ignored roots it copies and every path it created,
     and a filling's record names each build directory it fills.
     Every other folder stays,
     and the command answers with one line instead of success,
     in the status a removal that left something ends in,
     so the name is never read as free:
     the line names the folder,
     what it holds,
     what put it there as far as a record of the wrapper can say,
     and the command that takes it once you are sure it holds nothing of yours.
     A relink's record names the tools it runs and no path,
     so a folder such a writer leaves is kept and reported rather than taken:
     where the wrapper cannot tell,
     it keeps.
     The name the look acts on is the name of the worktree Git removed and never a folder of another spelling:
     the plan of a removal names only a directory the repository registers,
     because under `core.ignorecase` Git's own suffix match picks a worktree whose registered path differs from the typed
     name only by case,
     while the wrapper compares the bytes.
     That look belongs to a removal that promised a folder that is gone,
     which is the destroy and Git's own walk;
     a removal that went around a volume someone else put inside the worktree answered with that volume's own report,
     so the folder standing there is what its own report said,
     and no second line calls it a writer the wrapper cannot name.
     A worktree whose stat fields prove nothing yet,
     because its files and its index were written in the same whole second just after the add,
     is proven by its files instead:
     the wrapper reads the entries its stat data cannot vouch for and the removal goes around the volume,
     so adding a worktree,
     putting a snapshot in it and removing it at once is the documented way and not a refusal.
     A tree that proof also cannot settle is refused in words that say Git reports no change in the worktree at all,
     give the reason,
     and name `--force`.
  A later `git worktree add` at that path meets a directory that is not empty:
     Git's own line says only that it exists,
     and the wrapper adds one line naming each volume a removal left and what frees the path.
  The words are the same ones the automatic removal prints,
     and an automatic removal is recorded in
   `<common Git directory>/monochromatic-git-policy-cli/left-in-place-notices`,
     which the next wrapper command of any worktree of that repository shows once,
     because a merge's own output is easily missed and the path it names is still taken.
  A forced removal is served without the cleanliness proof,
     because Git's own `--force` removal deletes a worktree that holds changes whatever it holds
     (`builtin/worktree.c`:
     `if (!force) check_clean_worktree(wt, av[0])`),
     and it words its own line on standard error because nothing was checked first.
  A second force,
     which is what Git needs for a locked worktree,
     stays Git's own.
  It does so only for a worktree that the repository you run it in registered and that Git would pick for the name you typed
   (Git matches the name against the last components of every registered path before it resolves the path);
     an empty name,
   another repository's worktree,
   a name written with a separator after it whose folder is gone,
   and a name that Git resolves differently go to Git,
     which words its answer.
  A subvolume destroy cannot be undone,
     and the command prints a line that says so each time it removes one:
     a write,
     a
   lock or a rename that another process makes in the moments between the last check and the destroy is destroyed with the
   worktree,
     as it is when Git deletes the files one by one.
     Do not run it on a worktree something else is still using.
  What the command no longer does itself is delete the files:
     it renames the worktree's subvolume to `cli-git-deleting-<subvolume id>` beside the path you typed,
     writes a record of it,
     tells the worktree's commit service,
     and returns;
     that service deletes the subvolume in its own time,
   in the next round the service runs for that repository,
     so a busy volume's btrfs transaction or cleaner does not hold your command,
     and a volume no add is copying to is not the next round's wait either.
     The path you named is gone the moment the command returns;
     the files are gone when the service has run.
     A directory named `cli-git-deleting-<16 hexadecimal digits>` that stays in a worktrees' parent directory,
   or in the repository's
   `<common Git directory>/monochromatic-git-policy-cli` (a snapshot a removal took out of a worktree's pool),
   means the service did not delete it yet:
     while a record for it is still queued,
     a running service finds it by itself within five seconds
   (`LOOK_AGAIN_AFTER`),
     and the next `git commit` of that repository wakes the service that reads the record,
   which no other ordinary command does:
   of thirteen run against a record waiting in the queue,
   only a commit woke it (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
   "Which commands wake the service").
     A delete the kernel refuses may pass,
     so the service tries it again,
     and it gives up once the attempts a record may cost have run out:
     the record is then kept in the repository's `failed` work state,
     and the service says in `journalctl --identifier=monochromatic-git-policy-cli-service` why it could not delete it
   (a worktree a program still has open,
   or a mount without `user_subvol_rm_allowed`,
     for two).
     A directory is not left to the service alone:
     the removal writes a record of its own before it renames anything,
     and nothing settles that record,
     so a command of the repository whose output no program reads looks at it,
     proves the directory is the subvolume the record names,
     and queues the delete again.
     That is what finishes a directory whose queue record was settled before the rename,
     one whose command was killed between the rename and its own repair,
     and one the service gave up on.
     After the queueings such a record may cost,
   which is the three attempts a record may cost,
     that command prints one line naming the directory,
   the `journalctl --identifier=monochromatic-git-policy-cli-service` line holding the service's reason,
   and the `btrfs subvolume delete` command that removes it,
     so the files are yours to remove by hand and the space comes back.
     A delete the queue still holds is not woken again by a later command,
     and a record a service claimed and did not finish waits for the next round of the queue:
     `btrfs subvolume delete <that directory>` removes it by hand.
     A renamed subvolume whose record of its own is lost is found by nothing,
     and the space it holds stays until a person removes it;
     `btrfs subvolume delete <that directory>` is the way.
     A directory of the leaving shape is no proof of what stands at it,
     and one whose own subvolume id its name does not spell is left exactly as it stands,
     named for you with the other volumes the removal does not own.
     The service deletes one subvolume and nothing else:
     a directory another command has put at that name,
   or a directory that is not that subvolume,
     is never queued for a delete:
     the id the record holds proves what stands there,
     and the command names the directory and leaves it exactly as it is.
     Nothing of yours is in the removed directory unless you forced the removal:
   a removal without `--force` runs only after the wrapper proved the worktree clean and unlocked,
   and a forced removal deletes whatever the worktree held,
     which its own line says on standard error because nothing was checked first.
  If the files are destroyed but the registration cannot be removed,
     the command fails with status 2 and a report that
   names the leftover `.git/worktrees/<name>` directory and the command that finishes the removal
   (`git -C <repository> worktree prune`);
     it does not run Git afterwards.
  A worktree that still has a conversion's copy beside it is not removed,
     and what proves the copy is a conversion's is the record that conversion wrote beside the worktree,
     and the object at that name must still be one the record holds:
     a directory that no record names,
     or one the record's identities do not match,
     or a record whose stage is gone,
   is not a copy a conversion left,
     and the removal goes on and leaves the directory alone:
     the command refuses with status 1 and a report that names the copy and both commands that clear it
   (`convert-worktree-to-subvolume <path>` to finish the conversion,
     `--abandon <path>` to discard the copy),
   because the removal deletes the registration and its journal is what names that copy.
     `--force` and `prune` go to Git
   and still remove the worktree,
     leaving the copy behind,
     which `--abandon` then reaches at its recorded identity.
  The destroy is recorded beside the repository before it is made
     (`monochromatic-git-policy-cli/recorded-destroys/<name>` under the common Git directory),
     so a command killed between the destroy and the removal of the registration leaves a state the next command finishes
   by itself,
     and only after what the registration still holds is copied into the removal snapshot,
     so a push failure nobody saw yet is shown instead of dying with it.
     A destroy that failed,
     and a removal that finished,
     drop the record.
  From the main checkout the copy carries the dependencies and builds a new worktree needs to run at once
   (`node_modules`,
     `target/`,
     `dist/`,
     local configuration files and the repository's `.cache/`),
   and leaves out caches,
     the records of earlier runs and any directory that is another checkout.
- Signals.
  The wrapper catches `SIGINT`,
   `SIGTERM`,
   `SIGHUP` and `SIGQUIT` while it waits for Git.
  A signal sent by another process is relayed to the Git child,
   and the wrapper then ends without leaving state of its own behind.

## What a worktree snapshot holds, and when the wrapper removes one

A `git worktree add` on btrfs is served by a snapshot of the worktree the command runs from,
usually the main checkout.
A snapshot shares every data block with the tree it was taken from,
so it costs almost nothing at the moment it is made.
What that means over time surprises people,
so this section says it plainly.

**A snapshot keeps the files the source had at the moment of the add.**
The new worktree sees its own copy of them,
but the blocks it shares are the ones the source held then.
When the source later rewrites a file,
the new bytes go to new blocks and the old blocks stay,
kept alive by the snapshot,
until that worktree is removed.
This holds for every file the add copied,
ignored ones included:
`node_modules/`,
each `package/*/*/target/`,
`dist/`,
and the repository's `.cache/`.
So a finished worktree that nobody removes pins one generation of the source's files.
The cost is invisible in any single worktree,
because no snapshot owns those blocks;
it shows up only as space that no file seems to use.

A newly created managed ZFS clone has one exception to the lock rule.
The wrapper requires the entire lock it wrote for that add,
including the nonce and the final newline.
It also needs a creation marker for the completed binding,
the same Git registration and a live mount of the recorded dataset.
The service checks the files,
processes,
registration and lock again while it has the exclusive right to remove this slot.
It uses the same unforced ZFS removal as `git worktree remove`.
Success destroys the clone and its own snapshots.
Git keeps the branch.
The usual ignored-file rules apply.
Git compares individually listed files with the source worktree.
**A wholly ignored directory and everything inside it go with the clone.**
That includes a repository nested in such a directory.
Before unmounting,
the service records the ignored entries in `monochromatic-git-policy-cli-worktree-deletions.jsonl`
under the common Git directory,
as every removal does before its deletion.

A later merge of new work can request removal again after a refusal.
Each request checks the same creation digest.
A `done` record ends that request.
Check `git worktree list` for the current registration because a replacement at the same path stays.

An older clone,
a resumed add,
a personal or damaged lock and an uncertain mount all stay for manual inspection.
A service still running the earlier binary also keeps the clone.
The wrapper never retries a refused clone removal through ordinary Git.
The [combined Git and Cargo checks](../../../doc/troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md#what-a-confirmed-removal-changes)
show how to check what happened to the mount.

**The wrapper removes a worktree by itself when the branch it holds lands.**
When a `git merge` run through this wrapper lands a branch on the branch the merge ran in,
every linked worktree whose checked-out branch that merge landed is removed.
A merge brings commits both ways,
so which of the two branches was made from the other decides what landed:

- work merged into the branch of the main checkout (usually `main`) has landed,
   and that branch's own worktree is never removed;
- a branch merged into the branch it was made from,
   directly or through branches made from one another,
   has landed there,
   whether Git writes a merge commit or only moves that branch forward;
- a branch whose tip another working branch contains,
   and which is neither the branch that received the merge nor collected by the same merge,
   is still built on:
   its worktree stays and the reason names that other branch;
   a branch that holds only an earlier commit of it does not count,
   nor does a branch whose work already landed on main or on the receiving branch,
   nor any branch once main holds the tip,
   since every branch made from main then contains it,
   nor a branch the receiving branch was itself made from,
   nor a branch that contains the merge commit of the landing as well,
   since the work went on into both that way,
   nor a branch merely made at the tip that no branch moved onto,
   nor a branch created at the tip that moved on from it;
   a branch moved onto the same tip keeps the worktree,
   because Git records no owner of a commit;
- the other way round,
   `git merge <base>` in a branch made from `<base>` only brings the branch up to date,
   so the base's worktree and branches made from the base beside it stay;
- every other merge leaves the worktrees where they are,
   because nothing says which branch was made for which.

What a branch was made from is read from the first line of its reflog,
`branch: Created from <name>`,
which Git writes with the name you gave as the start point.
Name it,
as in `git worktree add -b <branch> <path> <base>`:
without a start point Git often writes `HEAD`,
and a commit id names no branch either,
so such a branch is removed only once its work reaches the main checkout's branch.
The same holds after the reflog's first line expired.
A main checkout parked on a branch that was made from another one does not make it the main branch.

A landed worktree is removed provided all of these hold:

- the wrapper can verify the creation record beside this worktree's Git registration.
- the branch it has checked out holds a commit of its own,
   which its reflog proves by beginning at an earlier commit;
   a worktree a person has just added and not committed in is never taken by someone else's merge,
   because a merge of another branch brings every branch sitting on its commits along;
   a repository that keeps no reflog for that branch proves nothing about it,
   so its worktree is examined as it was before this rule;
   a branch moved onto a commit another branch's own reflog names holds no commit of its own either,
   which is the state `git reset --hard main` leaves in a task worktree,
   and that other branch need not still sit on the commit:
   one that committed again names the same commit in an older line;
   the one move the merge itself makes in the branch it ran in is no witness,
   so a fast-forward merge of that tip never counts against the branch that made it;
   a branch merely made at a commit records no commit before its first reflog line,
   so a tip another branch was created at still holds this branch's work;
   a branch moved onto a commit this one made keeps the worktree,
   because Git records no owner of a commit,
   and a landed worktree whose tip another branch's history passed through stays the same way,
   with the notice saying so;
   a branch whose history contains the tip,
   including one whose own tip has moved on past it,
   keeps the worktree unless its work landed on main or on the receiving branch;
- no commit only its own records name is left named by nothing,
   except that the lines of `FETCH_HEAD` proven to come from a network remote
   (`https://`,
   `ssh://`,
   `git@host:path`) are filtered out for a landed worktree before its object names are asked of:
   fetching that commit again costs nothing.
   Every other line stays and is asked of as before,
   including one whose address is a path on this computer (`.`,
   a folder,
   `file://`),
   because the other place may be gone,
   and one that cannot be read or understood.
- the worktree does not hold another worktree this repository registers,
   whose files and whose own record a removal would take with it,
   and the registrations are read again inside the removal,
   in the moment the destroy follows,
   so a worktree a command adds inside it while the sweep works keeps it too,
   and the commit service reads them again immediately before it destroys the worktree;
   what no look can keep is an add that lands between that last look and the destroy,
   which is the window Git's own removal takes for every write and lock in the tree it deletes;
- the merge is running in a different worktree and the candidate has no personal lock.
- every ignored file listed there stands with the same kind,
   mode and bytes in the checkout compared with,
   whichever worktree the merge runs in.
   That is the checkout of the branch the work landed on:
   the main checkout's branch when it holds the work,
   else the branch an earlier sweep recorded for a worktree it kept,
   else the branch of the merge.
   Where no checkout has that branch,
   it is the main checkout when its branch holds the landed commit,
   else another checkout whose branch holds that commit and has gone past it,
   first one the whole branch went on to;
   where none does,
   a worktree with no such file goes,
   one with such a file stays and the reason names the branch and the files,
   and one whose files cannot be listed stays.
   The reason names the folder that was compared and why it was taken.
   A file that differs keeps nothing when it stands as the add put it there
   and the compared checkout has a file at its path,
   which is what happens when that checkout's file was changed after the add.
   For a ZFS clone that moment is the snapshot the clone was made from,
   confirmed by the pool for the clone and that snapshot;
   for an ordinary add it is the modification time of the record the add writes after its copy.
   The file stands so when its own change time is older than that moment,
   and no folder between the worktree and the file was moved into place after it:
   a folder whose change time moved after the moment while its modification time stayed before keeps the worktree,
   while a folder that gained or lost a name after the moment,
   as a relink or a sibling file does,
   leaves an untouched file as the add gave it.
   In every other case the worktree stays.
- no merge,
   rebase,
   cherry-pick,
   revert,
   bisect or sequencer state is in progress in it
   (`BISECT_LOG` included:
   an unfinished bisect moves nothing a removal would notice,
   and Git's own `git worktree remove` deletes the worktree and that log without a word);
- no process is working in it or in a folder below it,
   and no process holds a file open in it while working elsewhere,
   an editor or a build started with `-C` from another directory being the same case,
   the command that ran the merge included:
   `-C` names the repository a command works on,
   never its own working folder,
   so a program that spawns a wrapped merge with a linked worktree as that folder
   leaves the worktree kept by this rule;
   a process whose working folder,
   root,
   program or open file is in the worktree keeps it;
   a process that hides its working folder keeps nothing by itself,
   whoever it is:
   the rule reads the evidence the kernel still answers,
   which is its command line,
   and only a readable path in the worktree on that command line keeps it;
   a command line counts for no other process,
   so typing `git worktree remove <path>`,
   or running it from a script,
   is not working in the worktree;
   nor does it count for a hidden program that led to the removal,
   a parent of the removing process such as a `sudo` or a shell outside its user namespace,
   or for one that process started;
   where a parent ended or its number passed to another process while it was read,
   no parent is left out;
   no program's name or kind decides this rule or appears in its reason;
   a process table that cannot be listed,
   or whose listing breaks off partway,
   is no reading and keeps the worktree,
   the landed sweep keeping it for a later pass and logging one line saying so;
- no subvolume and no mount point stands below its Git directory that this wrapper did not make,
   because a registration holding one can never be emptied;
   the wrapper's own folder there is taken first,
   and a volume it did not make refuses the removal while every file of the worktree is still there;
- Git would remove that worktree without `--force`:
   no tracked file is modified or staged there and no untracked file exists.

A worktree that fails one of those is kept and the report says why.

An ordinary add writes a creation record after Git accepts the worktree.
A successful ZFS clone takes a separate path.
It has a dataset identity and binding,
but the add finishes before the ordinary record is written.
The merge can therefore succeed and leave the linked worktree in place.
An unreadable record or a record for another path has the same effect.
The merge and the commit service both warn that ignored files may belong to you.

Before using the quoted `git worktree remove` command,
check the tracked changes and run `git clean --dry-run -d -X` inside that worktree.
Inspect the contents of any listed directories you might need and preserve your files first.
The dry run lists ignored paths without removing them.
Keep the worktree if you are uncertain.

A subvolume or a mount point below the worktree's own root that this wrapper did not make is no longer a reason to
keep it:
the removal goes around it.
Everything else in the worktree is removed,
the volume and the directories that lead to it stay exactly as they stand,
Git forgets the worktree,
and the line the merge prints names each volume,
what it is,
where it stands,
that the worktree is otherwise gone,
and what frees the path;
the same words are recorded in `<git-dir>/monochromatic-git-policy-cli/left-in-place-notices`
and the next wrapper command of any worktree of that repository shows them once.
The kernel cannot destroy a subvolume that contains another one,
and Git's own removal would delete what is mounted at a mount point,
so neither route may take such a worktree:
a nested worktree of this repository that stands inside it therefore stays,
and stays registered,
with its branch and its files.

On btrfs the removal destroys the worktree's subvolume in one call,
which is what gives the shared blocks back;
that call runs in the commit service,
behind one rename the merge does not wait for.
Every other case is real `git worktree remove`,
which reads every tracked and untracked file of the worktree,
refuses what Git would keep,
and can take minutes on a large tree.
That examination and removal never runs on the merge's own thread:
after the branch moved,
the merge writes one `landed-sweep` record naming the branches it brought in,
the branch tips,
the worktree it ran in and the registrations that stood when it began,
wakes the commit service of the repository's common Git directory,
and returns.
The service runs the sweep by itself,
examining each candidate worktree and handing its removal either to the fast destroy or to a worktree-removal record,
in a container or sandbox as outside one:
only evidence that a program uses the folder keeps it
(see [What the commit service's own removal keeps][cannot-see]).
When no service can be reached the merge prints one line saying the sweep is recorded and not woken,
and the worktrees stay until a later command wakes a service.
On your next command the repository names once,
shortly,
what the service removed and what it left:
a removed worktree from `monochromatic-git-policy-cli/removed-worktree-notices`,
and a kept one from `monochromatic-git-policy-cli/kept-worktree-notices` with its reason,
while Git's own sentence for a refusal stands in the service's journal.
A kept worktree is recorded in `monochromatic-git-policy-cli/kept-landed-worktrees`,
and a later landed-worktree sweep tries it again with the same checks once its blocker is gone;
an ordinary Git command never tries it again.
A service killed while it holds the sweep leaves the record claimed,
and the next service of that worktree begins the sweep again.
Two merges that bring in the same branches at the same tips hand over one piece of work.
Either way,
**the branch is kept**,
and so is every commit on it;
only the checked-out copy goes.
A removal recorded that way finishes after the merge returned,
so the worktree stands at the prompt until the service has run it;
`git worktree remove <path>` removes it now if nothing in it is yours.
Your command may find the registered worktree and then lose it while checking for changes (issue 6648).
If another command removes both the folder and its registration during those checks,
`git worktree remove` succeeds and prints one line naming the worktree and saying nothing was removed here.
There is no need to force the removal.
If the folder or registration remains,
the ordinary safety checks still apply.
If you run the command again after both are gone,
Git can report `fatal: '<path>' is not a working tree`.
That new command never saw a registered worktree there.

A failed removal can leave the worktree folder standing after its `.git` pointer and its registration are gone.
The next command in the repository names that folder once as it does today,
and before taking the failed record writes a durable proof of the folder in the small folder `monochromatic-git-policy-cli/leftover-folders`.
The work queue holds only the request to look at the folder,
and a command whose repository has no proof there pays one failed open and reads no queue record.
The command that writes the proof queues one background lookup for the commit service,
so the command a person types never waits for the comparison.
A later command queues another lookup only when `main` moved since the proof's last look,
or when the entry that kept the folder changed or went.
The service removes the folder when every path `main` holds equals `main`'s bytes at the same path and same entry kind,
even when an ignore rule also covers that path,
and every path `main` does not hold is ignored by `main`'s ignore rules;
`main`'s ignore rules never judge a path `main` holds.
Symlinks are compared by target and never followed,
and ignored files are judged by `main`'s ignore rules and never by an ignore file inside the leftover folder.
A mount point,
subvolume or nested repository inside the folder,
a process working inside it,
a folder still registered as a worktree or holding a `.git` pointer,
a folder the proof no longer matches,
or any file that is neither ignored nor equal to `main` keeps the whole folder exactly as it stands.
The removal follows no link,
repeats the comparison immediately before unlinking,
and compares the opened folder's identity with the proof's recorded identity before taking it,
so a file that changes between the two looks is not lost and a replacement folder is not removed.
A file written into the folder after the second look has passed its place goes with the folder.
The next command says once that the folder was removed.
A kill at any instruction leaves the queue record for a later service round or the failed record that names the folder;
a folder that no record on disk proves is never removed.

The service proves every condition above again,
in its own process,
immediately before it destroys anything:
the registrations,
the lock,
the unfinished marks,
the process table,
the ignored files (compared again with a checkout found from the branch and commit
which the landing record in the worktree's own Git directory names),
the records its Git directory holds,
the record that this program made the worktree,
and every commit a reference lock holds.
It then makes the same look for a subvolume or a mount point it did not make,
and goes around one exactly as the merge's own removal does:
Git is never started on a tree that holds one,
because its removal would delete what is mounted at a mount point.
A volume that appeared after the merge handed the removal over is therefore left rather than deleted through,
and the person reads what stands there and what frees the path on their next command.
A worktree that no longer meets one of them stays,
and the next wrapper command in that repository names it once,
with the path,
the branch and the reason,
so nothing is kept in silence.
A worktree whose registration cannot be read is named the same way,
with that reading as the reason and with no branch,
because the registration is what would say which branch it had.
The record names one worktree and not a path:
it is keyed by the path and by the identity of the registration standing beside it,
and the service recomputes that name before it removes anything.
A worktree you removed by hand and added again at the same path is therefore a different worktree,
and the record of the earlier one leaves it exactly as it is.
A Git command you run in a handed-over worktree between two landings of its branch
writes that worktree's own index inside the registration,
which moves the registration's change time,
so the second landing is keyed by another name and queues a second record for the same worktree.
That second record is a second removal and not a repeat of the first:
whichever record the service takes first removes the worktree,
and every later one finds the path gone and settles `done`.
So what a second landing after a Git command costs is one look at the worktree and one `done` record per extra name,
and no worktree is removed twice and no other worktree is touched.

**What goes with the worktree.**
The files Git ignores in it go too,
exactly as they do when a person runs `git worktree remove`:
a `node_modules/` and a `target/` are rebuilt by the next task,
and anything else ignored that you put there yourself is gone.
That is the whole reason a worktree is removed only when this program made it:
a worktree you created by hand is never removed by itself,
because this program cannot know which ignored files in it are yours.
An ignored file you write after the merge returned is one the service's sweep and its removal compare again before it removes the worktree,
and it keeps the worktree;
what goes with it is a file written in the moment between that reading and Git's deletion,
which is the same window any check and the step relying on it leave.
A worktree this program cannot prove it made is named instead,
once per merge that lands its branch,
with the `git worktree remove` line that removes it.

**What a removal keeps.**
A worktree's own Git directory also holds the push failures nobody has seen yet
and the pushes the service had not run,
and a removal deletes it.
So a removal copies them first,
as `git worktree remove` does,
and the next command shows what the worktree could no longer say:
the failed push with Git's words,
and an unfinished push as one that may not have finished.
The copy is made again for the worktree a removal is about to take,
because the push service records a refused push at any moment,
and a record written after the sweep's one copy would go with the directory.
A worktree whose records could not all be copied stays,
and the notice names its Git directory,
which is where those records still are.
A commit a reference lock held in that worktree is kept the same way,
on `refs/cli-git/kept/<batch>` of this repository,
before anything is removed.
A held record this program cannot read still names its batch in its own file name,
so the commit behind it is read from the worktree's per-worktree reference and kept there too,
and the record is named with the path it is at;
when nothing can be read for such a record,
the worktree stays and the notice says which record and where.

**Git work a removal never destroys.**
Whatever else goes,
no removal destroys Git work:
not the automatic one a landing makes,
not the one the commit service carries out,
and not a `git worktree remove` you type without `--force`.
Git work is a commit no name that outlives the worktree reaches,
and an edit to a tracked file,
however it is hidden.
So every one of those removals keeps the worktree when it would leave a commit named by nothing,
and the reason names the object and the command that keeps it.
For a commit a record holds that command is `git -C <worktree> branch <a name you choose> <the commit>`,
and for one a stopped `git notes merge` holds it is `git notes merge --commit` in the worktree,
or `git notes merge --abort`,
which ends the merge.
The names a removal deletes with a worktree's own Git directory are the ones it asks about:
a detached `HEAD`,
the references Git keeps per worktree (`refs/worktree/`,
`refs/bisect/`,
`refs/rewritten/`),
the logs below `logs`,
and the records an operation leaves
(`ORIG_HEAD`,
`MERGE_HEAD`,
`CHERRY_PICK_HEAD`,
`REVERT_HEAD`,
`REBASE_HEAD`,
`MERGE_AUTOSTASH`,
`BISECT_LOG`,
`BISECT_EXPECTED_REV`,
`BISECT_START`,
`FETCH_HEAD`,
`NOTES_MERGE_PARTIAL` and `NOTES_MERGE_REF` of a `git notes merge` that stopped,
and the files of `rebase-merge/`,
`rebase-apply/` and `sequencer/`).
For a landed worktree,
the lines of `FETCH_HEAD` proven to come from a network remote
(`https://`,
`ssh://`,
`git@host:path`) are filtered out before its object names are asked of,
because fetching that commit again costs nothing;
every other line,
including one from a path on this computer (`.`,
a folder,
`file://`) and one that cannot be read or understood,
stays and is asked of as before.
A detached `HEAD` is read in both stores:
a repository whose references are files keeps the object name in that record,
and a reftable repository keeps `ref: refs/heads/.invalid` in a linked worktree's record whatever its state,
a reference name no branch can carry,
so the commit is asked of Git.
The two records of a stopped `git notes merge` are read the same way:
a repository whose references are files keeps them as files of the worktree's own Git directory,
and a reftable repository keeps neither as a file,
so the partial record is asked of Git there,
and a status of 1 that printed nothing is a worktree with no such record.
What outlives the removal is read beside them:
every reference outside those three namespaces,
and every object a reflog under the repository's `logs` directory names in an entry Git's own expiry keeps,
so the commits an amend or a rebase took off a branch stay named by that branch's reflog
for as long as a collection would keep that entry.
Git's collection expires reflog entries older than the repository's `gc.reflogExpire`,
and ones older than its `gc.reflogExpireUnreachable` whose commit nothing reaches,
before it works out what to keep,
and keeps nothing for an entry it expires,
so an entry its expiry takes is no name a removal may count.
The two settings,
the defaults Git gives them and a value a pattern of the repository gives one reference are Git's own:
they are asked of Git entry by entry with `git reflog expire --dry-run --verbose`,
which prunes nothing,
so no expiry is typed into this program.
Git asks for each reference's own lock as it answers,
as `git gc` does,
so a commit that runs in that moment can meet that lock.
An answer that does not line up with the lines read keeps the worktree.
A log holding a line this program does not read,
and a log whose reference Git no longer has,
each keep the worktree too,
because neither can be paired with Git's own answer.
A commit nothing else reaches is what `git gc --prune=now` would take,
which is why it keeps the worktree.
The refusal prints a `git branch -- <name> <commit>` command for a person to give that commit a surviving name,
and chooses no name for them.
The `branch-worktree-only` policy allows that command when no branch,
tag or remote-tracking branch reaches the commit,
so the command runs as printed after the person chooses its name,
and the removal succeeds afterwards.
The same holds for an edit to a tracked file that a mark hides from Git:
`git update-index --assume-unchanged` and `--skip-worktree` tell every command of Git to believe the index entry
rather than the file,
so `git status` calls the worktree clean and Git's own removal deletes the edit without a word.
The file's bytes are compared with the blob its index entry names,
and a file that differs keeps the worktree,
with the reason naming the file and the mark and the two ways forward:
commit it,
or remove the mark.
A registered worktree whose index is absent is an add that was cut off before its index was written:
real Git compares every tracked file of its branch with that missing index and refuses,
so the wrapper removes the folder itself,
entry by entry,
without `--force`,
clears its registration the same way a destroy does,
and the branch stays.
The removal serves it while no add is still at work on it,
no merge,
rebase,
cherry-pick,
revert,
sequence or held index lock is recorded in its own Git directory,
and no commit is named only by this worktree's records,
and either the folder holds nothing but its own `.git` file
or its files equal the tree of a commit the repository reaches from a branch
and no file Git's ignore rules do not cover stands beside them.
That comparison is `worktree_clean_tree_without_index.rs`:
Git builds a temporary private index from `HEAD`,
one `git status --porcelain -z` runs against the worktree through it,
and its empty listing accepts files equal to `HEAD`.
When they differ,
`worktree_clean_tree_matches_a_branch_commit.rs` has Git build a temporary tree of the worktree through the same index,
in a temporary object store whose alternate is the repository's own,
and accepts it when the root tree of a commit under `refs/heads` equals that tree.
Git's own attributes,
filters and ignore rules judge every file,
and a path tracked in `HEAD` keeps its place in the temporary index even when an ignore rule matches it.
An ignored path that `HEAD` does not track stays out of the temporary tree,
so a worktree whose matching commit adds one is kept.
A file that matches no commit a branch reaches keeps the folder and the refusal names it;
the same proof is the cleanliness proof a bound slot's removal runs,
so a managed clone cut off before its index was published is removed the same way.
The wrapper's own managed lock on the registration goes with it;
a lock holding another's words keeps the folder and is left to Git's refusal.
This covers an add cut off before its clone is made,
one cut off after the clone is made and before its checkout,
and one cut off before its index was published.
Each guard keeps the folder:
a modified or untracked file keeps it and the refusal names that file,
a live add claim keeps it and names the process holding its ZFS clone slot or its ordinary add claim,
and a recorded operation keeps it and names its marker.
The landed sweep and the commit service's own removal take the same route,
so a cut-off worktree whose branch landed or whose removal was handed over goes the same way,
while the leftover-folder pass keeps any folder still registered or holding a `.git` pointer and never meets this shape.
Both questions are asked again in the moment before anything is destroyed,
and the cut-off folder's shape,
add claims and recorded operation are asked again with them,
because the proof of cleanliness starts Git and walks every tracked file,
and a commit,
an edit or a file written into that folder in that window would otherwise go with the worktree.
A forced removal asks neither question:
`--force` is Git's own instruction to delete what Git would keep,
and a person who types it gets exactly what real Git does.
A clean plain worktree (no subvolume) is removed entry by entry after a record of its cleanliness at HEAD and index is written,
so the next removal goes on when a kill leaves only its own deletions,
while anything newer or an older half-removed worktree without that record is kept and told what finished it.
A `git worktree remove` you type without `--force` prints real Git's own
`git worktree remove --force <path>` in its refusal,
which runs as real Git runs it.
A `git worktree remove` you type without `--force` while programs work in the worktree is refused.
The sentence names at most five of them by their process numbers and counts the rest,
and the `ps --pid` command it prints takes the number of every one,
so you can end them all or leave the worktree.
With hundreds of them the sentence stays as short,
and only the comma-separated list of numbers in the command grows.
The commits of a worktree this repository registers inside the one being removed are asked about too,
A registration whose `gitdir` record is missing,
unreadable or names no folder keeps no worktree by itself (issue 7294):
it keeps the outer one only when a `.git` file below that worktree names it,
or when the folders below cannot all be listed or such a `.git` entry cannot be read.
Those `.git` files are met by the walk a removal already makes to find volumes,
and a removal the wrapper hands to Git without that walk makes it only while such a registration stands.
A folder inside whose `.git` file is gone too is named by nothing and goes like any other folder.
A landed sweep names each such registration once,
unless it is locked,
and the next command shows the line:
`git worktree repair <folder>` writes the record again when the folder still stands,
and `git worktree prune` forgets the registration,
with every commit only it names.
The wrapper never prunes it on its own.
When the wrapper deletes a registration,
its `gitdir` goes last,
so a removal cut off there leaves a registration that still names its folder.
A `git worktree remove` you type without `--force` keeps the worktree it names when another worktree stands inside it,
as the two automatic routes do,
so no route takes a nested worktree's tracked edit and its own record with the outer one.
A `--no-force` spelling is such an unforced removal and takes the same route as the plain spelling,
so it asks every question before the destroy that the plain spelling asks.
A name that differs from the registered path only by case is Git's own to resolve:
this repository does not set `core.ignorecase`,
and where a checkout's file system sets it,
the wrapper reads the registration of the worktree Git picks for the operand as typed.
A nested repository that goes with the worktree is not guarded either:
the decision says it goes,
and the record the removal writes names it.
Before anything of the worktree is deleted,
an ignored directory that holds a repository of its own is named by that repository's branches,
one line per branch giving the reference and the object it names,
so a commit that exists nowhere else can be found again
(`src/extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_removal_nested_repository.rs`).
A nested repository whose branches cannot be read is named with that fact and Git's own reason,
never passed over in silence.
An ignored directory that holds no repository keeps its one line and takes no other.

**What a worktree left behind says.**
Every merge that lands a branch names each worktree it kept,
or could not prove it made,
giving the path,
the branch,
and the reason nothing was removed.
A worktree whose files the removal took and whose registration it could not remove is named as that,
not as one left in place:
the line says the worktree is gone,
that Git still lists it as missing,
and the report that follows names the registration and the commands that finish it.
A worktree whose branch holds no commit of its own is no candidate at all,
so a merge that brings in another branch's commits leaves it where it is.
A worktree kept for records that could not be copied says which Git directory still holds them.
When no kept reference can be written for a commit a reference lock holds,
the removal is stopped and the notice names the `git worktree remove` line that finishes it:
running the merge again removes nothing,
because a branch that already landed makes that merge up to date.
Nothing is removed in silence,
and nothing is removed while a person is working in it,
or while a worktree of the person's own stands inside it.
A worktree held by an unfinished merge,
cherry-pick,
revert,
rebase,
bisect or sequencer state says which file stands there,
and the same merge run again looks at no worktree:
the notice names the `git worktree remove` line that finishes it.
A worktree the command itself was started in is kept the same way,
and says so:
`-C` names the repository a command works on,
never the folder a program set that command loose in,
so that folder is one a process is working in.
A worktree that holds another worktree keeps both,
and `git worktree remove` of the inner one is the way forward,
because it keeps that branch and refuses while anything there is uncommitted.
A ZFS clone whose removal found its clone held by another mount namespace is treated by what that holder does with the clone.
A holder that uses it,
meaning a task whose working folder,
its root,
an open file or a mapped file lies under one of the clone's mount points,
still cancels the removal without `--force`,
and the attempt records each holder's process number,
start time,
namespace,
mount point and words in `monochromatic-git-policy-cli/held-worktrees/<slot>.held`.
When ZFS refuses to destroy the clone as busy after its snapshots are gone,
a removal you typed tries again for a short while,
then names each process that keeps the dataset:
one standing in the worktree or holding a file of it,
and one whose mount namespace has a mount of it or an overlay with a layer inside the worktree,
such as a finished container build can leave.
Each comes with the way to end it,
and the report says what could not be read.
Run the removal again afterwards.
When the unmount itself answers `EBUSY` and the handler moves the clone back,
the removal cancels itself and names every holder the fresh scan saw in every namespace,
including a process of the handler's own namespace whose working folder,
root,
program,
open file or mapping is under the clone,
with its program,
process number and start time.
That leftover is said in one line with its holder count and `git monochromatic-git-policy-cli doctor`,
which lists each holder's namespace,
mount point and process details.
An automatic removal skips it while those recorded holders still run,
and the next command queues the removal again once every recorded holder has ended.
A holder that only has a copy of the mount and no task shown to use the clone,
such as Steam's container or another detached namespace,
does not cancel a removal without `--force`:
the worktree folder and Git's entry go at once,
the clone stays unmounted,
and its destruction is owed in the plan keyed by the clone's GUID.
Nothing of the clone's own snapshots is destroyed before the clone itself can go.
The removal prints one line saying the space is freed later and what it waits for,
and such a removal cannot be cancelled;
`cancel-worktree-removal` says so plainly.
The commit service destroys the clone when the last copy is gone,
learning each holder's end from a pidfd of the processes it saw in a thread that does not keep the service alive,
and a later wrapper command takes the record up when the service is gone.
It destroys the clone's live snapshots newer than its own creation transaction group,
not the snapshot names the plan recorded,
because hourly snapshots can rotate while the clone waits,
and it sends them in requests split by the same 64 KiB budget the removal uses.
It acts on the name that carries the plan's GUID.
Before listing the clone's snapshots and before each snapshot request and the head destroy,
it checks that the name still answers the plan's GUID,
and refuses with both names and both GUIDs when they differ.
A process that cannot read the clone's pool says nothing about the owed clone,
and leaves the plan to the commit service.
A missing parent in a pool the process can read still refuses.
If the pool answers `dataset is busy` once more,
the plan stays as it is.
`doctor` lists each owed destruction by name,
size,
holder and since when,
the boot sweep leaves an owed clone unmounted,
and a new worktree of the same name gets a clone again while the old one is still owed.
An incomplete namespace read is not proof that a holder uses the clone and alone stops no removal,
as before.
`--force --force` is unchanged.
A holder recorded there is one a fresh scan after the unmount still saw holding the clone;
a copy that follows the host's unmount is gone after that unmount and is not recorded as a holder.
A `git worktree remove` a person types still attempts the removal and prints its whole report.
When the handler's unmount receipt reports a holder,
the report names not only the tasks of other mount namespaces that hold a copy of the clone,
but also the processes of this account in this command's own mount namespace shown to hold it through a path,
such as a working directory or an open file under it,
with each process's program,
number and start time.
A scan whose own namespace or own mounts are empty is still read against this process's `/proc/self/ns/mnt`
and `/proc/self/mountinfo`,
so a process that holds only an open folder below the clone is named too.

**Seeing what the snapshots hold.**
The commands that answer this on this repository's filesystem,
each read-only:

```sh
# every linked worktree Git knows, with its branch
git worktree list

# the subvolumes under the worktrees folder, which is what a snapshot is
btrfs subvolume list --sort=path .claude/worktrees

# space per worktree: the total each one sees, and what only it holds
btrfs filesystem du --summarize .claude/worktrees/<name>

# what the whole set holds, and what the filesystem has left
btrfs filesystem du --summarize --human-readable .claude/worktrees
df --human-readable .
```

A worktree whose exclusive figure is small and whose total is large is one of many snapshots
sharing the source's blocks:
removing it alone frees little,
and removing all of them frees the generations they pinned.
That is why the wrapper now removes them when their branches land.

**The copies a repository keeps ahead of an add.**
No add takes one.
An earlier release kept up to three snapshots of a worktree waiting in
`<git-dir>/monochromatic-git-policy-cli/ahead` and installed one,
so that the person's thread skipped the btrfs commit of the whole filesystem;
the owner answered a request to keep that with "Fresh snapshot every add" (2026-11-11),
and every add now forces that commit itself.
A folder left by an earlier release still holds what earlier adds did not claim,
and a removal of the worktree clears it as it always did.
To see one:

```sh
ls --almost-all .git/monochromatic-git-policy-cli/ahead

# what one of them holds, and what only it holds
btrfs filesystem du --summarize .git/monochromatic-git-policy-cli/ahead/<name>
```
An add that takes one says so on standard error,
with the copy's age,
how many ignored files the source wrote after it,
and the first three of them,
and it lists every one of them,
one path per line,
in `.git/worktrees/<name>/monochromatic-git-policy-cli-ignored-state-after-the-copy.txt`.
The source keeps all of them,
so a package that is missing in the new worktree is one its own package install or build makes again there:
nothing was deleted,
and the copy was only older.
Removing one by hand is safe:
it is a copy,
and `btrfs subvolume delete` on it takes nothing of the source away.
The removal of a worktree that was the source of an add takes these copies with it,
before it hands the worktree's own subvolume over,
because the kernel cannot destroy a subvolume that contains another one and they stand in that worktree's
Git directory.
A pool a removal renamed to `removing-<identity>` and was killed before emptying goes with the next one,
so the removal a person runs again finishes by itself rather than refusing a volume the wrapper made.
What else the Git directory holds stays:
the push-failure notices nobody has read yet,
the files a pull kept out of the way,
and the service's work queue.
A copy that cannot be taken stops the removal with a report naming the folder and the way to take each entry,
so a worktree is never destroyed while its registration could not be cleared afterwards.
A subvolume or a mount point below the Git directory that the wrapper did not make stops it the same way,
while the worktree
and every file of it are still there,
because a registration holding one can never be emptied;
what stands in the pool,
or in a name a clear of it wrote,
is treated as the wrapper's own,
and nothing else in that Git directory is.

## What the commit service's own removal keeps

The commit service removes a worktree or a leftover folder by itself
when it asks who works in the folder with the process table it can read.
It asks that in a container or sandbox as outside one:
a visible process working there keeps the folder,
and is named in the reason;
what it cannot see keeps nothing.
A table it cannot read keeps the folder for a later pass.

Everything else that protects work is asked in a container as outside:
tracked changes,
untracked and ignored files nothing proves are the wrapper's,
a lock,
a worktree registered inside,
and the second look right before the removal.

A `git worktree remove` you type inside a container works as it does anywhere else:
you asked for it.

[cannot-see]: #what-the-commit-services-own-removal-keeps

## Folders without the write bit, and what cannot be deleted

`git worktree remove` takes a worktree away whole
when a folder of yours inside it lacks the write bit,
as copied build output often does.
Git alone stops at such a folder,
after it has already ended the registration,
and leaves the rest of the folder with nothing that names it.
The wrapper lets Git run,
and then deletes what Git left,
giving your own folders inside the worktree the write bit on the way.
The commit service's own removals end the same way.
If the command or the service is killed in between,
your next `git` command in the repository asks the commit service to finish the deletion.
The service waits while a program works in the folder,
and deletes only what stood there when the removal was allowed:
if something there is newer,
the folder is treated as a leftover folder instead.
A removal killed while Git itself was still deleting leaves the worktree registered.
The commit service takes its own removal up again;
type yours again,
with `--force` if Git says files were deleted.

The wrapper's deletion follows no link,
crosses into no other file system or mount,
and enters no folder of another account.
What it cannot delete stays,
and you are told once:
the folder,
how many bytes it takes,
why,
and the `sudo rm --recursive --one-file-system` command that deletes it.
Everything else in the worktree is deleted,
and a command that leaves something ends with a failing status.
The folder is then treated as a [leftover folder](#a-commit-service-that-cannot-see-every-program-removes-nothing):
the commit service removes it by itself later only if nothing in it differs from what `main` holds or ignores.

## Other processes changing files

The wrapper checks files,
copies them and,
in a few commands,
removes them,
and no check or lock it takes can stop another process from changing them in the same moment.
A rename or a replacement of a path,
a write through an open file or a shared mapping,
and an edit between a check and the step
that relies on it are outside what the wrapper guards against,
in every command and in the commit service.
Running the program is accepting that risk.
The cheap guards stay (a lock where one is free,
a second look before a removal,
an identity check on what is removed),
but they narrow the window and do not close it.

A command that can change or delete files states the risk in its own `--help`,
where it has one,
and says it once on standard error;
a command whose own line already states it never prints a second one:
`git monochromatic-git-policy-cli migrate-to-subvolume` before it first writes,
keeps,
swaps or deletes anything (a `--dry-run` and a refusal change nothing and say nothing);
`git monochromatic-git-policy-cli convert-worktree-to-subvolume` before it touches the first worktree
(a `--dry-run`,
an `--abandon` and a run that names no worktree say nothing);
and `git worktree remove` once it has destroyed the worktree's subvolume in one step
(its `--help` is Git's own).

## Requirements

- Linux with glibc 2.39 or newer.
  Release archives exist for `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu` only:
  the release workflow builds those two targets (`build-binary` in `.github/workflows/cargo-publish.yml`,
  on the `ubuntu-24.04` and `ubuntu-24.04-arm` runners),
  and each archive links the glibc of the runner that built it:
  they link `pidfd_spawnp` and `pidfd_getpid`,
  which glibc added in 2.39
  (measured on the 0.2.2 x86_64 archive with `objdump -T`),
  so they do not start on Debian 12 or Ubuntu 22.04.
  The crate builds for no other target,
  and the sources show it before any build starts:
  331 of the 2,405 Rust sources under `src` that are not test files import `std::os::unix`
  (`rg --files-with-matches 'std::os::unix' src --glob '*.rs' --glob '!*_tests.rs' --glob '!tests.rs'`,
  counted 2026-11-27),
  and `src/extra_working_folders_for_one_project/removing_a_linked_worktree/mod.rs` declares `worktree_remove_clears_the_registration` for Linux alone
  (`#[cfg(target_os = "linux")]`),
  while `src/extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_remove_around.rs`,
  which carries no gate,
  imports `finish` from it,
  so a build for another target names an item the modules of that target do not provide.
  `rustup target list --installed` answers `x86_64-unknown-linux-gnu` alone on the machine this was written on,
  so no run here compiles the crate for another target:
  `native.clippy.windows` is the one task that type-checks another target,
  and its own comment says it needs `rustup target add x86_64-pc-windows-gnu` on the host,
  which this machine does not have,
  so that task was not run.
  The crate therefore does not compile for Windows,
  and the Windows-specific branches in the sources have never run;
  each is marked `UNTESTED ON WINDOWS` in the source.
  One earlier check stands as the record of that:
  a `cargo check --target x86_64-pc-windows-gnu --lib` on 2026-10-15 reported 16 errors in eight files
  (commit `bdb1ce4884`),
  and nothing says which machine ran it or whether that target was installed there;
  with the target absent here it cannot be run again,
  so this bullet rests on the imports counted above and on that one record,
  and on no other run.
  A Windows port is deferred to a later version (owner decision,
  2026-10-15).
- Real Git on `PATH` after the wrapper,
  `MINIMUM_GIT_VERSION`
  (2.56.0,
  in `src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/git_version.rs`)
  being the oldest release the wrapper draws no warning for.
  A gate names the Git of its test image in its log (`GATE-GIT=`),
  and the two may differ.
  The wrapper checks the version before work that depends on Git's behavior,
   such as a commit.
  A Git older than that release is not refused:
   the wrapper prints one warning that names the Git it found,
   the release it reported and the oldest release it draws no warning for,
   says that the command continues,
   and runs the command as usual
   (owner decision,
  2026-11-04:
  "Raise minimum,
  drop the test,
  merely print a warning on older git and not refuse.").
  Only a Git whose release cannot be read stops the command.
  The constant does not follow the test image,
   which installs the distribution's current `git` package:
   it moves when the computers that use the wrapper have the newer Git,
   since an older one draws a warning at every command
   (issue 7252).
  The wrapper finds the real Git by walking `PATH`,
   skipping itself and anything that leads back to it:
   a link or a copy of the wrapper,
   its toolchain launcher (recognised by the `.launch` record beside it),
   and a script that starts the TypeScript wrapper.
  When `PATH` offers none,
  it uses the Git recorded for its commit service,
  with a notice (see "Install").
- `git-lfs` on `PATH`,
  only in a repository whose own Git configuration has `filter.lfs.*` or `lfs.*` keys.
- The scanner and the Markdown linter are linked into the executable and need no separate installation.
  Which linter release a wrapper release links is the crate's own `Cargo.toml` row named
  `monochromatic-lint` in its `[dependencies]` table,
  the one whose comment says it is the Markdown policy's linter linked in-process,
  pinned with `=` and resolved by the `Cargo.lock` entry of that name,
  so a wrapper's release note does not repeat it.

## Install

The crate is published on crates.io.
The repository installs it through [chromapm][chromapm],
which records the crate in `chromapm.plan.jsonc` and pins it in `chromapm.lock.json`.

`chromapm install` downloads the release archive of the crate's GitHub release when one exists for the host.
Otherwise it compiles the crate from source with the Rust toolchain.
`cargo install monochromatic-git-policy-cli --locked` compiles the same executable into `~/.cargo/bin`.

One archive carries one executable,
and an install places it:
`monochromatic-git-policy-cli`,
the wrapper,
whose modes also do the ZFS worktree route's root work
(`SPEC.md`,
"The single executable and shipped policies").
It is the file a caller runs as `git`;
root reaches its modes through the words `monochromatic-git-policy-cli zfs-root <mode>`
or through one root-owned file under the ZED history event's name,
and a machine that never mounts a ZFS worktree clone leaves the modes unused.

The root modes run these kinds of work:
no argument at all is the clone-mount sweep ZED's own start runs,
`boot-reconcile` is the boot unit's own checks and that same sweep and this boot's readiness,
`start-probe` is the root probe's arms and its record,
`shutdown-unmount` is the shutdown unit's verified unmount:
it withdraws this boot's readiness,
closes admission to new attaches,
and unmounts the mounts this boot verified,
which the gate's `ExecStopPost` runs,
and `holder-scan` is the all-namespace holder scan of one dataset under a nonce of its own,
which reads and changes nothing.
`adopt-worktree-parent` is the administrator's decision to record a replacement `.claude/worktrees` folder,
`record-checkout` records the checkout's path,
dataset,
GUID,
container and pool for the route,
and `mount-path-descendant` mounts one nested dataset at its own mountpoint beneath the recorded checkout.
The sweep and `boot-reconcile` are described in `SPEC.md` under the section on the sweep and the boot it reconciles,
and the guest arms that run them against a real pool are in the sweep arms section of `e2e/README.md`.
Both work with no configuration file:
the checkout is the one mounted ZFS dataset whose last name component is `monochromatic-git-checkout`,
the clone container is its sibling `monochromatic-git-worktree-clone-datasets`,
and the start probe's dataset is `nosnap/git-worktree-probe` in the pool that holds the checkout.
The [setup runbook](../../../doc/runbook/zfs-checkout-migration-and-boot-setup.md)
creates that dedicated dataset and its empty `@ready` snapshot.
Without it the startup result says `missing-source` and managed attaches stay blocked,
even after registering the checkout and writing the boot units.
A file that is present wins entry by entry,
and plan step 19's setup still writes the two dataset names into it.
A name that matches no mounted dataset,
or several,
is a refusal that lists what the mount table held rather than a guess,
and a mounted dataset inside the clone container is a managed clone and never the checkout,
so a name the account can create with its own delegation adds no instance.
Only the wrapper is linked,
and not as the installed file's own name:
link it as `git` in a directory that comes before the real Git on `PATH`:

```sh
# Run in the repository once per checkout, after the installation.
mkdir --parents .cache/monochromatic-git-policy-cli-bin
ln --symbolic --force "$(launcher exec -- sh -c 'command -v monochromatic-git-policy-cli')" .cache/monochromatic-git-policy-cli-bin/git
```

Never name a file `git` inside the tool's own `bin/` directory:
the account-wide tool exposure directory would then put that `git` on every `PATH`,
and every Git command would run through the wrapper.

The wrapper never starts itself as Git.
If every `git` after the wrapper on `PATH` leads back to monochromatic-git-policy-cli (the link directory comes alone,
or the real Git's directory is missing),
it falls back to the real Git that its commit service was set up with,
when the unit file of
the service (`monochromatic-git-policy-cli@.service` below `$XDG_RUNTIME_DIR/systemd/user`) names one in its `--git` option and that file
is an executable that does not lead back to monochromatic-git-policy-cli.
It then runs your command through that Git and writes one line on standard error that says so and which directory to
add to `PATH` to silence it.
This fallback is the coordinator's pick under the owner's delegation,
open to the owner's veto
(`doc/planning/cli-git-no-self-invocation.md`).
Without a usable record (no unit yet in this login,
or a unit that names the wrapper,
a launcher of it,
or a missing file),
it starts nothing and stops with exit status 2.
The message lists the `PATH` it read and every candidate with the reason it was skipped,
names the record when one was refused,
and says how to fix it:
install Git,
or put the real Git's directory (for example `/usr/bin`) on the `PATH` of the program that ran the command.
Every start of the real Git sets `CLI_GIT_STARTED_AS_GIT`,
so a monochromatic-git-policy-cli executable that a wrapper started as Git
(another release,
or a launcher without a record) stops on arrival with a message saying so;
a hook,
alias or editor that the real Git runs may still run an installed wrapper.
The rule and the incident behind it are in `doc/planning/cli-git-no-self-invocation.md`.

`PATH` shadowing covers only processes that find `git` through `PATH`.
An absolute path to the real Git,
a `PATH` without the link directory,
a GUI with an embedded Git library and direct libgit2 consumers bypass the wrapper completely,
including its policies.

There is no switch that forces one command or one repository through the native route,
and no plan for one:
the owner answered a request for such a switch (2026-11-10) with "No switch,
/usr/bin/git is it (Recommended)".
A person who wants a command to skip the wrapper's policies runs `/usr/bin/git` itself,
which is the same way out that the paragraph above describes.

## Records of the processes it started

The wrapper keeps one small file per command in `<common git dir>/cli-git-lock-holders/`,
naming the Git processes that command started,
so that a later command can prove that the holder of a lock file has ended and remove the lock.
A command reads only a few of them.
The commit service sweeps the whole folder once a day,
while no person waits,
and removes each record whose processes have ended.
One service sweeps at a time,
however many worktrees have one,
and its log says when the sweep began,
and how many records it read when it ended.
It keeps a record whose process number stands beside a lock in any worktree.
If it cannot look into every one of those Git directories,
because one cannot be read or holds more than 262,144 entries,
it removes no record.

A record that names another machine stays,
because nothing on this computer shows that its program has ended:
it may run in a virtual machine that shares the folder,
or on a computer that mounts it.
When this computer is set up again it gets a new machine ID,
and the records of before stay for that reason.
The service's log then says how many records each boot keeps.
If that boot is over,
write its ID on a line of its own into the file the log names:

```sh
# <common git dir>/cli-git-lock-holder-boots-that-are-over, with the boot ID from the service's log
printf '%s\n' '<boot ID>' >> .git/cli-git-lock-holder-boots-that-are-over
```

Write a boot only when every program of that boot has ended,
on whatever computer it was:
a lock of a program still running there could be removed.
The next sweep starts within a minute of the line being written,
where a commit service runs.

## Checking status in the background

For a shell prompt,
editor or file watcher that polls Git,
disable optional locks for that one command.

```sh
git --no-optional-locks status --short
```

If the caller can set only the child process environment,
set `GIT_OPTIONAL_LOCKS=0` for that child.
Both forms let Git report the working tree without taking the optional index lock,
and the wrapper then skips both the full lock walk and its own record write and index-lock lookup.
An ordinary `git status` no longer walks the Git directory for abandoned locks either:
it writes its own record and judges only its worktree's `index.lock` when that lock stands,
then lets Git take its optional lock or skip refreshing the index when the lock is held.
Other abandoned locks wait for a command that must take a lock.
For a [lost ZFS mount event](#which-zfs-events-run-a-sweep),
use an ordinary status call in the original checkout.
A background poll with the global option can skip the retry.

Leave the variable unset in your interactive shell.
An ordinary `git status` can save refreshed file information in the index.
That saves later commands from checking the same files again.
Commands such as `git add` still take the locks they need with either setting.

See [Which forwarded commands take no lock](doc/which-forwarded-commands-take-no-lock.md) for the checks.

## Commands

The wrapper adds one namespace to Git.

```sh
# Check or fix the whole repository, or the named pathspecs.
git monochromatic-git-policy-cli check --all
git monochromatic-git-policy-cli fix -- docs/ README.md
git monochromatic-git-policy-cli check --all --policy final-newline
# What needs a person about this repository and machine, first; the rest counted.
git monochromatic-git-policy-cli doctor
# Every line, passes included.
git monochromatic-git-policy-cli doctor --every-line
# Whether the commit service answers, and finish the batches an earlier release's service left open (see below).
git monochromatic-git-policy-cli service status
git monochromatic-git-policy-cli service settle-earlier-batches
# Stop the commit service units of worktrees that no longer exist (see below).
git monochromatic-git-policy-cli service stop-units-of-removed-worktrees
# Convert the main checkout into a btrfs subvolume (preview first); see the section below.
git monochromatic-git-policy-cli migrate-to-subvolume --dry-run
git monochromatic-git-policy-cli --help
```

The wrapper never starts its own executable,
never writes shell text or scripts,
and explains a failure from the parent process that owns the child (see `doc/planning/cli-git-no-self-invocation.md`).
A Clippy rule bans `std::env::current_exe` and `src/checking_the_source_tree_against_the_rules/no_self_invocation_tests.rs` scans the source for the rest;
nothing is on its exception list that starts the wrapper.

Exactly one scope is required:
`--all`,
or pathspecs after `--`.
`check` and `fix` read the worktree files the scope selects,
unstaged changes included;
a commit or a push checks the staged or committed content instead,
so a violation that exists only in the worktree fails `check` but not a commit that leaves it unstaged.
`--policy <id>` limits the run to one policy and may be repeated.
A selected policy that is off stops the run with exit `2`,
because it would check nothing and read as clean:
a `config-invalid` event on standard output names the policy
and the `monochromatic-git-policy-cli.config.jsonc` key that turns it on
(`"policies": { "<id>": "error" }`,
or the value the file now sets to `"off"`).
This holds for the four older optional policies as well,
which used to exit `0` with no output in that case.
A selected policy that is on but does not run for the command is refused the same way,
with the command that does run it:
`fix --policy mono/catalog-specifiers` stops with exit `2` and points to `check`.
Without `--policy` an off policy is skipped without a word,
and so it is when a commit,
an add or a push runs.
Events are JSON lines on standard output.

`git monochromatic-git-policy-cli service settle-earlier-batches` finishes the batches that the commit service of an
earlier release (the program was called `cli-git-native` and its units `cli-git@<instance>`) accepted for the worktree
it runs in and left open,
for example after a logout or a kill,
so that the person's index shows the landed commit again.
It takes no options and acts on the current worktree only.
**It is safe only when no wrapper of the earlier release is in use in that worktree at this moment**:
such a wrapper sets its commit service up again and can start the earlier helper while the command runs,
and two services could then settle one batch.
Before it acts,
the command checks that no socket of the earlier units listens and no earlier helper runs;
when one does,
it settles nothing,
says which one it is,
and says what to stop for that one:
this worktree's earlier units,
or the single service of the first releases (`cli-git.socket` and `cli-git.service`),
which serves every worktree.
A running program whose command line carries `--journal` with a folder the check cannot look up
(an unrelated tool can carry the option too) also holds the command back,
because it cannot be ruled out as an earlier helper;
the message then names that program by process ID and executable path,
gives the folder and the system's answer,
and says how to go on:
wait for it,
stop it,
or run the command again after it ends.
A word that is an absolute path to a folder that is not there is the one exception:
such a folder holds none of the worktree's batches,
so the program holds nothing back unless the path names one of the worktree's earlier journals,
which is how a starting helper is recognised before it makes that folder,
or the same command line names this worktree's instance (the 32 hexadecimal digits of its commit service).
The earlier release's unit started a helper of one worktree with that instance,
so a program that also names it is read as that helper:
a link in the journal spelling it was given may have been removed after it started,
while the folder it writes is still there with the batch it may be finishing.
A word that resolves to a folder that is there and is no earlier journal's holds nothing back:
the program writes its batches in that folder.
Its other arguments are never printed or logged,
because any of them can be a secret.
It offers to wait for a helper's idle exit (three hours after its last client) only when no socket is left listening,
because a listening socket starts the helper again and does not stop by waiting.
When the checks pass it says the condition above on standard error,
then finishes the batches that landed,
one line each on standard output,
and leaves the intent of a batch that looks as if it never landed on disk.
A batch it could not examine (Git gave no answer,
for example because its repository is gone) is named in that output,
stays on disk,
and makes the exit status 1.
The command also refuses,
changing nothing,
when it cannot write that condition to standard error.
Nothing runs it by itself,
and a commit never waits for it.
`git monochromatic-git-policy-cli doctor` says on standard error how many such batches the worktree has and names this command.

Each worktree has a commit service,
at an address named by a hash of the worktree's own Git directory (`<hash>.sock`).
The service exits only three hours after its last client,
so the service of a worktree that was removed would run on;
while it serves it asks once a minute whether its worktree is gone and ends when the filesystem proves it,
even when the folder that held the repository was left empty.
When the wrapper serves `git worktree remove <path>` (the subvolume destroy,
Git's own removal run as a child,
or the removal of a slot a whole managed clone is bound to),
it reads the worktree's registration first,
and once the removal ended well and the registration is gone it stops that worktree's socket unit and then its service
unit through the user manager,
never by killing a process by name.
A removal Git refused leaves the units alone,
a worktree that never committed costs the removal no question to the manager,
and a manager that cannot be reached is logged and never fails the removal.
Two forms are not seen afterwards because the process becomes Git
(`git worktree prune`,
which the wrapper reads before forwarding only to keep a managed clone's pointer,
and a `git worktree remove --force` the wrapper does not serve because the worktree is no subvolume
or its mount lacks the option),
and a worktree deleted without Git leaves its service too.
Those leftovers end at the first connection,
when the service starts and finds the worktree gone,
or when the command named next runs.
The pool of finished private repositories that worktree's commits filled is not a service:
no service runs it,
and the next wrapped command in the repository removes it (see "State on disk").
`git monochromatic-git-policy-cli service stop-units-of-removed-worktrees` ends those:
it takes no options and looks at every instance of the account,
not at one repository.
Each service writes the Git directory of its worktree into a note beside its address
(`$XDG_RUNTIME_DIR/monochromatic-git-policy-cli/<hash>.git-dir`),
which lives as long as the instance's own files do;
the note also records the device and unique mount number of the filesystem the Git directory stood on,
so the service,
the survey,
the sweep and `doctor` prove a deleted repository gone from an empty folder alike;
the retry plans and the state-folder cleaning keep the old proof,
so a repository its owner moved away from a folder left empty keeps its waiting pushes;
for a unit set up before that,
the `gitdirHex=` line of a record in the service's journal names the worktree,
and a journal that outlived both is mapped by a note of its claim watch,
which names a Git directory only for the instance whose journal holds it.
Every one of those texts counts only when it hashes to the instance.
The command stops only an instance whose Git directory is missing and whose repository is proven gone:
the nearest directory above the Git directory that exists proves it deleted when it is the root of a mounted filesystem or holds other entries
and is not a folder that drives are mounted in (such as `/mnt` or `/run/media/<account>`),
and an empty one proves nothing unless the instance's note records the mounted filesystem the Git directory stood on
and the empty directory is on the same local disk filesystem instance (its device number and unique mount number agree,
and the mount table's type is in the one list of local file systems);
a drive that is not mounted,
a remounted filesystem with another number,
a bind mount and a remote or user-space mount whose storage is gone (mergerfs,
sshfs,
virtiofs) all keep waiting
(the service and stop of units use this proof,
while the pushes waiting for a new try keep the old one without the remembered filesystem,
`src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/unreachable_git_dir_proven_gone.rs`),
says which worktree each stopped instance was,
and names an instance that maps to nothing without touching it:
one whose socket file or note still stands may have a service running,
and one whose journal is all that is left has no service and no command of the wrapper to stop,
so the command says the folder the journals are in and that a person can remove one by hand after looking,
and `doctor`'s note says the same.
A stopped instance's note and socket file are removed,
because the socket file of a stopped service stays where it was,
and a file that stayed would count the instance again.
Its journal goes with them when it holds nothing else and no client of the instance can still read it:
the records of the batches that landed,
once they are older than the longest a client that lost its answer can look,
an empty landing record,
the repository the service remembered for its rules warm (`rules-repository`,
and the `rules-repository.new` staging copy a kill left before the rename),
and a claim watch note naming a repository whose work directory is gone are the memory of a service that will never run
again,
while a batch that did not land,
a landing that was in flight,
a record that was written and not published,
the pushes it was still to try again,
a claim watch note naming a repository that still holds the work directory a look reads,
and a file or folder this release does not know keep the whole journal,
and the command names the entry it kept it for.
The remembered repository names a repository and no record of a commit,
and a claim watch note points at the work directory of the repository it names
(`<Git directory>/monochromatic-git-policy-cli/work/pending`),
so a note naming the removed worktree,
or one whose repository is gone,
leads the only service that read it,
the removed worktree's own,
to nothing.
The command reads the journals as well as the note and the socket file,
and names each journal it removed with its folder,
so the journals that an earlier removal kept are cleared by a run that finds no unit beside them.
A journal it keeps is named on standard output as a removed one is,
with the worktree it belonged to and its folder,
so a run that kept a journal never says on standard output that no unit or journal belongs to a removed worktree
while standard error explains the one it kept.
A journal that stays only for the clients that may still read it,
or for a service the manager does not yet report gone,
keeps the note and the socket file too and is not named:
nothing in it is the person's business,
and the next sweep removes it once both are over,
so until that sweep runs `git monochromatic-git-policy-cli doctor` counts the instance and names this command.
A refused stop is named with the reason and makes the exit status 1;
running the command again tries it again.
It starts nothing,
nothing runs it by itself,
and no unit it concerns is enabled for login.
Nobody has to run it for the journals to go.
A serving service also removes what gone worktrees left in the state folder,
at most 500 folders in a pass and at least a minute between passes,
in a background job at idle disk priority.
It keeps a folder that still owes something (an unfinished batch,
a push that will be tried again,
a record it does not know) and says once in the journal which and why.
The folder of a Git directory that is missing and not proven deleted,
as on a drive that is not mounted,
goes only when nothing would be lost if the drive came back and nothing in it was written for a day
(see "What the state folder keeps,
and when it goes" in `SPEC.md`).

A service that finds its own worktree or repository gone stops its own socket and serves nothing,
so those leftovers also go at the next sweep,
without anyone running the command for that worktree.
It asks the same question of the same note and journal records,
when it starts and then once a minute while it serves
(a removal by another Git takes the worktree while its service is running,
so no start of that service ever comes),
and it asks it before the after-commit work counts itself busy:
a plan kept for a push waiting for a new try counts the service busy,
so a service asked only after that count never asked at all and kept retrying a repository that was gone.
The pushes it kept for that repository end with it,
and one line in the journal names the branches that will not be tried again;
a plan of a repository that is still there stays.
It stops its socket with the stop mode that leaves the units requiring it alone,
keeps the journal,
the note and the socket file,
and ends with status 0.
It never removes its own journal:
its after-commit task writes the note of a repository to look at and the plan of a push to try again,
on a thread of its own and from jobs of the blocking pool,
so a write that lands between a listing of the journal and its removal would be taken with the tree.
The sweep above removes the journal once the manager reports its service gone,
and until then `doctor` counts the instance the note still names.
Its own end is what stops its service unit,
so it never asks the manager to stop the service it is,
and a failure status would make `Restart=on-failure` start it again.
`git monochromatic-git-policy-cli doctor` says on standard error how many removed worktrees still have units,
how many journals are all that is left of an instance,
naming which can be removed by hand after looking,
and it names this command.

A removal through the wrapper stops the worktree's units and asks the manager whether the service's processes are gone
before it removes the journal that service writes,
because a stop answers when the job is queued:
a service that is still going keeps its journal and the files that name the instance,
and the next sweep finishes when it is gone.
The wait for that answer is two seconds (`SERVICE_GONE_AFTER_A_STOP` in `src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`);
a service that outlasts it costs the removal no more than the kept journal.

`git monochromatic-git-policy-cli doctor` takes one option,
`--every-line`,
or none.
Without it the report prints what needs a person first,
with what to do,
and counts the rest at the end under one line that names `--every-line`:

- A check that passed is counted by its name.
- Two answers are unknown for every healthy clone and are counted with their reason:
  `slot-identity` for a slot its own mounted clone hides,
  and `holders` for a clone nobody asked to unmount
  (only an unmount request makes the root handler scan for holders).
  Every other unknown and every finding is printed.
- A recorded slot folder that is gone is told apart by the slot's records.
  A finished removal (`<slot>.retired`) and an add that was cut off (`<slot>.capture` with no clone bound) are counted.
  A cut-off add whose sweep proved no clone,
  snapshot,
  registration,
  mount or folder was left is a passing check with that proof,
  its `<slot>.swept` mark standing in place of the records it replaced.
  A folder neither accounts for is printed:
  it can mean lost work.
  A slot that Git still registers,
  that has a binding or that a process claims is never counted this way.
- Ordinary Git worktrees,
  live claims,
  the clone record folder's tally,
  Git LFS shims,
  a file system monitor that is off as decided,
  the size of the saved discarded copies and a filesystem section that asks for nothing are counted.

The exit status does not tell whether something needs a person.
It tells only what the hooks listing below says,
because setup findings never changed it
(`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
"What doctor checks and prints":
"Setup findings go to standard error and do not change `doctor`'s exit status"),
and a script may rely on that.

It scans `<git-common-dir>/hooks` and the directory a configured `core.hooksPath` names,
and prints the path of every traditional hook it finds,
one per line,
on standard output:
each executable regular file and each symbolic link,
except names ending in `.sample`.
A hook file that is byte for byte the shim git-lfs writes for its own name is not listed there:
it is explained on standard error,
with its path,
as normal and harmless (git-lfs writes these files again whenever it cleans a file in a Git the wrapper did not start;
the wrapper does the LFS upload itself and never runs them;
delete them or leave them).
It exits 0 when it finds none or only such shims,
1 when it finds any other hook,
and 2 when it cannot locate or read the repository.
Traditional hooks are not supported,
so a script that still checks something should become a monochromatic-git-policy-cli policy under `policies`.
It also lists the hooks configured with `hook.<name>.event` (one `hook.<name> (events: ...)` line each,
exit 1) and notes a `hooks` key in `monochromatic-git-policy-cli.config.jsonc`,
which is accepted for older files and ignored.
A commit does not scan for traditional hooks:
it only warns when the configuration sets `core.hooksPath` or defines hooks,
which it already knows without any extra file system access.

The doctor also says whether Git's own fsmonitor is off,
on standard error and before the filesystem section
(see "Git's own fsmonitor"):
one line when `core.fsmonitor` is false or unset,
and a finding with the file,
the scope
and the command that turns it off when it is on.
It never changes the exit status and never writes configuration.

The doctor also names the records of owed index updates the repository's own Git directory holds,
one line each on standard error.
A record whose own `gitDir` is another directory was written by a checkout that stood elsewhere,
and the line says whether that place still stands;
a record of this worktree's own Git directory is settled by that worktree's next commit or by its commit
service when it names the worktree's own index,
by that same service when the index file it names is gone and the branch already holds its landing,
and only by a command working in that index when it names another index file.
Every line names the batch,
the branch and the record's file,
and says that removing the record forgets which index entries its landing left.
It is informational:
no record is removed or changed,
and the exit status never depends on it.
A repository that wants the doctor to go on naming a record whose index file is gone sets
`keepOrphanedOwedIndexRecords: true` (see "Configuration").

The doctor also summarizes the failed work records of the repository's work queue:
one line for each kind that failed lately on standard error,
with how many failed and the reason that repeated most,
and no record is listed one by one or changed.
A record counts as lately while it is younger than the time a finished record is kept,
`A_FINISHED_RECORD_IS_READ`.
The exit status never depends on it.

The commit service also removes finished work records from the queue's `done` folder
once no reader of their kind still needs them:
each kind's age is named with its reason in
`src/the_background_commit_helper/after_commit_work_of_the_service/finished_work_records_that_go_in_time.rs`,
a slice of a few thousand records at a time with a lowered disk priority,
and a record settled in this boot is aged on the monotonic clock reading it carries,
so a wall clock that steps forward removes nothing a command still waits for.

The doctor also reports each push this worktree queued and no service has claimed,
with the same words a command prints for it,
read from the queue and its claims without waking a service,
settling a record or changing anything:
when a push of this repository runs it names that push's branch and the last sign of life of its service,
when no push runs and a service process of this repository is alive it says the service has not taken the push up yet,
and otherwise it says no service has looked at this repository since the record was written,
with `git monochromatic-git-policy-cli service status` and a push the person makes as the ways forward.
The exit status never depends on it.

The doctor also names registered worktrees outside the repository's worktree place,
one line each on standard error,
when the repository lists `worktree-place` and does not set it to `off`
(see "Policies").
Each line names the worktree,
the place,
and the `git worktree move --` and `git worktree remove --` commands that would move or remove it.
Nothing is moved and nothing is refused,
and the exit status never depends on it.

The doctor also names each unfinished ZFS add that the commit service tried and could not settle,
one line each on standard error,
beginning `zfs: unfinished add:`,
with the whole reason and the command that removes it.
A cut-off add record whose clone,
snapshot,
registration,
mount and folder are all gone is removed by itself with one line in the service journal,
leaving its `<slot>.swept` mark in place of the records it took;
`doctor` then passes that slot with what the sweep proved instead of reporting a missing folder;
the next add that registers the slot name removes that mark,
whichever way it copies the worktree;
where that sweep cannot settle a record it writes its reason once,
which `doctor` shows as a line beginning `zfs: cut-off add:`.
It reads the add's records alone,
changes nothing,
and the exit status never depends on it.

After the filesystem section the doctor prints one line,
`repository link: <message>`,
when the file `~/.config/monochromatic-dev/repository-link.json` exists (the move of the repository to the 860 drive recorded it):
the same plain message `repository-link-check` prints (ready,
the drive is not mounted,
a real folder replaced the link,
and the others).
It is informational too and starts no program;
a machine with no such file gets no line.
Every Git command whose paths lie under that repository link,
its approved root or the renamed old copy is checked the same way first,
and a link that is not usable stops it with that message and status 128 before Git prints its own error;
with the file absent the check costs one failed open.
A file that is there and cannot be used does not stop the command:
the wrapper says so on standard error,
once for that command.
The entry gate and the startup step each read the file and neither reads the other's answer,
so the reason that was said is kept for the process (`SAID_WHY` in `repository_link_gate.rs`)
and said again only when a second reading gives a different reason,
which is a second fault and reads as one.
A process of the wrapper is one command,
so once for a process is once for a command.
The processes here that answer more than one command,
the commit service and the clone mount handler's modes,
never say that sentence:
`main.rs` chooses each of them before the wrapper's entry runs,
and nothing of them reads the identity file.

The doctor prints a filesystem section on standard error for the main checkout of the repository Git selects.
With `-C` or `--git-dir`,
and from a linked worktree,
this section still describes the main checkout.
A bare repository has no checkout.
The section is informational and leaves the exit status unchanged.
It reads `statfs`,
the checkout's inode number,
`/proc/self/mountinfo`,
`/run/ostree-booted` and `/proc/cmdline`.
Every line of the section after the first is indented,
and the first begins with `git monochromatic-git-policy-cli doctor: filesystem:`.

The section distinguishes five cases.

- On ZFS,
  an eligible `git worktree add` under `.claude/worktrees/<name>` on the configured `monochromatic-git-checkout` dataset
  takes a snapshot of the checkout and mounts a clone of that snapshot.
  The separate ZFS checks describe the current setup.
  The ordinary file cloning path needs both files in the same dataset and block cloning support.
  A mounted clone is a separate dataset.
- On overlayfs the wrapper can clone file data inside the same overlay.
  A btrfs snapshot of the underlying filesystem is unavailable from inside the overlay.
- For an ordinary directory on btrfs the section explains how making it a subvolume can help.
  The design measurements in `doc/planning/cli-git-btrfs-worktree.md` put the median time at 0.35 to 1.09 seconds for snapshots
  and 2.1 to 2.7 seconds for Git's checkout.
  Review `git monochromatic-git-policy-cli migrate-to-subvolume --dry-run`
  before using `git monochromatic-git-policy-cli migrate-to-subvolume`.
- For an existing btrfs subvolume the section explains how the wrapper adds and removes worktrees there.
- For other filesystems the section describes Git's checkout and the XFS exception.
  A clean worktree on XFS with reflink support can share file data.

On btrfs it also checks the mount option `user_subvol_rm_allowed`,
which lets a regular user delete a subvolume in one call.
When it is absent,
the doctor prints the command to set it,
for the host it finds:
`sudo mount --options remount,user_subvol_rm_allowed <mount point>` until the next boot;
on an ostree or bootc host,
for the filesystem the kernel command line configures (the one mounted at `/sysroot`)
with exactly one `rootflags=` word on the running command line,
`sudo rpm-ostree kargs --delete=rootflags=<old> --append=rootflags=<old>,user_subvol_rm_allowed` (delete and append,
because the value contains `=` and libostree splits each argument at the first `=`,
which makes `--replace` read the old value wrongly),
then a reboot;
for any other filesystem,
or on a conventional host,
an `/etc/fstab` entry (or a systemd mount unit) for it.
Nothing is run for the person.

The former `trust`,
`untrust` and `status` commands are retired.
Configuration is data,
so nothing needs approval.
They print an explanation and change nothing.

### A managed clone's slot while it is unmounted, moved or pruned

When the ZFS clone route made a worktree,
the slot under `.claude/worktrees` is fixed,
and the wrapper answers the commands that would treat an unmounted clone as an empty folder
(design:
`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
"Unmounted,
pruned or moved worktrees";
`SPEC.md`,
"Unmounted,
pruned and moved ZFS worktree clones").

`git worktree move` is refused for such a slot whether the clone is mounted or not,
because the route derives a slot from the clone dataset's name,
so renaming the folder would leave the record and the Git registration naming different paths.
While the clone is mounted the kernel refuses first (`Device or resource busy`);
while it is unmounted Git's own move really moves the registration,
and the wrapper's refusal is the only protection there.
The message says the slot is fixed,
that nothing was moved,
and that moving the work means removing the clone first,
which `git worktree remove` of the slot does.

An interrupted add can leave a clone unmounted while the folder holds just the Git pointer.
After the binding records the clone,
that state still belongs to managed removal.
The add can resume.
An ordinary removal keeps the folder and registration because the clone's contents cannot be checked there.
Use one force only when you intend to discard the clone and its contents.
The usual identity and holder checks still apply.
When files lie in that bare folder below an unmounted clone,
`git worktree remove <slot>` and `git monochromatic-git-policy-cli cancel-worktree-removal <slot>`
move everything except the `.git` pointer into one new kept folder under `.claude/cli-git-trash`
and name that folder in the message,
then request the mount and wait with a bound before going on.
Nothing moves while a process works in the folder or when the move cannot be one rename on one filesystem;
the message then says so and nothing was changed.
The kept folder says it is a kept trash with no recorded entries,
so the scan on Git commands does not name it again,
the trash service leaves it alone,
and `doctor` names it once for a person to remove.
Both commands hold the slot's claim while they move the entries and ask for the mount.

`git worktree remove` of a slot the binding record proves is a whole worktree removes that clone,
whatever options the command carries (`-f -f` and every other spelling Git accepts,
and the global options before `worktree` read by Git's own table:
`-c`,
`--no-optional-locks`,
`--git-dir` and `-C <a Git directory>` skip none of them),
because Git's removal would delete the registration and the slot's underlay folder,
which holds the pointer the add kept for `git worktree prune`,
and the clone dataset with the checked-out files would then be reachable by nobody
(`SPEC.md`,
"Removal of a ZFS worktree clone").
The worktree a spelling names is the one Git's own list holds,
so a slot whose folder a person moved aside or deleted is read too,
because its registration and its binding record still name it,
while a path whose folder is gone and which Git's list does not hold stays Git's own refusal.
The force each spelling carries is counted the way Git counts it
(`-f`,
`--force`,
a cluster such as `-ff`,
`--force` repeated,
any prefix of `force`,
and `--no-force`,
which sets the count back to zero),
and it decides which refusals the run passes.
The add records the storage pool's persistent identifier in `poolGuid`.
Compare `git monochromatic-git-policy-cli doctor` with `zpool get -H -o value guid <pool>`.
The root dataset has the same name and a different GUID.
A record written by a build that stored the root dataset's GUID can therefore fail the removal proof.
With zero or one force the proof stops on a mismatch.
Keep that worktree and check the pool,
checkout and clone before deciding what to remove.
A second force authorizes removal from live evidence and can discard work.
It does not repair a record.
The [pool identity check](doc/zfs-pool-and-root-dataset-identities.md) gives the diagnostic and the guest evidence.

The owner answered on 2026-11-28 that two forces pass every refusal this removal has
and that one force passes the states the removal can answer for itself
("Two force does everything.
One force - you pick.",
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`),
and the answers of the same day keep three refusals under two forces
and decide that force ends the holders a clone has.
What this tree does today,
count by count,
and where it differs from that record:

- two forces read this account's holders of the clone and make every refusal that read can make,
  and only then delete a person's lock file and run the removal,
  so a refusal at that read leaves the lock where the person wrote it;
  every stop after the deletion names the lock it left gone,
  and so does the line a hand-over to a child of its own session prints,
  because the report that names it is written only by a removal that finishes;
  a stop before that deletion says nothing about the lock,
  which stands where the person wrote it;
  they replace a lineage proof that failed with the pool's own answer,
  and destroy the dataset the slot's record names even when the pool's answer does not match the record.
  They also go past a destruction plan that cannot be read and a clone an earlier unmount left on the staging folder,
  which is the same pass one force makes.
  A clone the pool answered with another GUID under the record's name finishes here:
  the removal names the clone the handler names,
  destroys the one snapshot that clone's `origin` property named once the clone's head is gone,
  wherever that snapshot stands in the pool,
  when no other clone is made from it,
  keeps the checkout's other snapshots,
  and prints the dataset it destroyed with both GUIDs,
  in the report and in the sentence that stops a run after that destroy.
  It also prints which snapshot of the checkout went,
  or which one stood and why,
  in the same words the origin cleanup uses:
  a snapshot another clone is still made from stands and is named with the count that pins it,
  and a snapshot the pool refuses stands and is named with the pool's own refusal.
  The owner answered on 2026-11-28 that the snapshot is destroyed wherever it stands,
  knowing that a clone someone made by hand from a snapshot of another repository,
  or of their own data,
  loses that snapshot for good.
  Issue 6673 records that the handler does not finish an unmount of a clone standing on its staging folder.
  The live proof two forces use runs the record's four proof checks,
  and the two it reads by judging the pool's own list refuse at every count:
  a snapshot created at or before the clone's own transaction group refuses as history the clone inherited,
  naming that snapshot and both groups,
  and an object the origin-side inventory the add recorded also holds refuses as a hit on the origin side,
  naming that object and its GUID.
  A clone whose identity differs therefore goes only with the snapshots it made itself;
- one force goes past Git's own cleanliness refusal (the worktree at the slot is not proven clean,
  whichever kind stopped the proof,
  which Git itself refuses only while the count is zero,
  `builtin/worktree.c`'s `if (!force) check_clean_worktree(wt, av[0])`),
  and past a destruction plan that cannot be read,
  and past a clone an earlier unmount left on the staging folder where the record's GUID proves it;
  issue 6673 records that this release stops at the second of those passes.
  A plan whose own bytes cannot be read is gone past by one force,
  and a plans folder this route cannot make or a plan it cannot publish refuses,
  which no force count passes,
  and its sentence says so.
  It refuses a person's lock and a clone the wrapper cannot prove,
  each naming two forces,
  the lock's sentence naming `git worktree unlock <slot>` as well;
  it also refuses at a bookmark no live snapshot and no plan line explains,
  naming every such bookmark and `git worktree remove --force --force <slot>`,
  and two forces pass that refusal,
  the report of such a removal naming each bookmark that went with the clone's head;
- no force refuses the cleanliness refusal and the two states the answers added,
  and it refuses the removal of a clone unmounted from its slot,
  because nothing reads whether that clone's worktree holds changes;
  that refusal names the one force that passes it,
  and a removal that resumes its own plan goes on,
  because its first run read the clone while it was mounted;
- every other refusal of this removal refuses at every count:
  the three of 2026-11-26,
  which are a mount no record names,
  a record of another path,
  and a mount table nobody could read,
  a record that cannot be read,
  the slot's claim,
  every read of the pool,
  an unreadable plan whose clone the pool no longer has,
  the deferred-origin checks and the holder scans,
  the settle and the removal's own records.

Without force the wrapper checks for local changes before it writes anything.
For a newly created worktree,
a file and its index can have timestamps in the same second.
The wrapper can use the original index timestamp when all recorded file details still match
and both file times precede the index by at least one clock tick.

If the wrapper cannot verify a file because a filter such as Git LFS may change its bytes,
run `git -C <slot> status` in the original checkout with the worktree path in place of `<slot>`.
Review any changes before retrying removal.
A clean status can refresh the index without changing what is staged.
The wrapper leaves the worktree in place if it still cannot verify the file.

The sentence a person reads is chosen by the kind the proof answered,
so a worktree with nothing modified in it is never told it holds modified or untracked files,
and each kind names what a person ends it with:

- a merge,
  a cherry-pick,
  a revert or a sequence of picks is in progress:
  the sentence names that operation and the command that ends it,
  such as `git -C <slot> merge --abort` for a merge;
- another Git command holds the slot's index lock:
  the sentence says so and asks for the removal again once that command has finished;
- an entry is marked skip-worktree or assume-unchanged:
  the sentence names the flag and `git -C <slot> update-index --no-skip-worktree` or
  `git -C <slot> update-index --no-assume-unchanged`;
- an entry is an intent-to-add entry or the index holds a staged change:
  the sentence names that state and the command that commits it or takes it out of the index;
- an entry is an unmerged conflict:
  the sentence names the conflict and the abort of the operation that made it;
- a submodule stands in the index or in the commit:
  the sentence says nothing here reads what the submodule's own worktree holds;
- the worktree's own Git directory holds a `modules` folder:
  the sentence names that folder,
  which is where `git submodule update` keeps each submodule's own repository,
  and says to copy each repository out of it first,
  because the force that passes the refusal takes the folder with the registration;
- the proof cannot be made at all,
  because the index or the object store has a layout the reader does not know,
  the repository is shallow (the sentence names `.git/shallow` and `git fetch --unshallow`),
  or a replace ref or a graft moves the commit:
  the sentence says the removal could not prove the worktree clean and gives that reason,
  with `git -C <slot> status` as what a person reads next;
- a tracked file changed,
  an untracked file no ignore rule covers is there,
  or a recorded time no longer proves anything:
  the sentence names that state.

Each of those sentences ends with `git worktree remove --force <slot>` as the one force that passes it,
and says that nothing was removed and Git did not run.
A removal without a force refuses at least what Git's own removal refuses.
Which of the states Git's own removal deletes without one are passed here is the owner's answer:
four of the nine issue 6689 measured,
which are a worktree in the middle of a bisect,
one whose rebase stopped at an `edit` or an `exec` step with a clean tree,
one whose `HEAD` is unborn,
and one whose repository keeps its references in reftable tables.
A person reaches those four by `git bisect start` or a rebase stopped at an `edit` or an `exec` step inside the clone,
by `git checkout --orphan` inside the clone and then emptying the index,
because Git leaves every file staged there and both proofs refuse a staged file,
and by a repository made with `--ref-format=reftable`,
because `git refs migrate --ref-format=reftable` refuses a repository that holds a worktree.
The other five stay refused even where their files are clean,
as an unpopulated gitlink's are,
in the kind's own words,
and they are an assume-unchanged entry,
a skip-worktree entry,
an unpopulated gitlink,
an untracked file that `status.showUntrackedFiles=no` hides,
and an `index.lock` another Git command holds.
A `modules` folder in the worktree's own Git directory is refused by Git itself before it reads any gitlink,
because each submodule's own repository stands there,
with whatever you committed in it and pushed nowhere else,
so a worktree that once populated a submodule and then went back to a commit that names none is refused as well,
even though its files and its index are clean.
Copy each repository out of that folder first,
then run the removal with `--force`,
which takes the folder with the registration exactly as Git's own forced removal does.
`SPEC.md`'s passage "Which states a removal passes without a force" is the one place that spells each of them out.

One state neither list carries is an ignored file,
and a removal takes it with no word at either count:
Git's own cleanliness proof runs `git status --porcelain --ignore-submodules=none`,
which lists nothing an ignore rule covers,
and the delete that follows takes the whole worktree recursively,
and this route destroys the clone whole and reads no ignored file to refuse it.
So an ignored `.env` holding work goes with a `git worktree remove` without a force,
with nothing printed and status `0`,
exactly as it goes with Git's own removal.
No record of this project refuses an ignored file,
and one that did would be a new decision:
the owner's answer of 2026-11-29 covered the nine states issue 6689 measured and no file an ignore rule covers.
Copy out of the slot whatever you keep in an ignored file before you remove it.

A holder is ended by no force count:
the stop points below cancel the removal and put the clone back,
which the round that would pass a holder has not built.
The state and evidence in a removal notice describe the slot before that attempt.
Stay out of the worktree until the command finishes,
including when it resumes a previous attempt.
If the command is interrupted,
check `git monochromatic-git-policy-cli doctor` before retrying.
Any unmount the handler serves ends the slot's record after the unmount,
whether a removal or the account asked for it,
because root cannot tell the two apart;
the account gains nothing a fresh name would not give it,
since root reaches the folder only through the walk that follows no link and crosses no mount.
The end runs after the answer to the request and still under the slot's claim,
and only once the live slot folder is the one the record names.
The compare that refuses a folder put in place of the recorded one holds while the record stands,
from the first observation that publishes it to the unmount that ends it;
after the record has ended,
a replacement folder at that name is recorded on first observation and root mounts there inside the checkout.
A removal killed between the unmount and the end of the record leaves the record standing,
and that one name gets an ordinary checkout until a removal that root serves ends it.
The same removal run again does that:
root finds the clone mounted nowhere,
answers the unmount as done and ends the record (issue 7217).
A record whose folder is gone without such an unmount,
including one an earlier release left,
can still stand after its worktree folder has gone.
The doctor lists every missing path.
The first missing folder with a matching record gets the recovery instructions for that report.
A missing folder alone cannot confirm a successful removal.
Keep the record.
Choose a fresh name for a new ZFS clone.
Reusing a free recorded name takes the reflink or ordinary Git route.

The command says the removal runs before it runs:
one line naming the slot,
that a whole managed clone is bound to it and that Git does not run,
with the slot's state,
its dataset and the one next safe action beside it,
is written to standard error before the removal's first step,
so a person waiting at a terminal can tell a removal that runs from one that hung,
and a kill leaves a line saying a removal was running.
A terminal that refuses the line does not keep the removal from running,
and neither does one that stopped reading it:
the line goes to the crate's own stream of standard error,
which writes it on a thread of its own and waits for it no longer than a notice's ceiling of 250 ms,
so a reader that takes none of it costs the person that line and never the removal.
The removal then takes the slot's per-slot claim,
proves the lineage,
makes the folder the handler's unmount binds,
files the `unmount` request and waits for its verified answer,
both under the clone's GUID as the pool answers it for the name the add's record holds,
which is the GUID the handler opens that folder for and files its receipt under,
writes the destruction plan,
and without force checks the fresh all-namespace holder scan after the unmount:
a holder that uses the clone cancels the removal,
while a holder that has only the mount leaves the plan's head `owed`,
settles the Git registration and removes the folder and Git entry at once,
removes the binding and inventories while keeping the plan,
sends no snapshot request and prints one line saying the space is freed later and what it waits for.
With no holder-only stop it sends the clone's own snapshots in requests split by one 64 KiB budget,
with a fresh all-namespace holder scan and the marked-origin check before each,
then destroys the head,
attempts the origin cleanup,
settles the Git registration and removes its own records.
A settle with no force of its own,
such as the one a forwarded command makes from a standing plan,
keeps a registration's `modules` folder rather than delete a submodule's own repository,
and says so with the folder named.
Its report says what was destroyed,
what went with the head,
what the origin cleanup did and what a person still has to do,
in the same invocation.
Before asking the handler to unmount a clone,
Git prepares an empty `~/.cache/monochromatic-git-policy-cli-staging-<guid>` folder and its claim.
The handler unmounts the clone at its slot and no longer binds or moves a mount onto that folder.
The folder and claim stay because the wrapper's cleanup,
its notices and `doctor` already own
that surface for a removal attempt and for any staged mount an earlier release left under `~/.cache`.
It records the request and removal attempt in the common Git directory.
A removal can finish an interrupted staged unmount an earlier release left in that same folder.
Git leaves an older folder without a claim alone.
The attempt marks its claim ended when it returns without removing the clone,
so the next `git worktree remove` takes over a claim a service attempt left,
even while the service runs on.
A claim whose attempt is still at work refuses the next removal,
names the owning process and claim file,
and says to wait or to end this checkout's background commit service with `git monochromatic-git-policy-cli service stop`.
A service killed at any instruction leaves a claim whose process is gone,
which the next removal takes as before.

Git removes the empty folder,
record and claim only after it verifies the handler's answer and checks for mounts.
An open file can force Git to put the clone back.
Close the file before retrying removal.
What a removal prints about another clone's staging folder treats an ended service attempt as an ended command:
its empty folder,
any record the handler left and its claim go under the same proofs,
or stay with the reason,
while a claim whose attempt is still at work stays with a sentence naming its process and what the person can do.
A removal's staging notices name the staging folder of the clone being removed,
count the repository's other staging entries on one line that names `git monochromatic-git-policy-cli doctor`,
and stand before the removal's report or refusal,
so a refusal's reason is last.
If cancellation has already restored the clone and you want to keep it,
leave the files in place and check `git monochromatic-git-policy-cli doctor`.

The `staging-claims` row compares each claim with the handler's record and the live folder.
The folder's identity records the filesystem's own identifier (`f_fsid`),
beside its device,
inode,
birth time,
owner and mode.
A reboot can give the ZFS dataset another device number,
while its `f_fsid`,
inode and birth time stay the same.
A claim whose only changed field is the device accepts the live device,
and stores it in the rewritten claim.
A claim from an earlier release that stores no filesystem identifier accepts a device-only change,
and a new claim stores the live identifier.
The handler record and the claim may differ only in the device,
and still describe one folder.
A folder whose inode,
birth time,
owner,
mode or filesystem identifier differs is kept,
and reported with the differing values.
A matching folder from a previous boot can be cleared by another removal in that repository.
Leave unexpected files,
unreadable records and folders from releases that wrote no claim for administrator inspection.
Ordinary forwarded commands do not run this cleanup.
The staging check in `doctor` lists folders separately from the handler's regular record and temporary file.
Only the exact record names derived from a dataset identifier receive this treatment.
A link or a directory with the same suffix still appears in the check.
The pin that check reads is root's record at `/var/lib/monochromatic-git-policy-cli/user-cache-pin`:
one JSON object naming the dataset that must stand at your `~/.cache` and the mount root's inode,
at mode `0644`,
and no release ships the setup that writes it
(plan step 19,
which `zfs-root --help` says the same of).
A removal at the slot no longer reads that pin;
the staged-folder recovery and `doctor` still do,
and a person who needs one writes that file by hand as root before such a check:
`version` `v1`,
`kind` `user-cache-pin`,
`source` the dataset's own name,
`root-inode` and `device` the verified mount root's inode and device number as quoted decimal strings.
Use the cache record procedure in `doc/runbook/zfs-checkout-migration-and-boot-setup.md`
to check the mount and write the file before retrying.
A promoted clone,
or a clone whose recorded identities the pool no longer answers,
is refused with the check that stopped it and the object it named,
before anything is deleted,
and every snapshot and bookmark still stands.
That refusal is also the answer to a marked origin:
an origin snapshot somebody marked for deferred destroy is refused twice,
once inside the lineage proof with the worktree still where it is and nothing written,
and once before every snapshot request and again before the head destroy,
because destroying the last clone would destroy that snapshot in the same transaction
(`SPEC.md`,
"Removal of a ZFS worktree clone";
`doc/decision/cli-git-zfs-deferred-destroy-refusals-and-the-early-look.md`).
After the unmount the refusal says the clone stays unmounted
and the removal stays pending with its own record,
and its sentence names every snapshot the plan already records as destroyed,
so a later refusal never hides a loss an earlier one caused.
A refusal prints no destructive command.
A slot whose binding record cannot be read is refused too,
as a move of such a slot already refuses,
and that refusal names the record it could not read and how to repair it,
rather than let Git delete a registration nothing proved safe.
It is decided from the record alone,
so no mount table and no pool is read to make it.
A slot the readings prove nothing about is refused too,
in the three cases the owner answered on 2026-11-26:
no record is filed under the slot's name and a mount stands at its path,
the record filed under that name names another path,
or the mount table,
which includes the mount at the slot,
cannot be read.
Each of the three names what could not be proved and the repair that ends it,
and none of them reads a pool:
Git's own removal would otherwise delete the registration and the underlay folder
while a clone's files may stand behind the mount.
A destruction plan nobody could read and a clone mounted on a staging folder with no plan are refused too,
which the owner answered on 2026-11-28
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`):
the first names the plan's file and
`git monochromatic-git-policy-cli settle-worktree-clone-record <slot> --confirm-removal-of <slot> --confirm-clone-guid <the last four decimal digits of cloneGuid=>`,
and the second names `git monochromatic-git-policy-cli cancel-worktree-removal <slot>`,
which puts the clone back at its slot.
A plan whose head is `owed` is not one the cancel command reverses:
`cancel-worktree-removal` says plainly that this removal cannot be cancelled.
Both sentences also name the forced removal that goes past them.
A phase that disagrees with its mount,
and a clone mounted somewhere that is no staging folder,
are still left to Git when no plan naming the clone stands,
because no answer names them,
and a destruction plan that reads names the clone before the phase and the mount are compared,
so the slot's report says which reading it met.
A `git worktree remove` or `git worktree move` behind a global option this build does not know
(a spelling a newer Git may add) is refused while the repository holds slot records,
because the option leaves the worktree's path unread and Git would then delete a bound
slot's registration or rename it while the record kept the old path.
The refusal names that option and the two spellings the wrapper reads:
the command without it,
or `git -C <repository> worktree ...`.
A repository with no slot record forwards the command as before.
A spelling that stands such an option before the words naming the repository is refused too,
even where the wrapper stands in no repository to check:
`git --future-option=x -C checkouts/repo worktree remove -f -f slot-one` stops the reading at the option,
so a `-C`,
`--git-dir` or `--work-tree` after it names a repository the wrapper never read,
and the refusal says that nothing proves which repository the command names or whether
that repository holds slot records.
The plan is read through one reader
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/plan_reading.rs`),
which plan steps 15 to 18 call rather than reading the folder again.

The removal's whole order is
`removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion::complete_the_removal`,
and `git worktree remove` runs it over the live seams
(`removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::complete_the_bound_clones_removal`).
What it does,
step by step:

- the slot's per-slot claim,
  taken before the first read and released after the plan is proved gone,
  so a second removal of the slot,
  and an add of it,
  are refused while one command holds the slot
  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_slot_claim.rs`);
- the snapshot batch and the head destroy,
  with a fresh all-namespace holder scan and the marked-origin check before each request and before the head,
  so a clone a namespace still holds refuses and no snapshot of it is destroyed;
- the names settled by their recorded GUIDs
  and a newly created own snapshot added to the plan,
  and the kept plan a killed,
  refused or cancelled run left,
  which the same command resumes:
  the plan is adopted under the run's own nonce,
  every name it records is proved again by its recorded GUID,
  no request names a snapshot the plan records as destroyed,
  the loss it records is carried into the report,
  and the removal's own records end it;
- the origin cleanup record,
  published before the first destroy,
  and the attempt that destroys the checkout's origin snapshot under the account's own `mount,destroy` grant,
  which is left blocked with its reason when a clone or a hold pins it;
- the Git settle,
  which releases the managed lock,
  removes the matching registration and the slot's pointer and the empty underlay folder,
  and is proved by the clone's absence;
- the removal's own records,
  removed last,
  and the report that names what was destroyed,
  what went with the head and what a person still has to do;
- the finish pass,
  which reads the plan folder before a forwarded command,
  settles the registration a plan whose head is `gone` still names,
  removes the binding's files and then the plan,
  and releases the slot's claim,
  so a tail no next removal of that slot can reach is finished without an add;
  a repository with no plan folder costs one `stat`,
  and a command whose output a program reads finishes neither it nor an interrupted destroy.

If Git tells you it kept a checkout snapshot,
leave the cleanup record in place.
Use `git monochromatic-git-policy-cli doctor` to inspect the remaining work.
It explains any hold,
other clone or permissions that need attention.
Once the problem is fixed,
`git worktree list` checks the recorded identity again and retries the cleanup.
A successful `worktree add`,
`remove`,
`prune` or `repair` also retries older records.
A preview leaves them alone.
Look for a change of reason or a successful cleanup on standard error.
Repeating the same blocked check is quiet.
`doctor` can show a manual command when it has verified a free snapshot.
Prefer the Git retry,
which repeats the identity checks before destroying anything.

A mounted worktree hides the original empty folder.
When the pool and mount table identify the expected clone,
`doctor` reports the hidden folder's identity as unknown.
There is no need to move a working clone just to inspect what is underneath.

If `git worktree remove` stops at `holder-held`,
read the scan time and the mounts in other namespaces in the refusal.
Each holder names the program,
its process number,
and when it started running for the task path the root service read its mount table through.
A task number can be reused and several tasks can share a namespace.
Check what still holds the copy before stopping a job.
An absent,
unreadable or older root scan file is said as absent,
unreadable or older,
never as no holder.
If the wrapper cannot verify the scan for this unmount,
it says so and leaves the task list out.
Once the copies are gone,
retry ordinary removal.
A retry checks whether a rollback has already put the clone back at the worktree path.
An empty staging folder alone cannot prove that the unmount finished.

For an ordinary removal the root scan file names only the holders whose tasks are shown to use the clone,
the ones the handler stops for;
a holder that only keeps a copy,
or whose namespace table the handler could not read,
is left out of that file and the fresh scan after the unmount decides whether its destruction is owed.

In the holder report,
`doctor` reads root's scan file for the clone's last unmount request
and lists each confirmed mount with its namespace and the program,
process number and start time of the process the scan read it through.
An absent,
unreadable or older file leaves the answer unknown and says that state plainly.
It counts incomplete reads separately.
One place in `src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/a_sentence_for_a_known_holder.rs`
is left for another run's sentence about a holder that is Podman's idle process;
this build writes none there.
For consecutive unreadable namespace links it shows `/proc/PID/task/TID` once,
followed by each process and thread as `PID/TID`.
A single number means the IDs match.
For example,
`42` and `42/47` name `/proc/42/task/42` and `/proc/42/task/47`.
The report counts entries.
When more links are unreadable than the scan can list,
one summary entry gives the number listed,
the total and how many it omitted.
For example,
if the scan lists 1,024 of 1,051 links,
a single entry accounts for the 27 omitted names.
These entries identify gaps in the check.
If the scan finds no holder and a read failed,
the result remains unknown.

A successful removal can also report incomplete reads of mount namespaces.
The Git command reports the highest count from one of its checks before deletion.
It can miss a mount when a thread ends or your account cannot read its mounts.
The root service makes a separate check before unmounting and may have read every namespace it found.
An incomplete read by itself does not stop removal.
A mount that either check detects can still prevent deletion.

Two forces can ask the wrapper to end eligible holders.
A private mount still visible at the service check stops the removal even then.
Before each snapshot deletion and before deleting the clone,
Git requires the matching service scan and also checks the caller's current view.
If the scan is missing,
belongs to a different request or identifies another mount,
Git stops the deletion and tries to remount the worktree.
It also cancels when a holder blocks unmounting,
the caller finds a holder before a delete or the clone is still busy after its snapshots are gone.
The report names any holder the scan identified,
what was destroyed and that no cancellation restores it,
and the way back,
and the plan it leaves records the outcomes.
An attempt that destroyed no snapshots says so.
An unmount that stops during staging can leave a previous removal's plan untouched.
Check it separately for earlier losses.

When a removal was interrupted,
wait for the removal and any child processes it started to exit.
To inspect the files before deciding whether to remove them,
use the slot name alone in the original checkout.
For a worktree at `.claude/worktrees/topic`,
run `git monochromatic-git-policy-cli cancel-worktree-removal -- topic`.
The `--` lets a slot beginning with a dash be read as a name.
The command checks the records before requesting a mount.
It reports any snapshots already destroyed and cannot restore them.
Use `--help` for the argument syntax.
A slot no removal has touched refuses with the command's own sentence and exit 2.
A refusal before cancellation starts leaves the clone and its records alone.
When the staging record is the only possible evidence of a removal,
a failed lookup returns exit 1 and names the path.
Check access to the account cache before trying again.
The slot and the claims directory must be actual directories.
If either name is a link or a pipe,
leave it in place and inspect how the path changed.
A failure during staging cleanup can return exit 1 with the clone already back at its slot.
Check the mount with `findmnt --mountpoint .claude/worktrees/<slot>`
and read `zfs: staging-claims:` and `zfs: staging-folder:` in `git monochromatic-git-policy-cli doctor`.
If the mount table cannot be read in full,
cleanup keeps the folder and records.
Check the reported error before retrying.
If cancellation reports `staging-lookup`,
check access to the named path and its parents and retry cancellation after restoring access.
Leave the staging files in place.
Keep the staging folder and record when the claim is missing.
Repeating cancellation cannot create the missing claim,
and another removal would ask to destroy the clone.
The removal itself asks the same reversal through
`removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam`,
so a stop point needs no grammar entry.
An add that was interrupted keeps its own recovery,
which still names `git worktree remove <slot>` when the clone must go,
and the binding record Git's own removal leaves is the settling command's,
which the management grammar admits as well.

The forced arm is built beside the cancel command and reached by `git worktree remove --force --force`.
The destroy that follows the last holder is asked again until the pool takes it:
a mount's last reference can be released after the task that held it has gone,
so one ask at the instant of that exit can be refused with nothing left holding the clone
(`fs/namespace.c`'s `mntput_no_expire`,
which may park the release on a work item due at the next tick).
`T_release` bounds that asking,
and its value is 1,000 ms with a pause of one millisecond between two asks,
measured on a guest against a real pool and cited beside it in `forced_arm_numbers.rs`;
a destroy that has still met a holder when the bound passes stops the removal with a sentence that says
`holder-still-holds` and the pool's own words.
With one `--force` a removal can discard unchecked changes but does not stop holders.
With `--force --force`,
a removal can stop holders including the shell that launched the command.
It spares the command itself,
the machine's first process,
and the account's own user manager with every control group above the command's own unit,
through `src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_act_the_removal_asks_for.rs`:
the removal's order asks the forced arm three times,
twice before it asks the root handler for the unmount and once after the plan.
The first of the two positions before the unmount is the read of this account's holders and every refusal it makes
(`the_read_and_its_refusals_before_the_locks_answer`,
over the holders its own fresh scan named):
a command the service manager started whose control-group line names no unit,
a command whose own control-group line could not be read,
a holder's record this account may not read,
a namespace whose tasks could not be listed,
a read of what a task holds that was refused,
and a holder of a kind the table does not end by ending its blockers.
A locked holder that is a service unit of this account's own user manager is no refusal there:
its row's ending is that manager's stop,
which the act makes after every refusal it can prove,
and the read of the line that names the unit is what tells the two locked rows apart.
That read stands before the removal answers a person's lock,
so a refusal there leaves the worktree mounted at its slot,
the person's lock standing where they wrote it,
no plan written and no process ended
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_holder_refusals_before_the_unmount.rs`),
and those are the reads `the_tasks_the_act_weighs` makes
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_tasks_the_act_weighs.rs`):
no never-end set,
no requester and no plan.
The same read answers at the resumed entry of a clone whose destruction plan an earlier run left,
where it stands before that entry's own preparation rewrites anything:
a removal that adopts a plan asks for the unmount a second time,
and the read and every refusal it makes come before that preparation,
with the endings after the last refusal it can make and before that request.
The second position is the endings in place
(`end_the_holders_the_read_passed`),
which stand after the last refusal the removal can make from a read and before the unmount,
because a shell standing in the clone keeps that unmount refused:
it weighs the rows the first position read again from each holder's own record,
so it never ends a holder the first position refused by name,
and the lines of what it ended are printed in the removal's report beside the line of a lock two forces deleted.
One scan of the mount namespaces answers both positions,
and the act after the plan makes a fresh one,
so a two-force removal reads this account's holders twice before the unmount and once after the plan.
A holder the removal may not end is not handed to a program of its own:
the command names that process by its number and its command word,
says which of the four kinds it is,
which are this command's own process,
the shell this command was started from,
a process above it,
and a job of the unit that asked,
says this removal has unmounted nothing at its slot and read no mount there,
and prints `git worktree remove --force --force <slot>`
to run again from a shell whose own working directory is outside the worktree.
A sentence a read prints before the unmount says the clone,
its snapshots and the Git registration are as they were,
that this removal has unmounted nothing at the slot and read no mount there,
and that no destruction plan was written;
one a resumed removal prints before its second unmount says the clone and its snapshots stand as this removal found them,
that the lines of the acts of force the same message carries name what this removal changed,
that this removal has unmounted nothing at the slot and read no mount there,
and that the destruction plan an earlier run left stands and this removal did not rewrite it;
and one printed after the plan says the clone has left its slot and that the plan stands.
Neither of the two before the unmount says the clone is mounted,
because a plan an earlier run left stands for a clone a cancellation mounted again and for one a removal left unmounted.
After the entry unmounted the clone and wrote the plan,
and before this removal's first destroy,
it asks `before_the_removal_acts` again,
and it reads every holder the second fresh scan named,
refuses the whole act when a record cannot be read,
when a namespace's tasks cannot be listed,
when no task of a namespace that is not locked is shown to hold it,
when a read of what a task holds is refused,
or when a kind's ending is not the blockers' end,
and otherwise sends `SIGTERM` through each holder's own pin,
waits `T_wait`,
and sends `SIGKILL` to a survivor.
What it ends is never a process a read does not show to hold the clone,
except in a namespace the kernel locked,
whose copy no unmount reaches and whose tasks are what free it:
the act weighs each task of each holder namespace,
and a task counts only where the namespace it is in now is the namespace the scan named,
one read of that task shows the clone in its working directory,
its root,
an open file,
or a mapping,
and a task of a locked namespace counts with no such read at all,
and its own control-group line is read.
A read of a task's mount-namespace link or of its control-group line that this account is refused
is no refusal of the removal:
it passes that task over,
signals nothing to it,
and prints a line naming the task,
the file and the kernel's answer,
because a task it could not weigh may be the one that still holds the clone
(issue 6821 of the two reads of `0.6.1-alpha.59`,
and the answer under "Four Low findings of the forced removal" of
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
which took the option that goes on and says which process it could not read),
while a read that answers that the task ended is churn and is passed over with no line.
Every ending leaves two lines:
the sentence a person reads,
naming the process,
the mount namespace it stood in,
where that namespace kept the clone,
and what became of it,
and the act's own `forced-removal blocker-ended` line.
Both stand in the lines of the removal's report where the act stays in the command,
and in the lines file the detached child files beside its receipt where the act goes to the child
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_acts_journal_lines.rs`,
`TheActsJournal::a_blocker_ended`),
and each ending is also filed as one entry in this account's journal,
whose message is that same line,
whose fields are that line's own,
and a person reads there who a forced removal ended after the terminal is gone,
with `journalctl --identifier=monochromatic-git-policy-cli`
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_journal_entry_of_one_ending.rs`).
A task the act could not weigh leaves one line of its own in the same two places,
before the lines of the endings it made
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_tasks_the_act_weighs.rs`,
`ATaskTheActCouldNotWeigh::said`).
The unmount comes after the refusals and before the plan:
a holder that refuses it stops the removal before the plan is written,
and every holder the act meets is one that did not refuse the unmount.
The requester's own pin is the authority read before every signal,
so a request whose command has gone ends nothing.
A holder that is the command's own session leader or one of its ancestors,
or one the never-end set spares by the unit that command's own line names or by the control group the removal itself runs in,
is ended by a child of the command's own session
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_childs_act.rs`,
over `the_detached_child.rs`):
the command forks,
the child starts a session of its own,
rereads the plan,
makes the act and the rest of the removal,
and files its receipt,
and the command stops with the line that names the acts of force it had already made,
each named in the order it was made,
where it made any,
the reason the weighing found,
the child,
what the command had already done
(unmounting the clone and writing the plan),
what a person can do about the holder,
the answer's file and the file the lines of what the child ended and destroyed go to,
and the status it ends with,
which is `1`.
The seam it travels by is `src/the_parts_that_run_as_root_and_the_scans_they_make/the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam/the_holders_a_forced_removal_hands_over.rs`,
because the removal's folder may not use the forced folder,
which already uses the removal's folder for its plan's shapes,
and the crate's folder-uses rule allows a round to remove a use,
and never to add one:
the executable builds the arm and threads it down the removal's own command path.
What no force count ends in the command and in the child alike is one half of the never-end set:
the command itself,
every process above the unit that command's own control-group line names,
which is the account's own user manager,
an enclosing unit,
a control group the unit's own sits inside,
or a group the command's own control-group namespace does not hold at all,
which the kernel prints with a part that climbs out of that namespace's root,
and the machine's first process,
which is in the set by its number.
A holder of that half refuses the removal where the command reads the set,
with a sentence that names the process,
the half of the set that spared it,
and the group that half read.
The other half of the set is a route and not a refusal:
a task the kernel lists in that unit,
a task of the control group the removal itself runs in,
and a task of a control group below the unit's own,
are ended by the child of the act's own session,
which is beneath neither the session the command prints into,
nor the ancestry it walked,
and the half above refuses both reads,
because the manager,
the first process and every group above the unit are ended by no count.
The caller's session and the ancestors of the command are no longer the set:
a removal started in a scope spares the scope's own tasks and not the shell that launched it,
and the ancestors are walked for the set the request records of the processes the detached child may end
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_never_end_set.rs`).
`--force` asks the command's own control-group line which unit it belongs to:
the last component of that line must end `.service` or `.scope`,
and the tasks the kernel lists in that unit's control group are the processes the removal spares in place there,
which the command hands to its child rather than ending itself,
and every process above that unit is one no force count ends.
A line whose last component names no unit refuses only where the account's service manager started the command,
naming the component it read and the `systemd-run --user --scope` that gives a removal a unit of its own;
a line that could not be read at all refuses a command no manager started too,
because the set's own-group and above-the-command halves are both measured from the group it prints,
so a removal that cannot read it cannot tell what no force count ends and refuses the whole act rather than sparing less;
and a command no manager started,
such as one inside a container that reads `0::/`,
keeps its removal and spares the control group its own line printed,
which that container's own cgroup namespace makes the root of the container,
so every holder there that descends from that root is handed to the child rather than ended by the command's own process.
A path that holds a `..` part climbs out of that root and names a group the namespace does not hold,
so a holder there is refused by the half no force count ends,
because by its text such a group cannot be told from the account's own user manager's.
What this caller does not reach is the structural stage of one holder namespace,
and its unmount stage;
the `T_release` wait the destroy is re-asked under it does reach,
because every removal asks that seam;
and the rounds beside this one build the two stages.

The child the act runs in is reached by a command whose holder is the command's own session leader,
one of its ancestors,
a task the kernel lists in the unit that command's own control-group line names,
or a task of the control group the removal itself runs in
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_detached_child.rs`):
after the destruction plan is written,
the removal forks,
and the child starts a session of its own,
changes to a directory outside the clone,
ignores `SIGHUP`,
records itself as the requester,
rereads the plan it was handed,
ends the holders,
makes the rest of the removal,
files its receipt,
while the command stops with the line naming the child,
the answer's file and the file its lines go to,
and what force did before it,
and ends `1`,
the status every removal that did not finish answers with.
The command waits a bounded time for the child's first line,
which names the session the child started.
When that time runs out,
or the line is empty,
not text or not one this build reads,
the child may already be making the act,
so the command stops with a line of its own:
it names what force did before it,
each act in the order it was made,
where it made any,
it says that the act may be running,
that the child's receipt and its lines are the record of what it ended and destroyed,
and that no `cancel-worktree-removal` is to be run until the child has ended,
and it does not say that nothing was ended
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_childs_act.rs`,
`the_line_naming_a_child_that_may_be_running`).
A line in which the child itself says that a call stopped it before it acted is the one answer no act follows,
and it keeps the sentence that says nothing was ended.
In that state the command leaves the slot's claim as it stands,
so its return rewrites nothing:
a child that has taken the claim keeps the slot,
because its record names its own process number and the birth identity the kernel gives that process
(read afresh,
and never the copy the command made before it forked),
and a removal or a cancel of the slot is refused with the child's process and the words `a forced act is in flight`;
a child that has not taken the claim yet takes it unless another command took the slot first,
in which case the child stops without acting;
and a child that never comes leaves a claim that names the command that forked it,
which the next command takes over once that command has ended,
under the claim's own rule that an owner gone with its birth identity holds nothing
(`src/converting_the_main_checkout/single_owner_claim_liveness.rs`,
`live_owner`).
The session the command was started in and every ancestor of it travel with the request,
each by process number and start time,
so the number the kernel gave one of them once is never taken for it again.
A person reads what the act came to in the receipt the child files,
in the lines it files beside that receipt,
and in the plan,
not on a terminal that may have gone;
and a failure in that child reaches them at the next command,
which reads the slot and prints one line of that receipt
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_failed_acts_receipt_line.rs`,
whose words are `the_failed_acts_receipt_sentence.rs`'s).
The finish pass appends it for every plan a forwarded `git` command leaves standing
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/finishing_a_zfs_clone_removal/pass_over_the_plans.rs`),
an add of that slot says it before the stop a standing plan leaves
(`src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_plan_stop.rs`),
and `cancel-worktree-removal` prints it before it runs,
as does `settle-worktree-clone-record`
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record/the_receipt_of_a_failed_act_a_word_says.rs`,
which asks
`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_failed_acts_receipt_line.rs`'s
`the_failed_acts_line_of_a_slot`).
The line names the slot,
what the receipt says the act came to and at which step,
the errno where the act's own call answered one,
and the two commands that answer it.
A removal that went on in that child and finished says what it left in a record of its own,
because its own report is kept in the lines file and the binding the receipt's reader starts from is gone (`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_record_of_a_handed_on_removal.rs`).
The command writes one small record when it hands the removal on,
under the slot's name in the same `forced-acts` folder,
and the child adds,
before it ends,
whether the report it kept names something a person still has to act on,
read from the report's own fields (`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_report.rs`,
`TheRemovalDone::names_something_a_person_has_to_do`) and changing no printed line of the report.
Three commands print that as one line naming the slot and the file the report stands in,
and each goes on:
`git worktree add <slot>`,
which reads the record before it writes the binding of the clone it fills and ends it after its last step that can refuse,
`git monochromatic-git-policy-cli cancel-worktree-removal <slot>`,
and `git monochromatic-git-policy-cli settle-worktree-clone-record` (`src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run.rs`,
`src/removing_a_worktree_clone_and_settling_what_it_leaves/the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record/the_receipt_of_a_failed_act_a_word_says.rs`).
A finish that named nothing to do prints nothing,
a record of a removal that has not finished prints nothing,
and a record whose clone is not the clone the slot's binding names is another clone's work,
while a record that stands and cannot be read is said to be so,
with the file and the reader's own reason,
and stops nothing.
One file stands per slot name,
and the add of that slot removes it.
`git worktree remove <slot>` resumes the plan the act left,
and `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` puts the clone back.
It is printed again on every such command until the plan is settled,
and nothing is stored to say it was printed.
The receipt,
the lines it files beside it and the plan are the whole of what the reader opens,
and the reader writes none of the three,
moves none of them and rewrites none of them.
A receipt the reader cannot read is said to be so and stops no command,
and a receipt of an act that finished,
or one whose nonce is not the unmount request the plan records,
prints nothing.
The preflight's refusal for a holder the never-end set's own half holds stays a refusal in both reads,
and the one half it routes is the set's own unit half;
the act's own refusal for a holder that is the command's own session leader or an ancestor is a route
for that child's read and stays a refusal for the command's.
Every ending is gated by the evidence the probe rounds recorded.
The one mechanism every holder the act ends takes,
and the kinds it tells apart,
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/blocker_end.rs`):
a request naming each holder by its number,
its start time and its kind,
a `pidfd` taken before any signal,
and `SIGTERM`,
the wait and `SIGKILL` through that descriptor alone.
Two host controls show it over children this account started in place of such tasks,
and two more show a locked namespace's tasks ending the same way,
over a child this account started in a user namespace and a mount namespace of its own,
so each row says a stand-in showed its ending and names the guest arm still owed.
The signal is the wrapper's own call from its own process,
with no root handler in the path,
so another account's task and a system unit's task are signalled by an unprivileged caller,
which the kernel answers `EPERM` for,
and a task whose mount-namespace link this account cannot read is never named as a holder at all.
A removal that runs as root is not refused by its act.
The refusal an account could meet is not one this act writes:
the never-end set is read from the command's own control-group line,
and the guard on a command a service manager started from that command's own parent and its own line,
so the account a removal runs as is no part of what either spares or refuses
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_never_end_set.rs`,
`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_unit_a_two_force_removal_reads.rs`).
What root changes is the kernel's answers.
`pidfd_open` makes a descriptor for a task of any account that the caller's pid namespace shows,
and the signal through it is answered `EPERM` because of the credentials that signal checks,
so a task of another account and a task of a system unit are refused that signal for the caller's account alone,
and a removal run as root meets no such refusal
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
F7 and F8).
The guest arm's `other-account-task-ended` and `system-unit-task-ended` phases end both kinds as root,
and round 10 runs them
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_forced_act_guest_arms_tests.rs`).
Its reads see more the same way:
a thread whose `ns/mnt` link the kernel will not show is skipped where the act lists one namespace's tasks,
and a working directory,
a root,
a descriptor or a mapping it may not read stops the whole act before any signal
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_live_process_table.rs`,
`the_processes_of_one_namespace` and `why_this_task_holds`),
and the kernel shows that link only to a caller that may ptrace the thread,
which a removal run as root may do for another account's task,
so such a removal is shown a task of another account holding the clone,
where a removal without that privilege is shown no such thing.
The one read of the caller's own account is a locked holder's unit,
which names the manager the effective user's number runs,
so under root another account's manager is never the caller's own,
and a locked holder that is a service unit of that manager is the one kind whose ending is a stop,
where a removal of that account makes that stop through its own manager
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_tasks_the_act_weighs.rs`,
`names_the_accounts_own_unit`).
No refusal here is written on the account,
because the owner's words are "Two force does everything",
and "root and the account are not a security boundary here",
and a refusal there would stop the guest arms,
which run as root
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Eight saved questions that are not asked,
and what stands in their place").
A locked holder,
a copy inside a mount namespace owned by a user namespace of its own,
takes one of two routes,
and the account's own manager decides which:
a locked holder that is a service unit of that manager is stopped through it,
and every other locked namespace has its tasks ended instead.
No unmount reaches a copy the kernel locked,
so the tasks of its namespace are what frees it:
the preflight hands the act each task of that namespace the endability read proved endable,
the signal stage ends them through their pins,
and the copy goes when the namespace's last task has ended and no descriptor holds that namespace.
A locked namespace that holds no task the act may end still refuses `holder-locked`
where the preflight is read,
and its sentence names the act a person can take instead.
The stop is the manager's `StopUnit`,
made once the act's last refusal has passed
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_stops_the_act_makes.rs`,
over `src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/a_service_unit_stopped_through_the_accounts_manager.rs`):
the act reads the task's own control-group line again where it names the unit to the manager,
stops that unit,
and the report names the unit it stopped and the `systemctl --user start` line that starts it again,
which the journal keeps as one `unit-stopped` entry of the same words.
A locked holder that is a task of the unit the command itself runs in is never stopped:
the act refuses it with the holder named and the same `git worktree remove --force --force` line to run from outside,
as it does for the shell it was typed in.
Where the manager refused the stop,
a task is still in the unit's control group at `T_stop`,
or the unit is active again,
the act reads the unit's tasks from the kernel's own list for its control group,
ends them through the same signal stage another account's task takes,
says which of the three it met,
and reads the unit once after the last signal,
so a unit that restarts and holds the next clone is reported and nothing further is ended for it
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_units_tasks_ended_where_the_stop_did_not.rs`).
A unit the manager reports active again ends the stop's wait at once,
and the wait keeps the answer its last look had time to give.
These tasks are endings too,
so the journal keeps one `units-tasks-ended` entry for them.
The arm's guest phase `locked-unit-fallback` makes each of the three real and shows
first that a unit whose own stop ends it takes no fallback,
and the phase `locked-holder-stopped-through-its-unit` watches the stop itself.
No other lock refuses the act,
so a locked namespace's copy goes when the act ends the tasks of its namespace.


Before a `git worktree prune` the wrapper compares each managed clone's pointer with the bytes the add recorded,
which is the underlay's copy while the clone is unmounted and the clone's own while it is mounted.
A pointer an account deleted or changed is written back from the record,
by a staging name and one rename,
and the line that says so is printed before Git runs;
a slot whose registration stands and whose pointer nothing can restore stops the command before Git starts,
so no managed registration is dropped silently.
A dry run writes nothing,
and Git's own parser decides which spellings are one:
`-n` inside a cluster of short options,
`--dry-run`,
any unique prefix of it,
and the `--no-` form of it,
with the last of them typed deciding.
`git gc`'s own prune is not read:
Git expires a worktree entry there only after three months by default.

`git worktree repair` prints what the repair can and cannot restore before Git runs.
With the registration still standing,
Git rebuilds the pointer from the registration's `gitdir`,
and Git `2.56.1` exits 1 while doing it,
so a second run exits 0;
the wrapper writes the recorded bytes back for the same link before a prune it forwards.
Once Git pruned the registration,
the repair rebuilds nothing:
HEAD,
the index,
the worktree's own refs and its lock went with it,
the clone dataset and its files stay,
and deciding between a re-registration at a commit a person names and removing the clone is theirs to make.

`git monochromatic-git-policy-cli doctor --every-line` prints the same reports for each slot a record names.
The route's checks are built in `src/the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/`,
and `doctor` reaches them in this release:
it gathers the machine's own route facts once in `src/extra_working_folders_for_one_project/printing_the_zfs_route_section_from_one_gather_of_facts/, src/the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/`
and prints one line per check on standard error,
after the filesystem section and its group-drop report,
where the checkout Git reports stands on a ZFS dataset.
A check this machine refuses to prove answers unknown with that read's own words,
a command a check holds is printed as that check words it and never run,
and the section's only change to the machine is the two known staging forms a killed writer left in the slot
identity store,
which it names.
For each slot a binding record names,
it also prints that clone's own group of lines:
clone state,
registration,
managed lock,
binding record,
removal plan,
snapshots,
origin,
retention,
blocked removal and holders.

`doctor` also lists every clone that is still settling although a pass of the commit service had time to finish it,
one `zfs: settling-clones: finding: overdue:` line each.
The line names the clone and its slot,
how long ago its binding record was last written,
the record's settle reason,
why the clone is still there
(the reason in the notice the service recorded,
where it recorded one),
the room ZFS's `used` counts for its origin snapshot and for the clone with its own snapshots,
or why the pool could not be asked,
and what a person can do.
A command that destroys is named only where the clone's name still answers the recorded dataset,
and it checks the GUID again as it runs.
The service has no timer:
a pass runs after a commit lands in the repository.
"Had time" means the sum of three of the service's own waits
(the claim's lease,
the longest bulk step and the wait for a clone's mount),
12 minutes 30 seconds in this release.
The line reports and changes nothing,
and the exit status does not depend on it.
The library target publishes that gather,
so another crate can call it and,
on a machine with `/dev/zfs`,
have it open the device and answer this machine's own facts.

Five of those lines answer from facts this release already carries,
and one still cannot.
The boot setup plan step 19 installs is judged against the files the plan writes and against every dataset
measured under the checkout:
the provider the gate orders itself on,
the key-loading unit when the machine has one,
the two bounds,
the installed files' identity,
and each dataset that is not `canmount=noauto`,
with the `zfs set` that settles it.
On an encrypted checkout,
`doctor` asks the system manager whether the encryption root has a usable key-loading unit.
If that read fails the result is unknown.
A `key-unit` finding can occur with an unchanged gate.
The installer does not add the missing ordering when run again.
The [boot service checks](../../../doc/troubleshooting/git-zfs-doctor-boot-units-in-the-encrypted-guest.md)
explain that case and how the report checks the ZED service link.
The checkout record's line names the record's root-owned path,
whether a record stands there,
the checkout that record names,
and the command that records one where none stands,
which is the file the boot's nested-dataset unit reads before it mounts under the checkout.
The checkout's covered entry answers the underlay entry's own verdict,
the cancel command's line answers from the command's own usage,
and the `sanoid` line compares the machine with the project's snapshot rules
when the configuration,
the pool and the pnpm store can be read.
The backup coverage check still answers unknown,
because the arm that reads which paths a configured backup job can see,
and whether a restore brings the checkout back with its origins still pinned,
is not built.

A binding whose recorded clone is gone and whose absence the pool cannot prove keeps its slot refusing the next add,
and this release's management grammar admits the command that settles it:
`git monochromatic-git-policy-cli settle-worktree-clone-record <slot> --confirm-removal-of <slot> --confirm-clone-guid <the last four decimal digits of cloneGuid=>`
takes the slot's claim,
reads the record,
the pool,
the slot,
an origin cleanup record and a destruction plan,
and removes the registration and the three records once the two flags confirm the record,
or only the records when a checkout has begun there
(`SPEC.md`,
"The settling command").
Where the worktree is gone,
slot folder and registration both,
and the clone is proved gone,
it also destroys the add's origin snapshot,
which is what holds the room.
It destroys no clone:
where one still stands it says what stands and which step comes first.
It takes one operand and two flags and has no `--help` of its own,
so the sentences that name it send a person to a command that answers.
A refusal about a destruction plan that cannot be read names this command,
so the command's own answer names that plan too:
with the clone still in the pool it reads "the clone `<dataset>` answers the pool with GUID `<guid>`,
so its absence is not proved and nothing was settled;
the destruction plan at `<plan file>` names this clone and cannot be read (`<what the plan's reader said>`),
which is the plan a refusal sent you here about,
and this run stopped at the clone before its sixth read,
the one that decides whether the records may be settled,
reached that plan.
Nothing was changed.
Ways forward:
`git worktree remove --force <slot>` goes past the plan:
it proves the clone by the record's GUID against the pool,
destroys the clone and its snapshots from the pool's own list,
and deletes the plan's file with the slot's records;
the same command without force meets the plan's own refusal,
and this command settles nothing while the clone stands."
With the clone gone it reads
"the destruction plan `<plan file>` names this clone and cannot be read (`<what the plan's reader said>`),
so nothing was settled.
Nothing was changed.
That file may hold the only record of what an earlier run destroyed,
and no command of this wrapper settles from a plan it cannot read.
A forced removal deletes such a plan unread,
but it proves the clone by the record's GUID against the pool first,
and the pool answers neither the recorded name nor its GUID here,
so one force and two forces refuse this same plan and this command is that refusal:
this release has no route through this state.
What a person does then:
keep the plan's file and read it,
because it may be the only record of what the destruction took;
nothing of this wrapper removes it while no clone answers for the record,
and whether it may go is a person's decision rather than a command's,
and the slot keeps refusing the next add while it stands."
That second state is the one state among them that no command of this release leaves,
and the project chose its refusal with the owner's veto open.
A pool listing the wrapper could not read leaves the absence unproved,
and then the same stop says so instead of claiming a route:
it names the plan's file and the reader's reason,
and names the pool's answer for the clone's name as the read that failed.

#### The boot and shutdown units, and the one root mode that writes them

Plan step 19's unit and drop-in texts are built in `src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_boot_units_that_reconcile_zfs_clones/`,
with the immutable underlay entry's verdict beside them in `src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_dataset_the_checkout_sits_on/`,
and one command writes them where systemd reads them:
`monochromatic-git-policy-cli zfs-root write-boot-units --checkout <path>`.
It reads the checkout the route's record proved,
builds every text before it writes one so a value a unit line cannot carry writes nothing,
writes only inside `/etc/systemd/system`,
leaves a file that already stands as this build writes it,
refuses a file another writer left unless you pass `--replace`,
and `--print` answers the same texts and writes nothing.
It loads nothing and enables nothing,
installs none of the root-owned files,
and runs no `systemctl`:
the manager's own re-read of the unit files,
enabling the gate and installing the root-owned file stay your acts.
The migration,
the property changes and the install are your own act too,
written up in `doc/runbook/zfs-checkout-migration-and-boot-setup.md`.
`doctor` prints the root-once commands and runs none,
and `zfs-root shutdown-unmount` runs the pass the gate's `ExecStopPost` stops the machine with.
The texts themselves are read by a real manager in a throwaway guest only:
the checkout boot check (`pants --no-pantsd run //package/git-policy/cli:e2e.zfs-checkout-boot`) writes the plan where systemd reads it,
has the guest's `systemd-analyze verify` parse each unit file,
reads each drop-in back from the guest's manager,
and reboots the guest to read what the boot made of it,
which is the one place a boot and a shutdown can be measured.

#### Which ZFS events run a sweep

ZED starts the installed handler for history events on every pool.
The handler compares the event pool and dataset with the configured clone parent before opening `/dev/zfs`.
An event for another pool or a dataset outside that parent ends successfully without taking a claim.
For example,
`pool/clones/one@daily` belongs to `pool/clones`,
while `pool/clones-other` does not.
When the available names leave the answer uncertain,
the handler proceeds to the normal compatibility and mount checks.
An unrelated event can no longer rescue a missed request.

Event sweeps run one at a time when the handler can use its records under `/run/git-worktree-clone-mount-sweeps`.
An overlapping request leaves a file named `another-pass-is-due` and tries once more without waiting.
If the other sweep still holds the claim,
the new handler explains the delay and exits 2.
The running handler can make one extra pass with a fresh mount table.
A later request can leave the file for the next trigger.
Boot reconciliation clears the pending file and runs without waiting for the event claim.
Each pass still has to claim each worktree before changing it.

When root cannot make the origin snapshot results folder,
the handler files the refusal in `/run/git-worktree-clone-mount-results/<clone GUID>.origin-snapshot`,
where the waiting add reads it,
and the refusal names the act,
the path,
the system's own words and AppArmor's local rules as one thing to look at.
A new add's wait also sends the origin snapshot refusal to the journal as an entry,
because ZED sends the handler's standard error to `/dev/null`.
Read the root handler's decisions with `journalctl --boot --identifier=monochromatic-git-policy-cli _UID=0`.
Use `journalctl --boot --unit=zfs-zed.service` for the daemon's own messages.
A short invocation can leave a decision without a service name in the journal.
The handler also writes to standard error.
Failure to send to the journal or to use the sweep records does not prevent a pass.
If the handler stops listing children,
the summary gives the number it listed and says `total unknown`.
A refusal counts as a visited child.
Check the individual answers and the reason the listing stopped before relying on coverage.

Run `git monochromatic-git-policy-cli doctor --every-line` and look under readiness.
Root writes a separate record beside the readiness record saying whether it could make and use every folder this release needs,
including the origin snapshot mount and results folders,
so `doctor` reports a missing or refused folder at once instead of the first add;
the v1 readiness record keeps its shape for a mixed install,
and a missing folders record is said plainly as this root half does not say,
with no finding.
The newest `run.<generation>` file survives release.
Only root can read its owner.
A claim honored by age belongs to another PID namespace.
Git cannot confirm that the recorded process is running.
If the owner is unknown,
leave the claim in place and have an administrator check the named record and the ZFS mount handler.
The report also gives the time of `another-pass-is-due` when present,
any saved `pass-budget` window and the limit this build enforces.
A missing record and an unreadable record get different answers.
The pass time limit remains inactive pending the choice of allowance and window.
The separate command retry schedule already has a 30 second maximum delay.

#### How commands retry unanswered requests

An add files one entry in its repository's `zfs-unanswered-requests` folder
before it asks for the clone's mount,
and the entry is removed when the receipt answers it,
so a wait killed before its deadline leaves a trigger behind
(design:
`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
"The record:
one file per clone";
step 10 of the plan,
which merged without it).
The folder is the account's own,
made with mode `0700` on its first entry,
and it holds one file per attempt,
named for the clone's GUID and the attempt's number,
with the request's nonce,
operation and dataset and the attempt's outcome on its one line.

The check every forwarded command makes in that folder,
one `stat` when no folder stands,
is built in
`src/making_and_mounting_a_worktree_clone/the_receipts_and_requests_of_a_clone_mount/unanswered_requests_before_a_command.rs`
and called from the forwarded command's lifecycle in
`src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_a_wrapped_command_does.rs`,
after configuration and the shadow sweep,
before the commit path and before the child Git starts.
The use that call adds,
this crate's folder of unanswered requests used by `src/asking_the_commit_service_to_save_a_commit/choosing_which_git_each_start_runs/, src/extra_working_folders_for_one_project/reading_the_wrapper_words_out_of_one_invocation/, src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/, src/running_the_real_git_program/deciding_whether_one_path_entry_is_the_real_git/, src/running_the_real_git_program/running_a_git_command_reading_its_answers_and_naming_git_processes/, src/running_the_real_git_program/the_decisions_records_and_answer_of_one_git_step/, src/running_the_real_git_program/the_git_repository_and_worktree_one_command_works_on/, src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/, src/understanding_the_git_command_you_typed/spellings_that_switch_the_wrapper_off/, src/understanding_the_git_command_you_typed/the_control_words_policy_names_and_process_start_directory/, src/understanding_the_git_command_you_typed/what_each_git_command_accepts/, src/waits_logs_names_and_checksums_used_everywhere/environment_variables_for_git_children/, src/waits_logs_names_and_checksums_used_everywhere/the_chain_of_starts_and_the_cached_git_version/, src/waits_logs_names_and_checksums_used_everywhere/the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/, src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/`,
is one `rust/folder-uses-links` finding no line of the layout allow list may record,
and the record's amendment of 2026-11-28 lets such a wiring merge with its finding unrecorded
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).

The cost of that check was measured before it shipped,
by building the wrapper twice from one commit,
with the call and without it,
and timing a forwarded command that does no other work in a fixture repository with no folder of unanswered requests.
Five arms ran interleaved in each round:
the control twice,
the wired wrapper,
a thousand `stat`s of the absent folder planted on the same path,
and a thousand calls of the check planted at the wiring.
Measured 2026-11-28 on this machine,
where `git rev-parse --is-inside-work-tree` cost 6.61 ms per invocation:
the control against itself answered 0.979 (0.935 to 1.061) and the wired wrapper 0.975 (0.920 to 1.068),
which is inside the control's own spread;
one `stat` of the absent folder is 914 ns and one call of the check 1.40 µs,
0.014% and 0.022% of that command;
and the plants moved the same arm by 1.141 (1.078 to 1.236) and 1.216
(1.156 to 1.351),
so the harness sees a thousand checks and not one.

Linux builds enable automatic retry by default.
If the mount or unmount still has no matching receipt after 250 ms,
the waiting command can ask the running commit server for one sweep.
A later Git command can ask again after the gap if the wrapper can locate the common Git directory.
The gap starts at 250 ms and doubles to 30 seconds per request.
A failed handoff also consumes an attempt.
With no Git commands there is no periodic retry.

To request a retry after a missed event,
restore event delivery first.
In the original checkout run `git status --short`.
If that call must also avoid the optional index lock,
set `GIT_OPTIONAL_LOCKS=0` for that child.
The environment setting allowed the retry on the tested Linux checkout.

The command-line form `git --no-optional-locks status` can skip this step.
When Git has not already supplied the repository location,
the wrapper looks for it on disk.
That reader accepts leading `-C` arguments but declines other global options.
The retry never starts another Git process to locate the repository.
In all cases,
check the mount and receipt before repeating the original add.

Only one command wins a given attempt.
The sender starts no additional program and does not wait for the sweep.
The server checks the request,
kernel and live clone before writing a new sweep nonce.
A receipt that already answers the request ends the retry.
A server that is absent,
busy or predates the retry protocol can leave a claim for a later attempt.
The ordinary alternatives remain a ZED delivery or restart,
checkout provider startup,
boot reconciliation or a manual sweep.
A deadline does not cancel a durable request.
Check the mounted state and receipt before asking for a different operation.
A wait for an unmount receipt,
its reversal's mount receipt,
an add's origin snapshot receipt or an add's mount
goes on past its 30 second deadline while the clone's pool writes one transaction group slowly
(its `/proc/spl/kstat/zfs/<pool>/txgs` file,
readable with no privilege):
a group in state `S` syncing for at least 0.5 seconds counted from `birth + otime + qtime + wtime`,
or the newest group in state `C` with a sync time of at least 0.5 seconds and no quick committed group after it.
Only the clone's own pool is read,
because another pool's slow disk says nothing about this request.
The wait also goes on while a root process runs the installed root half.
The wait ends on the matching receipt or at a ceiling of 10 minutes with the request still filed and the report saying what it saw.
A dead root half with a healthy pool still ends the wait at that deadline in words that say so.
A pool record that cannot be read is named in the report and keeps no wait alive.
A wait past 5 seconds prints one warning naming the slow write group and its seconds,
or the root half still running its pass.

Run `git monochromatic-git-policy-cli doctor` from the original checkout.
The `zfs: unresolved-requests:` line checks the clone's dataset ID,
the operation,
the nonce and the current boot.
For example,
an unmount receipt cannot answer a mount even if it repeats the same nonce.
A matching refusal answers a request too.
Check the outcome and the live mount before using the slot.
An unreadable property or receipt leaves the result unknown.

If a mount finishes after `git worktree add` gives up waiting,
leave the slot unused.
The clone can still contain a copy of the checkout's `.git` directory.
From the original checkout,
repeat the same add with the same arguments so the wrapper can check the registration and finish the worktree.
Confirm that the slot's `.git` is now a file and that Git reports the expected common directory.

If an unmount finishes after `git worktree remove` gives up waiting,
an empty slot cannot tell you whether the clone has edits.
A missing receipt cannot tell you what process holds a file.
After confirming a late unmount,
run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` from the original checkout
with the name under `.claude/worktrees` alone.
Check that the expected clone is mounted and inspect the worktree before deciding whether to remove it.
The staging check can report a retained folder even after the mount succeeds.

The [timing decision](../../../doc/decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md)
records the worktree counts and the cost of a request that cannot finish.
The `native.build.zfs-retry-measurement` task builds a separate binary for disposable fixtures.
To read timing overrides,
the build needs both `zfs-lost-event-nudge` and `test-only-switches`.
It reads `CLI_GIT_TEST_ONLY_ZFS_RETRY_FIRST_MS`,
`CLI_GIT_TEST_ONLY_ZFS_RETRY_LONGEST_MS` and `CLI_GIT_TEST_ONLY_ZFS_RETRY_WAIT_MS`.
A complete override supplies positive milliseconds and a longest gap at least as long as the first.
A missing or invalid override leaves the ordinary schedule in effect.
Keep that measurement binary out of installations.

#### The shutdown pass the gate's stop line runs

The pass the gate's `ExecStopPost` runs is built in `src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/`,
and `zfs-root shutdown-unmount` runs it:
the mode hands the pass the installed places,
the live store,
the pool and this process's mount table,
and the store and the device are opened when the pass's own turn first needs them,
so a shutdown with nothing to unmount opens neither.
What it does,
in the order the design gives
(`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
"Boot and shutdown unit"):

- it withdraws this boot's readiness record,
  the one `boot-reconcile` publishes,
  so no attach is admitted after it;
- it reads the same root-owned configuration the gate's own `ExecStart` read,
  so the mounts it looks at are the ones that pass made;
- it takes,
  from this process's mount table,
  every standing mount of an immediate child of the configured clone container
  that stands at a slot of the configured checkout;
- it proves each one before any kernel call:
  the folder the slot hangs in is the `.claude/worktrees` folder the route recorded,
  a fresh walk reaches the same mount the descriptor is on,
  the device and inode are the walk's own,
  the path the kernel reports is the slot's,
  and the row's source,
  filesystem,
  root,
  mount point and parent are the clone's own mount at that slot;
- it takes the slot's per-slot claim before it acts,
  and leaves a slot another handler holds to that handler;
- it unmounts from the held descriptor,
  without force and without lazy detach;
- a mount the kernel answers `EBUSY` for stays exactly as it was,
  and the all-namespace holder scan names what holds it;
- it files no receipt and changes no clone's durable intent,
  because it answered no request.

The proof is one guest arm
(`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_shutdown_unmount_guest_tests.rs`,
driven by `package/git-policy/cli.e2e/src/check_guest_checkout_boot_shutdown.rs`):
an idle clone's mount is unmounted,
a busy one's is kept and named,
this boot's readiness is withdrawn before either,
no attach is admitted afterwards,
and both clones' durable intent is exactly what it was.
The mode's own answer and its refusal are the pass's:
its lines go to standard output and it ends zero,
and a pass that refuses is printed on standard error with the refusal status.

#### The shared-propagation step, reached by both sweeps

Plan step 19's step is built in `src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/`,
and the two modes that decide about attaches run it at their head:
`boot-reconcile`,
after it reads the configuration and resolves the checkout,
and the default sweep.
It runs before any clone's intent is read,
before the first attach and before this boot's readiness is published,
so a refusal from it publishes nothing and admits nothing,
and its sentence is the first line the run reports.
The propagation service's reload reaches it too,
because that service asks the boot gate to reload,
and the gate's `ExecReload=` runs `boot-reconcile`.

An unmount at a slot reaches the copies other mount namespaces hold only when the checkout's mount is shared,
as the real-pool trial showed,
and an old boot left the checkout private,
so the step makes a private checkout shared:

- it reads the checkout's own propagation as the kernel's three flags,
  by the descriptor's unique mount number and `statmount(2)`,
  and names it `private`,
  `shared`,
  `slave`,
  `unbindable` or `shared+slave`;
  a mount that is shared and slave at once counts as shared and is reported `already-shared`;
- it sets a private mount shared through the descriptor it verified,
  with no path fallback and nothing beneath it,
  and proves the set on the same instance by reading its peer group again;
- it reports and leaves the states you decided to leave,
  a shared mount as `already-shared` and a slave or unbindable one as `left`;
- it counts the shared mounts beneath the checkout and prints four of them;
- and it files its answer in `/run/git-worktree-clone-mount-propagation/result`,
  which `doctor` will print beside the live tag once its line is wired.

When root's copy of the program is older than `0.6.1-alpha.110`,
a private checkout refused by an attach or reported by `doctor` names that copy and the commands that replace it first,
because every root run and boot would make the checkout private again.
No command opens `/dev/zfs` or writes a checkout for this,
so nothing here runs on your machine,
and the guest arm beside the folder proves the kernel half.
Whether the provisional systemd trigger stays is the guest measurement the accepted design asks for,
and this release ships neither the trigger nor its findings.

#### How `doctor` checks Sanoid coverage

Once the route's layout is known,
`git monochromatic-git-policy-cli doctor` reads `/etc/sanoid/sanoid.conf`,
the datasets in the checkout pool and the filesystem holding `$HOME/.local/share/pnpm/store`.
It compares the section for home,
the exclusion sections in file order and their `com.sun:auto-snapshot` markers.
Read `zfs: sanoid:` on standard error.
The summary names the affected fields.
Each `finding:` line gives the detail.
A `correction:` line follows when a repair is known.
A changed exclusion marker names the dataset and prints the `zfs set` command.
Read the full section to include these lines and any configuration text that follows them.
An unknown names what could not be established.
The report keeps any differences it could prove before the comparison stopped.
If the layout itself is missing,
the route section explains that before it can report individual checks.

The comparison writes no configuration or properties.
A pass does not test backup recovery,
retention or the space guard's live settings.
See the [snapshot setup and guard limits](../../../doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md).

### The Git lock a managed clone's registration holds

A managed clone's Git registration is locked,
so `git worktree prune` keeps it while the slot shows no `.git`
(design:
`doc/planning/cli-git-zfs-add-time-git-lock-design.md`;
`SPEC.md`,
"The add that registers a ZFS clone before it fills the slot").
The add takes the lock in the same Git call that registers the worktree,
and the words in it are a pure function of the add's own random nonce,
so no second copy of them is stored anywhere.
`git worktree list` shows the worktree as locked,
and `git worktree move` and `git worktree remove` refuse it,
which is what the wrapper wants for a slot it binds anyway.

The wrapper tells three things apart by comparing bytes and never by reading the words' meaning:
the lock its add wrote,
a lock a person wrote,
and a lock or registration nothing of this slot's explains.
If the lock is gone,
an interrupted add that holds the slot and has just proved its registration writes it again and says so in one line;
that undoes a deliberate `git worktree unlock`,
which is the cost the project accepted
(`doc/decision/cli-git-zfs-add-time-git-lock-put-back-when-lost.md`).
A lock holding a person's words is never overwritten:
the add refuses,
says what stands,
and names `git worktree unlock <slot>` as the way out.
A `git worktree remove` of that slot refuses for the same lock before it unmounts or destroys anything,
and its sentence names the same command,
so nothing of the clone is unmounted or destroyed while a person's lock stands.
The removal's first write is the slot's claim file,
which stopping gives back;
the lock is read before the unmount,
the plan and every destroy on every path,
the resumed one whose clone is already gone included.
The lock is released only by the removal's registration-cleanup step,
after the clone's destruction is proven.

### Converting the checkout to a btrfs subvolume

`git monochromatic-git-policy-cli migrate-to-subvolume` turns the repository's main checkout into a btrfs subvolume at the same path.
A subvolume is the precondition for creating worktrees from btrfs snapshots,
and `git monochromatic-git-policy-cli doctor` says when it would help.
It runs inside the wrapper:
it calls the btrfs ioctls,
`FICLONE`,
`renameat2` with `RENAME_EXCHANGE` and its own tree walk,
and it starts no program (no `cp`,
`rsync`,
`btrfs` or `mv`),
so it needs no tool besides the wrapper.
Run it inside the repository,
from the main checkout or from any linked worktree:
it finds the main checkout by reading `.git` itself.
It takes minutes on a large checkout and there is no time limit on it.
One command at a time works on a checkout:
it owns the checkout through a claim file beside the journal
(`.cli-git-migrate-<name>.owner.<generation>`),
a second command is refused with the owner's process id,
and a claim a killed command left needs no cleanup.
The journal is replaced by writing a sibling file that is created exclusively under a name of its own (the journal's name,
`.tmp`,
the process number and a clock reading),
synchronizing it and renaming it over the journal,
so a link or a file planted or left at a fixed name is never followed,
truncated or written through.
Releases up to 0.5.20 wrote one fixed sibling name and followed a link planted there.
The plain files a killed run left under the writer's own names (that fixed name included) are removed once a later write lands;
a link,
a directory or any other name beside the journal is left alone.

```sh
git monochromatic-git-policy-cli migrate-to-subvolume --dry-run   # preflight and plan; nothing is created
git monochromatic-git-policy-cli migrate-to-subvolume             # migrate; run it again after any stop and it resumes
git monochromatic-git-policy-cli migrate-to-subvolume --rollback [--discard-unreadable] [--discard-left-out]  # undo, finished or not
git monochromatic-git-policy-cli migrate-to-subvolume --remove-old [--discard-unreadable] [--discard-left-out]  # delete the original tree
```

The steps,
each recorded in a journal beside the checkout (`.cli-git-migrate-<name>.journal.json`):
create `<root>.subvol-new` as a subvolume;
create each linked worktree inside the checkout as a nested subvolume (`--no-nested-worktrees` keeps them ordinary
directories),
so that a later snapshot of the root holds an empty stub for each;
copy the tree,
cloning file data so that the new tree shares every data block with the old one (only metadata is copied);
repeat the copy as a delta that also deletes what the checkout lost meanwhile;
hold a marked `index.lock` (Git's own lock for writing an index,
the one lock that cannot be dropped) for the main index and for every linked worktree's index,
in the original before the last delta and in the new tree before the swap,
run the last delta and swap the two directories in one atomic call;
rename the original to `<root>.before-subvolume`;
carry over files that are newer in the original (writes that landed there after the swap),
while the new checkout holds the locks;
rewrite the stat fields of every Git index of the checkout and its linked worktrees from the copied files
(`--no-refresh-indexes` leaves them;
the first `git status` then hashes every file,
and runs the Git LFS clean filter on LFS files);
an entry is rewritten only when Git could trust it (its time is earlier than the index file's own) and
the original file still has the stat fields the entry records,
so a file edited behind Git's back stays dirty;
release the locks and verify that the root is a subvolume with a readable `.git/HEAD`.
A step that fails after the locks are taken gives them back before the command returns,
so a failed migration leaves no `.git/index.lock` for real Git to trip over;
a lock that holds another command's text is never removed.
A file turned into a named pipe after the folder listing is counted as one that changed and left where it is,
never waited for,
so no pass waits for a writer while it holds those locks.
The original tree is never deleted by the migration.
One measured run,
on a synthetic checkout of 121,260 entries (forty thousand tracked files in the checkout and in one linked worktree,
forty thousand ignored files) under a scope of `CPUQuota=200%` and `IOWeight=20`:
the copy took 8.34 s and 9.67 s in two runs,
each delta pass 0.81 s to 1.02 s,
the index rewrite 0.35 s and 0.40 s,
and the whole migration 11.55 s and 14.74 s.
The copy cost about 70 to 80 microseconds per entry and a delta pass about 7 to 8 microseconds per entry;
the pass under the locks is the delta pass,
so they are held for that long,
for the exchange,
and now also for the catch-up and the index rewrite.
Each lock file holds a token that names the migration.
A lock that another Git command holds when the migration needs it stops the migration with the file named,
and is never taken over,
exempted or removed;
the migration's own locks are recognised by their token when a run resumes.
Every entry is written under a temporary name and renamed into place,
so a stop never leaves a half-written file under its real name,
and a file that changes while it is copied is copied again.

A process whose working directory is inside the checkout keeps that directory:
after the swap its relative writes land in the original tree.
The preview and the run list such processes by number;
stop agent sessions and editors first,
and run `cd "$PWD"` in shells afterwards.

The command refuses,
with the cause and every way forward,
and changes nothing,
when:
the checkout is not on btrfs (overlayfs is named separately),
is a mount point,
is on another device than its parent
or is a symbolic link;
the parent directory has fewer free bytes than the metadata of the checkout's entries needs
(2048 bytes per entry:
one kibibyte measured per copied entry on btrfs,
written twice by the `DUP` profile;
the command lists every directory once to count the entries,
and the refusal names the count and both byte figures);
`<root>.subvol-new` or `<root>.before-subvolume` exists without a journal that explains it;
Git is in the middle of an operation (any of `index.lock`,
`MERGE_HEAD`,
`CHERRY_PICK_HEAD`,
`REVERT_HEAD`,
`BISECT_LOG`,
`rebase-merge`,
`rebase-apply`,
`sequencer`,
`HEAD.lock`,
`config.lock`,
`packed-refs.lock` or `shallow.lock` in `.git` or in a linked worktree's administrative directory);
the commit service has unfinished work in `.git/monochromatic-git-policy-cli/work/pending` or `claimed`.
A checkout that already is a subvolume with no migration recorded is no refusal:
the command says there is nothing to do,
exits 0,
and names `--remove-old` when the migration's original tree is still beside it.
Exit status 0 means done,
already done or previewed;
1 means a refusal;
2 means a step failed after the journal began,
and the message says to run the command again to resume or to add `--rollback`.

Files this user may not read (for example root-owned mode 600 logs written by a privileged run) stay in the original
tree and are listed in `.cli-git-migrate-<name>.unreadable.txt`,
and the run says so loudly.
A directory this user cannot list stops the run before the swap,
because copying around it with deletion on would erase its subtree from the new tree.
Because the original tree is then the only copy of the unreadable files,
`--remove-old` refuses while the list is not empty,
unless `--discard-unreadable` is given with it;
copy the files over with the needed privilege first
(for example `sudo cp --archive --reflink=always --parents`).

`--rollback` carries back files that are newer in the new root,
swaps the trees again (recorded in the journal before the call,
so a rerun after a stop never swaps twice),
rewrites the restored indexes,
removes the migration's own index locks and deletes the new subvolume,
nested subvolumes first.
Files that only the new subvolume holds and this user may not read cannot be carried back,
so `--rollback` refuses
while there are any,
unless `--discard-unreadable` is given with it.
Both `--remove-old` and `--rollback` refuse when the directory at the checkout path is not the one the migration
installed
(its device and inode are recorded with the migration's last step),
because a checkout moved or replaced by hand since then is one the migration never recorded.
The carry writes through a descriptor on the directory whose identity was checked,
so a checkout moved aside and another put at its path receives nothing,
and the old tree is kept when the name no longer leads to that directory.
Before it deletes the new subvolume,
`--rollback` compares the identity at that name with the recorded one on every path that reaches the deletion,
so a run resumed after the exchange was recorded keeps a subvolume another process put there
and names both identities.
Before it exchanges the two directories it proves that every byte the checkout still holds stands in the original tree,
the same reading a deletion makes,
and moves what it cannot place into `<root>.kept-from-the-deletion` and names it.
It says which entries the restored tree holds that the checkout no longer does:
the rollback puts the original directory back as it was and deletes nothing from it,
so every file deleted from the checkout since the migration is there again,
and the command names those paths (up to ten of them,
then how many more).
It also removes the loose ref files of the original tree whose name the checkout's `.git/packed-refs` holds,
and says the value each of them had:
Git reads a loose file before a packed value,
so a `git pack-refs` since the migration would otherwise put a branch back at the commit it held then.
`--remove-old` first carries into the checkout what was written to the original after the catch-up (files newer than
their copy,
and files the checkout lacks that are no older than the catch-up;
older ones were deleted on purpose),
then deletes the original.
An entry it left out that way is either a file deleted from the checkout on purpose or a file restored into the original
tree after the migration (an unpacked backup carries old timestamps),
and no check can tell the two apart:
the command counts them,
writes their relative paths to `.cli-git-migrate-<name>.left-out.txt` beside the checkout,
names them,
and deletes nothing until `--discard-left-out` is given with `--remove-old`
(or you delete the original tree yourself).
A rollback's carry back leaves an entry out the same way when the original tree holds another kind of entry at its
path,
and the new subvolume's directory there is the only copy of what it holds:
the rollback names those entries and deletes nothing until `--discard-left-out` is given with `--rollback`
(or you delete the new subvolume yourself).
The folder of this program's own lock-holder records,
`<common git dir>/cli-git-lock-holders/`,
is left alone whole by that carry
and never counts as an entry either kind of deletion holds back for:
those records are this program's bookkeeping of the commands it started in a tree,
and a record the checkout no longer holds is one a later command of this program swept there,
never a file you deleted or unpacked
(issue 6827).
Before either deletion removes a tree it proves that every byte the tree still holds stands in the tree that is kept,
by reading the bytes:
a modification time is not that proof,
because `touch`,
`cp --preserve`,
`tar --extract` and `rsync --archive` all set one,
so a file put back into the original tree from a backup has an old time and new bytes.
Every entry the proof cannot place is moved beside the checkout,
under the path it held,
into `<root>.kept-from-the-deletion`,
and the command names each one and finishes;
nothing deletes that folder later.
An entry the folder cannot take holds the deletion back,
and the refusal names it and both ways on.
The index and its lock,
this program's partial copy and its lock-holder records are this program's own bookkeeping and are neither proved nor
kept,
because a migration rewrites the stat fields of every index on purpose.
The proof reads a file only when its change time is at or after the moment the migration began,
and the change time is the kernel's and no program can set it,
so a quiet checkout is proved without reading it.
A checkout migrated by a release that has no such proof
(up to and including `0.6.1-alpha.59`) while other programs were writing into it should be compared against a backup:
those releases decided by modification time alone,
and a file whose time went backwards was deleted with the original tree.
Both deletions make the directories this user owns writable on the way down,
so a mode-555 directory does not stop them.
Both refuse,
before they delete anything,
when a directory below the tree is a nested subvolume or a mount point,
and name it:
its content is not part of the tree.
Move it out,
which keeps every file of it,
or unmount a mount point,
which keeps its contents,
then run the deletion again;
`btrfs subvolume delete` comes after those and is named for what it does,
because it destroys everything inside that subvolume,
which the deletion that refused cannot see.
A nested subvolume or a mount point that appears after that first look is refused where the deletion meets it,
with the same reason and the same ways forward;
the entries the deletion had already removed from that directory stay removed,
and everything beside them is left as it is.
Deleting a subvolume uses the kernel's destroy call where the mount has `user_subvol_rm_allowed` and otherwise empties
it and calls `rmdir`,
which the kernel allows for an empty subvolume root.

Risk you accept by running it:
it replaces or deletes files of the checkout while other programs may be changing the same files
(see "Other processes changing files"),
and a program that writes through an open file or a mapping,
or that renames or replaces a path,
between a check and the step that relies on it can lose that change.
Stop the programs working inside the checkout first.
The command says so once on standard error before it changes anything,
and in `--help`.

### Converting nested worktrees to subvolumes

`git monochromatic-git-policy-cli convert-worktree-to-subvolume [--dry-run | --abandon] [--jobs <count>] (--all | <worktree>...)` turns a linked
worktree that is an ordinary directory into a btrfs subvolume at the same path,
several worktrees side by side.
A snapshot of the main checkout shows a nested worktree that is a subvolume as an empty directory,
so converting the ones
under `.claude/worktrees/` once removes the work of setting each of them aside at every `git worktree add`.

- The worktrees share nothing but the filesystem (each has its own administrative directory,
  index,
  claim file and journal),
  so they are converted side by side,
  as many at once as the host allows:
  the threads this process may run less an eighth of them (at least one,
  none when only two),
  no more than the free memory holds at the measured peak of one conversion,
  never more than sixteen (the measured point past which the filesystem gains nothing),
  and no more than `--jobs <count>` when it is given.
  The report is the one a run of one worktree after another gives:
  each worktree's name and lines together,
  in the order named (with `--all`,
  sorted by path),
  whichever finishes first,
  with the lines of the first unfinished worktree shown as they happen.
  A worktree named twice is converted once and then found converted.
- A worktree that fails after its journal began does not stop the others.
  It keeps its journal and says so,
  every other worktree is converted,
  the closing line counts the failures,
  and the status is 2;
  running the same command again finishes the failed ones.
  Releases before this one stopped at the first failure.
- `--dry-run` lists each worktree and either `would convert` or why it is skipped:
  locked,
  an `index.lock`,
  an operation in progress,
  a modified tracked file,
  a process with its working directory or an open file inside it,
  a worktree registered inside it,
  or a converting directory that no journal owns.
  Run it first;
  it changes nothing.
- Without `--dry-run` the command takes no lock.
  It owns the worktree through a numbered claim file in the administrative
  directory (`cli-git-convert.owner.<generation>`) that names its process;
  a second command that finds a live owner skips the worktree and names that process,
  and a claim a killed command left needs no cleanup.
  A conversion is also refused while a `migrate-to-subvolume` of the main checkout runs,
  and that command is refused while a conversion runs.
  Then it creates `<path>.cli-git-converting` as a subvolume and records its identity,
  copies the worktree into it with cloned data,
  takes the
  administrative directory's `index.lock` with its own token only for the rest (the long copy runs without it),
  proves the copy equal with a second pass,
  swaps the two directories with one exchange,
  checks that the path is the subvolume it created
  and has the same `.git` bytes,
  rewrites the index stat fields so the first `git status` stays fast,
  gives the `index.lock` back,
  and removes the old tree only when it is the directory it recorded and the installed worktree holds all of it.
  A `cli-git-convert.lock` file that release 0.5.20 or older left is removed when no command holds it,
  and a conversion
  that release left unfinished is completed by running the command again.
  The registration never changes:
  the path and the bytes of the `.git` file are the same.
- The old tree is kept,
  and the run says why,
  when a process still holds it,
  when anything in it differs from the installed worktree (size,
  modification time,
  kind,
  link target) or is missing there,
  or when it contains a subvolume or a mount point,
  which this command does not delete.
  Nothing is ever copied from the old tree into the installed one,
  so an edit made to the installed worktree is never overwritten;
  whoever knows which version is wanted settles it by hand and runs the command again.
- A quoted line in any attributes file,
  an attribute source chosen with `GIT_ATTR_SOURCE`,
  `attr.tree` or `--attr-source`,
  or a filter,
  `ident` or encoding attribute that may apply to a file whose recorded size and times cannot vouch for it,
  makes the command refuse that worktree and name the reason,
  instead of deciding by the file's content.
- Where Git reads its system configuration file and its system attributes file from is a fact only the real Git the wrapper
  forwards to can give (`git var GIT_CONFIG_SYSTEM`,
  `git var GIT_ATTR_SYSTEM`,
  learned once per executable and cached).
  The command resolves that Git itself,
  as every command that forwards does,
  because the wrapper puts the variable that names it only into the environment of the Git processes it starts,
  never into its own.
  Release 0.5.20 and older read their own environment,
  found no Git named,
  and skipped every worktree whose index entries the stat data could not vouch for with
  "the Git configuration cannot be read without running Git";
  this release judges those worktrees by content.
  Where no real Git is found,
  such a worktree is still skipped with that reason,
  which is the safe side.
- Risk you accept by running it:
  it deletes the old directory,
  and it cannot stop another process from changing the worktree
  while it works (see "Other processes changing files").
  It says so once on standard error before it starts,
  and in `--help`.
- Run the same command again after any stop:
  it completes the conversion in place.
  `--abandon` undoes one that has not reached its swap,
  destroying only the subvolume its journal says it created,
  and refuses while a process has a shell or a file open inside it (the process is named).
  The scan runs again immediately before the destroy,
  so the window is one check wide;
  it is not closed,
  and a shell that enters the copy in that window is left in a `(deleted)` directory whose writes fail.
  The identity of a leftover stage,
  and the two directories a rollback exchanges,
  are read again in the step before the call
  that uses them,
  so a directory another program renames into the name inside that interval is destroyed or exchanged:
  neither call takes a descriptor,
  and binding them would need one.
  It also reaches the copy a conversion left behind when its worktree was removed before the
  conversion was finished (a worktree path without a `.git` that still has `<path>.cli-git-converting` beside it):
  the copy is destroyed,
  nothing is destroyed while a process is inside it,
  and nothing is destroyed whose identity is not one the conversion recorded beside the worktree
  (`.cli-git-convert-<name>.leftover-stage.json`),
  so a directory someone put at that name is kept and named.
- Measured on a fixture of four ordinary worktrees of 22.3 thousand entries each:
  4.2 s per worktree under a scope of `CPUQuota=400%`,
  load average 6 to 10.
- Stop sessions that have a working directory in the worktree first;
  the command refuses while one does.

### Repairing package-manager state in a new worktree

A copy keeps symbolic links and build state exactly as they were,
which is wrong for tools that record where they were installed or built.
pnpm's links climb out of the tree by a fixed number of levels to reach the shared store,
so in a worktree at another depth they are dead,
and Node then resolves the name through a parent `node_modules` to the source's packages without any error.
Cargo bakes the source's paths into what it built (`CARGO_MANIFEST_DIR`,
build script output).
The toolchain launchers copied into `.cache/chromapm-launchers` name the lock the source holds
(`chromapm.lock.json`).
After the ladder (or Git's checkout) and the ignored-file copy,
the wrapper repairs each tool's own state in the new worktree.
Cargo's build state is planned and cleaned here;
the two tools that rewrite link layouts in place are the commit service's work whenever a service answers,
and the add's own when none does:

- pnpm:
  `pnpm install --offline --frozen-lockfile` first,
  when `pnpm-lock.yaml` and `node_modules` are both there.
  Only when that offline install fails because pnpm's offline metadata mirror lacks a package
  (`ERR_PNPM_NO_OFFLINE_META`),
  the wrapper runs the same install once with the network,
  `pnpm install --frozen-lockfile`,
  and goes on.
  The frozen lockfile and pnpm's release-age and supply-chain checks still decide what is accepted.
  One line on standard error and the record's `note` field say the wrapper did and name the package.
  Any other offline failure starts no online install.
  When the online install fails too,
  the record's `lastFailure` names both failures,
  and the notice names the missing package and `pnpm --dir <worktree> install --frozen-lockfile`.
  A later merge that changes `pnpm-lock.yaml` in a linked worktree hands the service this same relink,
  and says plainly when the service will relink it,
  when no service can take it,
  or when the checkout is the main worktree
  (see "Merging").
  The `pnpm` is the first one on your `PATH` (in this repository the pnpm-shadow,
  whose warnings are shown only if the run fails).
  The add writes this tool in the `relink` record it hands over,
  and the service runs it there after the add returns.
- Cargo:
  for each Cargo workspace,
   the source's external build directory is filled in after the add returns,
   by the commit service's clone of it into the worktree's when the worktree has none,
   then `cargo clean --offline --package <member>` runs for every member
   (a `Cargo.lock` the clean would rewrite is put back as checked out,
  so the worktree is not dirty).
  Where the copy carried the worktree's own build state inside the worktree,
   the add moves that state aside in one rename before it returns and the commit service cleans it,
   so a build you start at once finds no build directory and compiles everything itself:
   correct,
  and slower than a build that waits for the service's clean.
   The worktree's own crates never come back from the repair as fresh artifacts with another checkout's paths.
  The clean that still runs inside the add,
  which is the case only where the copied state cannot be moved aside,
  runs in a worktree you may already be working in,
   and nothing read afterwards can tell Cargo's own rewrite of the lock from a newer one of yours,
   so the bytes standing there when the clean ends are kept whole under the repository's Git directory,
   in `monochromatic-git-policy-cli-displaced-locks`,
   under a directory named by the lock's path in hexadecimal,
   and the success line names each copy.
  A lock whose bytes cannot be kept there is left as the clean found it and the worktree shows the difference.
  The clean the commit service runs after the add returned never writes your `Cargo.lock`:
   it passes `--locked`,
   asks Cargo for the resolution a stale lock needs as a step of its own,
   and puts the checked-out lock back only when the file still holds exactly what that resolution wrote.
  A `Cargo.lock` you write while that clean runs is left exactly as you wrote it,
   even one that lands in the moment between the repair's last look and its restore:
   the restore replaces the file itself in one step and puts back what it found there,
   so your write stays and the checked-out lock is the copy kept under the repository's Git directory.
  A `target` or `node_modules` you keep as a link to a directory outside the worktree is left alone:
   a clean or an install through it would delete or rewrite the files of the checkout the link names,
   so the repair does nothing there and your first build recompiles what it needs.
  Registry and git dependencies stay reused;
  the worktree's own crates rebuild with their own paths.
  A file or directory in the source's build directory that you cannot read is left out of the clone and counted in the success line;
   the source is never touched.
  The workspaces are planned side by side,
  on as many threads as your machine's available parallelism.
- Toolchain:
  `chromapm install --frozen-lockfile`,
  written into the same `relink` record as pnpm when the worktree's launcher records still name another checkout's lock.
  The wrapper looks for `chromapm` on PATH,
  then at `.cache/chromapm-bin/chromapm` in that worktree.
  If the link is missing,
  the worktree's launcher record can still identify the installed program.
  The command repairs links and downloads missing tools at the versions in `chromapm.lock.json`.
  The success line includes the summary printed by `chromapm install`.
  The install answers only for the launcher names your worktree's lock declares,
   so a launcher record for any other name is a copy of an older release's layout:
  it is removed,
   with the launcher beside it,
  instead of being reported as package state that was never relinked.
  A record a relink had set aside when it was stopped is put back by the next one,
   and one whose name holds another record by then is kept rather than replaced or discarded:
  one line in that worktree's Git directory names the file and the `mv` command that puts it back.

A successful add says Git created the worktree.
If the report says `has work queued`,
the time marked `queued in` measures the hand-over.
The background tool may still be running or may later fail.
A clone can contain stale links or lose them during an unsuccessful install.
Node can then resolve a package in the parent checkout.
Check the link in the importing workspace before relying on the result.
The [registry check](doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
shows how to prove which package loaded.

A Cargo job the wrapper saved can still run even if the service did not answer.
A failed write gives no receipt.
Your first build can compile missing dependencies itself.
For a relink the report names the record and the commit service's journal.
Look for the record in `<git-common-dir>/monochromatic-git-policy-cli/work/{pending,claimed,done,failed}`.
In `done` the service finished the record;
when that relink fetched missing metadata once with the network,
its `note` field says so and names the package.
In `pending` or `claimed` it still has work to do.
In `failed` it gave up,
and its `lastFailure` field names the last try's answer,
so the record itself says why after the worktree's notice and the reason beside the queue are gone.
For a pnpm missing-metadata failure that also failed online,
`lastFailure` names both install failures.
The notice for a failed record has the same ID.
When no service can answer,
for instance in a container without a user service manager,
or a service reads the wake and does not claim the record,
the add relinks the worktree itself,
prints one line saying so while it runs unless `--quiet` is given,
and settles the record it claimed as `done` when the relink finishes.

The service retries a failed relink because concurrent installs can interfere with one another.
Its journal says when the record has reached the retry limit.
In the affected worktree,
run `git add --dry-run -- package.json` when that file exists,
or name another tracked file.
This command leaves the index alone and prints the last error the service kept,
or directs you to the journal if no answer survived.
Commands such as `git status` can leave the notice waiting.
Check the cause before retrying.
For example,
a frozen offline install can need a [missing registry mirror](../../../doc/troubleshooting/pnpm-offline-verifier-metadata-mirrors.md).
The remedy depends on the tool that failed.

```text
monochromatic-git-policy-cli: the package state of <worktree> was not relinked successfully. Package links may be missing or may resolve to another checkout. The wrapper tried 3 times and gave up. The last try failed with: pnpm: exit status 1: ERR_PNPM_OUTDATED_LOCKFILE. Check the cause and correct it before retrying the affected tool with `pnpm --dir <worktree> install --offline --frozen-lockfile` or `cd -- <worktree> && pants --no-pantsd run //:chromapm.install`.
```

Run `pants --no-pantsd run //:chromapm.install` in the affected worktree to retry that part of the repair.

When the last try failed because pnpm's offline metadata mirror lacked a package,
the notice names that package and `pnpm --dir <worktree> install --frozen-lockfile`,
the one online command that fetches it and relinks the worktree.
A relink record that failed for this cause before this online retry existed names its worktree in the failed record;
for each such worktree that still exists,
run `pnpm --dir <worktree> install --frozen-lockfile` once to give it its links.
The failed records of 2026-12-20 are under `<git-common-dir>/monochromatic-git-policy-cli/work/failed/relink-*`
and their `parent` field and repository name the worktrees.

The line waits in that worktree's own Git directory,
so only a command run there shows it,
and one command shows it once.
When that directory cannot be proved to be the worktree the record is about,
or refuses the words (a read-only administrative directory),
the line waits in the Git directory of the worktree whose command added the new one instead,
so a command there shows it;
it is never left in a Git directory this wrapper made again,
which no command in that checkout would read.
A record whose service was killed on every try has no answer to quote,
and its line says no answer was kept for it and that the commit service's journal holds the rest,
rather than guessing at what happened.
If the service is killed between writing that line and giving the record up,
the next round writes the same line again,
so you may read it twice;
you never read a different one.

Nothing runs for `--no-worktree-copy` or `--no-checkout`.
`--quiet` silences the line that says the add relinks the worktree itself and the one line that reports success;
a failure is always printed.
When a tool is missing,
its offline data is incomplete,
a lock does not match or the run exceeds its limit,
the add still succeeds and prints one line that names the reason and the command to run,
such as `pnpm --dir <worktree> install --offline --frozen-lockfile`.
Another process changing files while a worktree is copied or repaired is your risk and is not defended against,
except for the `Cargo.lock` a repair's clean rewrites:
the bytes that clean displaces are kept under the repository's Git directory and the success line names them.
Times measured on this repository are in `doc/planning/cli-git-main-worktree-ignored-copy.md`,
section "Package-manager state of a new worktree".

#### The clone route's repair and its watches, reached by the add's end

A clone-filled worktree is repaired at the add's end through the same repair a copied worktree gets,
so where the ZFS route serves an add,
`pnpm install --offline --frozen-lockfile`,
the Cargo prewarm and member clean,
and the chromapm launchers' repair run there too.
The end of that add then asks whether the slot still names the directory object the record holds:
`src/making_and_mounting_a_worktree_clone/the_state_of_one_zfs_clone_slot/` decides whether a watch set before the mount is blind,
because a mount over the slot covers the directory object Git registered there,
and writes the sentence naming the watches you must reopen;
it never reopens another program's watch and never stops Git's fsmonitor daemon.
The add's end prints that sentence once,
after the repair and before it writes the record's last phase.
Where the comparison cannot read the record's object or the slot,
it prints one line saying so instead.
Neither changes the add's status or its records.
The separate ignored-file copy does not run for an add the route serves:
`run_a_zfs_add` answers the whole add before the ladder that copies ignored files.
The clone's own tree already carries your ignored files as of the snapshot it was made from.
An add the route declines still gets that copy,
exactly as before.

### Version and help

The wrapper runs the real Git
for the top-level `--version`,
`-v`,
`--help` and `-h`,
so Git's own output and exit status come first and are never changed.
Standard output is byte for byte Git's own.
Only when Git exits with status 0 does the wrapper add plain text to standard error,
so a person can tell that a policy wrapper sits in front of Git
while a program that reads Git's version from standard output sees only Git's line.
When Git exits with another status,
or a signal ends it,
nothing is added and the wrapper returns Git's status.
Global options before the query,
such as `git -C <directory> --version`,
behave the same.
A subcommand's own help,
such as `git commit --help`,
is untouched and so is every other query
(`--exec-path`,
`--html-path`,
`--man-path`,
`--info-path`,
`--list-cmds=<group>`):
the wrapper replaces itself with Git and their output is byte for byte Git's.

`--version` and `-v` add exactly one line on standard error,
where `<version>` is this crate's version and `<path>` is the real Git the wrapper resolved:

```text
monochromatic-git-policy-cli <version>, shadowing git at <path>
```

`--help` and `-h` add on standard error a blank line and a short section:

```text
monochromatic-git-policy-cli <version> sits in front of this git
It adds repository policies on commit, push and worktree commands,
the `git monochromatic-git-policy-cli` management command (`git monochromatic-git-policy-cli --help`),
and `git monochromatic-git-policy-cli doctor`, which lists the traditional hooks a repository holds.
real git: <path>
```

A script that reads `git --version` from standard output gets only Git's line.
The wrapper's own findings stay JSON lines as described under "Output and exit status";
this text appears on standard error only for these four spellings.

### Wrapper-only options

A wrapper-only option is removed before Git sees the arguments and applies to that one invocation.

- `--no-enforce-<policy id>` skips one policy,
   for example `--no-enforce-final-newline`,
   `--no-enforce-markdown/autofix` or `--no-enforce-security/forbidden-strings`.
- `--no-enforce-worktree` skips `linked-worktree-only` for the forms listed in "Discarding commands"
  and "The remote settings every worktree shares".
  Write it directly after the subcommand,
   for example `git restore --no-enforce-worktree -- <path>` or
  `git remote --no-enforce-worktree set-url origin <url>`.
  The ignored-files transform is applied before the opt-out is read,
  so a `git checkout` or a `git switch` under this option still carries `--no-overwrite-ignore`,
  and Git may refuse it where the person asked the guard to step aside;
  `--overwrite-ignore` is the spelling that gets past it.
- `--no-enforce-worktree-branch` skips `branch-worktree-only`.
- `--no-enforce-bulk-add` skips `add-explicit`.
- `--no-enforce-shallow-fetch` skips `shallow-fetch`,
   written directly after `fetch` or `pull`.
- `--no-worktree-copy` lets Git make an ordinary directory and skips the copy of ignored files.
  Put it before Git's worktree options,
  as in `git worktree add --no-worktree-copy --detach ../topic HEAD`.
  You can also put it before `worktree` or immediately after `worktree`.
  If Git reports “unknown option” for `no-worktree-copy` after `--detach` or `--quiet`,
  move the wrapper option before those flags.
  A value such as the reason in `--lock --reason --no-worktree-copy` stays a literal reason.
- `--cli-git-keep-going` reports every finding of the command in one run instead of stopping at the first blocking one.

### Hints

Every block and every divergence from real Git's behavior says what you were probably trying to do and how to proceed.
A JSONL event (a finding,
an engine failure or a warn-unsafe notice) carries the hint in its own `hint` field,
beside a `message` that is unchanged from the retired wrapper's text.
A plain notice (an internal error,
a push stopped by its deadline or its output cap,
a lock wait that gave up,
a failed worktree copy,
a real Git that cannot start,
a commit that normalization emptied) ends with the hint.
The rejections that already carry their own alternatives (`require-root`,
`linked-worktree-only`,
`branch-worktree-only` and the commit-only rules) keep them in the message.
The `final-newline` finding says what corrects the file where the finding is made:
an `add` and a direct check name `git monochromatic-git-policy-cli fix -- <path>` and the `git add -- <path>` staging after it,
which are the steps that work where the add is refused at `error` severity,
and which also correct an index that already holds the bytes;
the same two places name a commit's own correction for a commit that names the file,
as in `git commit -- <path>`,
because a commit whose selection is read-only (`-p`,
`-i`,
`--include`) records the bytes it takes as they are;
a commit whose selection is read-only says to edit the file and stage it again;
and a landed commit and a pushed commit say to edit the file and commit the correction,
because nothing corrects bytes that are already recorded.
A commit that goes on to land reports the bytes it holds,
not the index the pass read before it:
the staged-lifecycle sentence is dropped once the commit lands,
and the landed sentence follows from the post-commit gate,
so the person reads one sentence about the file and it is still true.
`src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/hints_after_a_finding.rs` holds the texts,
and its tests fail when a finding code or an engine failure code has no hint.
The hint never says that a commit which may correct the bytes corrects them,
because a lifecycle that corrects applies its correction in a pass of its own and reports no finding at all:
the run prints a `fix-summary` instead.

### Discarding commands

`linked-worktree-only` rejects a command form that can overwrite or delete uncommitted work by itself.
The rule is:

- In the main worktree such a form is always rejected,
   clean or not,
  except a `git checkout` that overwrites,
   which runs there when the tree's status lists nothing at all:
   the wrapper asks Git for that status with untracked and ignored files listed,
   and the refusal stands,
   in the words below,
   as soon as it lists anything,
   a tracked change,
  an untracked file or an ignored file alike.
  The question is one `git status --porcelain=v1 --untracked-files=normal --ignored` in the worktree the command
   would run in,
   which the caller's `-C` chain and `--work-tree` decide as they decide it for the refusal;
  Git names an untracked or ignored folder as one entry rather than every file below it,
   and the answer is read for one entry and not for the whole list.
  A status that fails,
   is cut short or cannot be read is never read as "lists nothing",
   and the refusal then stands.
  This costs one status read before each such command in a main worktree,
   and it is what lets a tool force a commit out in the clone it made seconds earlier (issue 6790).
- In a linked worktree it is rejected while the worktree holds uncommitted tracked changes
   (for `git clean`,
  also untracked files),
   and runs when the worktree is clean.
- An ignored file is not a reason to refuse a clean in a linked worktree,
  by the owner's decision of 2026-11-10 ("Allow and log",
  because a refusal only moves the same loss to `rm -rf`):
  `git clean -x` counts tracked and untracked files only,
  and `git clean -X` deletes ignored files and nothing else,
  so that one runs whatever the worktree holds.
  Both exit with Git's own status and leave one audit line naming the command and the worktree,
  and its `dirty` field is `null` for `git clean -X`,
  because no question was asked.
  The main checkout still refuses both.
- A `git clean -fd`,
  which keeps the ignored files,
  is not rejected for an ignored file,
  though the rules above still reject it in the main worktree and in a linked worktree that holds
  uncommitted changes or untracked files.
  Its own report ends with the hatch advice,
  and the report a `git clean -x` gets names the whole form,
  `git clean --no-enforce-worktree -fd`,
  which deletes the untracked files and keeps the ignored ones.
  `git clean -nx` and `git clean -nX` are the dry runs that list what each would delete.
- A clean in a linked worktree at two forces keeps each nested Git repository it would delete,
  moving it whole beside the audit log and naming it before Git runs.
  Git prints the names it deletes from the directory the clean runs in,
  so a clean typed in `sub` prints `Would remove ./inner`
  (measured with Git 2.56.1);
  each name is resolved against that directory,
  and a name that reaches the directory the clean runs in deletes nothing,
  because Git refuses to remove its own working directory.
  A `git clean -X` that names its own exclusions (`-e`,
  `--exclude`) is measured by Git's own dry runs of that clean,
  because those patterns decide what it deletes and a status cannot see them:
  the clean as typed and the same clean without the patterns are printed by Git,
  and the command is refused while only the patterns call a path ignored,
  because that path is an untracked file the clean would lose.
- A form that only moves `HEAD` (`git checkout <branch>`,
  `git switch <branch>`) is rejected in any worktree only while it holds uncommitted tracked changes.
- A `git rm`,
  a `git mv` and a `git checkout-index` read a force by its first spelling,
  so `git rm -f --no-force <path>` and `git checkout-index -f --no-force <path>` are refused with
  the message below where Git refuses the command or runs it itself;
  a `git checkout` and a `git switch` read theirs by the last spelling,
  as Git's own option table does.
- A forced form reads its first positional word the way its own Git command resolves it:
  `checkout` and `switch` take a local branch of a name that is both a branch and a tag,
  map a symmetric range `A...B` to the merge base Git writes,
  and guess a local branch from a single remote-tracking ref unless `--no-guess` or
  `checkout.guess=false` turns that off,
  while `reset` and `read-tree` read the tag first and accept no range.
  `git checkout -f 'other^{tree}'` and `git reset --hard 'other:'` name a tree where the form writes a commit,
  so Git refuses them before writing anything
  (`fatal: Cannot switch branch to a non-commit` and `fatal: Could not parse object`,
  measured with Git 2.56.1) and the guard leaves that refusal to Git.
  A word Git resolves to no object writes no path and is left to Git's own refusal too.
  A tree whose object cannot be read,
  and a read a signal ended,
  are a failure that names the word,
  because a question Git cannot answer is never read as clean.
  A forced `checkout` of a name only a remote-tracking ref holds is refused only while that
  branch's tree holds an ignored or untracked entry at a path it writes,
  and runs when nothing stands in the way.
- Every fact the guard asks Git is bounded,
  and the two file-system reads beside it are not:
  whether `<git dir>/index` exists (`symlink_metadata` in
  `src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/does_this_worktree_hold_uncommitted_state.rs`) and the walk of a directory a clean would delete
  (`read_dir` and `symlink_metadata` in
  `src/running_the_real_git_program/what_clean_deletes_and_which_config_file_is_read_or_written/command_clean_nested_repositories.rs`).
  A mount whose server stopped answering holds the command there until the mount answers or the person ends it.
- A `git checkout` or `git switch` that changes any file is forwarded with `--no-overwrite-ignore`,
  so Git itself refuses a switch that would replace an ignored file the target branch tracks,
  and names the file instead.
  Nothing is lost when nothing would be replaced,
  and a person who means it can still write `git checkout --overwrite-ignore <branch>`.
- A forced `git checkout -f`,
  a forced `git switch -f` and a `git reset --hard` (`--merge`,
  `--keep`) override that token,
  so in a linked worktree they are rejected while the worktree holds an ignored file at a path the tree they
  write tracks,
  or where one of those paths needs a directory,
  and the rejection names the path.
  The tracked state of the worktree is still what makes the worktree clean or dirty.
- A written path outside the worktree,
  or one reached through a link,
  never stops a `git checkout-index --prefix` or a `git read-tree -u --prefix`:
  the command runs,
  and the wrapper names the overwritten files and links afterwards in one short notice that says it kept no copy
  (the owner's answer of 2026-12-17,
  "Only warn").
  What stood at those places or on the way to them is read before Git runs and again after it;
  the notice lists at most five paths and the number of the rest,
  names none Git left alone and nothing when the command failed before it wrote,
  and `--quiet` or `-q` silences it as it does the wrapper's other notices.
  A look before the run that fails still runs the command and writes one line saying the wrapper could not tell what stood there.
  A `git mv` destination outside the worktree is still refused while an entry stands there,
  and a place inside the worktree is still refused while an ignored or untracked entry stands there,
  with the opt-out as for the other commands that discard.
- A form that writes worktree files is also rejected while the worktree holds an edit an index mark hides:
   `git status` does not compare the worktree copy of an entry the index marks `assume-unchanged` or `skip-worktree`,
   so the tracked state above reports a clean worktree while the person's bytes stand at a tracked path.
  The guard compares those entries itself,
   hashing each worktree file the way Git hashes it when it fills the index,
   so the repository's own filters and line-ending rules decide,
   and so a modification time that was put back proves nothing.
  A regular file's executable bit is compared too,
   while the repository's `core.filemode` records it,
   because a forced form sets that bit back to the index's mode and keeps no copy of the person's mode;
  A group or other execute bit alone is no change,
   since Git records only the owner execute bit.
  A link is compared by its own object,
   because `git hash-object` follows a link instead of reading the text Git stored.
  A path whose file is not in the worktree holds nothing to lose,
   which is exactly what a sparse checkout's entries are.
  Which forms are asked follows Git's own behaviour (measured with Git 2.56.1):
   `git reset --hard`,
  `git checkout -f`,
  `git checkout -- <path>`,
  `git switch --discard-changes`,
  `git restore`,
  `git read-tree -u`,
  `git checkout-index -f` in the worktree,
  `git rm -f` and `git mv -f` write an `assume-unchanged` entry,
   while `git reset --keep`,
  `git reset --merge`,
  `git read-tree -m -u` and the forms that only move `HEAD` leave it.
  A `skip-worktree` entry is written only by the spellings that name it,
   `--ignore-skip-worktree-bits` on `git checkout`,
  `git restore` and `git checkout-index`.
  A forced `git rm` is asked about `skip-worktree` entries too,
  because `--sparse` lets Git delete an edit the mark hides.
  The rejection names the paths and the mark,
   and `git ls-files -v` prints the mark of each entry.
- A recursive form is rejected while a submodule's own worktree holds uncommitted tracked changes:
   `git checkout -f --recurse-submodules <tree>`,
  `git switch --discard-changes --recurse-submodules <tree>`,
  `git reset --hard --recurse-submodules`,
  `git read-tree --reset -u --recurse-submodules <tree>`,
  and `git restore --recurse-submodules -- <submodule>`,
   move each submodule to the commit the target tree records,
   writing that submodule's own worktree.
  The outer status names nothing there while the repository sets `submodule.<name>.ignore`,
   which `git help config` documents,
   so the guard asks each submodule that is checked out in its own repository.
  It asks for tracked changes alone,
   because a recursive form leaves a submodule's untracked and ignored files where they are (measured with Git 2.56.1),
   and a submodule the guard cannot ask stops the command.
  A region that spells no `--recurse-submodules` is answered by `submodule.recurse`,
   which Git honours for all five forms.
  The rejection names each submodule and the paths its own status lists.
- A form that only moves `HEAD` also runs where the Git directory has no `index` file,
  the state `git clone --no-checkout` leaves:
   Git sees an initial checkout there (`is_index_unborn` in `read-cache.c`,
  `initial_checkout` in `builtin/checkout.c`),
   while `git status` lists every committed file as a staged deletion.
  An `index` file that exists,
  empty or not,
  never counts as absent,
  a `GIT_INDEX_FILE` that names another index is not read as absent,
   and `git checkout -f`,
  `git reset --hard` and the other forms that overwrite stay rejected.
- A status Git cannot read stops the command instead of reading as clean.
- `git stash drop` and `git stash clear` delete entries of `refs/stash`,
  the one stash every worktree of the repository shares,
  so they are rejected in a linked worktree while the repository holds an entry,
  whatever that worktree's own status says.
  `git stash list` and `git stash show` read the stash,
  and `git stash branch <branch>` moves an entry into its own branch and keeps the work,
  which runs in a clean linked worktree and is rejected in the main worktree and in a linked
  worktree that holds uncommitted changes,
  because it is a stash form that changes state.
- The abort forms of `git merge`,
  `git rebase`,
  `git cherry-pick`,
  `git revert`,
  `git am` and the `--skip` forms of the last three operations are decided by the operation in progress,
  not by the status,
  because an operation that stopped with conflicts makes the status dirty by itself:
  one whose only changes are the operation's own runs exactly as Git runs it,
  one that would discard your own work is refused (nothing is copied),
  one whose operation is not waiting is left to Git (which refuses it and discards nothing),
  and the same rule holds in the main worktree,
  in a linked one and outside a worktree,
  as the owner decided on 2026-11-13 ("Same rule everywhere").
- Repositories under an allowlisted tool directory are exempt:
  uv's cache (`UV_CACHE_DIR`,
  else on macOS `~/Library/Caches/uv` when that directory already exists,
  else `XDG_CACHE_HOME/uv` for an absolute value,
  else `~/.cache/uv`),
  and Cargo's build-script output directory (`OUT_DIR`,
  which Cargo sets for every build script and passes on to what it starts),
  where a crate that vendors another project clones it and runs Git in that clone,
  as `libghostty-vt-sys` did with Ghostty,
  and Cargo's build directory (`CARGO_BUILD_DIR`,
  else `CARGO_BUILD_BUILD_DIR`,
  else `CARGO_TARGET_DIR`),
  which is the whole tree those clones stand in,
  so a step that runs Git there without `OUT_DIR` is exempt too;
  a relative value names nothing,
  and a repository a person deliberately keeps under it gets no worktree policies.
  An empty value of any of these variables counts as unset.
  The exemption is chosen by the environment of the command itself,
  so the wrapper says on standard error which variable exempted the repository and which directory it named,
  because a variable that happens to name a repository turns the guard off for it.

The guard reads the command Git will run,
not the word on the command line:
an ordinary Git alias is expanded as Git expands it,
up to 64 expansions,
and a chain longer than that is left to Git as a command the wrapper could not read,
the decision is taken on the expansion,
and the same expansion is what the fixed transforms rewrite and the wrapper forwards.
`git config --null --list` decides which value Git keeps when both spellings of one alias are set,
so the last one in config order runs,
and the value is split on space,
TAB,
LF and CR only,
keeping the empty last word a trailing whitespace character leaves.
Two ordinary aliases are left to Git as you typed them,
because the expansion the wrapper read is not the command that runs:
one whose value moves the directory or sets an environment variable,
which Git refuses and runs nothing for,
and one whose name an installed `git-<name>` program carries,
which Git runs before it looks any alias up.
A shell alias (`!...`) is a shell command,
which no reading of its text can judge,
and Git runs it with its own `git-core` directory first on `PATH`,
so the `git` inside it is whichever `git` that directory holds:
on this machine `/usr/lib/git-core/git`,
a link to the real Git,
which runs the command with no guard.
A system whose `git-core` holds no `git` leaves the rest of `PATH` to answer,
and an installed wrapper is then that shell's Git:
it judges the nested command as the direct command it is,
from the directory Git ran the shell in and with the `GIT_DIR` Git gave that shell,
so the same words are refused there where the direct spelling is.
Which of the two answers is nothing this wrapper decides;
its own `PATH` and Git's exec path do.
One plain form of it is read,
only so the guard can decide:
a value whose bytes are letters,
digits,
or one of `-` `_` `.` `/` `:` `=` `@` `+` `,`,
with spaces and TABs only between its words,
every other byte leaving the value unread,
whose own words name no global option,
and whose first word after the `!` and any blanks is `git`.
A blank there is a space or a TAB,
so `! git reset --hard` and a TAB after `!git` are read as `!git reset --hard` is.
Git appends your own words to that value,
so `-c 'alias.wipe=!git' wipe reset --hard` is refused where `git reset --hard` is,
and so is `-c 'alias.wipe=!git reset --hard' wipe`;
those words may begin with a global option,
and a value whose own words name another `!` alias is followed through the shells it starts,
up to four of them.
The guard judges the state the nested `git` acts in:
the directory Git runs the shell in,
with the Git directory Git gives that shell,
then your own options and then your words.
Git gives the shell a `GIT_DIR` whenever you named a repository or a work tree
(`--git-dir`,
`--work-tree`,
`GIT_DIR` or `GIT_WORK_TREE`),
its own configuration sets `core.worktree`
(also when `extensions.worktreeConfig` is on and `config.worktree` sets it),
the repository is bare,
the shell's directory is inside a Git directory,
or the working tree's `.git` is a file that points elsewhere;
from a plain main checkout that does none of these it gives none.
A `core.worktree` the repository's own configuration sets is why a main checkout can give one from a
subdirectory as an absolute path,
which a nested `-C` does not move.
So from a linked worktree `git g -C <another worktree> reset --hard` writes that other worktree's files
with your index and `HEAD`,
and the guard refuses it as that state,
while `git -C <another worktree> reset --hard` typed directly writes and resets that worktree alone.
Every other shell alias runs as Git runs it,
with no guard:
`!sh -c 'git reset --hard'` and `!git -C <directory> reset --hard` included.
An alias the guard reads is still forwarded as you wrote it,
because the shell keeps the `GIT_DIR` and `GIT_PREFIX` Git gives it.

Two commands are never rejected and always leave one audit line (outcome `logged`,
with `writtenBeforeGitRuns` `true`,
because the line is written before Git runs and cannot say whether Git ran the deletion or refused it),
by the owner's decision,
also when `--no-enforce-worktree` is given:

- `git worktree remove`,
  because agents are as likely to run `rm -rf`;
  the line names the worktree,
  whether `--force` was given,
  the `HEAD` it was on,
  and how many tracked paths differed from it
  (and says that it counted tracked changes only).
  That count is a best-effort fact read under a two-second bound,
  and the line leaves it out when the read does not answer in time,
  so a disk other sessions are hammering never holds your removal:
  a linked worktree of this repository's size answers in about a third of a second,
  and took more than 5 s under that load before the bound.
- `git branch -d`,
  `git branch -D` and `git branch --delete` from the main worktree;
  one line per branch names the branch,
  the reference it took (`refs/heads/<name>`,
  or `refs/remotes/<name>` with `-r`/`--remotes`),
  its commit and whether it was already merged,
  so `git update-ref <reference> <commit>` brings it back.

Every rejection names the form,
what it would destroy,
the alternative that fits the most likely intent,
and the deliberate way to discard anyway.
The deliberate way is always the same:
save a copy (`git diff > backup.patch`) and pass `--no-enforce-worktree` directly after the subcommand.
`git apply backup.patch` brings the edits back.

During a merge,
a rebase,
a cherry-pick or a revert there is no exception.
`git checkout --ours|--theirs -- <path>`,
`git checkout <rev> -- <path>`,
`git checkout --merge -- <path>` and the `git restore` forms with `--ours`,
`--theirs`,
`--source` or `--merge` are refused,
in the main worktree and in a linked one,
because the file they replace holds the conflict resolution you have written,
which exists nowhere else.
The refusal names every such file,
says that no copy is kept,
and names `--no-enforce-worktree`,
which replaces the file exactly as real Git does and copies nothing.
It is one line;
here it is wrapped to be read:

```text
monochromatic-git-policy-cli: git checkout with paths, --force, --patch, --ours or --theirs is
rejected in the main git worktree: it overwrites files with other content, so your edits to them
are gone. The merge in progress left `a.rs` with an unmerged index entry, and it holds the
resolution you have written so far, which exists nowhere else: this command replaces its content,
and it keeps no copy of it. To settle the conflict and keep what you wrote, edit the file, stage it
(`git add -- <paths>`) and commit the result with no paths (`git commit --message <message>`);
`git show :1:<path>`, `git show :2:<path>` and `git show :3:<path>` print the base and the two
sides, and `git diff -- <path>` prints the file as it stands. If you have decided to replace it on
purpose, copy the file first (`cp -- <path> <path>.before-the-opt-out`) and pass
`--no-enforce-worktree` directly after the subcommand: the command then runs exactly as real Git
runs it, and no copy is kept; `cp -- <path>.before-the-opt-out <path>` puts your file back
afterwards, and you can delete the copy then.
```

A path is named only when it is read as one plain file below the working directory.
A directory,
a trailing slash,
a wildcard,
pathspec magic,
a missing `--`,
`--force`,
`--patch`,
`--pathspec-from-file`,
`restore --staged` and a global pathspec mode
(`--icase-pathspecs`,
`GIT_ICASE_PATHSPECS` and the glob,
noglob and literal forms) keep the rejection without a sentence about a conflict,
because none of them names one file,
and the command is still refused.
A token that is the value of `--source`,
`-s` or `--conflict` is never read as `--worktree` or `--staged`,
so `git restore --source -W --staged -- f` (a tag can be named `-W`) is an index-only restore and is refused
as that form,
not as a restore of file content.
A `GIT_` variable the in-process reader does not tolerate (such as `GIT_CONFIG_GLOBAL`) keeps the refusal
and names no file,
because which file the line would replace cannot then be read.
The advice in that message is checked by running it:
`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_conflict_side_tests.rs` reads each command out of the refusal and runs it in a fixture
(the backup,
the opt-out and the restore;
the three `git show` sides and `git diff`;
and the `git add` with the `git commit` that concludes the merge,
through the wrapper's own commit service).
A backup it named earlier (`git diff -- <path> > backup.patch`) writes a combined diff on an unmerged path,
which `git apply` refuses,
so it named no way back;
the copy above replaced it,
and the concluding commit now stages first and passes no paths,
because a commit that names paths while a merge waits leaves the merge in progress.

This replaced the wrapper's earlier behaviour,
which copied each conflicted file beside the audit log and
then let the command run
(`SPEC.md`,
"What never discarding a person's data means").

The abort forms of the same operations keep their own carve-out.
`git merge --abort`,
`git rebase --abort`,
`git cherry-pick --abort`,
`git revert --abort`,
`git am --abort` and the `--skip` forms of `rebase`,
`cherry-pick`,
`revert` and `am` in a linked worktree run while the operation they undo waits,
because that operation's own state is what `git status` reports and what the abort exists to let go.
What decides them is the work that is not the operation's own:

- Where the operation's own state is all there is,
  the command runs exactly as Git runs it,
  and the wrapper adds no line.
- Where your own work would go with it,
  the command is refused before anything is changed,
  and nothing is copied.
  The refusal names the command,
  each path with what stands there
  (`a resolution or edit you made since Git stopped at the conflict`,
  `content only the index holds`,
  `a staged resolution`,
  `a staged edit`,
  `a conflicted path`),
  at most five paths with the rest counted,
  and both ways out.
- Where no operation of that kind waits,
  Git refuses the command itself (`There is no merge to abort`),
  which discards nothing,
  so the wrapper leaves it to Git.

Your own work is what differs from the result Git recorded for the conflict it stopped at
(`AUTO_MERGE`),
in the worktree or in the index,
and that ref is there for a rebase,
a cherry-pick and an `am` as well as for a merge:
a path that still holds the recorded result was never touched by you,
a resolution you wrote over it is named,
and one you staged over it is named as content only the index holds.
For a merge,
an unstaged edit on a path the merge never changed survives `git merge --abort` (measured with Git 2.56.1),
so it is kept and not refused;
an unstaged edit on a path the merge changed,
and content the index holds anywhere,
are still refused.

Where Git recorded no result,
which a checked-in strategy can arrange (`git merge -s resolve` records none,
measured with Git 2.56.0),
a path still in conflict is named as `a conflicted path` and the command is refused:
nothing the wrapper can read tells Git's own conflict text from a resolution you wrote over it,
because that strategy's markers name its own temporary files and change with every run.
The refusal says that,
and its two ways out are the same:
`git merge --quit` stops the merge and keeps everything,
and `--no-enforce-worktree` runs the abort as Git runs it.
The refusal looks like this:

```text
monochromatic-git-policy-cli: git merge --abort is refused: it would discard work that stands nowhere else, and the merge in progress still waits. Nothing was changed, and nothing was copied. It would discard a.txt (a resolution or edit you made since Git stopped at the conflict). To keep that work, stop the operation and keep your index and files with git merge --quit (that command is allowed), then commit or save what you want to keep; git merge --abort restores the state before it. To discard the work on purpose, run git merge --no-enforce-worktree --abort: the guard steps aside and Git does exactly what it does on its own.
```

Both pieces of advice work as printed in the state they were printed in:
the quit form stops the operation and keeps the index and the files,
and the opt-out runs the command as real Git runs it,
leaving the state real Git leaves.
An untracked file at a path the tree the command writes back tracks is Git's own refusal,
and the words say so:
Git will not write that tree over the file,
so the wrapper names the file and says to move or copy it away and run the command again,
which then goes through.

One thing keeps the rejection beyond the work itself:
an ignored file at a path the tree the abort writes back tracks,
which is named because the abort replaces that file just as a hard reset would.
For a merge abort the ignored- and untracked-file questions ask only the paths the abort can write back,
and leave out every directory the tree needs as a directory,
so a large ignored build folder that no tree names is not walked.
The worktree the command runs in no longer matters:
the main worktree,
a linked one and a place outside one are decided by the same rule.
An edit that lands between the wrapper's measurement and Git's start is caught by a second measurement made
immediately before Git starts;
one that lands after it goes with the command,
and nothing of the wrapper's holds the version before,
because nothing is copied.

The folder is bounded,
because it would otherwise grow for as long as the repository lives,
and a saved copy is the only remaining content of what the command that saved it deleted.
When a new copy has been made and synced,
the wrapper removes the saves older than 30 days,
then,
while the folder is over 1 GiB,
the oldest saves first.
A save younger than 24 hours is never removed by either limit,
and neither is the save just written.
Only directories named like the wrapper's own (`2026-11-02T14-01-07`) are touched.
No commit waits for this,
and no lock is taken:
passes that overlap share a save's files,
and each copy is audited once.
The folder is never followed through a link:
if `.git/monochromatic-git-policy-cli` or `.git/monochromatic-git-policy-cli/discarded` is a symbolic link,
nothing is removed,
and the command's notice and `git monochromatic-git-policy-cli doctor` say so;
make it a real directory to apply the limits again.
A save that cannot be read,
a directory replaced while the pass ran,
a removal that fails part way
and an audit file that cannot be written are all kept and named the same way,
never counted as removed.
Each removed save leaves one line in `monochromatic-git-policy-cli-audit.jsonl`
(`"outcome":"pruned"`,
with the time,
`path`,
`bytes`,
`reason` `age` or `size`,
the `limit` it was judged against and the names of the copies in it).
The limits are the `discardedCopies` section of `monochromatic-git-policy-cli.config.jsonc`.
The defaults are not yet based on a measurement of growth:
on 2026-11-03 no repository on the development host had a saved copy,
and a copy can be the only copy of your work,
so the numbers are open to change
(`doc/planning/cli-git-shipped-limits-audit.md`,
"Defaults for saved conflict copies").
An example that keeps saves for 90 days and the folder under 256 MiB:

 ```jsonc
 // monochromatic-git-policy-cli.config.jsonc: keep saves for 90 days and the folder under 256 MiB
 { "discardedCopies": { "maxAgeDays": 90, "maxSize": "256m" } }
 ```

A value that is no limit (zero,
a fraction,
text that is not a size) is a configuration failure that names the key;
to keep copies longer,
set a large number.
`git monochromatic-git-policy-cli doctor --every-line` reports the folder's size,
the number of copies and saves,
and the oldest save,
once it holds any.

Each decision about a discarding form (rejected,
run in a clean worktree,
run in an exempt cache,
or run with the
escape) is appended as one JSON line to `monochromatic-git-policy-cli-audit.jsonl` in the common Git directory,
with the time (`time` and `timeMillis`),
a `level` (`warn` for a rejection),
the release,
the process and its parent,
the worktree kind and the worktree's Git directory (`gitDir`),
the form,
the working directory and the arguments,
each path field and each argument written beside its text as its bytes (`gitDirHex`,
`cwdHex`,
`argumentsHex`),
so a name that is not UTF-8 still names the command that was run
(a decision that saved a copy also lists where each copy went).
A `saved-conflict` line is one an earlier release wrote,
and no command writes it now.
When uncommitted work disappears,
`git rev-parse --git-common-dir` locates the file;
a line that says `allowed` or `hatch` near the time of the loss names the command that was let through.
At one mebibyte the file moves aside to the next free number (`monochromatic-git-policy-cli-audit.jsonl.1`,
then `.2`,
and on;
the highest is the newest) and a new file starts.
The rotated files are kept up to 32 MiB together,
oldest removed first,
and a rotated file with a `saved-conflict` or `saved-nested-repository` line whose copy still exists is never removed,
which can take the log past 32 MiB.
The reading of a rotated file to see whether it names a copy happens on a thread of its own,
never on the command's path.
A rotation killed between taking the file and placing it leaves the file at a private name (`.moving-<process>-<count>`);
the next rotation gives it the next free number,
so every line is read by number,
and the time of a line is in the line,
not in its number.
Every other log of the wrapper keeps its rotations the same way,
under the same 32 MiB,
with no copy to pin:
the commit timing log,
the worktree-add timing log,
the push trigger log and the standards-review shadow log.
The owner answered on 2026-11-10 in the question tool,
"Keep more,
capped (Recommended)":
32 MiB per log,
and an audit line naming a saved copy that still exists is never dropped.
The bound is about six days of commit timing at the pace measured on 2026-11-10
(1,143,526 bytes of 229 records in 5.4 hours),
and the whole history of an ordinary audit log
(782,685 bytes in 1,619 lines over twenty days).
A failed write never changes a command's result.

The forms and their alternatives follow.
Each alternative is run through the built executable by `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_discard_tests.rs`.

- `git stash` (every form except `list`,
  `show` and `create`):
   commit work in progress with explicit paths on a topic branch in its own linked worktree
   (`git worktree add -b <branch> <path>`).
- `git clean` without `--dry-run`:
   `git clean -n` lists what would go,
   delete specific files with `rm`,
   or use the project's own clean task.
- `git reset --hard`,
  `--merge`,
  `--keep`:
   `git reset --soft <commit>` undoes a commit and keeps its changes,
   `git diff <commit>` compares,
   `git worktree add <path> <commit>` gives a clean copy.
- `git reset` in the default or `--mixed` mode:
   `git commit --message <message> -- <paths>` commits only the named paths and ignores other staged entries;
   a directory or a wildcard takes the tracked paths and staged additions it matches,
  as native Git does,
   while a path that names one file takes that file even when nothing staged it,
   `git diff --cached --name-only` lists what is staged.
- `git restore --staged` (unstaging):
   the same two commands as `git reset`.
- `git restore` and `git checkout` with paths,
   `--force`,
   `--patch`,
   `--ours` or `--theirs` (reverting files):
   `git diff -- <path>` and `git show HEAD:<path>` compare,
   `git worktree add <path> <branch>` opens another branch,
   or save a patch and use the hatch.
- `git checkout <branch>` and `git switch <branch>` while the worktree is dirty,
   and `git switch --force`:
   commit with explicit paths first,
   or open the branch with `git worktree add <path> <branch>`.
- `git rm --force`:
   `git rm <path>` refuses a modified file,
   and `git rm --cached <path>` stops tracking and keeps the file.
- `git mv --force`:
   pick a destination that does not exist,
   or `git rm <destination>` first.
- `git checkout-index --force`:
   `git checkout-index --prefix=<directory>/ --all` writes copies elsewhere.
- `git read-tree` in any form Git writes with,
  `--reset`,
  `-m`,
  `-m -u`,
  `--empty` and a plain tree included:
   `git read-tree --dry-run` with the same arguments shows what the read would change without writing anything,
   `git ls-tree` and `git cat-file` read a tree without touching the index,
   or replace the index in a clean linked worktree.
- `git merge --abort`,
   `git rebase --abort`,
   `git cherry-pick --abort`,
   `git revert --abort`,
   `git am --abort`,
   and the `--skip` forms of `rebase`,
   `cherry-pick`,
   `revert` and `am`:
   the command runs while its own operation waits,
  and is refused when it would discard work standing nowhere else
   (see above);
   the same command with `--quit` stops the operation and keeps the index and files,
   `--continue` finishes it after resolving conflicts,
   and `--skip` drops the current commit or patch.
   The worktree the command runs in does not change the rule:
   an abort that would discard nothing runs in the main worktree too,
   and one that would discard work is refused there naming the files.

The forms are read with Git's own option grammar,
so abbreviations,
clustered short flags (`-rf`) and a path after `--` are handled as Git handles them.
Commands without a table of their own (`rm`,
`mv`,
`checkout-index`,
`read-tree`,
`restore` and the `--abort` commands) take the hatch directly after the subcommand.

#### States the guards do not cover

Each was seen in a throwaway repository on 2026-12-15,
is rare,
and costs less than a guard for it would.
They are known limits and not faults to mend:

- A removal typed inside a container or a sandbox with a process namespace of its own:
  it sees the programs of that namespace alone,
  so it takes a worktree a program outside works in.
  Uncommitted files still stop it;
  that program's folder and the ignored files go (issue 6982).
  Remove worktrees from an ordinary shell of the machine.

### The remote settings every worktree shares

The owner chose "Refuse in worktrees (Recommended)" on 2026-11-10
(this section;
the questions file's section "A push URL changed from a worktree" left for it on 2026-11-19).
Every worktree of a repository shares one `.git/config`,
so a remote setting changed from a linked worktree changes the main checkout and every other worktree too.
An agent had made a worktree outside the repository folder,
ran `git remote set-url --push origin DISABLED` in it believing it was a separate clone,
and every push of `main` failed from then on with
`fatal: 'DISABLED' does not appear to be a git repository` until someone removed that entry,
with nothing recording which command had made it.
A push address like that ends its retry plan at once and is reported once:
the record names the address,
says that it is a name below the clone's own directory and that this release plans no further try for it,
that auto-push is off for that clone while the address stands,
and gives `git remote set-url --push <remote> <address>` and `git push <remote> <branch>` as the ways on.
A clone that was given such a word on purpose,
the way rule `APQ` of `AGENTS.md` keeps a throwaway clone from pushing,
needs nothing more than the push by hand,
and the next commit after the address changes is pushed by the service as any other.
An address that might come back keeps its retries:
a URL is a computer that may answer later,
and a path from the root of the filesystem is where a drive may be mounted,
so neither of those ends a plan
(`src/pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/push_address_that_cannot_be_a_remote.rs`;
the owner's decision of 2026-11-13 is recorded in
`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md`).
A name below the worktree keeps that same retry where the filesystem cannot prove no drive will fill it:
a symbolic link among the name's parts or a place whose nearest existing directory holds nothing is what an unmounted
drive looks like,
so the plan is kept (issue 6806).
The word rule `APQ` of `AGENTS.md` plants is neither of those,
so its plan still ends (issue 6320).

In a linked worktree,
the one whose Git directory is not the common one,
wherever it sits on disk,
`linked-worktree-only` rejects:

- `git remote set-url`,
  `git remote add`,
  `git remote remove`/`rm`,
  `git remote rename`,
  `git remote set-branches` and `git remote set-head`.
  `-v`/`--verbose` and its abbreviations are the only options `git remote` reads before a subcommand,
  so `git remote --verbose add beta <url>` is the same rejection as the plain form,
  and the subcommand's own options belong to the subcommand.
- a `git config` write whose key or section falls under `remote.`,
  in the plain `name value` form and with `--add`,
  `--unset`,
  `--unset-all`,
  `--replace-all`,
  `--rename-section`,
  `--remove-section`,
  `set`,
  `unset`,
  `rename-section` and `remove-section`.
  A rename into the `remote` section creates remote settings just as renaming out of it removes them.
  Section names are compared the way Git compares them,
  without case,
  so `git config Remote.Origin.URL <url>` writes the same section as `remote.origin.url`.
  An option after the key is a value Git stores,
  so `git config remote.origin.url --worktree` stores the text `--worktree`,
  and the scope is read where Git reads it.

No read is rejected:
`git remote -v`,
`git remote get-url`,
`git remote show`,
`git config --get`,
`git config get`,
`git config list`,
`git config --get-regexp`.
No write to another file is rejected either:
`--global`,
`--system`,
`--worktree`,
`--blob`,
and a `--file` whose path is not the shared file:
the path is resolved from the directory the command runs in,
which the command's `-C` chain moves and `--work-tree` does not,
and which is the top of the working tree for the Git a `!` alias's shell runs,
because Git changes there before it starts that shell,
so `git config --file ../repo/.git/config <key> <value>`,
the same relative path under a `--work-tree` that names another directory,
an absolute spelling,
one written with `=` and one through a link are refused as the plain form is,
while `git config --file other.config <key> <value>` and `git config --file other.config --edit` run.
An editor session on the shared file is refused as well:
`git config --edit` and `git config edit` open that file when no scope option names another one,
and an editor can change any remote setting,
so `--edit` with `--global`,
`--system`,
`--worktree` or a `--file` of its own is what runs.
The `edit` subcommand takes no argument ("wrong number of arguments,
should be 0"),
so `git config edit <key>` keeps Git's own refusal.
A setting that is not a remote setting can always be named from the worktree:
`git config <key> <value>`.
`git -c remote.origin.url=<value>` is one command's override and changes no file,
so it runs.
The main checkout keeps today's behavior,
and so do a bare repository and a repository under an allowlisted tool directory.

One limit is worth knowing.
The guard compares a path,
and real Git opens that path a moment later.
A process that replaces the path in between,
by repointing a link or by putting a link where a file was,
makes Git open a file the guard did not compare.
No repeated comparison closes that,
and every complete answer refuses more than Git does or takes the write away from Git,
so the guard stops the command it was asked to stop,
not a process that writes that file itself under `--no-enforce-worktree` or without Git.
A link is resolved before the comparison,
so a spelling that reaches the shared file through one is refused;
a hard link is another name for those bytes and is no bypass,
because Git replaces a hard link instead of writing through it.

The rejection says that every worktree of the repository shares the setting,
names the shared file and the main checkout,
and offers both ways forward:

- change the setting on purpose in the main checkout,
  which owns that file;
- make a real clone for a copy whose remote settings are its own:
  `git clone --no-hardlinks <path> <destination>`.

A rejection changes nothing,
and Git never runs.
The deliberate way through is the hatch every other rejection of this policy takes,
`--no-enforce-worktree`,
written directly after `remote` for a remote subcommand
(the only place a command without a table of its own reads it) or in option position of `git config`:

```text
git remote --no-enforce-worktree set-url origin <url>
git config --no-enforce-worktree remote.origin.url <value>
git config --no-enforce-worktree --edit
```

A hatch run is not silent about the change it makes:
the decision leaves one `hatch` line in `monochromatic-git-policy-cli-audit.jsonl`,
with `form` `SharedRemote` and the working directory and arguments every audit line carries,
so a later reader can attribute the change to the command that made it.
A rejection leaves no audit line,
because nothing was written and the JSONL finding on standard error is the record.
A linked worktree is also one whose remote settings a shell alias would change:
the guard reads the `git` command a `!` alias runs,
and `git -c 'alias.su=!git remote set-url' su origin <url>` is refused like `git remote set-url`.

`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_shared_remote_tests.rs` runs every refused form in a linked worktree made inside and
outside the repository folder,
every allowed form,
the hatch and the main checkout through the built executable,
and compares the shared configuration byte for byte after each rejection.
The decision is `src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/rule_shared_remote.rs`,
the options `git remote` reads before a subcommand are `src/understanding_the_git_command_you_typed/what_each_git_command_accepts/command_remote.rs`,
and the `git config` form,
file scope and write are `src/running_the_real_git_program/what_clean_deletes_and_which_config_file_is_read_or_written/command_config.rs`.
The rejection text is `src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/rule_shared_remote_messages.rs`.

### A reference store kept at a path is refused

`git commit`,
a `git merge` that makes a merge commit,
and a `git pull` that merges are refused where the references are kept at a path of their own:
`GIT_REF_STORAGE_FORMAT` or `GIT_REFERENCE_BACKEND` set to `<format>://<path>`,
or `extensions.refStorage` in the repository's configuration saying so.
The wrapper prepares a commit in a hidden copy of the repository,
and a Git there that reads such a setting writes to the real references (issue 7270).
The refusal comes before the command writes anything,
for a pull before its fetch,
and names the setting,
its value and both ways on:
unset it,
or run the real Git (`/usr/bin/git`) yourself,
which skips the wrapper's policies.
For the configuration,
move the references back into the repository's own folder before unsetting it.

A format without a path (`files`,
`reftable`,
`files://`) works as it did.
A fast-forward,
and every other command the wrapper hands to Git as typed,
is not refused.
A merge that Git would have made by itself,
because it opens the editor for the message,
is refused with the others.
What another command left unfinished is still finished first,
as at the start of every command.
Where the store is moved,
a merge takes no landed worktree away,
because the reflogs it would judge by are not Git's,
and the audit line of a removal names no `HEAD`.

The commit service reads its own environment,
not the command's:
a path set only there is not seen by this refusal.

### Merging

The owner's rules (2026-11-03):
"Auto merging should never fail."
and "Manual merge should never fail too."
Native Git's merge that creates a commit does two things that break them in a checkout many sessions share:
it first runs `git stash create` on the index (`save_state()` in Git's `builtin/merge.c`;
no stash ref is ever stored),
which dies with `could not write index` and `stash failed` when another process holds `index.lock`,
and it changes the index and the worktree before it moves the branch,
so a branch that moved meanwhile (another session's commit,
or the auto-push's own reconcile merge) leaves the checkout half merged with `fatal: update_ref failed for ref 'HEAD'`.
The wrapper therefore completes the merge itself whenever the command is one it understands,
whether the index differs from `HEAD` (other sessions' staged work) or not.
Native Git also refuses,
when the index differs from `HEAD`,
a `git merge <branch>` that needs a merge commit with
`error: Your local changes to the following files would be overwritten by merge`,
whichever files are staged.
The wrapper completes that merge instead,
when all of these hold:

- the command is `git merge` with one commit-ish and only the options the wrapper reads exactly,
  each in the full spelling Git documents or its short one,
  never an abbreviation:
  `-m`/`--message` (a value after it,
  or attached to it),
  `--no-edit`,
  `--ff`,
  `--no-ff`,
  `-q`/`--quiet`,
  `-S`/`--gpg-sign` (with or without a key),
  `--no-gpg-sign`,
  `--stat`/`--summary` (Git's synonym for it),
  `--no-stat`/`--no-summary`/`-n`,
  `--log`,
  `--no-log`,
  `--allow-unrelated-histories`,
  and the output-only options that leave the merge commit exactly as it would be without them,
  which the isolated merge therefore does not carry:
   `-v`/`--verbose`,
  `--no-verbose`,
  `--progress`,
  `--no-progress`,
  `--verify`,
  `--no-verify`,
  `--no-signoff`,
  `--no-autostash` and `--no-verify-signatures`
  (`is_ignorable` in `src/running_the_real_git_program/the_merge_command_line_its_values_and_the_record_of_a_persons_work/merge_options.rs`;
  `--log` or `--no-log` together with `-m` is native Git's);
- `HEAD` is not already ahead of or equal to the merged commit
   (native Git fast-forwards and answers "Already up to date" by itself);
- no merge,
  rebase,
  cherry-pick or revert is in progress,
  neither `merge.autostash` nor `merge.verifySignatures` is true,
  and no `branch.<name>.mergeOptions` is set;
- the merge would not open an editor,
  unless the checkout holds the person's own work in the paths the merge changes:
  that merge is completed with the editor (see "The editor a carried merge opens").
  A merge over a clean checkout that would open an editor,
  and one started with `--edit`,
  is native Git's whole,
  as before.

The merge tree comes from `git merge-tree --write-tree`,
the commit from `git commit-tree`,
signed when `-S` is given
or `commit.gpgSign` is true.
Its message is Git's own (`git fmt-merge-msg`,
then the whitespace cleanup of a commit that opens no editor),
and the checkout then moves with `git merge --ff-only <merge commit>`.
That is Git's two-way update:
it writes exactly the paths the merge changes and keeps every other index entry and file.
The merge commit skips `pre-merge-commit`,
`prepare-commit-msg` and `commit-msg`,
like the merge the auto-push makes from objects;
no hook runs around it at all,
`post-merge` included,
for the reason "Hooks" gives:
every Git the wrapper starts runs with `core.hooksPath` at a directory that cannot exist.
The branch reflog reads `merge <branch>: Fast-forward`.

A merge that lands a branch also removes the worktrees that hold it,
and does so without waiting for their examination.
After the branch moved,
the merge writes one `landed-sweep` record naming the branches it brought in,
with the tip each held,
the branch tips before and after,
the worktree the merge ran in,
and the registrations that stood when it began,
and wakes the commit service;
the merge returns as soon as the merge is complete.
The service runs that sweep by itself,
in a container or sandbox as outside one
(see [What the commit service's own removal keeps][cannot-see]):
every linked worktree whose checked-out branch that merge brought in is examined when
it is recorded as one this program made,
its branch holds a commit of its own,
the merge ran in a different worktree,
no personal lock is present,
no operation is in progress in it,
no process works inside it,
its branch still holds the tip the merge landed,
its ignored files stand with the same bytes in the checkout of the branch it landed on,
or,
where that branch has none,
in a checkout whose branch holds the landed work,
no subvolume of its own stands below its root,
and Git would remove it without `--force`.
A worktree whose branch moved after the merge,
or in which somebody began to work again between the merge and its examination,
stays.
What was removed or left is named on the person's next command,
short:
a removed worktree from `monochromatic-git-policy-cli/removed-worktree-notices`,
and a kept worktree,
with its branch and reason,
from `monochromatic-git-policy-cli/kept-worktree-notices`.
A kept worktree is remembered in `monochromatic-git-policy-cli/kept-landed-worktrees`,
and a later landed-worktree sweep tries it again with the same checks once its blocker is gone,
leaving a changed registration or a new worktree at the same path alone;
an ordinary Git command never tries it again.
When no service can be reached the merge prints one line and returns;
the worktrees stay until a later command wakes a service.
A service killed while it held the sweep leaves its item claimed,
and the next service begins it again;
two merges that bring in the same branches at the same tips hand over one piece of work.
See "What a worktree snapshot holds,
and when the wrapper removes one".

A merge that moves `pnpm-lock.yaml` in a worktree that holds both `pnpm-lock.yaml` and a `node_modules` inside it
hands the commit service a relink record for that worktree's pnpm install,
with the same frozen offline-first install a new worktree gets,
including its one online install after missing offline metadata.
While a service holds the record or read the wake and leaves the record queued,
the merge says on standard error that the commit service will bring that worktree's packages up to the lock,
and names the record and the queue whose `done` folder shows that the packages are up to date.
A merge that moved no lock,
or ran where there is no installed layout,
records nothing and prints nothing.
The main checkout has no linked worktree registration for the service's proof,
and a linked worktree whose record no service can take,
so each of those prints one line saying the installed packages may be stale
and naming `pnpm --dir <worktree> install --offline --frozen-lockfile`.
A record no service can take is withdrawn,
so a later service does not run a second install beside the person's.
A merge that fails or stops on a conflict relinks nothing.

#### Carrying the person's own work

The owner's answer for a merge over unsaved edits is "Carry edits forward (Recommended)" (`SPEC.md`,
"Merges and commits never fail"),
and the rules behind it are "Manual merge should never fail too."
and "never discard user data".
Native Git refuses such a merge
(`error: Your local changes to the following files would be overwritten by merge`,
exit 2),
and so did the wrapper.
Now the merge runs and the person's work is carried across it:

- Every path the merge changes that holds the person's own work in the worktree or the index has its bytes
  written as objects,
  and kept on `refs/cli-git/carried/<n>`,
  before the first byte of the checkout changes;
  the merge's record names them.
  An untracked file the merge writes over counts,
  including one an ignore rule keeps out of `git status`,
  because its bytes are no less the person's.
  A `SIGKILL` at any instant leaves them where the next command finds them.
  A path whose index entry carries the `assume-unchanged` or `skip-worktree` mark counts here too:
  Git's status does not list an edit at such a path,
  so the wrapper compares the worktree copy with the index entry itself
  (`src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_marks_the_status_hides.rs`).
  A marked path with no worktree file is no edit of yours and stays Git's own answer.
  The mark is not carried:
  after the merge,
  `git status` lists your edit where the mark had hidden it,
  because the merge wrote the file.
  Bytes that only differ in line endings the path's attributes clean away are no edit either,
  so a file marked `text` with CRLF endings in the checkout is left as it is.
- Those paths are put back to the branch,
  so Git's own two-way update takes them as it always did.
  Each path is read again just before the write that replaces it,
  and the file that was there is set aside under a name of its own and checked before it makes way,
  so a file the person saves while the merge runs is kept rather than replaced:
  the captured layers go back,
  the record and the ref go,
  and the merge is made again on what the file holds now.
- After the branch moved,
  each of the person's two layers is merged with the merge on its own:
  a staged edit stays staged and an unsaved edit stays unsaved.
  The index entries of a path are written before its file,
  and the next command takes the entries a killed merge wrote as its own,
  so a kill between the two restores the layer that was not written.
  A layer the merge does not reach is written back byte for byte.
  A text both sides changed goes through the word-level second pass;
  a region it cannot resolve keeps both sides between conflict markers,
  the file is named on standard error,
  and the command still exits 0.
- A binary file,
  a symbolic link,
  a mode the pass cannot take,
  a file the merge deletes and a file the person deleted each keep the person's own side whole and are named;
  the merge's version is in the merge commit.
  A file whose bytes are what an earlier commit of the branch held at that path,
  and into which the merge would write conflict markers,
  is kept too:
  its staged and its unsaved layer both stay whole,
  no markers are written,
  the line names the path and the earlier commit's short name,
  says the merge's version is in the merge commit and was not written into the file,
  and names `git restore` for the merged content and `git commit --message <message> -- <file>` to keep this one.
  A merge that Git can fast-forward is Git's own:
  over such a file it ends with Git's refusal and changes nothing,
  and `--no-ff` makes it a merge that carries the file.
  A path written again while the merge ran is left alone and named,
  and the naming is true:
  nothing was written to it before the check that found it changed.
- What the merge writes ends at the mode Git writes:
  the entry Git records for that path decides whether the file is executable,
  and the file system decides the rest from the process's umask and the directory's default ACL,
  exactly as Git's own checkout of the same entry does.
  A permission bit Git does not record,
  like the `0600` of a `chmod 0600` on a tracked `0644` file,
  follows the same rule,
  so a merge that changes such a file writes Git's mode over it
  (owner's decision of 2026-11-12T12:26:24-05:00,
  "As real Git,
  both cases";
  `SPEC.md`,
  "Merges and commits never fail").
  The one place your own bits are written for a file you did not stage is a path the merge deletes while your file stays,
  which is a deletion against an edit you made:
  nothing of the merge's stands there,
  so your entry goes back with every bit the capture read.
  A mode you staged is your work as your staged bytes are,
  because `git add` writes the executable bit into the index:
  it stays staged over the merge's object,
  and at a path the merge deletes the entry and the file it names come back.
- A merge killed after it cleared those paths puts the captured bytes back
  when it turns out the merge never landed,
  and carries them when it did.
  A layer the person saved again while the merge ran stays as they left it,
  and is named.
- What Git's own update left at each path is written beside the merge's record
  (`<transaction id>.landed`) once the checkout moved and before the carry,
  so the command that finishes a killed merge judges each path against the file Git left
  rather than against its bytes alone.
  A save that arrives after the kill and holds the merge's own bytes therefore stands,
  and is named,
  where reading by bytes alone would take it for the merge's own file
  and write the person's older layer over it.
- A file the merge set aside and could not put back is a copy beside its path,
  named `.cli-git-recovery-<key>-<process>-<count>-<moment>`,
  and it is never dropped while its bytes are the person's alone.
  A copy whose path is empty and whose merge is unfinished goes back into the checkout.
  A copy whose bytes the person's file holds again,
  or the branch's own commit holds for that path,
  is removed,
  and the line says which of the two it was.
  Any other copy stays where it is,
  and its line names the copy,
  `mv -- <copy> <path>` to put it back,
  `rm -- <copy>` to drop it,
  and the end a later command performs by itself once `<path>` holds its bytes again.
  Every copy a merge keeps is recorded under `.git/monochromatic-git-policy-cli-kept-copies/`,
  so every later command that runs the merge recovery decides it again,
  even when no merge touches its path.
  A copy an earlier release of this program left carries no merge key in its name,
  so its bytes decide it:
  a copy of the branch's own file,
  or of the person's own captured file,
  goes back while a merge is unfinished,
  and anything else is kept and named rather than put back on a guess.

A merge over a checkout whose own paths are clean runs exactly as it did.
The endings that change nothing in the branch,
the index or a file are:
- The merge conflicts textually in the main checkout,
  and the word-level second merge pass cannot resolve every conflicted file.
  The merge is parked on a side ref and the command exits 1,
  naming the conflicting paths and where to resolve them (see "A merge in conflict is parked").
  In a linked worktree the conflict stays open as Git leaves it,
  also beside staged files the merge does not write (see "A conflict").
  A conflict that does resolve by word completes the merge,
  and the lines of the merged parts come first on standard error.
- A path the merge changes stands as a directory,
  or the index holds an unmerged entry.
  The command is native Git's whole,
  which refuses such a checkout itself.
- A merge over that work that would open an editor ends without one:
  the editor exits with a failure
  (`there was a problem with the editor '<editor>'`),
  leaves an empty message,
  or is one this environment resolves to nothing.
  The command exits 1 and nothing in the repository changes;
  run the merge again to write the message.

A merge killed while it runs is finished or discarded by the next invocation (see "State on disk").

#### The editor a carried merge opens

A merge started from a terminal opens the person's editor for its message
(`default_edit_option` in Git's `builtin/merge.c`).
Native Git performs the merge before the editor opens,
so over the person's own work it refuses before anything is edited;
this wrapper opens the editor itself:

- The message is written to `<git-dir>/MERGE_MSG`,
  with the help lines Git writes under it.
  A comment character other than `#` (`core.commentChar`,
  `core.commentString`) opens the message alone,
  because those help lines would not be stripped then.
- The program is the one `git var GIT_EDITOR` names,
  and its arguments are the words of that command line,
  made here as a shell makes them:
  blanks separate them,
  single quotes hold their bytes,
  double quotes hold theirs,
  and a backslash escapes the next byte (`merge_isolation_editor_words.rs`).
  No shell is started,
  since the wrapper writes no shell text,
  so `code --wait` and `emacsclient -nw` work as under Git.
  A line that asks for an expansion,
  a tilde,
  a glob,
  a control operator or a comment is not guessed:
  that merge is native Git's whole.
  The editor gets this command's terminal,
  and no ceiling.
- What it leaves is cleaned the way a commit that opens an editor cleans it
  (`git stripspace --strip-comments`),
  and it is the merge's message.
  `--no-edit` and `-m` keep the merge away from the editor,
  as under Git.
- The message is written once,
  so a round made again because the branch moved never asks the person to type it twice.

A merge whose editor left nothing,
or one whose editor failed,
exits 1 with the reason and changes nothing;
the message file goes either way.

#### A merge in conflict is parked

In the main checkout a merge that no resolver settles changes neither the branch,
nor the index,
nor a file:
it is kept on a side ref,
ends with status `1`,
and says,
word for word:

```text
monochromatic-git-policy-cli: git merge <reference>: merging it into <target> conflicts in <paths>, so this merge is parked on <side_ref> and this command exits 1. <target> has not moved and nothing of this merge is in the checkout. Resolve it in <where>: merge <target> into <typed> there, resolve the conflict, and commit. Once <typed> merges cleanly into <target>, the next git command in this worktree lands it by itself.
```

`<where>` is the worktree of the typed branch at `<path>` when one has it checked out,
or `a worktree of <typed>: run` followed by the command in backticks,
where `<command>` is `git worktree add <path> <branch>` for a local branch
and `git worktree add --detach <path> <ref>` for any other ref,
quoted for a shell where needed.
A linked worktree keeps Git's way:
a conflict stays open with Git's `MERGE_HEAD` and markers.

When the word-level second pass settles some conflicted files and leaves others in conflict,
the parked merge commit keeps the settled files,
standard error lists the parts the pass settled,
and the parking line names only the files still in conflict.

A second merge of the same branch into the same target replaces the parked one:
one record and its side ref remain,
the newer ones.
A parked merge whose branch is gone or that the target already contains is dropped,
and the command says,
word for word,

```text
monochromatic-git-policy-cli: the parked merge of <typed> into <target> is dropped because <typed> no longer exists, so it cannot land; <target>, its files and its index are as they were, and the side reference <side_ref> is gone.
```

or

```text
monochromatic-git-policy-cli: the parked merge of <typed> into <target> is dropped because <target> already contains <typed>, so there is nothing to land; <target>, its files and its index are as they were, and the side reference <side_ref> is gone.
```

The next git command in the worktree lands the parked merge once the typed branch merges cleanly into the target,
with the message the merge would have carried,
and says,
word for word,

```text
monochromatic-git-policy-cli: the parked merge saved on <side_ref> landed: <typed> now merges cleanly into <target>, so <target> now names <merged>, the merge commit. The side reference <side_ref> is gone, and the conflict commit saved earlier (<saved>) is named by nothing any more, so a collection may drop it.
```

A branch and a target that have not moved since the last conflict answer ask nothing again.
When a later command tries a parked merge again and only built files are left in conflict,
the configured task builds them again in the separate folder before the merge lands,
and the command prints the same line naming the built files,
the task and why it runs.
The kept reference record says why it was kept:
`it conflicts`.

One command lists what is parked and takes one back:
`git monochromatic-git-policy-cli parked-merges [--take-back <side reference or typed branch>]`.
The listing starts with `No merge is parked.`,
`1 parked merge.` or `<N> parked merges.`,
gives each as

```text
<side_ref> keeps the merge of <typed> into <target>
  conflicts: <paths>
  merge commit <commit>
```

and ends with

```text
Take one back with `git monochromatic-git-policy-cli parked-merges --take-back <side reference or typed branch>`.
```

Taking one back removes its record and side ref,
leaves the branch,
files and index as they were,
and prints

```text
monochromatic-git-policy-cli: took back the parked merge of <typed> into <target>; it will not land later. <target>, its files and its index are as they were, and the side reference <side_ref> is gone.
```

A selector matching no parked merge or more than one fails with status `2` and changes nothing.

#### A pull that merges

A `git pull` that merges is completed the same way when the command line or the settings say that it merges
(`--no-rebase`,
`pull.rebase` or `branch.<name>.rebase` set to false,
or `--ff` or `--no-ff`) and every option
and operand is one the wrapper reads exactly:
the wrapper runs the pull's fetch,
then the merge of `FETCH_HEAD` through the path of a typed `git merge`
that carries the pull's own merge options,
so the editor opens on a terminal exactly where `git pull` opens it.
Whether a setting says false is Git's own reading of it:
the wrapper asks `git config --bool --get` for the branch's setting and then for `pull.rebase`,
so the last of several values decides,
and every spelling Git reads as false (`00`,
`0x0`,
`0k`,
the empty value) takes this path.
A value Git reads as a rebase,
or refuses,
leaves the pull whole to Git.
When the pull the wrapper completes cannot move the working tree along,
the report keeps Git's own words
(`fatal: Cannot fast-forward your working tree.` and the `git reset --hard` it names)
and adds the line naming `git reset --no-enforce-worktree --hard`,
because the worktree guard refuses a hard reset in the dirty worktree that made the move fail.
Git's advice to save the `git diff <old head>` output misses the untracked file that made the move fail,
and the reset it offers overwrites that file,
so the wrapper copies every such file beside the Git directory first
(`monochromatic-git-policy-cli/pull-kept/<n>`) and names each copy in that line;
the hatch is offered only once nothing the move would overwrite is left uncopied.
Every other pull is native Git's whole (a rebase,
`--ff-only`,
`--autostash`,
`pull.ff`,
submodules,
a refspec with a destination,
an abbreviated option,
a pull with nothing stated,
which Git refuses with its advice when the branches diverged),
and it keeps native Git's failures (the held lock,
the staged index,
the late ref update);
run `git fetch`,
then `git merge --no-edit origin/<branch>`.

#### A merge asked for while another merge is open

A merge that stops on a conflict writes `MERGE_HEAD` and leaves conflict stages in the index until its owner
concludes or aborts it,
and native Git refuses every other merge of that checkout at once,
with `error: Merging is not possible because you have unmerged files.`,
`fatal: Exiting because of an unresolved conflict.` and status 128.
That is another process's unfinished change to the checkout.
Covering it by the owner's bar (`SPEC.md`,
"Merges and commits never fail") is the coordinating session's reading of 2026-12-03,
open to the owner's veto,
and its source is the run of that day quoted under "Merges and commits never fail" in `SPEC.md`:
a merge of a branch that conflicted with nothing,
asked at 04:28:23-05:00 while another session's stopped merge was open,
came back in status 128 with Git's words,
and the same command at 04:29:29 landed.
So the wrapper reads the state before it reads anything else,
in `src/running_the_real_git_program/the_merge_command_line_its_values_and_the_record_of_a_persons_work/merge_isolation_a_merge_that_is_open.rs`,
and waits for it in `src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_open_merge.rs`:

- `MERGE_HEAD` standing with no other operation's marker beside it is a merge that has not concluded.
  `rebase-merge`,
  `rebase-apply`,
  `sequencer`,
  `CHERRY_PICK_HEAD` and `REVERT_HEAD` keep the whole state native Git's,
  as before.
- The wait is `MERGE_LOCK_CEILING`,
  the minute a held `index.lock` is waited for,
  and it ends as soon as `MERGE_HEAD` goes,
  which `git commit` and `git merge --abort` both do.
  Its lines name the merge,
  the object names its `MERGE_HEAD` holds,
  and the paths that merge left unmerged.
- A merge that concludes inside the wait lets the second merge run on the head it made,
  so the second merge's first parent is that merge's commit.
- One that outlasts the wait leaves the second merge saved on `refs/cli-git/kept/<n>` beside its record,
  exits 0 and says in one sentence that the merge is held and behind what,
  which is what "A merge saved for a later command" describes.
  The next git command in the worktree lands it once that merge is aborted.
  A merge that is concluded instead moves the branch,
  and the record of every saved merge keeps the ref that was typed,
  so that command also works out,
  apart from the checkout,
  whether that ref as it now stands merges cleanly into the branch the conclusion made.
  When it does,
  the command lands a merge of that ref on the new head,
  removes the side reference and leaves the commit saved first unreferenced.
  When it would conflict,
  or that ref names nothing any more,
  the command starts nothing and keeps the saved commit on the side ref it was saved on,
  named,
  the ending a branch that moved under a command already has.
  No command installs the saved merge before the open merge ends,
  because a branch that moved under a merge in progress would make that merge's own commit carry the held one.
- The merge that is open is never touched:
  its `MERGE_HEAD`,
  its unmerged entries and the files someone is resolving by hand stay byte for byte.
  A second merge whose own paths that merge holds unmerged is refused with the paths named,
  because those bytes are a resolution in progress that no carry may take.
- Two things still end as they did:
  a merge whose own content conflict no resolver settles,
  which is parked on a side ref with status 1 and nothing in the checkout changed
  (see "A merge in conflict is parked"),
  and a merge that cannot create a commit (a fast-forward,
  or nothing to merge),
  whose result a side reference cannot keep:
  when the open merge outlasts the wait that merge still ends with Git's own refusal and nothing changed.
- A merge beside an open merge that has already staged a path the second merge changes ends on Git's own refusal,
  status 128,
  with its `error: Merging is not possible because you have unmerged files.`,
  its `fatal: Exiting because of an unresolved conflict.`,
  and no line of the wrapper's naming a side reference;
  the branch does not move,
  and although the wait's last line has said the merge is finished beside the checkout,
  the lines after it say that nothing was saved and no side reference names it.
- A merge typed with an option the wrapper passes to Git unchanged waits too:
  a strategy,
  `--squash`,
  `--no-commit`,
  `--ff-only`,
  `--edit`,
  an abbreviation Git accepts,
  a merge of several commits,
  `git merge` or `git merge --ff-only` typed with no commit at all,
  which merges the branch's upstream,
  a commit word that is not UTF-8 text,
  after which Git says the word is not something it can merge,
  and every other option `src/running_the_real_git_program/the_merge_command_line_its_values_and_the_record_of_a_persons_work/merge_options.rs` does not read.
  That is the owner's answer of 2026-12-04
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "A merge typed with an option the wrapper passes to Git waits for the open merge first"):
  the wrapper waits for the open merge first,
  naming what it waits for,
  and then passes the whole command to native Git unchanged.
  It waits under the same bound as a merge the wrapper completes,
  and nothing of it is saved,
  so its lines say what becomes of that command rather than of a saved merge:
  they name the merge that stands and its own `MERGE_HEAD` and unmerged paths,
  they say the command is passed to Git exactly as it was typed with nothing saved in either ending,
  they say that Git runs this command on the checkout that merge leaves when it ends within the wait,
  and that Git refuses it on the checkout the open merge still holds when it does not;
  neither ending promises the merge itself,
  because Git can refuse the whole command for a reason of its own,
  as it does for a commit word it cannot resolve.
  The ending differs in one way:
  a merge that ends inside the wait lands as Git lands it on a free checkout,
  which is what the person asked for,
  and one that outlasts the wait pays the whole wait and then ends as Git ends it there,
  which beside a merge still open is Git's own refusal,
  with status 128,
  `error: Merging is not possible because you have unmerged files.`,
  `fatal: Exiting because of an unresolved conflict.` and nothing changed.
  No side reference and no record keep such a command,
  because the wrapper never made its merge.
- A line whose FIRST word makes no merge of its own does not wait:
  `git merge --abort`,
  `git merge --continue`,
  and `git merge --quit` act on the merge that is open rather than merging anything,
  and `git merge --help` and `git merge -h` print the manual page or the usage and change nothing,
  which is what a person in the middle of a merge asks for.
  A word in another position is a value,
  as `-h` in `git merge -m -h <branch>` is the message,
  so that line merges and waits.
  One of the first three beside any other word waits the minute and then meets Git's own refusal,
  `fatal: --abort expects no arguments` with status 129,
  because the wrapper reads the first word alone and Git refuses the shape as a whole.

The wrapper cannot tell whose merge is open.
A live process,
the session that started it and a person at the keyboard leave the same `MERGE_HEAD`,
so a person who asks for a second merge in a checkout where their own merge is open waits for it too,
and after the minute a second merge this wrapper completes is finished beside the checkout,
saved on a side ref where a save comes:
it lands once they abort their own,
and once they conclude it the next command merges the branch they typed again on the head their merge made,
keeping the saved commit on its side ref and naming it wherever that merge cannot be made again:
a conflict,
a branch that names nothing any more,
is already in the head their merge made,
or would only fast-forward,
their own bytes at a path it writes,
a save that kept no branch,
a saved commit that is signed or cannot be read,
or any other reason the command finds.
A held index is no such reason:
the merge waits for a command that finds it free.
A second merge the wrapper passes to Git is saved nowhere:
it waits for at most the minute,
and then Git ends the whole command as Git ends it.
What that costs them is the minute and the lines of the wait.

#### Waiting for the index lock

Before Git's fast-forward changes anything,
the merge waits for any program's hold on `index.lock`
(the commit service's,
a foreign `git`'s,
or a lock nothing proves held):
until `MERGE_LOCK_CEILING` (1 minute),
whether its owner is proven alive or not
(the line for an unproven owner says what is known and how to remove the lock if no program uses the repository);
at the bound it names the holder and stops waiting:
a merge the wrapper completes is saved on `refs/cli-git/kept/<n>`,
exits 0 and changes nothing in the checkout
(see "A merge saved for a later command"),
and a merge native Git runs ends with Git's refusal,
non-zero,
with nothing changed.
The notice names the merge,
says it has changed nothing yet,
names the lock and the holder with its proof
(an open descriptor or Git's PID file),
and repeats every `CLI_GIT_WAIT_NOTICE_SECONDS`.
No lock is ever removed by the wait itself.
A lock whose Git lock PID file names a process that no longer runs is released by nobody,
so the merge clears it on the commit service's proof of disuse
(an empty lock with no marker,
no Git lock PID file naming a living process,
no process a complete scan finds holding it open for writing,
no live Git using this very index,
and an unreadable process keeps nothing) and goes on,
and when another step removed the lock first the merge finds the name gone and goes on too;
a lock that proof does not cover stays where it is,
and so does one whose content is a whole index or cannot be judged as one;
a lock whose content is not a whole index is removed on the same proof and the merge goes on.
The removed lock and any PID file that named nobody are set aside in the common Git directory's
`monochromatic-git-policy-cli/discarded/<stamp>` folder.
A lock whose holder the wrapper's own record proves gone is cleared before the merge looks at it,
by the pass the next section describes,
so a merge does not wait for a process that a kill ended.
Native Git,
measured in a fixture,
never waits:
a held lock fails the merge in a few milliseconds.
A merge that native Git runs (a conflict in a linked worktree,
an editor) waits for the lock first in the same way.

#### One install in a worktree at a time

Two merges that complete themselves in one worktree cannot install beside each other.
Each moves the index with `git merge --ff-only <merge commit>`,
and when two such updates overlap the second writes its stale tree after the first moved the branch,
its ref update fails,
and its next round leaves the index missing the files one merge brought
(issue 6983,
measured in 4 of 10 rounds on 0.6.1-alpha.107).
The branch and the files on disk were right;
the index listed the files as staged deletions,
so the next commit would have deleted them.

So one merge installs in a worktree at a time.
The worktree's install has a mark,
`<git-dir>/monochromatic-git-policy-cli-merges/.installing`,
published whole and never replacing an existing mark,
and named by the same owner record an intent record carries.
A mark whose merge still runs is never touched.
A mark a killed merge left holds nothing:
the next command clears it by the same rule that tells a live record from a dead one,
so nothing is left for you to remove.
The clear sets the mark aside under a private name first and reads the file it took;
it removes it only when the record is the dead one that was judged,
and puts back any other mark by a hard link that never replaces one standing there by now,
so two commands that judged the same dead mark cannot clear the live mark one of them published.
A guard's drop removes only a mark that still names its own record.
The mark covers one worktree,
so a merge in another worktree of the same repository installs beside this one.
While a live mark stands no saved merge is settled,
so a command arriving beside the installing merge leaves it alone,
never calls the merge at work interrupted,
and the next command after the install ends lands what was saved.
A command that settles the records of merges whose process is gone holds the same mark,
so of two commands started at once one finishes the merge and the other goes on without it.

A merge that finds the mark waits for it.
The line names the process that holds it and where the mark is,
and repeats every `CLI_GIT_WAIT_NOTICE_SECONDS`.
The wait ends at `MERGE_LOCK_CEILING` (1 minute),
the ceiling a merge already waits for a live `index.lock`,
because a merge can stop for good.
At the bound the merge is saved on `refs/cli-git/kept/<n>`,
exits 0 and changes nothing,
as "A merge saved for a later command" says,
and the next command in the worktree finishes it.
A merge that waited and found the mark gone computes its round again on the branch as it is then,
so it merges into what the other merge left.

The mark orders merges;
it does not stop a commit.
A commit of named paths that arrives while a merge installs moves the branch as a commit always does,
and a merge whose branch moved is computed again on the branch as it is then.
Both commands exit 0,
both sets of content are on the branch,
and the index holds every path the branch holds,
whichever of the two landed first.

#### The lock files a killed command left

A process can be killed at any instruction.
When a wrapper command or a Git it started ends between creating a lock and renaming it over its target,
the lock stands and its PID file names a process that no longer exists.
Before this change the next commit waited a minute for that process and withdrew the person's change;
the audit of 0.6.1-alpha.14 met exactly that after a merge's process group was killed during a stalled download.

A file named `topic.lock` with a matching `topic~pid.lock` in a saved copy is still your data.
The lock scan leaves the wrapper's discarded files,
worktree copy records and work queues alone.
It recognizes both names of these folders.
The common Git directory's `worktrees` folder is skipped whole,
so a command that needs nothing of another worktree opens none of its registration's files (issue 7028).
A command in a linked worktree passes its own administrative directory as a root beside the common directory,
so it meets its own locks and no sibling's.
A branch with the same name under `refs` still gets the usual lock checks.

The wrapper now keeps its own account of what it starts,
in `<common-git-dir>/cli-git-lock-holders/`:
one file per process,
naming the wrapper and every Git it started,
each with the birth identity,
boot ID,
PID namespace and machine ID that the commit service's index lock marker already uses.
A lock is cleared when its PID file names a number no live process has,
that file is bound to this lock by its own birth being strictly later than the lock's or by carrying
the lock's own birth stamp beside a record of this repository naming that number,
every record of this repository naming that number is a process of this boot,
this PID namespace and this machine that has ended,
the file sits on a local file system,
and the kernel's own read lease says nothing can write into it.
A file system that records no birth time proves no order at all and keeps the lock.
One stamp and no order is the state this volume gives the two files one Git writes microseconds apart,
so it is the state a killed Git leaves here,
and what decides it is the record:
this repository's commands write down every Git they start,
with the birth identity they started,
before that Git can take a lock.
A lock whose PID file carries the lock's own stamp and which no record explains is kept,
which is every lock a program other than this wrapper left.
The two facts this leaves unproven are stated in `SPEC.md`,
"What cannot be proven,
and is therefore kept":
a PID file an earlier holder left that carries a later lock's own stamp,
which no removal and no second take can produce inside one birth tick of a local file system,
and a file system whose tick is coarse enough to span them.
A number a live process has is never proved gone,
because the number may have been used before and the live program may be the one that wrote the PID file;
removing such a lock made a real `git commit --all`,
held in its editor,
fail with Git's index-recovery message,
and that is what the proof refuses now.
A program holding the lock open for writing keeps the lock,
whatever account owns it,
and a reader alone does not,
because a reader cannot write into the file.
It is removed under an exclusive `flock` of the lock file itself,
so two commands that meet it at the same instant cannot both remove it and both take it,
and one line says which lock went and what proved its holder gone.
Nothing of the repository is lost:
Git fills a lock and renames it over its target,
so an `index.lock` that never reached its rename holds only the dead holder's unfinished index,
and the index that is there is the one the repository had.

Nothing is cleared on a lock the wrapper did not take:
real Git run directly,
an editor and an IDE write no record,
and a process number alone is not a proof,
because numbers are reused and a Git in another PID namespace writes one this table has never had.
A record of another namespace or another machine is unknown and is never acted on,
a lock on a network file system is kept,
and a lock carrying the commit service's marker goes to the service's own reclaimer.
A lock that stands,
whose number no process of this table has and that no record explains,
gets one line naming the file,
the number,
and the `rm` that clears it,
because that lock cannot release itself and nothing here may remove it.

The pass runs before every wrapped command that may take a lock reaches Git,
and again in the commit service before its landing waits for the index,
so a commit is not held behind a lock the wrapper can prove dead.
It reads the Git directories by their own entries,
starts no Git and leaves the object store,
logs,
rerere cache and holder records alone.
It also skips the common Git directory's `worktrees` folder whole,
so a command in the main checkout opens no linked worktree's registration,
and a command in a linked worktree reads its own registration there and no sibling's.
A lock another linked worktree's command would meet is cleared by a command in that worktree,
which walks its own administrative directory by the same proof.
A record of a dead holder that only such an unseen lock needed can go in this pass's sweep,
and that worktree's command then keeps the lock with the bounded wait and the line it always had,
as it does for a record outside the bounded window.
It also skips the Git directory's job queue and saved Cargo lock copies.
These exclusions do not hide branches such as `logs/example`.
A lock on that branch is still a Git lock.
Each pass reads a bounded group of entries from the folder of process records.
If it finds a Git lock,
it judges the lock from the beginning of the folder.
Otherwise cleanup on 64-bit Linux can resume from a position saved on the folder itself.
The position never supplies evidence about a process.
Keep the record directory and the files inside it at their own names.
A link to another folder cannot supply lock evidence or accept process records.
Git also skips appending to a linked record.
The command can continue without the note,
but a later command may then have to leave a lock in place.
A pass keeps records that a live holder or standing lock needs,
as well as records whose writers it cannot prove gone.
A folder that refuses extended attributes can keep returning the same first group.
Even with a saved position there is no guaranteed rate of removal.
A record outside the window explains no lock of that pass,
so such a lock keeps the wait and the line it always had.
`SPEC.md`,
"The lock files a killed command left,
and the record that proves its holder gone",
has the sequence,
the proof and its limits.

#### A merge saved for a later command

When the lock is still held after the bound,
or a lock the proof does not cover holds it at once,
the merge saves its commit on `refs/cli-git/kept/<n>`,
records that the checkout is still to be finished,
says so and exits 0.
One merge leaves one record,
the one that names the side ref.
Nothing of that merge is in the checkout,
so no later command waits for the lock:
a command that meets the record says where the merge is saved and goes on at once,
and the first command run once the lock is free finishes the merge.
That command says that it finished the merge saved on the side ref,
which commit the branch now names,
that the merge's changes are in the index and the files,
and whether edits of yours are on top of them.
If the branch moved after the save,
the merge is made again on the branch as it now stands
(see "A saved merge whose target moved").
A merge that had already begun its checkout update is the other case:
a command that meets one waits for the lock,
bounded,
because only finishing that merge lets the command read the checkout.

A lock a program takes after the merge has looked,
and before Git's own fast-forward,
is a third case,
and it ends in one of two states:

- A lock a process that no longer runs left is cleared on the commit service's proof of disuse,
  by the same step that puts the person's own bytes back,
  and the merge is made again on those bytes and lands.
- A lock that is still held while nothing of the merge is in the checkout and the branch has not moved,
  or one that proof does not cover,
  saves the merge on `refs/cli-git/kept/<n>` and exits 0 like the cases above,
  and the line states what the checkout holds:
  the paths the merge changes hold the branch's content where the person's bytes were,
  those bytes are kept on the capture's ref it names,
  and the next git command in this worktree puts them back and finishes the merge.
- A merge whose commit cannot be kept on a side reference is not saved:
  the command still exits 0,
  says so,
  names the capture's ref,
  and says that the next git command puts the person's own bytes back and that the merge is theirs to run again,
  which is what that command does.
- A lock that meets a merge whose branch moved while it was prepared is never a save:
  a save promises a later command that it finishes that very merge,
  and no command can finish one built on a head the branch has moved past,
  so the merge is neither applied nor kept.
  The command settles its record,
  writes no side reference,
  and refuses with status 2,
  saying the branch moved,
  that nothing of the merge is in the checkout,
  where the person's own bytes are,
  and that running the merge again is safe
  (issue 6473,
  2026-11-25:
  the line said the branch had not moved and exited 0,
  and the caller read it as a merge that had been made).

Every one of those lines states what the settle read,
so none of them says the branch has not moved,
or that the checkout is as it was,
when it is not.

#### A saved merge whose target moved

The wrapper keeps the ref that was typed with every merge it saves.
When the branch the merge was to land on has only moved forward since the save,
the first command in that worktree that finds the index free and no merge open makes the merge again,
with the saved commit's message,
through the steps of a first merge:
built files,
the word-level second pass,
the version rises and the checks of the paths it writes.
A merge saved behind another program's held index lock is made again from the commit that was typed,
the second parent of the saved merge,
even when the branch that was typed has moved on,
was deleted or was made anew;
the line names that commit and says when the branch has moved on since.
A merge saved beside an open merge is made again from the ref that was typed as it then points,
so it may merge a commit newer than the one the person asked for.
It then lands it,
owes its push once,
sweeps the worktrees whose branches it landed,
and says that the merge was made again.
Until such a command,
a held index or an open merge leaves the record waiting.

The pass takes the worktree's install mark so one pass runs at a time,
and it lists and reads the records under that mark.
A record that is gone is never written back.

A branch that already holds the typed ref gets no second merge,
and the record ends as it did before.

The merge is not made again when:

- the typed ref is gone,
  or would only fast-forward,
  or the branch no longer holds the commit the merge was saved on;
- the save itself holds captured uncommitted edits;
- the saved commit is signed or cannot be read,
  or a check of a first merge refuses its tree.

Three causes leave the record rather than ending it:
a conflict with what the target now holds,
uncommitted changes to files the merge writes in the target worktree,
and a Git process that does not start.
The next command tries the merge again,
and one line on standard error says that the saved merge still waits,
names what it waits for,
gives the `git merge <commit>` that lands the saved commit by hand,
and gives the `git update-ref -d --no-deref -- <side-ref> <commit>` that gives it up.
Every command that moves or publishes a branch (`commit`,
`merge`,
`pull` and `push`) says that line at each run;
other commands say it once beside the record for each cause.
Deleting the side ref with its expected value drops the record and its wait marker at the next command,
and a merge made by hand that lands the saved commit drops them silently at the next command.
If the hand merge conflicts,
the saved waiting line does not appear while that conflict is open;
after the person resolves and commits it,
the next command drops the record and side ref silently.
A help request (`merge --help`,
`merge -h`,
`help merge`,
and the same for `commit`,
`pull` and `push`) moves nothing,
says no waiting line and answers at once.

The command that tried says which merge did not land,
why,
and how to land it;
the saved commit stays on its side ref.
The next command in the worktree that has the typed branch checked out says the same once,
unless that branch has reached its target by then.
The words wait in `monochromatic-git-policy-cli/unmade-merge-notices` under the shared Git directory.
Nothing is made again,
and no notice is left,
for a record that keeps no ref:
a merge of a commit named by its object name,
a `git pull` that merged `FETCH_HEAD`,
or a record an earlier release wrote.

#### A branch that moved while the merge was prepared

The merge commit is built on the head the merge was computed on,
and Git's fast-forward moves the branch only from that head.
When the branch moved first,
Git's fast-forward refuses without changing anything,
or,
if it lost the race in the instant between its checkout and its ref update,
the paths it installed are put back to the moved head's content
(only paths that hold the old,
the merged or the moved head's content;
any other content stops it with the paths named and the record kept).
The merge is then computed again on the moved head and lands as a merge commit whose first parent is that head,
up to twenty times in a row;
each round says so on standard error.
No `MERGE_HEAD` is ever left behind by a merge that did not finish.
A round that finds the index still held by another command cannot land the merge either,
and a merge built on a head the branch has moved past cannot be saved for a later command,
so the command refuses with status 2:
the line names the branch,
says the merge does not land,
states what the checkout and the person's own bytes hold,
and says that running the merge again is safe and merges onto the branch as it is now.

#### A conflict

In the main checkout,
the word-level second pass (see "Word-level second merge pass") runs on the conflicts
of the merge computed from objects,
and the merge completes when every conflicted file resolves;
otherwise the merge is parked on a side ref and the command exits 1 with nothing changed
(see "A merge in conflict is parked").
In a linked worktree with a clean index the merge is native Git's,
which writes the markers for the person to resolve in the worktree;
the second pass then runs on the stopped merge.

In a linked worktree with files staged that the merge does not write,
the merge stops the same way,
and the staged files stay as they were:
you do not have to commit them first.
The wrapper has Git make the stopped merge against a private copy of the index
(`SPEC.md`,
"A conflict beside staged files").
The stop names those staged files,
because a `git commit` without paths or `git merge --continue` would put them into the merge commit;
`git commit --message <message> -- <paths>` commits them apart and leaves the merge open.
`git merge --abort` is refused while they are staged,
because it would put them back to the branch's content;
commit them first and the abort goes through.

When a file the merge writes holds uncommitted work,
nothing is changed and the refusal names each such file,
whether it is staged,
edited or not tracked,
and the commit that lets you merge in the same worktree.

Both sites find the repository the way your command line names it:
`git -c rerere.enabled=false merge topic`,
`git --git-dir=../cfg.git --work-tree=. merge topic`,
`GIT_DIR=../cfg.git GIT_WORK_TREE=. git merge topic`,
and a merge in a linked worktree all get the pass,
and the worktree your merge runs in needs no `.git` of its own.
One way of naming the repository leaves the pass off,
and the wrapper says so on standard error rather than leaving you to wonder:
`GIT_INDEX_FILE` gives the command an index of its own,
so the conflicts it writes are not the ones the pass reads.
Unset it for the merge if you want the pass.

#### What can still end a merge with a nonzero status

Each with its cause:

- A conflict that no resolution settles in the main checkout:
  parked on a side ref,
  exit 1,
  with the conflicting paths and where to resolve them named
  (see "A merge in conflict is parked").
  In a linked worktree it stays open as Git leaves it,
  with exit 1 and the markers.
  It is refused there instead,
  with status 2 and nothing changed,
  when a path the merge writes holds uncommitted work or another merge is open.
- A path the merge changes that stands as a directory,
  or an index that holds unmerged entries:
  the command is native Git's whole,
  which refuses such a checkout itself.
- A named pipe,
  a socket or a device standing at a path the merge writes or deletes (exit 1):
  it holds no bytes a merge can carry,
  and opening one for reading could wait for a writer that never comes,
  so the merge stops with every such path named before anything is written,
  and the entry is left in your checkout as it was.
  Move it out of the way and run the merge again.
- A merge whose commit cannot be kept on a side ref while the lock stays held:
  the command is refused with status 2,
  changes nothing and leaves the lock.
  That is the outcome of a merge native Git runs,
  which fails on the held lock;
  a merge the wrapper completes is saved on a side ref and exits 0 instead,
  as "A merge saved for a later command" says.
- A branch that moved in twenty rounds in a row:
  the merge stops and changes nothing;
  run it again.
- A branch that moved while the merge was prepared,
  at the instant the merge would have been saved on a side reference for a later command (status 2):
  nothing of the merge is in the checkout and none of it is kept,
  and running the merge again lands it on the branch as it is now.
- A form the wrapper does not complete and native Git runs unchanged:
  `--squash`,
  `--no-commit`,
  `-s`,
  `-X`,
  more than one branch,
  `--abort`,
  `--continue`,
  `--ff-only`,
  abbreviated options,
  an editor,
  `merge.autostash`,
   `merge.verifySignatures`,
  `branch.<name>.mergeOptions`.
  These keep native Git's failures (a held lock is waited for first,
  but the stash of a native merge commit and the late ref update are native Git's).
- A merge or sequencer operation already in progress (native Git reports it).
- A signer that fails when the merge is signed (nothing is changed).
- A repository or index the wrapper cannot read (the failure names the file).
- A `git pull` that needs a merge and is not read exactly:
  it runs its merge inside Git,
  out of the wrapper's reach.

### Word-level second merge pass

Git's line merge calls two changes that touch a conflict:
a line you edited and lines the other side inserted right after it,
for example,
in a paragraph that is hard-wrapped one sentence to a line.
When a `git merge`,
`git rebase`,
`git cherry-pick`,
`git revert` or `git pull` stops on such a conflict,
the wrapper re-merges only the conflicted parts word by word (the way Jujutsu does with `merge.hunk-level = "word"`),
and accepts a file only when every part of it resolves.
A file that resolves is written to the worktree and staged as resolved.
When every conflicted file resolves,
the operation is finished the way Git finishes it after a clean run (through the wrapper's own command path,
so the commit policies apply):
a merge commits with its prepared message and the lines of every part the pass settled (see below),
a cherry-pick or revert commits and continues,
a rebase continues,
and the exit status is the finishing command's.
`--no-commit` and `--squash` stop as they would after a clean run,
with Git's line "Automatic merge went well;
stopped before committing as requested" and status 0,
and `--edit` opens the editor.
`git pull` is covered,
both its merge and its rebase;
`--autostash`,
`merge.autoStash`,
`rebase.autoStash` and `branch.<name>.mergeOptions` are applied
as Git applies them;
a command with an option the wrapper does not read exactly is left stopped with the files staged and Git's status.
What Git printed when it stopped (`CONFLICT` lines) is already out and stays.
An autostash (`--autostash`,
`merge.autoStash`,
or a pull's) is applied by the commit that ends the finished merge,
as in Git.
When the stash conflicts with the merged files,
the merge commit is still made,
the stash is kept in your repository as `stash@{0}: autostash`,
the files it conflicted in are unmerged in your index with the markers in the worktree,
and the exit status is the commit's,
as after Git's own apply.
The same holds when you conclude such a merge yourself with `git commit`,
and when you have edited a file the stash touches
since the merge stopped (Git's apply then refuses and keeps the whole stash).
Standard error lists every part that was merged,
with the file and the lines in the base,
your side and the other side,
and the text it became:

```text
monochromatic-git-policy-cli: word-level merge: notes.md: part 1 of 1: base line 3, ours line 3, theirs lines 3 to 4 became "Flags are optional, see below.\nExit code is zero on success.\n"
```

The commit that ends a merge the pass settled carries those same lines,
after the message Git prepared or the message you gave (`-m`,
`-F`,
an edited one),
which is kept byte for byte and separated from them by one blank line.
The example is one run of this package's build on 2026-11-30,
in a throwaway repository whose `HOME` and `XDG_RUNTIME_DIR` are its own:
real Git stopped on the merge,
the pass settled the file,
and the commit was made with the words the finish's own commit carries.

```text
Merge branch 'topic'

word-level merge: notes.md: part 1 of 1: base lines 3 to 4, ours lines 3 to 4, theirs lines 3 to 5 became "Flags are required.\nExit code is zero on success.\nRetries are bounded.\n" from base blob 6db139ac510a8e7ae02ffeba07fc2116a0b360f5, ours blob d9ad5bc16a03387ef62311a080e2e5deef4db70e, theirs blob 6d19a4e67e4fe239af900ed1f4142aac35172555
Each part line ends with the three blobs it came from; `git cat-file blob <oid>` shows one.
```

The lines are written into `MERGE_MSG`,
the message every command that concludes the merge reads,
so a `git commit` you type after `--no-commit` or `--squash`,
the editor `--edit` opens
and a commit you make after resolving the remaining files by hand all carry them,
and so does the finish's own commit,
which writes them after cutting Git's conflict hint from that file.
A `git commit -m` or `git commit -F` you type after `--no-commit` or `--squash` names a message of its own,
which Git reads in place of the prepared one,
and that message carries no line.
A path in those lines is written the way Git writes a path into a message
(`core.quotePath` on,
as `git ls-tree` does),
so a name holding a line feed,
a tab or a quote stays on the one line that names it
and no part of it reads as a comment or as the scissors line.
A merge the pass did not touch keeps exactly the message it had,
and a cherry-pick's,
a revert's and a rebase's commit message keeps the picked commit's,
without these lines.
A `SQUASH_MSG` an earlier squash merge left is no merge of this checkout once a cherry-pick,
a revert or a rebase is what stopped,
so the pass adds nothing to such an operation's message.
Git itself still reads that file at the commit the operation makes,
so its text stands before the message the operation would otherwise carry,
and the wrapper neither removes the file nor corrects what Git writes.

The journal gets one entry per merged file (`journalctl --identifier=monochromatic-git-policy-cli`),
with the fields `CLI_GIT_WORD_MERGE_FILE`,
`CLI_GIT_WORD_MERGE_OPERATION` and `CLI_GIT_WORD_MERGE_PARTS`.
Only conflicts the command itself created are touched;
a file you are resolving by hand is never replaced.
A file that does not resolve stays exactly as Git left it.
That includes two sides that append different text at the same place,
two different edits of the same word,
a file with a NUL byte in its first 8000 bytes (Git's own test),
a file over 8 MiB,
a path added on both sides or deleted on one,
a link,
a path whose mode differs between the sides,
and a path whose `merge` attribute names a driver,
`the_fixtures_and_controls_a_test_of_the_built_program_uses` or `-merge`.

The merge is Git's own line merge:
`git merge-file --zdiff3` over the base,
your side and the other side,
so the lines both sides wrote identically stay out of a conflict,
and the record of each file says which line regions the word pass settled.
The owner on 2026-11-10:
"there are still ways you haven't tried to make this happen less often,
for example,
using a better algorithm or something."
Measured on 723 files that both sides of a two-parent merge changed and that plain Git conflicts on,
from 3,194 merges of this repository,
`--zdiff3` resolved 130 of them where the pass's own line merge resolved 108,
and Git's `patience`,
`histogram` and `minimal` algorithms resolved the same 130 to 129.

A region whose merge would write more than a resolution keeps both sides instead:
a word written twice in a row that neither side writes twice
(merge `ef43afe9f9` shipped `return return without_variable == *selected;` that way),
and,
where the region spans more than one line on some side,
a line neither side holds
(the shape that ran one body into the other mid-sentence).
A file with such a region stays exactly as Git left it and you resolve it,
which is what the measured set shows:
the refusals took both files that wrote a doubled word
and the 71 lines no side holds that 34 resolved files had joined across lines.

The result can be text neither side wrote:
two edits of different arguments of one call become one call with both edits.
Nothing either side added is dropped,
and no line both sides kept is dropped,
and the parts are listed so you can check them.
A region both sides only deleted lines from resolves to the lines both sides kept,
when the base writes each of its lines there once:
a file that holds one record per line is merged as the union of the two deletions,
which the word level alone cannot give,
because it pairs one side's deleted line with the other side's kept line and keeps it
(issue 6529;
the allow list of a merge of 2026-11-27,
whose record stays deleted in `24f8c1947b`).
That holds for a region at the end of a file as well,
whether the file's last line ends with a line end or has none,
and whether the file's lines end with a line feed or with a carriage return and a line feed:
the merge writes the lines' own bytes,
so a file keeps the ending it has,
and a merge that ends a file writes no line end that file did not hold.
A region whose word merge would write back more copies of a line one side deleted
than that side still holds,
while the other side left it as it was,
keeps both sides instead,
so you resolve it;
a merge that writes only the copies that side still holds is right and resolves.
An answer that holds more copies of a line than the two sides leave keeps both sides as well,
at most as many as the side that holds fewer of them holds
while neither side wrote more copies of that line than the base held,
and at most as many as the side that wrote more of them holds
while exactly one side did,
which covers a region where one side also wrote a line:
a copy that side wrote lifts the bound of that one line and no other.
That bound is read over the answer of one word merge,
never over the file you resolve:
each region Git's line merge left is merged on its own,
and a region that holds more copies of a line than its own two sides leave
can be right when another region of the same file holds fewer of them,
so no region resolves to a copy its own two sides removed.
The one answer that is a whole file rather than a region is a path both sides added,
whose base is empty;
no line of that answer is a line of the base,
so the bound cannot fire there.
A base line written twice is where the word level cannot tell which copy a side deleted,
so a region both sides only deleted lines from keeps both sides as well
when its answer would hold its lines in an order one side does not hold them in,
which no union of the two deletions does.
That is the shape a file of one record per line reaches when it writes one record more than once:
the words are merged rather than the records,
so an answer that writes a record back would land with no marker for you to read.
Two sides that each wrote more copies of one line than the base held are not judged by that bound:
no count over the two sides is right there,
and such a merge resolves as the word pass writes it.
A file the bound refuses keeps both sides of every region the two sides disagree about,
so the answer it refused never lands without a marker.
The wrapper's own merges from objects (the merge of a staged-index checkout above,
the merge of an auto-push that lost a race,
and the replay of a commit another commit beat to the branch) use the same pass and publish or commit a merge only when every
conflicted file resolves.
They read no worktree,
so they read the `.gitattributes` of the branch tip (`GIT_ATTR_SOURCE`) unless you named an attribute tree yourself
(`--attr-source`,
`GIT_ATTR_SOURCE` or `attr.tree`),
and the `union` line for `doc/handover/*.md` applies in them too.
The rerere cache a conflicted merge leaves is real Git's own file:
a merge the wrapper finishes leaves `MERGE_RR` with the bytes the same conclusion leaves with real Git,
and a merge where `rerere.enabled` is false leaves no such file at all.

Design and measurements:
`doc/planning/cli-git-merge-auto-resolution.md`;
the rules:
`SPEC.md`,
"Word-level second merge pass".

### A commit made without the reference that would have protected it

A commit is written to the object store before any reference names it,
and `refs/worktree/cli-git-service/<batch>` is what keeps its objects out of a
`git gc --prune=now` until the branch write names them.
Real Git needs no such reference:
one `git commit` writes the objects and moves the branch itself.
When the write of that reference cannot be proven
(Git refuses it,
or the wait for it ended before it did),
the commit is made as real Git makes it and the command exits `0`,
with one line on standard error that says the commit was made,
naming the reference that was not written and Git's own words for why,
and saying what names the commit now:
the branch,
for a commit that landed,
or that the branch has not moved yet and will name it when the lock in its way goes,
for a commit that is held.
A batch whose commits `fast-import` builds lands this way only when its own import wrote the marks the landing reads,
when that import exited rather than being ended by a signal,
and when its first commit stands on the base the attempt found:
the marks an earlier attempt left are removed before the next import starts,
because a killed import leaves the earlier file as it was,
and a batch built on another base would carry the branch past a commit another command landed.
Nothing changes for a commit whose reference the write proved.
`SPEC.md`,
"What names a commit between its objects and its branch",
measures the window this leaves open.

### A commit held behind a reference lock

The owner,
asked what a commit should do when a killed Git's branch lock is still there (2026-11-09),
chose "Make it,
hold until lock goes (Recommended)":
the commit is written and kept on a side ref,
the command exits `0`,
says the branch has not moved yet and names the lock,
and the branch moves once the lock is gone:
while the worktree's service runs it settles the held record by itself,
watching the lock and the branch,
and a command in that worktree settles it otherwise.
This is the answer to "Commits should never fail."
The service makes no watch and looks at no lock while no held record stands,
keeps itself alive while one stands,
and retries a conflict or a state it cannot move only when the branch or a lock changed.
No reference lock is removed,
by this or by anything else,
because no proof ties one to a Git that has ended.

A commit that meets a lock nothing proves gone is therefore made and kept,
on `refs/worktree/cli-git-service/<batch>` (a commit real Git built included,
so no maintenance that drops objects no reference names can take it while the lock stands),
and the command exits `0` with one line that names the branch,
the lock and the exact `rm -- <path>` to run when no Git process is using the repository.
Nothing of the person's is lost:
the captured change is the commit's,
the worktree keeps its bytes,
and the index catches up when the branch moves.

While a commit is held,
every command in that worktree says so on standard error:
one heading with the number of held commits,
then one line for each,
naming the branch,
the commit and the lock it waits for.
Held commits never collect without that line,
and a command whose output a program reads prints none of it.

A commit the service made and held whose answer was lost ends the same way,
with the same words and exit `0`,
found through the record of the hold rather than the branch,
which the lock keeps from showing it.

`git worktree remove` or `git worktree prune` deletes a linked worktree's own Git directory,
and the per-worktree reference with it,
so a held commit there is kept on `refs/cli-git/kept/<batch>` before Git runs,
and the command says then that the branch stays where it is,
because no command in a removed worktree can move it.

#### A kept reference is pruned by age and by size

A reference under `refs/cli-git/kept/` is removed by the wrapper itself once it is worth nothing,
because nothing else would ever remove it and the objects it holds would pin space for ever
(owner,
2026-11-12:
"Keep the reference,
auto prune by size and age").

Three rules decide one,
in this order.
A kept commit that a branch,
a remote-tracking reference or a tag has since reached holds nothing any more,
so its reference goes at the next pass,
however young it is.
A reference older than **thirty days** goes,
because a person who was going to recover that commit has had the time.
And while the objects reachable only through kept references weigh more than **64 MiB**,
the oldest references go first,
one at a time,
until the rest is under the limit;
a reference younger than **one hour** is never pruned for its size,
so a commit kept a moment ago is not the price of a burst of removals.
The three values are `KEPT_REFERENCE_MAX_AGE`,
`KEPT_REFERENCE_MAX_BYTES` and `KEPT_REFERENCE_FLOOR`
in `src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_limits.rs`,
with the measurement each rests on,
and a run can change any of them with `CLI_GIT_KEPT_REFERENCE_MAX_AGE_SECONDS`,
`CLI_GIT_KEPT_REFERENCE_MAX_BYTES` and `CLI_GIT_KEPT_REFERENCE_FLOOR_SECONDS`.

The pass runs in the commit service after a landed commit,
in the same record that runs `git maintenance run --auto`,
so no command a person types waits for it,
and it runs once per repository per round.
It takes no lock:
every removal is `git update-ref -d <ref> <old value>`,
so a reference another command wrote after the pass listed it,
or one another pass removed,
is left alone,
and two passes that run at once leave what one of them leaves.

Before a reference whose commit no branch reaches goes,
the wrapper writes one line to `<common Git directory>/monochromatic-git-policy-cli-kept-references.jsonl`
with the time,
the reference,
the commit,
the batch,
the worktree the commit was built in,
its age and the reason.
Nothing else remembers that commit afterwards,
so that line is what a person reads to find out what went.
A reference kept by a worktree removal carries the worktree's path in a record beside it,
in `<common Git directory>/monochromatic-git-policy-cli/kept-references/`;
one an earlier release wrote has no record,
and the first pass that lists it dates it,
so it is never pruned before it has been listed for the whole age limit.

`git monochromatic-git-policy-cli kept-references` lists every kept reference with its commit,
its age,
the worktree and batch it came from,
and what the next pass will do with it,
and `git monochromatic-git-policy-cli kept-references --prune` runs one pass now.
The listing is the pass with the removals left out,
so what it says the next pass takes is what that pass takes:

```console
$ git monochromatic-git-policy-cli kept-references
2 kept references hold objects only they reach, 269 bytes on disk.
The limits are 30 days of age and 67108864 bytes, and a reference younger than 1 hour is never pruned for its size.
refs/cli-git/kept/1794071191963906
  commit bdd6fb5ee5a069fef60341f71964d749214889e7
  kept 2026-11-13T18:37:31.628Z (0 minutes ago), batch 1794071191963906
  worktree not recorded
  the next pass keeps it: it is younger than the age limit of 30 days
refs/cli-git/kept/1794071191963907
  commit 7d860c1a0db74eb012793f1c12983f2142578e69
  kept 2026-11-13T18:37:31.628Z (0 minutes ago), batch 1794071191963907
  worktree not recorded
  the next pass keeps it: it is younger than the age limit of 30 days
The next pass prunes nothing, so the objects only kept references reach stay at 269 bytes.
```

On this repository on 2026-11-12 the five kept references it held cost 7,573 bytes of objects on disk,
and the reading is in `doc/troubleshooting/cli-git-kept-references-are-pruned-by-size-and-age.md`.

The worktree's service moves the branch when the lock goes,
and a command in that worktree settles it otherwise,
by one compare-and-swap from the value the batch was prepared on.
The batch's index entries are installed under Git's index lock,
taken before the move,
and only where the index still holds what the commit was made from,
so nothing another program staged is overwritten and one line names the paths left as the person staged them;
a detached HEAD's commit lands only at its own detached HEAD,
a loser of a race leaves the winner's records alone,
and a change already in the tip's tree makes no empty commit.
If the index lock is another program's at that instant,
the entries are left to the record of what the batch owes,
which the next commit in the worktree settles first (`SPEC.md`,
"Recovery").

The branch can move while the lock stands.
The commit then lands on the branch as it is now,
with the rule a commit that lost a landing race already follows
(`SPEC.md`,
"Retry after a moved branch"):
its change is merged onto the current tip from the base it was prepared on,
and the commit is written again with its own authorship,
committer and message,
its one parent the tip.
The other session's work stays.
A change that does not combine with the branch as it is now is not landed:
the record stays,
the commit stays on its side ref,
and the line names the paths that conflict,
so nothing of either session is discarded.

Three states are kept and named instead of carried over,
because a command that resumes a commit cannot do what a command that makes one can:

- a commit that concludes a merge,
  whose other parents cannot be kept on another head;
- a commit prepared for a branch that did not exist and that another session created meanwhile;
- a signed commit,
  which would have to be signed again by a program that may ask for a key,
  and no command starts a wait like that on its own.

The service's settlement promotes the push record the landed commit owes and wakes the service's after-commit work,
so the push goes out as after any landing.
The command that made the commit had already ended when it was held,
so no post-commit gate ran for it.

One state still ends such a commit with `1`:
the record of the hold cannot be written,
so the commit cannot be made durable.
The message then names the lock,
what is known about its holder,
and the exact `rm -- <path>` that clears it,
and says that nothing in the repository changed.

### What can still end a commit with a nonzero status

The owner's rule (2026-11-03):
"Commits should never fail."
A named-path commit beside another session's unfinished merge or
stopped cherry-pick lands as an ordinary commit and the state is carried on (see `SPEC.md`,
"Merges and commits never fail").
Each of these still ends a commit with a nonzero status,
with its cause;
none is waited out or retried on the moved head yet:

- A Git step the client starts shows no sign of work for its quiet window (`kinds_of_git_step.rs`:
  60 seconds for a quick query step,
   300 seconds for a bulk step;
  both unmeasured),
  and is quiet again when run a second time.
  A step that works is never ended
   for being slow,
  and a step that may not be run twice (a reference update) is waited for,
  with no end of its own:
  only you end it.
- The commit service does not start:
  a start the manager reports as under way is waited for until `START_CEILING` (60 seconds),
   a start it reports failed ends the wait at once ("commit service did not start"),
   and a unit it reports inactive is asked to start after `START_WAIT`.
  One cause ends the commit at once instead of after that wait,
  because the command knows it before it waits,
  and its message names the setting that has to change and every way to change it:
  a service the account's manager started at another address than the one this command waits at,
  which happens when `XDG_RUNTIME_DIR` is not the runtime directory the manager runs with
  (a unit,
  a container or a script with one of its own):
  run the commit from your login session,
  or set `XDG_RUNTIME_DIR` to the manager's.
  A runtime directory whose path leaves no room for the service's socket file is not such a cause:
  the service is listened at an abstract name derived from that directory instead,
  and the commit is made (`SPEC.md`,
  "Where the service listens").
  The home folder's length decides nothing here:
  the service's socket path is built from the session's runtime directory,
  `/run/user/<your number>`,
  which the home folder is no part of,
  so a home folder whose name is long changes nothing about where the service listens,
  and every commit goes as it does for anyone else (`SPEC.md`,
  "Where the service listens").
  An account without user services needs nothing turned on for a commit:
  the command that needs the service starts it itself,
  and such a machine commits as any other does.
  The sentence printed for such an account belongs to a client told its system cannot start the service on demand,
  which no release of this wrapper asks for,
  and it says what this program does there rather than that a commit needs nothing.
  A command that starts the worktree's commit service itself and is sent no greeting
  ends with one sentence about that start:
  it names the program it starts for the worktree's service,
  says that a program which cannot open the files it needs to load never reaches its first line,
  says that a limit on open files is what refuses it,
  and names `ulimit -n`,
  which prints and raises the number this account gives a program,
  with the number this command itself holds.
  That sentence also names the file the service's output went to and the address beside it,
  and the commit command says beside it that nothing in the repository changed.
  The commit service remains the only writer of a commit,
  so a command that cannot reach it changes nothing and stops.
- The service does not answer within `ANSWER_CEILING` (20 minutes,
  heartbeats or not) after the lock pass has cleared any lock of a holder the wrapper's record proves gone:
  the client withdraws the request,
  so it never lands later by itself,
  and ends with "This commit waited N minutes for the commit service and was withdrawn";
   if the commit landed at that moment the command reports success.
   A service that is alive and slow is waited for.
   It beats once a second from a thread that does none of its disk work,
  and after five seconds without a word the command looks at the service's process
  and says what it found:
  that the service works and on what,
  and then that this command waits for it,
  again in every such interval.
   Only a service that is stopped by a signal or a debugger,
  that ran none of its threads since the look before while none waits for the disk or a processor,
  or that has ended,
  is given up:
  the same commit is sent once more,
  and the command ends with "The commit service of this worktree stopped answering" when that brings nothing.
   It reads the branch itself before it ends and says whether the commit was made;
  it asks the person to look only where the branch cannot settle it.
   The beats also never wait for the background work the same service does:
   each interval of the wait asks for its note as it opens,
  and a later interval's words are written when that read answers,
  before that interval's beat
  (`HEARTBEAT_EVERY`,
   `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_protocol_lines_and_the_sentence_of_each_failure/service_protocol.rs`),
   and the removals of a trash leave one thread of the service's blocking pool free,
   which is where the work that answers you runs.
   One round of upkeep,
   prewarm,
  subvolume deleting and trash removing starts at most `HOUSEKEEPING_OF_ONE_ROUND` (30 seconds) of it,
   and what the round does not reach goes back to wait for a later round,
   which the service takes by itself five seconds later and finds by name in its journal.
   Before 2026-11-11 the beat waited for its note and a trash took every thread of that pool,
   so a busy round left a waiting command with no word for up to 32 s,
   and a commit that had landed was reported as not known
   (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
- Every step between a commit and that service is bounded:
  the connection at `CONNECT_CEILING` (5 seconds),
  the write of the request at `REQUEST_WRITE_SILENCE` (5 seconds without a byte taken,
  because the wait is on what the service reads and not on a clock) and `REQUEST_WRITE_CEILING` (10 seconds for the whole
  request),
  the greeting at the start wait the command was given,
  and the answer at `ANSWER_CEILING`,
  or earlier where the service is shown unable to answer
  (`src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs` has the measurement beside each).
  A request is a JSON object and a framing newline,
  and the service takes it only when the whole line arrived:
  a line that ends with the connection instead of its newline is refused and never queued.
  So a commit is called "not made,
  and it cannot land later" only when no attempt of it put one whole line on the wire;
  after an attempt that did,
  the same give-up is reported as a result that is not known,
  and the commit's staged work and scratch tree stay where they are.
  A commit whose whole request did reach the service is never described as one a waking service cannot land:
  that message says the service may still make it and names `git log -1`.
- A commit whose service stopped says four things,
  whether it stopped before it answered,
  after the request reached it,
  or while it was reading the request:
  what did not answer and for how long,
  whether the commit was made,
  that your staged changes and working files are as they were,
  and the three steps that end it.
  Those steps are,
  in this order:
  `git monochromatic-git-policy-cli service status`,
  which says whether this worktree's service answers and names the address it serves at;
  `git monochromatic-git-policy-cli service stop`,
  which asks this worktree's service to leave and ends one that does not,
  because a service that is running and answers nothing has stopped inside itself,
  and this failure is also what a fresh one that answers nothing gives;
  and the same commit again,
  which is safe because the request of the failed one is dropped rather than landed.
  The step names this worktree's own service,
  never every service of the account,
  because stopping them all stops the commits of every other worktree.
  A service that wakes after the command ended makes no commit:
  the request it still holds is dropped,
  because the command on that connection is gone.
- The branch keeps changing:
  `LANDING_ATTEMPTS` (3,
  `service_land.rs`) landings lost to other commits end with `BranchKeepsChanging`,
  and a commit built on a moved branch is built again for as long as the time since its first build is under
  `MOVED_BRANCH_REBUILD_CEILING` (20 minutes,
  `src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`).
- A commit that concludes a merge,
  an amend or a revert cannot replay onto a branch that moved (`concurrent-commit/head-moved`).
- `index.lock` is held by a program that does not let go within `LANDING_LOCK_CEILING` (1 minute;
  commits queued behind the same lock are refused at once),
  or holds a Git lock PID file naming a number this process table does not have
  (a killed Git leaves one,
  and so does a live Git in another PID namespace,
  so the commit waits and the line says which number was read).
  The commit is held and not withdrawn,
  kept on a side ref named in the message,
  your staged changes stay staged,
  and the command names the lock and what it waits for.
- The record of a held commit cannot be written,
  so a commit whose branch write a reference lock refuses cannot be made durable
  (see "A commit held behind a reference lock").
  A reference lock that nothing proves gone is otherwise no longer one of these.
- The record that admits a commit cannot be written,
  so the commit is refused and nothing lands
  (the owner's exception of 2026-12-02 to "Commits should never fail.",
  issue 6289).
  The sentence names the folder the record was to be written in and the operating system's own answer there,
  such as `No space left on device` or `Permission denied`,
  says that nothing in the repository changed,
  and says what to do:
  free space on the disk that holds that folder,
  or make that folder writable,
  then run the same command.
  The folder sits under the wrapper's state folder
  (`$XDG_STATE_HOME`,
  or `~/.local/state`),
  which is not the disk the repository may live on,
  so the command no longer sends the person to the service's log for a cause it knows.
  The journal line keeps the file and the system's own error number for a diagnosis.
- The content a commit captured was pruned from the object store before it landed (`ClientFailure::ContentPruned`).
- A named path an ignore rule matches while no index entry tracks it.
  The commit is not made,
   nothing is staged by it,
   and the finding `explicit-path-commit/named-path-ignored` names every rejected path with both ways forward:
   leave the ignored generated file out of the commit's paths,
   or stage it with `git add --force -- <path>` when it is meant to become tracked (`SPEC.md`,
  "Core finding event").
  The decision comes from the paths the command names,
   before any private `git add` runs,
   so it no longer depends on the wording of a Git message (issue 6278).
- A pathspec the command names that matches no path Git can stage,
   or one Git read from the pathspec file the command names.
  Native Git keeps deciding which pathspecs are valid,
   so the wrapper reports Git's own refusal instead of predicting a match:
   a directory,
   a pattern,
   a magic selector and a literal name behave exactly as before.
  The commit is not made,
   nothing is staged by it,
   the finding `explicit-path-commit/pathspec-matches-nothing` names every refused token as Git named it,
   and a token that begins with a hyphen also says that options belong before `--`
   (`git commit --message <text> -- <paths>`).
  The staging start whose words this reads runs under the C locale,
   so the finding appears whatever language the person's shell asks for,
   and a token that holds Git's closing wording is named whole.
  Every other failure of that staging start keeps its engine-failure report (`SPEC.md`,
  "Core finding event";
  issue 6283).
  The twenty commits that stopped inside that staging on 2026-11-10 are measured in
  `doc/planning/cli-git-commits-that-stopped-after-their-add-steps.md`.
- The command's own options are a form real Git refuses (owner,
  2026-11-12:
  "Refuse as Git does (Recommended)").
  The wrapper answers with Git's own status and Git's own words,
  because preparation removes the very tokens Git validates before it commits
  (`-a`,
  the selection controls and the pathspecs the private index already holds),
  so a mistyped command would otherwise make a commit real Git refuses.
  The forms are `-i` with `-o`,
  `-i` with `-a`,
  `-a` with `--interactive` or `--patch`,
  any two of the four options Git's compatibility check counts,
  `--fixup=reword:` with a path or with any of those four,
  `--pathspec-from-file` with path arguments,
  with `-a` or with `--interactive`,
  `-a` with paths,
  a pathless `-i` or `-o` where Git allows no empty change,
  and `--pathspec-file-nul` without `--pathspec-from-file`
  (`src/rules_about_what_a_command_may_do/rules_about_what_a_commit_may_contain/rule_commit_region_git_refuses.rs`).
  The words are never kept here:
  the same command line is given to the installed Git with `--dry-run`,
  which runs Git's own validation,
  rolls its index lock back and never looks for a commit
  (`src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_form_refusal_from_git.rs`),
  so a release that rewords a message changes nothing in the wrapper.
  `--dry-run` is the **first** token of that question,
  which is the one place no option of yours can take it as its value and no `--`
  of yours can put it after the end of the options:
  `git commit -m -- -i` is asked as `git commit --dry-run -m -- -i`.
  The question is also given an index of its own,
  a copy of yours in the repository scratch directory,
  so even a lost option could not write your index or hold the lock beside it;
  the branch reference is the repository's own,
  so the option's position is what keeps that,
  and a control over every generated command line watches `HEAD`,
  every reference,
  the index and the worktree.
  The question is asked where the commit itself runs:
  your `-C` chain moves the directory once,
  the `-C` tokens do not reach the question,
  and `--git-dir`,
  `--work-tree`,
  `--bare` and a `GIT_DIR` in your environment keep the meaning Git gives them there.
  Where Git's own answer is that it would run the command,
  nothing is refused:
  the commit goes on and the transaction makes it,
  and since the question committed nothing,
  nothing is made twice.
  Nothing is staged,
  no reference moves and the commit service is not reached,
  and a commit that is fine costs one comparison of the parsed options and no process.
  When real Git gives no answer at all,
  the refusal is one sentence that names the form and says which way the question failed:
  a Git that could not be started,
  a Git that showed no sign of work for the bound of that step and was ended,
  or a Git that ended without an exit status.
- A policy finding at error severity,
  an empty message or a failing signer.
  A named path in conflict is no longer one of these:
  it is committed with the markers it holds and a warning that names it (owner,
  2026-11-03:
  "Committing a conflicted path is fine.
  Warn and commit anyway,
  even if conflict markers will be committed.").
  A plain `git commit` with no paths while files are still unmerged finishes the merge the same way,
  with the markers in those files and the same warning for each (owner,
  2026-11-03:
  "Warn and finish the merge (Recommended)");
  Git's "Committing is not possible because you have unmerged files" no longer ends it.
  `git commit -a` over unmerged files commits their markers and warns for each file in the same words,
  when the repository's commit-only policy is off:
  with it on,
  `-a` is refused before anything is committed (`commit-only/all-flag`).

### Output and exit status

Policy events of a wrapped command are JSON lines on standard error,
one object per line,
with `schemaVersion` 1.
Real Git keeps the normal standard streams.

- When real Git does not run:
   `0` means clean or warnings only,
   `1` means final error findings,
   and `2` means a usage,
  configuration,
   commit or engine failure.
- When real Git runs,
   its exit status is preserved.
  A typed `git worktree remove` that leaves something of the folder behind is the exception:
  it ends with `2`,
  also where Git ended with `0`,
  as [Folders without the write bit, and what cannot be deleted](#folders-without-the-write-bit-and-what-cannot-be-deleted) says.
  A landed commit that a post-commit policy then blocks exits `2` and stays local:
  it stays local past later commits of the same branch,
   because the automatic push of that branch stops before it and
   every command says which commit holds the branch back and which check refused it.

A command whose real Git could not be started keeps that status and the wrapper's own words
even when nothing reads its standard error:
the wrapper puts back the action it had for `SIGPIPE` after a failed replacement of its process,
so a write to a pipe nobody reads answers `EPIPE` instead of ending the command by the signal.

The wrapper's own diagnostic lines on standard error (`[debug]` lines under `MONOCHROMATIC_VERBOSE=true`,
and `[warn]` lines unless `MONOCHROMATIC_WARN=false`) often carry Git's words,
which can name a remote.
The userinfo of any URL in such a line,
every path segment of 20 characters or more or carrying a percent encoding or another punctuation mark,
and every query and fragment value are replaced by `<credentials>`,
and every control character by a space.
Those lines are written by a thread of their own,
so a reader that stopped draining costs the command no wait.
A process whose process limit refuses that thread says which limit refused it and writes every line on the thread that says it from then on,
so a command that fails at its process limit still says why (issue 6476).

## Configuration

The wrapper reads `monochromatic-git-policy-cli.config.jsonc` at the repository top level.
The file is JSON with comments,
at most 1 MiB,
and it is data:
it never names code to run.
Without the file,
the defaults apply.
The former TypeScript wrapper read `cli-git.config.mjs` and `cli-git.config.ts`;
those files are never executed or read.
With no JSONC file beside them,
they are a configuration failure that asks for the translation.
Beside a JSONC file,
`git monochromatic-git-policy-cli check` reports a `legacy-config-ignored` configuration warning that names the file,
and every other command and `fix` stay silent about it;
either way those files are ignored.
The keys `plugins` and `trust` are refused.

```jsonc
// monochromatic-git-policy-cli.config.jsonc
{
  "policies": {
    // A severity alone: "off", "warn" or "error".
    "final-newline": "error",
    // A severity with options.
    "markdown/autofix": [
      "warn",
      { "rules": ["lfs-image-url", "semantic-line-breaks"], "exclude": ["package/ssg/"] }
    ],
    "name-description": "error",
    "forced-push": "error",
    "worktree-place": ["error", { "place": ".claude/worktrees" }],
    "mono/forbidden-root-context": "error",
    "mono/dependent-version-bump": "error",
    "mono/catalog-specifiers": "error",
    "security/forbidden-strings": ["error", { "builtinRules": true, "rulesFile": ["forbidden-strings.append.txt", { "path": "forbidden-strings.append.local.txt", "optional": true }] }]
  }
}
```

An unknown key,
a wrong type or an unknown policy id is a configuration failure that exits `2` before any policy runs.

### Policies

The wrapper ships these policies and no others.
The first five and `shallow-fetch` run at their default severity without being listed.
The remaining policies run only where the file lists them.
Listing one with a severity is the only way to turn it on,
and a configuration that does not name a policy behaves exactly as it did before the policy shipped.

- `require-root`:
   default `error`.
- `linked-worktree-only`:
   default `error`.
- `branch-worktree-only`:
   default `error`.
  A new branch belongs in its own linked worktree,
   through `git worktree add -b`.
  Branch creation in the current checkout is refused,
   through `git branch`,
   `git checkout -b`,
   `git switch -c` and Git's guess of one remote branch.
  A plain `git branch <name> <start-point>` is allowed when no branch,
   tag or remote-tracking branch reaches `<start-point>`:
   that command starts no work in a checkout and only keeps a commit a worktree removal would otherwise strand.
  A start point that a branch,
   tag or remote-tracking branch already reaches stays refused,
   and so does any spelling of the force option (`-f`,
   `--force`,
   their prefixes and clusters,
   and `--no-force`,
   including a later one).
  A branch name that already exists is refused by the policy for a forced or other refused form,
   and by Git's own refusal for a plain creation.
- `add-explicit`:
   default `error`.
  A `git add` must name the paths it stages.
  Bulk flags (`-A`,
  `--all`,
  `-u`,
  `--update`) are refused from the arguments alone,
  and a positional pathspec is refused when Git finds it selects every path of the repository or of
   the directory the command runs in,
   unless the spelling names a character of a name (see `SPEC.md`,
  "Bulk staging").
- `final-newline`:
   default `warn`.
  Text files end with exactly one line feed.
  A file whose Git `text` attribute is unset (`-text`,
  which `the_fixtures_and_controls_a_test_of_the_built_program_uses` includes) keeps its exact bytes,
  so a package declares its exact-byte inputs,
  such as fuzz seeds,
  with `seed/** -text` in its own `.gitattributes`.
  The attribute is read from the commit or index being checked,
  never from the worktree.
  Files below `dist/final/node/` or `bundle/node/` are also exempt,
  as generated output.
  A commit that may correct the file corrects its ending itself.
  A direct check reads worktree bytes a commit takes,
  so its hint names that commit's correction and the `fix` command.
  An `add` names the `fix` command and the `git add` staging after it,
  because an `add` at `error` severity stages nothing
  and an index keeps the bytes it already holds.
  A landed commit and a pushed tree name the edit and the commit after it,
  because a commit already records those bytes.
- `name-description`:
   default `error`,
   no options.
  Refuses a new branch or worktree name that the oxlint rule `no-low-information-symbol-description`
   (`package/oxlint-plugin/no-restricted-syntax`) refuses,
   with that rule's test for a repeated word left out.
  The owner settled it as a wrapper policy and nothing else,
   and as an error where a repository lists it
   (issue 574;
   `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Issue 574:
   the name check is a wrapper policy and nothing else",
  "Issue 574:
   the name policy is an error where a repository lists it",
  "Issue 574:
   the owner pointed at the repository's own lint rule where the session asked for a source of words",
  and "Issue 574:
   the name policy judges a name by its structure,
   with the repetition test left out").
  A name is judged by its structure,
   never by matching a piece of it against a word,
   so there is no word list,
   no allowlist and no rule for stamps.
  The names it judges are the ones a command creates:
   the branch `git branch`,
   `git checkout -b`,
   `-B` and `--orphan`,
   and `git switch -c`,
   `-C` and `--orphan` make,
   the branch and the path's last part of `git worktree add`,
   and the new path's last part of `git worktree move`.
  A command that only reads a name is forwarded unchanged,
   and a name Git copies from a remote branch (`git switch <name>` where one remote has it) is left alone,
   because that name already exists.
  The thresholds are the rule's own,
   tried in the rule's order:
   three words,
   three different words,
   no name written all in capitals,
   no bare camel-case identifier,
   a namespace tail of three words,
   no opening `no` or `not` without a specificity mark,
   and no three-word phrase that carries no such mark and does not end in `ed` or `ing`.
  A specificity mark is a capital letter,
   a digit,
   a dot,
   an underscore,
   or a word of four or more characters with no vowel.
  `main` and `changeset-release/main` are exempt by name.
  What it gives up is the name it cannot read through:
   an abbreviation nobody can expand passes when the name around it is long enough,
   which the owner's answer accepts.
  The finding code is `non-descriptive-name`,
   and its one sentence names the name,
   says in plain words which test refused it,
   and shows a name that passes.
  `--no-enforce-name-description` skips the check for one invocation.
  The owner's answer chose `error` for this repository,
   and `SPEC.md` says why the line lands with a release rather than with the policy:
   a wrapper refuses a configuration that names a policy it does not ship,
   so this repository's `monochromatic-git-policy-cli.config.jsonc` lists
   `"name-description": "error"` in the release that ships the policy.
- `worktree-place`:
   default `error`,
   options `place` (a folder relative to the main checkout's top level and inside the repository,
   default `.claude/worktrees`).
  Refuses at `pre-forward` a `git worktree add` or `git worktree move` through the wrapper whose destination is outside `place`,
   whatever the add's form and whether or not `--no-worktree-copy` is given,
   and refuses a destination the wrapper cannot read with the reason.
  It also refuses an add typed inside a linked worktree whose destination lies inside that linked worktree,
   naming where worktrees belong and the accepted command,
   with `--no-enforce-worktree-place` as the escape.
  A repository that does not list the policy refuses nothing.
  The refusal names the refused destination,
   the place and its setting,
   and the command as it would be accepted,
   and `--no-enforce-worktree-place` directly after `add` or `move` skips the check for one command.
  It does not reach `/usr/bin/git`,
   an add behind a `!` alias,
   an add from a bare repository,
   or `git worktree repair`.
  Existing worktrees outside the place are left where they are,
   and `git monochromatic-git-policy-cli doctor` names each of them in a section of its own without changing its exit status.
  Issue 6313;
   `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
   "The shape of the worktree rule (issue 6313)".
- `forced-push`:
   default `error`,
   no options.
  Refuses at `pre-forward` a push that asks Git to force `main` on a remote,
   in the repository that lists the policy,
   and `--no-enforce-forced-push` skips the check for one command.
  The rule does not look at deletions.
  The finding code is `forces-main`,
   and its one sentence names `refs/heads/main`,
   says nothing was pushed,
   and names the ways forward:
   push without force,
   push to another branch,
   and pass the opt-out.
  What counts as forcing:
   any option that enables force (`-f`,
   `--force`,
   their prefixes and clusters),
   `--force-with-lease` with or without a value (also when `--force-if-includes` stands beside it),
   a refspec with a leading `+` and a non-empty source,
   `--mirror` or a true `remote.<name>.mirror` for the remote the push sends to,
   and a bare push whose configured `remote.<name>.push` carries a leading `+` and a non-empty source.
   For a bare push that names no remote,
   that remote is resolved from `branch.<name>.pushRemote`,
   `remote.pushDefault`,
   `branch.<name>.remote` and finally `origin`.
  `--force-if-includes` alone is not a force spelling,
   and `--no-force` after a force option cancels it.
  A push already up to date still counts when the command asks to force `main`.
  A push with no force spelling returns before any Git start,
   and a bare push reads the configuration in process rather than starting Git;
   a count of Git starts shows the same process count with the policy on as with it off.
  The push's destination refs come from the manual-push dry-run probe
   (`src/pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send`),
   so a bare push under every `push.default` value,
   `remote.<name>.push`,
   `branch.main.merge` and a branch whose upstream is `main` are judged by the refs Git itself resolves,
   and a prefixed or aliased push is judged by the command Git will run.
  Where the wrapper cannot tell (the probe fails for a reason other than Git's own refusal,
   the repository location or configuration cannot be read),
   rule `BKU` lets the push run unchanged and prints one notice naming the reason;
   when Git itself refuses the dry run,
   the wrapper adds nothing and the real push prints Git's refusal.
  Only `refs/heads/main` is protected:
   `maintenance`,
   `fix/main` and `refs/tags/main` pass,
   a plain push of `main` passes,
   a forced push of another branch while `main` is checked out passes,
   and `--tags` passes with or without force.
  The policy does not reach `/usr/bin/git` or the commit service's own push;
   it is off unless a repository lists it (issue 7009,
   `doc/decision/the-git-wrapper-refuses-a-forced-push-to-main.md`).
- `shallow-fetch`:
   default `error`,
   no options,
   and on without being listed.
  In a repository that is not shallow and has a linked worktree,
   refuses at `pre-forward` a `git fetch` or `git pull` with `--depth`,
   `--shallow-since`,
   `--shallow-exclude`,
   `--deepen` or `--update-shallow`,
   attached or separate,
   shortened as far as Git takes it (`--dep=1`),
   also through an alias.
  Such a fetch writes `shallow` into the Git directory all worktrees share,
   which cuts the history for every one of them.
  Leave the option out,
   or fetch in a clone or a scratch repository;
   `--no-enforce-shallow-fetch` directly after `fetch` or `pull` lets one command through.
  A repository that is shallow already (a CI runner) passes,
   as do one without linked worktrees,
   `--unshallow`,
   and an option its `--no-` form takes back.
  Git 2.56.1 has no setting that asks a fetch for a depth.
  The finding code is `cuts-shared-history`.
  It does not reach `/usr/bin/git` or `git fetch-pack`.
  While a repository is shallow the commit service starts no maintenance there,
   logs that once,
   and every refusal of the object reader names `.git/shallow` and `git fetch --unshallow`
   (issue 7298).
- `markdown/autofix`:
   default `warn`.
  Runs the linked `monochromatic-lint` fix engine in-process on a guarded thread
  over the changed files a commit contains,
  and on direct check and direct fix.
  Options:
   `rules` (`lfs-image-url` and `semantic-line-breaks`) and `exclude` (gitignore-style patterns).
  `lfs-image-url` rewrites image links to LFS-tracked files in Markdown and MDX.
  `semantic-line-breaks` sets the line breaks Markdown and rustdoc comments miss:
   it rewrites `.md` and `.mdx` files and the doc comments of `.rs` files
   (`///`,
   `//!`,
   `/** */` and `/*! */`),
   leaves ordinary comments,
   code and fenced listings alone,
   and leaves a finding non-blocking at the policy's default `warn` severity.
  The text of the commit therefore differs from the text typed where a line was missing a break.
  A commit whose selection is read-only (`-p`,
  `-i`,
  `--include`) records the bytes as they are and reports the finding instead.
  At `error` severity such a commit is refused,
  because it can neither change the bytes nor pass over the finding:
  correct the file and stage it again,
  or add `--no-enforce-markdown/autofix`.
  After the commit lands,
  each corrected file's working copy changes with the committed bytes
  while it still holds the bytes the correction was made from;
  the replacement keeps the file's extended attributes,
  access control list,
  owner,
  group and every mode bit,
  including the set-user-id,
  set-group-id and sticky bits,
  is exchanged with the copy in one step,
  and is kept only when what came out is still the file that was checked,
  so an edit saved before or during the replacement stays in the working copy;
  when an attribute the account may not set or a filesystem without the exchange stops it,
  the copy stays as the person left it and the commit reports it as kept;
  a write through a descriptor the editor opened before the exchange that arrives after the displaced
  file was read and before its temporary name was removed is lost,
  the window every atomic replacement has;
  a partly staged file with an unstaged edit keeps that edit in its working copy,
  and the commit takes the corrected staged bytes.
  A file the linter cannot check is committed as it was typed:
  it is not valid UTF-8,
  the linter fails or stops showing work,
  or `monochromatic-lint.config.jsonc` cannot be read or parsed.
  A pre-forward check (a commit or `git add`) prints one such line on standard error,
  naming the file and the reason,
  as an engine-failure event with code `policy-incomplete`;
  `check` and `fix` print the same event on standard output;
  the post-commit check does not print that line again.
  `--no-enforce-markdown/autofix` leaves the policy out for one command.
  A file is left out through the repository's `monochromatic-lint.config.jsonc`:
  an ignores-only block exempts its paths from every rule,
  and a block whose `rules` sets `markdown/semantic-line-breaks` to `off`
  exempts the paths its `files` and `ignores` select.
  The policy keeps a block that names `markdown/semantic-line-breaks`,
   keeps the ignores-only blocks,
   leaves the block's other rule settings out,
   and uses `warn` in place of `error`.
  When the configuration names no block for that rule,
  the rule runs on every Markdown and MDX file and every rustdoc comment outside the global ignores.
  For example,
  this `monochromatic-lint.config.jsonc` leaves one file out:

  ```jsonc
  // monochromatic-lint.config.jsonc
  [
    {
      "files": ["path/to/file.md"],
      "rules": { "markdown/semantic-line-breaks": { "severity": "off" } }
    }
  ]
  ```
- `mono/forbidden-root-context`:
   default `error`.
  No `CONTEXT.md` at the repository top level enters a commit.
- `mono/dependent-version-bump`:
   default `error`.
  Packages that depend on a package with a bumped version follow the bump.
  A wrapped `git commit` of a hand-raised manifest carries its dependents' patch bumps in the same commit,
   through the whole chain of dependents,
   and brings their worktree copies to the committed bytes
   while those copies still match `HEAD`.
  A dependent whose worktree or index copy holds something else is left out of the commit and named on standard error,
   with the reason and both remedies,
   so the commit lands with the rest and nothing is overwritten.
  A publish set the commit cannot read,
   or a dependent whose version cannot be bumped automatically,
   is named the same way;
   a commit never fails over the ripple.
  A real index the commit could not list is named the same way,
   once for each dependent whose copies that listing would have proved,
   so a failed lookup never reads as an index that holds nothing.
  A package whose manifest is absent from the first parent is never raised as a dependent.
  When the candidate is a merge's result and every version rise matches a merge side parent's copy,
   the merge only brought those releases,
   so nothing is raised for them.
  `git monochromatic-git-policy-cli check` and
   `git monochromatic-git-policy-cli fix` report the same ripple for the worktree.
- `mono/catalog-specifiers`:
   default `error`,
   no options.
  Every dependency in a tracked `package.json` is `catalog:`,
   `catalog:<name>` or exactly `workspace:*`
   (`peerDependencies` take `*`,
   `catalog:` or `catalog:<name>`).
  The rule belongs to the `monochromatic-catalog-specifier` crate,
   whose README is its contract;
   the policy hands it each candidate `package.json`'s bytes,
   never the worktree's,
   and reports its findings.
  A tracked `package.json5`,
   `package.yaml` or `package.yml` is a finding too,
   reported by name without reading it.
  The policy checks syntax only:
   it looks up no catalog entry and does not read `pnpm-workspace.yaml`.
  It runs when a commit is made,
   when `git add` stages,
   after a landed commit,
   before a push,
   and for `check`;
   it proposes no correction,
   so `fix` skips it.
  The finding codes are `unsupported-manifest-format`,
   `invalid-manifest`,
   `malformed-section`,
   `duplicate-key`,
   `non-string-specifier` and `disallowed-specifier`.
  A `warn` lets a literal version into the commit,
   so it earns the unsafe-`warn` notice.
  This repository's `monochromatic-git-policy-cli.config.jsonc` does not list it yet,
   so the policy is off here.
- `security/forbidden-strings`:
   default `error`.
  Scans candidate bytes and path names with the linked scanner.
  Options:
   `builtinRules` (boolean,
   load the scanner's built-in baseline) and `rulesFile` (a rules file path relative to the repository top level,
  or an array of them).
  The rules files are `rulesFile`,
   else the environment variable `FORBIDDEN_STRINGS_RULES`,
  else `forbidden-strings.local.txt` in the repository top level,
   which may be absent.
  This repository's `monochromatic-git-policy-cli.config.jsonc` names both repository appendixes directly,
   so the wrapper finds them without `FORBIDDEN_STRINGS_RULES`.
  A file named by `rulesFile` or by the variable must exist,
  unless it is marked optional.
  Several files are read in order and scanned as one rule set,
  and every one of them is left out of the scan,
  as the single rules file always was.

The `rulesFile` option takes either form:

```jsonc
// One required file, the form that existed before lists.
{ "rulesFile": "forbidden-strings.append.txt" }
// Several files; a string is a required file, an object may mark one optional.
{ "rulesFile": [
  "forbidden-strings.append.txt",
  { "path": "forbidden-strings.append.local.txt", "optional": true }
] }
```

An optional file that is absent is skipped and recorded in the debug log.
A configured string is one path exactly as written,
so a comma or a `?` in it needs no care;
an array never needs the variable's list syntax.
An empty array,
an element that is neither a string nor an object with `path`,
an object key other than `path` and `optional`,
and a path named twice are configuration failures.
Every path is checked the same way:
relative to the repository top level,
no `..`,
no backslash.
`FORBIDDEN_STRINGS_RULES` uses the scanner's comma-separated list (see `package/forbidden-strings/cli/README.md`,
"Rules list"),
where a trailing `?` marks an optional entry;
a value that is not valid UTF-8 is one required path.
Because the variable's entries are resolved against the repository top level too,
the same `{{config_root}}`-anchored value serves the scanner and monochromatic-git-policy-cli.
An invalid variable fails the policy only when a candidate is scanned,
like a missing file.
The new-worktree copy takes every configured file that Git ignores and the main checkout has.

#### Content already in history is not scanned again

`security/forbidden-strings` reads the bytes of a candidate
only when no parent commit's tree already holds that exact blob.
A pure rename,
a copy of an existing file,
and a merge that brings a file only one parent has therefore pass,
because a blob's object name is the hash of its bytes and the bytes are already in history.
What counts as a parent depends on the command:

- `git add`,
  and a commit being made:
  the commit the new commit is based on (the recorded base,
  else `HEAD`).
- The post-commit pass over a landed commit:
  every parent of that commit.
- The pre-push pass:
  every parent of a pushed commit that is not itself being pushed,
   so a parent that is part of the push vouches for nothing.
   A push that includes a tip with no known published history skips nothing.
- `git monochromatic-git-policy-cli check`,
  a root commit and an unborn branch have no parent tree,
  so everything is scanned.

The comparison is by exact blob object name per path,
never by path name or by similarity,
so one changed byte makes the file new and it is scanned in full.
The pathname of a skipped file is still scanned,
because a rename gives the content a new name.
A file that a fix corrected during the same invocation is never skipped,
because its bytes are no longer its object's.
If the parent trees cannot be listed,
every candidate is scanned in full and a warning says why.

Each skipped file is recorded on standard error as a debug line when `MONOCHROMATIC_VERBOSE=true`:
the masked pathname,
the blob's object name,
and the commit whose tree holds it.

Tradeoffs.
Content that reached a parent through an earlier bypass,
or that sits at a path the scanner never reads
(the rules file and the scanner's own rule sources),
stays unscanned wherever it is copied or moved to afterwards.
That is also what lets the scanner's own package move to a new directory.
A rule added to the scanner after a file entered history is applied to that file again only when its bytes change.

A `warn` setting reports findings without blocking.
A policy whose protection `warn` would remove produces a configuration warning event when the file sets it to `warn`.

### Discarded copies

- `discardedCopies.maxAgeDays`:
   positive integer,
   default `30`.
  Saves older than this many days are removed when a new save is made.
- `discardedCopies.maxSize`:
   a number of bytes above zero or a string such as `"256m"`
   (`k`,
  `m` and `g`,
  powers of 1024,
  as Git's integer settings),
   default `"1g"`.
  While the folder holds more than this,
  the oldest saves are removed.

Neither limit reaches a save younger than 24 hours.
Zero,
a negative or fractional number,
and text that is not a size are configuration failures that name the key.
See "Discarding commands" for the pass.

### Delivered owed index records

- `keepOrphanedOwedIndexRecords`:
   boolean,
   default `false`.
  It decides what the commit service does with an owed index record whose named index file is gone.
  With `false`,
   the service settles a record once the branch it names holds the commit its landing made,
  and says so in its log with the batch,
  the branch,
  the landed commit,
  the index the record owed and the record's file.
  With `true`,
   the record stays where it is and `git monochromatic-git-policy-cli doctor` goes on naming it.

The sweep keeps a record while the index file it names still stands,
while the branch does not hold its landing,
while the branch cannot be read,
or while the place the index file names may still come back (a drive that is not mounted).
The service reads the top-level configuration of the worktree whose Git directory holds the record.
If the configuration cannot be loaded,
the service settles nothing.
For a linked worktree,
set the key in the linked checkout itself.
The service verifies the link in each direction before reading the setting.
It keeps records with mismatched batch names,
unreadable index paths or dangling links.
Only the named local branch and its actual history count.
A tag or a local replacement object cannot supply a missing landing.
The owner decided the behavior on 2026-12-11 (issue 6657).
`SPEC.md`,
"Delivered owed index records",
states the record's four standings and the delete guard the key is the opt-out for.

### Built files

`builtFiles` is an array of objects,
each naming a gitignore-syntax pattern of built files,
relative to the repository top level,
and the task that builds them.
It is absent by default,
and without it a merge conflict changes nothing.

```jsonc
// monochromatic-git-policy-cli.config.jsonc
{
  "builtFiles": [
    { "pattern": "package/claude-code-plugin/bash-output-filter/bundle/**", "task": "//package/claude-code-plugin/bash-output-filter:build" }
  ]
}
```

When a merge conflicts and every conflicted path matches an entry,
and only entries whose patterns match a conflicted path are run,
the wrapper checks out the merge tree in its private scratch folder,
runs each matched target there with `pants --no-pantsd export-codegen <target>` ,
and takes what the task built into the merge tree.
The checkout runs in four private-index `git checkout-index` workers,
and the dependency copy leaves out the checkout's `node_modules/.cache` and `node_modules/.monochromatic` folders.
A snapshot records each file's length,
mode and timestamps instead of hashing every byte,
and a task starts only after the wall clock has passed the newest recorded stamp by the measured margin,
so a same-size rewrite outside the pattern is still a change.
The main checkout is untouched until the merge lands.
A task's process tree is stopped at 120 seconds,
4 GiB of resident memory and 64 processes.
The line on standard error names the conflicted built files,
the task the merge runs and that the merge conflicts only on those built files.
After the task ends another line names the files it built and how long it took.
The same line and rebuild happen when a later git command tries a parked merge again and only built files are left in conflict;
that command starts the build without the person asking for it then,
and the line says which files are being built and why.
A task that fails,
runs past a bound,
writes a file outside its pattern,
deletes a built file,
leaves a conflicted built file unwritten,
or cannot run because the folder cannot be made makes the merge a real conflict,
and the message says why.
The separate folder is removed when the attempt ends,
with a finished folder's tree removed side by side.
An empty pattern or task,
a negated pattern,
a repeated pattern,
and an unknown key are configuration failures.
`SPEC.md`,
"Built files configuration",
states the validation and the bounds' measurements.

### Concurrency

- `hooks.concurrentCommits`:
   boolean.
  Inert:
  it tuned the hook lock,
  and the wrapper runs no external hook,
  so there is no lock.
  Older files that set it still load;
  the value is checked and ignored,
  and `git monochromatic-git-policy-cli doctor` says so.
- `indexLock.unprovenOwnerTimeoutMs`:
   non-negative integer,
   default `1000`.
  Inert:
  it was how long the wrapper backed off for an `index.lock` whose owner is dead or unproven,
   and nothing reads it now (the commit service waits for a foreign lock until `LANDING_LOCK_CEILING`,
  proven alive or not).
  Older files that set it still load;
  the value is checked and ignored,
   and `git monochromatic-git-policy-cli doctor` names the key and asks for it to be removed.
- `landing.reserveAfterLostRaces`:
   positive integer,
   default `1`.
  Inert:
  it was how many lost landing races passed before a commit asked for the landing reservation,
   and nothing reads it now (the commit service lands in arrival order).
  Older files that set it still load;
  the value is checked and ignored,
   and `git monochromatic-git-policy-cli doctor` names the key and asks for it to be removed.

Concurrent commits cannot be turned off.

### Waiting and time limits

Nothing the wrapper waits for waits for ever (owner,
2026-11-03:
"nothing should ever wait forever or indefinitely"),
and the wrapper never waits without saying so.
A wait with no bound of the wrapper's own is a scratch `git commit` the kernel has taken:
once the ceiling's `SIGKILL` reaches a process in uninterruptible sleep it cannot act on it,
and the commit waits until the kernel releases the step,
saying so once and again while that wait lasts
(owner,
2026-11-10,
"Keep waiting and say so").
Every bound is in `src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs` with its measurement,
and the list of every wait is `doc/planning/cli-git-no-unbounded-waits.md`.
A process that works is waited for until its ceiling;
a quiet window ends a wait for quiet,
a ceiling ends a wait for length,
and the one step that is never ended is a write in place that is not safe to run twice.
A Git step the wrapper starts keeps a ceiling of its class (reads 120 seconds,
bulk steps 10 minutes) exactly when it can run twice:
the owner's criterion,
decided by cutting each step at every mutating system call,
running it again and comparing the end state
(`doc/planning/cli-git-no-unbounded-waits.md`,
"The cut experiment").
The branch write (`git update-ref`),
`git merge`,
`git reset --hard`,
`git checkout`,
`git switch`,
`git stash store` and `git read-tree -m` came out different and are never ended
(the owner,
2026-11-04:
"Never cut a branch write (Recommended)",
whose option read "Steps that can safely run twice keep their ceilings;
the branch write is never ended.
Your command still returns at its bound with "result not yet known" and the `git log -1`
and side-ref hint.
Con:
a truly hung write keeps the service busy,
and later commits fail at their own 20-minute ceiling with an error naming it.").
A command that started such a step stops waiting at the step's class bound plus 7 seconds (`SHORT_EXTRA_WAIT`;
the owner's
"Class ceiling + 7 s (Recommended)" and "7 s (Recommended)") and exits non-zero saying the result is not known,
naming the step and what to check;
the step is left running,
with its output in files that outlive the command.
Only the exact forms the cut experiment ran (the table in `doc/planning/cli-git-no-unbounded-waits.md`) keep a ceiling;
any other form of a writing step has none.
No `git update-ref` keeps one (a reflog another Git creates between a check and the write would be appended to twice),
and `git fast-import` has none.
The commit service's landing thread waits for it,
and a commit that waits behind it is told what the service is stuck in after a
minute (`NEVER_ENDED_STEP_SLOW_AFTER`) and is withdrawn at its own `ANSWER_CEILING` with an error that names the write and the way out
(`journalctl`,
and the command that stops the service when no program uses the repository).
A commit whose own batch is inside a write is told sooner,
because its commit may be on the branch already:
the service sends one line,
`this commit is inside a write of the commit service`,
as soon as the write starts
(the owner chose this on 2026-11-04,
"Short extra wait").
That line is a normal part of a landing that outlasts a beat and not a failure:
the command goes on waiting and then says whether the commit was made.
The commit inside the stuck write waits 7 seconds
past its `ANSWER_CEILING` and then reports that it is not known whether it was made,
with `git log -1`,
`git status` and the write named;
the commit lands when the write returns.
A lock holder is waited for until `LANDING_LOCK_CEILING` (1 minute),
where a commit that meets a used lock is held and not withdrawn,
the commit service's answer until `ANSWER_CEILING` (20 minutes),
a start until `START_CEILING` (60 seconds),
the service's hold for a forwarded `git add` until `SERVICE_HOLD_CEILING`
(10 minutes),
and a push whose connection is open and silent until `CONNECTED_PUSH_QUIET_WINDOW` (150 seconds,
then the service's retry plan keeps it).
At the other bounds on the commit path the request is withdrawn,
the commit is kept on a side ref,
and the command exits non-zero naming the blocker.
A service that goes silent for five seconds is asked again.
Where no inotify watch can be set,
the waits poll every 50 ms. These were chosen by the owner's answers of 2026-11-03 and the
coordinator's reading under the delegation,
and are open to the owner's veto.
The environment variables below set the limits and the pace of the notices,
each a positive whole number of seconds;
a zero,
negative,
fractional or non-numeric value is ignored.

- `CLI_GIT_CHILD_WAIT_SECONDS`,
   default `60` for a quick query step and `300` for a bulk step.
  How long one Git process that the wrapper starts for itself may show no sign of work before it is ended.
  A step that is slow and works (bytes moved,
  processor time,
  a task running or waiting for the disk) is never ended
  for being slow,
  however long it runs.
  The two defaults are not measured:
  they were wall-clock limits,
  no log held a quiet gap,
  and the timing records now keep the
   longest quiet gap of every step (`longestQuietMs` and `quietMs` in `monochromatic-git-policy-cli-commit-timing.jsonl`) so a measured
   number can replace them.
  A quick query step only reads refs,
  commits and trees (`rev-parse`,
  `rev-list`,
  `ls-tree`,
  `cat-file`,
  `diff-tree`,
   `merge-base`,
  `write-tree`,
  `update-ref` and the like).
  A bulk step is every other step:
   it moves bytes (`pack-objects`,
  `index-pack`,
  `add`,
  `maintenance run`),
   or compares the index with the worktree (`reset`,
  `update-index`,
  `ls-files`,
  `diff`),
   or is not known to be a query.
  The object reader (`git cat-file --batch`) is a bulk step too,
  because one request can name a large blob.
  Setting the variable gives every class the same window.
  A step that is safe to run twice and shows no sign of work for the window is ended and run once more;
   if it is quiet again,
  the command reports which step,
  its class,
  the window and how to go on.
  A step that cannot be run twice (a branch write above all) is announced and has no ceiling:
  the commit service waits for it,
  and any other command stops waiting for it at its bound plus 7 seconds and says the result is not known.
  No hook of yours runs below a step the wrapper starts,
  and the stop never reaches a process beside the step.
- The tools and checks that are not Git end on the same rule,
  with windows that are not measured:
   a package-manager tool of the worktree repair after 600 seconds with no sign of work (with its whole process group),
   the Markdown linter after 60 seconds in which its thread shows none,
   and the standards-review call after 10 seconds of silence on its connection (30 seconds for the script's default).
  Each also has a ceiling on its whole run,
  whatever it shows (owner,
  2026-11-04:
  "Silence plus a ceiling (Recommended)",
  which read "Keep ending on silence,
  and add a generous overall ceiling per tool,
  measured from real runs,
  after which it's ended with an error naming the tool.
  Con:
  an extremely slow but working run on a huge repository can hit the ceiling."):
   18 minutes for one repair tool (`REPAIR_TOOL_CEILING`,
  ended with its whole process group,
  and the line names the tool,
  what it was doing and the command to run by hand),
  4 minutes for the Markdown check of one file (`LINT_CEILING`,
  abandoned as a quiet one is),
  1 minute for the standards-review call (`REVIEW_CALL_CEILING`) and 2 minutes for the service's wait for the
   whole review of a commit
   (`REVIEW_CEILING`,
  with `SHADOW_REVIEW_SHA=<commit>` naming that commit so the service reviews it again).
  Each ceiling is the smallest whole number of minutes that is at least five times the longest run measured on this host
   (`src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs` has the figures and the method).
  The ceilings are not variables you can set.
- `CLI_GIT_WAIT_NOTICE_SECONDS`,
   default `10`.
  How often a waiting command repeats its notice (see "What a waiting command prints"),
   and how often the commit service repeats the line that names the holder of a foreign `index.lock`.
- `CLI_GIT_PUSH_DEADLINE_SECONDS`,
   default `30`.
  How long the push after a landed commit may show no sign of work and hold no open connection (the stall window)
   before it is stopped.
  The 30 seconds has no measurement or owner decision behind it (the audit keeps it as an open question).
  The push and every process it started are watched:
  one that moves bytes (on its pipes and files,
  and on its connected TCP sockets),
  uses processor time,
  or has a task able to run or waiting for the disk (an `fsync` on a slow volume) is working
   and is not stopped here,
  however slow;
  one that does none of these is stopped after this many seconds.
  While a connection to the remote is open,
  neither the processor time nor the bytes of the process that holds it are work:
  measured on 2026-11-11,
  `git-remote-http` uses one tick every three seconds polling a server that never answers,
  and `git-lfs` writes fourteen bytes of its upload meter about every ten seconds while it waits,
  and counting either is why a 150 second window never ended a silent server (the audit's F8).
  What the holder really sends is on the connection,
  whose carried bytes count,
  and so does the work of every process that holds no connection,
  which is why a slow upload that keeps moving data is never stopped here.
  Silence across a client's own reconnections still reaches the window,
  because each new connection starts from nothing.
  A run whose connection to the remote is open (the push,
  the fetch that follows a refused push,
  and the Git LFS upload)
   is waiting for the remote and is ended when it shows no sign of work for `CONNECTED_PUSH_QUIET_WINDOW` (150 seconds,
   unmeasured),
   or when the connection carried fewer than `CLI_GIT_PUSH_MINIMUM_RATE_BYTES` in that window,
   which is what a server that keeps the connection alive with keepalive packets alone does
   (over a URL those bytes are the socket's,
  and over a path they are the pipe's);
  the service's retry plan keeps the push and tries it again.
  A connection that carries a byte now and then therefore no longer holds a push for ever,
  and the stop says how many bytes it carried,
  because "nothing moved" would not be true there.
  The owner's answer of 2026-11-03,
  "Bound it,
  keep retrying (Recommended)",
  replaced "Wait while connected (Recommended)".
  The wrapper says so once,
  in a line that starts with `monochromatic-git-policy-cli: git push is waiting for the server`
   (`git fetch` or `git-lfs push` for those runs),
  and waits until the remote answers or the connection closes,
   or until the connection stays open with nothing moving for that window,
  when the run is stopped as a stall.
  A stop names the server as its host and port,
  which the run reads from its destination only when a stop needs it:
  a destination written as a URL answers with its own host,
  and a remote name with one bounded `git remote get-url --push` query,
  so a push that lands pays nothing for the name.
  "Connected" means that a process of the run holds a TCP socket in state `ESTABLISHED`,
  read from the kernel.
  A connection that dies without a reset is noticed only when TCP gives up;
  the wrapper sets no time for it.
  The wrapper adds no low-speed abort of its own to any run (it used to set `GIT_HTTP_LOW_SPEED_LIMIT=1000` and
   `GIT_HTTP_LOW_SPEED_TIME=60`,
  which ended a silent check after 60 seconds):
  Git sets neither,
  and a limit and time you set
   in the environment or in `http.lowSpeedLimit` and `http.lowSpeedTime` still reach Git and still end the wait.
  A push to a local path has no connection to wait on and is stopped after this many seconds,
  as before.
  The name is kept from the time when this was a fixed deadline,
  so an existing setting now sets the stall window.
  Where the system cannot count bytes (no `/proc/<pid>/io`,
  as on macOS),
   it is a fixed deadline for the whole push,
  as before.
  The commit stays saved,
   the failure is reported,
   and `git push` can be run by hand.
  Git's own read-only queries before the push are ended by the same stall window when they show no sign of work;
   a query that works is never ended for being slow.
- `CLI_GIT_PUSH_MINIMUM_RATE_BYTES`,
   default `1024`.
  The least traffic the push's connection to the remote must carry in one window and still count as progress:
  the connected window (150 seconds) while a connection is open,
   which is about 7 bytes per second,
   and the stall window (30 seconds) for a remote that is a path,
   where the keepalive arrives on the pipe,
   which is about 34 bytes per second.
  Bytes below it are not progress,
  so a connection that only sends keepalive packets,
   or a server that drips its answer a byte at a time,
   is judged as a silent one and ended at the connected window rather than kept alive for ever.
  The window is the connected one and is not a setting;
  this number is,
  and a smaller one lets a slower line through
   (Git's own keepalive is at most five bytes per second,
   and the slowest line this default lets through moves 1024 bytes in the window).
  A zero,
  negative,
  fractional or non-numeric value is no setting at all,
  so a typo cannot remove the rule.
  See "The least traffic that counts as progress" in the SPEC for the measurement.
- A push whose commit service was killed is taken up by the next service at its start,
  not after the two minutes a claim lasts,
  once the killed service and the `git push` or LFS upload it started are proven gone.
  A claimant that cannot be judged (another PID namespace,
  an unreadable record,
  a claim an earlier release took) keeps the two minutes.
  A `git push` of a queued push that outlives its service is not doubled within those two minutes;
  after them the next service pushes as well,
  because nothing ends one that hangs.
  This is about pushes taken from the queue:
  a retry the service had planned can be started by the next service beside the old `git push`,
  which sends the same commit twice and does no harm.
  A service starts when a command needs one,
  so with no such command the push waits.
- `CLI_GIT_PUSH_RETRY_SECONDS`,
   default `10`.
  The pause before the commit service tries a stopped or failed auto-push again on its own.
  A failure that can pass is tried again,
  with the pause doubled each time up to 600 seconds,
   until the push lands;
  no new commit is needed,
  and the service's journal says each time that it will try again
   (cause,
  number of the try,
  pause).
  Being offline,
  a stall,
  an HTTP 5xx answer of the LFS server and a held lock can pass.
  The server's own protected-branch refusal passes the same way,
  for a fixed number of tries:
  GitHub answers one with `GH006: Protected branch update failed for <ref>`,
  and such a refusal cleared by itself three times in this repository,
  so a push answered with it is given five tries in all
   (a try a stall or an offline failure spent counts too),
  and with the default first pause the last of those tries comes two and a half minutes after the refusal.
  That is the owner's decision of 2026-11-11,
   "Make the wrapper auto retry on GH006";
  GitHub's words for a refused update are what make it that refusal
   (the code family alone also covers other refusals such as one of a deletion),
  since the reason beside it
   (`protected branch hook declined`) is where any server writes words of its own.
  A refusal that keeps coming back ends after that fifth try
   (an unsigned commit on a branch that requires signed commits is one) with a record that names what GitHub said,
  how many tries the service gave it and how long they covered,
  and both ways out.
   One of them is to change the commit or the rule and commit again;
  the other is to push by hand.
  One refusal of GitHub's is retried on that same uncounted schedule,
  which the decision of 2026-11-03 had kept out:
  a push GitHub could not check the Git LFS objects of is answered with
   `GH009: Git LFS object integrity could not be checked`,
  and the service tries it again with the pauses above until it lands or something moves the branch
   (owner decision,
  2026-11-29:
  "Keep trying").
  The cause is the server's own integrity check,
  which runs after the push's objects are uploaded,
  so no change here mends it;
  the retry record names it and says so.
  Its code is matched with its own words,
  as GitHub's protected-branch words are.
  Three failures stop the retry until the person's next commit
   (owner decision,
  2026-11-03:
  "Offline is retried,
  but auth and server hook declines stop until your next commit."):
   a reported conflict,
   a login the service does not have (Git's "Authentication failed",
  "terminal prompts disabled",
  an HTTP 401 or 403,
  or SSH's "Permission denied ("),
   and a hook on the server that declined the push (a `[remote rejected]` line whose reason ends in "hook declined",
  with neither of the codes above anywhere in the push's output).
  The failure record then starts with plain words that say which one it was,
  above Git's own words
   (for a decline,
  the message the server's hook printed),
  and for a decline it also says that a push by hand may succeed once the cause has cleared:
  a decline is the server's answer at that moment,
  never a promise about a later try.
  A rejection by the server whose reason is none of these is tried again,
  and the journal names its line.
  The service never asks anyone for a login.
  The Git and `git-lfs` children it starts (the push,
  the fetch of a reconcile,
  the LFS upload,
  upkeep,
  landing) run with `GIT_ASKPASS` set to the empty string and `GIT_TERMINAL_PROMPT=0`,
  because Git and `git-lfs` try `GIT_ASKPASS`,
  `core.askPass`
   and `SSH_ASKPASS` before they read `GIT_TERMINAL_PROMPT`,
  and the manager that starts the service can carry `SSH_ASKPASS=/usr/bin/ksshaskpass` and a display.
  A push whose credential helper gives no answer therefore fails at once with "terminal prompts disabled",
  which is the login failure above,
  and no desktop password dialog opens for nobody to answer.
  OpenSSH reads neither of those,
  so its own two variables name the standard program that answers nothing (`SSH_ASKPASS=false`)
   and send every question to it (`SSH_ASKPASS_REQUIRE=force`),
   which reaches the questions OpenSSH asks at a terminal as well,
  and a command typed at a terminal gets the same four variables as one whose process has no controlling terminal,
  because no command the wrapper runs or forwards asks a person for a credential.
  The value has to be a program OpenSSH can start:
  a value it cannot start makes the failing child kill the connection's `ProxyCommand`,
  so a connection that ended 0 without one ends 255 with it.
  The wrapper adds no words of its own where a question was asked,
  and that program still names no next step.
  A typed `clone`,
  `fetch`,
  `pull` or `push` whose remote ssh or HTTP(S) carries gets its next step or its retry from the wrapper's
  own process instead,
  which keeps Git as its child and prints one sentence after a refusal (see "What a typed network command says").
  A typed `ls-remote` or `remote update` gets that relay and retry only when its remote is HTTP(S);
  over ssh both keep the process replacement they had.
  A command neither ssh nor HTTP(S) carries names no next step and is still handed to Git as it always was.
  An SSH key whose passphrase no agent holds therefore fails at once,
  at a terminal or without one,
   while a key without a passphrase needs no agent at all,
   which a control against a throwaway `sshd` proves.
  A failed LFS upload's explanation says how to start an agent (`eval "$(ssh-agent)"`,
   or `eval (ssh-agent -c)` in fish,
   whose own syntax the Bourne form is not) and load the key with
   `ssh-add` (`ssh-add <key file>` for a key outside the default list),
   or to use a key without a passphrase;
  a command the wrapper forwards is replaced by real Git,
   so its reader has OpenSSH's own `Permission denied (publickey).` alone.
  An unknown host key fails at once as well,
   and the upload's explanation and the push's failure record say to connect once with plain `ssh <host>`
   or add the host key to `known_hosts`,
   then retry;
  the explanation names the host when the destination or the program's own words give one,
   since an LFS server may live on another host than the Git remote;
  a forwarded command shows OpenSSH's own `Host key verification failed.` alone.
  It is not one of the three stops (the project's answer of 2026-11-20,
   "Keep retrying"):
  the service keeps its usual retry schedule for it,
  and the record says that it pushes the branch by itself once this machine knows the key,
  so a person who connects once or adds the key needs no new commit to publish it.
  The evidence is in [the askpass troubleshooting note][askpass-dialog].
  The failure record the next command shows says that the service keeps trying,
  and goes when the push lands.
  The plan survives a restart of the service:
  it is kept on disk,
  one small file per branch,
  in the service instance's own journal (`push-retries`),
  and the service that starts next rebuilds it and tries again with no wrapper command.
  The record the next command shows is not the plan,
  since showing it removes it.
  A pause that was running when the service stopped starts again from the restart,
  and the try number is kept.
- There is no ceiling on a push,
  and no variable sets one:
   no total time ends a push that shows progress,
  and a push that holds an open connection is ended only by the connected window,
  which no variable changes.
  The report of a stopped push names the limit that was hit:
  `limit=stall`,
  or `limit=connected` when the connection to the remote was what was held open,
  the bytes the push moved and the seconds it ran.
  A stopped Git process is first asked to end with `SIGTERM`,
  which lets Git remove its own `.lock` files,
   and is killed only if it is still running after five seconds.
  A process that was killed,
  or that could not answer in time,
  can leave a lock file behind;
   once it is gone the wrapper judges the reference locks of the repository it worked in and removes only those whose holder
   is proven gone (the rules are in the push deadline entry of `SPEC.md`),
   so a later `git fetch` or `git commit` does not fail with "Unable to create ... File exists".
  A lock whose pid file names a process of the stopped tree is removed on the wrapper's own knowledge that it stopped that
   process,
  also inside a container,
  where the general proof is not available.
  A lock it cannot prove stale,
  such as an empty lock without a pid file,
  is left,
  because a live Git of another program holds exactly such a lock for as long as its transaction lasts;
  the wrapper says what it found and prints the command that clears it.
  The same stop applies to a Git step that shows no sign of work for `CLI_GIT_CHILD_WAIT_SECONDS`.
- A lock that a Git killed in any other way left (a closed terminal,
  the out-of-memory killer,
  a reboot,
  a release before
  0.5.23) is judged before the wrapper's own fetch and push and before your plain `git fetch` and `git push`.
  It is removed only when its holder is proven gone:
  the process its pid file names has ended,
  or its number now belongs to a program that is not Git,
  and no process of a nested PID namespace has that number as its own;
  and never while a process has it open or a running Git is named.
  The age of a lock by the clock is not a proof,
  because a correction of the clock moves it:
  a lock left by a reboot is removed
  when it has a pid file,
  and otherwise left with the command that clears it.
  Git writes no process number into a lock,
  and a live Git holds its reference locks with no file open,
  so nothing else can prove a lock stale.
  A lock that is not proven is left,
  and the wrapper prints what it found and the exact `rm` command that clears it
  (`SPEC.md`,
  "Reference locks left by a Git that was killed").

A command that passes through to Git unchanged,
and the editor of a commit,
run as long as they run and receive Ctrl-C like any Git command.

#### What a waiting command prints

Every wait of the wrapper writes to standard error,
so a queued command can be told from a hung one.
A wait that ends within one second prints nothing,
because healthy commits queue behind each other briefly all the time.
After that the first line comes,
and it repeats every `CLI_GIT_WAIT_NOTICE_SECONDS` seconds until the wait ends.
A wait whose holder is already known when it begins (a live `index.lock`,
another process's push) prints its first line at once.
Each line names what the command waits for,
the process that holds it when the wrapper can tell,
how long the wait has lasted and where it gives up.

- An `index.lock` held by a live process,
  which the commit service waits for before it lands a commit:
   the holder is proven by an open descriptor or Git's PID file and the proof is named,
   and an `index.lock` that nothing proves held is said to be unproven while the wait lasts.
   The first line of a wait adds a hint,
   and the repeats stay short.
- A `git merge` that waits for the index lock of any holder before it changes anything:
   it says it has changed nothing yet,
  names the lock and the holder with its proof,
  and repeats.
- A `git merge` that waits for another merge another command left open in the same checkout:
   the first line says which merge it waits for,
  the object names its `MERGE_HEAD` holds and the paths it left unmerged,
  how long the wait lasts,
  and that the merge is saved on a side reference at that bound.
- The commit service's own hold on the index,
  which a forwarded `git add` waits for.
- Another process's push of the same branch.
- A long run of `monochromatic-lint` for a Markdown file,
   which names the file and stops waiting for the linter only after 60 seconds in which its thread shows no sign of
   work,
   leaving its thread to end with the command.
   The guard contains a hang and a panic,
  not a stack overflow or an abort in the linter.
- The `git commit` a commit that Git must build runs in its scratch repository
   (a template,
  a clean-up mode,
  or `commit.gpgsign`):
   it says the command waits for that `git commit` (its process),
   says the commit is signed when `commit.gpgsign` or `-S` asks for it,
   names the signing program while one runs below it,
   and says when the step is stopped.
   When the message came with the command (`-m`,
  `-F`,
  `-C`) the step is stopped after `SCRATCH_COMMIT_STEP_CEILING` (60,000 ms:
  three times the slowest `git commit` step that ended by itself,
  12,735 ms,
  over the 1,433 steps of the eight generations the timing log held on 2026-11-12,
  raised to the one-minute floor `SCRATCH_COMMIT_STEP_CEILING_FLOOR` because a ceiling read from one generation
  swings with the rotation;
  `CLI_GIT_SCRATCH_COMMIT_CEILING_SECONDS` sets another ceiling in whole seconds):
   everything below the command is ended,
   nothing is committed,
   the person's index and files are as they were,
   and the same command can be run again.
   A step that reaches that ceiling while the kernel holds it in a disk wait is slow and not stuck,
   so the ceiling stands aside once for it and the step is waited for to `SCRATCH_COMMIT_STEP_STALL_CEILING`
   (300,000 ms,
  6.2 times the slower of the two steps the kernel held here on 2026-11-11),
  and one line says the ceiling stood aside and names that bound.
   The 16,332 ms this replaces was three times a 5,444 ms record,
   and on 2026-11-11 it failed two ordinary commits whose steps were waiting for the disk
  (37,153 and 47,978 ms).
   A step the kernel does not release is waited for with no bound:
   a process in uninterruptible sleep (state `D`,
   a stalled disk or a file system that stopped answering)
   cannot act on the `SIGKILL` until the call it is inside returns,
   so the wait that keeps waiting says,
   once,
   that the stop was sent and the kernel has not released the step,
   names that `git commit` and the process the kernel is holding
   (the step itself or a program it started),
   says that nothing was committed and that the person's index and files are as they were,
   and says the terminal stays there until the kernel lets go.
   It says it from the wait and never from the notice's thread,
   which a process at its thread limit never started.
   The owner chose that wait,
   over leaving after a bound and failing the commit
   (2026-11-10,
   "Keep waiting and say so"),
   as an exception to "nothing should ever wait forever or indefinitely";
   the write-up is `doc/troubleshooting/sigkill-does-not-end-a-process-in-uninterruptible-sleep.md`.
   The line is said only of a process that still reports that state one look interval after the signal,
   so one that acts on its stop in that interval is never said to be held,
   a look that could not be made is made again rather than read as the kernel having let go,
   and a line the writer could not take is said again as soon as it can be.
   A commit that opens the person's editor prints nothing and has no ceiling.
- A commit whose answer takes longer than `WAITING_NOTICE_AFTER` (10 seconds,
  `src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`;
  twice the owner's bound of 5 s on what a commit may add to native Git,
  and reached by 26 of the 909 answer waits in this host's commit timing log of 2026-11-09):
  one line says where the commit stands,
  and it is said once for each place the service names,
  not on the repeat schedule above.
  When the service named the place of the commit's batch it reads `Waiting for N earlier commits.`,
  or `This commit is next.` for the first place;
  when it named none it reads "The commit service has not said where this commit stands yet;
  it has waited 12 seconds.",
  because the client cannot tell a request still in the queue from a landing waiting behind another
  program's `index.lock`,
  and may claim nothing about whether the landing began.
  A commit that lands within those 10 seconds prints nothing,
  and `CLI_GIT_STANDING_NOTICE_SECONDS` (a positive number of seconds) sets the wait for a control.
  The service names the place of a batch's first request only once that request has waited as long,
  so a client of an earlier release,
  which prints every place it is told,
  sees one only for a commit that waited.
  A place belongs to the connection that named it:
  a request sent again after its service went away starts with no place,
  so a stale one is never printed as this wait's.
  The lines this client says about a long wait,
  its place and the words of a write it is inside,
  are said only while that wait is still on:
  the client reads what the service has already sent before it says one,
  because a message it has not read yet can be the landing,
  so a command whose answer is already here prints neither a place nor the words of a write.
  A line the service sends itself,
  such as one naming a lock's holder,
  is said when it arrives.
  Every line is written by a thread of its own and dropped when the terminal stops taking lines,
  so a reader that stopped draining costs the commit no more than `WARNING_WRITE_CEILING` (250 ms) at its end
  and never its answer.
- A commit whose own request is inside the commit service's branch write,
  which the service never ends in the middle:
  one line says so,
  names the write (`git update-ref --stdin`) and what it does (the reference it moves),
  and says that a write the service does not end is why this commit may be on the branch before its answer.
  The service says it as the write begins,
  because a commit whose wait reaches its own deadline inside such a write is not withdrawn,
  and the words wait for the same 10 seconds as the place above:
  a branch write took 5 ms at the median,
  601 ms at the 99th percentile and 4,785 ms at the 99.9th of the 6,703 landings this host's service journal
  recorded from 2026-11-01 to 2026-11-11,
  so a commit whose write is a normal one lands before a line could be read and says nothing.
  The words name no moment of the write for that reason;
  a write that has stayed stuck for a minute says so in the longer line that follows,
  at once,
  because its words changed.
  `CLI_GIT_STANDING_NOTICE_SECONDS` sets that wait too.
- A commit whose branch moved while it was being built:
   a commit Git built (a signed one,
   or one with a template or clean-up mode) is built again on the new tip,
   and a captured change is merged onto it again,
   for as long as the time since the first build is under `MOVED_BRANCH_REBUILD_CEILING` (20 minutes,
   `src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`);
   there is no count of builds,
   because a count ended a commit on 2026-11-08 that conflicted with nothing,
   with the change left uncommitted.
   Each rebuild says so on standard error,
   with the builds so far,
   the time so far and when the rebuilding stops.
   `CLI_GIT_REBUILD_CEILING_SECONDS` (a positive number of seconds) sets the ceiling for a control.
   A real conflict is still withdrawn with a plain message,
   and an amend,
   or a commit written or signed by hand,
   is still not moved onto another tip.
   A rebuild's private index is made from a copy of the real index,
   so the scratch `git commit` keeps the cached stat data of every entry the new tree shares with it
   and does not hash the work tree again (measured:
   233,618,538 bytes of LFS content cleaned and 3.6 s with an index built by a plain `read-tree`,
   against 0.1 s with the real index's stat data).
   An intent-to-add entry copies as it is,
   and the paths it names are written as the requested tree's own entries before the reset,
   so a scratch-commit hook that restages an unrelated file cannot leave one of them out of the tree the index writes
   (native Git's reset leaves the mark,
  and its tree then omits that path);
   an index that holds an assume-unchanged or skip-worktree mark,
   or one the wrapper cannot read,
   is built from the tree alone instead.
- The object reader and the Git steps of a commit that run long,
   which name the Git command and the process,
   and end it only when it shows no sign of work for the window of its class (`CLI_GIT_CHILD_WAIT_SECONDS`).
  The first notice of a quick query step comes after 5 seconds and that of a bulk step after 10 seconds,
   so a step that only needed a moment prints nothing.
  The Git command named is the subcommand,
   also when the wrapper starts the read with a global option such as `-C <directory>`:
   the option's value is stepped over and never printed,
   because it can be a pathname.

```text
// standard error of a git add that waits for the commit service to finish a commit
monochromatic-git-policy-cli: git add is waiting for the commit service to finish a commit in this repository, 12 seconds so far;
this waits for at most 600 seconds in all, and then git add runs and reports what Git says.
```

From lines 48070 to 48077 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

  - Signing is not the slow part.
    The coordinator's probe on the same day with the owner's real signing setup in a throwaway repository:
    signed commits 16,
    13 and 13 ms,
    unsigned 9,
    9 and 8 ms.
    Hooks are not it either:
    the step runs with `core.hooksPath` at a directory that cannot exist and every commit event switched off.

#### Compiled rules are warmed off the commit path

The forbidden-strings rules are compiled once per text of the rules files and kept in a cache shared by every worktree
(`~/.cache/forbidden-strings/v<version>/<platform>/<digest of the rules text>/rules.bin`).
A commit that finds no compiled form compiles the rules itself in its prepare phase,
between 1.2 s and 1.3 s as measured on 2026-11-07 under the host's load at the time,
and about 20 s on the first commit of a fresh cache under heavier load.
The commit service therefore compiles them on its own time,
on the blocking pool and never on the landing thread:

- after the first landing it sees for a repository,
  and after a landing that changes a path of the rules,
- right after it starts,
  for the repository it remembered in its state directory (`rules-repository`),
  so a service restarted by an upgrade fills the new release's cache at once,
- when the client asks it to:
  after `merge`,
  `pull`,
  `checkout`,
  `switch`,
  `rebase`,
  `history` or `reset` exits 0,
  the client compares a digest of the rules text it would load before and after,
  and when it differs sends a one-way `warm` message to the service of that worktree that already runs.
  The client writes no unit,
  asks no manager for a start,
  and starts no process for this;
  the service it found by its start arguments is asked,
  and a service killed between that look and the connection is started by the connection itself,
  because the socket unit keeps listening.
  A command whose rules text did not change reads two small files and sends nothing.

The client still compiles on a cache miss,
so a commit that starts before the warm ends compiles as well (the two compiles race and the cache keeps one result).

A commit does not write that cache itself.
When the cache holds no compiled form of the rules text a command needs,
the command asks the service of that worktree to compile and publish it,
with the same one-way `warm` message a worktree-moving command sends,
and loads the rules without writing:
the rules it compiled are the ones it scans with,
and the artifact becomes the service's write rather than the command's.
The question is asked only when the cache holds no artifact for that text,
which one `stat` answers,
so a warm cache pays nothing beside the read it always made.

These cases keep the write on the command's path,
because nothing else can make it:

- a machine where no service runs for that worktree,
  which is the first command after a boot or a fresh home;
- a rules list the command took from `FORBIDDEN_STRINGS_RULES` in a repository whose configuration names no
  rules files,
  since the service's own environment carries no such variable and it would compile the configuration's files
  (or the default appendix) instead.
  A configuration that names files wins over the variable,
  so a repository with both lists leaves them to the service;
- a service that takes no connection within its bound,
  or a look at the processes that gives no answer.
  The request's look is made within 250 ms (`src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`,
  `WARM_SCAN_CEILING`) and its connection within 250 ms (`WARM_REQUEST_CONNECT_CEILING`),
  so a process stuck in the kernel and a service whose queue of unaccepted connections is full,
  which is what a service stopped inside its own process leaves,
  each cost the command a ceiling and no more;
  a request that is not made is not sent,
  and the command compiles and publishes the rules itself.
  The line that follows the connection is a few hundred bytes into a send buffer of 212,992 bytes,
  so it is taken even by a service that reads nothing.

The artifact itself is published without a file or directory sync:
a reader validates its magic,
scanner version,
platform,
source digest,
payload digest and engine digest,
so a copy a crash tore is rejected and recompiled,
and forcing the bytes to the device made the writer wait for a file that is derived data
(6.7 s and 3.0 s of `fsync` in one measured commit,
and 1.5 s in its `rename`).

From lines 47990 to 48024 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- Rules warm:
  the service warms the compiled forbidden-strings rules after the first landing of a repository,
  after a landing that changes a rules path,
  after a restart (the repository is remembered),
  and on a client `warm` message sent after a worktree-moving command changed the rules text.
  Measured with a 30-file fixture holding the repository's real rules and configuration,
  five samples per arm,
  paired against the binary from before the change (release builds):
  - first commit after a checkout that changed the rules text:
    before 1313 ms and 1293 ms (medians of two runs),
    after with the warm settled 45 ms,
    immediately after the checkout 1401 ms;
  - first commit after a fresh cache and a service restart:
    before 1253 ms and 1263 ms,
    after with the warm settled 45 ms,
    immediately after the service started 1376 ms.
  - The commit that races the warm is about 100 ms slower than before (both compile),
    which is larger than the spread of the unchanged binary (10 to 20 ms between medians).
    Neither first commit exceeded 5 s here;
    the earlier 20 s was observed under load.
    Next step if a commit that races a warm is over the owner's bound:
    the client waits for the warm under way instead of compiling a second time.
  - Wrapped `checkout` that leaves the rules unchanged:
    7.9,
    8.2,
    8.2 and 8.0 ms (before,
    after,
    before,
    after;
    same-binary spread 0.3 ms mad).
    A checkout that changes the rules text costs 10 to 15 ms more (config load,
    hash,
    one connection).

## Reading the repository in process

The wrapper starts real Git as rarely as it can.
For read-only questions it reads the repository itself and falls back to Git for anything it does not fully understand.
The readers live in `src/repo_read_*.rs`;
the design,
the measurements and the limits are in `doc/planning/cli-git-in-process-reads.md`.

What is answered in process,
with the standard output,
standard error and exit code Git itself would give:

- the repository location every wrapped command asks for (`rev-parse` with the bare,
  Git directory,
  common directory,
  top level and prefix options),
  and the Git paths and object format the commit path asks for;
- `ls-files --stage -z` and `ls-files --unmerged -z`;
- `ls-files -z --full-name -- *Cargo.toml`,
  the tracked manifests a new worktree's package repair is given;
- `diff-index --cached` (name-only and raw,
  with `--diff-filter` and literal pathspecs),
  `diff --cached --name-only -z`,
  `diff-tree --root -r -m` for a commit with at most one parent,
  `diff-tree -r --name-only -z` between two commits or trees (with or without `--no-renames`) and
  `diff-tree --no-commit-id --name-only -r -z` for a commit with exactly one parent (the landing and the review ask for these;
  only the trees that differ are read),
  and `show --no-patch --format=%s`;
- `config --list -z --show-scope`,
  `remote get-url`,
  `for-each-ref` with the wrapper's format,
  `rev-parse --verify --quiet <ref>^{commit}`,
  `rev-parse --abbrev-ref --symbolic-full-name @{upstream}`
  and `symbolic-ref --quiet HEAD`;
- `cat-file --batch` fed full object names,
  in the commit preparation.

Every reader answers only after checking what Git would check,
and otherwise leaves the question to Git:
`GIT_*` variables that can move a path,
global options other than `-C`,
bare repositories,
links,
other file systems,
reftable,
conditional includes,
unmerged or intent-to-add entries in a diff,
a `config.worktree` that makes the repository bare,
moves the worktree or holds a value the readers cannot prove Git accepts (with `extensions.worktreeConfig` on,
the file is otherwise read and listed under the scope `worktree`),
a file that became a directory,
a gitlink,
a possible rename,
replace refs,
shallow or grafted history,
split or sparse indexes,
an index extension other than the ones Git reads without a word,
an index offset table that does not name the entries the reader parsed,
a ref name Git's own rule for a ref name would refuse,
a ref listing past the 256 refs the listing reader answers,
a ref store the configuration or the environment moves away
(`extensions.refStorage` other than exactly `files`,
including a `files://` or `reftable://` payload,
a `reftable` folder in the common directory or a linked worktree's,
`GIT_REF_STORAGE_FORMAT`,
its older name `GIT_REFERENCE_BACKEND` or `GIT_OBJECT_STORAGE_FORMAT` other than exactly `files`
(the readers of `HEAD`,
of ref files and of sequencer marks that a commit and a forced-push check use leave these three to Git too),
an unparseable or over-large configuration),
an object store or replacement base the configuration or the environment moves away
(`extensions.objectStorage` other than exactly `files`,
`GIT_OBJECT_DIRECTORY`,
`GIT_ALTERNATE_OBJECT_DIRECTORIES`,
`GIT_REPLACE_REF_BASE`),
and configuration keys that can change the output.
Differential controls run real Git and the readers over the same command lines
(`src/running_the_real_git_program/answering_questions_without_starting_git/` test modules,
`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_budget_tests.rs`).

Set `CLI_GIT_IN_PROCESS_READS=off` in the wrapper's environment to start Git for every one of these questions,
for a measurement that compares both paths or to rule the readers out when output differs.

A `git commit` is not refused for any of these variables:
the commit service that lands the commit is another process and reads from its own environment,
so a store or a replacement base named for one command is read by that command's Git and by nothing the landing asks,
and the commit lands as `main` landed it.
An effective replacement base the command alone holds lands on one parent where Git reads none,
and an effective store the command alone holds fails loudly instead of landing:
both are what `main` does,
and issue 6347 covers that class
(`doc/object-database-and-a-reftable-ref-store.md`,
"An effective setting the command alone holds").

A `git worktree add` and a `git worktree remove` read the repository's own store,
so `GIT_REPLACE_REF_BASE` naming a base that holds a replacement of the commit reaches Git's own reads and not the
wrapper's proofs:
the add snapshots the commit's own files where Git under the variable checks out the replacement's,
and the removal destroys such a worktree where plain Git refuses it as dirty.
That is what `main` does,
a base with nothing under it keeps the snapshot,
and issue 6396 holds it as a recorded limit
(`doc/object-database-and-a-reftable-ref-store.md`,
"An effective replacement base the command names on the worktree-add path").

## Operating conditions

This package is one of the few that must keep working under the conditions its host lives in every day,
not only on a quiet machine.
The wrapper,
the commit service and their tests are expected to work under these conditions:

- high CPU load from other sessions and builds;
- memory pressure and heavy swap use;
- slow SSD and other I/O trouble;
- a nearly full disk,
  so a write can fail with no space left in the middle of a commit;
- process and descriptor limits close to exhaustion;
- a process killed at any instruction,
  which the service's journal exists for;
- a closed terminal or a broken pipe;
- slow fsync and unusual filesystems;
- DNS or mirror trouble,
  where the wrapper recovers or falls back instead of wedging.

The wrapper's guarantees are those of one host.
It supports one host per repository,
and a checkout used from two machines is not protected:
the owner answered a request to support a repository two hosts share (2026-11-10) with "Not supported (Recommended)".
A command of another host counts as an owner of another PID namespace,
so the wrapper judges it by the age of its record and not by its process number (see "What it does"),
and the claims and leases of the commit service are compared by machine and boot identity,
which tells a restarted host from a running one and never closes a race between two.

### Latency requirements

Two requirements bound the latency the wrapper adds,
and `native.perf` enforces both:

- A forwarded real Git command gains strictly less than `2,000 ms` (`SPEC.md`).
- Every commit made through the wrapper must not add more than the larger of `5,000 ms` and twice the time the same commit
  takes with native Git:
  the wrapper's time minus native Git's time is at most `max(5,000 ms, 2 x native time)`,
  for each commit,
  not a percentile of them.
  The owner changed this rule on 2026-11-12 ("Change the 5s rule to max(5s,
  double what native git takes)"),
  read as the extra over real Git,
  so a commit that native Git needs 30 seconds for under disk pressure may take the wrapper 60 seconds more,
  while one native Git makes in 50 milliseconds may take the wrapper five seconds more.
  A wrapper time alone says nothing under it,
  so every measurement of it pairs the wrapper's commit with native Git's commit of the same state,
  alternating with it,
  in the same repository and under the same conditions,
  and never compares a wrapper time with a read-only native Git query.
  The `native.perf` judge holds each round to that round's own bound:
  it fails a commit round whose added time reaches `max(5,000 ms, 2 x native time)`,
  names the round and what real Git took in it,
  and leaves a round real Git needed 3 seconds for alone until it adds 6 seconds,
  so the printed figures and the judged ones are the same rule.

No wrapped command is required to finish within a fixed time,
and there is no 5-second bound on wrapped commands.
The owner's words (2026-11-01),
which the rule above replaced as the measure of a commit:

> " 5-second bound on wrapped commands" - there is never a 5s bound on wrapped commands.
> The measure is always just commits vs native git should not take 5s longer.

The rule's size changed on 2026-11-12 to `max(5,000 ms, 2 x native time)`;
the measure stayed the paired one.

A pass that corrects many files is the shape that was over the rule for the longest:
every corrected file cost four Git starts (an original blob name,
a settled index-entry listing,
a `hash-object` and an `update-index`),
and a pass of a thousand files was measured at 12,181 ms against real Git's 136 ms on 2026-11-16
(issue 6358).
A pass now costs one `git ls-files --stage` listing for every settled entry it asks about,
`ITEMS_BYTES_LIMIT` of pathspecs per start,
one `git hash-object -w --no-filters --stdin-paths` for every corrected blob,
and one `git update-index --add -z --index-info` for their entries,
with the original blob names computed in process under the repository's object format.
A pass Git refuses is written one correction at a time,
which names the path it refused.
`correction_pass::*` in the executable's own tests holds the corrected tree of one file and of a thousand.

The 5-second `timeout --signal=KILL` of the binary tests is a hang guard of the test harness
(`TIME_BOUND_SECONDS` in `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support.rs`),
short so that a mutant that loops fails every affected control quickly.
It says nothing about how long a correct wrapped command may take.

### What pins each condition

Each condition has permanent controls that start the built executable on real Git fixtures.
The wrapper's side of a commit no longer writes state that outlives the command,
so the call-by-call fault sweeps of the earlier landing (`strace --inject` failing,
killing or delaying every write,
rename,
flush,
descriptor and process start of a commit,
and the records they left to recover) retired with that landing.
The commit service's own faults are pinned by the kill points of its journal (`binary_service_tests.rs`:
a kill at each point of a batch,
requests sent again,
late and older services),
the pruned-content controls (`binary_service_pruned_tests.rs`)
and the unit controls of its landing (`service_land_tests.rs`);
the call-by-call sweeps are ported to the service below.
What the faults found,
and the change for each,
is in [the fault injection note](../../../doc/troubleshooting/git-wrapper-fault-injection-findings.md).

- A closed terminal or a broken pipe:
  `binary_fault_stream_tests.rs` closes the standard streams,
  gives them a pipe with no reader or a full device,
  and requires that the status matches the one Git gives when started directly.
- A Git step that stalls:
  `binary_child_bound_tests.rs` delays the return of every start of a Git step past its class bound (`strace --inject`,
  a `ptrace` of the child,
  no privilege and no load) and requires that the step is stopped,
  named with its class,
  and that the repository recovers.
  The control fails with both ways forward on a run without `strace`,
  and names itself and passes only when that run states the absence is known
  (`CLI_GIT_STRACE_ABSENT_ACKNOWLEDGED`).
- A process killed at any instruction elsewhere:
  the worktree-copy and merge flows are killed at their phase markers
  (`binary_merge_isolation_tests.rs`,
  `binary_worktree_copy_tests.rs`) and,
  in `binary_fault_trace_tests.rs`,
  at a spread of the Nth `write`,
  `fsync`,
  `rename`,
  `unlink`,
  directory and process-start calls of each flow (`strace --inject` `signal=SIGKILL`,
  positions counted from an uninjected run,
  first and last included),
  followed by the next commands
  and `git fsck`.
  The commit service is killed the same way at any call of itself and of the Git it starts.
  A staging directory of a killed process stays on purpose and is ignored by every reader.
- A signal to the wrapper alone:
  `binary_fault_signal_tests.rs` signals the wrapper's own process ID (no `timeout` in front,
  which would forward the signal to its whole group) and checks that a stand-in Git received exactly that signal through
  the wrapper's relay,
  that the wrapper ends with `128 + signal`,
  that nothing runs on and that the repository recovers;
  a hangup of the whole group is a separate control.
  The `SIGQUIT` core dumps of Git seen on the development host came from the earlier controls,
  which signalled `timeout` and so reached Git and the editor directly.
- DNS or mirror trouble:
  `binary_fault_remote_tests.rs` makes the push after a landed commit and an explicit push meet a refused connection,
  a name under `.invalid`,
  a server that hangs up,
  a server that never answers (stopped at `CLI_GIT_PUSH_DEADLINE_SECONDS`) and a `git-lfs` that never exits,
  and requires that the commit stays,
  the failure is worded,
  no lock is held and no process the push started is left running;
  `binary_push_environment_tests.rs`,
  `binary_lfs_pre_push_tests.rs` and `binary_lfs_server_tests.rs` cover the stalled push and the failing upload.
  The push is the service's work after the command returned,
  so each control waits for the work records to settle and reads the failure from the notice the next command shows.
- Process and descriptor limits,
  memory pressure and a starved processor:
  `binary_fault_limits_tests.rs` sets `RLIMIT_NOFILE`,
  `RLIMIT_NPROC` and `RLIMIT_AS` (`setrlimit` between `fork` and `exec`,
  no privilege) on the wrapper and on the commit service,
  one side at a time,
  sweeps the descriptor and address-space limits from the smallest at which the
  program starts to the smallest at which a commit lands (both found by running,
  so a new build moves them),
  lowers and raises the service's `RLIMIT_NPROC` in place with `prlimit`,
  and runs a commit with the wrapper,
  the service and Git on one processor.
  After each,
  the pressure ends,
  the next ordinary command succeeds,
  a further commit lands and nothing is left.
  A failed allocation ends a Rust program with an abort;
  the controls accept that end and require the recovery.
- Slow storage,
  slow fsync,
  a full or failing disk:
  `binary_fault_trace_tests.rs` runs the service under `strace --inject` with every flush returning late (100 ms),
  with `ENOSPC` and with `EIO` from the Nth storage call on (`write`,
  `fsync`,
  `rename`),
  and requires the recovery after each.
  The wrapper's own `fsync` and writes are not swept because a commit no longer writes state that outlives the command.
- High CPU load,
  memory pressure and slow I/O in the test harness:
  the 5-second hang guard,
  which loaded hosts have tripped,
  and the byte copy of the wrapper that keeps a cold start inside it (the troubleshooting note below).

What no control injects,
and why:

- Swap and real memory pressure:
  the kernel's reclaim needs a cgroup the test does not own;
  `RLIMIT_AS` stands in for the allocation failures,
  and the gate container's `--memory` cap bounds the whole run.
  Under an address-space limit in a narrow band just above the smallest at which a commit lands,
  the wrapper can end by aborting where it should report,
  with no commit landed
  (`doc/the-push-notices-expectation-and-the-memory-sweeps-margin-2026-12-02.md`);
  only that sweep has met it,
  so it is a stated limit and is not mended (issue 6884).
- A real full filesystem,
  real slow storage,
  and unusual filesystems (FUSE,
  NFS,
  a loop mount):
  mounting needs a privilege the gate does not give.
  `strace --inject` stands in for the errors and delays,
  and `binary_subvolume_tests.rs` and
  `src/linux_file_and_disk_calls/which_disk_a_folder_is_on/which_kind_of_disk_a_folder_is_on_tests.rs` cover btrfs and the filesystem classification where the host offers them.
  The gate's fixtures live on a tmpfs,
  which is a local file system with birth times,
  so none of the FUSE,
  NFS and loop-mount arms is reachable there.
  Its size ceiling is one real full-filesystem failure:
  a fixture tree that outgrows it is refused with `ENOSPC`,
  though no control fills it on purpose.
- High CPU load:
  a synthetic load is banned.
  The container gate's `--cpus` cap and the single-processor control stand in.
- `RLIMIT_NPROC` for a user who may exceed it (a privileged run) is exempt from the limit;
  the two process-limit controls say
  so and check nothing there.

Known gaps:
an editor that never exits is not judged by `CLI_GIT_CHILD_WAIT_SECONDS` (it runs as long as it runs,
as documented,
and is ended by the signals above);
the removal of a name (`unlink`) is not swept with failing errors,
because a lock file left by a failed removal needs a person with native Git as with the wrapper;
a step stopped at its bound ends with the processes it started,
found in `/proc`,
so only Linux ends them.

Tests therefore never wait for a quiet host.
The 5-second hang guard on one wrapped command in the binary tests is deliberate,
and is not a requirement on the wrapper;
its measurements and the evidence needed to change it are in
[the troubleshooting note](../../../doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md).

## State on disk

The wrapper keeps its state beside the repository's Git data under `monochromatic-git-policy-cli*` paths in the common Git directory.
Delete nothing there while a Git command is running.
A commit keeps a scratch directory `monochromatic-git-policy-cli-service-<id>-<attempt>` in the repository scratch directory
`monochromatic-git-policy-cli-scratch` while it is made;
the commit service removes the tree of an attempt once that attempt's landing is over,
and a command that no service took the tree from removes it itself as it ends.
Nothing in a commit waits for that removal:
it happens beside the landing loop,
bounded by `SCRATCH_REMOVAL_CEILING` (thirty seconds),
so a device that stalls costs a partial removal and a line in the service journal,
never a slow commit.
A tree no request ever named,
because its command was killed before it submitted,
goes once nothing has written it for two hours,
and its command marks it as its own the moment it holds it
and renews it every hour while it lives,
so a running command never loses it,
except when a wall clock steps forward past that age;
the trees a machine makes while no service answers are bounded by that rule (about 9 MiB each)
and by at most eight removed per command sweep;
other entries of the directory go once they are a day old.
A commit can take a finished private repository from a pool the service fills ahead:
`monochromatic-git-policy-cli-shadow-pool` in the common Git directory,
one folder per worktree (`main` for the main checkout and `worktree-<name>` for a linked one),
holding a few prepared repositories a commit renames into place instead of building one.
An empty or absent folder is not a failure:
that commit builds its own repository as it always did.
A worktree Git no longer lists has no folder,
because every command in the repository removes the pool of a worktree whose registration is gone.
`git worktree prune` and a registration deleted by hand are what leave such a folder behind.
The pool of a worktree Git still lists is never touched,
and neither is one of a worktree Git is adding,
because Git makes a registration before it makes the checkout.
A folder the wrapper did not name is left alone,
so anything you keep in that folder stays.
A member holds none of your branches or refs,
so one removed is built again the next time a commit in that worktree needs it.
The service also draws a finished repository ahead of the next commit under `monochromatic-git-policy-cli-shadow-drawn`:
while that tree waits,
the service renews its mark and keeps no claim or descriptor of it open,
and it opens the tree and takes the claim only while the hand-out to a commit lasts.
A marker the service makes ahead for the next index lock closes its file when making and flushing it ends,
and a landing opens the file again when it takes that marker for the lock.
The service's after-commit work records and the notices of a failed backup push are kept under `monochromatic-git-policy-cli/`.
The timing record of each wrapped commit is appended to `monochromatic-git-policy-cli-commit-timing.jsonl` (see "Splitting a slow commit").
A directory `cli-git-transactions` in the worktree's Git directory belongs to an earlier release:
this release no longer uses or reads it.
A command that finds commit records in it prints a note on standard error,
names the directory,
gives the exact `rm --recursive --force -- '<directory>'` command that removes it (with the path quoted for the shell),
and goes on.
Look at `git log -1` and `git status` to see whether that commit was made,
then run the command.

A merge in progress keeps a one-line record in `monochromatic-git-policy-cli-merges` in the worktree's Git directory,
from before Git starts updating the checkout until the branch has moved.
Do not remove it by hand unless a command says so.
The record is written and its directory flushed before Git starts,
and its removal is not flushed:
a record a power loss brings back names a merge the branch already holds,
which the next command drops as already landed,
or one whose branch moved,
which it settles as it would settle any such record.
The flush it used to make was a third of a merge's fsyncs and it sat on the path the person waits for.
What Git's own update left at each path of a merge that carries work travels beside the record as
`<transaction id>.landed`,
so a command that finishes a killed merge reads the same entries the command that moved the checkout read;
it goes with the record and is never read by a command the record is gone from.
A file a merge kept beside a path is recorded in `monochromatic-git-policy-cli-kept-copies` in the worktree's Git directory,
one small file per copy naming the copy and the path it belongs to.
It is not a record a command refuses anything for:
a copy whose bytes the person's file holds again,
or the branch's commit holds them,
is removed and the line says which,
a copy an unfinished merge names goes back,
and any other copy is named again on every command that runs the recovery until one of those holds.

The ignored-state copy into a new linked worktree stages its files in a `.cli-git-worktree-copy-*` directory
beside the new worktree,
which can hold gigabytes.
The wrapper records that directory's name in the common Git directory before it creates it,
and records the process that took that name beside it in a `.maker` record,
so a copy that was killed while staging cannot leak it:
a command run in any linked worktree of the repository removes the directory and says so on stderr,
and so does a `git worktree add`,
or a `git worktree remove` of a worktree slot,
run in the main checkout.
A plain command in the main checkout,
such as `status`,
`log` or `commit`,
runs no such pass there,
so it neither removes a stage nor says anything about one it meets.
A directory a `git worktree add` was snapshotting into is removed the same way once the record written beside its name
holds the identity of what stands there and the folder holds nothing that record cannot account for,
which is how a whole snapshot of a checkout with its credentials and its `.git` stops outliving the command that was
killed;
the directory Git made is settled the same way once the snapshot was swapped into place:
the identity the add's record holds for it proves it,
Git's own pointer goes,
a file that arrived there meanwhile moves into the worktree it belongs to,
and the folder goes once it is empty,
so a swap interrupted before that cleanup leaves no folder you are told to remove yourself.
If the add stopped before recording the new snapshot's identity,
Git checks the source and the transaction of the last journal change.
Those transaction numbers give an order only on one Btrfs filesystem.
Git keeps the folder when the source and journal are on different filesystems,
the snapshot's filesystem ID disagrees or an older record lacks that ID.
Check the reported folder for work you need before removing it yourself.

If Git says it kept a staging folder for a copy of ignored files,
leave the folder and its claim alone while a copy could still be writing.
Check for a running copy and save any files you need before removing the folder.

A stage a plain copy fills has no record of an object its creation made,
and the process that took its name decides it instead:
the `.maker` record names that process by its number,
its start,
its boot,
its PID namespace and its machine,
in the spelling and the order every holder of this wrapper is named in,
so one rule judges a stage's maker as it judges a lock's holder.
A process of another boot of this machine is gone,
and one of another PID namespace,
of another machine,
or of a boot this command cannot place on its own machine is never taken for dead.
A claim whose owner lives in another PID namespace is read as a live owner's until that claim is older than the two
minutes such a record is read as live within,
so its stage stays and no line is written about it;
past that age the command stops and names the claim file,
which is the one thing a person removes for it.
A claim whose own token names no PID namespace is judged by the number and the start it carries on this command's own
table,
and that judgement only decides whether the stage is visited:
Git checks the `.maker` file or the process identity in the claim when that file is absent.
Missing or malformed evidence,
an unknown PID namespace or a claim that now names another folder leaves the stage in place.
That is what removes a stage whose add was killed long ago:
not the passing of time but the proof that nothing of that add runs.
The line that says so names the process,
and anything put into the folder while that process ran goes with it,
so copy out of a stage whatever you want to keep.
A stage a live command is filling is never removed,
whoever the claim's owner line names:
the first command run in a worktree whose add was interrupted finishes the copy that add owed,
and it stages into that dead add's own stage name under a `.taking` marker of its own in the common Git directory.
While that marker's process runs the stage is kept and named,
and a marker whose command died holds nothing,
so a stage of a fill that was itself killed becomes removable again.
A directory whose maker still runs,
whose identity this command cannot compare,
whose name does not hold a private directory of this account at its own canonical path,
or whose `.maker` record a kill cut short,
stays and is named with the reason and with the command that removes it.
A stage that cannot be removed is kept and named the same way,
and the rest of that pass goes on.
A stage a pending journal names is not one of those,
because the next command resumes that copy from it,
and its journal settles it without a person.
A copy also writes the registration it was made for inside that directory before its first file,
so the next command can tell a stage its own copy left,
which it removes and fills again,
from a directory another program put at that name,
which it names and never removes.
A directory holding nothing but that record,
and the part of it a kill inside its write left,
is a stage of that copy too,
because no ignored file of the source is there yet.
Removing a `.cli-git-worktree-copy-*` directory by hand is safe when two things hold:
no line of a command says it is filling that stage,
and no command of this repository is finishing a copy into the worktree it was made for.
The wrapper makes every directory of a stage writable before it removes one and does not touch its files,
so a plain `rm -r` can fail on a read-only directory a copy installed:
make the directories writable first,
with `chmod -R u+w --` on the quoted path the line names,
and remove it then,
or use `btrfs subvolume delete` on the quoted path when the line says it is a snapshot.
A `.cli-git-worktree-copy-*` folder that no claim and no journal names is swept for by no command:
nothing looks for one,
so it stands until a person removes it,
and the two steps above are how.
A stage whose line says it stands because its name does not hold a private directory of this account is not one of these:
nothing about it is the wrapper's to remove.
Each file the copy installs reaches its destination name only when it holds the source's bytes and permission bits.
It is filled in a file the filesystem has given no name,
or in a `.monochromatic-git-policy-cli-partial-*` file of its own where the filesystem has none,
and that name is one the next run removes,
so a credential is never readable at a wider mode than its source,
not even while the copy runs,
and a copy killed at any moment leaves nothing at a file's real name for the next command to refuse.

If the copy of ignored files ended early,
run `git status` in the affected worktree to see why.
Commands forwarded to Git there run recovery.
Only that worktree reports the failure recorded in its `.unfilled` file.
A `git commit` goes through the commit service and skips this check.

Once the worktree is gone,
the next recovery that confirms its absence removes the record.
For example,
`git status` in another linked worktree runs recovery.
In the main checkout `git status` leaves the record alone,
and `git worktree add` runs recovery.

If a process was killed during the copy,
the next forwarded command in that worktree finishes it from the source its add recorded,
unless its snapshot was swapped into place already,
in which case the ignored state came with the files and no command copies anything.
A copy that ended is not made again when the whole stage was already paid for or the ceiling stopped it:
a ceiling that stopped it does not move,
and an entry the worktree held with other bytes than the source's before the copy was claimed is still not replaced,
so a second attempt would read and write the same gigabytes and stop for the same reason.
A copy whose staging failed is the other case:
staging fails for a cause of the world's,
like a directory the stage could not be made in or a full disk,
so the next forwarded command in that worktree tries the same copy again,
which is what this program did for every failure before 0.6.1-alpha.58,
and its record says so.
Its record says what ended it and what mends it without losing anything,
by copying the missing files from the source into the worktree by hand;
the other way,
for a copy no later command tries,
is `git worktree remove --force <path>`,
which discards every change not committed in that worktree and every file Git does not track there,
and then adding a worktree for that branch again with the same `git worktree add` line minus `-b`,
because a removal leaves the branch and an add with `-b` would refuse.
An interrupted copy can still have work pending.
Recovery in a different worktree can name the registered worktree that needs to finish it.
That command leaves the copy to the affected worktree and returns without waiting for it.
Nothing the worktree gained since the add is ever replaced:
an entry whose bytes differ from the source's is left alone and named.
An entry something wrote there after the copy claimed its stage is kept as the worktree holds it,
named in one line the copy prints,
and the copy finishes;
an entry written there before that claim stops the copy,
and the same line comes again during recovery in that worktree.
On the fallback path of an add,
which runs after Git's own checkout,
the copy keeps every differing entry of the staged kind that already stands in the worktree,
naming three of them and how many more while copying the rest,
because Git or a previous copy may have left a tracked ignored path or a changed copied file there.
No command a person runs fills an existing worktree,
and none is planned:
the owner answered a request for one (2026-11-10) with "No,
remove and add again",
so removing the worktree and adding it again stays the remedy a person can take.
The add's own record is written before real Git runs and is handed to the copy rather than dropped once the checkout is
done,
so a command killed between the checkout and the copy's own records still leaves a record that names the worktree.
The copy writes its own record before its first entry and removes it when it completes,
so an interrupted copy is named by that record and finished by the next forwarded command in that worktree,
and a copy that ended leaves the worktree named instead of forgetting what is missing there,
with what ended it in that record,
so the later lines say which entry differs,
not only that files are missing,
and no later command stages the source again for it.
One worktree can hold two records,
one named after the journal of its copy and one after the claim an add wrote,
and one line names it however many records do:
the line carries the words of the earliest written of the records that give the answer every record of that worktree
gives,
by the moment each record's own file holds,
because a record's name begins with a random identifier and says nothing about which record a command wrote first.
So a line says a second attempt comes only when one does,
and names the removal that is the way left only when nothing tries that copy again.
The record is named after the journal of the copy it describes,
so the command that finishes that journal takes the record with it:
a copy the ceiling stopped writes its record before it removes its journal and its stage,
and a kill between the two leaves the whole journal and its stage beside the record,
which the next command installs and ends the record with.
An add records the worktree its ignored state comes from and which of that worktree's ignored paths it takes,
so a command killed after the checkout and before the copy's own records leaves enough for the next command run in that
worktree to make
that copy itself;
a record written by an earlier release names no source and its worktree is named rather than filled.
The line goes when the worktree is removed or is replaced by another one at the same path.

The creation record for automatic removal is
`worktrees/<name>/monochromatic-git-policy-cli-worktree-added` under the common Git directory.
For an ordinary add it records the linked worktree's absolute pathname.
A fresh managed ZFS add instead writes `zfs-clone-v1` and the SHA-256 digest of the completed binding.
That digest covers the nonce,
folder identities and ZFS identifiers.
A queued removal carries the same digest so a later occupant cannot inherit the request.
Both forms disappear with their own registration.
A merge checks this record before considering the other
[conditions for automatic removal](#what-a-worktree-snapshot-holds-and-when-the-wrapper-removes-one).
The ZFS mount service keeps separate identity records for mounting and explicit removal.
Those records alone cannot authorize removal after a merge.

A `git worktree add` killed between Git's registration of the worktree and the end of its checkout leaves a record in the
common Git directory.
The recovery finishes that checkout itself where everything standing at the destination is provably the interrupted add's
own,
and the line below is the answer for a destination holding something else.
A file of no bytes at a name the source holds a file at is the add's own copy of it:
the placement ladder's clone creates the destination file and then clones the source's bytes into it,
so a kill at that clone leaves the file empty,
and filling it replaces no byte of anyone's
(`src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_interrupted_checkout.rs`,
`is_the_adds_unfilled_copy`).
A file of one byte of other bytes is still the person's and is named,
never replaced.
That matters because the empty file can be the repository's own configuration,
which every command of this program reads before it does anything,
so a worktree left unfinished that way refuses even the reset line below with `config-invalid`.
Every command that runs the recovery before it prints one line on standard error about a worktree it did not finish,
with `git -C <path> reset --no-enforce-worktree --hard --no-recurse-submodules` to finish the checkout and
`git worktree remove --force <path>` to remove it,
and names the worktree's `index.lock` first when a Git killed inside the index install left one,
because that command cannot start while the lock stands.
The hatch is in that line because the worktree guard reads a checkout that never ran as a worktree
holding uncommitted changes,
so it refuses a hard reset there,
and the line says what the reset discards:
`src/extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_finish_commands.rs` holds the sentence,
and the placement ladder's own incomplete-add report prints the same one.
Every path in those commands is quoted the way a shell reads a word back
(`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/quoting_bytes_for_a_shell_command.rs`),
so a `$`,
a backquote,
a quote or a newline in a path expands nothing and splits nothing when the line is pasted into a shell.
The record stays until the worktree is whole or gone,
so the same line comes again from every command that runs the recovery,
except for a worktree whose snapshot was swapped into place before the kill:
that object carries the ignored state with the files,
so nothing says a copy is owed and the record settles,
where it used to promise a copy nobody needed and to name files that were already there.
A look at the destination that fails,
rather than finding no pointer,
keeps the record too:
a directory the person or another process holds closed for a moment is no evidence
that the add left nothing.

A worktree added from the main checkout receives the main checkout's ignored state minus what a new worktree does not need.
Left out by directory name,
wherever the name sits below the main checkout:
a directory that holds a `.git` file or directory (another checkout,
including every registered worktree);
the caches `.pnpm-store`,
`.gradle`,
`.kotlin` and `.zig-cache`;
a `.cache` directory other than the one in the repository root (the root `.cache` holds the tool launchers and generated
inputs that tasks read,
so it is copied);
`incremental` and `zig-global-cache` below a `target` directory;
and the records of earlier runs,
`.monochromatic` below a `node_modules` directory,
`target/verification`,
`mutants.out`,
`mutants.out.old`,
`playwright-report`,
`test-results` and `.serena/cache`.
The run records follow the constant `COPY_RUN_RECORDS` in `src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_prune.rs`,
which is `false`.
A linked or bare source copies everything it ignores except its nested registered worktrees,
and except what a copy may not read,
which is the same for every source:
an entry on another file system (see "What a copy leaves out because it stands on another file system").
An ignored file or directory that the user cannot read,
such as a log written by `root`,
is left out of any copy instead of failing it,
and one stderr line says how many and which first paths:
`monochromatic-git-policy-cli: left out 2 unreadable ignored entries from "/path/to/source": "a/b", "c"`.
An ignored socket,
named pipe or device node,
such as the socket a dev server leaves in `node_modules`,
cannot be copied into another worktree and means nothing there,
so it is left out of the copy instead of failing it,
and one stderr line says which ones:
`monochromatic-git-policy-cli: left out 1 ignored entry that cannot be copied into a worktree from
 "/path/to/source": "node_modules/dev.sock"`.
The rest of the ignored state is copied.

## What a copy leaves out because it stands on another file system

A directory that another file system is mounted on is left out whole:
the copy stays on the checkout's own file system,
so an image or another data set mounted inside a checkout costs a new worktree nothing to read,
because a copy that crossed into another data set would pay for every byte
(`FICLONE` answers `EXDEV` across two of them and `copy_file_range` copies the whole file).
A directory is left out only when copying it would read real blocks from another file system into the checkout's:

- an entry of the walk's own mount is copied,
  whatever device number it answers:
  a file of an overlay whose layers lie on two file systems reports the layer's device number and is the checkout's own file,
  and a btrfs subvolume nested in a checkout reports a device number of its own while a clone still crosses it;
- a second mount of the checkout's own file system is copied:
  a bind mount,
  and any mount of the same btrfs file system,
  whose clone crosses its subvolumes and whose mounts name one source in the mount table;
- everything else is another file system:
  a ZFS dataset,
  a tmpfs,
  and a disk or another btrfs file system mounted inside the checkout.

The walk reads the mount table once for the whole walk,
and only when an entry answers a device number other than the walk root's own,
so a checkout whose ignored files are all its own reads no table at all.
One stderr line says which entries were left out:
`monochromatic-git-policy-cli: left out 1 ignored entry that stands on another file system than
 "/path/to/source" does: "package/vm-builder/cli/output".
The new worktree stays on the checkout's own file system, so the bytes behind it are not read; that entry stays where it is,
and copying one by hand from "/path/to/source" is how the new worktree gets it.`

An entry the wrapper cannot place is left out too,
and the line says what failed rather than calling the entry another file system's:
`monochromatic-git-policy-cli: left out 1 ignored entry from "/path/to/source" because this machine's mount table could not be
read, so the copy could not tell whether it stands on another file system than the checkout's: "cache/data".
It stays where it is, and copying one by hand from "/path/to/source" is how the new worktree gets it.`
The copy clones files with a copy-on-write request,
in parallel on a large tree,
and trusts the clone:
it proves a cloned source file unchanged by its size,
modification time,
change time and inode instead of reading both files again.
A source file written to during the copy still fails the copy,
and a file the filesystem would not clone is compared byte
for byte.
Those lines are the staging step's own,
and the stage keeps them for the command that finishes a copy a kill cut off:
a command run in that worktree later installs the stage and prints the same lines,
so an interrupted copy says what it left out as an uninterrupted one does.
A stage an earlier release filled holds no such record,
and the command that finishes it says nothing about what its copy left out.

## Development

The commands below run in the repository that holds the crate,
[Aquaticat/Monochromatic][repository],
from the repository top level.
Every task runs through `pants --no-pantsd`,
with `export-codegen` for an `adhoc_tool` target and `run` for a `run_shell_command` target.

```sh
# Run from the repository top level.
pants --no-pantsd export-codegen //package/git-policy/cli:native.check
pants --no-pantsd export-codegen //package/git-policy/cli:native.clippy
pants --no-pantsd export-codegen //package/git-policy/cli:native.build
pants --no-pantsd run //package/git-policy/cli:native.test.host -- <test name filter>
pants --no-pantsd run //package/git-policy/cli:native.test.binary.host -- <test name filter>
pants --no-pantsd run //package/git-policy/cli:native.test.host.btrfs -- <test name filter>
pants --no-pantsd run //package/git-policy/cli:native.rented.check -- <machine>
pants --no-pantsd run //package/git-policy/cli:native.rented.clippy -- <machine>
pants --no-pantsd run //package/git-policy/cli:native.rented.test -- <machine> <test name filter>
pants --no-pantsd run //package/git-policy/cli:native.rented.test.binary -- <machine> <test name filter>
pants --no-pantsd run //package/git-policy/cli:native.rented.destroy -- <machine>
pants --no-pantsd run //package/git-policy/cli:native.rented.destroy -- --all --prefix <the round's two letters>
pants --no-pantsd run //package/git-policy/cli:native.release.host-controls
pants --no-pantsd run //package/git-policy/cli:native.test.container
pants --no-pantsd run //package/git-policy/cli:native.test.container -- --test-filter <test name filter>
pants --no-pantsd run //package/git-policy/cli:native.ts-checks
pants --no-pantsd run //package/git-policy/cli:native.install -- --dry-run <version>
```

- `native.check` type-checks every target.
  `native.clippy` lints every target with warnings denied.
  `native.build` writes the debug executable to `package/git-policy/cli/target/debug/monochromatic-git-policy-cli`.
  The program at that path is the one this build compiled from this checkout's sources,
  or the task fails naming the path,
  and it leaves no older program there.
  It removes the program standing at the path,
  and this crate's own build units,
  then builds,
  because Cargo calls a unit fresh when none of its sources is newer than the state a build recorded,
  and a worktree or a build directory can arrive holding another checkout's state
  (`doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md`).
  `native.build.release` does the same for `target/release/monochromatic-git-policy-cli`.
  Both refuse a target directory Cargo resolves outside this package's own `target/`,
  because a program built elsewhere would leave the path its tasks name holding an earlier build's.
- The five `native.rented.*` tasks run the crate's check,
  its clippy,
  and the two test targets on a machine rented on OVHcloud instead of on the workstation,
  because one build of this crate holds 2.6 to 4.8 GiB
  and the rounds share one machine
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Demanding work goes to rented machines,
  the firewall is opened beforehand,
  and paused rounds resume by search").
  `native.rented.test` runs the library's controls
  and `native.rented.test.binary` the executable's,
  each repeating its own local task's cargo line word for word.
  The check and Clippy only compile,
  so with `--backend auto` they rent a container and no machine:
  the container fetches this worktree's pushed commit,
  installs the Rust release `chromapm.lock.json` pins,
  runs the same cargo lines,
  and is gone when the call ends.
  It keeps nothing for a next call,
  its output appears when it ends,
  and a commit the public remote cannot serve goes to a virtual machine as before.
  The two test actions mount a btrfs disk and always take a virtual machine,
  and so does every action on a backend that names one provider's machines.
  On Google Cloud the machine these calls make carries `--delete-after`,
  so Google deletes it when nobody is left to destroy it:
  one call of each action
  (preparation,
  commit fetch,
  the action and following their three logs),
  then the removal,
  from the bounds those steps run under
  (`package/git-policy/cli.container-tests/src/rented_machine_delete_after.rs`).
  The end is set when the machine is made,
  and a later call that finds the machine cannot move it,
  so Google can delete a machine in the middle of a round or a call that runs past it;
  the call after that makes a new machine and builds from nothing.
  Each takes the machine's name after the action,
  and the backend is named the way every guest task of this package names it
  (`--backend <kind>` after the action,
  or `MVM_BACKEND`),
  so no task here names a backend itself.
  A call makes the machine when the listing holds no machine of the round's prefix,
  which is the first three characters of the machine's name,
  prepares it once,
  checks that this worktree's commit is pushed,
  fetches that full commit from its anonymous public remote on the machine,
  refuses an unpushed commit here with the command that pushes it,
  falls back to pushing this worktree's snapshot with one line when the remote does not answer,
  runs the action's own cargo line,
  ends a test action with the names and count of the controls that reported they did not run,
  and ends with the action's exit status;
  a `check` call also compiles the fuzz sidecar beside this package
  (`package/git-policy/cli.fuzz`) after that line,
  so a trait item or a record this crate moves leaves a round's own check red instead of a sidecar nobody can build:
  the sidecar's README holds the record,
  and `sidecar_words_and_action_lines_match_the_flag_terms` and `sidecar_entries_and_manifest_match_the_snapshot_terms` in `package/git-policy/cli.container-tests/tests/remote_prepare_sidecar_terms_tests.rs` fail when the check action stops naming it;
  the machine keeps its build folder,
  so a second call compiles only what changed,
  a call refuses to make a second machine beside one of the round's prefix,
  and `native.rented.destroy` takes two forms:
  with a machine's name it ends that machine and `<machine>-checks` and nothing else,
  says a named machine never made or already gone counts as done and exits zero,
  and leaves another round of the prefix alone;
  with `--all --prefix <the round's two letters>` it says first what it ends and whose round still answers,
  then ends every machine of that prefix one name at a time,
  names the machine a failed step left and goes on to the names after it,
  and reads the listing again before it says nothing of the prefix is left.
  The call's last line is the one a round acts on,
  and every way out of a destroy prints one:
  nothing of the selected machines stands,
  and only a listing that named none may say so;
  the machines that still stand,
  each with the command that ends it;
  that the listing could not be read,
  so nothing is known and the same call is run again;
  or that a step failed on a machine the listing no longer names,
  in which case that machine is gone and its failure is no reason to run the call again.
  The guide's section on one round's rented machine,
  in `doc/how-to-write-this-packages-code-and-tests.md`,
  is the order a round types them in
  and what cannot run there.
- A development or test build writes incremental data for this crate's own units and for no other crate's,
  which is what makes the rebuild after an edit cheap:
  `[profile.dev.package.monochromatic-git-policy-cli] incremental = true` sits beside
  `[profile.dev] incremental = false` in `Cargo.toml`,
  which is form D of the proposal `doc/planning/cli-git-development-profile-after-the-move-to-the-new-drive.md`,
  taken as its pick with the owner's veto open
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  "The wrapper's development profile and the cleanup service").
  The six repository path crates and every registry crate keep none,
  and the gate's image and the guests' release builds set their own settings,
  so neither of those is reached by these two tables.
- This package formats with the root `rustfmt.toml` through its `format.rust` task
  (`pants --no-pantsd export-codegen //package/git-policy/cli:format.rust`,
  an `adhoc_tool` running `cargo fmt`),
  unlike the Rust packages that carry a `lint.rustfmt` task.
  Its sources were not laid out that way before:
  `cargo fmt --check` in the gate image reported 1975 files on 2026-11-19,
  on `main` as much as on any branch.
  The checks this package keeps are the tasks listed here,
  `format.rust.check`,
  which changes nothing,
  and the repository linter.
- Every process a unit test starts dies with the test thread,
  however the test ends:
  start helpers with `spawn_owned` in `src/the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs`,
  which gives the helper a process group of its own
   (so what it starts dies with it) and kills the group when the thread's fixtures are removed,
   the moment a failing or panicking test unwinds (`a_loop_started_by_a_panicking_test_is_gone_when_the_test_ends`).
  A shell loop that a failing push-progress test never ended ran for 87 minutes on 2026-11-03 before this.
- `native.test.host` runs the unit tests and `native.test.binary.host` runs the tests that start the built executable,
  both against the host's Git while iterating.
  Both build with the Cargo feature `test-only-switches`,
  as the gate's image does,
  because a control arms its own `CLI_GIT_TEST_ONLY_*` variable and a build without that feature reads none of them;
  `native.clippy.test-only-switches` lints that build,
  and `native.clippy` lints the release's,
  which holds no such read
  (`doc/decision/cli-git-test-only-switches-compiled-out-of-release.md`).
- The gate's tests keep their fixtures on a tmpfs the test container makes:
  `--tmpfs /work/package/git-policy/cli/target/gate-fixtures:rw,size=768m,mode=1777` and
  `--env CLI_GIT_TEST_ROOT=/work/package/git-policy/cli/target/gate-fixtures`
  (`package/git-policy/cli.container-tests/src/gate_manifest_fixture_root.rs`),
  `CLI_GIT_TEST_ROOT` being the variable both faces of the suite already read to move their fixture root.
  The root stays below the image's `/work` tree,
  where the root it replaces was,
  because a fixture crate that runs Cargo reads the vendored-source mapping in `/work/.cargo/config.toml`
  from its ancestors;
  two `package_repair_prewarm_job` controls build a fixture workspace offline and need that mapping.
  Without it the fixtures inherit the container root's file system,
  which on a rootless podman whose storage sits on a ZFS dataset is a user-space
  `fuse.fuse-overlayfs` mount over that dataset:
  the mount records no birth time,
  is on neither of the product's local-file-system lists,
  and makes Git refuse `core.fsmonitor`,
  and the dataset under it refuses a name that is not UTF-8 under `utf8only=on`.
  The investigation measured those facts,
  and the causes that follow from them,
  behind 185 failures of the suite on this host (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`).
  A tmpfs answers all four the way the kernel overlay of the earlier btrfs host did.
  The size is a ceiling under the container's memory bound,
  because tmpfs pages count against that bound:
  the integration pass of 2026-11-19 ran a whole suite there,
  and its kernel `memory.peak` was 1123.8 MiB of the 2048 MiB bound,
  while the highest charge any sample read,
  with 3 s between iterations,
  was 953.1 MiB,
  170.7 MiB below that peak,
  which is why its figures are the samples' and not the run's.
  The bound beside the kernel's peak leaves 924.2 MiB for fixtures,
  so the 768 MiB ceiling sits 156.2 MiB below that,
  and a run whose other pages hold to that peak meets the ceiling before the memory bound
  (`perf/gate-resource-peaks-2026-11-19-integration-pass.jsonl`,
  with the reasoning behind the 768 MiB value in `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`);
  a gate review's run on the same code apart from the repaired location controls,
  whose sampler record is not kept here,
  read 916.4 MiB of `memory.peak` and a 221.4 MiB sampled fixture peak,
  of which the ceiling is 3.47 times.
- The controls that need a btrfs filesystem cannot run in the workstation gate container,
  whose fixture root is that tmpfs and never a btrfs filesystem:
  each one prints `BTRFS CONTROL NOT RUN: <control> (<what its fixture root is on>)` and passes there.
  The rented gate's suite container bind-mounts the Btrfs folder the machine preparation mounted at
  `RENTED_BTRFS_ROOT` as its `CLI_GIT_TEST_ROOT`
  and sets `CLI_GIT_REAL_BTRFS_ROOT` to the same folder
  (`package/git-policy/cli.container-tests/src/remote_verdict_program_bounds.rs`),
  so the btrfs and real-subvolume controls run on a real btrfs filesystem there;
  where a machine has no btrfs folder its gate verdict names the count of controls that did not run and is not green
  unless every skip is the acknowledged off-btrfs control.
  `native.test.host.btrfs` is the other half of that bargain.
  It points `CLI_GIT_TEST_ROOT` at `${HOME}/temp/agent/cli-git-btrfs-fixtures`
  (or at the directory that variable already names),
  unsets `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED`,
  and runs every target on that root with `--success-output=final`,
  so a control that cannot run fails the run with the filesystem it found instead of passing,
  a control that had nothing to check here names itself in the log,
  its last lines name each control that did nothing and count them
  (`package/git-policy/cli.container-tests/src/bin/run_btrfs_host_tests.rs` prints them through
  `not_run_control_lines_from_lines_of` in `package/git-policy/cli.container-tests/src/rented_options_not_run_controls.rs`),
  and no list of control names has to stay current.
  Selected by name,
  the same controls are the `btrfs_*` tests of the library and the binary-level controls that call
  `on_btrfs_or_acknowledged` (`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_btrfs_controls.rs`).
- The control that needs a real ZFS mount follows the same rule,
  under `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED`:
  the gate image sets it because its fixture root is that tmpfs and never a ZFS dataset,
  `native.test.host.btrfs` sets it because its root is btrfs by definition,
  the four rented actions set it because the root a rented machine prepares is its own btrfs filesystem,
  never a ZFS dataset,
  and `native.test.host` leaves it unset,
  so on this ZFS host `which_kind_of_disk_a_folder_is_on_tests::zfs_a_real_mount_answers_with_its_kind`
  in `src/linux_file_and_disk_calls/which_disk_a_folder_is_on/` reads a real dataset
  and elsewhere an unacknowledged run fails it rather than passing a control that never ran.
  Two facts a person running it here meets:
  `native.test.host` needs `cargo-nextest`,
  which this host does not install
  (`error: no such command: nextest`;
  `cargo test --lib -- fs_kind worktree_clone_domain ...` runs the same controls),
  and the same filters select the btrfs controls,
  which need `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1` on a host with no btrfs,
  which the task does not set.
- The controls that need `strace` follow the same rule,
  under `CLI_GIT_STRACE_ABSENT_ACKNOWLEDGED`:
  the budget,
  fault,
  child-bound,
  file-trace and stop-lock controls run a command or a service under the tracer,
  so a run without it fails each of them with both ways forward,
  and a run that states the absence is known gets one line per control that did not run
  (`STRACE CONTROL NOT RUN: <control> (...)`).
  Nothing in this repository sets that acknowledgement,
  because the gate image installs `strace`
  (`native-test-base.Containerfile`) and every host task runs where it is installed;
  an image or a machine that loses the tracer is red rather than green with every traced control unchecked.
  One function serves every site
  (`strace_available_or_acknowledged` of
  `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/strace_the_controls_run_under.rs`),
  so no list of control names has to stay current.
- The controls that prove the upload against the real `git-lfs` run in the gate,
  which is why the image installs the program
  (`doc/troubleshooting/git-policy-cli-gate-skips-the-real-git-lfs-controls.md`):
  the test image sets `CLI_GIT_REQUIRE_REAL_GIT_LFS=1`,
  and a control that would have printed `skipped: git-lfs is not on PATH` and passed fails instead,
  naming the variable and the image step,
  so an image that loses the program is red rather than silently empty.
  The four end-to-end carry controls of `binary_push_programs_end_to_end_tests.rs` run in that image too,
  which is why every list they hand a push names folders of their own fixture:
  the stand-in's folder or the red arm's,
  and a folder of links to the programs a push needs.
  A list that named `/usr/bin` or `/bin` would find the image's real `git-lfs`
  before the stand-in,
  or take the place of the refusal a control proves,
  so no control of that file declines to run anywhere.
  Three other controls prove the refusal for a program the list does not hold,
  and each gives its push a `PATH` made of a folder of its own fixture that links only the programs the push needs,
  so a machine with `git-lfs` in `/usr/bin` runs them green
  (`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support.rs`,
  `path_of_a_folder_that_links_only`).
- The controls that need a kernel namespace fail the same way rather than passing unrun,
  and the acknowledgement variable each refusal names is the only thing that lets one skip:
  `CLI_GIT_TEST_NO_USER_NAMESPACES=1` for the controls that judge root-owned files inside an unprivileged user namespace,
  and `CLI_GIT_TEST_NO_MOUNT_NAMESPACES=1` for the control that needs a mount in a mount namespace of its own.
  A control that does not run prints a line naming what the host refused and passing,
  and every such line holds the same words,
  `NAMESPACE CONTROL NOT RUN: <control> (<what the host refused>)`:
  the words before them say which capability was missing,
  `MOUNT` for the control that needs a mount in a mount namespace of its own
  and `USER` for the binary-level control that needs an unprivileged mount,
  so a search for the shared phrase finds every control that skipped,
  and a run that states no variable fails naming the one to set.
  The gate image sets neither,
  because this host allows both
  (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/root_namespace_test_support.rs`,
  `src/linux_file_and_disk_calls/file_operations_that_never_follow_a_link/fs_beneath_walk_chain_tests.rs`).
- A control that makes a file or folder whose name is not valid UTF-8 asks its own fixture root
  whether the name can be made there,
  and where it cannot it runs inside the same kind of namespace,
  with a tmpfs mounted at that root
  (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/fixture_root_taking_any_name.rs`,
  entered by `in_a_fixture_root_taking_any_name` in
  `src/the_real_git_and_the_stand_ins_a_control_starts/fixture_root_taking_any_name_of_unit_tests.rs` for the unit controls,
  and in `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_directories.rs` for the binary ones).
  This host's home dataset refuses such a name under `utf8only=on`,
  and the gate's fixture root is already a tmpfs,
  so the gate answer is "it can" and no namespace is started there;
  on the host the control mounts its own tmpfs rather than failing,
  and a control that cannot start one prints the line above and fails unless the run acknowledged
  `CLI_GIT_TEST_NO_USER_NAMESPACES=1`
  (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
  "Cause A is answered by the controls themselves").
- A wrapper release waits for that run,
  unless the version is an alpha:
  `native.release` dispatches nothing until `native.release.host-controls`
  (`run_release_host_controls` of `package/git-policy/cli.container-tests`) reports that every control passed on this host,
  and that program is what the crate's entry in `package/crate-release/cli/releasable-crates.json` names as its
  `dispatchGate`,
  so the dispatch runs it after every refusal that costs nothing and before it starts the workflow
  (`package/crate-release/cli/README.md`).
  It runs `native.test.host.btrfs` with its own deadline of three hours,
  three times the 3286 seconds a full run took on this host on 2026-11-10,
  and it refuses the release when a test failed,
  when a control printed `BTRFS CONTROL NOT RUN` for any reason but needing a filesystem that is not btrfs,
  when the deadline stopped the run,
  or when the run holds no passing status line for a control the gate requires by name
  (the ioctls,
  the migration,
  and one binary-level control).
  The refusal names what refused
  and what a person does on a host that has no btrfs filesystem to run the controls on.
  `--dry-run` skips the controls and says so,
  because a dry run runs nothing their evidence would cover.
  The owner chose "Before each release (Recommended)" on 2026-11-10:
  "A wrapper release waits for that run,
  and a skipped test fails it."
  On 2026-11-11 he added,
  "make the release pipeline avoid running any extra work for alphas",
  after "Release now,
  fixes in alpha.11".
  The coordinator reads the later words as:
  an alpha release no longer waits for the controls,
  and every other release still does,
  which is what `--crate monochromatic-git-policy-cli` of the dispatch command does,
  through the label rule and not a list of versions here
  (`package/crate-release/cli/README.md`,
  "What an alpha release leaves out").
  An alpha is therefore released without this host's btrfs controls,
  and `native.release.host-controls` is still the task that runs them for every other release.
  A control that needs a filesystem that is not btrfs does print that line on this host,
  which is the one such line a green release run holds
  (`doc/troubleshooting/nextest-hides-a-passing-tests-output.md`).
- `native.release` starts a wrapper release and `native.release.wait` follows it
  (`package/crate-release/cli/README.md`).
  A wrapper release runs two workflows:
  `crate-release.yml` bumps the version on a release branch that starts at the released commit
  (`--commit <sha>`,
  or the head of `main` at the dispatch),
  checks the crate (an alpha is released without that check),
  and the `cargo-publish.yml` run that its `publish` job dispatches on that branch publishes the crate,
  builds the tarballs of the GitHub release
  and merges the bump into `main`.
  Both are followed to their own end,
  reading what each run says about itself with `gh run view --json=createdAt,status,conclusion,jobs`:
  a release run that passed is reported as passed,
  a run that failed names the job and the step that did not pass,
  and a run that is still building says which jobs it waits for
  (`doc/troubleshooting/gh-run-watch-exit-status-conflates-failures.md`).
- A release note is one line of at most 200 characters,
  and it is the argument the person hands `native.release`
  (`package/crate-release/cli/src/commit-message.ts` holds its length and its shape),
  so nothing that task prints can reach it:
  what a release carries is read before the note is written.
  The record of a release's contents is the commits between the release before it and the commit being released,
  which is one merge per round with its subject and its body
  (`git log --oneline <the commit the release before it made>..<the commit being released>`),
  beside this crate's own records and tests in that range.
  The two facts a note leaves out are read from this crate's `Cargo.toml` and `Cargo.lock` at those two commits:
  the linter row the release links,
  which this crate's own row names and no note repeats (see "Requirements"),
  and every locked package whose version moved between them.
- `native.test.container` is the authority.
  It builds the crate and runs the tests in bounded containers with the Rust toolchain `chromapm.lock.json` records,
  pacman's current Git and no network,
  and it runs Clippy from that same toolchain mounted read-only.
  The test run and Clippy start together,
  one container each,
  and the gate waits for both:
  a Clippy compile behind the suite was a fifth of the gate's wall time while the two checks had nothing to say to each
  other,
  and either one still fails the gate on its own
  (`package/git-policy/cli.container-tests/src/gate_checks_pair.rs`).
  Each check is given one hour,
  three times the slowest measured phase of the gate,
  and a check that reaches that bound stops the client that ran its container,
  removes the container by the ID file that client wrote,
  and reports the bound it missed
  (`package/git-policy/cli.container-tests/src/gate_child_container.rs`).
  The gate waits three minutes past that bound for a check which never settles at all,
  then refuses naming both checks,
  so a container that never ends refuses the gate instead of holding a release open
  ("nothing should ever wait forever or indefinitely").
  Before it copies or builds anything it runs `lint.sidecar-locks`,
  so a sidecar lock this package's dependencies moved past stops the gate in milliseconds
  instead of surfacing later in the sidecar's own build.
  Set `GIT_POLICY_NATIVE_IMAGE_TAG=<name>` to keep the images of parallel runs apart.
  The Clippy step mounts the Rust toolchain `chromapm.lock.json` records,
  not the one the caller's environment resolves (`gate_clippy_toolchain` in `package/git-policy/cli.container-tests/src/gate_arguments_clippy_toolchain.rs`):
  `rustup which` names that toolchain's own sysroot,
  and the gate refuses,
  naming the missing component and the command that installs it,
  when the sysroot holds no Clippy.
  A sysroot taken from the environment was rustup's default `nightly`,
  which has no Clippy component,
  so the image's older `clippy-driver` compiled this crate against metadata a newer rustc wrote
  and the step failed with E0514.
  The test run uses `cargo nextest run --no-fail-fast`,
  so every test runs even after a failure and one flaky test never hides the rest;
  the exit status is still non-zero,
  and nextest prints its summary and the list of failed tests last.
  `--test-filter <name>` after the `--` of the task narrows that run to the tests nextest's own name filter matches,
  in the same image and with the same build (`gate_test_filter_of` in `package/git-policy/cli.container-tests/src/gate_arguments_test_filter.rs`):
  the filter is appended to the image's own `CMD` words as one argument,
  so a filtered run compiles and starts what the whole gate compiles and starts.
  It changes no other step,
  so Clippy still runs and still fails the gate,
  and a control that failed once in a gate is rerun in that gate's image
  rather than against the host's Git (see issue 6438 entry 1).
  Without the option the task gives the suite's container exactly the arguments it gave before,
  and the whole gate runs.
  A filter with no value,
  an empty one,
  and an option the task does not know are refused with the option named.
  The image build is layered so that a rebuild reuses everything the change did not reach,
  with no network and `--locked` throughout (`package/git-policy/cli.container-tests/src/container_image_containerfile.rs`,
  `source_snapshot_layered.rs`):
  - The dependency layer compiles every registry crate from the manifests,
    the lock files,
    the vendored sources and empty stand-in source files,
    so its cache key holds no source file.
    Only a change to a manifest or a lock file rebuilds it,
    which includes a version bump of the crate or of a path crate.
  - The path-crate layer copies the JSONC crate and the scanner with its engine and compiles them (the scanner's
    build script precompiles the embedded baseline),
    so it is rebuilt only when one of them changes.
  - The subject layer copies the wrapper's `src`,
    `README.md` (the tests include it) and `SPEC.md` (a control reads it),
    and compiles only the wrapper,
    so a test sidecar edit or a source edit recompiles one crate.
  - The linter stage follows the same split:
    its registry dependencies compile from stand-ins,
    then its own sources.
  - Each real-source layer touches the copied files in the same step,
    because Cargo compares file times with the stand-in build and would otherwise treat the stand-in output as current.
  - Build cache mounts (`RUN --mount=type=cache`) are not used:
    they keep `target/` outside the image,
    but the test run,
    the planted controls and the mutation campaigns reuse the image's own `target/`,
    so the compiled output has to stay in the image.
  - The image build keeps the same CPU limit as the run.
    In paired builds at the same time,
    a cold dependency layer compiled about 1.7 to 1.9 times faster with
    `--cpus 4` than with the default (47 s and 58 s against 23 s and 31 s) and the path-crate layer about 1.6 times
    faster,
    while the wrapper-only layer that a test or source edit rebuilds did not change (about 12 s either way).
    A cold build happens only after a manifest or lock file change,
    so the default is unchanged;
    pass `--cpus 4` after the `--` for that case (the test concurrency follows it too).
  - Every build step costs a fixed amount on a busy host (measured as tens of seconds,
    up to minutes,
    for a step that does no work),
    so the Containerfile keeps its step count low and puts the steps that rarely change first.
  - Every container this gate starts carries its run's own name and label,
    `gpc-gate-<run id>-<suite|clippy>` and `dev.monochromatic.git-policy.gate-run=<run id>`
    (`package/git-policy/cli.container-tests/src/gate_manifest_run_containers.rs`),
    the run id being the random name of the run's evidence directory.
    The gate prints the run id before it builds anything,
    each container's name and label before that container starts,
    and each container's ID as podman writes it to the run's ID file,
    which is before the container's own output,
    and records all of it in `target/verification/<run id>/manifest.json` as each ID is read,
    so a gate killed without unwinding still leaves them.
    Several sessions gate this machine at once,
    so stop your own gate and nothing else.
    `systemctl --user stop gpc-gate-<label>-<stamp>.service` ends a gate `native.gate` started.
    In every shape probed on 2026-11-21,
    stopping the unit sent SIGTERM to the `podman run` client,
    which passed it to its container
    (`sleep` and `sh` workloads,
    one of them through the gate's own `runGateContainer`;
    the gate's suite container itself was not tried).
    A container whose workload the signal killed was left exited and unremoved,
    and `podman ps` still printed it as `Up` until a podman command that checks it ran;
    one whose workload exited on the signal was left nowhere.
    So after a unit stop,
    `podman ps --all --filter label=dev.monochromatic.git-policy.gate-run=<run id>` lists what is left,
    and `podman rm --filter label=dev.monochromatic.git-policy.gate-run=<run id>` clears it.
    A container still running,
    such as one a gate started by hand left behind,
    is stopped by label.
    Naming a container fails when it already ended:
    `podman stop gpc-gate-<run id>-<suite|clippy>` exits 125 with "no such container",
    and Clippy's container has usually ended by the time the suite's does.
    Name none instead:
    `podman stop --ignore --filter label=dev.monochromatic.git-policy.gate-run=<run id>`
    stops exactly this run's containers,
    and `--ignore` keeps an ended one from failing the command.
    A gate started by hand from a terminal has no unit to stop;
    its containers are stopped by that same label command.
    `podman ps --filter label=dev.monochromatic.git-policy.gate-run=<run id>` lists exactly one run's containers,
    and a container whose label is another run's belongs to another session's gate,
    which is never stopped (issue 6334;
    the two gates of 2026-11-21 that ended by a signal nobody attributed are in
    `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
    cause J).
- `pants --no-pantsd export-codegen //package/git-policy/cli:native.perf` builds the release executable.
  It measures the latency the wrapper adds to forwarded Git commands and to commits (explicit-path and service,
  unsigned and SSH-signed),
  with paired direct-Git samples in disposable repositories.
  It reports the median,
  p95 and median absolute deviation of both sides and the added delta,
  and for each commit the median,
  p95 and maximum of the paired deltas (the wrapped time minus the direct time of the same round).
  It fails when a forwarded command's added p95 reaches the 2,000 ms bound,
  when any commit round's added time reaches `max(5,000 ms, 2 x native time)` of that round (the owner's measure,
  see "Latency requirements"),
  or when any sample fails.
  A broken commit round is named with its round number and what real Git took in it,
  so the line says which round and against which bound.
  [The Rust verdict](../cli.bench/src/latency_verdict.rs) reports sample failures before bound violations.
  For options use `pants --no-pantsd run //package/git-policy/cli.bench:measure`,
  followed by `-- --binary <absolute-path-to-wrapper>` and the desired options.
  `--output <file>` stores the raw samples (baselines live in `perf/`,
  `schemaVersion` 2 adds the paired deltas and names each scenario's `kind`,
  and `schemaVersion` 3 adds each scenario's `pairedRounds`,
  the two times of every round the commit requirement is judged on).
  The [latency checks](../cli.bench/src/latency_judging.rs) run on the
  [recorded baseline](../cli.bench/tests/timing_and_scratch_controls/recorded_baseline.rs)
  and on [edits that break each bound](../cli.bench/tests/timing_and_scratch_controls/derived_judge_cases.rs).
  Options for measuring a commit at the size the person commits at
  (`doc/planning/cli-git-commit-latency-under-disk-pressure.md`):
  `--shape <repository>` makes every fixture a reflink copy of a prepared repository without remotes (a clone of the main
  checkout,
  for example),
  refreshes its index and gives it the tracked file `README.md` to edit;
  `--files <count>` edits and commits that many tracked text files by name in every sample (the size of the commit;
  one by default),
  `--change-rules` appends a comment line to `forbidden-strings.append.local.txt` before every sample,
  so a `--shape` repository whose configuration names that file (this repository's does) meets rules text with no compiled form in the cache;
  it changes nothing a commit reads in a fixture whose configuration does not name the file,
  `--new-files <count>` also creates that many new files per sample and stages them with `git add` before the commit names them (staged additions),
  `--hooks-from <git directory>` copies that repository's policy hooks,
  `--tool <path>` puts an executable such as `git-lfs` on the fixtures' PATH,
  and `--only <scenario,...>` measures the named scenarios.
  `--cold` drops the pack,
  index and packed-refs pages of the fixtures from the page cache before every sample on both sides,
  and `--trace-directory <dir>` leaves an `strace` record of each sample and of each commit service for counting syncs,
  bytes and process starts.
  `--pause <ms>` waits after each sample,
  so the work a commit leaves running after its answer is over before the next one.
  With `--output`,
  the report also holds the wrapped commits' timing records and the service's `answered` lines
  (`evidence`),
  which split a slow sample into its phases.
- `native.lock.members` records a changed dependency list or version in `Cargo.lock` without moving any other locked
  version.
  `native.lock.check` asks cargo whether every manifest the gate builds still resolves against its own lockfile
  through [the lock checker](../cli.container-tests/src/bin/check_tool_locks.rs).
  The Pants task uses paths from the checkout root.
  When a directory or Cargo is unavailable,
  the report includes the directory and the system error.
  The remaining manifests still get checked.
  It prints one line per manifest with cargo's status,
  the directory and cargo's first error,
  and `--refresh` first re-resolves only the entries a raised floor made unsatisfiable,
  which writes a lockfile before it checks again.
  It exits nonzero when any locked check failed.
- `native.ts-checks` runs this package's checks:
  the format check `format.rust.check`,
  the `test` task of `cli.container-tests`,
  of `cli.e2e` and of `cli.mutation`,
  and the type checks `lint.types`,
  `cli.fuzz.lint.types` and `cli.bench.lint.types`,
  or any tasks the command line names,
  each in its own capped systemd scope and all at once,
  and prints one line per check.
  `native.install` moves the installed wrapper to a released version and samples one commit with it
  (`package/git-policy/cli.container-tests/src/bin/install_wrapper.rs`);
  see "The checks and the install" below for both.

A release build of the executable:

```sh
# Run in package/git-policy/cli.
cargo build --release --locked --bin monochromatic-git-policy-cli
```

The release profile keeps `panic = "unwind"` and `overflow-checks = true`.
The linked scanner turns a matcher panic into a failing finding by catching the unwind,
and the crate refuses to compile under `panic = "abort"`.

### The two service-manager proofs

Two tasks prove what a commit asks of a real user manager.
Each starts a disposable container whose init is a system manager,
and that carries a private session bus and a user manager of its own (`package/git-policy/cli.container-tests/src/service_manager_proof_machine.rs`),
so no manager of this host is reached,
and both take the gate image and the releases they run as arguments:

```sh
# Run from the repository top level.
pants --no-pantsd run //package/git-policy/cli:test.service-manager -- --image <tag> --main-wrapper <path>
pants --no-pantsd run //package/git-policy/cli:test.service-manager.install -- --image <tag> --older-wrapper <path> [--candidate-wrapper <path>]
```

- `test.service-manager` (`package/git-policy/cli.container-tests/src/bin/service_manager_proof.rs`)
  proves that a Git command never makes the manager read every unit it holds,
  and that an unrelated `Type=dbus` service and the target bound to it survive first provisioning,
  an upgrade,
  a downgrade,
  two releases used in turn from two worktrees and several callers at once.
  It runs one machine,
  and that machine is the migration:
  the release the account installed from `main` (`--main-wrapper`) provisions it,
  and the release built from this worktree then runs the steps on it.
  No original code runs in it.
  The harm is the fixture's own:
  with the desktop stand-in up it asks the manager for one manager-wide reload,
  requires that the stand-in and its target end,
  starts them again,
  and only then measures the release's steps,
  counting the manager's reloads after that planted one.
  Its printed step says the fixture planted that reload and no release asked for it,
  so a reader cannot take it for something a commit did,
  and a planted reload that did not end the stand-in fails the run,
  which is what keeps the release's `0 time(s)` from being the reading of a blind fixture.
  It also writes `0.6.1-alpha.14`'s service unit text into the machine before the stand-in starts
  (`package/git-policy/cli.container-tests/src/service_manager_proof_scenario.rs`),
  so the steps meet a text no release under test wrote,
  which is every machine that installed a release from before the remedy of 2026-11-12 (`ef1bbc27b6`).
  That text is a copy of the release's own template with its placeholders filled,
  recorded in `doc/planning/git-wrapper-reload-remedy.md`,
  and no older release binary is fetched for it.
  The choice behind the planted reload is the owner's of 2026-12-02,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "Issue 6286:
  the proof of the reload remedy plants one reload".
- `test.service-manager.install` (`package/git-policy/cli.container-tests/src/bin/service_manager_install_proof.rs`)
  proves that an install of one release over the one before it leaves no wrapper unit failing a start,
  and that two commits of one worktree made at once across the upgrade each land once.
  It runs one machine with two worktrees,
  puts the release before this one at `/opt/release-old` and the release being installed at `/opt/release-a`,
  seeds both worktrees through the older release,
  removes that release as an install removes it,
  and makes the installing commit in the first worktree only.
  Its judgement is the container's own manager and its journal:
  the starts,
  the EXEC failures and the start-limit hits of every wrapper unit,
  the units the manager left failed,
  and the commit count the pair added.
  `--candidate-wrapper` names the release being installed;
  without it the task's build of this worktree is the release the proof installs.

Both proofs run every command inside the container as the container's own root,
and the folder Git writes inside it (`/work`) is given to that user before the first Git call
(`package/git-policy/cli.container-tests/src/service_manager_proof_worktrees.rs`):
this host's `git` AppArmor profile grants that folder to its owner alone,
and refuses the `dac_override` capability a process of another user needs to write there,
so a Git call made as anybody but the folder's owner stops the proof before its first commit
(`doc/troubleshooting/git-cannot-mkdir-inside-the-container-proof.md`).

### The release gate

Three tasks start the full gate and read its verdict.
They replace the coordinator's scratch scripts `~/temp/agent/gate/launch-gate.ts`,
`~/temp/agent/gate/relaunch-gate-on-main-tip.ts` and `~/temp/agent/gate/wait-for-gate-verdict.ts`,
which the wrapper's release flow ran many times a day.
The scratch copies stay where they are
until the coordinator has switched over;
nothing in this package reads them.

```sh

From lines 49317 to 49345 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

### The wrapper's full gate runs after each release (2026-11-14, answered by 15:15:27-05:00)

Asked through the question tool whether the package's full container gate
(`native.test.container`:
the whole suite and Clippy in bounded containers)
runs for each alpha release,
with three options
(after each merge without blocking,
as now with no gate,
before every release)
and what was so by then:
`0.6.1-alpha.28` to `0.6.1-alpha.32` went out on each integration pass's own checks,
and three library tests are red on `main`,
so the gate does not pass today.

- The owner's answer,
  typed and not one of the three:
  "Gate after release."
- What this session does by it:
  a release is dispatched,
  awaited and installed as before,
  on the pass's report;
  then `pants --no-pantsd export-codegen //package/git-policy/cli:native.gate.main-tip` starts the gate on the commit `main` points at,
  which holds the release's bump,
  and `native.gate.verdict` reads its verdict.
  The verdict is recorded with the release in this file.
  A failure the red list of `main` does not explain goes to an author as a finding;
  it does not hold the next release.

# Run from the repository top level.
pants --no-pantsd run //package/git-policy/cli:native.gate -- <worktree name or full path> <label>
pants --no-pantsd export-codegen //package/git-policy/cli:native.gate.main-tip
pants --no-pantsd run //package/git-policy/cli:native.gate.verdict -- <log path> <deadline seconds>
```

- `native.gate` starts `native.test.container` as its own transient systemd user unit,
  which is the image build,
  the compile,
  the whole suite and Clippy,
  and prints `<unit>.service=<log path>`.
  It answers as soon as systemd has queued the unit,
  so nothing waits an hour for a run.
  Stopping that unit ends the gate,
  and its `podman run` clients passed the SIGTERM on to their containers in every shape probed
  (the gate's suite container itself was not tried);
  what may be left,
  and how to list and clear it by this run's label,
  is in the `native.test.container` bullet of "Development";
  never stop or remove a container whose label is not this run's.
  The label is what the gate covers,
  in lowercase letters,
  digits and hyphens:
  it names the unit,
  the log file and the image tag of the tested image,
  all three `gpc-gate-<label>-<stamp>` with a second-precise timestamp
  (`package/git-policy/cli.container-tests/src/gate_arguments_unit_name.rs`).
  `--repository <path>` names the checkout the worktree belongs to
  (otherwise the nearest folder above the caller whose `.git` is a folder),
  `--log-directory <path>` names the log folder
  (otherwise `${HOME}/temp/agent/gate`,
  or `GIT_POLICY_GATE_LOG_DIRECTORY`),
  and `--unit-cpu-quota`,
  `--unit-memory-max`,
  `--unit-tasks-max`,
  `--unit-io-weight`,
  `--container-pids-limit`
  and `--container-memory` override the caps every recorded gate ran with,
  which are documented with what sized each one in `package/git-policy/cli.container-tests/src/gate_arguments_caps.rs`.
  `--container-memory <size>` is what a host that cannot spare the containers' own measured bounds passes:
  it becomes the task's `--memory`,
  which bounds the suite's container,
  the image build and Clippy together,
  and it is the only way a gate started as a unit can lower them,
  because the unit's own command line is the one this command builds.
  A worktree that holds no `package/git-policy/cli` is refused before the unit starts,
  because systemd would otherwise fail at `CHDIR` with an empty log.
- `native.gate.main-tip` detaches the gate worktree
  (`--worktree <name>`,
  default `gate-wrapper-next-alpha`,
  or `GIT_POLICY_GATE_WORKTREE`) at the commit `main` points at now,
  then starts a gate there labelled `<worktree name minus gate->-on-<sha>`,
  so the log names the commit it tested,
  and starts the package's checks on that same worktree,
  the ones `native.ts-checks` runs,
  which is the owner's answer of 2026-11-30
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Where the wrapper package's TypeScript checks start").
  The checks are their own transient unit,
  `<gate unit>-ts-checks`,
  capped at 200 per cent CPU,
  1G of memory,
  256 tasks and disk weight 1,
  and each check runs in a capped scope of its own,
  so the checks take about a minute beside a gate that takes the better part of an hour.
  What the gate itself runs is unchanged.
  The checks' log is `<gate unit>-ts-checks.log` beside the gate's,
  and their answers lie in `<gate unit>-ts-checks/`,
  a folder named after the gate's own unit,
  which carries the commit:
  answers another gate or another commit wrote are never read as this gate's.
  The worktree has to exist already:
  the task moves it and never makes one,
  so a checkout without one fails before a gate starts.
  It prints `gate worktree at <sha>`,
  `launch status <n>`,
  and `checks status <n>`,
  and a worktree holding uncommitted work is not moved:
  the status is printed and the command exits 2,
  because another session's work is never thrown away (rule `EC1`).
  Without a gate there are no checks beside it:
  a refused gate start queues no checks and leaves no answer folder,
  and the command exits 1.
  Run it from a folder inside the checkout,
  or name the checkout with `--repository <path>`.
- `native.gate.verdict` waits,
  bounded,
  for the gate log to hold a verdict
  and prints it with nextest's summary and every line that names a failure.
  A gate is read from its log and never from its unit:
  the unit is started with `--collect`,
  which unloads it when it ends and makes `systemctl show` report the defaults of a unit that does not exist
  (`doc/troubleshooting/systemd-run-collect-reports-success-for-a-failed-unit.md`).
  The unit therefore writes its own exit status as the log's last line,
  `gate-exit-status=<n>`,
  and that line is part of the printed verdict,
  whatever that status was:
  the gate's own answer is that line,
  never this command's exit status.
  After the gate's lines come the answers of the two checks started beside it,
  read from the folder the gate's own unit names,
  so a gate with no checks beside it,
  which is every gate started by hand or by an older command,
  prints that none were started and never earns a zero.
  For each check the reader prints `passed`,
  `failed` with the lines the check named,
  `still running`,
  or that the run ended without an answer for it.
  Its exit status is 0 only when a verdict arrived and every check passed,
  2 when a verdict arrived but a check is red,
  still running or missing,
  and 1 when no verdict arrived at all.
  `--poll-milliseconds` sets the interval between two looks
  (default 20 seconds,
  shortened to what the deadline leaves).
  A wider caller can name what ends the wait and what it prints then:
  `--marker <text>` waits for another line than the exit status
  (the older waits spelled their own markers,
  `exit=`,
  a nextest tag or a sentence),
  `--unit <name>` ends the wait as soon as systemd reports that unit stopped,
  so a gate that died is reported at once instead of at the end of the deadline,
  and `--tail-lines <count>` sets how many of the log's last lines a wait without a verdict prints
  (30 by default,
  none with 0).
  A wait that ends without a verdict names its reason,
  `no verdict in <log> within <n> s` or `unit <name> stopped without a verdict in <log>`.

### The gate on a rented machine

One task runs the same four steps of the gate on a machine this round rents,
with the package's two checks on a second rented machine at the same time,
and answers with one status for both:
`native.rented.gate`
(`package/git-policy/cli.container-tests/src/bin/run_remote_gate.rs`).
On the machine it runs `run_remote_verification_program` of the same crate,
which the computer that starts the gate builds
(see "The gate's program is built where the gate is started").
It is the four everyday rented actions' route made wider
(`native.rented.check` and the three beside it):
the same recipe makes and takes the machine away,
the same detached script streams its own output,
and the same account runs the work.

```sh
# Run from the repository top level. Every step gives the round's own two letters with --prefix, and the
# machine's name begins those two letters and the hyphen after them. The sample name and the sample prefix word
# are refused on purpose, so a pasted example reaches no provider. Beam takes four vCPUs and Google Cloud
# and the virtual provider take eight, with sixteen and thirty-two gibibytes; OVHcloud takes its catalogue flavor.
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- --backend beam --prefix sample sample-r1
# Add --keep-machine when the next call will use the machine at once;
# without it the call destroys the machine at its end.
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- \
  --backend beam --prefix sample --keep-machine checks sample-r1
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- --backend beam --prefix sample checks sample-r1
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- --backend beam --prefix sample destroy sample-r1
# Add --all to end every machine of the prefix, after it says which names it ends.
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- --backend beam --prefix sample destroy --all
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- --backend ovh --prefix sample --flavor c3-16-flex sample-r1
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- --backend auto --prefix sample sample-r1
```

- A call makes the machine when the listing holds no machine of the round's prefix,
  which is the first three characters of the machine's name,
  refuses another machine of that prefix (its own checks machine is the one it allows),
  prints its first line with the provider and the machine it names,
  and,
  through `auto`,
  reads the concrete provider the create landed on from `mvm`'s provider record
  and shows it on the line and in the destroy and listing sentences;
  the listing rows name the provider after the machine's state,
  so a reader sees where the round's machine stands.
  It prepares the machine,
  checks that this worktree's commit is pushed,
  fetches that full commit from its anonymous public remote on the machine,
  refuses an unpushed commit here with the command that pushes it,
  falls back to pushing this worktree's tracked files with one line when the remote does not answer,
  runs the gate's own steps there,
  streams the machine's output
  and ends with the status of the whole thing:
  zero only when the gate's own program,
  the four controls of a PID namespace its suite's container cannot run,
  and both checks answered zero.
  A check that ended non-zero,
  one stopped at the deadline it was given,
  and one that left no answer at all are each printed with the check's own name
  and with the sentence `, so this gate is not green`,
  and any of them leaves the call red
  (`package/git-policy/cli.container-tests/src/remote_verdict_verdict.rs`).
  A `checks <machine>` call ends red the same way,
  with the status its own script's read-back gave and with every check's line printed.
  `--prefix <the round's two letters>` is the round's own prefix,
  and no round edits a source file to give it:
  a call that gives none is refused before any machine is made,
  with a sentence saying what to give,
  a word that is not those two lowercase Latin letters,
  with the hyphen after them if the call gives one,
  is refused the same way,
  because every machine of a round is matched by those two letters and the hyphen after them,
  and a name outside it belongs to another round,
  and a name outside the prefix the call gave is refused too.
  The word is `mvm`'s own for a listing
  (`launcher exec -- mvm --backend ovh list --prefix <the round's two letters>`),
  so a round reads one word for one thing on both command lines.
  `destroy <machine>` is the everyday route's own destroy:
  it ends that machine and `<machine>-checks` and nothing else through the resolved backend,
  says that a named machine never made or already gone counts as done and exits zero,
  and leaves every other machine of the prefix standing.
  `destroy --all` says first what it ends and whose round still answers,
  ends every machine of the round's prefix through the resolved backend,
  names the provider and each machine it left with the command that ends it,
  and ends zero only once a second listing through that backend named no machine of the prefix.
  Through `auto`,
  that listing and destroy sweep every provider of the chain,
  and the destroy command it prints is the virtual one,
  which ends a machine on whichever provider holds it.
  A call asks for the size its work needs,
  eight vCPUs and sixteen gibibytes on OVHcloud and libvirt,
  eight vCPUs and thirty-two gibibytes on Google Cloud and the virtual provider,
  and four vCPUs and sixteen gibibytes on Beam:
  OVHcloud through the catalogue flavor `c3-16-flex`,
  which `--flavor <size>` may replace
  (`launcher exec -- mvm --backend ovh sizes` prints the catalogue's words with their hourly prices),
  and Beam,
  Google Cloud,
  the virtual provider and libvirt through `mvm create --vcpus <count> --memory <gibibytes>`.
  Beam asks four because its account limits concurrent vCPUs;
  Google Cloud asks eight because its `CPUS_ALL_REGIONS` quota allows 32 processors at once,
  where Beam's allows 30 (read on 2026-12-23);
  and the virtual provider asks eight,
  Google Cloud's size,
  because its create may land there.
  `--flavor` on a backend with no catalogue of named sizes is refused before anything reaches a provider,
  naming the two floors the gate asks for and the command
  `launcher exec -- mvm --backend <kind> sizes --vcpus <count> --memory 16` to type.
  Those backends are Beam,
  Google Cloud,
  the virtual provider and libvirt.
  `--checks-deadline-seconds <count>` bounds each check.
  On Google Cloud the create also carries `--delete-after <duration>`,
  with a time computed from the existing preparation,
  checks,
  gate,
  log-follow and destroy bounds plus this call's checks deadline;
  `--keep-machine` adds one following call's bounds because a later call does not extend the creation time,
  every other backend keeps its previous create words,
  and the virtual provider gets no option because `mvm` refuses it there
  (`package/mvm/cli/README.md`,
  `--delete-after`).
  The time is capped at Google Cloud's longest accepted run time of 120 days
  (`package/mvm/cli/README.md`,
  Google's run-time limits),
  so a huge deadline still creates a machine.
- The package's two checks run on a second machine,
  named `<machine>-checks`,
  of the same size,
  made as soon as the gate machine is.
  The gate starts its own `checks` step as a child process for it,
  with the gate's commit and remote,
  and allows the gate machine to stand beside the new one
  (`package/git-policy/cli.container-tests/src/remote_verdict_checks_process.rs`,
  `remote_verdict_gate_beside.rs`).
  The gate's own prefix listing already named only its gate machine,
  so the checks call creates the second machine without asking for a second listing
  (`make_the_machine_after_a_listing` in `package/git-policy/cli.container-tests/src/remote_machine_create.rs`).
  The verdict is green only when both ended well for the same commit:
  the checks script writes the commit of its own checkout into the checks log,
  and a log with no answer,
  no commit line or another commit,
  and a checks call that ended non-zero,
  each leave the gate red with a sentence saying which.
  The gate ends its own machine first and then waits for the checks,
  and prints the checks call's whole output,
  each line beginning `checks machine: `,
  which is also kept in the log folder as `checks-machine-<machine>-checks.log`.
  The second machine is destroyed as soon as its checks ended,
  `--keep-machine` or not.
- With no second machine the gate runs the checks beside the containers on the one machine,
  and prints why:
  no commit to hold two machines to (the call pushes the worktree snapshot),
  a gate machine that could not fetch the commit,
  or a second machine that the provider did not make.
  A second machine that was made and then failed or went away is not this case:
  the gate is red.
- An interrupt (`SIGHUP`,
  `SIGINT`,
  `SIGTERM`) destroys the machines of a `gate` or `checks` call before the call ends,
  except a gate machine that `--keep-machine` keeps.
  A gate killed with `SIGKILL` cannot destroy its own machine,
  which then lasts until a `destroy` call
  or,
  on Google Cloud,
  its `--delete-after` time;
  the kernel tells its checks call,
  which destroys the second machine.
  A kill of every process of the call at once (a whole control group) leaves only those two ends.
- A `gate` or `checks` call prepares its machine side by side,
  and fetches its commit as soon as the machine has the Debian packages,
  which bring a Git
  (`gate_call_prepare_script_of` in `package/git-policy/cli.container-tests/src/remote_prepare_prepare_script.rs`).
  Each step below needs only what it names,
  and runs beside every step that does not need it:
  - `packages`:
    the network.
    Every other step needs them,
    so nothing runs beside it.
  - `commit-fetch`:
    `packages`.
    It is over before the account is handed its files,
    and on a machine without the dev tools image,
    where it runs with the system's Git,
    before that Git is replaced,
    so there the `git` step's seconds include the wait for the fetch.
  - `git-manual-pages`,
    `pants`,
    `openssh`,
    `rust-toolchain` (with cargo-nextest,
    which goes into the same folder),
    `container-engine`,
    `node` and `linter`:
    `packages`.
  - `btrfs-filesystem`,
    `git`,
    `git-lfs` (which needs `git`) and `pnpm`:
    `packages`.
    They run one after another in the script's own shell,
    beside the steps above.
  - The gate preparation (`container-engine-check`,
    `node-check`,
    `gate-pnpm`,
    `linter-check`):
    the whole preparation.
    It finds what was installed there and asks each program once.
    It installs no Pants and no launcher,
    which the preparation already has:
    `pants --version` as root downloads a second copy of Pants below `/root`
    (15 s in an Ubuntu 24.04 container on this workstation on 2026-12-24).
  - The call's own fetch step:
    the preparation.
    It finds the commit checked out and proves it by `HEAD` as before;
    a fetch that failed beside the preparation is tried again there,
    and ends or turns the call with the same words and status as before.
  - `commit-checkout` (or `snapshot-unpack`):
    the fetch or the pushed snapshot.
  - `cargo-fetch` and `pnpm-install`:
    the checked-out tree.
    Neither needs the other,
    so they run side by side.
  - `launcher-build`:
    `pnpm-install`.
  - The checks and the gate's first stage:
    `launcher-build` and `cargo-fetch`.

  A step beside another writes into a file of its own,
  which is printed whole when the script waits for the step,
  so two steps never share a line.
  Each step logs `RENTED-MACHINE: step <name> began at <epoch second>` and
  `ended at <epoch second> with status <status>`,
  a failed one says `step <name> failed with status <status>`,
  and both marks are written into the timeline on the machine's own clock.
  The report prints one line for each,
  `step commit-fetch: 100 s, status 0, from second 2 to second 102`,
  counted from the first step's beginning,
  so overlapping stretches show what ran side by side.
  A second machine's lines stand after `checks machine: `.
  The four everyday rented actions prepare one step after another,
  as they did.
- Where the dev tools image's toolchain is another one than the locked one,
  a `gate` or `checks` call copies the image's own rustup into the account's Cargo home
  and downloads the toolchain only,
  not the rustup installer.
- At the end of a call,
  lines beginning `git-policy rented gate:` say how long following the gate script,
  copying the logs off and each destroy took.
- The gate's program is built where the gate is started,
  beside the making of the machine,
  and copied over before the gate waits for the checks machine,
  so the copy overlaps that wait and the first stage waits for no compiler
  (`package/git-policy/cli.container-tests/src/remote_ready_program_build.rs`,
  `package/git-policy/cli.container-tests/src/remote_verdict_gate_call.rs`).
  Before this the machine compiled it,
  9 min 21 s beside the checks' compiling in a gate of 2026-12-24.
  - The build runs under Podman in an Ubuntu 24.04 image with `gcc` and `libc6-dev`,
    with the repository's locked Rust toolchain and Cargo's `registry` mounted read-only
    and the tree mounted at `/home/ubuntu/git-policy-cli-rented/repository`,
    the machine's own path:
    the program carries its sources' folder inside it,
    so a program built at this computer's path would look for files the machine lacks.
    Building the image the first time needs the network.
    What it writes lies under `cli.container-tests/target/ready-built-for-the-rented-machine`.
  - It is built only from the commit under check:
    another commit at `HEAD`,
    or a change `git status` shows in a local package the program is built from or in `.cargo`,
    before the build or after it,
    leaves the build to the machine.
    So does a failed build or copy,
    and each prints the line `git-policy rented gate: the machine builds the gate program itself, because …`.
  - On the machine the script runs the copy only if it starts (`--help`),
    and otherwise builds the program there and writes the same line into the gate's log.
    None of these turns a gate red by itself.
  - The report's `gate program:` lines say how long the build here took,
    how long the copy took
    and how long the first stage waited:
    for the build to end once the machine was ready,
    for the copy,
    and on the machine between the marks `program-start` and `gate-start` of its timeline.
- On OVHcloud the machine is made from the catalogue image `Ubuntu 26.04`
  (`package/git-policy/cli.container-tests/src/rented_options_machine_image.rs`),
  because a gate's containers run on the machine's own kernel
  and six controls read three calls of it:
  `NS_GET_ID` on a namespace's own entry,
  a procfs of a PID namespace's own,
  and `statmount(2)`'s source of a mount.
  Measured on 2026-12-02,
  the catalogue's `Ubuntu 24.04` booted `6.8.0-136-generic`,
  which answered `ENOTTY` to `NS_GET_ID` and no source to `statmount(2)`,
  and the catalogue's `Ubuntu 26.04` booted `7.0.0-28-generic`,
  which answered both.
  The four everyday rented actions keep the recipe's own image,
  whose controls read none of the three calls.
  Beam and libvirt boot their own default Ubuntu 24.04 image rather than a catalogue name;
  Google Cloud boots `mvm`'s default `ubuntu-2404-lts-amd64` family from `ubuntu-os-cloud`;
  and the virtual provider boots whichever of the three its create landed on.
  Every call prints the image it chose and the kernel release the machine answered,
  because OVHcloud moves a catalogue image without asking,
  Beam's kernel is Beam's own,
  Google Cloud publishes the family and moves its images,
  and the virtual provider's chosen provider can change between calls.
  What each image answered,
  what one whole gate on it cost,
  and the four controls a gate machine still cannot run,
  are in `doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md`.
- The gate's steps are the modules `native.test.container` runs,
  in its order:
  `package/git-policy/cli.container-tests/src/gate_checks_test_base.rs` pulls the CachyOS image and builds the derived base,
  `package/git-policy/cli.container-tests/src/container_image_containerfile.rs` is the test image whose last layers are the compile,
  the suite's container is started with the gate's container bounds and,
  where `native.test.container` gives its fixtures a tmpfs,
  with the rented machine's btrfs fixture folder bind-mounted,
  and Clippy runs from the repository's locked toolchain.
  The container bounds are the gate's own measured ones,
  with the processor count read from the rented machine at run time,
  the suite's memory bound one assumed gibibyte per test thread above the measured four,
  8 GiB each for the build and Clippy,
  and 256 processes per test thread
  (`package/git-policy/cli.container-tests/src/container_image_gate_limits.rs`,
  `package/git-policy/cli.container-tests/src/remote_verdict_program_bounds.rs`,
  `package/git-policy/cli.container-tests/src/remote_prepare_gate_images_bounds.rs`);
  what a rented run does not carry is this workstation's systemd unit caps,
  which exist because that machine is shared.
- The rented gate's program starts each stage as soon as what it needs is there
  (`run_the_gate_program` in `package/git-policy/cli.container-tests/src/remote_verdict_program.rs`):

  ```text
  # package/git-policy/cli.container-tests/src/remote_verdict_program.rs
  pid-namespace controls (the prepared machine) ────────────────┐
  base image ─ compile ─┬─ suite (the image, the btrfs folder) ─┼─ status
                        └─ Clippy (the image, the toolchain) ───┘
  ```

  The controls read the pushed tree,
  the machine's Cargo registry and the machine's Git,
  and write the build folder `target` beside the tree and the folder `pid-namespace-controls` of the btrfs filesystem,
  so they start first and run while the base image and the test image are built.
  The base image reads the pulled CachyOS image and writes the engine's image store;
  the compile reads it,
  the tree and the registry,
  and writes the build context in this run's scratch folder and the test image.
  The suite's container reads the test image and writes its own container layer and the btrfs filesystem,
  and Clippy's container reads the test image and the toolchain mounted read-only and writes its own container layer.
  Both containers build in their own copy of the image's build folder.
  - Clippy runs beside the suite where the machine's `MemTotal` holds the two containers' memory bounds together,
    and otherwise after the suite,
    with a line giving the machine's total and the two bounds
    (`package/git-policy/cli.container-tests/src/remote_verdict_memory.rs`).
    It is not among the checks of the second machine,
    which holds no test image:
    Clippy there would compile every dependency again and outside the gate's container.
  - A stage's output is held until the stage ends and is then printed in one piece with its stage line under it,
    so the stages stand in the log in the order they ended,
    and a stage's lines are stamped with the time they were printed.
  - The status is zero only when every stage answered zero.
    A red stage stops no other one,
    so one run shows every red stage.
    A stage that never began or gave no status prints a line with the words `so this gate is not green`
    and the reason.
  - Every stage is a process in the gate program's own process group,
    so an interrupt of that group ends all of them.
- Both gates,
  this one and `native.test.container`,
  ask a container of the built test image for its Git before the first test in that image starts
  and write one line to the gate's log:
  `GATE-GIT=<release> MINIMUM_GIT_VERSION=<release>`,
  the Git the tests call and the oldest release the wrapper draws no warning for beside it.
  An image that does not answer ends the gate with a sentence that says so,
  and no test in that image starts
  (a rented gate's two checks and its PID-namespace controls,
  which run outside the image,
  have begun by then) (`package/git-policy/cli.container-tests/src/gate_git_release_line.rs`).
- `checks <machine>` runs only the two checks,
  which is what a round runs while it mends one.
  It lays the tree down itself by checking out the full commit from the anonymous remote (or unpacking the pushed
  snapshot when the remote did not answer),
  with the same three lines the gate's own script uses,
  so it is a round's first call on a fresh machine as well as a call on a machine a gate has run on:
  the tree is replaced whole,
  and the crate's compile output lives outside the tree,
  so replacing it costs the machine no build.
  `destroy <machine>` takes that gate machine and `<machine>-checks` away,
  and `destroy --all` takes every machine of the prefix away after saying first what it ends.
  Each call names the log it streams with a word of its own,
  as `gate_stream_log_of` in `package/git-policy/cli.container-tests/src/remote_machine_log_names.rs` builds it,
  so a `gate` call and a `checks` call of one machine at once never read each other's lines or status line.
  A call destroys its machine once its verdict is known and its logs are copied off,
  for a green call,
  a red call and a call that stops with an error after the machine was made or found,
  because a rented machine bills by the second until it is destroyed;
  `--keep-machine` keeps it for a caller that will use it again at once,
  and the call's last line says the machine is billed until it is destroyed.
  A log whose pull fails twice keeps the machine because it holds the only copy,
  and the call prints how to fetch the logs and destroy it and ends nonzero.
  A destroy that cannot be proved gone leaves the gate's verdict as printed,
  says the machine may still be billed with the command that destroys it,
  and ends the call nonzero so a status reader does not lose sight of it;
  a machine already gone counts as destroyed.
- The report each call prints is read from three files the machine wrote:
  the gate's own log,
  which stamps every line with the machine's epoch second,
  a sample a second of the machine's memory in use and the containers `podman ps` named,
  and the machine's timeline of step marks.
  Each stage the files show is printed with its length
  (`stage compile: 61.2 s`),
  then the gate's wall time,
  its status
  and the machine's highest memory in use;
  a stage a file cannot show is printed as not shown rather than as zero.
  A `checks <machine>` call prints none of those lines
  (a checks call beside a gate prints the step lines of its own machine),
  because the log,
  the samples
  and the timeline on a machine a gate has run on are that run's,
  so what a checks call reports is its two checks' own answers,
  as `remote_gate_main` in `package/git-policy/cli.container-tests/src/remote_verdict_gate.rs` decides it.
  The status line prints the status the script stamped into the log as the run's end mark,
  so it shows the run's status whenever the run finished;
  a log that holds no end mark is what a run stopped earlier leaves,
  and the line then names that log's last line and the last step the machine marked,
  which is what says what ended the run,
  as `gate_status_line_of` in `package/git-policy/cli.container-tests/src/rented_options_summary.rs` reads it.
  Each of the four files is copied off the machine with `mvm pull` and read whole,
  because one command's standard output is captured with a bound on it:
  a file past that bound would be read as one that stops early,
  and the end mark is the last line a gate's log holds.
  The four lengths the call prints are read from the texts it already has.
- What cannot run in the gate's own containers anywhere is the control that needs a ZFS fixture root:
  the suite acknowledges the absence of ZFS in the image it runs in
  (`package/git-policy/cli.container-tests/src/container_image_containerfile.rs`),
  so that control prints a line naming itself and passes.
  The rented gate's suite container bind-mounts the machine's btrfs fixture folder as its fixture root,
  so its btrfs controls run for real;
  the image still carries `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1`,
  so a gate run without a btrfs fixture names each btrfs control that did not run,
  names their count in its verdict,
  and is not green unless every skip is the acknowledged off-btrfs control.
  The verdict names every control its gate log printed as `CONTROL NOT RUN` as not run,
  one line each,
  and counts none of them as passed
  (`not_run_control_lines_of` in `package/git-policy/cli.container-tests/src/rented_options_not_run_controls.rs`);
  a machine whose kernel has no btrfs support gets btrfs from modules the preparation builds for that running release
  from kernel.org's source with that release's configuration,
  checked against kernel.org's `sha256sums.asc`,
  kept under `/opt/btrfs-modules/<release>` and loaded with `insmod`,
  so `native.rented.test` really runs the btrfs controls there;
  when Beam changes its kernel the next preparation builds the new release's folder,
  and a release with no source or digest stops the preparation nonzero with a sentence naming the release and the source,
  never leaving a plain directory that would turn the btrfs controls into failed tests.
  A rented machine runs no `native.release.host-controls` arm,
  which is this workstation's btrfs filesystem and not a container's.
- After `pnpm install` and before the first Pants run,
  both scripts export the checkout search path the environment launcher computes from
  `package/environment/launcher/repository-declaration.json`
  and `.cache/package-bin-dirs.json` when present (`package/git-policy/cli.container-tests/src/remote_prepare_gate_scripts.rs`),
  run as the machine's account because the launcher refuses a declaration owned by another user.
  The Node program names the tree root explicitly,
  so it needs neither the launcher build nor a Git marker on the archive fallback,
  and Pants finds its system binaries,
  `rolldown` among them,
  on that path.
- The four controls that mount a procfs of a PID namespace of their own run on the machine itself,
  outside the containers,
  while the images are built
  (`package/git-policy/cli.container-tests/src/remote_prepare_pid_controls.rs`):
  four `cargo nextest` calls,
  each with one control's own name as its only filter,
  run as the machine's ordinary account in the tree the call pushed,
  with their fixtures in the folder `pid-namespace-controls` of the btrfs filesystem:
  the suite's container mounts that filesystem's root and names its `process-<pid>` folders there
  by process numbers of its own,
  so in one folder the two could meet on one name.
  The suite's container cannot make that mount,
  because the engine lays files over parts of its `/proc` and the kernel refuses that procfs there,
  so its image sets `CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE=1`
  and each of the four prints one line naming the place it ran and passes.
  Only those four names are covered,
  so a fifth control that asks is never acknowledged and runs as it would anywhere else,
  and a gate whose log holds no `PID NAMESPACE CONTROLS RAN: 4 of 4` line,
  or one whose count is below four,
  cannot read as green.

### The branch check on rented machines

One task checks one wrapper branch on a rented machine of the backend the run names and hands it to the landing command
when every step is green:
`native.rented.branch`
(`package/git-policy/cli.container-tests/src/bin/check_remote_branch.rs`).
It is the scratch script `wrapper-branch-at-beam.py` moved into the package with its settings file shape and its printed
words kept.

```sh
# Run from the repository top level. The settings file has the scratch script's own fields: branch, letters,
# "letters for the tests", library, program, known, land, lints, "merge main" and "one machine".
pants --no-pantsd run //package/git-policy/cli:native.rented.branch -- ./beam.json
```

- The command finds the branch's worktree in the main checkout's worktree listing,
  or makes one under `.claude/worktrees/checked-at-beam-<the branch's last part>` and removes it when the check ends.
  It refuses a worktree with uncommitted changes (ignoring `?? .pants.d/`),
  merges `main` when `merge main` is true and refuses a conflict with the files still unmerged,
  checks that GitHub holds the branch's full commit
  (pushing it when origin does not),
  and waits up to the scratch script's five minutes for GitHub to answer.
- The lints named by `lints` (default `check` and `clippy`) run on the machine named by `letters` and the library and
  executable test filters named by `library` and `program` run on the machine named by `letters for the tests`.
  With `one machine` true all of them run on the first machine in order;
  otherwise the lints and the tests run at once.
  Each step runs the branch worktree's own `manage_remote_machine` program with the words its `native.rented.*` task runs,
  with the backend the check resolved from its environment (`--backend <kind>` and `MVM_BACKEND`),
  so a check under `auto` makes,
  reaches and ends machines on every provider of the chain.
- A step whose machine create met the account's full quota words waits a minute and tries again,
  printing one `waits for a machine: the account is full` line,
  for up to the scratch script's three hours.
  Each step prints one line with its time,
  machine slot,
  action,
  filter words,
  exit status,
  duration,
  nextest's summary sentence when there was one,
  the known-failure count when anything failed,
  and the new failed test names (the first eight),
  excusing every name a pattern in `known` matches.
  A test action that ran no test is red;
  a nonzero action with a new failure,
  or with no failure line at all,
  is red.
  Its masked output is kept in
  `package/git-policy/cli/target/rented-machine-logs/<kind>-<letters>-<slot>-<action>-<filters>.log`,
  where `<kind>` is the backend the check resolved.
- After the steps the command destroys both prefixes,
  prints `destroy r1 exit <status>` and `destroy r2 exit <status>`,
  lists each prefix with `mvm <backend words> list --prefix <letters>-`,
  prints the masked last part of each listing after `listing after on the <kind> backend:`,
  and lands nothing unless both listings answered and named no machine of the prefix.
  A listing through `auto` reads every provider and its rows name the provider after the state,
  so a leftover machine on any provider refuses the landing.
- When every step is green and no machine stands,
  each `land` entry (one name or a list) hands its landing settings file to the landing command:
  `land-a-finished-branch-onto-main-one-at-a-time` in `package/pi-shared/subagent-driver`,
  run from its source file with Node,
  with the landing settings file's path
  as the last word and the main checkout as the working folder.
  Its masked combined output is written beside the landing settings file with `.json` changed to `.log`,
  and the lines naming an exit,
  verdict or error are printed under `== <entry>` with the same filter and lengths the scratch script used.

### The checks and the install

Two further commands fold the coordinator's last scratch scripts into the package:
the one that ran a change's checks,
and the one that installed a released wrapper and sampled a commit with it.
They replace `~/temp/agent/gate/ts-checks.ts` and `~/temp/agent/upgrade-wrapper.ts`,
which stay where they are until the coordinator has switched over;
nothing in this package reads them.

```sh
# Run from the repository top level.
pants --no-pantsd run //package/git-policy/cli:native.ts-checks
pants --no-pantsd run //package/git-policy/cli:native.ts-checks -- //package/mutation-test/cli-cargo-mutants:test.unit
pants --no-pantsd run //package/git-policy/cli:native.install -- 0.6.1-alpha.10
pants --no-pantsd run //package/git-policy/cli:native.install -- --dry-run 0.6.1-alpha.10
```

- `native.ts-checks` runs a change's checks and tests,
  one per task,
  all at once,
  each in a transient systemd user scope of its own
  (`package/git-policy/cli.container-tests/src/bounded_check_command_scope_names.rs`
  and `bounded_check_command_scope_run.rs`),
  and prints one line per check with its status.
  A check that passed prints its status alone;
  a check that failed prints its status and then the lines that name the failure and the tail of its output,
  which is what a person reads.
  The tasks are this package's checks when the command line names none:
  `format.rust.check`,
  the `test` task of `cli.container-tests`,
  of `cli.e2e` and of `cli.mutation`,
  and `lint.types`,
  `cli.fuzz.lint.types` and `cli.bench.lint.types`,
  which are the ones a batch gate's launcher starts beside the gate.
  Each is a Pants command of its own,
  because one command over several targets cancels the others as soon as one fails:
  `test.unit` is such a command over every one of these but the type checks,
  so the gate does not start it.
  A rented gate also prints a `check test.unit:` line,
  which carries the first status among those checks that is not zero.
  A sidecar's `test` task that exits zero and prints no nextest summary does not count as passed
  where `native.ts-checks` reads its output.
  Every positional argument is a task to run instead,
  so the same run serves any package a change touched.
  `--results-directory <path>` makes the run leave its answer where a workstation gate's verdict reads it:
  a rented gate reads the same answers out of the marks the checks write into their own log,
  because a rented machine has no user manager for these scopes,
  which `checks_answer_lines_of` in `package/git-policy/cli.container-tests/src/remote_verdict_verdict.rs` reads,
  and what it makes of them is in `doc/a-rented-gates-exit-status-counts-its-run-and-its-checks-2026-12-06.md`:
  one file per check with its task,
  its scope,
  whether the run counts it as passed and the lines it printed,
  written as that check ends,
  and the record of how the run itself ended once every check has.
  A run that names no folder writes nothing at all.
  The answers' files and the gate they belong to live in
  `package/git-policy/cli.container-tests/src/check_results_answers.rs`
  and `gate_verdict_check_answer_names.rs`.
  `--worktree <path>` names the checkout
  (the caller's own folder by default) and its commit is printed above the checks,
  so a log says what was checked even when the folder name does not.
  Every check has a deadline,
  `--deadline-seconds`
  (900 by default,
  7.1 times the 126.1 seconds one full run of all three took on 2026-11-30),
  and a check still running then has its scope ended by name and is reported as stopped at its deadline
  rather than waited on:
  killing the `systemd-run` client alone would leave the command running in the scope.
  A check's command ending is the client's own exit,
  not its streams closing:
  a descendant that inherits standard output or standard error and outlives the check no longer holds the runner until
  the deadline.
  When the check's command ends,
  the runner reads the processes still in the scope
  (`package/git-policy/cli.container-tests/src/scope_accounting_leftover_processes.rs`),
  ends the scope by its name when any process remains,
  waits bounded until the scope's control group is empty,
  and names each program it ended beside the check's result.
  The check's own exit status stays its verdict:
  a passing check that left a process still passes,
  and its line says what the runner ended.
  Nothing outside the scope is signalled.
  The deadline is refused when it is 0,
  because a step started with no bound could wait forever,
  and when it is longer than 2147483 seconds,
  which is the longest delay Node's timers honour;
  either refusal exits 1 before a scope starts.
  A scope name carries the run's own identity beside its label and second-precise stamp
  (`package/git-policy/cli.container-tests/src/bounded_check_command_scope_names.rs`),
  so two runs of one check started in the same second ask the manager for two names:
  one shared name would make the manager refuse the second run's scope while the first was active,
  which ended that check with status 2 without running it.
  The caps the scopes carry are sized from readings of these checks' own control groups
  (`package/git-policy/cli.container-tests/src/bounded_check_command_scope_caps.rs`),
  taken on 2026-11-27 and again on 2026-11-30 on this host:
  `CPUQuota=800%`,
  `MemoryMax=5G`,
  `TasksMax=1024`
  and `IOWeight=1`.
  The suite's peak memory and tasks grew with the package,
  from 63 to 101 unit test files:
  the readings of 2026-11-30 put it at 2,393.8 to 2,519.3 MiB and 506 to 541 tasks,
  against 1,820.6 to 2,218.8 MiB and 434 to 463 tasks three days before,
  while the type check peaked at 402.7 to 465.7 MiB and the lint at 872.6 to 1,117.7 MiB.
  So `MemoryMax` moves from 4G to 5G,
  2.03 times the highest peak charged and 2,601 MiB above it,
  which keeps the margin above twice the peak that a bound met would otherwise spend as a memory kill.
  `TasksMax` was 400 until the round of 2026-11-27,
  below the tasks the unit suite peaks at,
  so a loaded host turned that bound into six test failures (issue 6605);
  1024 is 1.89 times the highest peak measured.
  The quota stays 800%:
  the round of 2026-11-27 took 2.66 to 2.79 times the wall time for the unit suite at the 200% every earlier run
  carried (37.81 to 39.06 s against 13.72 to 14.46 s at 800%),
  2.6 to 3.4 times for the type check and 1.4 to 2.4 times for the lint,
  and the suite's tasks waited 8.77 to 9.19 times as long for the quota as they ran,
  against 1.35 to 1.59 times at 800%;
  the same two arms on 2026-11-30,
  on a host whose load average was 13.7 to 19.3,
  measured the suite at 1.14 to 1.15 times,
  the type check at 1.70 to 3.11 times,
  and the lint with the 200% arm faster than the 800% one,
  while the lint's two rounds at one quota differed by 2.3 times:
  a spread wider than the arms' difference sizes nothing,
  so that reading left the value as it was.
  The disk weight is 1 rather than the scratch script's 30,
  because a per-command control group never carries more than 10 (rule `RXI`).
  `--unit-cpu-quota`,
  `--unit-memory-max`,
  `--unit-tasks-max`
  and `--unit-io-weight` override them.
  A check whose scope met one of its bounds says so under its own result and never instead of it
  (`package/git-policy/cli.container-tests/src/scope_accounting_bound_lines.rs`),
  naming the reading:
  a refused fork at `TasksMax`,
  a kill for memory at `MemoryMax`,
  and,
  for a check that did not pass,
  a CPU quota its tasks waited more than twice as long for as they ran.
  Each line names the option that raises that bound and that the bound and not a test is what failed.
  The counters are read every 50 ms while the check runs
  (`package/git-policy/cli.container-tests/src/scope_accounting_watch.rs` over `scope_accounting_cgroup_reader.rs`),
  because a scope takes its control group with it,
  and a reading that answers less than the whole one before it is not kept
  (`package/git-policy/cli.container-tests/src/scope_accounting_whole_readings.rs`,
  which this reader and the gate container's reader both use):
  the kernel removes a control group's files one at a time and the directory after them,
  so a reading taken while a scope ends answers part of the group,
  and a check judged on that reading was told no bound of its own failed it
  (`doc/troubleshooting/a-cgroup-gives-its-files-up-one-at-a-time-before-its-directory-goes.md`,
  issue 6610).
  The exit status is 0 when every check passed and 2 when one failed or ran past its deadline,
  so a coordinator can branch on it;
  a command line or a cap that is refused exits 1 and prints the reason.
- A commit service with no client ends by itself after three hours with nothing to do
  (`IDLE_EXIT` in the Rust service),
  and while it runs it asks once a minute whether its worktree is gone and ends when the filesystem proves it,
  including a repository deleted from a folder left empty while the drive is still mounted.
  On a session with a user manager the wrapper starts a service in a transient scope of its own,
  so that service is outside any check's scope;
  a fixture that starts a service directly without a manager places it in the cgroup of whatever started it,
  including a check's scope,
  and the runner ends that scope when the check's command ends.
- `native.install <version>` moves the installed wrapper to a released version and takes one real commit sample with
  it (`package/git-policy/cli.container-tests/src/bin/install_wrapper.rs`,
  whose steps and texts live in `package/git-policy/cli.container-tests/src/installation_steps.rs`):
  `pants --no-pantsd run //:chromapm.update -- cargo:monochromatic-git-policy-cli`,
  the `chromapm.lock.json` diff printed whole,
  `pants --no-pantsd run //:chromapm.install`,
  a refusal unless `git --version` prints this release's own line,
  the lock committed as `chore(toolchain): monochromatic-git-policy-cli <version>`,
  and then the newest line of the wrapper's commit timing record beside the common Git directory
  and the service journal of that commit.
  The commit is decided from the lockfile as it is after the tools were installed,
  compared with the commit the checkout points at,
  rather than from the diff printed before the install:
  that is what a commit of the path would record,
  so a lockfile an earlier step had already staged is committed,
  and an install of a release another install committed in the meantime records nothing and says so instead of
  failing a commit with nothing to record,
  and reads no journal,
  because there is then no sample commit.
  A lockfile another process writes while the release is installed is never committed under this release's name:
  the install prints the write it found,
  refuses,
  and leaves that write exactly where it is,
  so a concurrent `chromapm:update` of another tool is never recorded as this release.
  `native.install` also repairs the machine-global lock row its release makes old:
  when that lock exists and its `cargo:monochromatic-git-policy-cli` row names an older release,
  it runs `chromapm update --global cargo:monochromatic-git-policy-cli`,
  chromapm's own one-row command,
  so a plain `git` command no longer warns that the machine-global lock names an older release.
  A row equal to or newer than the installed release is left as it is,
  and a machine with no machine-global lock is left untouched;
  the nightly update still owns every other row of that lock.
  Every toolchain step is bounded by `--deadline-seconds`
  (1800 by default;
  no run of either step was timed,
  so the bound is a ceiling that a slower host overrides rather than a measurement;
  a deadline of 0 or of more than 2147483 seconds is refused before the first step runs),
  each git query by the same ten minutes the other gate commands give git,
  and the journal read by one minute.
  `--repository <path>` names the checkout
  (otherwise the nearest folder above the caller whose `.git` is a folder)
  and `--dry-run` prints the same plan and changes nothing.
  The install also refuses unless `git monochromatic-git-policy-cli zfs-root --version` prints the release's line,
  from `0.6.1-alpha.46` on,
  which is the first release whose build answers those words:
  the ZFS route's root modes are modes of the one executable since that release.
  A build of a release before it cannot answer the words at all,
  so an install of one skips that check and keeps the checks that release can answer,
  and a rollback to `0.6.1-alpha.45` installs,
  commits the lock under that release's name and prints its line.
  The floor is `ROOT_MODES_FIRST_RELEASE` in
  `package/git-policy/cli.container-tests/src/installation_release_version.rs`,
  kept beside the release list that names the releases whose builds answer the words,
  and `package/git-policy/cli.container-tests/tests/assert_install_version_order.rs`
  fails when the floor and that list disagree.
  A release at or after the floor that answers nothing has lost the dispatch,
  or the wrapper on `PATH` is another release,
  and the refusal says so.

### Lint

```sh
# Run from the repository top level.
pants --no-pantsd export-codegen //package/git-policy/cli:lint
pants --no-pantsd export-codegen //package/git-policy/cli:lint.monochromatic-lint
pants --no-pantsd export-codegen //package/git-policy/cli:lint.sidecar-locks
pants --no-pantsd export-codegen //package/git-policy/cli:lint.sidecar-compiles
pants --no-pantsd run //:format.monochromatic-lint -- package/git-policy/cli
```

- `lint` runs every `lint:*` task of the package,
  and `lint.monochromatic-lint` is one of them.
  It runs the repository linter,
  `monochromatic-lint --max-warnings 0 package/git-policy/cli`,
  under the root `monochromatic-lint.config.jsonc`,
  and fails on any error or any warning.
  The package's own paths are the Rust sources,
  the rustdoc inside them and every Markdown file.
- The three rules that fail most often are `markdown/semantic-line-breaks` (also for the `///` and `//!` text of Rust
  files,
  through the `**/*.rs/*.md` block of the configuration),
  `rust/max-lines` (300 code lines per Rust file,
  blank and comment lines excluded) and `rust/avoidable-closure` (a closure that a named function,
  a loop or a match can replace).
- `format.monochromatic-lint` is the fixer.
  It breaks lines at semantic boundaries and changes nothing but whitespace,
  line breaks and the `>` or comment marker
  that a new line needs.
  Run it over the paths you edited before every commit.
  It cannot split a file or replace a closure.
- A file over the line limit is split into sibling files whose names say what they hold,
  by what the parts use:
  the leaf goes first in the folder's `mod.rs`,
  and every file that imports a moved name imports it from the sibling that defines it,
  never through the file that used to hold it,
  because a re-export hides the use from the folder's `uses` links and from its order of files.
- The package's own `lint` is also reached from the root `lint`,
  so the root run lints this package twice,
  once through the package task and once in the repository-wide pass,
  as `package/ide/app` does.
- `lint.sidecar-locks` fails when a sidecar crate beside this package
  (`package/git-policy/cli.fuzz`) locks one of this package's dependencies at another version,
  or when Cargo refuses the sidecar's `Cargo.lock`
  (`package/git-policy/cli.container-tests/src/bin/check_sidecar_locks.rs`).
  Cargo lists the wrapper's normal and build dependencies across all targets.
  The check compares those versions with the sidecar's locked metadata.
  A [helper enabled by the wrapper's own tests](../../../doc/troubleshooting/git-wrapper-fuzz-lock-and-test-only-features.md)
  need not appear in the sidecar's lock.
  `pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:lock.members` records the versions again,
  and the container gate runs the same check before it builds anything.
- `lint.sidecar-compiles` fails when a sidecar crate beside this package
  (`package/git-policy/cli.fuzz`) no longer compiles against the types this package publishes
  (`package/git-policy/cli.container-tests/src/bin/check_sidecar_builds.rs`).
  It runs the sidecar's own first command,
  `cargo check --all-targets --locked --offline`,
  in the sidecar's directory,
  and prints cargo's first error line with the sidecar's `lint.types` task,
  which shows the whole compile.
  A sidecar builds this package's types into its own targets,
  so a published type that moves breaks it while this package's own tests stay green;
  the lock check above compares lockfiles and cannot see that,
  and the two fields of issue 6683 stood on `main` for two days with only the `git-policy-cli-fuzz` workflow red,
  which no check of this repository reads.
  Measured on 2026-11-29 in three warm rounds alternating with the lock check:
  4466 ms,
  3375 ms and 2846 ms for this task beside 5122 ms,
  4803 ms and 3507 ms for the lock check,
  a spread the added compile stays inside;
  with no build directory it is one cold compile of the sidecar's 335-package graph,
  213 s at `CPUQuota=200%` and 584 s at 66%.

### Merging main into a branch that edited doc comments

The line-break pass rewrote the `///` and `//!` text and the Markdown of the whole package,
so a branch that edited a comment before the pass meets conflicts that are only about where lines break.
Resolve them this way:

1. Run `git merge main`.
   Collect the conflicted files with `git diff --name-only --diff-filter=U`.
2. In each conflicted hunk,
   keep your branch's side of the comment lines (the first side,
   `HEAD`).
   Their line breaks do not matter,
   because step 4 breaks them again.
   Where the same hunk holds code,
   merge the code by hand as for any conflict,
   taking main's code and your own.
3. When main and your branch changed the words of the same comment,
   merge the words by hand:
   the fixer does not choose between two wordings.
4. Run `pants --no-pantsd run //:format.monochromatic-lint -- <the conflicted files>`.
   Anything it still prints is not a line break;
   fix it by hand.
5. Search the files for leftover markers (`<<<<<<<`,
   `=======`,
   `>>>>>>>`),
   run `pants --no-pantsd export-codegen //package/git-policy/cli:lint.monochromatic-lint`,
   stage the files by name and finish the merge.

The wrapper's word-level second merge pass (see "Word-level second merge pass") may already have resolved some of the
hunks;
check them with `git diff --cached -- <file>`.

### When Git cannot start or its result is missing

A message ending in `no Git command ran` means the wrapper failed to start the named command.
It includes the operating system's reason.
If the system temporarily refused to start a process,
the message separates the time since the first refusal from the pauses the wrapper requested.
Check the limit for your shell,
service or container before trying again.
An open file limit or a long argument list needs a different remedy.
The message names what to check.

If the message says Git started but the wrapper could not confirm its exit status,
check for a running process and inspect the result before repeating the command.
For a push,
check the remote ref.
For a worktree add,
check `git worktree list` and the target folder.
A missing result can follow a successful operation.

### Git commands that may need a login

NDG:
Git,
git-lfs or ssh commands of this package that may reach a login set `GIT_ASKPASS` empty,
`GIT_TERMINAL_PROMPT=0`,
`SSH_ASKPASS=false` and `SSH_ASKPASS_REQUIRE=force`
([why][askpass-dialog]).

Set only `GIT_TERMINAL_PROMPT=0` and the desktop's password dialog still opens on a host whose `SSH_ASKPASS` names one;
leave out the two OpenSSH variables and an `ssh://` remote still asks for a key's passphrase,
which the owner counts as a credential (answer of 2026-11-19T16:58:00-05:00,
"Passphrases count too");
`SSH_ASKPASS_REQUIRE=never` alone stops the askpass program and not OpenSSH's own question at a terminal
(measured through this wrapper at a real pseudo-terminal,
2026-11-19),
so the rule names a program that answers nothing and tells OpenSSH to use it everywhere.
In a Rust test that is `.env("GIT_ASKPASS", "")`,
`.env("GIT_TERMINAL_PROMPT", "0")`,
`.env("SSH_ASKPASS", "false")` and `.env("SSH_ASKPASS_REQUIRE", "force")`.
A test that has to see the prompt program start (the controls in `src/the_background_commit_helper/after_commit_work_of_the_service/service_push_retry_tests.rs`) points
both `GIT_ASKPASS` and `SSH_ASKPASS` at a recorder that answers a name,
so no window opens,
and its log answers whether the program asked on every host:
naming only `SSH_ASKPASS` would leave the host's own `GIT_ASKPASS` to be the program that runs,
and the recorder's empty log would then prove nothing.

The wrapper adds the same four variables to every command it forwards
(`no_prompt_overlay` and `invocation_overlay` in `src/waits_logs_names_and_checksums_used_everywhere/environment_variables_for_git_children/environment_variables_for_git_children.rs`),
with or without a controlling terminal:
the owner's answer of 2026-11-19T16:58:00-05:00 is that no command the wrapper runs or forwards asks for a credential.
The wrapper's own value is that same `false`,
so a command the wrapper runs names one program that answers nothing and prints nothing.
A sentence stood there for one release to carry the next step at a new host key,
and it went because a value OpenSSH cannot start kills a connection through a `ProxyCommand`
(`doc/decision/cli-git-alpha-46-release-pass-four-answers.md` holds the answer,
and the SPEC's rule for `no_prompt_overlay` names the control that holds the ending).
That program names no next step,
and a typed `clone`,
`fetch`,
`pull` or `push` whose remote ssh or HTTP(S) carries gets one from the wrapper's own process,
which is the process that owns the child (see "What a typed network command says").
A control that compares a forwarded command's environment builds the rule from those two functions
(`forward` in `src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_one_git_command_does_tests.rs`),
so no control depends on the terminal the runner happens to have.
That dependence used to be real:
before this rule,
a control that froze the environment without the pair passed at a person's terminal and failed under a test runner,
an agent's shell or a container started without `--tty`,
which is how the campaigns start theirs (`podman run --network=none <campaign image> sh -c tty` printed `not a tty`,
and the `what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does` group ran 36 tests with 10 of them failed on a clean tree,
2026-11-10).

### What a typed network command says

A `clone`,
`fetch`,
`pull` or `push` whose remote ssh or HTTP(S) carries,
or an `ls-remote` or `remote update` whose remote is HTTP(S),
gets the wrapper's own process after Git:
it reads the remote first (`git remote get-url`,
with `--push` for a push,
or `git ls-remote --get-url` for a URL in a clone's or ls-remote's own words),
runs Git as its child with the error stream on a pseudo-terminal when the wrapper's own standard error is a terminal
and on a pipe otherwise,
relays those bytes as they arrive,
and prints one sentence when the transcript reads as a refused host key or a key no agent can unlock
(`src/relaying_what_git_writes_while_a_typed_command_runs/relaying_gits_error_stream_while_a_typed_network_command_runs/`).
On an HTTP(S) remote,
a failure whose words name a connection refused or reset before any data moved
(`Could not connect to server`,
`Failed to connect to`,
`Connection reset by peer`,
`Connection refused`,
`Unexpected TLS EOF`) is tried again up to six tries in all,
after pauses of 1,
2,
4,
8 and 16 seconds,
printing one line per failed try with the host,
the try and the wait;
0.4 was the measured refusal rate at 15:05 on 2026-12-18 (4 of 10 tries),
so all six tries fall to about 0.4 percent,
and the wrapper's own manual-push probe query is tried on that same schedule.
A failure the server answered (authentication,
a rejected push,
a missing repository) is never tried again.
At a terminal the person keeps the progress display,
Git's colour and a security key's touch notice;
in a capture the bytes are plain Git's,
measured byte for byte against plain Git on a successful clone of the same repository.
The command the sentence offers is read from the remote the way Git reads it
(`connect.c` at Git 2.56.0),
so it reaches the same host and port Git's own child reaches:
a scp-like URL's host ends at its first colon,
which makes `git@host:2222/repo.git` port 22 with the path `2222/repo.git`,
a port is written only after a host in a URL that has a scheme,
a bracketed address is unwrapped because ssh reads the bare address,
and a password a URL carries is never printed.

A transport neither ssh nor HTTP(S) carries,
a `git://` or `file://` remote for example,
keeps the process replacement it always had,
with its bytes and its signals.
An `ls-remote` or `remote update` whose remote ssh carries keeps that process replacement too,
because the sentence and relay belong to the four commands the decision names.

Four limits stand with it.
`kill -9` of the typed process number is not one of the four signals the relay carries,
so the wrapper ends at once and prints nothing.
Under `ssh -q` or `LogLevel=QUIET` OpenSSH prints nothing to read,
so no sentence follows.
A typed LFS push explains a refused key through the upload's own words,
and the two faces print one sentence and not two.
And a key whose options live only in `GIT_SSH_COMMAND`,
`core.sshCommand` or `GIT_SSH` sends the advised plain `ssh` to other settings,
where it may read another `known_hosts` file.

### Controls that depend on timing

WFR:
A control's verdict comes from the order of events:
release its fixture from the wait's own line,
never from a sleep whose passing only the host's speed decides.

The same defect was fixed twice in the index-lock tests (`2b33c7bd32` and `35cd5ae7e5`).

### Git's own fsmonitor

Git's file-system monitor is off,
by the owner's decision of 2026-11-03:

- "If git's fsmonitor is fundamentally broken and cannot be easily or meaningfully worked around,
  disable git's fsmonitor globally entirely and make doctor say so."

Why:
Git 2.56.0's Linux daemon registers an inotify watch for every directory before it starts answering
(`compat/fsmonitor/fsm-listen-linux.c`,
then `ipc_server_start_async`),
and a Git process that finds no listening daemon starts one and waits for it for up to `fsmonitor.startTimeout`
(60 s by default;
`builtin/fsmonitor--daemon.c`).
On the owner's main checkout,
where linked worktrees live inside the checkout,
one daemon watched 2,269,377 directories
and spent 117.7 s of CPU and 734 MB to start,
and 261 daemons held 4,591,335 watches in all.
A commit of 7.7 s spent 6.5 s with the wrapper's Git child waiting for `git fsmonitor--daemon start`,
while a running daemon saved about 7 ms per `git status` (16 ms off,
9 ms on,
five alternating runs each).
The measurements and the cause are in `doc/troubleshooting/git-fsmonitor-daemon-start-wait.md`.

What the wrapper does now:

- The Git it starts for its own work passes `-c core.fsmonitor=false`:
  the commit's index builds and trees,
  `read-tree`,
  `diff-tree`,
  `reset`,
  the scratch commit,
  the landing and service steps,
  and its queries.
  A Git that reads the index asks the file-watching daemon first and waits for it,
  so a step that found no daemon took 60 s twice in one commit.
  The option is part of the prefix every real-Git start already carries,
  so it adds no process and no start.
- A command the person typed is forwarded with their configuration untouched,
  so the person's `core.fsmonitor` stays for what they run themselves.
- It never writes `core.fsmonitor` in any repository,
  and never starts,
  stops or kills `git fsmonitor--daemon`.
  The setting is the person's configuration,
  and it is off there:
  the person's global `~/.gitconfig` holds `core.fsmonitor = false`.
- `git monochromatic-git-policy-cli doctor` says so on standard error.
  When `core.fsmonitor` is false or unset it prints one line that Git's fsmonitor is off by the owner's decision of
  2026-11-03,
  with the file and scope of the entry that decided (or "not set"),
  the reason in one sentence,
  and the path of the document above.
  When the last entry of `core.fsmonitor` in any scope turns it on (true,
  a true word,
  a number other than zero,
  a key without a value,
  or a hook path) it prints a finding that names the file and the scope and the command that
  turns it off for that scope,
  such as `git config --global core.fsmonitor false`.
  A value from `-c` or the environment has no file,
  so the finding says to remove it there.
  Doctor reports and never writes configuration,
  and its exit status does not depend on this line.
  Doctor reads one more configuration listing with `--show-origin` for this,
  because the snapshot the commit path reads names scopes but not files.

The wrapper's own Git is the exception,
because the owner chose it on 2026-11-10:
asked "Should the wrapper switch fsmonitor off for its own internal Git commands only?",
the owner chose "B:
off for internal Git (Recommended)".
So `-c core.fsmonitor=false` reaches every Git the wrapper starts for its own work,
and never a command the person typed
(this section;
the questions file's section on fsmonitor left for it on 2026-11-19).

The owner's earlier words,
kept as history;
each was superseded on 2026-11-03 by the decision above:

- "\"To stop the fsmonitor program\" - we don't need to."
- (2026-11-02) "Why are we messing with git's fsmonitor?
  I already told you it's fine for git to run it."
- (2026-11-03) "Why are some of your agents still messing with fsmonitor?
  I've said it at least twice that we shouldn't mess with git's own fsmonitor s."
- (2026-11-03) ".git/config overriding it to false is wrong."

Before that decision the person's `~/.gitconfig` set `core.fsmonitor = true`.
A main checkout's `.git/config` had held `core.fsmonitor=false` until 2026-11-03,
written by no code in this repository;
it was removed at the owner's word.
Tests that reproduce `core.fsmonitor = true` inside their own temporary repositories stay:
they check that the wrapper behaves as Git does under that setting
(`package/git-policy/cli/src/reading_what_git_saved_on_disk/reading_git_settings_from_files/typed_configuration_values_tests.rs`,
`reader_fsmonitor_tests.rs`,
`binary_budget_tests.rs`),
and they never touch a real repository's monitor.
The controls of the doctor line are in `doctor_fsmonitor_tests.rs`,
with an injected global file.
`SPEC.md` (search "core.fsmonitor") records the decision for each code path.

### No `--quiet` on the wrapper's own Git runs

No Git run the wrapper or the service starts carries `--quiet` or `-q` where the option only hides messages or progress.
The owner's words:

- (2026-11-03) "No the wrapper should never append --quiet.
  Letting native git emit whatever it wants to is expected."
- (2026-11-03) "Drop it everywhere (Recommended)",
  about the wrapper's own internal runs:
  maintenance,
  the auto-push fetch,
  fast-forward merges,
  reset,
  clean and init.

So no other output-hiding option or redirect stands in for it either.
A `--quiet` stays on a run whose documented effect is the exit status or what is computed (`rev-parse --verify --quiet`,
`symbolic-ref --quiet`,
`diff-index --quiet`,
`diff-files --quiet`;
read in the Git 2.56.0 sources,
listed in `doc/planning/cli-git-slow-server-and-inner-quiet.md`).
The words of a run that said something are kept in the journal (`src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/inner_git_words.rs`):
the service writes one `info` entry in its log,
and the wrapper writes one client entry (`journalctl --identifier=monochromatic-git-policy-cli`),
both with the field `CLI_GIT_INNER_COMMAND`.
A test that starts such a run records its arguments with `recording_git.rs` and checks `quiet_starts`.
`git reset` without `-q` lists the tracked paths whose files differ from the index,
so the service's journal now names the paths of other uncommitted work for every landing.

### Container base images

Every container image of the verification tasks starts from the newest CachyOS image the host CPU can run,
on its `latest` tag (`doc/decision/container-base-distro.md` at the repository top level).
The tag is never pinned to a version or a digest,
so an upstream CachyOS update that breaks a task is a bug to fix at once.
Two derived base images carry what the network-free image builds need:

- `native-test-base.Containerfile` builds `localhost/git-policy-native-test-base`:
  CachyOS,
  the Rust toolchain `chromapm.lock.json` records,
  the build tools,
  and the tools the tests start:
  Git (at `/usr/bin/git`,
  where the tests expect the real Git),
  Node,
  pnpm,
  `strace` and cargo-nextest,
  plus the pinned npm data tarballs that `file-enforcer check` resolves a `.browserslistrc` against.
  The gate image and the mutation images build on it.
- `e2e/concurrent-commits.Containerfile` builds `localhost/cli-git-concurrent-e2e`:
  CachyOS with the distribution's Git
  and Node and `ssh-keygen`.

Every tool in these two images is the distribution's current pacman package,
with no version pin,
no source build and no downloaded archive (owner decisions of 2026-11-04:
"We don't need to pin git because my current system is already using git latest.",
"We don't need to pin Node too.",
and "Pacman for everything it has").
That is an exception to the repository rule that containers install locked tools from `chromapm.lock.json` rows,
for these test images only.
Pacman checks every package signature (`SigLevel = Required DatabaseOptional` in the CachyOS image).
The one tool the distribution has no dated name for is Rust:
`pacman --sync --info rust` names `1:1.100.0-1` and there is no nightly package,
so the gate's base installs the name `chromapm.lock.json` records with pacman's `rustup`,
which carries cargo,
rustc,
rustdoc and Clippy,
and which conflicts with pacman's `rust`,
`cargo` and `rustfmt`,
so it is the only Rust package there
(owner decision of 2026-11-15:
"Everything nightly.
This doesn't break "pacman for everything it has" if you're implying pacman doesn't have nightly.
And the lock's nightly is always the latest nightly anyway.").
The name arrives as the build argument `RUST_TOOLCHAIN`,
read from `chromapm.lock.json` by `locked_rust_toolchain` in
`package/git-policy/cli.container-tests/src/gate_checks_test_base.rs`,
so no date is written in this package's sources,
and a lock that moves the date builds a new base
(issue 6435).
Every workflow that builds this crate's release installs that same name,
through `.github/actions/rust-toolchain-setup`:
`cargo-publish.yml`'s `publish-crate` and `build-binary`,
`crate-release.yml` and `npm-release.yml`.
The compiler a release is built with is therefore the one the gate ran,
and each job's log carries the compiler's own version line.
`pants --no-pantsd run //package/git-policy/cli:test.git-image` prints that compiler's version line,
and the release of each tool the base image got.
Measured on 2026-12-02,
that line was `rustc 1.102.0-nightly (2be539647 2026-11-29)` for a lock whose `tools.rust.version` is
`nightly-2026-11-30`,
and the base built before this change answered a `rustc 1.100.1` from `Arch Linux rust 1:1.100.1-1`;
the Git release printed there may be newer than the wrapper's `MINIMUM_GIT_VERSION`,
below which a Git draws a warning and is not refused.
The CachyOS x86-64 image is a slimmed copy:
most of its packages lost their manual pages,
translations and docs,
while the pacman database still lists every file and `--needed` never restores them,
so the base image reinstalls Git
whenever the installed copy lacks the `githooks(5)` page the hook-event guard test reads;
its closing `man --where githooks` check still fails the build when the page is missing
(`doc/troubleshooting/cachyos-image-package-and-tool-differences.md`).

The base image also caches the two npm tarballs the `browserslist` rule of `file-enforcer`
(`package/file-enforcer/cli/src/kind_browserslist.rs`) resolves a `.browserslistrc` against.
That rule fetches a missing tarball into `$HOME/.cache/browserslist`
(`DataSource::user_default` in `package/browserslist/core-rust/src/source.rs`),
so offline it fails with `browserslist-fetch-failed`,
which a step run in a container with `--network none` cannot repair.
The base therefore downloads every package the lock lists,
at exactly the version it pins for each,
within the bounds that rule's own fetch applies:
a body of at most 64 MiB (`MAX_TARBALL_BYTES` in `package/browserslist/core-rust/src/source.rs`),
no redirect,
a status of exactly 200 and one 60-second bound on the whole request
(`package/browserslist/core-rust/src/fetch.rs`),
refuses any whose sha512 differs from the lock's,
and writes each under the hex digest name the rule reads.
The lock's text arrives as the `BROWSERSLIST_DATA_LOCK` build argument,
because the Containerfile copies nothing from its build context,
and it is part of the image tag as well;
the file stays the one source of the versions and digests.
The step's program is `native-test-base/browserslist-data-download.py`,
which arrives the same way as the `BROWSERSLIST_DATA_DOWNLOAD` argument and runs from standard input,
so the image holds no copy of it and its text is part of the tag too.
A name whose first addresses answer nothing does not fail the step.
The step takes each connection's socket from a scheduler of its own instead of `socket.create_connection`,
which tries a name's addresses one after another with the caller's whole timeout
([`Lib/socket.py`](https://github.com/python/cpython/blob/v3.14.10/Lib/socket.py#L848-L862),
and the gate base's Python 3.14.10 file is byte for byte that one):
it interleaves the addresses by family,
starts a further attempt every 250 milliseconds while none has answered,
and answers with the first address that connects,
which is RFC 8305's scheduler
([section 4](https://www.rfc-editor.org/rfc/rfc8305.html#:~:text=followed%20by%20an%20address%20of%20the%20other%20address%20family),
[section 5](https://www.rfc-editor.org/rfc/rfc8305.html#:~:text=default%20delay%20is%20250%20milliseconds.)).
On 2026-11-29 the step instead spent its whole 60-second bound on the registry name's first address,
whose packets went nowhere,
and ended the build with `caniuse-lite 1.0.30001820: no complete answer within 60 seconds`
while the same name answered the machine over IPv4 in a tenth of a second
(`doc/troubleshooting/python-urllib-walks-a-names-addresses-one-bound-at-a-time.md`).
A name no address of which answers still ends the build at that same bound with that same sentence,
and `pants --no-pantsd export-codegen //package/git-policy/cli:test.download-control` holds the step to both:
its cases run the step's own program against a name resolution and a registry of the control's own in a container with no
network,
one case giving a name addresses that never answer before the one that serves the file
and another giving it no address that answers at all.
One verified copy under `/opt/tester-home/.cache/browserslist` serves both users this repository's runners give an image
built on this base:
the wrapper's gate image as user 1000 with `HOME=/opt/tester-home`,
and an image built on the base without that switch as root,
whose `/root/.cache/browserslist` is a symlink to it.
Those tarballs are data,
not tools,
so the owner decisions of 2026-11-04 that every tool is pacman's current package
still hold for the tools of both images.

Each run of `native.test.container`,
`test.git-image`,
`test.e2e.concurrent.image` and
`test.e2e.concurrent.native.image` first pulls the `latest` tag with `podman pull --policy=newer`
(one small request when nothing changed;
a registry that cannot be reached is reported and the copy the host holds is used).
The derived base is tagged `<first digits of the pulled image ID>-<first digits of a hash of the Containerfile text and
the build arguments>`,
so a new CachyOS image,
an edited Containerfile,
a changed browserslist data lock or a lock that moved the Rust toolchain's date builds a new base (with network,
once) and every run after that finds it.
The gate image then builds from the base's ID with no network,
exactly as before,
and its layer cache is keyed on that ID.
`package/git-policy/cli.container-tests/src/base_image_command_derived.rs` holds the pull,
the tag and the build.
The resolver that picks `cachyos-v4`,
`cachyos-v3` or `cachyos` is `package/test-harness/core-matrix`;
a host that is not x86-64 stops with an error that names the image,
because these images have no Alpine variant.

### Container limits

Every container the verification tasks start is bounded.
The defaults are 2 GiB of memory,
2 CPUs and 512 processes,
defined in `package/mutation-test/cli-cargo-mutants/src/container_options_limits.rs`.
`native.test.container` is the one task that starts from its own bounds,
from `package/git-policy/cli.container-tests/src/container_image_gate_limits.rs`,
because a release waits on that gate and its suite is what the CPUs shorten
(`doc/planning/git-policy-cli-cachyos-test-containers.md` records the paired measurement):
- Four CPUs,
  which nextest reads as four tests at once and the image build as four compile jobs.
- A process bound of 256 for each of those tests,
  so 1024.
  The fault sweeps of the binary suite start six cases inside one test and each case
  starts a service and its Git programs,
  and at four tests at once the suite peaked at 401 processes in one run and reached
  the 512 the repository default allows in another,
  which failed three tests on `fork` with `Resource temporarily unavailable`.
  The same four tests at 1024 processes passed all 7,192.
- The suite's container has a bound of its own,
  4 GiB from `package/git-policy/cli.container-tests/src/container_image_gate_limits.rs` (`GATE_SUITE_MEMORY`),
  because it runs the crate's whole test run rather than compiling it.
  It took the repository default of 2 GiB until issue 6583 read the gates of 2026-11-27 at
  1,149.3 to 1,516.5 MiB of it,
  with `memory.events` `max` 0 and `oom_kill` 0 every time.
  Measured in the gate's own image and settings with a bound no step of the run met,
  the container peaked at 1,486.0 MiB,
  and `memory.stat` at that peak says what it is made of:
  976.7 MiB of anonymous memory,
  469.3 MiB of page cache,
  25.0 MiB of kernel memory and 21.7 MiB of slab,
  and 0 MiB of shared memory,
  so the fixture root's tmpfs held nothing at the peak.
  Of that anonymous memory,
  892.2 MiB was one control,
  `what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::tests::the_service_setup_and_its_words_are_used_only_by_the_service_mode`,
  holding it for 25.4 s beside three `checking_the_source_tree_against_the_rules::` controls of 28.2 to 29.1 MiB each
  and nextest's own 82.2 MiB,
  which is why the peak is not nextest's concurrency.
  `doc/planning/git-policy-cli-cachyos-test-containers.md`
  ("The suite container's own memory bound,
  measured 2026-11-27") holds the arm and the arithmetic.
  Four GiB is 2.76 times that reading and 2,610 MiB above it:
  two more controls holding what the largest one holds still fit,
  at 3,270 MiB.
  A gate at its bounds therefore holds 12 GiB of the host at once,
  where it held 10 GiB while the suite shared the repository default.
  `--memory` after the task name,
  or `--container-memory` on `native.gate`,
  lowers every container of the gate for a host that cannot spare the bound.
- A container the kernel kills inside its bound says so.
  Each of the gate's containers has its own `memory.events` read every 100 ms while it runs
  (`package/git-policy/cli.container-tests/src/gate_measurements_cgroup_memory.rs`),
  because `--rm` takes a container's cgroup with it,
  and a container whose events count a kill is named by one line of its own beside whatever the check said:
  the container,
  the number of kills,
  the `memory.max` bound the kernel held it at,
  the peak it reached,
  and the two options that raise it.
  A run that met no kill prints nothing.
  A dying cgroup gives its files up one at a time,
  so a reading taken while a container's cgroup goes answers only part of it;
  such a reading never replaces the whole one before it
  (`package/git-policy/cli.container-tests/src/scope_accounting_whole_readings.rs`),
  which is why the line rests on the last reading that answered every part of the one before it.
- The Clippy container has a bound of its own,
  8 GiB from `package/git-policy/cli.container-tests/src/container_image_gate_limits.rs` (`GATE_CLIPPY_MEMORY`),
  because it compiles every target of the crate,
  the test build included,
  rather than running the suite.
  At the shared 2 GiB the kernel killed that compile on 2026-11-27
  while the gate's suite passed all 12,089 tests (issue 6562),
  and the 4 GiB the planning record had named would not have held it either.
  Measured in the gate's own image and settings with a bound no step of the run met,
  the Clippy container peaked at 4,574.4 MiB
  (`memory.peak`,
  `memory.events` `max` 0,
  `oom_kill` 0),
  and five gates at the bound that followed read 4,790.0,
  4,835.4,
  5,062.8,
  5,273.4 and 5,278.7 MiB,
  every one with `memory.events` `max` 0 and `oom_kill` 0;
  the suite's container read 1,149.3 MiB in that arm and up to 1,516.5 MiB in the gates.
  `doc/planning/git-policy-cli-cachyos-test-containers.md`
  ("The Clippy container's own memory bound,
  measured 2026-11-27") holds the arm,
  the gates and the arithmetic.
  Eight GiB is 1.55 times that highest reading and 2,913 MiB above it.
- The image build has a bound of its own,
  8 GiB from `package/git-policy/cli.container-tests/src/container_image_gate_limits.rs` (`GATE_BUILD_MEMORY`),
  because it compiles the crate's three layers at four jobs rather than running the suite.
  The build's compile of the wrapper's own sources peaked at 5,363.4 MiB under a 10 GiB cap no step of it met,
  and the shared 2 GiB held that step at its cap in reclaim:
  `memory.peak` 2,048 MiB,
  `memory.events` `max` 149,888,
  its own `memory.pressure` some avg10 22.33,
  29.8 s of stall over 196 s,
  and 197.1 s against 87.2 s without the cap.
  That reclaim is the stall the issue measured at 2026-11-24T19:20-05:00
  (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`),
  and `doc/planning/git-policy-cli-cachyos-test-containers.md`
  ("The image build's own memory bound,
  measured 2026-11-24") holds the arms,
  the ratios and the bound's arithmetic.
  Eight GiB is 1.53 times the measured peak and inside the 20 GiB the gate's own systemd unit allows.
  The base image's own build keeps the 2 GiB default,
  because it compiles nothing and no measurement of it exists.
  A host with less than 8 GiB to spare runs the build from `--memory`,
  which bounds the build and the suite together,
  and a gate given more than four CPUs compiles more jobs at once and wants its `--memory` raised the same way,
  while the suite's own memory bound follows its test threads.

A bound a person passes after the `--` still wins,
with one exception:
the process bound is a floor that follows the test count,
so a `--pids-limit` below it is raised and the gate prints the line that says so.
A `--memory` bounds the image build,
Clippy and the suite's container together,
so a host with less memory than the build's own 8 GiB,
or Clippy's,
is served by lowering that one value;
the gate prints which bound each container got before it builds.
Every task accepts overrides after the `--` of `pants --no-pantsd run`,
with these exact option names:

- `--memory <size>` is a whole number with an optional unit `b`,
  `k`,
  `m` or `g`,
  such as `512m` or `2g`.
- `--cpus <count>` is a number from `0.01` with at most two decimals,
  so `1`,
  `1.5` and `0.25` are valid.
  The build CPU quota is derived as `cpus * 100000` microseconds per 100000 microsecond period.
- `--pids-limit <count>` is a whole number of processes from `1`.
  It is accepted only where the container has a process cap,
  and rejected with a message otherwise.

Every container also starts at the lowest disk weight,
`--blkio-weight=10` and `--cgroup-conf=io.weight=10`
(`LOWEST_DISK_WEIGHT` in `package/mutation-test/cli-cargo-mutants/src/container_options_constants.rs`
and `disk_weight_arguments` in `container_options_disk_weight.rs`);
no option raises it.
Where the control groups offer no `io.weight`,
the shared helper leaves the weight out with one note on standard error
and keeps the other limits,
as `@monochromatic-dev/container-limit-core` documents.
Podman writes the first to `io.bfq.weight`,
which the BFQ I/O scheduler reads,
and the second to `io.weight`,
which the iocost controller reads,
and each leaves the other file at the default weight,
so passing both puts whichever file the host's disk scheduler reads at the lowest value.
`podman build` accepts neither option,
so the containers of image builds keep the default weight.

A value is a separate token (`--memory 1g`);
the `--memory=1g` form is not read and reaches the task's own option parser,
which rejects it as an unknown argument.
An invalid value stops the task before any container starts.
The message names the option and the accepted forms.
Options repeat with the last one winning,
and the number of build jobs (`CARGO_BUILD_JOBS`,
`make --jobs`) follows the whole CPUs of the limit,
never below one.

```sh
# Run from the repository top level.
pants --no-pantsd run //package/git-policy/cli:native.test.container -- --memory 4g --cpus 4
pants --no-pantsd run //package/git-policy/cli:native.mutation.scoped -- --memory 1g --cpus 1 --file src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/first_step_of_a_command.rs
pants --no-pantsd run //package/git-policy/cli:test.e2e.concurrent.native -- --memory 1g --cpus 1
pants --no-pantsd run //package/git-policy/cli:test.git-image -- --memory 4g
```

- `native.test.container` accepts all three options,
  and so do `native.mutation.scoped` and `test.git-image`.
- `native.test.container` also takes `--test-filter <name>` after the `--`,
  which is not a bound:
  the `native.test.container` bullet under "Development" describes what it narrows and what it leaves running.
- `pants --no-pantsd export-codegen //package/git-policy/cli:native.mutation`
  runs the gate and then the mutation step with their default options.
- `test.e2e.concurrent.native` takes `--memory` and `--cpus` as task flags and applies them to the run.
  The image build it depends on uses the defaults,
  and the compiled command also accepts them after `image` or `base` through
  `pants --no-pantsd run //package/git-policy/cli.e2e:suite -- image`.
  The offline suite uses the shared container process limit and its own init process.
- The mutation manifest records the limits it ran with,
  and the gate and image-build manifests record the container argument arrays.
- `native.mutation.scoped` reuses the image of the last gate,
  whose `CARGO_BUILD_JOBS` was fixed when it was built.
  Run the gate with the same `--cpus` for the job count to match.
- The `package/git-policy/cli.fuzz` campaign uses the defaults from the same module and has no override options yet.

### Who runs a mutation campaign

The session's main agent starts every campaign of this package and waits on it,
never a subagent;
the owner's reason
is in the launcher's [Who runs a campaign](../../mutation-test/cli-cargo-mutants/README.md#who-runs-a-campaign).

### Resuming a mutation campaign

`native.mutation.scoped` and `native.mutation.parallel` (and so `native.mutation`) are resumable.
A kill,
a reboot,
an out-of-memory stop or `systemctl --user stop <unit>` loses no scored mutant:
run the same task with the same options on the same gate image and it continues where the campaign stopped,
scoring only mutants that no earlier run scored,
whether they were caught,
missed,
timed out or unviable.
For `native.mutation.parallel`,
start the same launcher command again;
each file resumes its own campaign
(see "Image tags of a parallel launch" for what the launcher does to the unit image tags first).

### Image tags of a parallel launch

Each file unit of `native.mutation.parallel` runs the image `localhost/git-policy-native-test:<label><index>`
(the shared launcher's default `--tag-template`,
one tag per file).
Those tags do not exist after a gate,
so before it starts any unit the launcher makes them
(`package/git-policy/cli.mutation/src/bin/launch_git_workers.rs` over `run_parallel_git_commands_shared_launcher.rs`,
whose `ensure_unit_images` is the shared launcher's;
its README,
"Image tags",
has the rules):
it runs `podman tag <full ID of the gate image> localhost/git-policy-native-test:<label><index>` for every unit,
reads every tag back,
and starts nothing if one does not name the gate image.
A plain `native.mutation.parallel -- <label> <files>` therefore works right after `native.test.container`,
with no `podman tag` by hand.

The gate image is the one the last `native.test.container` built,
`localhost/git-policy-native-test:<tag>` with the tag from `GIT_POLICY_NATIVE_IMAGE_TAG`,
or `development` when that variable is not set in the launcher's shell
(`gate_image_tag_of` in
`package/git-policy/cli.container-tests/src/gate_manifest_image_tag.rs` and `remote_verdict_program_bounds.rs`,
and `gate_image_tag_of` in `package/git-policy/cli.mutation/src/git_campaign_inputs_gate_image_tag.rs`,
which the mutation tasks and their launcher use,
so they name one image).
To make the tags from another gate image,
pass `--from-tag <tag>` after the `--`:
the person's flag comes after the launcher's own,
and the later one wins.
A relaunch of a label after a new gate moves that label's tags to the new image and prints a line for each
(the old image stays in storage).
A running unit keeps the image it started with,
and a resumed campaign over a new image is another campaign directory.
If the gate image does not exist,
nothing starts and the message names the image and `--from-tag`.
The launcher exits 0 only when every file unit started:
a unit that `systemd-run` refuses is named with its error and the launcher exits 1,
while the other units keep running
(the shared launcher's README,
"Exit status and errors").
A refused launch prints only the plain message,
with no stack trace.
Before this change the launcher started units whose tags did not exist,
every one died at once with "image not known",
and the launcher exited 0 (2026-11-07).

The campaign's results are in `target/verification/native-mutation-<key>/`,
where the key names the gate image,
the exact options,
the digest of the planted controls and the identity of the code that runs and judges them,
so a changed control table or runner rescores.
While a campaign runs,
`attempt-NNN/mutants.out/` there holds the outcomes scored so far in `caught.txt`,
`missed.txt`,
`timeout.txt` and `unviable.txt`.
When it ends,
`mutants.out/` holds the same four files as the union of every attempt,
with `outcomes.json`,
`log/`
and `diff/`,
and `exit.json` records the status of the whole campaign (`attempt` and `skippedMutants` say how many
earlier mutants the last run left out).
To score everything again,
delete that directory;
a rebuilt gate image gets a new one by itself.
The mechanism,
the choice of cargo-mutants `--iterate`,
and the limits are in `package/mutation-test/cli-cargo-mutants/README.md`.

### What a mutation campaign costs per mutant

Every mutant runs the package's tests,
so the cost of a campaign is mutants times the time the tests need
(`doc/planning/mutation-campaign-per-mutant-cost.md` has the measurements).
Two measures cut it;
both keep every kill and every result.

The baseline is skipped when the gate already passed on the same image.
`native.test.container` writes `manifest.json` (the full ID of the image it tested) when it starts and `passed.json`
(`tests`,
`clippy` and the same `image`) only after the test run and Clippy both exited zero,
in `target/verification/native-<random>/`.
`native.mutation.scoped` resolves the ID of the image it layers cargo-mutants over and runs the unmutated baseline only
when no such directory names that ID with a passed record;
the log says which it did (`Baseline: skipped, because
<directory> proves ...` or `Baseline: run, because no gate evidence ...`) and the campaign manifest records the
directory as `baselineProof`.
A rebuilt snapshot has another image ID,
so it has no proof until its gate has passed.
The proof is the gate's pass on that image,
and only for a campaign whose `--memory` and `--pids-limit` are at least the ones in the gate manifest's `limits`:
with fewer processes than the gate had,
the fork failures of 2026-11-01 would come back as caught mutants,
so the log names the gate directory and the limits and the baseline runs.
A manifest that records no readable limits proves nothing.
A campaign that reuses a gate image runs at whatever `--pids-limit` it was given,
which defaults to the repository's 512 processes,
while the gate's own bound is 1024 for its four test threads:
pass `--pids-limit 1024` after the `--` of the campaign task to keep the proof,
or that campaign's baseline runs once.
Taking the gate's own bound from its manifest is the follow-up this paragraph leaves open.

The planted controls (a full suite run per guard removal,
about 24 minutes per campaign) are skipped by the same idea.
A campaign whose controls were all noticed leaves `planted-controls-passed.json` in its evidence directory
(in its `pass-1` directory for a two-pass campaign),
written to a private temporary file,
closed and flushed with GNU coreutils `sync --data`,
then renamed so a reader never sees half of it.
A failed flush aborts the publication and removes the temporary file without replacing an existing record.
If `sync` has not finished after 60 seconds,
the verification runner requests a stop and names the path that could not be synced.
The record holds `plantedControls: true`,
the full `image` ID,
`limits` (the container arguments the controls ran with),
the control names in `controls`,
and `controlsSha256`,
a digest of every control's file,
replaced text,
new text and named test.
`native.mutation.scoped` looks through `target/verification/native-mutation-*` before it plants anything,
and skips the controls when a record names the same image ID,
the same controls,
and no more `--memory` or `--pids-limit` than this campaign has.
The log says `Planted controls skipped, because <record> proves ...`
or `Planted controls: run, because no campaign evidence proves ...`.
A rebuilt snapshot has another image ID,
and a control added,
removed or edited has another digest,
so either one runs the controls again.
A record made at larger limits is named in the log and not used.
A control that was not noticed,
or one whose planted source did not compile,
leaves no record.
`--cpus` is recorded but not compared,
because fewer CPUs only slow the suite.
The record also holds `harnessId`,
the value `running_planted_harness_id` in `package/git-policy/cli.mutation/src/planted_proof_identity.rs` computes:
the digest of the sources that run and judge the controls,
embedded at compile time by `RUNNING_SOURCES` in that file
(`planted_guards_run_controls.rs`,
`planted_guards_run_control.rs`,
`planted_guards_commands.rs`,
`planted_guards_host.rs`,
`planted_guards_result.rs`,
`planted_evidence_outcome.rs`,
`fuzz_controls_plant.rs` and `base_image_command_process.rs`).
It is part of the loaded code,
not hashed from disk afterwards,
so an edit between loading and writing cannot publish a record for code that never ran,
and it is content-derived,
so two branches that change the judge differently cannot share an identity the way a counter would.
The test beside that module asserts that the running identity equals the digest read from those files,
so editing any of them without updating the computed identity fails the test,
and a record of another identity is not proof.
Limits are not parsed as Podman parses a command line.
The runners write only `--rm`,
`--init`,
`--network=none`,
the two disk-weight arguments (a record made before they existed lacks them and is still read),
`--cpus=` and one `--memory=` and one `--pids-limit=`,
so a recorded argument list with anything else
(a repeated bound,
a split or attached short option,
a cluster,
an option whose value looks like a bound,
a trailing bare option) was not written by a runner and gives no proof,
whatever it would mean to Podman.
A zero or unlimited value (`--pids-limit=-1`) is no bound a campaign can be compared with either.
The same reading applies to the gate's `passed.json` proof.
Campaigns take no lock for this.
Two campaigns started together over one image,
with no record yet,
both run the controls and each writes its own record;
neither waits for the other,
because waiting would serialize work that is independent.
The cost is that both pay the 24 minutes,
so start one first and the rest after its record exists.
`NATIVE_MUTATION_SKIP_PLANTED=1` still skips without any record
(a person's claim that another campaign ran them).
A resumed campaign is held to the same rule as a new one,
and a changed control table or a changed runner or judge rescores:
the digest of the controls and the runner and judge identity are part of the campaign key,
so a campaign run after either changed is another directory that keeps no scored results.

`native.mutation.parallel` runs the controls beside the file units,
never before them (`package/git-policy/cli.mutation/src/planted_units_parallel_start.rs`,
started by `launch_git_workers.rs`).
Before it starts anything it resolves the image ID of every unit's tag,
and looks for a proving record with the reader above,
at the memory and process limit the units will run with.
With a record,
no extra unit starts,
and each file unit logs the record it found.
Without one,
it starts one more capped unit per distinct image,
named `<unit prefix>-<label>-planted-<first 12 of the ID>`,
through the same slot limiter.
That unit runs only `native.mutation.planted`,
and writes the record into a `native-mutation-planted-*` evidence directory.
The file units start at the same moment and do not wait.
Each skips the controls,
because `NATIVE_MUTATION_PLANTED_UNITS` names the unit for its image,
and logs `Planted controls skipped here, without proof`,
with the unit and the image.
That skip is not a pass:
the results of those campaigns hold only once the controls unit ends with a `planted-controls-passed.json` for the image.
The launcher prints the controls unit,
its log and that rule,
and puts the unit first in the `systemctl` wait hint.
The controls unit's log ends with `Planted controls passed; recorded in <record>`,
or with `Planted controls FAILED over image <ID>`,
followed by the controls that were not noticed,
and the unit then shows as failed.
If systemd refuses the controls unit,
or a tag does not resolve to an image,
the launcher says so,
and the file units of that image plant the controls themselves,
as `native.mutation.scoped` does alone.
`--setenv NATIVE_MUTATION_SKIP_PLANTED=1` after the `--` still skips without proof,
and no controls unit starts.
The controls unit runs the full image ID the launcher inspected (`--image`),
never the tag,
which may be moved while the unit waits for a slot.
The launcher inspects with the environment a unit gets
(the tag,
the `--setenv` entries,
and its own `TMPDIR`,
`PATH` and `HOME` last) and nothing inherited from its shell but `XDG_RUNTIME_DIR`,
so it looks in the container storage the units will use,
and it refuses a `--setenv` of the image tag variable or of `NATIVE_MUTATION_PLANTED_UNITS`,
which it sets itself,
because an override would run another image than the one inspected.
The controls unit gets the same extra environment as the file units,
with the launcher's own `TMPDIR`,
`PATH` and `HOME` last.
It succeeds only when it published a matching record or found one,
so a record that could not be written fails the unit.
A campaign that deferred keeps its obligations in its manifest as the list `plantedControlsDeferred`.
Each holds the image,
the limits the campaign ran with,
the digest and names of the controls,
the runner and judge identity,
and the controls unit with its systemd invocation ID and its log.
The launcher names the invocation it started in the coordination entry,
so a campaign defers only to that invocation and never to a later unit that took the name.
Whether an obligation is met is asked on demand and never kept:
a matching record exists,
found with the same reader and by the saved keys,
not by the asking process's own table or code,
or it does not.
Finalization and `native.mutation.reconcile` run that lookup and print the record path,
or "no record yet" with the unit,
its invocation and its log.
With no record,
an obligation is pending while that very invocation runs,
and unvalidated once it ended,
after one more look for a record published in between.
Unvalidated fails the campaign's finalization,
so a campaign whose controls failed never passes.
So does a manifest that is unreadable,
holds an incomplete obligation,
is missing after the campaign finished (`exit.json` without `manifest.json`),
or no longer holds an obligation the running process itself decided to keep.
A campaign's key includes the controls digest,
the runner and judge identity,
and the memory and process limit (the memory normalized to bytes),
and `campaign.json` records those key parts in full so that a clash of the shortened key is refused,
so a resumed campaign has the same controls,
runner and limits as the attempt that deferred,
and a proof or a local run in a resume pays that obligation by construction.
An attempt that proves or runs the controls writes a manifest without the field,
and a person's skip does the same.
The two passes of a two-pass campaign share the key and each directory is validated by its own manifest.
A pass that runs the controls itself while the first pass is still waiting for a record must publish its own,
and fails the campaign with the reason when it cannot,
because a debt in another directory is paid only by a record the lookup finds.
A directory in which a container ran
(an `attempt-*` holds `mutants.out`) and that has no manifest is invalid,
finished or interrupted;
a controls-only directory,
an attempt that never started,
and the aggregate root of a two-pass campaign whose pass 2 never ran have none and are exempt.
The controls unit's name carries a token unique to the launch,
so no other launch's unit can be taken for it.
A file unit that starts after the controls unit is gone and left no record runs the controls itself.
`pants --no-pantsd export-codegen //package/git-policy/cli:native.mutation.reconcile` looks up the obligation of every campaign under `target/verification` later,
and exits nonzero unless all are validated.

`--passes 2` runs each file's campaign in two passes.
Pass 1 runs only the tests that can reach the mutated file:
the tests of its module and of every module that imports it,
directly or through other modules (the closure of importers over the crate's `use` paths under `src`),
plus the test targets that refer to one of those modules,
and never the binary suite (`native_binary`).
Pass 2 runs the whole suite on the mutants pass 1 missed or timed out,
and on those only.
The report in `mutants.out` and the exit status read as one campaign:
a mutant pass 2 scored has pass 2's outcome.

```sh
# Run from the repository top level; one file, two passes, measured on its own before a queue is started.
pants --no-pantsd run //package/git-policy/cli:native.mutation.parallel -- --passes 2 --timeout 900 m1 query_request_answer_and_context.rs
```

`--passes 2` refuses a glob `--file`,
no `--file` and a file the library does not declare,
instead of quietly running one pass.
It also refuses to start without the gate proof above:
pass 1 runs a filtered baseline at best,
so run `native.test.container` first,
at limits no larger than the campaign's.
A campaign directory started with `--passes 2` refuses a run without it,
and the other way round;
move the directory away to switch.
The selection is written to the manifest (`passOne`) and to the log.
How the two passes are seeded,
composed and resumed is in `package/mutation-test/cli-cargo-mutants/README.md` under "Two passes".

### Source layout

The crate is one library and one executable
(`monochromatic-git-policy-cli`,
which is also the commit service in its service mode and the ZFS route's root modes,
whose decisions are the library's
`src/removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins/, src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/`),
and its sources live under `src/`.
Each folder there is one subsystem,
so a contributor opens a folder for a concern instead of searching a flat list of prefixed file names.
The small-file rule stays:
a folder holds many small modules,
each with its sidecar test file.

#### How a module is reached

- `lib.rs` is the map.
  It declares each folder (`pub mod command;`) and re-exports nothing.
- Each folder's `mod.rs` declares the modules inside it with one documented line each.
- A path names the folder and then the module,
  as `crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option` does,
  and a name inside that module is reached through the module that defines it:
  no file outside a folder's `mod.rs` and the root re-exports a name of another file,
  or every name of a module,
  in the library target,
  the executable's or either test target,
  so an import names the file the name is declared in.
  A statement whose names come from a module written inside its own file re-exports nothing of another file,
  which is what `src/saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/discarded_store.rs`
  and `src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder.rs` write for a build this platform does not compile;
  `checking_the_source_tree_against_the_rules::no_file_outside_an_index_re_exports_a_name_tests` is the guard,
  and it reads the tree's own answer rather than a list of lines.
- From another crate the same module is `git_policy_cli::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option`.
  The fuzz crate and the integration tests name modules the same way.
- `use super::` in a module that a folder declares directly names the folder,
  not the crate root.
  Write `use crate::folder::module_name` to reach a module of another folder.
- Library test names now start with the folder:
  `understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::tests::name`.
  The integration test roots (`native_binary`,
  `native_candidates`) keep their names.

#### Who depends on whom

The repository's layout rules are on for this crate since 2026-11-25
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
`monochromatic-lint.config.jsonc` turns them on in its block `layout-git-policy-cli`.
The crate does not satisfy them yet,
so today's findings stand in the two allow lists beside this file:

- `layout-allow-list/folder-rule.txt` holds what `rust/folder-uses-links` still reports:
  a `uses <folder> -> <folder>` line for the uses inside a folder or an entry loop,
  a `missing-link <folder> -> <folder>` line for a `uses` link the crate does not hold,
  and the lines of the rule's other findings,
  among them the module files a group folder holds beside its child folders.
  A `glob <file> <module>` line records a `pub use folder::*` re-export,
  which the linter reads as the module that writes it rather than the module it names;
  the two such lines the list held left with the two re-exports they recorded,
  and no such line stands now.
- `layout-allow-list/file-rule.txt` holds what `rust/file-order-in-folder` still reports:
  a `file-uses <folder> <file> -> <file>` line for the uses inside a file loop,
  and an `index-item <index file> <kind>-<name>` line for an item an index file holds beside its top doc,
  its `mod` lines and its re-exports,
  such as the function `main.rs` holds beside `fn main`.

Each round deletes the lines of the findings it untangles,
so a list only shrinks and no number of lines on this page can stay true:
count each kind of line from the list itself.

```sh
# Run from the repository top level: one line per kind of line, with its count.
cut --delimiter=' ' --fields=1 package/git-policy/cli/layout-allow-list/folder-rule.txt | sort | uniq --count
cut --delimiter=' ' --fields=1 package/git-policy/cli/layout-allow-list/file-rule.txt | sort | uniq --count
```

The `missing-link` lines are recorded rather than written,
because a link set that holds mutual uses makes `cargo package --list` walk without end:
cargo follows every `uses` link,
and the crate's loops make those paths multiply.
Measured on 2026-11-25 in the round whose commit `457a1f6142` wrote it into `doc/planning/cli-git-source-layout.md`:
`cargo package --list` answered in 1.9 s with the 109 links the crate had then,
and gave no answer after 120 s with the 421 links it owed then.
The crate's own control `checking_the_source_tree_against_the_rules::packaged_uses_links_tests` reads that list,
and a release runs `cargo publish --dry-run`.
So a round writes a folder's links when that folder's uses no longer loop,
and deletes the lines of those links from the list in the same change.

A line matches only while its finding is still there,
so a round that untangles a use deletes its line,
and the rule refuses a use added inside a loop the list tolerates today.
Both rules run in the package's `lint.monochromatic-lint` task,
never in the container gate,
and `package/linter/monochromatic-lint/README.md` describes the lists.

#### Subsystems

- `src/asking_the_commit_service_to_save_a_commit/choosing_which_git_each_start_runs/, src/extra_working_folders_for_one_project/reading_the_wrapper_words_out_of_one_invocation/, src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/, src/running_the_real_git_program/deciding_whether_one_path_entry_is_the_real_git/, src/running_the_real_git_program/running_a_git_command_reading_its_answers_and_naming_git_processes/, src/running_the_real_git_program/the_decisions_records_and_answer_of_one_git_step/, src/running_the_real_git_program/the_git_repository_and_worktree_one_command_works_on/, src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/, src/understanding_the_git_command_you_typed/spellings_that_switch_the_wrapper_off/, src/understanding_the_git_command_you_typed/the_control_words_policy_names_and_process_start_directory/, src/understanding_the_git_command_you_typed/what_each_git_command_accepts/, src/waits_logs_names_and_checksums_used_everywhere/environment_variables_for_git_children/, src/waits_logs_names_and_checksums_used_everywhere/the_chain_of_starts_and_the_cached_git_version/, src/waits_logs_names_and_checksums_used_everywhere/the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/, src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/`:
  what one invocation does from arguments to Git:
  the decision,
  real Git resolution,
  forwarding,
  startup,
  management words and the wrapper's own Git version check.
- `src/running_the_real_git_program/reading_every_git_setting_once_and_looking_them_up/, src/running_the_real_git_program/reading_one_git_setting_the_way_git_reads_it/, src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/`:
  reading and validating `monochromatic-git-policy-cli.config.jsonc` and the Git configuration a command is judged by.
- `src/reading_what_a_commit_would_save/the_facts_a_policy_asks_and_the_work_a_command_would_throw_away/, src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/, src/rules_about_what_a_command_may_do/rules_that_add_flags_to_a_command/, src/running_every_check_in_order/the_built_in_policies/, src/running_the_real_git_program/what_clean_deletes_and_which_config_file_is_read_or_written/, src/saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/, src/saving_copies_of_what_a_command_would_throw_away/saying_where_a_clean_put_a_nested_repository/, src/understanding_the_git_command_you_typed/reading_options_the_way_git_does/, src/understanding_the_git_command_you_typed/what_each_git_command_accepts/`:
  the option grammar of each Git command the wrapper understands and the rules that rewrite,
  refuse or hint.
- `src/policy/`:
  the policy engine:
  registry,
  triggers,
  events,
  passes over candidates and the direct fix.
- `src/running_every_check_in_order/fixing_markdown_in_process/`,
  `src/running_every_check_in_order/checking_version_bumps_in_a_commit/`,
  `src/reviewing_landed_commits_against_standards/`:
  three policies large enough for a folder each.
- `src/reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save/, src/reading_what_a_commit_would_save/scanning_those_bytes_for_forbidden_strings/`:
  what a commit or push would add,
  read from the index or objects,
  and the scanner run over it.
  Its `candidate_consumer_tests.rs` is the `native_candidates` test root.
- `src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/, src/asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/, src/reading_what_a_commit_would_save/building_the_private_index_keeping_the_timing_figures_and_making_the_message/, src/rules_about_what_a_command_may_do/rules_about_what_a_commit_may_contain/, src/running_the_real_git_program/running_a_git_command_reading_its_answers_and_naming_git_processes/, src/running_the_real_git_program/the_decisions_records_and_answer_of_one_git_step/, src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/, src/the_commit_command/running_the_commit_command_and_saying_what_the_service_answered/`,
  `src/a_hidden_copy_of_git_data_for_preparing_commits/replaying_changes_onto_new_commits/, src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/, src/asking_the_commit_service_to_save_a_commit/creating_the_hidden_git_folder_one_commit_is_prepared_in/, src/waits_logs_names_and_checksums_used_everywhere/naming_a_hidden_git_folder_and_the_requests_that_run_git_inside_it/`,
  `src/reading_what_git_saved_on_disk/what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured/, src/running_the_real_git_program/the_decisions_records_and_answer_of_one_git_step/, src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/, src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/, src/waits_logs_names_and_checksums_used_everywhere/parsing_the_words_of_a_git_step/, src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/, src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/, src/waits_logs_names_and_checksums_used_everywhere/the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/, src/waits_logs_names_and_checksums_used_everywhere/who_owns_a_transaction_folder/`:
  the wrapper's commit path,
  the shadow repository it prepares on and replays onto,
  and the durable transaction records with their recovery.
- `src/a_hidden_copy_of_git_data_for_preparing_commits/keeping_the_queue_of_work_a_landed_commit_leaves/, src/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/, src/asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/, src/names_kept_from_the_earlier_release/reading_one_process_command_line_to_find_the_earlier_service/, src/names_kept_from_the_earlier_release/telling_whether_an_earlier_commit_service_still_runs/, src/pushing_after_a_commit_and_pushing_by_hand/keeping_the_git_directories_the_service_was_woken_for/, src/pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/, src/pushing_after_a_commit_and_pushing_by_hand/the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names/, src/reading_what_a_commit_would_save/building_the_private_index_keeping_the_timing_figures_and_making_the_message/, src/reading_what_git_saved_on_disk/finding_the_git_folders/, src/running_the_real_git_program/the_repository_locations_and_worktree_command_plans_of_one_command/, src/the_background_commit_helper/after_commit_work_of_the_service/, src/the_background_commit_helper/landing_commits/, src/the_background_commit_helper/sending_the_commit_request_and_settling_what_landed/, src/the_background_commit_helper/settling_the_batches_an_earlier_service_left_open/, src/the_background_commit_helper/the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives/, src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/, src/the_commit_command/running_the_commit_command_and_saying_what_the_service_answered/, src/waiting_your_turn_to_change_git_files/asking_git_what_the_object_reader_would_not_answer/, src/waiting_your_turn_to_change_git_files/deciding_whether_a_commit_waits_for_the_disk/, src/waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/, src/waiting_your_turn_to_change_git_files/keeping_one_commit_on_the_wrappers_own_side_reference/, src/waiting_your_turn_to_change_git_files/the_state_a_landing_carries_with_its_task/, src/waits_logs_names_and_checksums_used_everywhere/reading_paths_and_listening_sockets_from_the_machine/, src/waits_logs_names_and_checksums_used_everywhere/the_checked_message_values_and_the_commands_a_failure_gives/, src/waits_logs_names_and_checksums_used_everywhere/the_proof_that_says_which_process_holds_a_lock/, src/waits_logs_names_and_checksums_used_everywhere/what_a_wait_for_the_index_lock_found_and_where_its_time_went/, src/waits_logs_names_and_checksums_used_everywhere/who_owns_a_transaction_folder/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/making_a_commits_records_reach_the_disk_in_the_background/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_names_states_lease_and_verdicts_of_a_queued_work_item/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_protocol_lines_and_the_sentence_of_each_failure/` and `src/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/, src/merging_without_touching_your_files/the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes/, src/names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/, src/pushing_after_a_commit_and_pushing_by_hand/finding_which_worktree_each_commit_service_instance_belongs_to/, src/the_background_commit_helper/after_commit_work_of_the_service/, src/the_background_commit_helper/landing_commits/, src/the_background_commit_helper/settling_the_batches_an_earlier_service_left_open/, src/the_background_commit_helper/sweeping_up_after_the_services_of_removed_worktrees/, src/the_background_commit_helper/talking_to_the_systemd_user_manager/, src/the_background_commit_helper/what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/, src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/, src/the_commit_command/reading_the_line_a_client_sent_as_a_message/, src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/naming_the_commit_service_of_each_worktree_from_its_git_folder/, src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/talking_to_the_per_person_service_manager_over_the_session_bus/, src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_review_credential_that_hides_its_value/, src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/, src/waits_logs_names_and_checksums_used_everywhere/keeping_a_line_the_wrapper_printed_in_the_journal/, src/waits_logs_names_and_checksums_used_everywhere/reading_paths_and_listening_sockets_from_the_machine/, src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/, src/waits_logs_names_and_checksums_used_everywhere/sending_log_entries_to_the_system_journal/, src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/, src/waits_logs_names_and_checksums_used_everywhere/the_checked_message_values_and_the_commands_a_failure_gives/, src/waits_logs_names_and_checksums_used_everywhere/which_release_is_newer_and_whether_a_writer_holds_a_file_open/, src/what_happens_when_you_type_a_command/running_the_background_commit_service_and_the_work_after_each_commit/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/how_a_control_ends_or_holds_the_background_commit_helper/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_protocol_lines_and_the_sentence_of_each_failure/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_socket_paths_and_unit_names_of_one_service_instance/`:
  what the resident commit service does to land a commit,
  and the service mode's code around it:
  protocol,
  server,
  client,
  journal,
  and the start,
  address and note of the service in `src/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/, src/merging_without_touching_your_files/the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes/, src/names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/, src/pushing_after_a_commit_and_pushing_by_hand/finding_which_worktree_each_commit_service_instance_belongs_to/, src/the_background_commit_helper/after_commit_work_of_the_service/, src/the_background_commit_helper/landing_commits/, src/the_background_commit_helper/settling_the_batches_an_earlier_service_left_open/, src/the_background_commit_helper/sweeping_up_after_the_services_of_removed_worktrees/, src/the_background_commit_helper/talking_to_the_systemd_user_manager/, src/the_background_commit_helper/what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/, src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/, src/the_commit_command/reading_the_line_a_client_sent_as_a_message/, src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/naming_the_commit_service_of_each_worktree_from_its_git_folder/, src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/talking_to_the_per_person_service_manager_over_the_session_bus/, src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_review_credential_that_hides_its_value/, src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/, src/waits_logs_names_and_checksums_used_everywhere/keeping_a_line_the_wrapper_printed_in_the_journal/, src/waits_logs_names_and_checksums_used_everywhere/reading_paths_and_listening_sockets_from_the_machine/, src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/, src/waits_logs_names_and_checksums_used_everywhere/sending_log_entries_to_the_system_journal/, src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/, src/waits_logs_names_and_checksums_used_everywhere/the_checked_message_values_and_the_commands_a_failure_gives/, src/waits_logs_names_and_checksums_used_everywhere/which_release_is_newer_and_whether_a_writer_holds_a_file_open/, src/what_happens_when_you_type_a_command/running_the_background_commit_service_and_the_work_after_each_commit/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/how_a_control_ends_or_holds_the_background_commit_helper/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_protocol_lines_and_the_sentence_of_each_failure/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_socket_paths_and_unit_names_of_one_service_instance/`.
- `src/merging_without_touching_your_files/the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes/, src/pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/, src/pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/, src/relaying_what_git_writes_while_a_typed_command_runs/the_scope_of_each_update_of_one_typed_push/, src/rules_about_what_a_command_may_do/rules_about_what_a_commit_may_contain/, src/running_the_real_git_program/clearing_leftover_reference_locks/, src/running_the_real_git_program/running_a_push_and_stopping_it_when_it_stalls/, src/starting_our_own_push_and_clearing_the_locks_before_it/, src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/, src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/`,
  `src/the_commit_command/running_the_typed_push_upload_on_the_persons_own_terminal/, src/uploading_large_files/deciding_when_a_push_uploads_and_reading_a_host_key_refusal/, src/uploading_large_files/reading_the_configuration_a_push_carries/, src/uploading_large_files/reading_what_a_push_would_upload/, src/uploading_large_files/running_the_large_file_upload_before_a_push/, src/waits_logs_names_and_checksums_used_everywhere/lines_about_worktrees_and_large_files/`,
  `src/combining_two_versions_of_the_same_file/merging_text_by_line_and_by_word/, src/combining_two_versions_of_the_same_file/rerunning_a_merge_word_by_word/, src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/, src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/, src/merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/, src/merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/, src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/, src/running_the_real_git_program/the_merge_command_line_its_values_and_the_record_of_a_persons_work/, src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/`,
  `src/reading_what_git_saved_on_disk/reading_branches_tags_and_markers/, src/saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/, src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/reading_the_limits_of_the_saved_copies/, src/understanding_the_git_command_you_typed/what_each_git_command_accepts/, src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/`:
  pushes and their waits,
  Git LFS,
  merges with the corpus in `src/merge/word_merge_corpus/`,
  and conflict state around commits and checkouts.
  A push the remote refused as stale is reconciled by one awaited loop
  (`src/merging_without_touching_your_files/the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes/auto_push_reconcile_awaiting.rs`),
  whose plan and words are read once
  (`src/pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/auto_push_reconcile_plan.rs`);
  a command outside the runtime reaches that loop through `src/merging_without_touching_your_files/the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes/auto_push_reconcile.rs`,
  which carries the merge push of a person's explicit `git push` on a plain thread of its own.
- `src/converting_the_main_checkout/, src/extra_working_folders_for_one_project/converting_a_linked_worktree/, src/extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/, src/extra_working_folders_for_one_project/making_a_worktree_quickly/, src/extra_working_folders_for_one_project/naming_a_copy_made_ahead_and_asking_the_service_for_one/, src/extra_working_folders_for_one_project/planning_a_worktree_add_and_what_git_made/, src/extra_working_folders_for_one_project/reading_and_parsing_one_attributes_file/, src/extra_working_folders_for_one_project/reading_attribute_files_and_proving_removal_cleanliness/, src/extra_working_folders_for_one_project/reading_the_ignored_files_and_stage_containers_standing_in_the_tree/, src/extra_working_folders_for_one_project/removing_a_linked_worktree/, src/extra_working_folders_for_one_project/taking_a_copy_the_service_made_ahead_and_making_one/, src/extra_working_folders_for_one_project/the_pool_of_copies_made_ahead_and_handing_the_stale_ones_over/, src/extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/, src/linux_file_and_disk_calls/file_operations_that_never_follow_a_link/, src/linux_file_and_disk_calls/reading_where_a_worktree_and_its_registration_point/, src/linux_file_and_disk_calls/the_names_a_trash_shares_and_the_manifest_it_records/, src/running_the_real_git_program/deciding_whether_one_worktree_is_clean_enough_to_copy_from/, src/running_the_real_git_program/the_repository_locations_and_worktree_command_plans_of_one_command/, src/saving_copies_of_what_a_command_would_throw_away/the_facts_one_worktree_removal_audit_line_carries/, src/the_background_commit_helper/ending_the_service_of_a_worktree_a_removal_took_away/, src/the_parts_that_run_as_root_and_the_scans_they_make/checking_the_origin_mark_and_where_a_process_stands/, src/waits_logs_names_and_checksums_used_everywhere/lines_about_worktrees_and_large_files/, src/waits_logs_names_and_checksums_used_everywhere/recording_where_worktree_add_spent_its_time/, src/waits_logs_names_and_checksums_used_everywhere/waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/`,
  `src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/, src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/, src/extra_working_folders_for_one_project/reading_attribute_files_and_proving_removal_cleanliness/, src/extra_working_folders_for_one_project/reading_the_ignored_files_and_stage_containers_standing_in_the_tree/, src/running_the_real_git_program/what_one_ignored_file_copy_is_handed_and_answers/, src/the_background_commit_helper/running_one_command_and_cleaning_up_the_worktree_it_made/, src/waits_logs_names_and_checksums_used_everywhere/the_failure_and_the_item_names_of_ignored_file_copies/, src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/`,
  `src/converting_the_main_checkout/, src/extra_working_folders_for_one_project/walking_one_directory_of_a_copy_pass/, src/linux_file_and_disk_calls/fast_copies_and_swaps_on_linux/, src/linux_file_and_disk_calls/file_operations_that_never_follow_a_link/, src/linux_file_and_disk_calls/the_failure_of_one_linux_filesystem_call/, src/linux_file_and_disk_calls/which_disk_a_folder_is_on/, src/reading_what_git_saved_on_disk/reading_and_writing_the_index_file_of_git/, src/waits_logs_names_and_checksums_used_everywhere/sha_1_and_sha_256_of_bytes/`,
  `src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/`,
  `src/extra_working_folders_for_one_project/running_the_doctor_command_and_deciding_its_exit_status/, src/the_doctor_report_of_your_setup/checking_that_your_setup_works/, src/waits_logs_names_and_checksums_used_everywhere/reading_the_pathnames_git_prints_and_the_hook_paths_it_configures/, src/your_settings_for_this_wrapper/hooks_a_repository_configures/`:
  worktree commands,
  the ignored-state copy,
  btrfs subvolumes and the filesystem primitives under them,
  package-manager repair,
  and the `doctor` report.
- `src/names_kept_from_the_earlier_release/the_provider_that_asks_real_git_for_a_repository_fact/, src/reading_what_a_commit_would_save/the_facts_a_policy_asks_and_the_work_a_command_would_throw_away/, src/reading_what_git_saved_on_disk/asking_the_real_git_which_settings_files_it_reads/, src/reading_what_git_saved_on_disk/finding_the_git_folders/, src/reading_what_git_saved_on_disk/reading_branches_tags_and_markers/, src/reading_what_git_saved_on_disk/reading_git_settings_from_files/, src/reading_what_git_saved_on_disk/reading_saved_commits_and_files/, src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/, src/rules_about_what_a_command_may_do/turning_a_read_layout_into_the_shapes_callers_hold/, src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/, src/running_the_real_git_program/answering_questions_without_starting_git/, src/running_the_real_git_program/asking_git_which_worktree_is_the_main_checkout/, src/running_the_real_git_program/building_the_layout_from_the_places_git_answered/, src/running_the_real_git_program/deciding_without_git_whether_a_marker_name_may_exist/, src/running_the_real_git_program/the_decisions_records_and_answer_of_one_git_step/, src/running_the_real_git_program/the_repository_locations_and_worktree_command_plans_of_one_command/, src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/, src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/turning_the_text_of_a_git_settings_file_into_entries/`,
  `src/reading_what_git_saved_on_disk/reading_and_writing_the_index_file_of_git/, src/reading_what_git_saved_on_disk/settings_that_decide_how_the_index_is_read/, src/reading_what_git_saved_on_disk/writing_the_whole_index_file_as_git_writes_it/, src/the_background_commit_helper/landing_commits/`,
  `src/converting_the_main_checkout/, src/extra_working_folders_for_one_project/clearing_the_locks_before_a_fetch_or_push_goes_to_git/, src/running_the_real_git_program/clearing_leftover_reference_locks/, src/running_the_real_git_program/running_a_git_command_reading_its_answers_and_naming_git_processes/, src/starting_our_own_push_and_clearing_the_locks_before_it/, src/waiting_your_turn_to_change_git_files/clearing_the_locks_left_by_processes_that_have_ended/, src/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/, src/waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/, src/waiting_your_turn_to_change_git_files/looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go/, src/waiting_your_turn_to_change_git_files/which_commands_write_the_index_and_what_came_of_a_wait/, src/waits_logs_names_and_checksums_used_everywhere/the_proof_that_says_which_process_holds_a_lock/, src/waits_logs_names_and_checksums_used_everywhere/the_record_limits_and_printed_words_of_a_judged_lock/, src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/`,
  `src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/, src/waits_logs_names_and_checksums_used_everywhere/who_owns_a_transaction_folder/`,
  `src/names_kept_from_the_earlier_release/moving_kept_files_to_the_new_names/, src/running_the_real_git_program/running_a_git_command_reading_its_answers_and_naming_git_processes/, src/running_the_real_git_program/what_a_finished_command_hands_back_and_what_a_forward_carries/, src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/, src/the_parts_that_run_as_root_and_the_scans_they_make/the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam/, src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/reading_the_git_directory_a_pointer_file_names/, src/understanding_the_git_command_you_typed/the_control_words_policy_names_and_process_start_directory/, src/waits_logs_names_and_checksums_used_everywhere/adding_the_lines_of_an_earlier_log_to_the_current_log/, src/waits_logs_names_and_checksums_used_everywhere/answering_the_byte_questions_a_scan_of_git_output_asks/, src/waits_logs_names_and_checksums_used_everywhere/every_name_this_program_answers_to_and_keeps_on_disk/, src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/, src/waits_logs_names_and_checksums_used_everywhere/keeping_a_line_the_wrapper_printed_in_the_journal/, src/waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/, src/waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/, src/waits_logs_names_and_checksums_used_everywhere/recording_the_write_the_program_is_stuck_in/, src/waits_logs_names_and_checksums_used_everywhere/waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/, src/waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript/, src/waits_logs_names_and_checksums_used_everywhere/the_fields_of_a_record_with_a_path_as_hexadecimal_bytes/, src/waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/, src/waits_logs_names_and_checksums_used_everywhere/what_a_commondir_file_says_and_a_ref_name_as_git_printed_it/, src/waits_logs_names_and_checksums_used_everywhere/which_release_is_newer_and_whether_a_writer_holds_a_file_open/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/, src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/`:
  reads without a Git process,
  the index file,
  locks and claims,
  facts about processes,
  and shared building blocks that depend on no subsystem.
- `src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/, src/extra_working_folders_for_one_project/reading_attribute_files_and_proving_removal_cleanliness/, src/making_and_mounting_a_worktree_clone/reading_the_datasets_zfs_mounts/, src/making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/, src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/, src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/, src/the_background_commit_helper/the_unit_files_an_earlier_release_left/, src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/, src/the_real_git_and_the_stand_ins_a_control_starts/, src/waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/, src/waits_logs_names_and_checksums_used_everywhere/sending_log_entries_to_the_system_journal/, src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/, src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/`:
  test-only fixtures shared by many unit tests,
  never part of the release executable.
- `src/checking_the_source_tree_against_the_rules/`:
  the controls that read the crate's own source text.
- `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/`:
  the consumer-level controls that start the built executable;
  `binary_tests.rs` is the `native_binary` test root.
- At the top:
  `lib.rs`,
  `main.rs` (`monochromatic-git-policy-cli`,
  installed as `git`;
  with the words `monochromatic-git-policy-cli service run` first it is the commit service,
  `src/what_happens_when_you_type_a_command/running_the_background_commit_service_and_the_work_after_each_commit/service_main.rs`).

#### Where new files go

- A new module goes in the folder of the subsystem it belongs to.
  Declare it in that folder's `mod.rs` with a documented line,
  never in `lib.rs`.
- Its sidecar test file `<module>_tests.rs` sits beside it and is declared in the module with `#[path]`.
  Test support used by one subsystem stays in that folder under `#[cfg(test)]`;
  support used by many goes in `src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/, src/extra_working_folders_for_one_project/reading_attribute_files_and_proving_removal_cleanliness/, src/making_and_mounting_a_worktree_clone/reading_the_datasets_zfs_mounts/, src/making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/, src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/, src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/, src/the_background_commit_helper/the_unit_files_an_earlier_release_left/, src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/, src/the_real_git_and_the_stand_ins_a_control_starts/, src/waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/, src/waits_logs_names_and_checksums_used_everywhere/sending_log_entries_to_the_system_journal/, src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/, src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/, src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/`.
- A data file that `include_str!` reads sits in a subfolder beside the module that reads it,
  and its path is added to the `include` list in `Cargo.toml` when the published crate needs it.
- A new subsystem is a new folder with a `mod.rs`,
  a `pub mod` and `pub use` pair in `lib.rs`,
  and a line in the list above.
  Its name must differ from every module name,
  singular where it reads naturally.
- Do not put a module in `lib.rs` or beside it;
  the folders exist so the top level stays short.
- The source scans (`src/checking_the_source_tree_against_the_rules/`) follow `mod` declarations from the `Cargo.toml` targets,
  so a file that no declaration reaches fails them.
- A change that adds,
  moves or links anything under `src/` runs the whole `checking_the_source_tree_against_the_rules` set
  (`cargo nextest run --lib -E 'test(source_guard)'` in the gate container),
  not only the tests of the modules it touched:
  the scans read the whole tree and refuse what they cannot prove they read,
  a symbolic link among them.
  A run filtered to the touched modules once passed while a new folder's links failed 13 of these scans,
  which the whole gate would have shown.
- Paths in tooling name the folder,
  for example `src/understanding_the_git_command_you_typed/what_each_git_command_accepts/command_add.rs`.
  A mutation scope may name subfolders (`--file src/understanding_the_git_command_you_typed/what_each_git_command_accepts/command_add.rs`);
  pass 1 of a two-pass campaign selects tests by top-level folder,
  so its first pass covers more tests than it did when every module was a top-level entry.
- Records under `doc/` that predate this layout name the old flat paths.
  `git log --follow -- <new path>` finds a file's history across the move.

#### What the move did not prove

Test discovery was not compared across the move:
the tree holds the folders and the counts of the rescan of 2026-11-26
(`doc/planning/cli-git-source-layout-target-tree.md`,
section `Rescan of main after the reformat (2026-11-26)`),
and no run has compared a `cargo nextest list` of the flat tree at `a2105f0ab1`,
the reviewed commit issue 6261 names,
with one taken since.

#### The `native` directory layer

The sources sit under `src/` although the TypeScript implementation that the name told apart from is gone.
This is a layout decision,
picked by the coordinator's agent,
veto open.
Removing the layer needs no binary rename and no behaviour change,
because the targets are named in `Cargo.toml`.

- Keep `src/` for now and drop it in a follow-up.
  - Pros:
    no second mass rename while other branches still edit these files;
    nothing else changes paths.
    The shared mutation scope rules (`nativeSourcePrefix`) and their golden scenarios keep their prefix.
  - Cons:
    the redundant segment stays in every path until the follow-up.
- Move to `src/` now (`src/lib.rs`,
  `src/main.rs`,
  and the folders).
  - Pros:
    the conventional Cargo layout and shorter paths,
    in one step with the folder move.
  - Cons:
    a second rename of every file under review in other branches,
    a change of the prefix in the mutation package
    and its golden scenarios,
    and hundreds of path mentions in other packages and documents.
- Move to `src/` with the executables in `src/bin/`.
  - Pros:
    Cargo finds the executables without `[[bin]]` paths.
  - Cons:
    everything the previous option costs,
    plus the executable entry points move away from `lib.rs`.

Ranking:
keep and drop later > move to `src/` now > `src/` with `src/bin/`,
because the first avoids a second rename
while branches are in flight and loses only a path segment,
the second reaches the same layout as the third at a smaller cost,
and the third only adds moves that nothing requires.

## The branches the wrapper effort kept

The finished work branches of 2026-11-04 to 2026-11-12 that `main` does not hold
are kept on `origin` as records of the work they did,
and none of them is to be merged:
21 of them,
between 16,634 and 18,293 commits behind `main` on 2026-12-02,
each conflicting with `main` in a dry merge,
and where a topic did land it landed through an integration pass,
not through these tips.

## License

`LGPL-3.0-or-later`.
The license texts are in `LICENSES/`.

[chromapm]: ../../chromapm/cli/README.md
[repository]: https://github.com/Aquaticat/Monochromatic
[askpass-dialog]: ../../../doc/troubleshooting/git-askpass-dialog-despite-terminal-prompt-off.md

## The commit service

A scoped commit (`git commit -m <message> -- <paths>`,
with the message,
identity,
sign-off,
trailer,
empty-commit,
reused-message,
fixup and `-a` options listed in `doc/planning/cli-git-resident-service.md`) is landed by a resident commit
service instead of by the wrapper itself.
The service is a mode of the same executable,
`monochromatic-git-policy-cli monochromatic-git-policy-cli service run`
(options `--journal`,
`--git`,
`--instance` and,
for a development run,
`--path` or `--abstract`),
that the wrapper starts on demand.
Running that service command by hand with neither an inherited socket nor an address starts nothing.
The release archive holds that one executable,
which is the only `[[bin]]` the crate declares.

What the service has to do after a command returns is a record in the worktree's Git directory,
and a command that writes one wakes the service with one line over its socket.
A service that keeps running does not wait for that line:
it reads the notes in its journal every five seconds (`LOOK_AGAIN_AFTER` in
`src/pushing_after_a_commit_and_pushing_by_hand/keeping_the_git_directories_the_service_was_woken_for/service_claim_watch.rs`)
and lists the records waiting in each repository the notes name,
so a client killed between a record and its wake,
a wake lost on a socket that was full,
and a wake that was never sent cost the record at most those five seconds and never a commit.
The look reads nothing finished,
so a repository whose records were all settled costs one listing of an empty directory,
and it is not work:
a service with nothing to do still ends at its idle bound
(`IDLE_EXIT`).
A service the manager starts also writes the Git directory of its own worktree into those notes,
so the records a command left for it are found even when no landing of that process wrote one.
A repository that no note of the journal names and no wake ever reached is the one case a running service cannot find,
and its record waits for the next wake that names it or for a service that starts and reads the notes again.

The slow work is split across two lanes that run beside each other.
The prewarm lane claims only `prewarm` records,
and the other slow lane claims `maintenance`,
`relink`,
`subvolume delete`,
`trash`,
`snapshot ahead`,
`review` and `landed sweep`;
together those lists are the slow kinds,
which a control checks,
and pushes run on the round that answers a wake.
One turn per worktree orders the filling with the relink of that worktree,
its trash emptying,
its snapshot ahead,
a landed sweep's look at or removal of it,
and its subvolume delete,
while different worktrees run beside each other.
A filling whose worktree has a relink record pending,
claimed or being recovered stays pending without spending a try;
a relink claim whose holder process is gone is taken back at once,
so the filling does not wait for a dead process's lease.
A filling waits until its relink is done or given up;
a failed relink is in `failed`,
none of `pending`,
`claimed` or `recovering`.
A landed sweep's record names the main checkout,
so the sweep takes the candidate worktree's turn before it reads that worktree's creation record or removes it.
A review reads only the landed commit's objects and writes the repository's one log in the common Git directory,
so it touches no worktree and needs no worktree turn.
The turn map removes an entry when the last holder or waiter lets it go.

The repository is the one the command line names.
`-C` moves the wrapper,
and `--git-dir`,
`--work-tree` and `--bare` (or the `GIT_DIR` and `GIT_WORK_TREE` variables) select the repository,
read from the directory the `-C` chain reaches,
as Git reads them.
A commit whose Git directory sits beside its work tree,
or one an environment variable names,
lands in that repository,
and the one the shell happens to be in gains no object and no commit.
The wrapper's own Git starts run in the directory the `-C` chain reached,
so they receive the caller's other global options without that `-C`.

A service that is ended by a signal ends the Git processes it waits on (pushes,
queries,
the import of a commit's objects),
except the Git that moves a branch:
that write is not signalled,
and the shutdown waits for it for at most the stop bound
(`SETTLE_CEILING` in `package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_of_the_service_noticed_by_its_children.rs`),
so a slow branch write finishes and the commit lands.
A branch write that outlives the bound is cut by the stop's own bound,
the branch stays where it was,
the commit stays on its scratch branch `refs/worktree/cli-git-service/<seq>` when the landing made one,
but on no ref at all when only Git could build it,
which asks for a hook,
an editor,
a signature or an unusual head,
and the batch's open intent is what recovery reads.
The next commit in that worktree settles the intent before it lands:
it keeps the commit on `refs/cli-git/kept/<seq>`,
the ref this wrapper names for work it did not land,
and removes the intent,
so `git for-each-ref refs/cli-git/kept/` shows the commit from then on.
Until such a commit comes,
the commit is on the scratch branch alone,
or on no ref at all when the landing made none,
and the client that saw the stop is told only that the service stopped before it could confirm the commit.
`git monochromatic-git-policy-cli service stop` is the word that ends this worktree's service,
and it waits the same bound before it ends a service that does not leave.
The stop,
the replacement of a service and the removal sweep end only a process whose note names this boot
(since `f6ab443d08`,
2026-12-06):
a note of another boot ends no process,
and neither does a note an earlier release wrote,
which names no boot,
so the note alone gives the wrapper no right to signal that process.
An answering service can still accept a retirement request on its own socket.
Commits queue in arrival order,
a batch of whatever is queued lands with one durable write,
and a commit that waits says how many commits go first.
There is nothing to install and no setting.

**The service never starts at system startup or at login** (owner,
2026-11-07:
"Were you implying our wrapper or something in it auto starts itself on system startup or user login?
It should never do that!
Follow Bazel.";
then:
"Systemd units are fine.").
It is started by the first command that needs it,
and exits after three idle hours,
like Bazel's server.
No unit file is written and nothing is enabled,
so `systemctl --user enable` has nothing to link:
the service's files are its address and its note under `$XDG_RUNTIME_DIR/monochromatic-git-policy-cli/`,
and the record of the real Git it runs.
A commit asks the manager for one thing,
and only where this session has a manager of its own:
a transient scope for the server,
so it is neither killed with the command that started it nor charged to it.
The scope is a transient unit,
which the manager releases when nothing runs in it,
and no reload is ever asked for:
a reload holds the manager's own event loop for as long as it reads every unit,
and on 2026-11-12 one of those,
139,770 ms long,
ended a desktop session (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
Guard tests keep it so:
`src/checking_the_source_tree_against_the_rules/no_start_at_login_tests.rs`.
A manager that is absent,
slow,
refusing or in error leaves the plain start exactly as it was and costs the commit nothing.
A service that never greets ends the wait at the whole start ceiling,
and a commit that ends there names the journal command.

- The first command that needs the service starts it,
  and every later one finds the same service or starts a fresh one:
  a command that finds nothing answering at the worktree's address binds it and starts the server
  (`src/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_server_start_by_the_wrapper.rs`),
  which writes the note that names its process and its birth identity.
  Two commands of one worktree never both start one:
  the address admits one binder,
  and the starter's marker,
  published with one `link`,
  names its owner by process birth identity,
  so a marker a killed command left is recognised as nobody's and taken over.
  After an upgrade the client reads the release in the greeting before sending any work.
  When the serving release is older,
  the client asks it to retire.
  Once the address is free the same command starts its replacement with the same marker.
  The commit goes to the replacement once.
  A lost answer to an already submitted commit never authorizes this start.
  There is also a separate repair for installations that used persistent service units.
  In that repair the earlier release's own files go,
  its socket unit is stopped through the manager,
  and a service that is landing a batch when that repair asks it to retire is left running and the commit goes on
  through it.
  Nothing of this writes a unit file,
  compares a unit text,
  or asks the manager to read its units again.
- The single service of the releases before one service per worktree is stopped before the first start,
  wherever its unit files are (including `~/.config/systemd/user`);
  the commit waits for it to be inactive,
  and fails naming it when it will not stop.
  Limit:
  going back to one of those releases starts its single service beside this worktree's service
  until that service's idle hours pass;
  end this worktree's service with `git monochromatic-git-policy-cli service stop` before committing
  with the older release (`doc/planning/cli-git-resident-service.md`,
  "Limit:
  a downgrade").
- A failed backup push of a linked worktree,
  and a push the service had not run yet,
  survive `git worktree remove` and `git worktree prune`:
  the wrapper copies them first,
  and the next command in any worktree shows them once.
  The copy is kept while the command that took it may still be removing,
  and until the worktree's checkout is seen intact (Git refused) or its Git directory is gone (Git removed it);
  a record that cannot be copied or kept is printed on standard error,
  and what could be copied stays.
  Limit:
  a worktree that Git's own `gc` prunes is not seen by the wrapper,
  so its records are lost with it.
- The service keeps a finished batch's record while a client of it may still send its request again,
  and keeps the newest 1024 records whatever their age;
  a record is removed only when it is both older than `A_FINISHED_RECORD_IS_READ` and beyond that count,
  and the removal runs when a service starts.
  A client's whole life is `ANSWER_CEILING` plus `SHORT_EXTRA_WAIT` plus `WITHDRAW_CEILING` plus
  `LOOKING_FOR_A_LANDED_COMMIT`,
  which is 30 minutes 17 seconds,
  so a request sent again inside that time is answered as already landed
  however many other landings pushed its record past the count,
  and one sent again later is answered as already landed while fewer than 1024 batches have landed since it.
  Limit:
  a client that was stalled past that time is recognised only while the repository landed fewer than 1024
  batches in the meantime.
  Limit:
  a request replayed by a later command from a recording of an earlier one obeys no ceiling of this wrapper,
  so its record is the only thing that keeps it from landing twice,
  and that record is kept only by the two conditions above.
  Limit:
  a service that keeps landing keeps every record it writes until its next start,
  so its journal grows by the batches it lands while it runs,
  and the first commits after that start wait for it to read every record it kept.
  Limit:
  two services of one worktree at the same time each remember what landed before they started,
  so a request one of them landed and a client sends again to the other is landed twice;
  one service per worktree is what keeps that from happening.
  Limit:
  a service of an earlier release,
  started on the same journal,
  removes the oldest records by count alone,
  so a change of release may drop a record this release would keep.
- The service exits after three hours with nothing to do (Bazel's server has the same default);
  the next commit starts it again.
  A service on its way out does not wait for the syncs of the records of the landings it already answered:
  those writes are in the page cache,
  they reach the disk with the operating system's write-back,
  and a power cut loses them as it loses any write the page cache held,
  so the next commit in the worktree lands again.
  A batch of those syncs waits on the whole volume's dirty data,
  which on a disk other sessions write to is not this landing's work,
  so a service asked to retire leaves at once instead of making the client that asked it wait.
  A service started from another release of the wrapper is asked to finish its batch and exit,
  and the next commit reaches the current one;
  if it does not exit,
  the commit says so and names `git monochromatic-git-policy-cli service stop`.
- `git monochromatic-git-policy-cli service stop` ends the service of this worktree,
  and nothing of another worktree's,
  and it reads no service manager and no session bus.
  It asks the service to finish what it holds and leave;
  one that is there and answers nothing,
  or one that does not leave within the stop bound,
  is ended through the note that names its process and its birth identity,
  so a number the kernel may have given to another program is never signalled.
  It says what became of the service:
  the address,
  the note,
  and whether the batch it held waits in the journal for the next commit.
  The next commit starts a fresh service at the same address,
  and recovers that batch before it lands.
  A service listening at an abstract address can answer the request and leave normally.
  That address has no path for a process note to sit beside.
  If the service fails to answer or stays after the request,
  the command has no note to prove which process to signal and leaves it running.
  `git monochromatic-git-policy-cli service status` still says whether that service answers.
  An abstract address is used when the runtime directory leaves no room for a socket path.
  This can happen in a [test repository under a long path](doc/why-git-test-services-held-merged-zfs-worktrees-2026-12-20.md).
- `git monochromatic-git-policy-cli service status` says whether the service of this worktree answers,
  and names its address;
  it is a diagnostic only.
  It waits `HAND_OVER_GREETING_WAIT` (2 seconds) for that service's greeting,
  so a service that is running and has stopped inside itself reads as one that took the connection and said nothing,
  and not as one that answers.
- When the service cannot be set up (no session bus,
  no user service manager,
  or a program the manager starts that cannot load under the limit on open files it is given),
  the commit stops with a plain message that says what to do,
  and changes nothing:
  the service is the only way a commit lands,
  so there is no other path.
  Every command line the service does not build from the command line itself (amend with an editor,
  an editor,
  signing,
  templates,
  a repository whose configuration sets a template,
  a clean-up mode,
  signing or trailers) is built by real Git in a scratch repository and landed by the service as Git made it.
- The backup push and the automatic upkeep of a commit the service landed run in the service after the command returned.
  A push that fails does not fail the commit;
  the next commit through the service prints a notice once.
  The notice waits for a command whose standard error a reader can read:
  a call whose standard error is the null device shows none and takes none,
  as a prompt's own `git status --short --branch 2>/dev/null` does,
  so the record is still there for your next command.
  The service pushes with the environment of the command that started it,
  so a variable only your terminal has (an ssh agent address) must be set for the command that starts the service:
  end this worktree's service with `git monochromatic-git-policy-cli service stop`,
  set the variable,
  and the next commit starts a service that has it.
- Where a worktree holds the tracked file `doc/audit/standards-review-gate-shadow.md`,
  the service also runs a standards review of each commit it landed,
  after the command returned,
  and appends one entry to the repository's review log,
  `<common Git directory>/monochromatic-git-policy-cli/standards-review-shadow.md`.
  The review decides nothing about publication:
  a commit is pushed as soon as its post-commit gate allows the push,
  whatever the review later says,
  and a review item that waits behind other work of the service holds no push back.
  A commit's review runs before the steps that free space,
  which can take many minutes,
  so it ends within the review's own time limit rather than behind a trash of a removed worktree.
  That log is untracked and inside the Git directory,
  so no checkout shows it as a change;
  there is one per repository,
  shared by every worktree's service,
  and the service creates it
  when missing.
  A linked worktree's entries go there too,
  never into that worktree's own Git directory (`.git/worktrees/<name>`),
  which Git removes with the worktree.
  Each entry is written in one append,
  so entries of concurrent instances never interleave,
  and no lock is taken.
  The tracked file only switches the review on and is never written by the service.
  The live log moves aside to the next free generation at one mebibyte like every other log of the wrapper,
  and its generations are kept up to 32 MiB together.
  A commit's receipt line is looked for in the log and in every generation of it,
  so an entry that rotated away is still an entry and its commit is never reviewed twice.
  `SHADOW_REVIEW_LOG` points it at another file;
  the runbook is `doc/runbook/standards-review-gate.md`.

### An add that is still running

A `git worktree add` that is still running after five seconds prints one line on standard error naming the step it is
in,
in your words and not the timing record's,
and prints it again every fifteen seconds while it stays in one step.
The line is advisory:
nothing waits for it,
nothing ends the add at it,
and a fast add prints none of it.
On a loaded machine an add of this repository took half a minute with nothing said before this line existed,
which cannot be told from a hang;
the add's own steps and their times are in the timing log under "Splitting a slow worktree add".
`CLI_GIT_ADD_NOTICE_SECONDS` sets how long it waits before the first line,
and a setting that is missing,
is not a number or is zero leaves the shipped five seconds.
An add also no longer waits for the disk to commit its own bookkeeping:
the stage claim,
the add's record of its destination and the binding written into that record are each published whole by one rename and
flushed by nobody,
because a kill keeps them in the page cache and a flush there is a commit of the whole filesystem that waited 11 seconds
behind other writers on a loaded machine.

### Splitting a slow worktree add

The wrapper appends one JSON line per `git worktree add` it serves to `<common Git directory>/monochromatic-git-policy-cli-worktree-add-timing.jsonl`,
in one append with no flush to disk,
beside the commit timing file.
`steps` gives each step's milliseconds and calls (steps do not overlap,
and `otherMs` is the rest of `totalMs`),
`work` gives the time spent on worker threads by name (the Cargo workspaces,
the tools' repairs and the source checks run side by side,
so a name's sum can exceed the step that waited for it),
and `notes.route` names the rung that served the add.
Every add also records `notes.cloneMade` (`yes` or `no`) and `notes.typedFrom` (`main checkout` or `linked worktree`,
with no path);
when `notes.cloneMade` is `no`,
`notes.whyNoClone` states why,
including a ZFS route decline that handed the add to the ordinary route.

For a managed ZFS add,
look for `notes.route` equal to `zfs`.
The record starts once the wrapper recognizes a managed candidate.
It includes the source checks,
registration,
snapshot,
clone,
mount,
file and index preparation and the final handoff to the repair service.
A refused add keeps the exit status of the failed step.
When the ZFS route hands the command back to the ordinary checkout,
only the ordinary route writes a line.
A quiet add still records its time.
For a slow clone,
read the [file preparation steps](SPEC.md#timing-logs) alongside `zfsFill`.
Each duration excludes the time already charged to a nested step.
Git `0.6.1-alpha.101` is the first published version with these ZFS timings.
For a slow `zfsLeaveOuts` step,
read `notes.leaveOutWalkMs` and `notes.leaveOutMoveMs`:
the first is the time listing the snapshot's folders,
several at once,
and the second the time moving what the walk found into the trash.
`notes.leaveOutFoldersListed`,
`notes.leaveOutEntriesListed` and `notes.leaveOutEntryLookups` count the walk's work.
Also compare `notes.copiedWorktrees` with `notes.copyScanWorkers`.
The first counts the copies of registered worktrees in the snapshot.
The second limits how many the wrapper can inspect together.
The wrapper moves them in order.
The [workstation measurements](doc/where-a-zfs-worktree-add-spends-its-time-2026-12-14.md) show how to separate that wait from the jobs that continue after Git returns.

```sh
# sh: the newest add of this repository, one line
tail --lines=1 -- "$(git rev-parse --path-format=absolute --git-common-dir)/monochromatic-git-policy-cli-worktree-add-timing.jsonl"
```

### Splitting a slow commit

Two logs exist without anyone having switched anything on,
and neither is ever shown at the terminal.
Together they split the time of a wrapped commit by phase.

The wrapper appends one JSON line per commit to `<common Git directory>/monochromatic-git-policy-cli-commit-timing.jsonl`,
beside `monochromatic-git-policy-cli-audit.jsonl`,
in one append with no flush to disk.
Every worktree of the repository writes to the one file,
and a worktree's `instance` field tells the lines apart.
The file moves aside to `monochromatic-git-policy-cli-commit-timing.jsonl.1` at one mebibyte,
then `.2`,
and on,
and the generations are kept up to 32 MiB together,
oldest removed first,
as every log of the wrapper.
At the rate measured on 2026-11-10 (1,143,526 bytes of 229 records in 5.4 hours) that is about six days of timing.
A failed write never changes the commit's result.
A commit that stops before it reaches the service,
because the machine has no way to start one,
writes no line.
Read the newest lines of the repository you committed in:

```sh
# sh: the five newest commits of this repository, one per line
tail --lines=5 -- "$(git rev-parse --path-format=absolute --git-common-dir)/monochromatic-git-policy-cli-commit-timing.jsonl"
```

The fields,
all durations in whole milliseconds taken from the monotonic clock:

- `startMillis` is the wall-clock start (milliseconds since the Unix epoch),
  and `time` is when the line was written,
  in the form of every other record of the wrapper.
  `requestId` is the identity of the commit's request,
  the same text as `request="<id>"` on the service's `answered` line and as the journal field `CLI_GIT_REQUEST_ID`,
  so the two records join on a key and not on a time;
  it is null for a commit that never made a request.
  `level` is `warn` for a command that `stopped` and `info` otherwise.
  `instance`,
  `gitDir`,
  `branch`,
  `release`,
  `pid`,
  `outcome` (`landed`,
  `ended` or `stopped`) and `exitCode` say which commit it was.
- `totalMs` is the whole command.
  It is the sum of `routeMs` (finding the worktree's route to a service,
  this commit's identity,
  the standard input a pathspec file is read from,
  and the client's settings,
  none of which a phase covered before),
  `prepareMs` (policies,
  hooks,
  the private index,
  the tree and the objects;
  `attempts` counts the preparations),
  `buildMs` (the message,
  the identities,
  the tree check,
  a commit Git builds,
  the hand-over of the scratch directory),
  `provisionMs` (checking and,
  after an upgrade,
  rewriting the socket-activation units),
  `submitMs` (sending the request and waiting for the answer),
  `afterLandingMs` (the summary and the files a policy corrected),
  `gateMs` (the post-commit gate),
  `handoffMs` (leaving the push and the upkeep for the service) and `otherMs`,
  which is whatever no phase covers.
- `indexBuilds` states how each build of the private commit index was made,
  in the order built:
  `kind` is `first` for the command's own preparation and `retry` for a rebuild after the branch moved,
  and `statDataKept` says whether that build started from a copy of the real index,
  so every entry its tree shares with the real index kept its cached stat data.
  An index whose only marks are intent-to-add entries is copied as well,
  so its build keeps the stat data too.
  A build from the base or the tree alone holds none,
  and the scratch `git commit` then hashes every file of the work tree
  (233,618,538 bytes of LFS content cleaned and 3.6 s,
  measured on 2026-11-07).
  The list is empty for a commit that built no index,
  so a reader never has to tell a missing field from a commit that stopped first.
- `submitMs` contains `reachMs`,
  the time to reach a service of this release.
  `connectTries`,
  `refusedConnects` and `startWaitMs` show the manager starting the service,
  `updateRounds` counts the retire requests sent to a service of another release,
  `releasesSeen` lists every release that greeted,
  in order,
  and `answeredByRelease` is the one that took the request.
- `submitMs` also contains `answerWaitMs`,
  the time from the request being written to the answer:
  the queue,
  another program's hold on the index and the landing itself.
  `positions` lists the queue positions the service reported,
  `waitingNotices` counts the notices the service sent it about its wait,
  another program's hold and the words of a write its own request is inside,
  whichever of them its wait had mattered enough to say,
  `lockHolderKind` says what the last of them said of that program
  (`proven-alive` for a process proven to hold the lock,
  `unproven` for an owner nobody could prove alive,
  null when there was none),
  `reconnects` counts connections that broke and `sends` counts requests written.
- `landing` states what the landing of this commit spent and held,
  which the service measures and the answer carries,
  and is `null` for a service of a release that sends no figures:
  `lockHoldMs` is how long the landing held the index lock,
  which is what the commits behind it queued on,
  `queuedBehind` is how many requests were still waiting for their answer when the landing finished,
  `readsMs` is the whole of the residual reads,
  `reads` names each of them
  (`config`,
  `branch`,
  `parents`,
  `changed`,
  `content`,
  `witness`,
  `conclusion`,
  `owed`,
  `follow`,
  and never more than `readsMs` together),
  and `syncs` is every file or directory sync the landing asked for,
  in the order it asked,
  each as `{"what": "built-index", "waited": true, "ms": 12}`,
  with `waited` false for one it handed to the background task and never waited for.
- `handoffMs` is one figure:
  leaving the work records and waking the service,
  which reaches the service a second time.
  It is not split into a reach and a wait.
- `scratchRemovalMs`,
  `removalsThatDidNotFinish` and `stderrMs` are the two costs measured wherever they fell,
  so a reading can say which of them a slow `otherMs` was:
  the time spent removing scratch trees,
  how many of those removals ended without finishing within their ceiling,
  and the time spent writing to standard error,
  which waits for whoever reads it.
  They were added for the reading in `doc/planning/cli-git-commit-latency-under-many-agents.md`.
- `prepareParts` splits the preparation by the stretch of work it was in,
  as `{"layout": {"ms": 12, "calls": 1, "childrenMs": 480}, ...}`:
  the seams are one line each in `src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_prepare.rs`,
  `ms` is the time that stretch spent without a Git child
  (the steps are listed apart in `steps`),
  `childrenMs` is the time of the Git steps that began inside it,
  clipped to its end,
  so a stretch a child dominated states that child's time rather than nothing,
  a name marked again by a retry is added together with `calls` saying how many stretches make the sum,
  and `preparePartsDropped` counts the stretches beyond the sixty-four the record lists.
  It is what lets a reading name the in-process work a slow `prepareMs` holds.
- `buildParts` is the same shape for the build phase:
  `{"branch": {"ms": 1, "calls": 1, "childrenMs": 0}, "shadow skeleton": {"ms": 3, "calls": 1, "childrenMs": 0}, ...}`,
  with a name for every stretch and the time of the Git children that began inside it.
  The shadow repository's creation is the one this was added for:
  it is in-process filesystem work,
  so `steps` never named it and a build of 63 444 ms whose longest step was 65 ms explained itself with no figure
  (`doc/planning/cli-git-commit-latency-under-many-agents.md` holds that reading under what the build phase waits on).
  Its names are `branch`,
  `message` (the identity and the message),
  `amend tree`,
  `fitting request`,
  `request`,
  `shadow` (what the shadow must carry),
  `shadow pool` (taking a finished shadow instead of making one),
  `shadow skeleton`,
  `shadow config`,
  `shadow links`,
  `shadow conclusion`,
  `shadow refs`,
  `client build` (the scratch `git commit`,
  whose own figure is in `steps`),
  `commit read back` and `amend fields`,
  and `buildPartsDropped` counts the stretches beyond the sixty-four the record lists.
  A build that stops inside itself still states its time,
  because the phase is closed where the command stops and in the record's own writer,
  so no build is ever reported as time that no phase covers.
  A build that took a finished shadow from the pool names `shadow pool` and no `shadow skeleton`,
  `shadow config` or `shadow links` stretch,
  which is how a reading tells the two routes apart
  (`SPEC.md`,
  "A shadow taken from the pool").
- `steps` lists every Git step the command started,
  in the order they began,
  each as `{"name": "git commit", "offsetMs": 18, "durationMs": 1004}`:
  the program and the subcommand (never a path,
  a message,
  an option value or the environment),
  when the step began after the command's start,
  and how long it ran,
  in whole milliseconds.
  It names the step that spent a slow phase,
  which `quietMs` cannot (that holds the longest quiet gap of a step,
  not its time).
  The commit Git builds in the scratch repository is `git commit`:
  it runs with the terminal attached and no watch,
  so signing with `commit.gpgsign` and an editor are inside its duration,
  and `ssh-keygen`,
  which Git starts,
  is not listed apart from it.
  The list holds at most 64 steps (`MAX_STEP_RUNS`:
  the most one commit starts is 3 landing attempts times 17 Git starts,
  measured with `strace` on 2026-11-07,
  rounded up to a power of two),
  and `stepsDropped` counts the steps that came after.
  `quietMs` and `longestQuietMs` stay as they were.
  The service's `answered` line ends with `steps="git rev-parse@3+4;..."` (`name@offset+duration`,
  the offset from the request's acceptance) and `steps_dropped=<count>`.

The landing's own figures are on the same line and in the record's `landing`:

- `landing_ms` is the whole landing,
  and its phases are `lock_wait_ms` (another program's hold on the index),
  `reads_ms`,
  `objects_ms`,
  `journal_ms`,
  `ref_ms` and `index_update_ms`.
- `reads_ms` is named one read at a time by `reads_config_ms`,
  `reads_branch_ms`,
  `reads_parents_ms`,
  `reads_changed_ms`,
  `reads_content_ms`,
  `reads_witness_ms`,
  `reads_conclusion_ms`,
  `reads_owed_ms` and `reads_follow_ms`,
  which are parts of it and never more than it together.
- `lock_hold_ms` is how long the landing held the index,
  and `queued_behind` is how many requests were still waiting for their answer when it finished,
  the batch's own taken out.
- `syncs_waited` and `syncs_queued` count the syncs the landing waited for and the ones it handed to the background,
  `sync_held_ms` is the time it spent waiting for its own,
  and `syncs="built-index=12;intent-file=queued;..."` names each one with its milliseconds or with `queued`.
  A background batch of a landing's records says in the journal how many it made and what they cost.

The service writes to its standard error,
which is one file of its own and a line in the account's journal on every start.
The file has no cap and nothing empties it while its instance's folder stands:
it is `<instance>.log` in the folder of the socket the service answers at,
so it sits beside the address `git monochromatic-git-policy-cli service status` prints.
The instance is unchanged:
without a line naming it,
it is 32 hexadecimal digits,
the 128-bit FNV-1a hash of the real path of the worktree's own Git directory
(`.git` in the main worktree,
`.git/worktrees/<name>` in a linked one):

```sh
# sh: the instance of the worktree you are in
node --input-type=module -e '
import { realpathSync } from "node:fs";
let hash = 0x6c62272e07bb014262b821756295c58dn;
for (const byte of Buffer.from(realpathSync(process.argv[1]))) { hash ^= BigInt(byte); hash = (hash * 0x0000000001000000000000000000013bn) & ((1n << 128n) - 1n); }
console.log(hash.toString(16).padStart(32, "0"));
' "$(git rev-parse --absolute-git-dir)"
```

The journal holds the service's lines under the identifier `monochromatic-git-policy-cli-service`,
which is not the `monochromatic-git-policy-cli` a wrapper command's own entries carry.
The reads below carry no `--user`,
as the failure the program prints declares them (`LOG_COMMAND`),
because journalctl's own words for that form are that it shows "all messages that the user can see".
Its note on `--user` is why a read a person copies does not carry it:
journalctl says `--user` "only works if persistent logging is enabled".
Read the journal around the commit's `startMillis`:

```sh
# sh: the service's lines one worktree wrote on 2026-11-01 between 22:52 and 22:54
journalctl --identifier=monochromatic-git-policy-cli-service --since="2026-11-01 22:52:00" --until="2026-11-01 22:54:00" CLI_GIT_INSTANCE=<instance>
```

Or find the service's entry for one commit by the `requestId` of its timing line:

```sh
# sh: the service's entry for one request, with its fields
journalctl --output=json-pretty CLI_GIT_REQUEST_ID=30cbb78e-677f-41ff-b059-87d9f49d3409
# sh: only what failed or did not go as intended
journalctl --identifier=monochromatic-git-policy-cli-service --priority=warning
```

Every line the service writes about a batch,
a landing,
a push or a held commit names the repository it is about,
as `in the repository at <worktree root>`,
beside the batch or the branch and before anything about the outcome.
One journal covers every worktree of the machine,
and one of them is a test's fixture,
so a line without a repository reads as one about the repository you are in.
A line about a commit a reference lock holds never says the commit was refused:
the commit is kept,
and the line says what moves it:
the branch,
when the lock is gone,
and what,
if anything,
you may do.
A line the landing writes when it is held says the branch has not moved yet,
because that landing had just read it;
a line a settlement writes from the locks alone says only that the move of the branch waits for them,
because it read nothing else
(see "A commit held behind a reference lock").

`systemctl --user list-units --all 'monochromatic-git-policy-cli@*.service'` lists the unit instances an earlier release left,
and nothing of this release is in it.

The service sends each line to the journal's native socket when its standard error is the journal
(the service manager's `JOURNAL_STREAM` names the very stream the process has as standard error).
A service this package's tests start is given neither half:
a standard error of its own,
no `JOURNAL_STREAM`,
and a journal socket name nothing listens at,
so no test's words reach the journal of the machine running it
(`doc/troubleshooting/git-policy-cli-test-services-write-into-the-user-journal.md`).
The journal then dates the line by the moment it was sent,
not by the moment it got round to reading it,
which on a loaded machine could be seconds later and out of order with the manager's own lines.
A line carries its priority (`err` for something the service needed and could not do,
`warning` for something that did not go as intended or a request that failed,
`info` for the rest) and fields to filter on:
`CLI_GIT_RELEASE`,
`CLI_GIT_INSTANCE`,
`CLI_GIT_AT_MS` (the time of the event),
and on some lines `CLI_GIT_REQUEST_ID`,
`CLI_GIT_BRANCH`,
`CLI_GIT_OUTCOME`,
`CLI_GIT_BATCH`,
`CLI_GIT_OID` and `CLI_GIT_REPOSITORY`.
A line about a push names the worktree whose push it is,
as `repository=<worktree root>` beside the branch,
or as `in the repository at <worktree root>` when it is prose,
because one journal covers every worktree of the machine and a branch name is the same in all of them.
When the journal is not listening or the machine's socket queue is full,
the line goes to standard error instead,
prefixed with its priority as `<n>` for the stream to read,
and a service run by hand writes plain lines to the terminal.
A value with a newline in it reaches the journal as written (the protocol's length-prefixed form);
the line on standard error is one line.
The write to standard error never waits for room:
a line the stream took only in part is finished before the next one starts,
and a line that finds no room is dropped and counted,
and the next entry that gets through says how many
(`CLI_GIT_LOG_DROPPED` on a native entry,
a warning line on the stream).
Every line ends with `at_ms=<milliseconds since the epoch>`,
the time of its event,
on both paths.
The userinfo of any URL in a line,
every path segment of 20 characters or more or carrying a percent encoding or another punctuation mark,
and every query and fragment value are replaced by `<credentials>`.

The lines,
each prefixed `monochromatic-git-policy-cli-service:` on standard error and identified as `monochromatic-git-policy-cli-service` in the journal:

- `started release="<release>" protocol=<n> pid=<pid> instance=<instance>` comes first on every start,
  then `ready`.
  An `instance=any` is a development run.
- `answered request="<id>" branch="<ref>" outcome=<word> ...` comes once per request answered.
  `outcome` is `landed`,
  `already` (a retry of a request that had landed),
  `retry-prepare`,
  `branch-moved` or `failed:<code>`.
  `batch`,
  `size` and `position` say which requests landed together,
  and `repository` names the worktree the batch landed in,
  because one journal covers every worktree of the machine.
  The phases,
  in order of time:
  `read_ms` (the client sending its line),
  `queued_ms` (waiting for the batch to start),
  `settle_ms` (finishing a batch a killed service left open),
  `landing_ms` and `answer_ms`;
  `total_ms` is the whole stay from the connection being accepted.
  `landing_ms` is the sum of `lock_wait_ms` (taking the index lock:
  flushing the marker to storage,
  `lock_stage_ms`,
  with `lock_stage_kind=pre` when the marker was made while the service was idle and `cold` when the commit made it,
  and waiting for a hold on the index,
  `lock_place_ms`,
  with `lock_holder="Process <pid>"`
  when the evidence names one,
  `lock_looks` for how many times the lock was found held,
  and `lock_found` and `lock_last` for what the first and the last look found:
  `service seq=.. pid=.. state=running|gone|unknown age_ms=..` for a lock with the service's marker,
  `foreign no-marker size=.. age_ms=..` for any other,
  with `open_by=[pid (comm)]` when a process has it open:
  the program's name,
  at most fifteen bytes,
  never its arguments or environment;
  the scan for them is made once,
  with the evidence for the waiting notice,
  and stops after a quarter of a second;
  the marker's birth identity,
  boot ID and PID namespace are not in the line),
  `reads_ms` (the branch reads and comparisons),
  `objects_ms`,
  `journal_ms`,
  `ref_ms`
  (moving the branch) and `index_update_ms` (removing the conclusion state,
  then building and installing the new index);
  records written before 2026-11-04 carry the same duration as `sync_ms`,
  which was never a disk sync;
  `lock_hold_ms` is how long the index lock was held,
  from its placement to its release (the branch move and the index build),
  and is no phase of that sum;
  `attempts` is more than one when the branch moved under the batch.
  Each figure is cut to whole milliseconds on its own,
  so a sum can fall short of its total by less than one per term.
  The line never holds the commit's message,
  its author or its address.
- `waited for the index lock batch=<n> repository=<worktree root> result=taken|refused lock_wait_ms=.. lock_stage_ms=.. ...` comes when the lock was
  found held or when flushing the marker or waiting took a second or more,
  at the moment the wait ends;
  it carries the same `lock_*` fields as the `answered` line,
  and stays when the landing fails afterwards.
  A slow commit with a long `lock_stage_ms` and no `lock_looks` lost its time to the disk and not to another program.
- `pushed branch="<ref>" oid=<oid> items=<n> outcome=done|retrying|failed|skipped|no-remote-at-the-address push_ms=<n>
  plan_ms=.. verified_ms=.. lfs_query_ms=.. pointer_scan_ms=.. lfs_upload_ms=.. git_push_ms=.. after_push_ms=..
  git_lfs=<word>` comes once for each push the service ran for a branch after commits
  (a failed push is a `warning` and carries Git's words,
  URL secrets masked,
  after a colon).
  Each try the retry plan makes writes one line with the same fields,
  starting `the push of "<ref>" in the repository at <worktree root>`,
  then which try it was and what comes next:
  `landed on try <n>`,
  `failed on try <n>, try <n+1> follows in <s> seconds`,
  `failed on try <n> and needs you`,
  `failed on try <n> and is not tried again`
  (the address holds no repository,
  or nothing keeps a plan),
  or `sent nothing on try <n> and is not tried again`.
  Where the record of a try that sent nothing,
  or of an address that holds no repository,
  could not be written,
  the line says `its plan stays for a later look`;
  after a `needs you` line whose record could not be written,
  the `push will be tried again` line follows.
  A try that did not land has the line at `warning`,
  except one that sent nothing,
  and a failure's cause follows the fields after a colon.
  The step fields add up to `push_ms`,
  short of it by less than a millisecond each because each is cut to whole milliseconds on its own,
  and a step that did not run is `0`:
  - `plan_ms`:
    reading the settings and deciding what to send;
  - `verified_ms`:
    reading the worktree's layout and asking whether the push can run from a directory that stays;
  - `lfs_query_ms`:
    looking for `git-lfs`,
    reading its settings and asking the destination for its branches;
  - `pointer_scan_ms`:
    the wrapper's own search for large-file pointers;
  - `lfs_upload_ms`:
    `git-lfs`,
    with the questions that fix its settings;
  - `git_push_ms`:
    `git push`;
  - `after_push_ms`:
    everything after a `git push` returned:
    the tracking reference,
    the fetch and merge of a reconcile,
    the pause before a repeat and the questions about a failure.

  A push that sends again (a reconcile,
  a held reference lock) adds its time to the same fields.
  `git_lfs` says whether `git-lfs` was started and why:
  `not_started`,
  `found_objects` (the wrapper's scan named objects to upload),
  or the reason the scan declined:
  `no_layout` (the worktree's layout was not read),
  `no_object_store`,
  `unreadable_refs`,
  `unreadable_tip` (a ref being pushed was not resolved from the files),
  `scan_out_of_time`,
  `scan_gave_up` (an object it could not read or decide,
  or more commits than it visits),
  `object_not_stored` (an object is not in the local LFS storage).
  When one push starts `git-lfs` more than once,
  the first declined scan's reason is kept.
- `the Cargo build directory of <worktree> ended: published=<n> kept=<n> failed=<n> entries=<n> bytes=<n> waited_ms=<n> worked_ms=<n> source_stale=<true|false>`
  is written when a decoded filling record with at least one workspace finishes,
  for every workspace it names.
  `published` counts workspaces whose cloned copy was renamed to their build directory;
  `kept` counts workspaces whose build directory already existed,
  so the build kept what it made;
  `failed` counts workspaces whose filling failed;
  `entries` and `bytes` count what the clone placed in its staging copy (directories,
  files and links for entries;
  regular-file bytes for bytes);
  `waited_ms` is the wall clock from the record's creation to the start of the filling loop;
  `worked_ms` is the monotonic time the filling loop spent over all its workspaces;
  and `source_stale` is true when any workspace's source build directory's top-level profile lock (`.cargo-build-lock` or `.cargo-lock`) is older than that workspace's `Cargo.lock`,
  `Cargo.toml` or profile directory.
  That stale sign reads only those few timestamps,
  so it misses member manifests,
  changes inside build scripts,
  `.cargo/config.toml`,
  toolchain or environment settings,
  profiles below a target triple,
  a source build directory with no top-level profile lock,
  and a content change that kept a file's time.
  A record whose payload does not decode,
  whose cargo program cannot be found,
  or that names no workspace settles as a failed or skipped item without this line.
  Read it with `journalctl --identifier=monochromatic-git-policy-cli-service` or in `<instance>.log` in the folder the instance's socket stands in,
  whose path `git monochromatic-git-policy-cli service status` prints.
- `automatic maintenance ran maintenance_ms=<n>` and `the review of <oid> is done review_ms=<n>`
  say the other work ran,
  and `settled the batch an earlier service left open in the repository at <worktree root> batch=<n> decision=finish|hold|drop` (a `warning`)
  comes for each batch a restart found open.
- `retire requested by a client; this service is release "<release>" and exits after its batch` comes once for each retire
  request the service reads,
  and a client sends one in every round while the old service is still there,
  so the number of these lines is at most `updateRounds` of the commit's line.
  The request carries no release,
  so the client's side is in its line:
  `releasesSeen`,
  `updateRounds`.
- `exiting reason=<idle|retire|error|signal-<n>> uptime_ms=<n>` comes last.
  `idle` is three hours with nothing to do,
  `retire` is a retire request,
  `error` is the service's queue closing,
  and `signal-15` is the manager stopping the unit.
  Uptime counts from the start of the process for a signal and from the start of serving for the others.
  A service killed by `SIGKILL` or the kernel's out-of-memory killer writes nothing,
  which is itself the evidence.

To split the slow commit of 2026-11-01 that showed `Updating the commit service...`,
read its line in `monochromatic-git-policy-cli-commit-timing.jsonl`:
a large `reachMs` with `updateRounds` above zero and two entries in `releasesSeen` is a service
of another release being replaced,
and the journal of the instance shows that service's `retire requested` and `exiting` lines and the new `started` line;
a service of another release that has not left after the client's wait for it is ended once,
with one line saying so,
and the commit goes on once the program this release installs answers;
a large `answerWaitMs` is the queue or a held index,
and the `answered` line of the request in the journal says which,
and which phase of the landing.

The design,
the measurements and the migration plan are in `doc/planning/cli-git-resident-service.md`.

## Owner answers of 2026-11-10

- Asked whether a forced `git checkout -f`,
  a forced `git switch -f` or a `git reset --hard` should refuse when it would replace an ignored file,
  the owner answered at 2026-11-10T07:24:16-05:00:
  "Yes forced checkouts and resets should refuse when they'd replace an ignored file."
  So those forms are rejected in a linked worktree
  while it holds an ignored file at a path the written tree tracks.
- Asked whether `add-explicit` should judge a pathspec by its spelling or by what it selects,
  the owner answered at 2026-11-10T08:04:14-05:00:
  "However spelled (Recommended)":
  "Any spelling that selects everything is refused,
  and the message says how many files it selected."
  Ordinary named paths skip the check.

## Moved from the old handover

From lines 49582 to 49588 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

The release's host gate (now `package/git-policy/cli.container-tests/src/bin/run_release_host_controls.rs`) refused the first `0.6.1-alpha.9` dispatch
on nine failing tests outside its three btrfs controls;
since `50161f7161` it refuses only when a required control fails,
is missing or did not run,
or the run timed out,
was stopped or failed without naming a test,
and prints other failing tests as notices above the pass.

From lines 25903 to 25910 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- Measured on 2026-11-13,
  both from the branch's debug wrapper:
  an average finished record is 1267 bytes,
  so 1024 records weigh 1.30 MB and 10,240 weigh 13.0 MB;
  the first answer after a start took a median 50 to 76 ms with 1024 records and 579 to 640 ms with 10,240
  (seven runs each,
  two rounds),
  while later answers took 6 to 13 ms at both sizes,
  so a start's read grows with the records and the landing's lookup does not.
  The resident set after a commit was 34.6 to 34.9 MiB at 1024 and 46.7 MiB at 10,240.

From lines 37869 to 37893 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23.
It stood inside the `Commands` code block from that day until 2026-11-27,
where a reader met it as part of the command listing;
the listing is the code block above,
and this passage is the record of an open owner question.

Open:
the 8 unmapped instances have neither a note nor a journal record that hashes to them
(units of worktrees that never landed a commit before this release,
or whose repository was deleted whole),
so they stay.
An instance is a one-way 128-bit FNV-1a hash of the worktree's real Git directory (`service_instance.rs`),
(note added 2026-12-08:
the instance-name items of that file,
which this round moved,
now stand in `src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/naming_the_commit_service_of_each_worktree_from_its_git_folder/the_name_a_worktrees_service_instance_answers_to.rs`),
and neither the unit file nor the running process names that directory,
so nothing can map one of them back;
the three answers open to the owner,
with the coordinator's ranking:
leave them (`doctor` counts them and names them,
no live service is ever cut;
today's answer),
stop the units of an unmapped instance whose socket file is older than a bound
(a live but idle worktree's socket is just as old,
because a socket unit has no idle exit,
so this is a blind stop that cuts a live worktree's service mid-commit),
or stop every unmapped instance's units once
(the same risk,
now,
with no age to argue from).
Ranking:
leave > age-out > stop once,
because everything past the first interrupts a commit somebody asked for,
and 8 leftovers are a small price for never failing one.
