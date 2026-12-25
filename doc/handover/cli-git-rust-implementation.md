# Handover for mvm, Git, Pi, chromapm and the shadows

## Scope and priority

Codex owns the [assigned areas and their relevant older issues][ownership].
Prioritize active breakage and risk to work.
Cover `package/mvm` and its MCP integration,
the Git wrapper and its dependencies,
the Pi driver and plugins,
`chromapm` and the Cargo,
pnpm and search shadows.
Include Windows guests,
and since 2026-12-25 the owner's Windows and Mac computers as hosts of `mvm`.
Separate owner holds stay outside the assignment.
The [original wrapper responsibility][original-scope] continues.

[ownership]: ../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md
[original-scope]: ../decision/cli-git-wrapper-owner-answers-2026-11-05-to-2026-11-14.md

What stays the owner's is what the rules reserve whatever the package:
anything sent outside this repository,
anything destructive,
and a choice no measurement settles.
Within the wrapper,
jams come first:
the owner wrote on 2026-11-10,
"Prioritize fixing the jams and release jam fixes asap.",
and a release carrying a jam fix goes out on its own as soon as its gate passes.

This page holds open work and current state.
Landed and superseded work is recorded in the package docs (`SPEC.md`,
`README.md`,
`DESIGN.md`),
in `doc/decision/`,
in `doc/planning/cli-git-*.md`,
in `doc/troubleshooting/` and in the lane evidence files `doc/handover/cli-git-*.md`.
The append-only log that preceded this page ends at commit `e10b8186bc`;
`git show e10b8186bc:doc/handover/cli-git-rust-implementation.md` prints it.
Add a short entry here only for something still open;
when it lands,
move its durable facts to their canonical doc and delete it from this page.

## Current state

### Coordination at 2026-12-21T18:27:19-05:00

The [assignment][ownership] includes relevant older issues.
The [worktree cleanup record][holders] distinguishes open service files from propagated mounts.
Keep the [shared libvirt service][daemon] independent of the lifetime of each Pi client.
Use a fresh run for verification because a running guard retains the source it copied at startup.

#### Port the Git verification tools

The [current Rust port](../planning/git-wrapper-rust-port-current-work.md) covers all of issue 6360.
The [original answer](../decision/git-wrapper-typescript-port-and-current-scope.md) includes the recommended choices.
No TypeScript is left in `package/git-policy` on `main` since `cae6a8f3166`.
[What went and what its runs found](../planning/git-wrapper-rust-port-current-work.md) stands in the plan.
Release `0.6.1-alpha.136` carries the fixes for issues 7217,
7218,
7227 and 7242,
which are closed.
The owner's computer runs it for the account and as root handler since 2026-12-22.
A whole rented run of the same shipped code passed all 14,641 tests,
Clippy and the type check.
The `checks` call passed on a fresh machine on 2026-12-23T00:35:46-05:00:
the type check and every test of `cli.container-tests`,
`cli.e2e` and `cli.mutation`.
Still open:

- **The push check of `main`.**
  Only its job "one status for this commit" names what failed.
  A full check of `3909b2ee04a`,
  started by hand (`gh workflow run push-checks.yml --ref main`,
  which no newer push replaces),
  passed every part on 2026-12-23.
  A macOS check that ends as "cancelled" got no machine from GitHub:
  start only the failed jobs again
  ([why and how](../troubleshooting/github-actions-cancels-a-macos-job-that-gets-no-machine-within-fifteen-minutes.md)).
  `tsrs-filter` failed once on this workstation with empty output and passed eight uncached runs after that;
  the test now prints why the program did not start.
