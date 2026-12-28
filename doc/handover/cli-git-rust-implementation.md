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

## Current state at 2026-12-27

- Git wrapper.
  Release `0.6.1-alpha.149` is installed for the account since 2026-12-27 04:40
  and as the root handler since 05:04.
  `MINIMUM_GIT_VERSION` is 2.56.0;
  this computer has Git 2.56.1,
  while Arch has 2.98.0 since 2026-12-22.
  Once this computer has 2.98,
  `MINIMUM_GIT_VERSION`,
  `README.md` and `SPEC.md` move to it in one commit (issue 7252).
  No TypeScript is left in `package/git-policy` on `main` since `cae6a8f3166`.
  The [current Rust port][rust-port] stands there.
- Wrapper gate.
  It runs on Google Cloud with eight processors and 32 GiB,
  has the Btrfs controls,
  and deletes its machine after a time the gate names.
  Nobody holds a landing for it:
  before publishing,
  the session compares the merge on `main` with the tested commit
  and checks again what `main` brought into the wrapper's own crates.
- State folders.
  The service removes the state folders of worktrees that are gone and owe nothing:
  18,056 of 19,323 on a copy.
  The first cleaning of the real folder starts a minute after the release's service
  and takes about 39 minutes.
- New wrapper behaviour to watch.
  A push whose commits change a large ordinary file starts no `git-lfs`:
  typed pushes of `SPEC.md` took 4.6 to 5.6 seconds with it and 15.6 to 32.3 without
  ([the runs][writer-runs]).
  The service's push line names its steps and why `git-lfs` ran,
  for the 63 slow pushes in [what a slow push costs][slow-pushes].
- **`sudo`** waits for a touch of the owner's security key ([the runbook][sudo-touch]):
  tell the owner first,
  then start one script for everything that needs it.
- **`podman-shadow`** takes the place of `podman-lean` since 2026-12-27 10:11;
  its cleaning starts with a call of `podman` and ends by itself.
- **`cargo-shadow`** `0.1.5-alpha.71` is installed since 2026-12-27 23:58,
  without its Podman part and with the working `cargo fetch` of issue 7213.
  A quiet pass of its regular cleanup opens an eighth of the files it opened before (task 319);
  passes on this computer are being measured.
  Issues 7277 and 7213 close when both have been seen in use.
  A refusal counts only its findings (task 279).
  One of its fault tests turned `main` red in about one push of three until 2026-12-26 18:04 (task 299):
  the kernel can empty the scope before the stop first looks,
  so the fault the test plants in the inspection was not always reached.
  Watch some push runs of `main` that contain the mend.
  Its other tests that judged by the clock prove an order,
  and arguments reach the program unchanged on every systemd,
  on `main` since 2026-12-26 22:12 (task 309,
  `7a3a5676c97`):
  on systemd 255 a dollar sign in an argument was doubled,
  which made 144 of its tests fail on a machine set up as GitHub's.
  A test of the namespaced Cargo failed once at GitHub without saying why (task 311):
  a hundred repeats on a rented machine set up as GitHub's were green,
  so the cause is unknown;
  since 2026-12-26 23:01 (`c45738c797b`) every such failure on `main` prints the program's last lines,
  and the next red names it.
  All of this is in `0.1.5-alpha.69`,
  and words with a dollar sign arrived unchanged in a real run after the install.
- `mvm`.
  `auto` is the combined provider of this computer,
  Beam,
  Google Cloud and Amazon.
  Beam has credits again since the afternoon of 2026-12-25.
  The dev-tools images are on `main` ([the plan][dev-tools-plan]).
  Google Cloud holds its first image since 2026-12-23;
  no Beam template has reached 24 hours yet.
- Pi.
  The stale-context crash fix is live;
  Vercel Token Pass is installed,
  and the owner adds its key with `/login vercel-token-pass`.
  [DeepSeek writes and Sonnet reviews][writing-models].
- Open checks of installed repairs.
  7019,
  7155,
  7191,
  7243,
  6556 and 7213 have not been met since their repair;
  6996 was met again on 2026-12-24.
  The owner's four answers of 2026-12-24 stand in [their record][owner-answers-2026-12-24].
