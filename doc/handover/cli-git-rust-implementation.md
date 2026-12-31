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

## Current state at 2026-12-31T06:46:00-05:00

- Git wrapper.
  Release `0.6.1-alpha.154` is installed for the account;
  root keeps `0.6.1-alpha.152`.
  Root's part changed on `main` since then,
  so the version after 154 needs one touch of the owner's key;
  `//package/git-policy/cli:native.release.root-part` answers that question for two versions
  ([the owner's answer and the measurement][owner-answer-153]).
  The drop-in of [the silent journal's page][silent-journal],
  section "Mount /var/log before the flush",
  works from the next boot on.
- Release rule (WNR):
  only an alpha for a critical bug or speed fix goes out without the owner;
  every other release waits for the owner's yes.
- `cargo-shadow` `0.1.5-alpha.74`,
  `search-shadow` `0.2.3-alpha.19`,
  `chromapm` `0.3.0-alpha.20` and the scanner `forbidden-strings` 0.8.0 are installed.
- A branch goes to `main` with one command,
  `package/monorepo-task/core-exec/src/land-a-branch-on-main.ts`:
  it merges `main`,
  runs the quick checks and the checks it is given,
  merges into `main` and waits until `origin/main` holds the branch.
- `mvm` goes on as before in its early stage
  ([the owner's answer](../decision/mvm-continues-as-before-in-its-early-stage.md)).
  Its test helpers start under Bun until `mvm` is written in Rust
  ([the owner's answer](../decision/mvm-tests-start-their-helpers-under-bun-until-mvm-is-written-in-rust.md)).
  Before that work starts,
  the owner is asked what "more stable" has to mean.
- Scripts for a Windows host go over standard input as one line,
  because its SSH server sometimes never says that the input ended
  ([what was measured](../troubleshooting/openssh-for-windows-sometimes-never-ends-the-standard-input-of-a-command.md)).
- Programs outside the VPN reach the house over IPv6 since 2026-12-31 05:13
  ([the decision and what was measured](../decision/programs-outside-the-vpn-reach-the-home-network-over-ipv6.md)).
- Pi.
  Vercel Token Pass is installed,
  and the owner adds its key with `/login vercel-token-pass`.
  [DeepSeek writes and Sonnet reviews][writing-models].
- Open checks of installed repairs:
  issues 7019,
  7155,
  7191,
  7243 and 6556 have not been met since their repair;
  6996 was met again on 2026-12-24.
- Filings ready for review:
  `ivpn/desktop-app#719` with pull request `#720`,
  and `evilsocket/opensnitch#1727` with pull request `#1728`.
  A maintainer's reply is the owner's to answer.
- Earlier notes:
  `@monochromatic-dev/type-guard-core` is not on npm;
  the unit `github-refusal-watch-20261218` stands in [what to check after the owner's next reboot][next-reboot].

## Open work

Task numbers are the session's task list.

### With authors

What an author finishes is read,
has its quick checks and its own tests green,
and goes to `main` without a whole GitHub run first
([decision][no-whole-run-first]);
the run of `main` is the whole test.
A change of ZFS code gets one run of the ZFS suite before.

- Every test gets an empty home
  ([decision](../decision/every-test-gets-an-empty-home-by-default.md),
  [issue 7374](https://github.com/Aquaticats/Monochromatic/issues/7374),
  task 470).
  `mvm` has it on `main`,
  and so has the crate that gives it to a Rust test process,
  `package/test-harness/empty-home-rust`.
  With authors are the tests of the checks package,
  on the branch `test/monorepo-task-core-exec-every-test-starts-with-an-empty-home`,
  and the Rust tests of `chromapm`,
  on the branch `test/chromapm-cli-every-rust-test-starts-with-an-empty-home`.
  After them come `cargo-shadow`,
  `pnpm-shadow`,
  `search-shadow` and the Git wrapper,
  and in TypeScript the Pi driver,
  `wg/cli-quicker` and the small packages.
- A finding that stands on `main` already blocks no landing of a branch that did not make it,
  on the branch `fix/monorepo-task-core-exec-a-red-spot-of-main-blocks-no-landing`.
- The checks at GitHub learn that both music players are built from `package/audio-decode/core-rust`,
  on the branch `fix/monorepo-task-core-exec-the-checks-at-github-know-the-new-decoder`.
  Another session writes that crate,
  and `main` is red until both have landed.
- Three small faults of `mvm` on the Windows computer,
  on the branch `fix/mvm-cli-a-line-that-starts-with-cmd-is-a-powershell-line`:
  a line that starts with `cmd` is a PowerShell line like any other,
  a file longer than a command line can be written,
  and a dead deadline task goes by itself after a week.
- The tests of `mvm` run once a night with their helpers under Node too (task 542).
  It is on `main`;
  the nightly run of 2026-12-31 is the first one with it.
- A new worktree is made faster (task 114,
  [the steps of real adds][add-seconds]).
  65 real adds with `0.6.1-alpha.153` until 2026-12-30 12:47 took a median of 3.9 seconds,
  between 3.2 and 5.4.
  Each further step known gains at most 0.2 seconds.
- The nightly update holds back only the crate that brought a refused one in
  ([issue 7335](https://github.com/Aquaticats/Monochromatic/issues/7335),
  task 476).
  The issue closes after one good night.
- The nightly push checks run some checks that no run of `main` shows.
  The run of 2026-12-30 was red
  ([52743770875](https://github.com/Aquaticats/Monochromatic/actions/runs/52743770875)),
  and its repairs are on `main`;
  the next nightly run shows whether they hold.
  The same goes for the longer limit of the nightly `CodeQL` run.
- `package/agent-wall` calls `podman build` itself and stops when one mirror lacks a file
  ([issue 7375](https://github.com/Aquaticats/Monochromatic/issues/7375)).
- [Issue 7372](https://github.com/Aquaticats/Monochromatic/issues/7372):
  two README recordings do not replay yet,
  `watch-updates-and-warns` of `file-enforcer/cli`,
  which can be tried again since the number of file watches is back to normal,
  and one of `secret-store/cli`,
  whose build finds no crate `age` without a network.
- The screen reader test of the nested session once missed the title of a dialog;
  the cause is not known
  ([what is ruled out](../troubleshooting/gtk4-dialog-screen-reader-test-once-missed-the-title.md)).
  When it fails again it prints the events it got.
- Ten whole rounds with 32 tests at once on a GitHub-like machine are still needed
  before the push check runs two tests for each processor again;
  the wrapper holds one test for each processor until then
  (`package/git-policy/cli/doc/where-the-tests-spend-their-time.md`,
  "More tests at once").

### For the owner, asked when the owner is there

- The Apple developer account:
  a timer asks again on 2027-01-31.

### Write rounds

Write rounds of the pool that lasted minutes have [their page][write-rounds].
They stopped when `zfs_bclone_wait_dirty` went to 0 on 2026-12-27,
and nothing is built.
When an add waits over a minute again,
the page's option of a dataset for each build folder is the next step.

### What closes with one real use

Each repair is in the installed release and has not been seen at work yet:

- a changed index refuses no copy of an add (task 213);
- the service of a deleted repository ends (task 286);
- a held commit lands by itself once its lock is gone (task 259),
  a new one waits behind it (task 268),
  and a commit left out of a held batch says so (task 310);
- two commands that meet one saved merge finish it (task 298),
  and an open merge that Git resolved itself blocks nothing (task 356);
- a stale list of Git refuses nothing (task 320),
  and an index lock whose writer was killed half way goes on proof (task 322);
- a killed removal finishes after a reboot (task 321);
- a mounted worktree is never called unmounted (task 343).

Issues 7376,
7377 and 6443 are repaired on `main` and wait for the release after 154.
Issues 7198,
7295,
225,
222 and 228 wait for a use of the scanner 0.8.0.

### `mvm`

- Machines on the Windows computer (task 170):
  Linux machines without a network under Hyper-V.
- Machines on the Mac (task 171):
  a Windows base for Arm that needs no click,
  and `run-commit` as a measured check.
- Google's machines are reached and changed without `gcloud` (task 247),
  and each job gets the processors it uses (task 181):
  what is left is one measured day.
- The image with the dev tools stays in the cloud for a day (task 27).

### Small things nobody has met

- A sweep of trash that keeps everything says nothing.
- Short object names fail beside an unreadable index.
- `package/ide/app/target/runtime-config` holds state of the IDE's runtime task that no cleanup judges,
  because it is no Cargo output.

### Other open issues

- Open Git wrapper and mvm issues:
  6358 (commit cost bound,
  owner question waits),
  6383 (discard guards),
  6426 (held branches),
  7022 (a line-break commit marks posts),
  7263 (a release waits for a machine GitHub lacks),
  7264 (a restarted add takes minutes),
  7289 (a dead empty index lock),
  7290 (a saved merge behind a held lock),
  7294 (a leftover worktree registration),
  7297 (a run-commit on local-beam-gcloud),
  7298 (one shallow fetch cuts history),
  7313 (conflict markers in untouched files) and 7333 (a Beam command may not start).
- Daily update and Pi:
  7119 (`logger-core.fuzz` lint:types inside the daily update),
  7132 (Beam test results),
  7293 (advisor script review).
- Old issues still open to work:
  96 (PlantUML rendering pipeline),
  97 (API docs from TSDoc),
  98 (optimize PlantUML SVGs),
  108 (tier 3 dependency audit),
  128 (bundle-size budgets),
  136 (Subresource Integrity),
  201 (search provider from Exa to Linkup),
  260 to 263 (Bun,
  Yarn Berry,
  Deno and vlt catalogs),
  275 (remote MCP artifact materializer proxy),
  1618 (inference-canary pre-rename `packages/` tree),
  1649 (unpinned curl-piped installers in root Dockerfiles) and 1762 (unit tests bound wall-clock elapsed time).
- The Git defect behind the refused push option has [its page][git-push-defect];
  the owner writes and sends the report,
  and the runbook says how.
- After a landing,
  check `git worktree list` for leftover `landing-checks-` worktrees;
  a busy clone can be held by a [Buildah overlay][buildah].
- IDE inspections:
  no tool row provides `rust-analyzer`.

## Where things are

- Reports and measurements:
  [the add cost after alpha.143][add-cost],
  [where a worktree add spends its time][add-times],
  [the pool's write cycles][pool-write-cycle],
  [the build folders][build-folders],
  [what makes a ZFS write round last minutes][write-rounds],
  [where the tests spend their time][tests-time],
  [what the Google Cloud probe measured][google-probe],
  [which Google machines can run virtual machines inside][google-kvm].
- Plans:
  [the Git wrapper Rust port][rust-port],
  [the mvm dev-tools images][dev-tools-plan],
  [the AWS backend][aws-plan],
  [mvm on the Windows computer and the Mac][windows-mac-plan],
  [the Pi and Claude spawn commands][spawn-plan].
- How work is laid out stands in [the issue tracker][issue-tracker].
- All questions for the owner are in [questions for the owner][owner-questions],
  to be asked in one sitting when the owner opens one.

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
- Authorization to dispatch an alpha follows [the release timing rule](../../AGENTS.md#when-to-release) and rule WNR:
  only an alpha for a critical bug or speed fix goes out without the owner;
  every other release waits for the owner's yes.
  Ask once planned changes are in,
  saying what its users gain.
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
[owner-answer-153]: ../decision/owner-answer-of-2026-12-30-on-version-153-and-the-part-that-runs-as-root.md
[add-seconds]: ../planning/where-the-seconds-of-an-ordinary-worktree-add-go-2026-12-29.md
[buildah]: ../troubleshooting/buildah-context-overlay-keeps-a-zfs-worktree-busy.md
[aws-plan]: ../planning/mvm-aws-backend-what-it-needs-and-what-the-owner-decides.md
[add-cost]: ../../package/git-policy/cli/doc/what-the-steps-of-a-worktree-add-cost-after-alpha-143.md
[add-times]: ../planning/where-a-worktree-add-spends-its-time.md
[pool-write-cycle]: ../../package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md
[build-folders]: ../../package/cargo-shadow/cli/doc/why-one-day-makes-thousands-of-build-folders.md
[write-rounds]: ../planning/what-makes-a-zfs-write-round-last-minutes.md
[tests-time]: ../../package/git-policy/cli/doc/where-the-tests-spend-their-time.md
[google-probe]: ../../package/mvm/cli/doc/what-the-google-cloud-probe-measured.md
[google-kvm]: ../../package/mvm/cli/doc/which-google-machines-can-run-virtual-machines-inside.md
[writing-models]: ../decision/deepseek-writes-and-sonnet-reviews.md
[rust-port]: ../planning/git-wrapper-rust-port-current-work.md
[dev-tools-plan]: ../planning/mvm-default-images-carry-the-repositorys-dev-tools.md
[windows-mac-plan]: ../planning/mvm-on-the-windows-computer-and-the-mac.md
[spawn-plan]: ../planning/the-pi-and-claude-spawn-commands.md
[issue-tracker]: ../agent/issue-tracker.md
[split-result]: the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md
[owner-questions]: questions-for-the-owner.md
[next-reboot]: what-to-check-after-the-owners-next-reboot.md
[silent-journal]: ../troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md
[git-push-defect]: ../troubleshooting/git-push-dry-run-with-push-options-ends-without-a-word.md
[dirty-main]: ../decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md
[no-whole-run-first]: ../decision/a-change-goes-to-main-without-a-whole-github-run-first.md
