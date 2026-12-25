# Handover for mvm, Git, Pi, chromapm and the shadows

## Scope and what this work is for

Codex owns the [assigned areas and their relevant older issues][ownership].
Prioritize active breakage and risk to work.
The areas are `package/mvm` and its MCP integration,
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
jams come first:
the owner wrote on 2026-11-10,
"Prioritize fixing the jams and release jam fixes asap.",
and a release carrying a jam fix goes out on its own as soon as its gate passes.

This page holds open work and current state only.
Landed work stands in the package docs (`SPEC.md`,
`README.md`,
`DESIGN.md`),
in `doc/decision/`,
in `doc/planning/cli-git-*.md`,
in `doc/troubleshooting/` and in the lane evidence files `doc/handover/cli-git-*.md`.
The append-only log that preceded this page ends at commit `e10b8186bc`;
`git show e10b8186bc:doc/handover/cli-git-rust-implementation.md` prints it.

## Current state at 2026-12-25

- **Git wrapper.**
  Release `0.6.1-alpha.144` is installed for the account and as root handler.
  `MINIMUM_GIT_VERSION` is (2,
  56, 0) in `git_version.rs`;
  this computer still has Git 2.56.1,
  while Arch has 2.98.0 since 2026-12-22.
  Release `0.6.1-alpha.139` was tested with 2.98.0 at Google.
  Once this computer has 2.98,
  `MINIMUM_GIT_VERSION`,
  `README.md` and `SPEC.md` move to it in one commit (issue 7252).
  No TypeScript is left in `package/git-policy` on `main` since `cae6a8f3166`.
  The [current Rust port](../planning/git-wrapper-rust-port-current-work.md) stands there.
- **Wrapper gate.**
  It runs on Google Cloud with eight processors and 32 GiB,
  has the Btrfs controls,
  and Google deletes its machine by itself after a time the gate names.
  While the gate of a release runs,
  `main` gets no wrapper code that gate did not see:
  the release refuses otherwise.
- **The wrapper's state folders.**
  The service removes the state folders of worktrees that are gone
  and owe nothing:
  18,056 of 19,323 on a copy.
  The first cleaning of the real folder starts a minute after the release's service does
  and takes about 39 minutes.
- **The wrapper's new measurements to watch.**
  A push whose commits change a large ordinary file starts no `git-lfs`:
  typed pushes of `SPEC.md` took 4.6 to 5.6 seconds with it and 15.6 to 32.3 without
  ([the runs](../agent/how-sonnet-5-6-does-as-a-writer.md)).
  The service's line about a push names its steps and why `git-lfs` ran,
  for the 63 slow pushes recorded in
  [what a slow push costs][slow-pushes].
- **`podman-lean`** `0.1.0-alpha.2` runs each hour by its own user timer,
  enabled on 2026-12-24 at 20:05.
  **`cargo-shadow`** `0.1.5-alpha.66`,
  without its Podman part and with the working `cargo fetch` of issue 7213,
  is installed since 2026-12-24 at 21:10.
  Issues 7277 and 7213 close when both have been seen in use.
- **`mvm`** `auto` is the combined provider of this computer,
  Beam and Google Cloud;
  AWS is being built.
  The dev-tools images are on `main`
  ([the plan](../planning/mvm-default-images-carry-the-repositorys-dev-tools.md)).
  Google Cloud holds its first image since 2026-12-23,
  and no Beam template has reached 24 hours yet.
- **Pi.**
  The stale-context crash fix is live;
  Vercel Token Pass is installed,
  and the owner adds its key with `/login vercel-token-pass`.
  Who writes and who reviews:
  [DeepSeek writes and Sonnet reviews](../decision/deepseek-writes-and-sonnet-reviews.md).
- **Open checks of installed repairs.**
  7019,
  7155,
  7191,
  7243,
  6556 and 7213 have not been met since their repair;
  6996 was met again on 2026-12-24.
  The four answers the owner gave on 2026-12-24 stand in
  [their record][owner-answers-2026-12-24].
- **Machine state.**
  The clean of `~/temp` works since 2026-12-23T15:27:12-05:00
  ([why it did not](../troubleshooting/systemd-tmpfiles-cannot-empty-a-folder-its-owner-may-not-write-to.md)).
  The home drive filled up on 2026-12-23;
  its causes and the build-folder cleanup are in
  [their page](../../package/cargo-shadow/cli/doc/why-one-day-makes-thousands-of-build-folders.md).
  Dependabot alerts 109 and 110 (`tokio` 0.2 in
  `package/fy/cli-rust/tests/runner-registry-prefetch/Cargo.toml`)
  were dismissed as tolerable risk:
  that crate only prefetches a test fixture's `tokio` 0.2 for offline tests,
  and nothing ships or runs it.
- **Filings ready for review:**
  `ivpn/desktop-app#719` with pull request `#720`,
  and `evilsocket/opensnitch#1727` with pull request `#1728`.
  A maintainer's reply is the owner's to answer.