- Machine state.
  The clean of `~/temp` works since 2026-12-23T15:27:12-05:00
  ([why it did not][tmpfiles-clean]).
  The home drive filled on 2026-12-23;
  its causes and the build-folder cleanup stand in [their page][build-folders].
  Dependabot alerts 109 and 110 (`tokio` 0.2 in
  `package/fy/cli-rust/tests/runner-registry-prefetch/Cargo.toml`) were dismissed as tolerable risk:
  that crate only prefetches a test fixture's `tokio` 0.2 for offline tests.
- Filings ready for review:
  `ivpn/desktop-app#719` with pull request `#720`,
  and `evilsocket/opensnitch#1727` with pull request `#1728`.
  A maintainer's reply is the owner's to answer.
- Unchanged earlier:
  branch `fix/a-value-under-the-empty-key-can-be-read-and-deleted` stands unmerged on `origin`;
  `@monochromatic-dev/type-guard-core` is not on npm;
  the unit `github-refusal-watch-20261218` stands in [what to check after the owner's next reboot][next-reboot].

## Open work and what blocks it

Task numbers are the session's task list.
The items of the wrapper's releases hold the state of 2026-12-28 00:02,
those of `mvm` that of 2026-12-27 02:24 where they name no later time,
the others that of 2026-12-25 13:20.

### Git wrapper and its gate

- alpha.149 in real use since 2026-12-27 05:04:
  one add took 178 s and its removal 80 s on a disk that was 99% busy,
  and AppArmor refused the root helper nothing.
  Its gate was green in every check and the ZFS suite 145 of 145.
- **The build folder a new worktree gets grew by the hour** (task 330):
  26,000 entries and 2 GB at 20:00 on 2026-12-26,
  82,000 entries and 13 GB at 05:00 on 2026-12-27.
  Mended in the next release:
  only the newest of each kind of unit is copied,
  told apart by the fields of Cargo's own fingerprint file.
  Measured on this computer:
  62,407 entries and 9.1 GB in place of 84,940 and 13.5,
  and a copy compiles nothing of the registry again.
  Once it is installed,
  read the times in the service's journal and decide what else to leave out (task 114).
- **The release after 0.6.1-alpha.149** is collected on `fix/git-policy-cli-a-filled-build-folder-stays-small`;
  `chore/git-policy-cli-the-accepted-parts-after-149` is its older state and gets brought up to it.
  That older state had its whole run on 2026-12-27 at 23:39:
  16,025 of 16,042 tests passed.
  Of the red ones thirteen need what a bare rented machine lacks,
  two of them manual pages,
  and four were true and are mended on the collecting branch.
  Its ZFS suite ended at 23:46 with 141 of 145:
  - two guest tests of a removal that was cut off (task 321) fail at their first step,
    because the root handler finds no slot identity record;
    a writer looks for the reason on `fix/git-policy-cli-a-removal-finds-its-slot-identity`;
  - a try of the commit service to settle an unfinished add never came (task 325),
    for the second time and with its first mend in place;
    a writer is on it on `test/git-policy-cli-the-held-try-always-comes`;
  - one test asked for a line about the `diff` grant that an ordinary add no longer prints;
    the test says so now.
- **The second read of that release** (task 341) ended at 23:21 on 2026-12-27.
  Each fault was looked up in the code before a repair began.
  On the collecting branch since then:
  the four small ones,
  the put-back of a merge that was cut off,
  and the index lock a Git outside a container is writing.
  With a writer each:
  a saved merge that is made again loses a deletion the person had not committed;
  a merge killed early keeps the person's edits out of the files while a lock stands;
  a held commit lands without the file it took back;
  a removal that was cut off and is typed again later destroys work written in between.
- **The release gate** runs with the project's own `podman` (task 323,
  on the collecting branch).
  It has never asked pwsh:
  the test that hands our printed words to every shell passes when a shell is absent,
  and the gate's machine has no pwsh (task 342,
  with a writer on `feat/git-policy-cli-the-gate-runs-with-our-podman-in-front`).
