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

## Current state at 2026-12-30T15:47:42-05:00

- Git wrapper.
  Release `0.6.1-alpha.153` is installed for the account since 2026-12-30 04:34:58;
  root keeps `0.6.1-alpha.152`,
  because nothing root's code reaches has changed;
  `//package/git-policy/cli:native.release.root-part` answers that question for two versions
  ([the owner's answer and the measurement][owner-answer-153]).
  Its ZFS suite and its release check are green.
  A rehearsal of a release runs both long checks since 2026-12-29 21:43,
  and its wait names how each ended.
  The drop-in of [the silent journal's page][silent-journal],
  section "Mount /var/log before the flush",
  is installed too and works from the next boot on.
- Release rule (WNR):
  only an alpha for a critical bug or speed fix goes out without the owner;
  every other release waits for the owner's yes.
- `cargo-shadow` `0.1.5-alpha.73` is out and installed on 2026-12-29;
  its cleanup also clears old build intermediates inside a checkout by their age.
- For the checks:
  a try on a rented machine runs the second test package too,
  adds the tests of changed Rust source files,
  checks every changed Rust package's format and Clippy,
  and runs the controls that ask for Btrfs on a Btrfs folder;
  tests that took a minute take seconds,
  and the Git packages of the push checks come from a cache.
- Every ZFS guest test that had no program to start it has one now:
  the workflow runs the joined modules,
  and its restart job runs the two that need a restart.
  The four live tests of a worktree removal run there too,
  built in a job of their own.
  Both fuzz tasks of `cli.fuzz` were green in the nightly run of 2026-12-29
  ([52520269677](https://github.com/Aquaticats/Monochromatic/actions/runs/52520269677)).
- `mvm`.
  `auto` is the combined provider of this computer,
  Beam,
  Google Cloud and Amazon.
  The dev-tools images are on `main` ([the plan][dev-tools-plan]).
  Google Cloud holds its first image since 2026-12-23;
  no Beam template has reached 24 hours yet.
- Pi.
  The stale-context crash fix is live;
  Vercel Token Pass is installed,
  and the owner adds its key with `/login vercel-token-pass`.
  [DeepSeek writes and Sonnet reviews][writing-models].
- Open checks of installed repairs:
  issues 7019,
  7155,
  7191,
  7243 and 6556 have not been met since their repair;
  6996 was met again on 2026-12-24.
  The owner's four answers of 2026-12-24 stand in [their record][owner-answers-2026-12-24],
  and the answers of 2026-12-29 stand in [their record][owner-answers-2026-12-29].
- Filings ready for review:
  `ivpn/desktop-app#719` with pull request `#720`,
  and `evilsocket/opensnitch#1727` with pull request `#1728`.
  A maintainer's reply is the owner's to answer.
- Earlier notes:
  `@monochromatic-dev/type-guard-core` is not on npm;
  the unit `github-refusal-watch-20261218` stands in [what to check after the owner's next reboot][next-reboot].

## Open work

Task numbers are the session's task list.
The items of the wrapper's releases hold the state of 2026-12-30T15:47:42-05:00.

### With authors

What an author finishes is read,
has its quick checks and its own tests green,
and goes to `main` without a whole GitHub run first
([decision][no-whole-run-first]);
the run of `main` is the whole test.
A change of ZFS code gets one run of the ZFS suite before.

- A new worktree is made faster (task 114,
  [the steps of real adds][add-seconds]).
  65 real adds with `0.6.1-alpha.153` until 2026-12-30 12:47 took a median of 3.9 seconds,
  between 3.2 and 5.4;
  42 adds with `0.6.1-alpha.152` took a median of 6.1.
  The relink already runs after the answer in every one of them.
- On `main` and waiting for version 154 of the wrapper,
  which goes out after the owner's yes:
  a notice about a saved merge whose branch is gone is told once and removed (`0b12eaa4a80`);
  the compiled rules stay ready in the repository;
  what cut-off worktree adds left behind goes by itself,
  and `doctor` only counts missing folders about which nobody can do anything (`49459e685a4`);
  the service clears once a day what the services of removed worktrees left (`67dff12e4c3`);
  what the reading of the whole version found is mended (`c71ca592bf1`,
  its run of `main` is green).
  The rehearsal of 2026-12-30 was green in its release check;
  one ZFS guest test was red,
  because it looked once at a process entry the manager had not cleared yet.
  The test waits for that now,
  and starts its holders so that they are in place when it looks (`cbc3a460ec1`,
  ten green rounds before,
  its run of `main` is green).
  Root keeps `0.6.1-alpha.152`:
  nothing of our own code that root runs has changed.
  Run `//package/git-policy/cli:native.release.root-part` for the commit that is released.
  It leaves the versions of outside libraries out since `8aaf15e99b7`.
- The nightly update of the Cargo locks gave up every new version over one crate it refused
  ([issue 7335](https://github.com/Aquaticats/Monochromatic/issues/7335)).
  Since `7ce0bce7a21` it holds back only the crate that brought the refused one in;
  the 32 versions that had waited are on `main` since `ccf04364e32`.
  It reaches the nightly run with the next release of `cargo-shadow`,
  for which the owner is asked.
- The nightly push checks of 2026-12-30
  ([52743770875](https://github.com/Aquaticats/Monochromatic/actions/runs/52743770875)) were red for reasons the runs of `main` do not show,
  because some checks run only at night.
  The repairs are on `main`:
  the editor's guard checks (`8c69c8e93c9`),
  the Wayland image (`4ebac5ba9e0`),
  the Windows image of the player (`c2a58f4c255`) and the stop test (`97d7eb0f9a1`).
  The macOS check of the semantic bridge got no machine from GitHub in 43 minutes and was cancelled.
  The next nightly run shows whether they stay green.
- Container images that call `podman build` themselves stop when one CachyOS mirror lacks a file.
  Those of the mutation tests,
  `search-shadow`,
  the terminal recorder,
  the repository linter and the player's tools are built through the shared builder on `main`,
  and those of the Git wrapper try another mirror by the same means (`c709dacdf45`).
  `package/agent-wall` is named in [issue 7375](https://github.com/Aquaticats/Monochromatic/issues/7375),
  with a second way its image turned `main` red on 2026-12-30.
- The nightly `CodeQL` run of 2026-12-30 was cut off at 90 minutes in its Rust part;
  the limit is 140 minutes since `ab5d5cd6f77`.
  The next nightly run shows whether that is enough.
- [Issue 7372](https://github.com/Aquaticats/Monochromatic/issues/7372):
  two README recordings do not replay yet,
  `watch-updates-and-warns` of `file-enforcer/cli`,
  which needs file watches in containers again,
  and one of `secret-store/cli`,
  whose build finds no crate `age` without a network.
- `forbidden-strings --all` respects a `.gitignore` outside a repository since `004508521486`;
  [issue 7198](https://github.com/Aquaticats/Monochromatic/issues/7198) closes when a released scanner with it is in use.
  Issues 7295,
  225 and 222 wait for the same release.
  What changed since 0.7.0 stands in `package/forbidden-strings/cli/CHANGELOG.md`;
  the version would be 0.8.0,
  because five forms of rule files are refused now.
  The dry run of its release was green on 2026-12-30,
  and the owner is asked.
  A check that turns red when a scan gets slower is being written
  ([issue 228](https://github.com/Aquaticats/Monochromatic/issues/228));
  the release does not wait for it.
- The tests of the music player on Windows and macOS runners use the locked `cargo-nextest` since `dcae60db0c3`.
  Its Flatpak job got the same change and shows it at the next release of the player.
- [What TypeScript unit tests write into the home of whoever runs them](../audit/which-unit-tests-write-into-the-home-of-their-runner-2026-12-30.md) is measured:
  an empty home at a short path breaks three of 2,779 files.
  [The wrapper's Rust tests](../audit/which-rust-tests-of-the-git-program-write-into-the-home-of-their-runner-2026-12-30.md)
  are measured too:
  one of 16,459 fails with an empty home.
  The change waits for the discussion of
  [issue 7374](https://github.com/Aquaticats/Monochromatic/issues/7374).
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

- Whether version 154 of the wrapper is released and installed for the account.
- Whether the scanner `forbidden-strings` is released as 0.8.0.
- Whether Pi sessions still get the limits planned in August
  ([issue 470](https://github.com/Aquaticats/Monochromatic/issues/470)).
- Whether `cargo-shadow` is released and installed with the repaired updater;
  until then no Rust library moves in the nightly update.
  Asked on 2026-12-30 from 08:43 to 10:43 and,
  with the three others,
  from 12:48 to 14:48,
  both times without an answer.
- Whether the number of file watches for containers is set back to normal.
- Whether version 0.2.0 of the library `sqlstate` is allowed,
  although it names another source than before.
  Only `jsonschema` 0.68.0 waits for it.
  These four stand in [the questions with what was checked][owner-questions].
- How tests get a home of their own by default,
  so that none reaches real state or another test's
  ([issue 7374](https://github.com/Aquaticats/Monochromatic/issues/7374)).
  The owner said on 2026-12-30:
  "Open a gh issue about this.
  We'll discuss it further in the future."
  Nothing of it is built before that.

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
[owner-answers-2026-12-24]: ../decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md
[owner-answer-153]: ../decision/owner-answer-of-2026-12-30-on-version-153-and-the-part-that-runs-as-root.md
[owner-answers-2026-12-29]: ../decision/owner-answers-of-2026-12-29-on-two-releases-three-issues-and-the-backup-of-branches.md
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