- **Unchanged from earlier:**
  branch `fix/a-value-under-the-empty-key-can-be-read-and-deleted` stands unmerged on `origin`;
  `@monochromatic-dev/type-guard-core` is not on npm;
  the unit `github-refusal-watch-20261218`
  (see [what to check after the owner's next reboot](what-to-check-after-the-owners-next-reboot.md)).

## Open work and what blocks it

The session's tasks are below in plain words,
with the branch and the next step where known.
Task 200 is finished:
file-enforcer `0.1.4-alpha.13` landed in `0f08ca03586`,
and `chromapm.lock.json` names it.

### Git wrapper and its gate

- **Release and install `0.6.1-alpha.145`** (task 198).
  Branch `perf/git-policy-cli-test-helpers-carry-no-debug-information-of-what-they-use`
  (`f5a170a8bba`, 2026-12-25 07:45) has joined `main` (07:04),
  #147, #315 relink, #146, #186, #155 large files and #188 service log.
  The suite at 07:34 had 15,123 of 15,446 green;
  11 were red that had been green before:
  8 large-file tests and the leftover folder,
  upkeep twice, and one line of a delivered push (red once, green in three repeats).
  Still to join: #133, #179 (after its data loss is mended),
  #184 and #185, #187, #189, #145, #168,
  and five refusals of forbidden-strings.
  Then the gate, the ZFS suite, `//package/git-policy/cli:native.release` with `--commit`,
  and install for the account and root.
- **Mend what the reviews of alpha.143 found** (task 134).
  Both parts are done and read;
  land after alpha.143.
  PKS `f50f53fb289`,
  SWP `34d52cc9015`.
  Left:
  the command's own pass still shares 8,192 entries over its roots
  (`abandoned_locks.rs`);
  short object names (`object_abbreviation_pack_index.rs`) still fail on an unreadable index beside good ones;
  a sweep that keeps everything says nothing.
- **Mend four lint errors of the wrapper on main** (task 197).
  Two folder descriptions were mended on main in `e2af1ce22c8`;
  two max-lines are exempted until the crate split.
  Done when a GitHub lint of `main` after that is green.
  Added 06:44:
  twelve findings in three files of `monorepo-task/core-exec` from the test runner
  (`keep/lint-of-hanging-test-file-2026-12-25.txt`).
  Run `the-test-runner-passes-the-linter` since 06:45 on
  `fix/mvm-cli-a-test-file-that-hangs-is-ended-and-named`,
  then land.
- **Shorten what the gate does before its first stage** (task 92).
  Measured in `rg-r22` on 2026-12-24 (09:19:43 to 09:31:09):
  local build 66 s,
  `mvm` listing before the machine is made 74 s,
  machine 44 s,
  packages and tools 90 s,
  podman pieces 65 s,
  checkout 100 s,
  `pnpm install` 58 s,
  crates 23 s,
  gate program 154 s (written on `feat/git-policy-cli-the-gate-machine-gets-its-program-ready-built`).
  Look at:
  checkout beside the preparation,
  packages apt still installs baked into the dev tools image,
  one listing instead of two.
  Starts after that branch is read,
  because it changes the same script.
- **A call to a machine at Google takes as long as its command**
  since 2026-12-24T18:22-05:00,
  where it took 12 to 16 s before.
  The gate makes about a dozen before its first stage;
  the next gate shows what that saves.
- **Say that a push runs when another waits for it** (task 95).
  Seen 2026-12-24T10:02:20:
  while the service pushed `bd398cd` (27 s),
  plain git said of the queued `98e63c5`
  "no service has looked at this repository since the record was written".
  Run `a-waiting-push-says-what-it-waits-for` since 09:26 (55 minutes),
  branch `fix/git-policy-cli-a-push-that-waits-for-another-says-so`
  from `afc8c206687` of the joined next release.
  Then read,
  join `perf/git-policy-cli-test-helpers-carry-no-debug-information-of-what-they-use`.
- **Compare a landed worktree where its work went on to** (task 96).
  Branch `fix/git-policy-cli-a-landed-worktree-is-compared-where-its-work-went-on-to`.
- **Let a saved merge land on a moved branch** (task 133,
  issue 7290).
  Branch `fix/git-policy-cli-a-saved-merge-lands-the-commit-that-was-typed`
  (`ad2859b8ca7`,
  does not build yet).
  New part read 09:16:
  a waiting merge can be given up (`update-ref -d`) or landed by hand,
  and the help says no waiting line.
  Given back:
  `merge --continue`,
  `--abort` and `--quit` skipped the recovery;
  a failed question deleted the record like a missing name;
  the record went although the side name stayed.
  Run `a-saved-merge-builds-and-forgets-nothing` since 09:16.
  Then read,
  join the test-helpers branch.
- **Let a large merge from losing to small commits** (task 179).
  Branch `fix/git-policy-cli-a-merge-leaves-no-markers-in-files-nobody-edited`
  (`a6f772d0634`):
  a commit writes only its own line-ending corrections and nothing else,
  also when it concludes a merge or a cherry-pick;
  a merge refuses before it writes markers into a file nobody edited.
  Read again 08:56.
  Run `a-commit-writes-no-file-its-last-round` since 08:56:
  the old bytes need not be an object,
  no record file for nothing,
  fewer Git processes for stale paths,
  red proofs,
  cost,
  the whole set of checks.
  Then join the test-helpers branch.
- **Stop a cut-off worktree add from slowing every command** (task 135,
  issue 7291).
  Finished 2026-12-25 05:10:
  branch `fix/git-policy-cli-a-cut-off-add-is-not-tried-again-by-every-command`
  at `fd327d9d143`,
  joined with the release branch of alpha.144;
  85 of 85 ZFS guest tests,
  686 doctor and unfinished-add tests,
  311 source rules,
  Clippy,
  format and file check green.
  Handed to the integration run `four-finished-repairs-become-one-branch` as the fifth.
  After it task 146 can join.
- **Refuse Git in a worktree still being made** (task 146,
  issue 7300 family).
  Branch `feat/git-policy-cli-a-git-command-in-a-worktree-still-being-made-is-refused`
  (`59d4ed774e8`),
  joined into the test-helpers branch (`a0b57854556`):
  a Git command in the folder of a running,
  settling or failed worktree add
  is refused with one line that says which.
  Green at Beam (42 tests,
  311 source rules,
  both Clippy variants,
  placement).
  Red proof 2026-12-25 07:09 (`keep/red-refusal-3.txt`):
  without the three repairs exactly four tests fail.
  Done with the release (task 198).
- **Let a restarted worktree add wait for a busy copy** (task 147,
  issue 7301).
  Branch `fix/git-policy-cli-a-restarted-add-waits-for-a-copy-that-is-busy`
  (`7d2ed3245c8`),
  joined into the test-helpers branch (`a0b57854556`):
  a restarted add waits up to 8 s for a program in its first copy
  and otherwise finishes from that copy.
  Done with the release.
- **Record one worktree removal once** (task 186,
  issue 7318).
  Branch `fix/git-policy-cli-one-removal-of-a-worktree-has-one-record`
  (`fb2f958aff4`,
  joined into the test-helpers branch;
  `724d1961d94` adds only the three red commits and their restoration).
  Red proof 2026-12-25 07:23:
  with the three repairs taken out exactly 3 of 67 tests fail.
  Done with the release.
- **Keep the service log small and name no ref list** (task 188,
  issue 7320).
  Branch `fix/git-policy-cli-the-service-log-stays-small` (`234b28b31c0`):
  the service log is written straight to the file and moved aside when full,
  commands are named by twelve words,
  housekeeping left for later is said once,
  a gone instance's log goes.
  323 tests,
  both Clippy variants green;
  each repair taken out turns exactly its own test red
  (`keep/sl-proof.txt`,
  2026-12-25 07:39).
  Joins the test-helpers branch;
  done with the release.
- **Let a push look only at its own large files** (task 189,
  issue 7321).
  Branch `fix/git-policy-cli-a-push-asks-only-for-its-own-large-files`
  (`cad45d4a413`),
  read 09:10:
  Git names the new commits,
  the scan goes on past three seconds instead of falling back to `git-lfs push --all`.
  Measured cause:
  24 of 925 real pushes since alpha.144 ran out of the three seconds
  and then paid up to 135 s.
  Run `a-push-scan-blocks-nobody-and-is-measured` since 09:10:
  the scan off the service's thread,
  words a person understands,
  proof with a stand-in `git-lfs`,
  times beside alpha.144.
  Then join the test-helpers branch and correct issue 7321 with the numbers.
- **Let a fetched commit hold no landed worktree** (task 205).
  Run `a-fetched-commit-holds-no-worktree` since 09:07,
  branch `fix/git-policy-cli-a-fetched-commit-holds-no-landed-worktree`
  from the joined next release:
  a `FETCH_HEAD` line that came over the network holds no landed worktree;
  one from this computer does.
  Then read,
  join the test-helpers branch.
  After the release:
  the worktree of `test/pi-shared-subagent-driver-the-tests-pass-on-a-github-runner` must go.
- **Sweep the lock records with one service only** (task 159).
  Writer SWE finished 2026-12-25 04:13,
  read by the session:
  branch `fix/git-policy-cli-one-sweep-of-the-lock-records-at-a-time`
  at `2809cbee115`;
  merges cleanly with `096dbbb7d92`.
  For the release after 144.
  It did NOT explain the reads of issue 7307:
  19,000 read calls/s about 02:30 on threads `git-policy-work` and `cli-git-landed-`.
  Pi run `what-the-commit-service-reads-while-nobody-commits` looks for that.
- **Keep state of one run out of the kept run-commit template** (task 191).
  Open design:
  what one run leaves outside its checkout stays in the kept template and meets the next one.
  Three real cases on 2026-12-25:
  the checkout handed to `ubuntu` (two runs ended 125),
  `/usr/bin/git` changed for good,
  `/tmp/c.log` of root in the way of a run as `ubuntu` (07:51).
  Build output must stay (it makes the second run fast),
  system changes and `/tmp` must not.
  Smallest step to weigh first:
  a run gets an empty `/tmp` of its own.
  To be decided after task 161 has landed;
  measure what each way costs.
- **Take the next zone when one has no disk room** (task 175,
  issue 7312).
  On `main`:
  a zone without disk room and a region whose disk quota
  (`HDB_TOTAL_GB`) is full are passed over,
  each asked once;
  the whole `run-commit` test file was green at Beam 2026-12-25 05:17
  (`keep/land-disk-quota-3.txt`).
  The disk step stands in `run-commit-machine-option-disk.ts` (`7d5eb5e6ad6`).
  Close the issue when a real run printed
  "has no room for the boot disk;
  trying the next"
  and then ended well:
  grep that sentence in the logs of rented runs
  (none up to 05:18;
  `real-disk-room.sh.txt` does it).
- **Put the new Git at `/usr/bin/git` on rented machines** (task 204).
  Found 2026-12-25 06:49 with the wrapper's whole suite on a run-commit machine:
  576 of 15,396 tests red because the tests and the wrapper ask the real Git at `/usr/bin/git`,
  which is Ubuntu's 2.43 there (no `--ref-format`),
  while `mvm`'s tools put 2.56.1 into `/usr/local/bin`.
  Wanted:
  the dev tools recipe (`package/mvm/cli/src/dev-tools-recipe-tool-lines.ts`)
  makes `/usr/bin/git` the new one (`dpkg-divert` and a link),
  with a control.
  Waits only for the branch of task 164,
  which changes the same lines.
- **Let a worktree add start again for real** (task 97,
  issue 7264).
  Branch `fix/git-policy-cli-an-add-that-starts-again-compares-nothing-it-need-not`
  is joined into the test-helpers branch (it asks ZFS which objects changed).
  Measured with alpha.144 on 2026-12-25:
  an add cut off at 05:18 and started again at 06:44 took 3,917 s;
  it compared the untouched copy with a second one in one thread at about 3 MB/s,
  reading 14 GB,
  through the 15 worktrees that are plain folders in the main checkout.
  Done when a restarted add takes seconds with the released wrapper:
  repeat it once after the install.
  The slot `music-player-android-a-rescan-needs-no-second-list`,
  its clone and `cli-git-recovery-5971d18fc3d6ed46` still stand;
  this session tries the installed release on them and then removes them.
- **Keep images a new worktree already holds** (task 155).
  Branch `perf/git-policy-cli-an-add-does-not-write-again-the-lfs-files-the-clone-holds`
  (`91a9afa83fd`),
  read and joined into the test-helpers branch 2026-12-25 09:23:
  an add leaves the large files the clone holds;
  a leftover folder and the service's claim are recognized by device,
  inode and birth time.
  43,
  311 and 4 tests green at Beam (overlay) and Google (ext4).
  The eight reds came from `GIT_LFS_SKIP_SMUDGE`,
  which `mvm`'s run-commit exports to the command:
  the whole suite must run with `env --unset=GIT_LFS_SKIP_SMUDGE`.
  After the release:
  an add of the real checkout measured.
- **Ask Git once for the untracked files of an add** (task 156,
  issue 7264).
  Finished 2026-12-25 05:33 as far as it goes without ZFS:
  branch `perf/git-policy-cli-an-add-asks-git-once-for-the-untracked-files`
  at `a0bd1b76c91` (Git's own untracked cache counts),
  joined with `55436bbe87e54a69752338c94eb41cd45b762f29`,
  a guest test that prints how many listings a dirty ZFS add starts.
  The binary built;
  unit tests,
  Clippy and format not run.
  Goes into the second integration of the next release,
  whose ZFS suite gives the count.
- **Read an add that starts again in seconds,
  and the ordinary add** (tasks 114 and 121).
  Measured with alpha.143 on 2026-12-25:
  11 adds,
  median 171 s against 184 s over 109 with alpha.142.
  The leave-outs fell from 52 to 15 s (moves 1 to 2 s,
  the walk is what is left,
  9 to 200 s);
  `git checkout-index` 32,
  `git ls-files` 26,
  `zfsFinish` 23 and `git ls-tree` 11 are now the largest
  ([what each step costs](../../package/git-policy/cli/doc/what-the-steps-of-a-worktree-add-cost-after-alpha-143.md)).
  Investigation on Pi runs (`pi-what-the-git-steps-of-a-worktree-add-cost-6360`).
  Command:
  `node W/add-steps.ts <timing file> 60 0.6.1-alpha.144`.
  After alpha.143 is installed,
  also measure the write cycles and `index_before_lock_ms` again,
  and how often the source folder of a filling is stale
  (after a lock update or a profile change the first build compiles nearly everything).
  Not taken up:
  the package repair after the add has returned,
  because an agent builds as soon as the add ends.
  Two are being written:
  1,845 LFS images are no longer written again (about 30 s),
  and Git is asked once for the untracked files (about 11 s).
  Next in the same files:
  the size read of `git ls-tree` starts early (about 10 s).
- **Copy at once only what a new worktree needs** (task 176,
  issue 7309).
  Finished 2026-12-25 05:54:
  branch `perf/git-policy-cli-a-worktree-add-copies-no-build-folder-it-sets-aside`
  (`ef62bc079cd`).
  A file-by-file add leaves out a folder target beside a `Cargo.toml`,
  the commit service fills it from the source,
  in both Cargo layouts.
  Green on a Beam machine (92 and 53 tests of the touched modules;
  the 7 red ones are said to come from the machine and the release's gate must show them green),
  Clippy and format green,
  both controls red without it.
  Goes into the second integration of the next release.
  Not measured:
  files read and written by one add.
- **Make a worktree when a tracked link is missing** (task 157).
  Finished and read by the session 2026-12-25 04:40:
  branch `fix/git-policy-cli-a-worktree-add-goes-on-when-a-tracked-link-is-missing`
  (head `a181a8c7d6c`);
  88 of 88 guest tests with a real clone,
  401 of 401 unit tests,
  Clippy and format green;
  merges cleanly with `096dbbb7d92`.
  Waits for the integration branch of the release after alpha.144.
  Left:
  the refusal for a tracked folder that became a link or a file
  still comes after the worktree is registered.
- **Wait for a commit service that is only slow** (task 158,
  issue 7306).
  Writer SIL finished 2026-12-25 04:54,
  read 04:56:
  branch `fix/git-policy-cli-a-commit-waits-for-a-service-that-is-only-slow`
  (head `8382a597a71`),
  merges cleanly with `55436bbe87e54a69752338c94eb41cd45b762f29`.
  The service's connections run on a thread of their own;
  a silent service is looked at through its process,
  and a commit gives up only when it has ended,
  is stopped or is stuck.
  Tests that failed there fail on the base too (machine runs as root with Git 2.43):
  the gate of the next release decides.
  Waits for the integration branch after alpha.144.
  Left:
  the limits for connecting (5 s) and for writing the request (5 and 10 s)
  and a withdrawal still end without a look at the process.
- **Keep the clone route when a helper answers late** (task 163).
  Writer DLN finished 2026-12-25 04:21,
  read 04:56:
  branch `feat/git-policy-cli-a-worktree-add-returns-when-the-folder-can-be-used`
  at `52852ceba51`;
  no conflict with `main` or the release branch.
  For the release after 144.
  Open:
  resuming after the new refusal needs a ZFS guest test;
  three planning pages still describe the 100 ms bound
  (`doc/planning/cli-git-zfs-account-companion-cost.md`,
  `cli-git-zfs-start-probe-design.md`,
  `cli-git-shipped-limits-audit.md`).
- **Set a refused worktree clone aside at once** (task 168,
  issue 7310).
  Branch `fix/git-policy-cli-a-clone-that-is-given-up-is-set-aside-and-not-waited-for`
  (`47a3f25d24c`) finished 2026-12-25 09:22 by the last Sonnet writer,
  the deleting core read 09:25:
  a refused clone is set aside,
  the add goes on after 2.4 s;
  the commit service looks through it later.
  2,858 unit tests,
  41 guest tests one by one
  (one unreliable:
  `a_refused_settle_leaves_a_state_git_worktree_remove_clears`).
  Nine conflicts with the test-helpers branch:
  run `the-refused-clone-meets-the-next-release` since 09:26.
  Then read,
  join,
  guest suite before the release
  (its limits:
  `a_file_changed_in_a_clone_zfs_wrote_into_keeps_it` takes 785 s in a slow guest).
- **Keep a changed index from refusing the worktree copy** (task 213).
  The cause behind nearly every slow add on this busy checkout:
  an add records the live checkout's index and file facts and then takes the snapshot;
  a write in between makes the proof refuse,
  twice,
  and the add copies 56,000 files one by one (2026-12-25:
  22 and 11 minutes).
  Investigation `why-a-changed-index-refuses-the-copy` on Pi since 09:39 (reads only).
  Then decide the repair;
  build it after `fix/git-policy-cli-a-clone-that-is-given-up-is-set-aside-and-not-waited-for` has joined;
  release 145 only if small.
- **Let old lock records of Git commands go** (task 113,
  issue 7276).
  Boot `e044d6c2...` was named as over on 2026-12-25 at 01:1x:
  2,999 of 3,000 sampled records are of it,
  this system was set up after it (2026-11-16 20:32),
  and no record of it is newer.
  See the records go and measure an add before and after
  (1.4 million entries of a clone hold 565,000 of them).
- **Look for a missing Git object a second time** (task 124,
  issue 7280).
  On `main` 2026-12-24 21:37 (`87cb370251b`).
  Left:
  seen in real use after alpha.143 is installed
  (no "tree of HEAD is unreadable" beside landing commits),
  then close.
- **Let landed worktrees with untouched copied files go** (task 128,
  issue 7282).
  On `main` 2026-12-24 21:37 (`ab2caf6cce7`).
  Left:
  after alpha.143 is installed the 10 landed worktrees kept here by one untouched copied file
  must go,
  then close.
- **Two small leftovers of issue 7138** lose nothing:
  an add whose restore made or removed a folder is always kept,
  and the wait for a slot record in `add_proof_recovery_slot_cleanup.rs`
  takes 30 seconds when the root store cannot be read.
- **The push check of `main`.**
  Only its job "one status for this commit" names what failed.
  A full check of `3909b2ee04a`,
  started by hand on 2026-12-23,
  passed every part.
  A macOS check that ends as "cancelled" got no machine from GitHub:
  start only the failed jobs again
  ([why and how](../troubleshooting/github-actions-cancels-a-macos-job-that-gets-no-machine-within-fifteen-minutes.md)).
  `tsrs-filter` failed once on this workstation with empty output
  and passed eight uncached runs after that;
  the test now prints why the program did not start.
  Whether the push check has since been green is not proved here.
- **A release waits for a machine GitHub does not have** (issue 7263).
  Repaired on `main`;
  the issue closes when a real release was started again by it.
- **A release that publishes the commit the gate tested**,
  whatever `main` holds meanwhile,
  is written by the session "CI setup coverage and rule enforcement"
  (`feat/crate-release-cli-a-release-publishes-the-commit-that-was-tested`).
  Until that command is on `main`,
  the session does the same by hand:
  a branch at the release commit,
  and `cargo-publish.yml` started on it.
- **The defect of Git behind the refused push option**
  has [its page](../troubleshooting/git-push-dry-run-with-push-options-ends-without-a-word.md),
  with a tested patch.
  The owner answered on 2026-12-24 that a session prepares everything and the owner writes and sends the report;
  how to send it stands in
  [the runbook](../runbook/report-gits-push-option-defect-from-a-fastmail-address.md).
- **After a landing** check `git worktree list` for leftover `landing-checks-` worktrees.
  A busy clone can be held by a [Buildah overlay][buildah]
  with its mount outside the checkout.
- **Keep reducing the [repeat-build cost](https://github.com/Aquaticats/Monochromatic/issues/7129)**
  while keeping builds effective in every checkout.
- **IDE inspections.**
  No tool row provides `rust-analyzer` when an agent runs the IDE's Rust inspections.

### Pi driver and Pi

- **Make the Pi driver tests pass on GitHub** (task 129).
  The last known red case on GitHub (`drive-pi-subagent.unit.test.ts:1673`)
  is mended on `main` since 2026-12-25 08:49:28.
  Closes when a run of GitHub after that commit names no case of
  `package/pi-shared/subagent-driver`
  (runs are read once for everyone in
  `~/temp/agent/github-runs-asked-once-for-everyone-2026-12-25/keep/runs.txt`).
- **`advisor` tool issue 7293.**
  The `advisor` tool reviews the wrong conversation for a subagent that asks from a script;
  nobody is on it.
- **Beam test results (issue 7132).**
  Pi's second run finished;
  Codex verified the named tests and machine teardown and merged the branch
  at 2026-12-20T20:06:15-05:00.
  [The issue records the results](https://github.com/Aquaticats/Monochromatic/issues/7132#issuecomment-7898365741).
  The full Cargo test task reports incomplete coverage on Beam.
  The push check accepts that result and lists the unavailable tests.
  Leave the issue open until a subsequent Beam run gives a result for each package.
- **Check the next Beam name refusal.**
  The [registry checks](../../package/mvm/cli/doc/how-mvm-checks-guest-downloads.md)
  exercised the dynamic limit with a stand-in for issue 7150.
  Check the next real provider refusal without renting a machine just for the check.
- **A fresh run for verification.**
  Use a fresh run after driver changes because a running guard retains the source it copied at startup.
  Keep the [shared libvirt service][libvirt-daemon]
  independent of the lifetime of each Pi client.
  Keep using the [post-merge start][post-merge-start]
  after driver changes.
- **The nightly file index of `locate`**,
  the stopped-container rule,
  the test-build debug information and the Git report were answered on 2026-12-24
  ([the record][owner-answers-2026-12-24]).

### chromapm and the toolchain

- **Let chromapm install a program from a `.deb`** (task 183).
  Branch `feat/chromapm-cli-installs-a-program-from-a-deb`
  (read 09:37;
  reader of the inner archive is the catalog's tar library;
  refuses absolute paths,
  `..`,
  links outside,
  devices,
  setuid,
  zstd by name).
  Installed for real in a throwaway home:
  `session-manager-plugin` 1.2.936.0,
  a second install changes nothing,
  a deleted program comes back.
  Generated files were written here.
  Landing `chromapm-deb-route` since 09:38.
  Then release `0.3.0-alpha.16` (pattern `release-chromapm.sh.txt`),
  move the lock,
  install,
  and ONLY THEN the plan row (`keep/session-manager-plugin-plan-row.jsonc`)
  with `update -- session-manager-plugin`.
- **Let the daily update build and test elsewhere** (task 164).
  Must be on `main` before the daily update of 2026-12-26 00:37:39.
  Branch `feat/monorepo-task-core-exec-the-daily-update-compiles-nothing-on-this-computer`
  (`313a0f6145f`):
  Git 2.56.1 and OpenSSH 10.6p2 for the images of Ubuntu and CachyOS are built on rented machines
  (161,
  190,
  192 and 153 s),
  proved in fresh containers;
  a failed step fails,
  a dead build goes to the next provider.
  Run `compiled-programs-linter-and-readme` since 09:07.
  Then:
  read,
  land,
  one real Podman image here with a look for compilers,
  before tonight.
  Task 204 after it.
- **Let the daily update's failed steps and Pants' goal guard be seen** (issues 7118 and 7119).
  On `main` since 2026-12-20 16:09:18:
  a failed step files or comments one issue and the run ends with status 1
  after its other steps and landing;
  a package patched at an exact version is held before pnpm runs;
  a guard test fails on a Pants goal and target pair that cannot run.
  Issue 7118 closes after a night shows a failed step as an issue with a failing status.
  The December 21 run had no failed step and the logger check passed in 2.8 seconds.
  Issue 7119's cause is open;
  the next failure keeps its error text.
- **The daily update checks only what it moved** (issue 7117,
  closed 2026-12-23).
  Not decided:
  what a move of the TypeScript compiler or of a linter selects.
- **Let mvm fit the processors to each job** (task 181).
  The report is on `main` since 2026-12-25 08:18:33
  (branch `feat/mvm-cli-a-run-says-what-it-used-and-what-size-would-cost-less`):
  each run and run-commit prints what it used,
  what it cost
  and which size would cost less (`--no-run-report` turns it off),
  and keeps the newest records of each job.
  Left:
  1. see it once in a real run and read whether the advice is right;
  2. memory must follow processors for a compile,
     and a compiler killed for memory must be said
     (`--vcpus 16` at Beam gives 8 GiB and the build dies without a word);
  3. use the records:
     a job started again without a size
     takes the size that cost least so far.

### `mvm`

- **Replace a run-commit template whose disk is gone** (task 161).
  Branch `fix/mvm-cli-a-machine-made-for-one-command-has-an-end` (`736b1c51d3a`),
  read 09:10.
  Landing stopped 09:19:
  the test of a killed run on the kept template is red
  (`a-machine-made-for-one-command-has-an-end:476`),
  and six linter findings in `run-commit-core.ts`.
  Run `a-killed-warm-run-is-cleaned-up` since 09:22:
  merge onto `auto`,
  that case,
  a real `kill -9` at Google.
  Then land (`landMvmLinted`,
  prefix `kw`,
  `ktTests`);
  then tasks 177 and 191.
- **Keep no Beam template from a failed setup** (task 162).
  On branch `fix/mvm-cli-a-machine-made-for-one-command-has-an-end` (`66f0a06c073`)
  together with tasks 161 and 190:
  vanished template disk replaced (161),
  failed setup saves nothing (162),
  writable global Git configuration (190).
  Run `a-kept-template-stays-warm-and-whole` since 06:40:
  joins `main`,
  puts the save after a good command back,
  measures the disk copy,
  tests,
  one real round.
  Then `landMvmLinted`.
- **Give a run-commit command a Git configuration it can write** (task 190).
  On branch `fix/mvm-cli-a-machine-made-for-one-command-has-an-end` (`66f0a06c073`)
  with tasks 161 and 162.
  Run `a-kept-template-stays-warm-and-whole` since 06:40.
  Then `landMvmLinted`.
- **Keep fewer kept disks at Google,
  and end overdue ones** (task 177).
  Branch `fix/mvm-cli-kept-disks-at-google-go-when-their-day-is-over` (`73dc254ca99`),
  green at Beam on `f72ec2ced4f`:
  a kept disk goes a day after it was made,
  by any command that lists disks,
  in the background;
  near a region's limit no new disk is kept;
  when the limit refuses,
  the oldest unused one makes room.
  WAITS for task 161 to land (same three files conflict),
  then one round:
  1. merge `main`;
  2. in the real round at Google the expired disk was still there after two listings:
     find out why and show the removal for real;
  3. `MVM_GCLOUD_KEPT_DISK_LIFETIME_MS` acted on every disk of the account:
     on 2026-12-25 13:05 UTC it ended warm caches of the prefixes yd,
     aj,
     cg,
     cp,
     nx,
     tm,
     ye,
     fz,
     ig
     (caches only,
     no work lost);
     the override must reach only disks of the prefix that is typed;
  4. the red proof for the spared attached disk is not valid,
     repeat it on a green tree;
  5. linter,
     tests,
     README.
  Session:
     `google-kept-disks-their-last-round`.
- **Run a commit on a machine at Amazon** (task 207).
  Run `a-commit-runs-at-amazon` since 08:53,
  branch `feat/mvm-cli-a-commit-runs-on-a-machine-at-amazon`,
  prefix `ac`:
  `mvm --backend aws run-commit` without a kept template,
  with its promises,
  the report line and one real cheap run.
  Afterwards:
  the kept template image as its own task,
  then Amazon in the lineup of the combined provider `auto`.
  The [AWS design and what the account reported][aws-plan]
  stands in the plan.
  Round 1 starts after that landing.
  Its file of permissions is what the owner's steps for the sign-in are written from;
  the session tries first how much of the setup `aws` does after one `aws login`.
- **Offer Android emulators on a rented graphics card in mvm** (task 169).
  Branch `feat/mvm-cli-a-machine-with-a-graphics-card` (`dacc6997d81`),
  read 09:31:
  `--needs-vm graphics-card` gives a machine at Google with one L4 (`g2`) or T4 (`n1`),
  priced from the real list (machine with an L4 card 0.32 USD an hour,
  spot),
  and a refusal names who holds the card.
  Landing `graphics-card` since 09:33.
  Then for real from `main`:
  `keep/graphics-card-real-run.sh.txt`
  (card and `/dev/kvm` together:
  only `n1` with a T4)
  after 15:41 UTC or when session 1298572 gives the card back.
  Open:
  N1 machines have no price (their rows are named otherwise in the list),
  so an emulator machine is chosen without one.
  An Android emulator on a rented graphics card works at Google
  (Tesla T4 with KVM;
  `keep/one-android-emulator-on-a-google-graphics-card-report-2026-12-25.md`).
  A second trial with two at once runs:
  `two-android-emulators-on-one-google-graphics-card`.
  Then an option for the card,
  after the session "gcloud vs Beam for MVM" has landed its KVM and price rule.
- **Build machines on the Windows computer in mvm** (task 170).
  All four trials worked
  (reports in `keep/`;
  evidence page
  [mvm on the Windows computer and the Mac](../planning/mvm-on-the-windows-computer-and-the-mac-evidence.md)).
  Design of 2026-12-25 04:19:
  [mvm on the Windows computer and the Mac](../planning/mvm-on-the-windows-computer-and-the-mac.md),
  read by Pi (`what-is-wrong-with-the-design-for-the-two-computers`).
  Then the three questions to the owner
  (auto and these computers;
  the way to Linux machines under Hyper-V;
  our program or UTM on the Mac),
  then the tasks in the design's order.
  Kept there:
  a base disk of Windows Server 2025 evaluation (16.5 GB)
  below `C:/ProgramData/mvm-probe-hyperv-win`.
- **Build machines on the Mac in mvm** (task 171).
  Linux and macOS work;
  Windows for Arm is still tried
  (Pi `mvm-a-windows-arm64-machine-through-utm`).
  Design with the Windows computer:
  [mvm on the Windows computer and the Mac](../planning/mvm-on-the-windows-computer-and-the-mac.md).
  UTM hangs since 03:40 on a permission dialog (`keep/for-the-owner-in-the-morning.md`).
  Kept there:
  macOS base machine 27 GB and installer 26 GB
  below `/Volumes/MacData/mvm-probe-macos`.
  The owner gave the Mac's permission at 03:28.
- **Load an mvm backend at its first use** (task 149).
  Writer stopped as asked:
  loading late means reading newer source,
  which commit `60536f95456` (issue 7214) had ended.
  Measured:
  776 files opened and 30 times the processor time of an empty server now;
  183 files and 9.5 times with no backend loaded
  (patch and logs in `keep/mvm-server-start-2026-12-25`).
  Its options:
  refuse a backend whose files changed since the start;
  keep it as is;
  load from a copy.
  A fourth to weigh:
  the server hands each call to a child process of `mvm`,
  which then loads one version whole and is current without a reconnect.
  Decide when nothing more urgent waits.
- **Ask Git once for the untracked files** and the other wrapper items above apply to `mvm` too.

### Old issues open to work

The list includes other projects for historical context.
Apply the [assignment][ownership] and each separate decision before acting.
The old Mise hold quoted in these entries ended with the reboot of 2026-12-19.

- 96 docs:
  integrate PlantUML rendering pipeline for architecture diagrams.
- 97 docs:
  implement automated API documentation generation from TSDoc comments.
- 98 perf:
  optimize PlantUML-generated SVGs (drop redundant attributes,
  optimize fills).
- 108 build:
  audit tier 3 dependencies per AUDIT.md queue
  (`type-fest`,
  `ts-pattern`,
  `dot-prop`,
  `find-up`,
  `nano-spawn`,
  `execa`).
- 128 build:
  add bundle-size budgets and regression testing per package.
- 136 security:
  implement Subresource Integrity (SRI) for all externally-loaded assets.
- 201 feat(exa-search):
  migrate search provider from Exa to Linkup.
- 260 catalog-tighten:
  support Bun catalogs.
- 261 catalog-tighten:
  support Yarn Berry catalogs.
- 262 catalog-tighten:
  support Deno catalogs.
- 263 catalog-tighten:
  support vlt catalogs.
- 275 Build remote MCP artifact materializer proxy.
- 1618 inference-canary rule-module discovery still points at the pre-rename `packages/` tree
  and fails the entry point at import.
- 1649 Root Dockerfiles run unpinned curl-piped-to-shell installers
  while their base images are digest-pinned.
- 1658 Package test:unit tasks run dist-importing unit tests without a build dependency.
  Owner:
  "Hold until Pants (Recommended)";
  open to work since the hold ended;
  branch `fix/unit-tests-run-against-what-was-just-built` stays unmerged.
- 1762 Unit tests bound wall-clock elapsed time
  that the parallel test:unit runner can stretch past.
- 6358 Hold a wrapped Git commit to the larger of five seconds and twice real Git's time.
  The owner's question of 2026-12-07 still waits in
  [questions for the owner](questions-for-the-owner.md);
  open to work since the hold ended.
- 6383 Git discard guards.
  The warning for an overwrite outside the worktree landed in `cf852f4a510`.
  Compare the other states with current code and
  [the branch report](../../package/git-policy/cli/doc/what-the-branches-held-for-the-zfs-switch-still-hold.md).
- 6426 Git branch and package repair findings.
  Commit `758c9d636d0` addressed the destination removal identified by the branch report.
  Do not implement the same repair again.
- 6996 git-policy-cli:
  every command tries to remove a held worktree and prints a line for each leftover staging record.
  Fix on `main` since 2026-12-16;
  open to work since the hold ended;
  met again on 2026-12-24.
- 7004 git-policy-cli:
  an add waits five minutes to settle a clone another mount namespace holds,
  then goes the way that was open at once.
  Fix on `main` since 2026-12-16;
  open to work since the hold ended.
- 7010 Git link repair.
  The [service measurement][installed-repairs-checks]
  covers successful calls.
  Check a real handover where no service claimed the request.
- 7019 Git branch query.
  The [retry controls][installed-repairs-checks] passed.
  Check the report on an actual failed query through the installed version.
- 7022 ssg-aquati.cat:
  a commit that only moves line breaks marks posts as updated
  and reorders the front page.
  Fix landed 2026-12-19 and stays;
  open to work since the hold ended.
- 7038 git-policy-cli:
  the real-ZFS guest recipe cannot prepare on Beam's current image,
  which has no kernel headers or BTF for its kernel.
  Fix carried by `0.6.1-alpha.118`;
  open to work since the hold ended.
- 7053 Music Player desktop can show the previous elapsed time after trashing the playing track.
  Fix landed 2026-12-19;
  open until a Music Player release carries it;
  open to work since the hold ended.

### After the next reboot

- The starter `start-each-waiting-brief-after-the-reboot-20261219-2055`
  and the agent watch run again.
- What to check after the owner's next reboot is listed in
  [what to check after the owner's next reboot](what-to-check-after-the-owners-next-reboot.md).

### Kept directions with no open work

- The [misuse work](../planning/misuse-shapes-across-what-we-ship-and-what-to-harden.md):
  the landing tool and the driver's commands refuse what they cannot do,
  the daily update's failed steps and Pants' goal guard are on `main`,
  and the mends of the landing tool's first afternoon are on `main`.
- Issue 6358's commit shapes are all inside the cost rule since the rounds of 2026-12-04;
  what remains is the owner's question of 2026-12-07 in
  [questions for the owner](questions-for-the-owner.md),
  whether the bound for a commit that corrects 20,000 files stands.
- The four answers the owner gave on 2026-12-24 stand in
  [their record][owner-answers-2026-12-24].
- The questions that are left for the owner are in
  [questions for the owner](questions-for-the-owner.md),
  to be asked in one sitting when the owner opens one.

## Where things are

- The session's scratch is
  `~/temp/agent/resume-codex-session-01a295da-2026-12-22`,
  with its `keep/` and
  `match-old-tests-with-rust-tests-run-folders/<name>/summary.json`.
- Reports and measurements:
  [the add cost after alpha.143][add-cost],
  [the pool's write cycles][pool-write-cycle],
  [a build of the container tests][container-test-build],
  [the build folders][build-folders],
  [what the Google Cloud probe measured][google-probe],
  [which Google machines can run virtual machines inside][google-kvm].
- Plans:
  [the Git wrapper Rust port](../planning/git-wrapper-rust-port-current-work.md),
  [the mvm dev-tools images](../planning/mvm-default-images-carry-the-repositorys-dev-tools.md),
  [the AWS backend](../planning/mvm-aws-backend-what-it-needs-and-what-the-owner-decides.md),
  [mvm on the Windows computer and the Mac](../planning/mvm-on-the-windows-computer-and-the-mac.md),
  [the Pi and Claude spawn commands](../planning/the-pi-and-claude-spawn-commands.md).
- How work is laid out stands in [the issue tracker](../agent/issue-tracker.md).

## Standing directions

Each is the owner's and stays in force until the owner changes it.

- At 2026-12-10T11:49:04-05:00 the owner declared the split finished.
  The [split handover](the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md)
  records the passing tree check and the decision.
  Questions held in [the owner list](questions-for-the-owner.md)
  stay there until the owner opens the review.
- Where work runs follows `AGENTS.md` rule `LXO`.
  Rented work goes to spot capacity first,
  and to on-demand capacity when spot is unavailable.
  Use guests only when required and install verified prebuilt archives.
  The [compute and release decisions][compute] distinguish today's policy from previous providers.
  Prefer containers,
  and use a virtual machine only for what only one can do (owner,
  2026-12-22):
  `auto` picks a container unless the call names `--needs-vm`.
  The ZFS guest checks need `kernel-modules`,
  and a whole gate needs `nested-podman`.
  `native.rented.check` and `native.rented.clippy` run in containers.
- For new managed ZFS worktrees use fresh slot names.
  Follow the [verified workstation procedure][deployed-git].
  Remove a worktree when its work has ended,
  with the plain `git worktree remove`,
  never with force.
- Preserve what `main` does well.
  Use [judgment on a rare regression][judgment] when the measured performance gain warrants it.
  Record the affected case and the consequence.
  The [dirty checkout exception](../decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md)
  concerns the cost of an add above the warning count.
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
- Authorization to dispatch an alpha still follows
  [the release timing rule](../../AGENTS.md#when-to-release).
  The [dispatch decision][judgment] permits alpha releases without a new request.
  Ask before other releases.
- The [assigned areas][ownership] include `mvm`,
  the Git wrapper,
  Pi,
  `chromapm` and the shadows.
- Every run is kept moving:
  when one ends,
  its result is read,
  recorded with the work it describes,
  and its next step started in the same turn.
- No limit on runs is in force for memory
  (`doc/handover/agents-at-once-on-this-machine.md`,
  "The freeze of 2026-11-22 set no limit on runs").
- Who writes and who reviews:
  the skill `pi-as-subagent`,
  section "Who writes and who reviews".
- The owner,
  2026-11-23:
  "Do whatever you need to do,
  but don't abandon any work."
- Independent work runs at once.
  The owner,
  2026-11-27,
  between 20:10 and 20:12 -05:00,
  to a session that had five rounds live and ran its own steps one after another:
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
[installed-repairs-checks]: ../../package/git-policy/cli/doc/checks-of-the-installed-merge-and-worktree-repairs-2026-12-21.md
[add-cost]: ../../package/git-policy/cli/doc/what-the-steps-of-a-worktree-add-cost-after-alpha-143.md
[pool-write-cycle]: ../../package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md
[container-test-build]: ../../package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md
[build-folders]: ../../package/cargo-shadow/cli/doc/why-one-day-makes-thousands-of-build-folders.md
[google-probe]: ../../package/mvm/cli/doc/what-the-google-cloud-probe-measured.md
[google-kvm]: ../../package/mvm/cli/doc/which-google-machines-can-run-virtual-machines-inside.md
