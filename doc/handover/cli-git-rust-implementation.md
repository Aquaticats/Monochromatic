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

## Current state at 2026-12-25

- **Git wrapper.**
  Release `0.6.1-alpha.144` is installed for the account and as root handler.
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
  While a release gate runs,
  `main` gets no wrapper code that gate did not see.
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
- **`podman-lean`** `0.1.0-alpha.2` runs each hour by its own user timer,
  enabled 2026-12-24 at 20:05.
  **`cargo-shadow`** `0.1.5-alpha.66`,
  without its Podman part and with the working `cargo fetch` of issue 7213,
  is installed since 2026-12-24 at 21:10.
  Issues 7277 and 7213 close when both have been seen in use.
- **`mvm`.**
  `auto` is the combined provider of this computer,
  Beam and Google Cloud;
  Amazon is asked by name (`--backend aws`).
  Beam refuses every machine since 2026-12-25 at about 11:11 because the account has no credits left.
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
The **release branch** is `perf/git-policy-cli-test-helpers-carry-no-debug-information-of-what-they-use`:
everything the next wrapper release carries joins it first.
The items hold the state of 2026-12-25 13:20.

### Git wrapper and its gate

- **Release and install `0.6.1-alpha.145`** (task 198).
  Everything planned for it is joined into the release branch,
  whose whole suite is green apart from the tests that are red on every bare rented machine.
  Three reviewers read it (`keep/review-145/` of the session's scratch folder),
  and the release waits for what they found:
  a clone set aside by a stopped add could be destroyed by the removal its own message prints,
  and a repeated add never ended
  (run `a-set-aside-clone-is-nobodys-to-destroy` on `fix/git-policy-cli-a-push-asks-only-for-its-own-large-files`);
  the service's look through such a clone held up its other work
  (run `a-long-look-holds-up-no-other-work`);
  and five smaller ones about saved merges and kept worktrees,
  mended on `fix/git-policy-cli-a-merge-leaves-no-markers-in-files-nobody-edited`.
  Then join the three,
  run the whole suite,
  the gate (its image build may use 14 GiB now) and the ZFS guest suite side by side,
  `//package/git-policy/cli:native.release` with `--commit`,
  and install for the account and root.
- **Mend what the reviews of alpha.143 found** (task 134).
  Left:
  the command's own pass still shares 8,192 entries over its roots;
  short object names still fail on an unreadable index beside good ones;
  a sweep that keeps everything says nothing.
- **Mend four lint errors of the wrapper on main** (task 197).
  Two folder descriptions landed in `e2af1ce22c8`;
  two max-lines are exempted until the crate split.
  Done when a GitHub lint of `main` is green.
  Added:
  twelve findings in three files of `monorepo-task/core-exec`,
  under `the-test-runner-passes-the-linter` on `fix/mvm-cli-a-test-file-that-hangs-is-ended-and-named`.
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
- **Say that a push runs when another waits for it** (task 95).
  Joined into the release branch.
  Done when it was seen in real use after the release.
- **Let a saved merge land on a moved branch** (task 133,
  issue 7290).
  Joined into the release branch;
  two of its three red proofs stand and the third runs again with a repaired test.
  Close the issue after real use of the release.
- **Keep a large merge from losing to small commits** (task 179).
  Joined into the release branch;
  done with the release.
- **Stop a cut-off add from slowing every command** (task 135,
  issue 7291).
  Joined into the release branch;
  done with the release.
- **Refuse Git in a worktree still being made** (task 146,
  issue 7300 family),
  **let a restarted add wait for a busy copy** (task 147,
  issue 7301) and **record one worktree removal once** (task 186,
  issue 7318):
  all three are joined into the test-helpers branch and green;
  red proofs stand;
  all done with the release.
- **Keep the service log small and name no ref list** (task 188,
  issue 7320).
  Joined into the release branch;
  done with the release.
- **Let a push look only at its own large files** (task 189,
  issue 7321).
  Joined into the release branch.
  24 of 925 real pushes since alpha.144 ran out of the three seconds and paid up to 135 s.
  After the release,
  correct issue 7321 with the numbers of its push log.
- **Let a fetched commit hold no landed worktree** (task 205).
  Joined into the release branch.
  After the release,
  the worktree of `test/pi-shared-subagent-driver-the-tests-pass-on-a-github-runner` goes.
- **Sweep the lock records with one service only** (task 159).
  Branch `fix/git-policy-cli-one-sweep-of-the-lock-records-at-a-time` (`2809cbee115`),
  for the release after 144.
  It did NOT explain the reads of issue 7307 (19,000 read calls/s on `git-policy-work`);
  Pi run `what-the-commit-service-reads-while-nobody-commits` looks for that.
- **Fit the fuzz smoke check into 16 GiB** (task 227).
  The fuzz build compiles the wrapper and its container tests side by side and needs more;
  the job on GitHub has 16.
- **Take the next zone when one has no disk room** (task 175,
  issue 7312).
  On `main`;
  close the issue when a real run printed "has no room for the boot disk;
  trying the next" and ended well.
- **Put the new Git at `/usr/bin/git` on rented machines** (task 204).
  With the wrapper's whole suite on a run-commit machine,
  576 of 15,396 tests were red
  because the tests ask `/usr/bin/git`,
  Ubuntu's 2.43 there,
  while `mvm`'s tools put 2.56.1 in `/usr/local/bin`.
  The dev tools recipe must make `/usr/bin/git` the new one,
  with a control.
  Run `the-new-git-stands-at-usr-bin-git` since 10:11 on `feat/mvm-cli-the-new-git-stands-where-programs-look-for-it`.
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
- **Keep images a new worktree already holds** (task 155).
  Branch `perf/git-policy-cli-an-add-does-not-write-again-the-lfs-files-the-clone-holds` (`91a9afa83fd`)
  is joined into the test-helpers branch;
  green at Beam and Google.
  The eight reds came from `GIT_LFS_SKIP_SMUDGE`,
  which `mvm`'s run-commit exports:
  the whole suite must run with `env --unset=GIT_LFS_SKIP_SMUDGE`.
  After the release,
  measure an add of the real checkout.
- **Ask Git once for the untracked files of an add** (task 156).
  Branch `perf/git-policy-cli-an-add-asks-git-once-for-the-untracked-files` (`a0bd1b76c91`);
  binary built,
  unit tests,
  Clippy and format not run.
  Goes into the second integration of the next release.
- **Ordinary add and its measurements** (tasks 114 and 121).
  With alpha.143 on 2026-12-25:
  11 adds,
  median 171 s;
  the leave-outs fell from 52 to 15 s;
  `git checkout-index`,
  `git ls-files`,
  `zfsFinish`
  and `git ls-tree` are now the largest steps ([what each step costs][add-cost]).
  Investigation on Pi runs `pi-what-the-git-steps-of-a-worktree-add-cost-6360`.
  After alpha.143 is installed,
  measure the write cycles and `index_before_lock_ms` again,
  and how often the source folder of a filling is stale.
  Two are being written:
  1,845 LFS images no longer written again (about 30 s),
  and Git asked once for the untracked files (about 11 s);
  next is an early `git ls-tree` size read (about 10 s).
  Not taken up:
  the package repair after the add has returned.
- **Copy at once only what a new worktree needs** (task 176,
  issue 7309).
  Branch `perf/git-policy-cli-a-worktree-add-copies-no-build-folder-it-sets-aside` (`ef62bc079cd`);
  green at Beam;
  goes into the second integration of the next release.
  Not measured:
  files read and written by one add.
- **Make a worktree when a tracked link is missing** (task 157).
  Branch `fix/git-policy-cli-a-worktree-add-goes-on-when-a-tracked-link-is-missing`
  (head `a181a8c7d6c`),
  green;
  waits for the integration branch of the release after alpha.144.
  Left:
  the refusal for a tracked folder that became a link or a file still comes after registration.
- **Wait for a commit service that is only slow** (task 158,
  issue 7306).
  Branch `fix/git-policy-cli-a-commit-waits-for-a-service-that-is-only-slow` (head `8382a597a71`);
  waits for the integration branch after alpha.144.
  Left:
  the limits for connecting and writing the request and a withdrawal still end without looking at the process.
- **Keep the clone route when a helper answers late** (task 163).
  Branch `feat/git-policy-cli-a-worktree-add-returns-when-the-folder-can-be-used` (`52852ceba51`),
  for the release after 144.
  Open:
  resuming after the new refusal needs a ZFS guest test;
  three planning pages still describe the 100 ms bound.
- **Set a refused worktree clone aside at once** (task 168,
  issue 7310).
  Joined into the release branch;
  the ZFS guest suite runs before the release.
- **Keep a changed index from refusing the worktree copy** (task 213).
  An add records the live index and file facts,
  then takes the snapshot;
  a write in between makes the proof refuse.
  On 2026-12-25 until 09:45,
  24 of 158 adds were refused once and five of them twice,
  which cost 14 to 22 minutes each.
  The repair reads the facts from the snapshot,
  which changes the owner's choice of 2026-11-22:
  it waits for the first entry of [questions for the owner][owner-questions].
- **Let old lock records of Git commands go** (task 113,
  issue 7276).
  Boot `e044d6c2...` was named as over on 2026-12-25 at 01:1x:
  2,999 of 3,000 sampled records are of it,
  and no record of it is newer.
  See the records go and measure an add before and after.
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
  it reviews the wrong conversation for a subagent that asks from a script;
  nobody is on it.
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

- **Let chromapm install a program from a `.deb`** (task 183).
  On `main` since 2026-12-25 09:52;
  the release `0.3.0-alpha.16` is being built.
  Then move the lock,
  install,
  and only then the plan row with `update -- session-manager-plugin`.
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

- **Make the whole test suite green for an ordinary user** (task 226) on
  `perf/mvm-cli-a-command-starts-in-a-fraction-of-the-time`,
  which also holds tasks 220 (a `gcloud` call without an answer ends no healthy machine) and 225 (pull tests).
  It mends the bake of a stored image at Google,
  which waited three minutes for a status and then failed,
  so it has to be on `main` before the daily update of 00:37.
  Run `the-whole-mvm-suite-green-again-linter-and-four-files` since 13:17.
- **Start a first job at Google from the day's image** (task 221) on
  `feat/mvm-cli-the-memory-of-a-rented-machine-follows-its-processors`.
  Lands only if a first run is faster with it.
- **Fit the processors to each job** (task 181) on
  `feat/mvm-cli-a-job-without-a-size-takes-the-one-that-cost-least`:
  a job without a size takes the one that cost least in its own records.
  Its tests run.
- **Shorten the checkout on a rented machine** (task 228).
  464 to 1,296 s were measured on 2026-12-25.
  Idea:
  the day's image carries the repository's objects.
- **Rent at Amazon through `auto` too** (task 207) on `feat/mvm-cli-a-commit-runs-on-a-machine-at-amazon`.
  `mvm --backend aws run-commit` is on `main` and ran for real.
  Its tests run;
  then read and land.
  Afterwards a kept template there:
  without one a run's setup took 378 s.
  The [AWS design and what the account reported][aws-plan] stands in the plan.
- **Offer Android emulators on a rented graphics card** (task 169).
  On `main` since 2026-12-25 10:02,
  with the price of N1 machines since 10:19.
  Left:
  one real run with card and `/dev/kvm` together,
  which waits until the account's only card is free.
- **Build machines on the Windows computer** (task 170).
  The four trials worked;
  the design stands in [the plan][windows-mac-plan] and its evidence in [the evidence page][windows-mac-evidence].
  Next:
  the three questions to the owner,
  then the tasks in the design's order.
- **Build machines on the Mac** (task 171).
  Linux and macOS work;
  Windows for Arm is still tried.
  UTM hangs since 03:40 on a permission dialog (`keep/for-the-owner-in-the-morning.md`).
  The owner gave the Mac's permission at 03:28.
- **Load an mvm backend at its first use** (task 149).
  Loading late means reading newer source,
  which commit `60536f95456` had ended.
  Measured:
  776 files opened and 30 times the processor time of an empty server now;
  183 files and 9.5 times with no backend loaded.
  Its options:
  refuse a backend whose files changed;
  keep it as is;
  load from a copy;
  or hand each call to a child process of `mvm`.
  Decide when nothing more urgent waits.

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
[kept-branches]: ../../package/git-policy/cli/doc/what-the-branches-held-for-the-zfs-switch-still-hold.md
[next-reboot]: what-to-check-after-the-owners-next-reboot.md
[tmpfiles-clean]: ../troubleshooting/systemd-tmpfiles-cannot-empty-a-folder-its-owner-may-not-write-to.md
[macos-cancel]: ../troubleshooting/github-actions-cancels-a-macos-job-that-gets-no-machine-within-fifteen-minutes.md
[git-push-defect]: ../troubleshooting/git-push-dry-run-with-push-options-ends-without-a-word.md
[misuse-survey]: ../planning/misuse-shapes-across-what-we-ship-and-what-to-harden.md
[dirty-main]: ../decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md
[writer-runs]: ../agent/how-sonnet-5-6-does-as-a-writer.md