- **Two small leftovers of [issue 7138](https://github.com/Aquaticats/Monochromatic/issues/7138)** lose nothing:
  an add whose restore made or removed a folder is always kept,
  and the wait for a slot record in `add_proof_recovery_slot_cleanup.rs` takes 30 seconds when the root store cannot be read.
- **The default images of `mvm` carry the dev tools**
  ([plan](../planning/mvm-default-images-carry-the-repositorys-dev-tools.md)).
  Every image is on `main`:
  the Ubuntu template and the Podman image,
  Windows,
  Google Cloud and Beam;
  one function starts all five bakes.
  Google Cloud holds its first image since 2026-12-23
  (its bake took 807 seconds;
  the one before it had started in a region without a way to the internet).
  The rented jobs,
  the ZFS guest recipe and `run-commit` use the tools an image brings,
  on `main` since 2026-12-23.
  A rented check on Google Cloud took 955 seconds without an image,
  209 of them for the preparation;
  with the image and without Ubuntu's Git LFS package the preparation takes 52 and the whole check 791.
  The daily update renews what changed (`mvm update --only-what-changed`,
  measured on 2026-12-23:
  205 seconds for Podman when the tool list had changed and 2 when nothing had,
  246 and 41 for libvirt,
  Windows left alone).
  Left:
  no Beam template has reached 24 hours yet.
- **The wrapper and Git 2.98.0** (issue 7252).
  Arch has it since 2026-12-22 and the next system update brings it here;
  this computer still has 2.56.1.
  Release `0.6.1-alpha.139` was tested with 2.98.0 at Google and is installed.
  Left:
  once this computer has 2.98,
  `MINIMUM_GIT_VERSION` in `git_version.rs`,
  `README.md` and `SPEC.md` move to it in one commit.
- **The wrapper's gate** runs on Google Cloud with eight processors and 32 GiB and has the Btrfs controls.
  Google deletes its machine by itself after a time the gate names.
  The gate of 2026-12-23T22:50-05:00 found eight red tests,
  all of them faults of tests and none of the wrapper,
  and they were repaired and seen green under the gate's conditions before the release.
- **Release `0.6.1-alpha.139` of the wrapper** is installed since 2026-12-24T00:23-05:00,
  root's handler too.
  One of its repairs has not met its real case here yet:
  a settling clone comes to its end by itself (issue 7259,
  points one and two).
- **Release `0.6.1-alpha.141` of the wrapper** is installed since 2026-12-24T10:12-05:00,
  root's handler too.
  Its gate `rg-r22` was green with Git 2.98.0 in every part:
  15,140 tests of the wrapper,
  671 end to end,
  3,293 of the containers and 62 of the mutation package.
  It was the first gate on two machines and took 33.6 minutes,
  where `rg-r19` took 43.0 on one and the gate of 0.6.1-alpha.140 took 47.6.
  Issues 7256,
  7259,
  7269,
  7270 and 7274 were closed with what the installed release did.
  7273 followed at 10:46,
  after a landing had looked at the landed worktrees again.
- **On `main` for the release after it** since 2026-12-24T10:42-05:00,
  with 15,161 tests of the wrapper green:
  - a push whose commits change a large ordinary file starts no `git-lfs`:
    typed pushes of `SPEC.md` took 4.6 to 5.6 seconds with it and 15.6 to 32.3 without;
  - the service's line about a push names its steps and why `git-lfs` ran,
    which is to explain the 63 slow pushes that are not understood yet:
    read the journal for them once the release is installed;
  - the sources are formatted again,
    and `test.unit` keeps them so;
  - the rented gate's own program is built here while its machine is made.
    The next real gate shows whether the copy works there and what it wins.
- **Read and joined for it** on `feat/git-policy-cli-waiting-pushes-landed-worktrees-quick-adds-and-service-state`,
  not on `main` yet;
  the whole suite ran on most of it in the rehearsal of the gate:
  - a queued push says what it waits for,
    and names the running push of a service only when that service runs;
  - a landed worktree is compared where its work went on to.
    The eight tests that need a ZFS guest passed on one at 13:49;
  - the container tests,
    the end-to-end tests,
    the mutation and fuzz packages,
    the ZFS device crate and `cargo-shadow` are formatted,
    and one script checks them all.
    The fuzz package had not compiled on `main`;
    the landing script builds it from now on;
  - the gate machine fetches its commit while its tools are set up,
    and each step says its time.
    It worked in the rehearsal;
  - `container_process_fixture_cases_match` failed now and then
    because the kernel shows the starter's command line for a moment after a start
    (12 of 4,000 starts in a probe);
    it waits for the helper's own line now;
  - `dependency_stubs_alone_let_cargo_check_the_crate` failed once after 60 s:
    its nested `cargo check` waited for the build folder another build had locked.
    It builds in its own scratch now;
  - the service removes the state folders of worktrees that are gone and owe nothing:
    18,056 of 19,323 on a copy.
    The first cleaning of the real folder starts a minute after the release's service does
    and takes about 39 minutes;
  - a failed build of an image on the rented machine says its first error,
    and its whole output comes to this computer.
- **The rehearsal of the gate**,
  `rg-r23`,
  ended at 13:33 after 30.4 minutes:
  15,199 of 15,201 tests of the wrapper passed,
  and all of the other packages.
  The two red ones deleted the `.git` of a repository that held nothing else,
  which no longer proves it gone;
  their repository holds a file now.
  The program built here was copied in 15 s.
- **A call to a machine at Google takes as long as its command** since 2026-12-24T18:22-05:00,
  where it took 12 to 16 s before.
  The gate makes about a dozen before its first stage;
  the next gate shows what that saves.
- A Claude subagent starts in the folder the session's shell stands in,
  whatever its brief names:
  one wrote into the collection branch's worktree on 2026-12-24.
  A brief therefore opens with the folder that is the writer's own.
- **Release `0.6.1-alpha.143` of the wrapper** is installed since 2026-12-25T00:38-05:00,
  root's handler too.
  It was published from a branch at its own release commit,
  because other wrapper code landed on `main` while its publish job waited for a machine at GitHub
  (run 51730315635).
  Its repairs still have to meet their real case here:
  - add the old boot's ID to `cli-git-lock-holder-boots-that-are-over` in the common Git directory,
    after no lock with a PID file stands below `.git` and `.git/worktrees`,
    and see some 564,000 records go (issue 7276);
  - see the landed worktrees with untouched copied files go
    ([issue 7282](https://github.com/Aquaticats/Monochromatic/issues/7282));
  - see a Git object looked for again
    ([issue 7280](https://github.com/Aquaticats/Monochromatic/issues/7280));
  - measure the pool's write cycles again
    ([page](../../package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md)):
    they stretched to 49 s,
    and from 16:20 to 19:35 on 2026-12-24
    50 of 563 commits spent more than ten seconds writing the prepared index
    (`index_before_lock_ms` in the service's journal,
    44 minutes in all);
  - an ordinary add did not become faster:
    171 s at the median of the first eleven,
    147 over the 124 comparable ones with `alpha.142`,
    at less load.
    Setting folders aside fell from 47 to 15 s;
    the Git steps ask the same as before and took longer.
    [What each step costs and five ways to spend less](../../package/git-policy/cli/doc/what-the-steps-of-a-worktree-add-cost-after-alpha-143.md).
    Two are being written:
    1,845 LFS images are no longer written again (about 30 s),
    and Git is asked once for the untracked files (about 11 s).
    Next in the same files:
    the size read of `git ls-tree` starts early (about 10 s).
    Not taken up:
    the package repair after the add has returned,
    because an agent builds as soon as the add ends;
  - count how often the source of a filling is stale:
    after a lock update or a change of the profile the first build compiles nearly everything,
    filtered or not;
  - stop naming `CARGO_BUILD_BUILD_DIR` in the briefs of writers.
- **`podman-lean`** 0.1.0-alpha.2 cleans up after Podman each hour,
  by its own user timer,
  since 2026-12-24T21:00-05:00.
  Its first pass removed the two containers and two images its dry run had named.
  **`cargo-shadow`** 0.1.5-alpha.66,
  without its Podman part and with the working `cargo fetch` of issue 7213,
  is installed since 21:10.
  Issues 7277 and 7213 close when both have been seen in use.
- **Release `0.6.1-alpha.144` is being prepared** (writers' ids in `keep/sonnet-writers.txt` of the session's scratch).
  Ten repairs are read by the session and joined in the gate's tree
  (`perf/git-policy-cli-test-helpers-carry-no-debug-information-of-what-they-use`),
  not on `main` yet;
  the gate runs on that tree once its local check is green,
  then the tree goes to `main`:
  - an add that starts again asks the pool what was written instead of walking every entry (issue 7264).
    It takes effect only with the ZFS permission `diff` on the clone container for this account,
    which the owner decides
    ([question](questions-for-the-owner.md));
  - a merge judges a dead empty `index.lock` as a commit does
    ([issue 7289](https://github.com/Aquaticats/Monochromatic/issues/7289));
  - a saved merge whose target moved is made again
    ([issue 7290](https://github.com/Aquaticats/Monochromatic/issues/7290));
  - `doctor` says first what needs a person,
    57 lines in place of 884
    ([issue 7281](https://github.com/Aquaticats/Monochromatic/issues/7281));
  - every option of a `git worktree add` is read
    ([issue 7292](https://github.com/Aquaticats/Monochromatic/issues/7292));
  - what the two reviews of `alpha.143` found,
    in two parts;
  - one leftover worktree registration holds up no other removal
    ([issue 7294](https://github.com/Aquaticats/Monochromatic/issues/7294)).
    The owner,
    2026-12-24:
    "even if there is a leftover worktree record,
    it should still not block everything."
    The folder `.claude/worktrees/feat-git-policy-cli-run-the-rust-concurrent-commit-suite` still stands,
    with nothing in it that Git or the copy of 2026-12-22 does not hold;
  - the gate reads its crates from the manifests,
    and one red check of it stops no other.

  It also holds the stricter scanner of issue 7295,
  which refuses a rule file with a line that swallows the next.
  42 of 82 worktrees carry such a file on 2026-12-25.
  Before the release it has to be shown that merging `main` works from such a worktree,
  and the refusal has to name that way.
- **Being written for the release after it**:
  - a cut-off worktree add is not tried again by every command
    ([issue 7291](https://github.com/Aquaticats/Monochromatic/issues/7291));
  - a fetch that would make the shared repository shallow is refused
    ([issue 7298](https://github.com/Aquaticats/Monochromatic/issues/7298));
  - Git typed in the folder of a worktree add still at work is refused,
    because it acts on a copy that is thrown away
    ([issue 7300](https://github.com/Aquaticats/Monochromatic/issues/7300));
  - an add that starts again waits for a copy that is busy for a moment
    ([issue 7301](https://github.com/Aquaticats/Monochromatic/issues/7301)).
- **`mvm`**:
  - landing together:
    a `run-commit` goes on to Beam when Google is full
    ([issue 7297](https://github.com/Aquaticats/Monochromatic/issues/7297)),
    and a machine made for one command gets an end the provider enforces
    ([issue 7296](https://github.com/Aquaticats/Monochromatic/issues/7296));
  - **AWS joins `mvm`**:
    the owner answered the design's questions on 2026-12-25
    ([design,
    answers and rounds](../planning/mvm-aws-backend-what-it-needs-and-what-the-owner-decides.md)).
    Round 1 starts after that landing.
    Its file of permissions is what the owner's steps for the sign-in are written from;
    the session tries first how much of the setup `aws` does after one `aws login`;
  - three more start with it:
    the server for Claude Code loads a backend at its first use,
    a test file that hangs is ended and named
    (GitHub run 51727000959),
    and the shared Gradle switch of libraries is used.
- **A release that publishes the commit the gate tested**,
  whatever `main` holds meanwhile,
  is written by the session "CI setup coverage and rule enforcement"
  (`feat/crate-release-cli-a-release-publishes-the-commit-that-was-tested`).
  Until that command is on `main` this session does the same by hand:
  a branch at the release commit,
  and `cargo-publish.yml` started on it.
- **Open beside it**:
  - the tests of the Pi driver are on `main` and wait for the job on GitHub to link Node and name the missing wrapper;
  - the `advisor` tool reviews the wrong conversation for a subagent that asks from a script
    ([issue 7293](https://github.com/Aquaticats/Monochromatic/issues/7293)),
    nobody on it;
  - 7019,
    7155,
    7191,
    7243,
    6556 and 7213 have not been met since their repair;
    6996 was met again on 2026-12-24.

  The four answers the owner gave on 2026-12-24 stand in
  [their record](../decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md).
- **Release `0.6.1-alpha.142` of the wrapper** is installed since 2026-12-24T16:19-05:00,
  root's handler too.
  Its gate `rg-r24` was green with Git 2.98.0 in every part:
  15,223 tests of the wrapper,
  671 end to end,
  3,329 of the containers and 62 of the mutation package.
  The whole `zfs_add_guest` suite passed on a machine of its own.
  Its repairs still have to meet their real case here:
  - a restarted add took 133.6 s in its first real case (issue 7264),
    where 0.6.1-alpha.141 took 352 to 812;
    an add that did not start again took 38 to 75 s in that quarter of an hour,
    so the issue stays open;
  - a push that waits for a running one says so;
  - a landed worktree is compared where its work went on to;
- **A restarted add** (issue 7264) reads the change times of its first clone instead of comparing both trees:
  13 to 60 s on this computer's pool,
  where the comparison and its watch took 350.
  ZFS frees files that were removed while open when it mounts a clone,
  and counts that as written;
  that is why the repair of 0.6.1-alpha.139 did not take effect.
  A snapshot of a throwaway clone goes with it,
  and a second clone that will not go no longer ends the add.
  The whole command is not measured on this computer's pool yet:
  that would run an unreleased wrapper on the real repository while the release is made.
  After the install this session starts an add and commits to `main` while it copies,
  which makes it start again,
  reads its timing record,
  and closes the issue when it took little more than an ordinary add and the walk.
  The slot `music-player-android-a-rescan-needs-no-second-list`,
  its clone and `cli-git-recovery-5971d18fc3d6ed46` still stand;
  this session tries the installed release on them and then removes them.
- **What the rented gate does before its first stage** took 11 min 26 s in `rg-r22`:
  the build of the call here 66 s,
  listing machines 74 s,
  the machine 44 s,
  its preparation 155 s,
  the checkout 100 s,
  `pnpm install` 58 s,
  crates 23 s,
  and its own program 154 s.
  The preparation installed nothing but Rust,
  which was a day behind the lock in the stored image;
  what the 155 s are spent on is not known,
  because the lines of that log arrive in batches.
  A bake reads the versions `main` names since 10:46.
  With the steps beside each other the first stage began after 9 min 10 s in `rg-r23`:
  what runs on the machine takes 51 s for the preparation and the commit
  and 23 s for the crates and `pnpm install`;
  most of the rest is spent on calls to it.
  A listing takes 3 to 7 s since 11:39,
  and a create reads the machine types from an answer kept for a day.
- [The defect of Git behind the refused push option](../troubleshooting/git-push-dry-run-with-push-options-ends-without-a-word.md)
  has its page,
  with a tested patch.
  Whether to send it to the Git project waits in [questions for the owner](questions-for-the-owner.md).
- **Podman pause processes and container images**:
  `cargo-shadow` `0.1.5-alpha.66` is installed since 2026-12-24T21:10-05:00.
  Its first pass left 280 of 816 images and 2 of 114 pause processes,
  and Podman's images take 88.5 GB instead of 137.4.
  The `fuse-overlayfs` processes that share a namespace with some pause processes
  are `profile-sync-daemon` holding the owner's browser profiles in memory:
  they are in use and nothing ends them.
  Four containers that ended days or weeks ago still stand (7.4 GB);
  whether such containers go by themselves is asked in [the questions](questions-for-the-owner.md).
- While the gate of a release runs,
  `main` gets no wrapper code that gate did not see:
  the release refuses otherwise.
- **One build of the container tests takes 7 GB before compression**:
  70 helper programs carry the same debug information.
  A build without that of the dependencies takes half the room and is faster
  ([the measurements](../../package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md)).
  The owner is asked in [the questions](questions-for-the-owner.md).
- **The nightly file index** (`updatedb` of `plocate`) walks every worktree for hours
  and holds folders open in them.
  The owner is asked in [the questions](questions-for-the-owner.md).
- **The home drive filled up** at 2026-12-23T12:47-05:00.
  [What the owner decided](../decision/owner-answers-of-2026-12-23-on-the-full-home-drive.md)
  names the causes.
  94,862 build folders were removed by hand that afternoon,
  and 2,453 GiB were free at its end.
  A `git worktree add` took 143 to 273 seconds while that ran and 33 afterwards,
  with the load near 50 both times:
  the drive was the reason,
  not the wrapper.
  Left,
  each done only when it was seen to work by itself on this computer:
  - Of the 1,189 GB of build folders on 2026-12-24,
    657 GB belonged to worktrees that are gone
    ([whose they are](../../package/cargo-shadow/cli/doc/why-one-day-makes-thousands-of-build-folders.md)).
    A folder goes with its worktree from release `0.1.5-alpha.64` of `cargo-shadow` on,
    installed 2026-12-24T03:59-05:00.
    Its first pass removed 474 folders of worktrees that are gone,
    87.80 GiB,
    and kept 2,740.
    It names only the folders of worktrees that stood while a pass looked,
    so those 657 GB went by the bar of a day:
    1,312 folders went between 07:36 and 13:59 on 2026-12-24,
    and issue 7254 is closed.
  - The clean of `~/temp` works since 2026-12-23T15:27:12-05:00
    ([why it did not](../troubleshooting/systemd-tmpfiles-cannot-empty-a-folder-its-owner-may-not-write-to.md)).
- **Beam's images of `mvm`**:
  when Beam bills storage and still has no way to delete an image,
  it goes out of `mvm` ([the owner's words](../decision/owner-answers-of-2026-12-23-on-cachyos-at-rented-providers.md)).
- **A release waits for a machine GitHub does not have** (issue 7263):
  repaired on `main`;
  the issue closes when a real release was started again by it.
- **Who writes and who reviews** changed back on 2026-12-25:
  [DeepSeek writes and Sonnet reviews](../decision/deepseek-writes-and-sonnet-reviews.md),
  and what Sonnet's runs as a writer showed is in [its record](../agent/how-sonnet-5-6-does-as-a-writer.md).
The next guest run of the checkout boot check should be one whole run,
which also shows the repaired shutdown scene.
Keep the separate mutation campaign hold and native platform holds.
The four mutation tasks start Rust and have not started a container from there yet.
Keep the unexplained service timeout separate from the retained scratch files.
Keep the reference cases byte-exact,
including the line endings in the recorded manifests.
When issue 6360 is done,
tell the session that [records the README terminals](readme-terminal-recordings.md),
which records `package/git-policy/cli` only after that.

#### Check delivery and ordinary use

- **Keep edits during recovery.**
  Issue 7134 landed in `90c2be26eca`.
  A recognized copied index can refresh its cached file statistics without losing proof of staged content.
  Codex reproduced a staged mode change that skipping the index would lose.
  It survives with this fix.
  The combined removal and recovery selection passed 44 tests.
  Keep the original `async-prompt-cli-layout` clone and its copy of another session's draft intact.
  Its `.git` is a directory.
  Do not run Git inside it.
  Older records can still refuse recovery.
- **Check the next Beam name refusal.**
  The [registry checks][mvm-guest] exercised the dynamic limit with a stand-in for issue 7150.
  Check the next real provider refusal without renting a machine just for the check.
- **Finish the Pi helper checks.**
  The [guest and Pi checks][shared-commands] cover guest commands and the configuration part of issue 624.
  Codex verified the shared message readers and the active goal verifier.
  Both hosts use the [shared launch and delivery code](../planning/the-pi-and-claude-spawn-commands.md).
  The record races and workspace commands passed for issue 625.
  The published Pi extension and Claude Code hook passed the disposable consumer checks.
  The hooks no longer create the removed home links.
  Keep the owner decisions about the decryption and response deadlines separate from issue 6556.
  The [launcher plan][pi-limits] describes the current command lookup for issue 470.
  Use pnpm's workspace command and the file-enforcer shell path.
  Create no launcher link in the home directory.
  The feature branch has passed the disposable rollback and failed-launch checks.
  The crash control preserved the active child and retired its marker after exit.
  Command limits passed in a disposable guest.
  In the Pi process the controller exceeded the 25 ms added startup target at the 95th percentile.
  The command measurements separate service manager startup from execution.
  Resolve the pending decisions on a prepared helper and which calls have to meet the target before activation.
  Both cost-dismissal writers remain off after the checks for issues 3583 and 3584.
- **Verify Git cleanup and commit retries.**
  The [recovery checks][retries] cover the rewound merge,
  queued removal,
  mount reply and prepared pointer.
  The [installed checks][repairs] used a disposable repository for issue 7155.
  Check an ordinary project occurrence before closing it.
  The installed release records ignored entries for issue 7159.
  Check ordinary use with caller-specific exclusions.
  The [held backup push](https://github.com/Aquaticats/Monochromatic/issues/7160) reached a live Pi cleanup.
  Both held transfers passed through the installed wrapper,
  including `GIT_CONFIG_GLOBAL=/dev/null`.
  A live Pi cleanup retired the round-five checkout while its backup was still in progress.
  The remote and local tips subsequently matched.
  The installed handler passed [the late mount case][late-mount] in an encrypted guest.
  For [issue 7191](https://github.com/Aquaticats/Monochromatic/issues/7191),
  the installed release and matching root handler passed the encrypted guest check.
  Keep the unregistered branch verification clone and both unmounted registrations for the owner decision.
  Do not infer the absence of edits from the space used.
  The installed writer and service checks are [recorded with the release][repairs].
  The conditional include,
  staged LFS input and changed working file controls failed before the repairs
  and passed in `7080bf83995`.
- **Check Pi use after the router change.**
  The live `auto` refusal and reply for issue 6966 are [recorded with the Qwen decision][router].
  Keep using the [post-merge start][pi-start] after driver changes.
- **Keep the separate sign-off hold on issue 6376.**
  Codex checked the [scheduled passes][cargo-pass] on the installed release.

[late-mount]: https://github.com/Aquaticats/Monochromatic/issues/7170
[shared-commands]: ../planning/sharing-guest-operations-and-pi-configuration-across-commands.md
[pi-limits]: ../planning/pi-resource-limited-execution.md
[retries]: ../planning/cli-git-what-to-keep-when-a-zfs-add-stops-before-the-pointer-exchange.md
[mvm-guest]: ../../package/mvm/cli/doc/how-mvm-checks-guest-downloads.md
[daemon]: ../../package/pi-shared/subagent-driver/doc/how-ending-a-run-stopped-another-clients-libvirt-guest.md
[gnu-archives]: ../../package/chromapm/cli/doc/choosing-linux-archives-for-the-supported-glibc-2026-12-21.md
[global-node]: ../decision/chromapm-adoption.md#machine-wide-node-selection-verified-at-2026-12-21t120445-0500
[repairs]: ../../package/git-policy/cli/doc/checks-of-the-installed-merge-and-worktree-repairs-2026-12-21.md
[holders]: ../../package/git-policy/cli/doc/why-git-test-services-held-merged-zfs-worktrees-2026-12-20.md
[router]: ../decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md#live-router-refusal-at-2026-12-20t223239-0500
[interrupted-adds]: ../../package/git-policy/cli/doc/checking-interrupted-zfs-adds-on-a-real-guest-2026-12-20.md
[cargo-pass]: ../../package/cargo-shadow/cli/doc/lean-deadline-on-the-installed-command-2026-12-21.md
[pi-start]: ../../package/pi-shared/subagent-driver/README.md#check-a-start-after-a-merge-to-the-drivers-source

#### Open work and what clears it

- **After the reboot of 2026-12-19 20:51:57**:
  the after-reboot page's checks are done but for the ones it still lists
  ([what to check after the owner's next reboot](what-to-check-after-the-owners-next-reboot.md));
  the starter `start-each-waiting-brief-after-the-reboot-20261219-2055` and the agent watch run again.
- **mvm's Google Cloud rounds are all on `main`**.
  `local-beam-gcloud` takes the cheapest machine,
  so work only Beam can do names `beam` itself (owner,
  2026-12-22).
  Prefer containers,
  and use a virtual machine only for what only one can do (owner,
  2026-12-22):
  `local-beam-gcloud` picks a container unless the call names `--needs-vm`.
  The ZFS guest checks need `kernel-modules`,
  and a whole gate needs `nested-podman`.
  `native.rented.check` and `native.rented.clippy` run in containers.
- **A rented machine outlived its round:**
  a Beam machine whose name began `fg-` (8 vCPUs,
  16 GiB) stood paused from 2026-12-18 at the latest,
  when a round that ended at 21:10 listed it,
  until it was destroyed on 2026-12-19 at 23:13:02.
  No record that is left names its maker.
  Its name and size are not what `run-commit` makes,
  so a direct `mvm create` made it,
  and a round's end deletes only the machines under the round's own prefix,
  which is why it stood.
  One feed line of the round `move-the-fork-site-and-gallery-packages-to-pants` pairs a create with that name:
  a hint,
  no proof.
  The driver's `list-rented-machines-by-prefix-against-running-rounds` names a prefix that stands
  while no running round names it;
  run it at the end of any round that rents.
- **Google Cloud after round 6's live run:**
  no instance,
  disk,
  address,
  snapshot,
  image or Cloud Run job stands (listed at 08:49:58 and 08:57:59 on 2026-12-20).
  What stays is what the probe set up and every run uses:
  the firewall rule `mvm-iap-ssh`,
  the Cloud Router `mvm-probe-router` and its Cloud NAT `mvm-probe-nat`
  (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`).
- **The daily update checks only what it moved** (issue 7117,
  closed on 2026-12-23).
  Not decided:
  what a move of the TypeScript compiler or of a linter selects.
- **The daily update's failed steps and Pants' goal guard (issues 7118 and 7119,
  at 2026-12-20T16:21:11-05:00)**:
  on `main` since 2026-12-20 16:09:18:
  a failed step files or comments one issue and the run ends with status 1 after its other steps and landing;
  a package patched at an exact version is held before pnpm runs;
  a guard test fails on a Pants goal and target pair that cannot run.
  Issue 7118 closes after a night shows a failed step as an issue with a failing status.
  The December 21 run had no failed step and the logger check passed in 2.8 seconds.
  Issue 7119's cause is open;
  the next failure keeps its error text.
- **IDE inspections.**
  No tool row provides `rust-analyzer` when an agent runs the IDE's Rust inspections.
- **Interrupted ZFS adds** (issues 7133,
  7138,
  7148 and 7152 are closed).
  After an interruption check that the slot's `.git` is a file before working in it.
- **Misuse is met in what we ship,
  by a program (at 2026-12-20T17:42:34-05:00)**:
  the decision record of 2026-12-19 has the owner's words in its section
  "What we ship is hardened against misuse deterministically,
  before and after",
  and the survey is `doc/planning/misuse-shapes-across-what-we-ship-and-what-to-harden.md`.
  On `main` from it:
  the landing tool and the driver's commands refuse what they cannot do (12:32:48),
  the daily update's failed steps and Pants' goal guard (16:09:18),
  and the mends of the landing tool's first afternoon (17:26:49):
  a red wave names its red check and reruns a many-check wave one by one,
  the send-back resumes the newest attempt that has a session,
  the agent watch survives a slow read of its own files and says why it ended,
  and a landing waits until no process works in its checks worktree.
- **Kept,
  and no work of its own (at 2026-12-20T11:15:13-05:00)**:
  three reminders the task list held are kept here instead.
  The handover's cut sections are read once,
  now that the driver's issue on the wait after `SIGKILL` exists,
  before their content is taken as living elsewhere.
  The questions that are left for the owner are in [questions for the owner](questions-for-the-owner.md),
  to be asked in one sitting when the owner opens one.
  Issue 6358's commit shapes are all inside the cost rule since the rounds of 2026-12-04;
  what remains is the owner's question of 2026-12-07 in that file,
  whether the bound for a commit that corrects 20,000 files stands,
  which waits for the owner's review of the wrapper's split.
- **Worktrees left after a landing.**
  After a landing check `git worktree list` for leftover `landing-checks-` worktrees.
  A busy clone can be held by a [Buildah overlay][build-context] with its mount outside the checkout.
- **Build cost.**
  Keep reducing the [repeat-build cost](https://github.com/Aquaticats/Monochromatic/issues/7129)
  while keeping builds effective in every checkout.
- **Beam test results (issue 7132).**
  Pi's second run finished.
  Codex verified the named tests and machine teardown and merged the branch at 2026-12-20T20:06:15-05:00.
  [The issue records the results](https://github.com/Aquaticats/Monochromatic/issues/7132#issuecomment-7898365741).
  The full Cargo test task reports incomplete coverage on Beam.
  The push check accepts that result and lists the unavailable tests.
  Leave the issue open until a subsequent Beam run gives a result for each package.
- **Queueing a brief**:
  the helper every `queue-*.py` script read,
  `queue-cargo-shadow-reload-free-install.py`,
  expired with the state folder's scratch on 2026-12-19;
  round 4 was queued by copying the newest folder under `~/temp/agent/waiting-briefs-of-2026-12-16/`
  (its brief's standing header and closing sections around a new title and task,
  its `.branch` and `names.txt`) and appending that folder to `queue.txt`.
  A brief-writing command that lives in the repository is the lasting home:
  `package/pi-shared/subagent-driver` has `write-a-prompt-and-its-batch-entry-from-a-frame`.
- **chromapm:**
  The [installed chooser][gnu-archives] uses the repository's glibc 2.39 baseline.
  Both scopes resolved `cargo-binstall 1.31.0` with `chromapm 0.3.0-alpha.12`.
  The shell's independent Cargo installation remains unchanged.
  Issue 7147 is closed.
  Since `0.3.0-alpha.11` (`708e1bda43e`),
  only the chromapm cache folders are read or written,
  the checkout's old `.cache/toolchain-*` entries are deleted,
  and issue 7025 is closed.
  `0.3.0-alpha.10` is released,
  locked (`abd5c5c5476`) and installed:
  a `sudo` launch installs distribution packages
  (the released binary passed in a throwaway CachyOS container),
  and the checkout's `node`,
  `npm` and `npx` links are gone.
  The [global install][global-node] now reports all tools in sync.
  Branch `fix/chromapm-keeps-a-link-a-systemd-unit-names` holds a withdrawn,
  unchecked commit (`60dad7fe0f3`,
  made with `--no-verify`,
  which rule `CLG` forbids),
  never to be merged.
  The worktree is gone.
- **The Git wrapper.**
  Codex installed [published `0.6.1-alpha.128`][repairs] through `native.install`.
  Both locks and the root handler moved.
  A detached add under a 1,024-descriptor limit and normal removal passed on [the preceding release][cheaper-proof].
  The [standing handler authorization][handler] covers future replacements without a manual backup.
  Use [the release procedure][handler-steps] for the temporary file and comparisons.
  The [guest controls][interrupted-adds] and the installed open-file refusal and retry passed.
  The next whole guest run from `main` still needs to exercise the Beam setup.
  A release note is at most 200 characters.
  Check the original branches before using `chore/november-fixes-tried-together`.
  It combines older work across packages and is not the source for a release.
- **Dependabot**:
  alerts 109 and 110 (`tokio` 0.2 in `package/fy/cli-rust/tests/runner-registry-prefetch/Cargo.toml`) were dismissed as tolerable risk:
  that crate only prefetches a test fixture's `tokio` 0.2 for offline tests,
  and nothing ships or runs it.
- **Pi:**
  the stale-context crash fix is live;
  Vercel Token Pass is installed (the owner adds its key with `/login vercel-token-pass`).
- **The filings:**
  `ivpn/desktop-app#719` with pull request `#720`,
  and `evilsocket/opensnitch#1727` with pull request `#1728`,
  are all ready for review.
  A maintainer's reply is the owner's to answer.
- **Unchanged from earlier:**
  branch `fix/a-value-under-the-empty-key-can-be-read-and-deleted` stands unmerged on `origin`;
  `@monochromatic-dev/type-guard-core` is not on npm;
  the unit `github-refusal-watch-20261218`
  (see [what to check after the owner's next reboot](what-to-check-after-the-owners-next-reboot.md)).

#### Running the driver's commands without Mise

From `package/pi-shared/subagent-driver`,
use `../../../node_modules/.bin/launcher exec -- node src/<command>.ts <arguments>`.
Codex verified the launcher's `node` and `pi` selection,
delivered notes through it and landed the ZFS recovery branch.
The old `mise-free-path.txt` expired with scratch.

[cheaper-proof]: ../planning/cli-git-what-to-keep-when-a-zfs-add-stops-before-the-pointer-exchange.md
[build-context]: ../troubleshooting/buildah-context-overlay-keeps-a-zfs-worktree-busy.md
[handler]: ../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md
[handler-steps]: ../runbook/zfs-checkout-migration-and-boot-setup.md#the-release-that-unmounts-at-the-slot

### `mvm` at 2026-12-25T03:31:00-05:00

Reports and run folders lie in the session's scratch
(`~/temp/agent/resume-codex-session-01a295da-2026-12-22`,
its `keep/` and `match-old-tests-with-rust-tests-run-folders/<name>/summary.json`).

- **The Windows computer and the Mac as hosts**
  ([the owner's answers](../decision/owner-answers-of-2026-12-25-on-the-windows-computer-and-the-mac-as-hosts-of-mvm.md)).
  Trials that run:
  `mvm-windows-sandbox-in-the-signed-in-session`,
  `mvm-hyper-v-machines-on-the-windows-computer` (Linux),
  `mvm-a-windows-machine-under-hyper-v`,
  `mvm-a-macos-machine-through-utm` (the owner gave the Mac's permission at 03:28),
  `mvm-a-windows-arm64-machine-through-utm`.
  Linux through UTM works
  (`keep/mvm-can-utm-do-it-on-the-mac-report-2026-12-25.md`).
  Next:
  one design for both computers,
  a DeepSeek review of it,
  the questions it leaves for the owner,
  then writers.
- **Amazon.**
  The account is set up and `mvm --backend aws sizes` answers from it.
  Spot limits at 03:19:
  32 processors each in `us-east-1`,
  `us-west-2` and `eu-west-3`;
  64 are asked for in `eu-west-3`.
  Two writers:
  AW1 (`sizes` took eight minutes and lost two regions under load) and AW2 (make,
  reach and end a machine;
  `session-manager-plugin` is not installed here,
  its source is `aws/session-manager-plugin`,
  Apache-2.0).
  Then `run-commit` there.
- **An Android emulator on a rented graphics card** works at Google
  (Tesla T4 with KVM;
  `keep/one-android-emulator-on-a-google-graphics-card-report-2026-12-25.md`).
  A second trial with two at once runs:
  `two-android-emulators-on-one-google-graphics-card`.
  Then an option for the card,
  after the session "gcloud vs Beam for MVM" has landed its KVM and price rule.
- **`local-beam-gcloud` becomes `auto`.**
  The owner,
  about 03:18:
  "Rename local-beam-gcloud in a more generic way.",
  and at 03:23:
  "And auto is good."
  It waits for the same session,
  which says when its branch is on `main`.
- **The size of a rented machine** follows the cost of the whole job (rule `CPF`).
  `mvm` is to record size,
  time and cost for each job and to pick the size itself.
- **On `main` since tonight:**
  a Google zone without room for the disk is passed over
  ([issue 7312](https://github.com/Aquaticats/Monochromatic/issues/7312);
  closes when a real run passed one),
  waiting runs ask every 20 seconds,
  the shared Gradle switch.
- **Found and not begun:**
  a clean-up that is itself cut off leaves its machine;
  about 40 kept disks fill the disk limit of `asia-south2`,
  two of them overdue;
  a template whose disk is gone;
  a merge of many files loses to small commits,
  and a commit that lands before the checkout has taken it over left conflict markers in three `package.json` files.

### Older issue references

The list includes other projects for historical context.
Apply the [assignment][ownership] and each separate decision before acting.
The old Mise hold quoted in these entries is historical.

- 96 docs:
  integrate PlantUML rendering pipeline for architecture diagrams.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 97 docs:
  implement automated API documentation generation from TSDoc comments.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 98 perf:
  optimize PlantUML-generated SVGs (drop redundant attributes,
  optimize fills).
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 108 build:
  audit tier 3 dependencies per AUDIT.md queue
  (type-fest,
  ts-pattern,
  dot-prop,
  find-up,
  nano-spawn,
  execa).
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 128 build:
  add bundle-size budgets and regression testing per package.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 136 security:
  implement Subresource Integrity (SRI) for all externally-loaded assets.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 201 feat(exa-search):
  migrate search provider from Exa to Linkup.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 260 catalog-tighten:
  support Bun catalogs.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 261 catalog-tighten:
  support Yarn Berry catalogs.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 262 catalog-tighten:
  support Deno catalogs.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 263 catalog-tighten:
  support vlt catalogs.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 275 Build remote MCP artifact materializer proxy.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 1618 inference-canary rule-module discovery still points at the pre-rename packages/ tree
  and fails the entry point at import.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 1649 Root Dockerfiles run unpinned curl-piped-to-shell installers while their base images are digest-pinned.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 1658 Package test:unit tasks run dist-importing unit tests without a build dependency.
  Owner:
  "Hold until Pants (Recommended)";
  open to work since the hold ended;
  branch `fix/unit-tests-run-against-what-was-just-built` stays unmerged.
- 1762 Unit tests bound wall-clock elapsed time that the parallel test:unit runner can stretch past.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 6358 Hold a wrapped Git commit to the larger of five seconds and twice real Git's time.
  The owner's question of 2026-12-07 still waits in the owner list;
  open to work since the hold ended.
- 6383 Git discard guards.
  The warning for an overwrite outside the worktree landed in `cf852f4a510`.
  Compare the other states with current code and the [branch report][kept-branches].
- 6426 Git branch and package repair findings.
  Commit `758c9d636d0` addressed the destination removal identified by the [branch report][kept-branches].
  Do not implement the same repair again.

[kept-branches]: ../../package/git-policy/cli/doc/what-the-branches-held-for-the-zfs-switch-still-hold.md

- 6996 git-policy-cli:
  every command tries to remove a held worktree and prints a line
  for each leftover staging record.
  Fix on `main` since 2026-12-16;
  open to work since the hold ended.
- 7004 git-policy-cli:
  an add waits five minutes to settle a clone another mount namespace holds,
  then goes the way that was open at once.
  Fix on `main` since 2026-12-16;
  open to work since the hold ended.
- 7010 Git link repair.
  The [service measurement][repairs] covers successful calls.
  Check a real handover where no service claimed the request.
- 7019 Git branch query.
  The [retry controls][repairs] passed.
  Check the report on an actual failed query through the installed version.
- 7022 ssg-aquati.cat:
  a commit that only moves line breaks marks posts as updated
  and reorders the front page.
  Fix landed 2026-12-19 and stays:
  owner chose "Keep both (Recommended)";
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

## How the work is laid out

The levels are Linear's,
by the owner's word of 2026-11-23.

- An **initiative** is a broad effort with a reason behind it.
  It lives on this page,
  one heading each under "Initiatives".
- A **sub-initiative** is one outcome inside an initiative that takes several runs to reach.
  It lives on this page under its initiative:
  the outcome,
  the state,
  what comes next,
  and where its records are.
- An **issue** is one run or one action with one end that can be checked.
  While it is being worked it is an entry in the coordinating session's task list,
  marked in progress only while a run on it is live.
  A defect,
  or work nobody is on,
  is a GitHub issue (`doc/agent/issue-tracker.md`).

Neither an initiative nor a sub-initiative is ever an entry in the task list.

## Standing directions

Each is the owner's,
and each stays in force until the owner changes it.

- At 2026-12-10T11:49:04-05:00 the owner declared the split finished.
  The [split handover][split-result] records the passing tree check and the decision.
  Questions held in [the owner list](questions-for-the-owner.md) stay there until the owner opens the review.
- Where work runs follows `AGENTS.md` rule `LXO`.
  Rented work goes to spot capacity first,
  and to on-demand capacity when spot is unavailable.
  Use guests only when required and install verified prebuilt archives.
  The [compute and release decisions][compute] distinguish today's policy from previous providers.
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
  over everything merged since the last one
  (`doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md`).
- Authorization to dispatch an alpha still follows [the release timing rule](../../AGENTS.md#when-to-release).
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
  and a step waits only for an input it names or for a failure on record
  ("How work is run side by side").

[deployed-git]: ../runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha106-after-the-reboot
[alpha-checks]: ../decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md
[judgment]: ../decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md
[split-result]: the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md
[compute]: ../decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md
