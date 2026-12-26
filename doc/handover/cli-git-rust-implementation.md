# Handover for mvm, Git, Pi, chromapm and the shadows

## Scope and what this work is for

Codex owns the [assigned areas and their relevant older issues][ownership]:
`package/mvm` and its MCP integration,
the Git wrapper and its dependencies,
the Pi driver and plugins,
`chromapm` and the Cargo,
pnpm and search shadows.
Windows guests are included,
and since 2026-12-25 the owner's Windows and Mac computers as hosts of `mvm`.
Separate owner holds stay outside the assignment.
The [original wrapper responsibility][original-scope] continues.

What stays the owner's is what the rules reserve whatever the package:
anything sent outside this repository,
anything destructive,
and a choice no measurement settles.
Within the wrapper,
jams come first.
The owner wrote on 2026-11-10,
"Prioritize fixing the jams and release jam fixes asap."
A release carrying a jam fix goes out on its own as soon as its gate passes.

This page holds open work and current state only.
Landed work stands in the package docs,
in `doc/decision/`,
in `doc/planning/cli-git-*.md`,
in `doc/troubleshooting/` and in the lane evidence files `doc/handover/cli-git-*.md`.
The append-only log that preceded this page ends at commit `e10b8186bc`;
`git show e10b8186bc:doc/handover/cli-git-rust-implementation.md` prints it.

## Current state at 2026-12-26

- **Git wrapper.**
  Release `0.6.1-alpha.147` is installed for the account since 2026-12-26 06:55;
  the root handler is still `0.6.1-alpha.146`.
  `MINIMUM_GIT_VERSION` is 2.56.0;
  this computer has Git 2.56.1,
  while Arch has 2.98.0 since 2026-12-22.
  Once this computer has 2.98,
  `MINIMUM_GIT_VERSION`,
  `README.md` and `SPEC.md` move to it in one commit (issue 7252).
  No TypeScript is left in `package/git-policy` on `main` since `cae6a8f3166`.
  The [current Rust port][rust-port] stands there.
- **Wrapper gate.**
  It runs on Google Cloud with eight processors and 32 GiB,
  has the Btrfs controls,
  and deletes its machine after a time the gate names.
  Nobody holds a landing for it:
  before publishing,
  the session compares the merge on `main` with the tested commit
  and checks again what `main` brought into the wrapper's own crates.
- **State folders.**
  The service removes the state folders of worktrees that are gone and owe nothing:
  18,056 of 19,323 on a copy.
  The first cleaning of the real folder starts a minute after the release's service
  and takes about 39 minutes.
- **New wrapper behaviour to watch.**
  A push whose commits change a large ordinary file starts no `git-lfs`:
  typed pushes of `SPEC.md` took 4.6 to 5.6 seconds with it and 15.6 to 32.3 without
  ([the runs][writer-runs]).
  The service's push line names its steps and why `git-lfs` ran,
  for the 63 slow pushes in [what a slow push costs][slow-pushes].
- **`sudo`** waits for a touch of the owner's security key ([the runbook][sudo-touch]):
  tell the owner first,
  then start one script for everything that needs it.
- **`podman-lean`** `0.1.0-alpha.2` runs each hour by its own user timer,
  enabled 2026-12-24 at 20:05.
  **`cargo-shadow`** `0.1.5-alpha.68` is installed,
  without its Podman part and with the working `cargo fetch` of issue 7213.
  Issues 7277 and 7213 close when both have been seen in use.
  On `main` since then:
  a refusal counts only its findings (task 279).
  It goes out with the next release.
  One of its fault tests turns `main` red in about one push of three on 2026-12-26 (task 299).
  The program is right and the test is not:
  the kernel can empty the scope before the stop first looks,
  and then nothing is left to inspect,
  so the fault the test plants in the inspection is never reached.
  A first mend made the test green without proving the inspection any more;
  its author arms another switch since 17:28
  (`fix/cargo-shadow-a-fault-armed-while-the-last-scope-still-runs`).
- **`mvm`.**
  `auto` is the combined provider of this computer,
  Beam,
  Google Cloud and Amazon.
  Beam has credits again since the afternoon of 2026-12-25.
  The dev-tools images are on `main` ([the plan][dev-tools-plan]).
  Google Cloud holds its first image since 2026-12-23;
  no Beam template has reached 24 hours yet.
- **Pi.**
  The stale-context crash fix is live;
  Vercel Token Pass is installed,
  and the owner adds its key with `/login vercel-token-pass`.
  [DeepSeek writes and Sonnet reviews][writing-models].
- **Open checks of installed repairs.**
  7019,
  7155,
  7191,
  7243,
  6556 and 7213 have not been met since their repair;
  6996 was met again on 2026-12-24.
  The owner's four answers of 2026-12-24 stand in [their record][owner-answers-2026-12-24].