- What is left before that release:
  join the open repairs,
  `main` once more,
  a compile,
  then a whole run and a ZFS suite side by side,
  the gate,
  the release and the install.
  The lint check of a push exempts nothing of the wrapper any more
  ([the owner's decision](../decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md)),
  so a file over the limit of lines or a loop between folders turns `main` red.
- **One command tries a worktree of the wrapper on a rented machine** (task 336)
  is on `main` since 2026-12-27 22:50:
  `pants --no-pantsd run //package/git-policy/cli:native.rented.try`.
  Its first whole run called tests "now passing" that had not run,
  because the package did not compile;
  the next release mends that line.
- **The root half of the next release** needs one touch of the owner's security key:
  ask first,
  then start one script ([the runbook][sudo-touch]).
  Afterwards run `doctor`,
  look into the audit log for refusals of the profile `zed`,
  and make one real add:
  that would have shown the fault of alpha.148 at once.
- Repairs in the installed release that close with one real use each:
  - an untouched copied file holds no landed worktree (task 244);
  - a typed push asks the remote again when the service moved it meanwhile (task 258);
  - a landed worktree stays only when another unfinished branch was built on its tip,
    and the line names that branch (task 252);
  - the service lands a held commit by itself once its lock is gone (task 259);
  - a dead empty index lock holds no commit (task 246,
    issue 7289);
  - another session's commit no longer refuses the copy of an add (task 213);
  - an add typed again after a kill takes its claim from the commit service (task 282),
    and a killed add that went back runs again (task 287);
  - two commands that meet one saved merge finish it (task 298);
- To measure with the installed release:
  - how long build folders wait to be filled (task 121):
    before,
    348 fillings waited 367 s at the median;
    each has a line of its own in the timing log now;
  - how long adds take and how many made no clone,
    from the new fields of the timing record (tasks 114 and 265):
    before,
    the search for the leave-outs took 18.3 s at the median of 834 adds.
- alpha.148 is installed for the account since 2026-12-26 18:59 and as the root handler since 19:01.
  ZFS suite 135 of 135;
  two second readers found no order of events that loses work.
  A control of the delegated account fails on every machine at Beam,
  whose kernel does not let an account read `/sys/kernel/btf/zfs`;
  at Google it passes.
  Until 19:44 every new worktree became a plain checkout without `node_modules`,
  because AppArmor refused the root helper its new folders;
  the rules are loaded,
  and adds are ZFS clones again
  ([the record](../troubleshooting/git-worktree-add-makes-a-plain-checkout-because-apparmor-stops-the-root-helper.md)).
  An add at 19:47 took 16 seconds,
  with `node_modules` in 256 packages;
  removing one took 3 seconds.
- Real use of alpha.148 until 2026-12-26 23:44
  ([the page](../../package/git-policy/cli/doc/which-repairs-real-use-of-0.6.1-alpha.148-has-shown-2026-12-26.md)):
  a build folder is filled in 23 s at the median after a wait of 9 s
  (before:
  367 s in all),
  an add takes 47.6 s at the median over 98 adds,
  and seven repairs are shown at work.
  Two things failed:
  - the leave-out list (task 254) was used by no add,
    and asking the pool for it cost each one a second.
    Measured on the real pool it cannot pay:
    the changes of two minutes are 2,748 objects and 3 seconds of questions for each side,
    those of two hours 113,697 objects and 96 seconds,
    where the walk it replaces takes 5.9 seconds.
    So it is taken out whole on `perf/git-policy-cli-the-list-of-leave-outs-pays-or-goes`,
    about 9,800 lines,
    with a page of what was tried;
    joined for the release after `0.6.1-alpha.149`;
  - two fillings ended with "Too many open files" at 22:33 and nobody came back to them (task 317).
    Mended and read on `fix/git-policy-cli-the-service-never-runs-out-of-open-files` (`a62792a1b73`):
    fillings share a bound and wait,
    a filling that still meets the error is tried again,
    and the service takes its hard limit.
- **The steady load of the disk** (task 160),
  measured on 2026-12-27 from 00:07 to 00:27:
  74% busy at the median with 104 MB/s read and 24 MB/s written;
  fillings of build folders add 10 points while they run,
  in one sample of nine.
  The largest single reader is `cargo-shadow lean run` (36.7 MB/s):
  a pass does its useful part in 21 seconds,
  then reads 4,806 folders for half an hour and finds nothing,
  and starts again a minute later.
  Mended and read on `perf/cargo-shadow-the-steady-cleanup-reads-only-what-changed` (task 319):
  folders that did not change are remembered,
  one walk instead of two,
  and a pause of nine times the pass's cost,
  a quarter of an hour at most;
  a pass over 5,000 unchanged folders opens 5,027 files instead of 110,024.
  On `main` since 03:43 (`2a88c62896b`,
  1,782 of 1,782);
  `0.1.5-alpha.70` is installed since 03:59,
  and what its next passes read is written down since 05:10 (unit `lean-reads-6360`).
  Its tests run inside the user's service manager
  (`systemd-run --user --scope --property=Delegate=yes`),
  or the leftover group is red.
  One test that starts a TypeScript counter was red in two of three whole runs on a rented machine
  and nobody knows why.
  The Pi starter read every finished run again at each start (108 MB) and one run's whole feed three times a second;
  since 03:26 the finished runs are remembered one by one (`f7f0d45b43c` on `main`).
  It landed before its tests had run,
  by a fault of the landing script:
  239 of 249 test files are green as an ordinary user on a rented machine,
  and the ten others fail in the same number with and without the change.
- **Git's untracked cache goes on listing a folder that holds nothing new** (task 320),
  seen on 2026-12-27 at 00:52 and repeated with Git 2.56.1;
  a new file is always seen.
  Read on `fix/git-policy-cli-a-stale-untracked-cache-refuses-nothing` (`893898bea81`),
  with the page:
  before a refusal our tools ask `git ls-files` about the listed folders only.
  The part of `mvm` lands with the Windows base,
  the wrapper's with the held commits.
- **An index lock whose writer was killed half way** (task 322) held every commit of the main checkout
  on 2026-12-27 from 01:59:30 to 02:05:23:
  `pi-plugins-refresh` killed its `git status` at 30 seconds,
  and 262,144 of about 10,300,000 bytes stayed in `.git/index.lock`.
  Moved aside by hand after no process had it open.
  The caller asks a command to end before it kills it and lets `git status` take no lock,
  on `main` since 02:13 (`775bba9ad54`).
  The wrapper clears such a lock on proof
  (no process has it open,
  no living Git stands behind it,
  and its bytes are no whole index),
  read and joined for the release after `0.6.1-alpha.149`.
- Where an add spends its time:
  walking the folders 16%,
  the Cargo part 14 to 17%,
  `git ls-files` 13%
  (`keep/add-shares.ts` in this work's scratch folder prints it from the timing records).
- What the first adds of alpha.148 showed.
  Three changes close what that showed,
  for the next release:
  - the plain way brings the ignored files too (task 305,
    `fix/git-policy-cli-the-plain-way-brings-the-ignored-files-too`):
    read,
    whole run and ZFS suite green,
    joined.
    2,380 entries are copied in 1.4 seconds,
    the 52,671 cache entries are left out,
    and a kill leaves the rest to the next add;
  - root says why it does not answer,
    and `doctor` knows it after an install (task 306,
    `fix/git-policy-cli-root-says-why-it-does-not-answer`):
    read,
    whole run green,
    its control on a real pool runs with the next join.
    The readiness record keeps its form,
    because the account's half and root's half are never installed at the same moment.
    It changes root's half;
  - the ZFS suite runs under the workstation's AppArmor rules,
    which get a home in the repository (task 307,
    `test/git-policy-cli-the-zfs-suite-runs-under-the-apparmor-rules`).

  39 marks stand for the cut-off adds alpha.147 swept without one,
  and `doctor` names 22 missing folders instead of 31.
  Left to do:
  measure fillings and disk use after a day.
- **The next release (`0.6.1-alpha.149`) is joined** on
  `fix/git-policy-cli-root-gives-its-reasons-and-is-tested-under-apparmor`
  (`62a1fcfd102`,
  with `main` of 2026-12-27 02:38).
  It holds:
  - a command at an unmounted worktree asks for the mount back or refuses in one line,
    and a shell left below the mount enters the mounted worktree (task 303);
  - files written into the bare folder are kept,
    named and mounted over (task 304);
  - the plain way brings the ignored files too and keeps files that stand (task 305);
  - root says why it does not answer (task 306),
    and the ZFS suite runs under the AppArmor rules (task 307);
  - a removal waits while the pool still writes (task 294);
  - no loop between two folders of the sources,
    and no linter finding but 22 files over the limit of 300 code lines (task 285);
  - the ZFS suite makes its archive machine first,
    takes any provider and ends its machines (task 308).

  Whole run on 2026-12-27 at 02:18:
  15,896 of 15,919 green,
  22 of the rest always red on a bare machine,
  one red by a made-up process number in the test (mended).
  ZFS suite on the last piece at 02:04:
  145 of 145.
  A last reader found no lost file or commit and eight points
  (`keep/last-read-of-release-149-2026-12-27.md` in this work's scratch folder until the release is out):
  four are mended;
  a killed removal typed again after a reboot or killed a second time
  is written since 02:47 on `fix/git-policy-cli-a-killed-removal-finishes-after-a-reboot`,
  and a file written below it meanwhile and the kernel gate of its absence proof follow (task 321),
  for the release after.
  The gate failed four times between 02:47 and 03:13 and was right:
  the ZFS suite's single `create` step,
  through which the gate makes its machines,
  named itself as the process its machine ends with (task 308),
  so the next `mvm` command deleted the machine under the gate.
  Mended on the release branch.
  The gate is green on it since 03:48:
  15,918 of 15,918 in the containers,
  4,105 of 4,105 on the second machine,
  29 minutes.
  The ZFS suite of 02:40 gave 143 of 145:
  the leave-out list's own test,
  which goes with the release after,
  and one held try that never came,
  after about 25 green suites (task 325).
  Two more starts ran no test (task 327);
  it runs again since 03:48 (`zfs-149-6360`),
  and `release-149-6360` lands and publishes when it is green.
- **One gate for two changes of another session** (task 323):
  `podman-shadow` in front of the gate's containers,
  and rented machines without the environment launcher
  (`refactor/git-policy-cli-container-tests-rented-machines-without-the-launcher`).
  An agent runs it since 03:37;
  the second is merged here when it is green.
  Then the install for the account
  and the owner's touch for root's half.
- **`podman-shadow` in front of the gate's containers** (task 323).
  The session "Non-secret type for cd paths" has it on `main` since 2026-12-27 02:29 (`3f72a8ece84`),
  linked nowhere.
  After the gate of `0.6.1-alpha.149` is green without it,
  its container part runs once more with a folder first on `PATH`
  whose `podman` is a link to `package/podman-shadow/cli/target/release/podman-shadow`,
  so a red names the shadow;
  that session gets the result.
  The environment launcher has since been deleted,
  and the rented machines prepare without it.
  The branch that takes `package/environment/launcher` out of the rented machines comes from there too,
  and goes through the same run.
- ZFS suites starve each other at Google:
  one suite runs for a whole join,
  never one for each branch of it.
- A version with a guard taken out is made only inside a rented machine.
  On 2026-12-26 from 22:27 to 22:37 a worktree of task 312 held one for a red proof
  and used that `mvm` for real:
  it ended at least seven machines of live runs at Beam.
- **Held commits** (task 268) get a release of their own after `0.6.1-alpha.149`.
  **alpha.148 has these faults too**:
  the second commit of one file is told "made and held" with exit 0
  while its change is only in the working file (task 310),
  and a typed merge that meets only a branch lock can be dropped by a later command.
  All pieces and the state of `0.6.1-alpha.149` are joined on
  `fix/git-policy-cli-two-held-commits-of-one-file-both-land` (`82bfeda66f5`,
  2026-12-27 02:51),
  with every point of four Claude Sonnet readers mended.
  A held merge conclusion lands as a merge;
  that branch alone was green in a whole run (15,888 of 15,912,
  the rest always red on a bare machine).
  The join is being checked by words since 02:52 (unit `held-join-5-6360`).
  Two authors work on it since 02:57:
  one on the red proofs that are still missing,
  one on why the test of a pull behind a held commit is red now and then,
  on `fix/git-policy-cli-a-saved-merge-waits-while-its-branch-is-locked`.
  After that:
  join the open-files repair,
  join both,
  the open-files repair,
  the end of the leave-out list and the stale-cache check;
  a fresh writer untangles nine folder findings,
  one loop of files and 16 long files as a pure move;
  whole run,
  one ZFS suite,
  a fresh second read of the mends
  (it asks why `PutBackEnding::PathsWait` refuses with `began: true` when an index lock arrives midway),
  the gate and the release.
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
  it has no file over the limit of code lines any more,
  and the lint check of a push exempts none of its findings.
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
- Two small leftovers of issue 7138:
  an add whose restore made or removed a folder is always kept,
  and the wait for a slot record takes 30 seconds when the root store cannot be read.
- The push check of `main`.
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
- IDE inspections:
  no tool row provides `rust-analyzer`.

### Pi driver and Pi

- **Make the Pi driver tests pass on GitHub** (task 129).
  The last known red case was mended on `main` since 2026-12-25 08:49:28.
  Closes when a GitHub run after that commit names no case of `package/pi-shared/subagent-driver`.
- `advisor` tool issue 7293:
  a subagent that asks from a script gets a review of its own work since 2026-12-26 01:20.
  Closes after one real use in a session started since.
- Beam test results (issue 7132).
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
- Daily update failures (issues 7118 and 7119).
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
- **Reach and change Google's machines without `gcloud`** (task 247).
  On `main`,
  with a test that counts the programs one whole `run-commit` starts.
  Its own tunnel asks again while Google does not know a new machine yet,
  on `main` since 2026-12-26 22:10 (`addece17b7a`).
  Closes after some ordinary runs without `gcloud`.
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
  The dev tools stand in its Linux base since 2026-12-26 22:54 (`bdaa7644866`):
  every bake starts from the Ubuntu image Canonical offers now,
  takes 467 s beside the runs,
  and the tools step of a run went from 24 seconds to none.
  `run-commit` in a Windows machine is on `main` since 2026-12-27 06:41 (`2f07aaba732`);
  its fetch of the checkout takes about 200 s in each run,
  so a kept checkout is the next piece of work there.
  A long command runs to its end and speaks as it goes,
  on `main` since 2026-12-27 02:10 (task 314).
  The base of the Windows machines with the dev tools stands since 2026-12-27 03:32 (task 315):
  baked in 571 seconds,
  a machine from it in 36,
  and Git,
  Node,
  `pnpm`,
  PowerShell 7,
  Cargo and nextest answer in it.
  What bakes it is on `fix/mvm-cli-the-windows-base-bake-starts-from-any-folder`.
  Before it lands,
  the script that opens a guest must hand on its output while it runs
  and write no password into a file on that computer:
  as it stands a command of more than a minute would count as never started,
  and no test saw it,
  because the stand-in runs no PowerShell.
  `run-commit` in a Windows machine (task 316) is written on
  `feat/mvm-cli-a-commit-runs-in-a-windows-machine-under-hyper-v`;
  its red proofs and its first real run are left.
  The shared SSH connection to a host outlives the command that opened it (task 324):
  tried for real on the Mac,
  and it lands since 03:41 (unit `land-kept-host-connection-6360`).
  Then a kept template for the second run,
  in the order of [the plan][windows-mac-plan] ([evidence][windows-mac-evidence]).
  `auto` knows both computers on `main` since 2026-12-26 18:01 (`7d14c473234`),
  tried for real on both.
  A job that asks for a Windows screen goes to the Windows computer first,
  on `main` since 19:04 and tried for real.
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
  The dev tools stand in its Linux base,
  on `main` since 2026-12-26 23:05 (`838a6eaa0ab`).
  Left:
  the base of the Windows for Arm machine without a click.
  Pictures of a Windows for Arm machine are on `main` since 2026-12-26 13:39 (`c453b37ff54`):
  QEMU writes them,
  the Mac's own `sips` turns them into PNG.
  Pictures of Linux and macOS machines are on `main` since 2026-12-27 03:33 (`6db7b5a360b`):
  a macOS machine shows no window,
  a Linux machine has a display,
  and with it a window of UTM,
  only when it was made with `--screen on`.
  A machine without a network is refused with the reasons recorded in
  [`mvm-on-the-windows-computer-and-the-mac-evidence.md`];
  UTM may be closed and opened again when it hangs and no machine runs.
- **Both computers answer `mvm` from a normal shell** since 2026-12-26 17:57:
  the AppArmor rules are in ([why][apparmor-hosts])
  and `~/.config/mvm/hosts.jsonc` names the Windows computer for `hyper-v` and the Mac for `utm`.
- **Some deletes at Google are asked only once** (task 333):
  those of machines and disks are asked again since 2026-12-27 05:18,
  those of images,
  snapshots,
  routers and network parts are being changed since 05:57
  on `fix/git-policy-cli-the-gate-starts-the-podman-a-run-may-use`,
  a branch whose first change has landed.
  The ZFS suite keeps a finished build when only its machine is not confirmed gone (task 327)
  on `fix/zfs-request-a-built-archive-is-used-though-its-machine-stays`;
  one of its new checks was red twice at 05:38.
- **The push run of `main` of 2026-12-28 00:25** is green in every job that ran,
  the Hyper-V tests (task 329) and the UTM base (task 339) among them.
- **A command that never starts at Beam** (issue 7333,
  task 340) is sent once more:
  on `fix/mvm-cli-a-command-that-does-not-start-at-beam-is-sent-again`,
  back with its author for three points.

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

- The owner restarted this computer on 2026-12-28 at 02:55:54,
  before `0.6.1-alpha.150`.
  At 03:19 the owner's key touch rotated the silent system journal
  and loaded [the `fdinfo` rule of the `git` profile][fdinfo-rule].
  Why that journal was silent is found and reproduced,
  and [its page][silent-journal] has a remedy tried in a guest;
  it is not installed on this computer.
- Open before `0.6.1-alpha.150`,
  all of it on `feat/git-policy-cli-one-workflow-tests-and-publishes-the-wrapper` or a branch beside it:
  - The tests of the finished wrapper at GitHub.
    Run 52262017942 had 8 of 16,067 red.
    They no longer start `timeout`,
    because [the one of Ubuntu 26.04 differs][rust-timeout].
    An author works on the ones still red,
    in the worktree of this branch,
    after merging the collecting branch into it.
  - `fix/git-policy-cli-a-filled-build-folder-stays-small`,
    the collecting branch of the release,
    holds the merge that waits again for a lock,
    the held try that always comes and the mounted worktree that is never called unmounted.
    The whole run of 2026-12-28 04:34 on it had 16,070 of 16,093 tests green.
    Six red ones are source rules those joins break,
    and the packages beside the wrapper did not compile because the machine's disk was full;
    an author works on both in that worktree.
    The other red ones miss something on a bare rented machine,
    `pwsh` or manual pages for example.
  - [The one publishing workflow][one-workflow],
    built by four authors since 03:27:
    an alpha of the wrapper needs its own tests
    (`feat/crate-release-an-alpha-of-the-wrapper-needs-its-own-tests`),
    the release check as a callable workflow
    (`feat/git-policy-cli-the-release-check-runs-at-github`),
    the ZFS suite as another
    (`feat/zfs-request-to-openzfs-kernel-device-the-add-suite-runs-at-github`,
    which also removes the two `probe-*.yml` workflows),
    and the choice of a machine by the entire run
    (`fix/monorepo-task-core-exec-a-namespace-machine-is-judged-by-the-entire-run`).
    After them:
    call both workflows from `cargo-publish.yml`,
    and let the next release's preparation name the red tests of the last check.
  - With the owner's next touch of the key,
    asked in one sitting:
    the root half of that release,
    and the drop-in of [the silent journal's page][silent-journal],
    section "Mount /var/log before the flush".
- After `0.6.1-alpha.150`:
  an ignored file that came with a worktree and was never changed keeps no finished worktree,
  also when `main` has deleted that file since (task 354).
  Until then such a worktree stays for good:
  nine did on 2026-12-28,
  each for one file a Qt build writes.
  Claude chose this without asking,
  because the owner's [answers on waste][waste-answers] say that some routine data loss is expected
  and is not a reason to ask.
  A worktree still in use keeps its copy,
  and a file changed after the add still keeps the worktree.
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
[one-workflow]: ../decision/the-git-wrappers-release-check-runs-at-github.md
[fdinfo-rule]: ../troubleshooting/apparmor-git-profile-denies-fdinfo-so-gh-fails-in-a-zfs-worktree.md
[waste-answers]: ../decision/owner-answers-of-2026-12-28-on-waste.md
[silent-journal]: ../troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md
[rust-timeout]: ../troubleshooting/uutils-timeout-refuses-an-argument-that-is-not-utf-8-and-ends-with-124-after-a-kill.md
[tmpfiles-clean]: ../troubleshooting/systemd-tmpfiles-cannot-empty-a-folder-its-owner-may-not-write-to.md
[macos-cancel]: ../troubleshooting/github-actions-cancels-a-macos-job-that-gets-no-machine-within-fifteen-minutes.md
[git-push-defect]: ../troubleshooting/git-push-dry-run-with-push-options-ends-without-a-word.md
[misuse-survey]: ../planning/misuse-shapes-across-what-we-ship-and-what-to-harden.md
[dirty-main]: ../decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md
[writer-runs]: ../agent/how-sonnet-5-6-does-as-a-writer.md
[apparmor-hosts]: ../troubleshooting/apparmor-ssh-refuses-mvms-host-connection-log-and-utm-keys.md
