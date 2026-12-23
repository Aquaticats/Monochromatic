# Handover for mvm, Git, Pi, chromapm and the shadows

## Scope and priority

Codex owns the [assigned areas and their relevant older issues][ownership].
Prioritize active breakage and risk to work.
Cover `package/mvm` and its MCP integration,
the Git wrapper and its dependencies,
the Pi driver and plugins,
`chromapm` and the Cargo,
pnpm and search shadows.
Include Windows guests.
Native Windows and Mac work and separate owner holds stay outside the assignment.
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
- **The repository linter at zero** ([issue 6267](https://github.com/Aquaticats/Monochromatic/issues/6267),
  rule `LN0`,
  [answers](../decision/owner-answers-of-2026-12-23-on-the-repository-linter.md)).
  The lint step of GitHub's check of `main` passes.
  Left:
  the release of the linter with the two repairs named under the next point,
  its update here,
  and then a run over the whole tree.
- **A commit sets missing line breaks.**
  An independent review (Claude Sonnet,
  2026-12-23) found that the rule itself could change what a document says:
  it split `::: warning` and `!!! note` markers,
  joined short lines such as `$$` or `{% endif %}` with their neighbours,
  and put spaces into Chinese text.
  The rule stays off for commits until the repair is released.
  - `fix/monochromatic-lint-the-line-break-rule-takes-linear-time`
    (its name is older than its content) makes the rule only add breaks,
    and has the speed repair of
    `fix/monochromatic-lint-line-breaks-cost-by-size-not-by-findings` merged in.
    Each branch passed the linter's whole suite by itself on 2026-12-23;
    the merged state has not been tested yet.
    Two runs over every Markdown and Rust file of the repository decide whether it goes to `main`:
    no line may hold more than its original held,
    and the fast version must report and fix the same as the released one.
  - `feat/git-policy-cli-the-commit-sets-missing-line-breaks` is the wrapper's side.
    Open there:
    the replacement of the file in the worktree must keep attributes and newer edits
    (measured on that branch in
    `package/git-policy/cli/doc/what-the-line-break-fix-adds-to-a-commit-2026-12-23.md`).
  - After both:
    the release,
    the rule in `monochromatic-git-policy-cli.config.jsonc`,
    and one sentence in `README.md` that a commit with `-p`,
    `-i` or `--include` can be refused when a rule has the severity `error`.
- **[Issue 7138](https://github.com/Aquaticats/Monochromatic/issues/7138)**
  on `fix/git-policy-cli-compare-an-interrupted-add-with-a-fresh-copy`
  ([plan](../planning/cli-git-what-to-keep-when-a-zfs-add-stops-before-the-pointer-exchange.md)).
  A guest run of `361cf1064ee` passed 28 arms and failed 9.
  The causes of all nine are repaired:
  the comparison clone gets a destruction plan before the root handler is asked to unmount it
  (the installed handler needs no update),
  an unmounted clone is mounted before it is judged,
  an add without its first record is compared with its origin snapshot,
  and four arms had expected or served the wrong thing.
  The rented guest run of `a601c151e08` passed 36 of 39 arms on 2026-12-23;
  the account arm failed only because one of the three left its worktree behind.
  Two of the three found the folder of a comparison clone that
  `a_refused_settle_leaves_a_state_git_worktree_remove_clears` had left:
  `git worktree remove` clears the worktree and not its comparison clone,
  and `the_clone_holds_only_the_adds_changes` drops the message of a failed cleanup when the trees differ.
  The third is a defect of the test:
  `run_the_real_handler` in `binary_zfs_add_guest_tests.rs` starts the root handler without `ZEVENT_HISTORY_DSNAME`,
  so a sweep held by the spent pass budget (one second per minute) cannot see the waiting mount request.
  Real ZFS events name the dataset.
  A second run on libvirt goes through the same arms and then the power cuts,
  which need the wrapper those arms compiled in the guest.

  An independent review of the branch (Claude Sonnet,
  2026-12-23) asked one question:
  can it delete,
  overwrite or hide something a person wrote?
  No release before the first four are repaired:
  - repaired on the branch:
    a file saved after its entry was compared and before the clone is unmounted was destroyed with the clone.
    A watch on every folder now lasts from before the comparison until after the unmount,
    and any change keeps the tree;
  - a file or link named `.claude` or `.claude/cli-git-trash` is accepted without a look;
  - the mode,
    the owner and the attributes of a folder are not compared;
  - repaired on the branch:
    mounting an unmounted clone hid files a person had put into the empty slot.
    The root handler's own sweep does the same;
    its repair stands on `fix/git-policy-cli-a-mount-never-covers-files-in-the-slot` and comes with a later handler.

  After them,
  because they leave things behind and lose nothing:
  - a kill after a difference was found,
    or a cleanup that failed,
    leaves the comparison clone for good:
    the shortcut for a kept tree returns before the cleanup,
    and `git worktree remove` does not know the clone.
    The guest run met this one,
    so it is repaired before the release too;
  - the pointer of the comparison folder is written without an atomic rename,
    so a kill there blocks every later comparison;
  - an add whose restore made or removed a folder is always kept;
  - when the root handler does not answer,
    every Git command the wrapper forwards waits another 30 seconds,
    `git status` too:
    measured twice in a row on 2026-12-23 through the production seams.
    The mount that times out leaves no record of a kept tree,
    so nothing stops the next command.
    This one is repaired before the release as well,
    after the present writer of `add_proof_fresh_clone.rs`:
    the unanswered proof is remembered beside `<slot>.kept-tree`,
    the shortcut for a kept tree answers from it,
    it goes with the add's other records
    (also in the explicit removal,
    which leaves four of them behind today),
    and the handler is asked again once it has answered anything since.

  The review found no way for a destruction plan to reach a clone a person works in,
  and none for a killed command to make a later one destroy another worktree's clone.
  Then a guest run with a new arm for the first finding,
  the release and a new measurement of a worktree's creation.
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
  A rented check on Google Cloud without an image took 955 seconds,
  209 of them for the preparation;
  the second one,
  with the image,
  prepared its machine in 96 seconds.
  Left:
  `feat/monorepo-task-core-exec-the-daily-update-renews-the-mvm-images` lets the daily update renew the images;
  it waits for `mvm update --only-what-changed`,
  because `mvm update` downloads over 7 GiB and installs Windows anew each time.
  No Beam template has reached 24 hours yet.
- **One start path for Pi agents.**
  The owner,
  2026-12-23:
  "This is a good opportunity to de-dup start paths too."
  [The map and the plan](../planning/one-start-path-for-pi-runs.md).
  On `main`:
  the three start commands read one list of options,
  and one table holds every default.
  Next,
  one agent each:
  one check of values (`refactor/pi-shared-subagent-driver-one-check-of-the-values-of-a-run`),
  one serializer,
  then the plan's tasks 2 to 4.
- [Issue 7197](https://github.com/Aquaticats/Monochromatic/issues/7197) closes when the commit service has backed up a linked worktree with a new LFS file.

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
  Keep automatic rollback and continue looking for a cheaper proof for issue 7138.
  The conditional include,
  staged LFS input and changed working file controls failed before the repairs
  and passed in `7080bf83995`.
- **Check automatic backups that carry LFS files.**
  The fix for [issue 7197](https://github.com/Aquaticats/Monochromatic/issues/7197) reached main in `70c75fc27e1`.
  Git must read the private settings before an upload depends on them.
  The [profile rule on this machine][lfs-settings] also lets the installed `0.6.1-alpha.135` read them.
  Close the issue after the service backs up a linked checkout with new LFS files
  and a release carries the fix.
- **Check Pi use after the router change.**
  The live `auto` refusal and reply for issue 6966 are [recorded with the Qwen decision][router].
  Keep using the [post-merge start][pi-start] after driver changes.
- **Keep the separate sign-off hold on issue 6376.**
  Codex checked the [scheduled passes][cargo-pass] on the installed release.

[lfs-settings]: ../troubleshooting/apparmor-git-profile-denies-the-wrappers-private-lfs-settings.md
[late-mount]: https://github.com/Aquaticats/Monochromatic/issues/7170
[shared-commands]: ../planning/sharing-guest-operations-and-pi-configuration-across-commands.md
[pi-limits]: ../planning/pi-resource-limited-execution.md
[retries]: ../planning/cli-git-what-to-keep-when-a-zfs-add-stops-before-the-pointer-exchange.md
[mvm-guest]: ../../package/mvm/cli/doc/how-mvm-checks-guest-downloads.md
[daemon]: ../../package/pi-shared/subagent-driver/doc/how-ending-a-run-stopped-another-clients-libvirt-guest.md
[first-night]: https://github.com/Aquaticats/Monochromatic/issues/7117#issuecomment-7920149555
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
  Left:
  issue 7038 closes after the next real-ZFS guest run at Beam from `main` passes.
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
- **Three network gateways are left from rented guest runs.**
  mvm made a Cloud Router with NAT on Google Cloud in `us-west3`,
  `us-south1` and `northamerica-northeast2`.
  Remove each with `mvm --backend gcloud remove-network` once no session has a machine in that region.
  Leave `asia-south2`.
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
- **The daily update checks only what it moved (issue 7117,
  at 2026-12-20T12:18:36-05:00)**:
  on `main` since 2026-12-20 12:14:01,
  as the decision record of 2026-12-19 has it in its section "The daily update checks only what it moved,
  and the design is to be built".
  The December 21 service ran from 01:59:39 to 02:14:20.
  The [first full pass][first-night] took 14 minutes 41.393 seconds.
  Of 280 checks selected once,
  274 passed.
  Issues 7140 through 7145 track the six package failures.
  The journal contained no `MDB_` lines and the read-only store walk found all 48 shards whole.
  Check the next scheduled pass with an existing failure list before closing issue 7117.
  A clean night sends no notification,
  as before;
  a report on every night is not built
  (the owner's choice,
  in the decision record's section "A clean night of the daily update stays silent").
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
- **Interrupted ZFS adds (issue 7133).**
  Pi corrected the claim and clone identity checks.
  Codex verified the [guest and landing results][recovery-checks] and merged the fix at 2026-12-20T21:07:10-05:00.
  The installed `0.6.1-alpha.128` also protects copied administration and working drafts during retries.
  Check issues 7148 and 7152 after an ordinary interrupted add.
  Check the next ordinary interrupted add for issue 7133.
  The merged code walks the mounted tree at mount,
  after leave-outs and after restore.
  Codex [timed ordinary adds][recovery-timing] on the same revision with the same root handler.
  The optimized build took 2.03 to 6.02 times as long as the adjacent installed controls.
  After compilation ended the ratios were 4.26 and 4.46.
  These times cover the whole add.
  [Issue 7138](https://github.com/Aquaticats/Monochromatic/issues/7138) tracks the cost.
  The [owner chose automatic rollback][early-stop] and accepted the scans during the search for a cheaper proof.
  [The lookup trial and OpenZFS investigation][cheaper-proof] found no verified replacement.
  Keep the overwrite checks and remeasure any replacement against interleaved controls.
  A guest overwrite kept `written` and `used` at 51712 bytes even after sync.
  Equal byte totals are unsafe as proof of an unchanged tree.
  After an interruption check that the slot's `.git` is a file before working in it.
- **Merges land while the daily update runs (issue 7116,
  at 2026-12-20T17:42:34-05:00)**:
  on `main` since 2026-12-20 about 16:58,
  merged over the same day's failed-step and patch-hold change with both kept;
  its checks are green on `main` run alone.
  It reaches merges with wrapper `0.6.1-alpha.123`.
  Close the issue after a merge is seen landing during a daily update.
  Read `systemctl --user list-timers toolchain-daily-update.timer` for the next run.
  The timer has a randomized delay.
- **New worktrees whose package links were not made (issue 7122,
  at 2026-12-20T17:42:34-05:00)**:
  both parts are on `main`;
  the wrapper's reaches worktrees with `0.6.1-alpha.123`.
  Close the issue after a real new worktree whose offline relink lacked metadata got its links.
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
- **Commit warnings (issue 7124).**
  The installed wrapper warned once on a closing word and accepted both commits in a disposable repository.
  The [check on the published version](https://github.com/Aquaticats/Monochromatic/issues/7124#issuecomment-7897416171)
  still needs an observation in ordinary use.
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

[recovery-checks]: https://github.com/Aquaticats/Monochromatic/issues/7133#issuecomment-7899422794
[recovery-timing]: https://github.com/Aquaticats/Monochromatic/issues/7133#issuecomment-7899639124
[early-stop]: ../decision/cli-git-automatic-rollback-of-an-untouched-mounted-clone.md
[cheaper-proof]: ../planning/cli-git-what-to-keep-when-a-zfs-add-stops-before-the-pointer-exchange.md
[build-context]: ../troubleshooting/buildah-context-overlay-keeps-a-zfs-worktree-busy.md
[handler]: ../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md
[handler-steps]: ../runbook/zfs-checkout-migration-and-boot-setup.md#the-release-that-unmounts-at-the-slot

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
- Use local resources first.
  Once any local resource is at 60% or more,
  and for work that cannot run here,
  use `beam`,
  on spot capacity and on on-demand capacity when spot is unavailable.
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