- **Machine state.**
  The clean of `~/temp` works since 2026-12-23T15:27:12-05:00
  ([why it did not][tmpfiles-clean]).
  The home drive filled on 2026-12-23;
  its causes and the build-folder cleanup stand in [their page][build-folders].
  Dependabot alerts 109 and 110 (`tokio` 0.2 in
  `package/fy/cli-rust/tests/runner-registry-prefetch/Cargo.toml`) were dismissed as tolerable risk:
  that crate only prefetches a test fixture's `tokio` 0.2 for offline tests.
- **Filings ready for review:**
  `ivpn/desktop-app#719` with pull request `#720`,
  and `evilsocket/opensnitch#1727` with pull request `#1728`.
  A maintainer's reply is the owner's to answer.
- **Unchanged earlier:**
  branch `fix/a-value-under-the-empty-key-can-be-read-and-deleted` stands unmerged on `origin`;
  `@monochromatic-dev/type-guard-core` is not on npm;
  the unit `github-refusal-watch-20261218` stands in [what to check after the owner's next reboot][next-reboot].

## Open work and what blocks it

Task numbers are the session's task list.
The items of the wrapper's releases and of `mvm` hold the state of 2026-12-26 03:12,
the others that of 2026-12-25 13:20.

### Git wrapper and its gate

- **Install the root half of `0.6.1-alpha.147`.**
  It needs one touch of the owner's security key:
  ask first,
  then start one script ([the runbook][sudo-touch]).
  The same question asks for the ZFS permission `diff` on the dataset of the main checkout
  and for the AppArmor rules for the Mac and the Windows computer,
  each for itself;
  `one-touch-147.sh.txt` in the session's scratch folder does what was accepted.
  Afterwards run `doctor` and look at real adds,
  removals and pushes.
- **Repairs of alpha.147 that close with one real use each**:
  - an untouched copied file holds no landed worktree (task 244);
  - a typed push asks the remote again when the service moved it meanwhile (task 258);
  - a landed worktree stays only when another unfinished branch was built on its tip,
    and the line names that branch (task 252);
  - the service lands a held commit by itself once its lock is gone (task 259);
  - a dead empty index lock holds no commit (task 246,
    issue 7289);
  - the removal of a plain worktree that was cut off is finished by the next one (task 262).
- **`doctor` of alpha.147 warns falsely of nine missing folders** (task 281).
  The sweep of cut-off adds took 40 records away at the install,
  as it should (task 223),
  and left the one add that is really unfinished.
  `doctor` explained missing folders from those records:
  nine quiet lines became findings that speak of lost work.
  Nothing is lost.
  The next release leaves a mark for each,
  `<slot>.swept`,
  and `doctor` tells the truth from it.
  The slots swept before have none:
  `keep/slots-swept-without-a-mark.tsv` of the session's scratch folder holds what the service wrote about each.
  After the install,
  write the mark for exactly those and run `doctor`.
- **The release after that** holds the two faster adds:
  - `test/git-policy-cli-an-add-from-its-snapshot-with-old-roots-and-kills` (task 213):
    an add takes its snapshot first and reads index,
    `HEAD` and files from it,
    so another session's commit no longer refuses the copy.
    Two reads of 2026-12-26 found what keeps it out of alpha.147:
    a program of the account can make the root half unmount a file system that is not the wrapper's,
    and an add that starts again can destroy the clone of a worktree somebody already works in.
    The reports are `root.md` and `order.md` in `keep/review-147-new-add/`.
    Both are mended and read by the session;
    a silent root half gives the worktree through Git's own checkout after one wait of 30 s.
    The attack on the unmount runs on a real pool,
    red on the old code and green on the new one,
    and is joined (task 271).
    The last red of the ZFS suite was a race in its control:
    the service takes away an untouched copy together with its snapshot.
  - `perf/git-policy-cli-an-add-follows-the-list-of-the-last-one` (task 254):
    an add uses the leave-out list of an earlier add and asks the pool only for what changed since.
    Of 910 real adds in 72 hours,
    834 had an earlier list for the same tracked folders;
    their searches took 29,347 s together,
    18.3 s at the median.
    On a real pool the search takes 33 to 34 ms with the list and 874 to 905 ms without.
    Joined.
    A try of the commit service to settle a cut-off add held a snapshot of the clone for 131 s;
    now it lets go between groups of objects.
    It needs the ZFS permission `diff` for the snapshots of the main checkout's dataset (`zfs allow -d`).
    The owner's yes of 2026-12-25 covers only the dataset that holds the worktree clones:
    ask with the next install.
  - `fix/git-policy-cli-root-follows-no-link-when-it-unmounts` (task 277):
    the root half's last step before an unmount follows a link put there meanwhile.
    Found by reading;
    no attack has shown it.
    Joined.
  - `perf/git-policy-cli-build-folders-are-filled-soon-after-the-add` (task 121):
    of 348 fillings the median waited 367 s,
    behind housekeeping claimed before them.
    They have a lane of their own and one line each in the timing log.
    Joined;
    measure the wait again from those lines after the install.
  - `fix/git-policy-cli-a-file-older-than-its-worktree-always-keeps-it` (task 276):
    an older folder moved into a worktree while its add still runs counts as brought by the add.
    No real case is known.
    Joined.

  - `fix/git-policy-cli-an-add-takes-its-claim-from-the-service` (task 282):
    an add typed again after a kill is refused while the commit service tries to settle the first one,
    although `README.md` names that add as the way to finish.
    A removal already gets the claim from the service;
    an author gives the add the same way.

  When all are joined,
  one whole ZFS suite runs over them together.
- **An add typed inside a linked worktree** (task 265) copies the ignored files of that worktree one by one:
  268 s for 80,462 files on 2026-12-26.
  It stays so:
  [the accepted design](../decision/cli-git-zfs-worktree-design.md) clones only the main checkout
  and never takes another origin than the caller's,
  and of 1,088 adds in four days at most 17 made no clone.
  An author adds one note that names the same command for the main checkout,
  and three fields of the timing record:
  whether a clone was made,
  why not,
  and from where the add was typed.
- **The release gate compiles the fuzz and the bench package** (task 283),
  joined into the next release.
  A constant moved on 2026-12-25 had broken `cli.fuzz`,
  and alpha.147 passed the gate all the same.
- **State of the parts of the next release,
  2026-12-26 at 17:37.**
  Every part but two is joined into `test/git-policy-cli-an-add-from-its-snapshot-with-old-roots-and-kills`
  (`b04cb0c6c27`).
  The two answers to the read of 14:45 (task 295) joined it at 17:26:
  `fix/git-policy-cli-a-second-add-keeps-a-worktree-in-use`
  and `fix/git-policy-cli-a-stopped-add-leaves-no-stuck-record`,
  each with 123 of 123 in the ZFS suite and no new red in the whole suite.
  Without the repair the four controls of the stopped add are red;
  without its two last mends a second add loses a staged change
  and takes a folder it cannot list for an empty one.
  The two parts still outside are the repeated add that takes its claim from the service (task 282)
  and the two commands that meet one saved merge (task 298).
  They are joined for a trial:
  - `test/git-policy-cli-gate-rehearsal-of-the-joined-release` (`1b1ce00533e`) holds the repeated add too.
    The first trial (17:02) had four reds in the ZFS suite and two in the whole suite,
    none of them a loss:
    two controls set their case up wrongly and were rewritten,
    two read words that name the mount while their helper mounted the clone again,
    one read an old sentence,
    and one found a printed `git -C` without the helper for its folder.
    All are mended,
    three files that grew too long are split by role,
    and the linter finds nothing in 321 files.
    Both suites run on it since 17:36.
  - `fix/git-policy-cli-two-commands-finish-one-saved-merge` (`a1d4cd36790`) holds that trial and task 298.
    One whole suite runs on it since 17:37;
    it does not touch the ZFS route.
  When both are green,
  the second one becomes the release's branch.

  A control of the delegated account fails on every machine at Beam,
  whose kernel does not let an account read `/sys/kernel/btf/zfs`;
  at Google it passes.
  Two second readers found no order of events that loses work
  (`read-of-stopped-adds-and-the-stalled-landing-alpha-148-2026-12-26.md`
  and `read-of-the-repeated-add-alpha-148-2026-12-26.md` in the kept notes of this work).
  The leave-out list (task 254) needs `zfs allow -d` on the dataset of the main checkout,
  shown on a real pool;
  `-l` grants nothing,
  because ZFS checks a snapshot against descendent grants only.
  Without the permission every add walks,
  so the list is not used on this computer yet.
  Left to do:
  the gate,
  the release and the install.
- **Held commits** (task 268) go into the release after this one.
  The second merge of one pull is made by the reconcile of the automatic push,
  which did not know a merge the remote holds under another id
  (`auto_push_reconcile_run.rs`);
  mended,
  on `fix/git-policy-cli-a-new-commit-lands-behind-a-held-one` at `12fa4390c36`.
  It is not ready:
  its last control without the change has to settle in the isolated way,
  two folders use each other,
  and no whole suite ran since.
  With a new author since 17:02.
- **Two commands that meet one saved merge together** (task 298) could both leave it to the next command,
  seen once in a whole suite on 2026-12-26 at 15:27;
  nothing is lost.
  The first one met the index lock that the second one's own `git status` held for a moment.
  A lock of a live Git command,
  or one nobody could be shown to hold,
  now gets one second look of a tenth of a second,
  and a lock that goes during the look counts as free.
  Read by Claude;
  it goes into the next release when its whole suite is green.
- **A landing answered with "unavailable"** (task 291),
  five whole suites of 2026-12-26 since 12:53,
  never in real use between 06:55 and 13:21.
  Cause shown by a run at 14:38:
  every record that waits for the background sync holds an open file,
  so a stalled disk uses up the service's 1,024 open files after about 144 landings.
  The waiting records are now bounded to an eighth of that limit,
  and the log carries the system's words;
  joined into the next release at `ece1e410ccf`.
- **A removal gives up while the pool still writes** (task 294),
  met by two removals of another session on 2026-12-26 between 14:29 and 14:31;
  nothing was lost and both went through at 14:35.
  One waited 30 seconds for root's receipt while three write rounds of the pool took 18.7,
  30.2 and 15.0 seconds.
  The other was held by a `du` in another shell,
  which the message did not name.
  `fix/git-policy-cli-a-removal-waits-while-the-pool-writes`,
  for the release after the next one.
  Both suites were green at 17:34,
  yet Claude's reading found the wrong signal:
  it takes the age of the pool's open round for writing.
  A healthy pool keeps a round open for five seconds;
  of the 98 rounds the real pool listed at 17:35,
  69 were open for half a second or longer and one wrote for that long.
  The time that counts is the last column of `txgs`.
  The wait had no upper limit either.
  Its author mends both since 17:36.
- **A real case for the next release**:
  `.claude/worktrees/pi-ci-count-launcher`,
  left by an add cut off on 2026-12-25 at 05:52 and by a removal that did not end
  (`doctor` names it as `blocked-removal`);
  its branch is on `main`.
  Remove it with `git worktree remove` after the install of the next release and record what happens (tasks 223 and 262).
- **The linter's findings of the next release** (task 285) are cleared on the joined branch
  (337 changed files,
  2026-12-26 at 15:37);
  the linter runs once more after the last join.
- **A new commit behind a held one of its branch** (task 268) can still land first
  when the lock goes while the new one is being tried.
  When both change one file,
  the held commit then counts as already there and leaves the history,
  shown by a control on 2026-12-26 04:50.
  The installed release has the fault too,
  and so has alpha.147.
  Mended for commits,
  merges,
  pulls and amends on `fix/git-policy-cli-a-new-commit-lands-behind-a-held-one`.
  Its author rules out that a service killed between moving the branch and dropping its record lands a commit twice.
- **Branch locks a killed Git left** are never taken for dead,
  as `SPEC.md` explains;
  since 2026-12-04 no commit was held behind one,
  so nothing is built for them.
- **What real use still has to show of the installed release**.
  [What the first night with alpha.146 showed](../../package/git-policy/cli/doc/which-repairs-real-use-of-0.6.1-alpha.146-has-shown-2026-12-26.md)
  lists the repairs whose case was met,
  those whose case was not,
  and for each of these the line that would show it.
  They are no tasks:
  who meets such a line closes the issue it belongs to.
  Open for that:
  issues 7290,
  7294,
  7297,
  7298,
  7310,
  7313,
  7315 and 7316.
- **Mend what the reviews of alpha.143 found** (task 134).
  Left:
  the command's own pass still shares 8,192 entries over its roots;
  short object names still fail on an unreadable index beside good ones;
  a sweep that keeps everything says nothing.
- **Turn the package tests and lint of `main` green** (tasks 197 and 218).
  Since 2026-12-26 00:25 GitHub divides the test files of `package/mvm/cli` over four machines,
  which took 93 to 298 s.
  Issues 7322 to 7325 describe failures mended since;
  the session "CI setup coverage and rule enforcement" closes them
  and makes the daily update look at the newest finished run first.
  The eight errors of `monochromatic-lint` in `package/git-policy/cli.e2e` are mended on `main` since 22:16.
  The wrapper's two `rust/file-order-in-folder` findings are mended in `627f8ceb399`;
  its long files stay exempted until the crate split.
- **Shorten what the gate does before its first stage** (task 92).
  Measured in `rg-r22` on 2026-12-24:
  local build 66 s,
  listing 74 s,
  machine 44 s,
  packages and tools 90 s,
  podman pieces 65 s,
  checkout 100 s,
  `pnpm install` 58 s,
  crates 23 s,
  gate program 154 s.
  Look at:
  checkout beside the preparation,
  packages apt still installs in the dev image,
  one listing instead of two.
  Starts after `feat/git-policy-cli-the-gate-machine-gets-its-program-ready-built` is read.
- **A call to a machine at Google takes as long as its command** since 2026-12-24T18:22-05:00,
  where it took 12 to 16 s before.
  The gate makes about a dozen before its first stage;
  the next gate shows what that saves.
- **Fit the fuzz smoke check into 16 GiB** (task 227).
  The fuzz build compiles the wrapper and its container tests side by side and needs more;
  the job on GitHub has 16.
- **A restarted worktree add that takes seconds for real** (task 97,
  issue 7264).
  Branch `fix/git-policy-cli-an-add-that-starts-again-compares-nothing-it-need-not`
  is joined into the test-helpers branch.
  Measured with alpha.144 on 2026-12-25:
  an add cut off at 05:18 and started again at 06:44 took 3,917 s,
  comparing the untouched copy with a second one at about 3 MB/s and reading 14 GB.
  Done when it takes seconds with the released wrapper;
  repeat once after the install.
  The slot `music-player-android-a-rescan-needs-no-second-list`,
  its clone and `cli-git-recovery-5971d18fc3d6ed46` still stand;
  the session tries and removes them.
- **Ordinary add and its measurements** (tasks 114 and 121).
  With alpha.143,
  11 adds had a median of 171 s ([what each step costs][add-cost]);
  with alpha.146,
  five took 31 to 86 s,
  and `git checkout-index` fell from 5 to 27 s to at most 0.08 s.
  Left:
  measure the write cycles and `index_before_lock_ms` again,
  and how often the source folder of a filling is stale;
  an early `git ls-tree` size read (about 10 s).
  Not taken up:
  the package repair after the add has returned.
- **Two small leftovers of issue 7138:**
  an add whose restore made or removed a folder is always kept,
  and the wait for a slot record takes 30 seconds when the root store cannot be read.
- **The push check of `main`.**
  Only its job "one status for this commit" names what failed;
  a full check of `3909b2ee04a` started by hand passed on 2026-12-23.
  A cancelled macOS check got no machine from GitHub:
  start only the failed jobs again ([why and how][macos-cancel]).
  Whether the push check has since been green is not proved here.
- **A release waits for a machine GitHub does not have** (issue 7263).
  Repaired on `main`;
  closes when a real release was started again by it.
- **A release that publishes the commit the gate tested** is being written by the session
  "CI setup coverage and rule enforcement".
  Until it is on `main`,
  the session does the same by hand:
  a branch at the release commit
  and `cargo-publish.yml` started on it.
- **The Git defect behind the refused push option** has [its page][git-push-defect];
  the owner writes and sends the report,
  and the runbook says how.
- **After a landing** check `git worktree list` for leftover `landing-checks-` worktrees;
  a busy clone can be held by a [Buildah overlay][buildah].
- **Keep reducing the [repeat-build cost](https://github.com/Aquaticats/Monochromatic/issues/7129)**.
- **IDE inspections:**
  no tool row provides `rust-analyzer`.

### Pi driver and Pi

- **Make the Pi driver tests pass on GitHub** (task 129).
  The last known red case was mended on `main` since 2026-12-25 08:49:28.
  Closes when a GitHub run after that commit names no case of `package/pi-shared/subagent-driver`.
- **`advisor` tool issue 7293:**
  a subagent that asks from a script gets a review of its own work since 2026-12-26 01:20.
  Closes after one real use in a session started since.
- **Beam test results (issue 7132).**
  Leave the issue open until a subsequent Beam run gives a result for each package.
- **Check the next Beam name refusal** without renting a machine just for the check.
- **A fresh run for verification** after driver changes,
  because a running guard retains the source it copied.
  Keep the [shared libvirt service][libvirt-daemon] independent of each Pi client's lifetime.
  Keep using the [post-merge start][post-merge-start] after driver changes.
- The file index,
  stopped containers,
  test-build debug information and the Git report were answered on 2026-12-24 ([the record][owner-answers-2026-12-24]).

### chromapm and the toolchain

- **`du` of an overlay names the disk below it** (task 284):
  the shadow answered 41,005,056 bytes for a tree of 1,003,520,
  measured on 2026-12-26.
  An author lets it answer only for file systems that count themselves
  and gives the test `a_filesystem_root_total_comes_from_the_file_system` a root of its own,
  on `fix/search-shadow-cli-du-answers-only-for-file-systems-that-count-themselves`.
  The Rust tests move to Namespace machines after that:
  tell the session "CI setup coverage and rule enforcement" when it is on `main`,
  then release `search-shadow`.
- **Let the daily update build and test elsewhere** (task 164).
  On `main` since 2026-12-25 10:07.
  A real Podman image build with a look for compilers runs here;
  then the libvirt templates in the same way,
  and the log of the daily update of 2026-12-26 00:37:39.
- **Daily update failures (issues 7118 and 7119).**
  Both repairs are on `main` since 2026-12-20.
  Issue 7118 closes after a night shows a failed step as an issue with a failing status.
  Issue 7119's cause is open;
  the next failure keeps its error text.
- **The daily update checks only what it moved** (issue 7117,
  closed).
  Not decided:
  what a move of the TypeScript compiler or of a linter selects.
- **Let mvm fit the processors to each job** (task 181).
  The report is on `main` and was seen in real runs.
  Run `memory-follows-the-processors` since 10:14:
  a compile gets memory for its processors,
  and a compiler killed for memory is said.
  Then a job started again takes the size that cost least so far.

### `mvm`

- **Fit the processors to each job** (task 181).
  On `main`:
  a job without a size takes the one that cost least in its own records.
  Open until real runs without a size show the choice.
- **Offer Android emulators on a rented graphics card** (task 169).
  On `main` since 2026-12-25 10:02,
  with the price of N1 machines since 10:19.
  Left:
  one real run with card and `/dev/kvm` together,
  which waits until the account's only card is free.
- **`mvm` started as many `aws` programs at once as there are processors** (task 289,
  done).
  Each takes 99 to 110 MiB,
  so 23 of them filled the 3 GB of an agent's unit:
  the kernel ended four Pi runs on 2026-12-26,
  at 12:03,
  12:20 (two) and 12:24.
  Node does not see such a limit.
  At most six run at once since 2026-12-26 13:34 (`1e2fb7a44a7`).
  `fix/mvm-cli-amazon-calls-fit-the-free-memory` reads the control groups instead and does not land:
  it is 1,800 lines,
  and a full price listing takes 300 s with it in an agent's unit.
  Delete it when task 290 is on `main`.
- **`mvm` asks Amazon itself** (task 290).
  A trial that only read gave the same answers as the program,
  but its 6.4 s were no whole price listing:
  it read the first price page of each region,
  2,300 of 19,199 products.
  The plan is `doc/planning/mvm-asks-amazon-without-the-aws-program.md` on `feat/mvm-cli-mvm-asks-amazon-directly`.
  The keys,
  the signed request and seven readers are on `main` since 2026-12-26 15:25 (`6e423b6fab3`);
  seven real reads equal the program's answers,
  but for one machine type for which Amazon itself answers two ways.
  Every read goes through them,
  measured here on 2026-12-26 in five rounds:
  `list` starts 1 program and not 24 (2.9 s and not 8.7),
  `sizes` 1 and not 94 (35.8 s and not 49.9).
  A cold `sizes` reads 207 price pages and 153 MB,
  each page about three seconds at Amazon,
  so its time is Amazon's;
  the answer is kept for later calls.
  On `main` since 2026-12-26 16:57 (`60ae28e779a`).
  The calls that change something are with an author since 16:53
  (`feat/mvm-cli-amazon-changes-go-over-https`):
  a request that may have reached Amazon never leads to a second machine.
- **Reach and change Google's machines without `gcloud`** (task 247).
  On `main`,
  with a test that counts the programs one whole `run-commit` starts.
  Closes after a look at the programs of one real run.
- **A command at Beam that prints more than Beam passes on** keeps its exit status,
  on `main` since 2026-12-26 16:35 (`b6a455d7443`).
- **The time of a command at Beam** is on `main`.
  The 83 and 245 s once shown for a command of 20 s did not come again in nine runs;
  their cause is not known.
- **Build machines on the Windows computer** (task 170).
  Windows Sandbox and Linux machines under Hyper-V are on `main` since 2026-12-26 03:53 and 04:26.
  Windows machines under Hyper-V are on `main` since 2026-12-26 12:04 (`fd164ca1a16`):
  one command makes the base and a machine from it in 257.6 s without a click,
  a machine from the kept base takes about 35 s,
  a command 6 to 9 s.
  Screenshots of Windows and Linux machines (3 s) and Windows machines without a network
  are on `main` since 2026-12-26 13:34 (`1e2fb7a44a7`);
  a machine is switched off and gone in 3.2 s.
  A Linux machine without a network is refused with what its base lacks.
  `run-commit` in a fresh Linux machine works there
  (whole run 2 min 40 s,
  most of it the download of the checkout;
  files come back,
  and Ctrl-C leaves nothing);
  it is on `main` since 2026-12-26 15:56 (`c1bbb2714fe`).
  Next:
  the dev tools in the bases,
  `run-commit` in a Windows machine,
  a kept template for the second run,
  and `auto` (task 297,
  `feat/mvm-cli-auto-knows-the-hosts`,
  not on `main`),
  in the order of [the plan][windows-mac-plan] ([evidence][windows-mac-evidence]).
  Claude's reading at 17:08 found that a create refused because the name stands on the computer
  would have ended that other machine;
  its author mends that and four smaller points,
  then tries it on both computers.
  A job that needs a Windows screen still runs on this workstation.
  The owner answered on 2026-12-25:
  `auto` picks these computers for special jobs and overflow,
  and `wfwc` over SSH may allow what `winapp` needs.
- **Build machines on the Mac** (task 171).
  Linux machines through UTM are on `main` since 2026-12-26 02:23,
  macOS machines since 02:32.
  Windows for Arm machines since 2026-12-26 09:25 (`cb8ab41fa6e`):
  making 32 s,
  a command 2.1 s,
  ending 6.4 s.
  `run-commit` in a fresh Linux machine works there
  and is on `main` since 2026-12-26 16:26 (`347c3dcc06b`).
  Left:
  its base without a click,
  the dev tools in the bases,
  and `auto`.
  Pictures of a Windows for Arm machine are on `main` since 2026-12-26 13:39 (`c453b37ff54`):
  QEMU writes them,
  the Mac's own `sips` turns them into PNG.
  A picture of a macOS or a Linux machine,
  and a machine without a network,
  are refused with the reasons recorded in [`mvm-on-the-windows-computer-and-the-mac-evidence.md`];
  UTM may be closed and opened again when it hangs and no machine runs.
- **Before `mvm` reaches either computer from a normal shell**,
  AppArmor has to let `ssh` and `ssh-keygen` write `mvm`'s keys and logs
  ([why][apparmor-hosts]).
  The rules are ready and need one touch of the owner's security key:
  ask with the next install,
  then name the Mac in `~/.config/mvm/hosts.jsonc`.

### Old issues open to work

The list includes other projects for historical context.
Apply the [assignment][ownership] and each separate decision before acting.
The old Mise hold ended with the reboot of 2026-12-19.

- 96:
  PlantUML rendering pipeline for architecture diagrams.
- 97:
  automated API documentation from TSDoc comments.
- 98:
  optimize PlantUML-generated SVGs.
- 108:
  audit tier 3 dependencies per the AUDIT.md queue.
- 128:
  bundle-size budgets and regression testing per package.
- 136:
  Subresource Integrity for all externally-loaded assets.
- 201:
  migrate the search provider from Exa to Linkup.
- 260,
  261,
  262 and 263:
  support Bun,
  Yarn Berry,
  Deno and vlt catalogs.
- 275:
  remote MCP artifact materializer proxy.
- 1618:
  inference-canary rule-module discovery still points at the pre-rename `packages/` tree.
- 1649:
  Root Dockerfiles run unpinned curl-piped-to-shell installers.
- 1658:
  package test:unit tasks run dist-importing unit tests without a build dependency;
  branch `fix/unit-tests-run-against-what-was-just-built` stays unmerged.
- 1762:
  unit tests bound wall-clock elapsed time.
- 6358:
  bound a wrapped Git commit to the larger of five seconds and twice real Git's time;
  the owner's question of 2026-12-07 waits in [questions for the owner][owner-questions].
- 6383:
  Git discard guards;
  the overwrite warning landed in `cf852f4a510`;
  compare the other states with [the branch report][kept-branches].
- 6426:
  commit `758c9d636d0` addressed the destination removal;
  do not implement it again.
- 6996:
  fix on `main` since 2026-12-16;
  met again on 2026-12-24.
- 7004:
  an add waits five minutes to settle a clone another mount namespace holds;
  fix on `main` since 2026-12-16.
- 7010:
  check a real handover where no service claimed the request.
- 7019:
  check the report on an actual failed Git branch query through the installed version.
- 7022:
  a commit that only moves line breaks marks posts and reorders the front page;
  fix landed 2026-12-19.
- 7038:
  the real-ZFS guest recipe cannot prepare on Beam's current image;
  fix carried by `0.6.1-alpha.118`.
- 7053:
  Music Player desktop can show the previous elapsed time after trashing the playing track;
  fix landed 2026-12-19,
  open until a release carries it.

### After the next reboot and kept directions

- The starter `start-each-waiting-brief-after-the-reboot-20261219-2055` and the agent watch run again.
  [What to check after the owner's next reboot][next-reboot] lists the checks.
- The misuse work stands in [its survey][misuse-survey];
  its landings are on `main`.
- Issue 6358's commit shapes are inside the cost rule since the rounds of 2026-12-04.
- All questions for the owner are in [questions for the owner][owner-questions],
  to be asked in one sitting when the owner opens one.

## Where things are

- Scratch:
  `~/temp/agent/resume-codex-session-01a295da-2026-12-22`,
  with its `keep/` and `match-old-tests-with-rust-tests-run-folders/<name>/summary.json`.
- Reports and measurements:
  [the add cost after alpha.143][add-cost],
  [the pool's write cycles][pool-write-cycle],
  [a build of the container tests][container-test-build],
  [the build folders][build-folders],
  [what the Google Cloud probe measured][google-probe],
  [which Google machines can run virtual machines inside][google-kvm].
- Plans:
  [the Git wrapper Rust port][rust-port],
  [the mvm dev-tools images][dev-tools-plan],
  [the AWS backend][aws-plan],
  [mvm on the Windows computer and the Mac][windows-mac-plan],
  [the Pi and Claude spawn commands][spawn-plan].
- How work is laid out stands in [the issue tracker][issue-tracker].

## Standing directions

Each is the owner's and stays in force until the owner changes it.

- The split was declared finished on 2026-12-10T11:49:04-05:00.
  [The split handover][split-result] records the check and the decision.
  Questions held in [the owner list][owner-questions] stay there until the owner opens the review.
- Where work runs follows `AGENTS.md` rule `LXO`.
  Rented work goes to spot capacity first,
  then on-demand capacity.
  Use guests only when required and install verified prebuilt archives.
  The [compute decisions][compute] distinguish today's policy from previous providers.
  Prefer containers,
  and use a virtual machine only for what only one can do (owner,
  2026-12-22):
  `auto` picks a container unless the call names `--needs-vm`.
  The ZFS guest checks need `kernel-modules`,
  and a whole gate needs `nested-podman`.
- For new managed ZFS worktrees use fresh slot names.
  Follow the [verified workstation procedure][deployed-git].
  Remove a worktree with the plain `git worktree remove`,
  never with force.
- Preserve what `main` does well.
  Use [judgment on a rare regression][judgment] when the measured gain warrants it.
  Record the affected case and the consequence.
  The [dirty checkout exception][dirty-main] concerns the cost of an add above the warning count.
- The merge process remains in force.
  A branch merges into `main` when its round has ended and its report is read,
  and no gate,
  pass,
  review or mutation run holds a merge;
  one whole container gate runs on `main` per batch of merges,
  with the [alpha gate exception][alpha-checks] at the coordinating session's discretion;
  a design branch merges as a proposal and stays one until accepted;
  Sonnet passes run only at a release,
  over everything merged since the last one.
- Authorization to dispatch an alpha follows [the release timing rule](../../AGENTS.md#when-to-release).
  The [dispatch decision][judgment] permits alpha releases without a new request.
  Ask before other releases.
- The [assigned areas][ownership] include `mvm`,
  the Git wrapper,
  Pi,
  `chromapm` and the shadows.
- Every run is kept moving:
  read its result,
  record it,
  and start its next step in the same turn.
- No limit on runs is in force for memory (`doc/handover/agents-at-once-on-this-machine.md`).
- Who writes and who reviews:
  the skill `pi-as-subagent`,
  section "Who writes and who reviews".
- The owner,
  2026-11-23:
  "Do whatever you need to do,
  but don't abandon any work."
- Independent work runs at once.
  The owner,
  2026-11-27:
  "Update handover,
  tasks list,
  and parallelize better."
  Every ready item gets its round in the same turn,
  independent commands go out together,
  and a step waits only for an input it names or for a failure on record.

[ownership]: ../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md
[original-scope]: ../decision/cli-git-wrapper-owner-answers-2026-11-05-to-2026-11-14.md
[compute]: ../decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md
[deployed-git]: ../runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha106-after-the-reboot
[judgment]: ../decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md
[alpha-checks]: ../decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md
[slow-pushes]: ../../package/git-policy/cli/doc/why-some-commit-service-pushes-take-more-than-ten-seconds-2026-12-24.md
[owner-answers-2026-12-24]: ../decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md
[buildah]: ../troubleshooting/buildah-context-overlay-keeps-a-zfs-worktree-busy.md
[libvirt-daemon]: ../../package/pi-shared/subagent-driver/doc/how-ending-a-run-stopped-another-clients-libvirt-guest.md
[post-merge-start]: ../../package/pi-shared/subagent-driver/README.md#check-a-start-after-a-merge-to-the-drivers-source
[aws-plan]: ../planning/mvm-aws-backend-what-it-needs-and-what-the-owner-decides.md
[add-cost]: ../../package/git-policy/cli/doc/what-the-steps-of-a-worktree-add-cost-after-alpha-143.md
[pool-write-cycle]: ../../package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md
[container-test-build]: ../../package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md
[build-folders]: ../../package/cargo-shadow/cli/doc/why-one-day-makes-thousands-of-build-folders.md
[google-probe]: ../../package/mvm/cli/doc/what-the-google-cloud-probe-measured.md
[google-kvm]: ../../package/mvm/cli/doc/which-google-machines-can-run-virtual-machines-inside.md
[writing-models]: ../decision/deepseek-writes-and-sonnet-reviews.md
[rust-port]: ../planning/git-wrapper-rust-port-current-work.md
[dev-tools-plan]: ../planning/mvm-default-images-carry-the-repositorys-dev-tools.md
[windows-mac-plan]: ../planning/mvm-on-the-windows-computer-and-the-mac.md
[windows-mac-evidence]: ../planning/mvm-on-the-windows-computer-and-the-mac-evidence.md
[spawn-plan]: ../planning/the-pi-and-claude-spawn-commands.md
[issue-tracker]: ../agent/issue-tracker.md
[split-result]: the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md
[owner-questions]: questions-for-the-owner.md
[sudo-touch]: ../runbook/sudo-asks-for-a-security-key-touch-or-the-password.md
[kept-branches]: ../../package/git-policy/cli/doc/what-the-branches-held-for-the-zfs-switch-still-hold.md
[next-reboot]: what-to-check-after-the-owners-next-reboot.md
[tmpfiles-clean]: ../troubleshooting/systemd-tmpfiles-cannot-empty-a-folder-its-owner-may-not-write-to.md
[macos-cancel]: ../troubleshooting/github-actions-cancels-a-macos-job-that-gets-no-machine-within-fifteen-minutes.md
[git-push-defect]: ../troubleshooting/git-push-dry-run-with-push-options-ends-without-a-word.md
[misuse-survey]: ../planning/misuse-shapes-across-what-we-ship-and-what-to-harden.md
[dirty-main]: ../decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md
[writer-runs]: ../agent/how-sonnet-5-6-does-as-a-writer.md
[apparmor-hosts]: ../troubleshooting/apparmor-ssh-refuses-mvms-host-connection-log-and-utm-keys.md
