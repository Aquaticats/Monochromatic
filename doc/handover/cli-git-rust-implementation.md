# cli-git implementation handover

## Scope of the work: the Git wrapper, and the driver, mpm and Cargo it is worked on with

The owner has said it more than once,
most recently on 2026-11-10:
"How many times do I need to tell you to focus on the wrapper this session?"
Earlier the same day:
"Focus on the wrapper itself.",
"You focus on the git wrapper.",
"Wait for Pants.
And you focus on the git wrapper.",
and "None for now.
Focus on the git wrapper.
Open a gh issue about this instead."
So every agent slot,
review and audit goes to `package/git-policy/cli` and what it directly depends on to be fast and correct
(the btrfs volume it runs on,
LFS through the wrapper,
its release and install).
Other packages' issues wait,
however many slots are free,
unless the owner names that work.

The owner named more on 2026-11-13,
between 15:25 and 15:27,
when the coordinating session was about to put three choices about the launcher's rate-limit endings to them:
"You're responsible for the driver,
the wrapper,
mpm,
cargo.
If you find a issue you or a subagent fix it."
So an issue found in the Pi run driver (`package/pi-shared/subagent-driver`),
the wrapper,
mpm,
or the way Cargo is run here is fixed by the coordinating session or by a run it starts,
and is not parked as a filed issue or as a question.
What stays the owner's is what the rules reserve whatever the package:
anything sent outside this repository,
anything destructive,
and a choice no measurement settles.

A free slot is filled with wrapper work:
open issues naming the wrapper,
audit and review findings,
jams the wrapper causes under load,
the tokio steps,
and then the layout and TypeScript-port steps they unblock.

Within the wrapper,
jams come first.
The owner wrote on 2026-11-10:
"Prioritize fixing the jams and release jam fixes asap."
and "And you have 62 slots."
Since 2026-11-13 that count is void:
the owner capped this session at four agents at once,
to be raised by bisecting
(section "After the restart:
the owner's cleanup,
a cap of four runs raised by bisecting,
scratch left uncleaned").
(Neuralwatt 20,
Neuralwatt flex 22,
opencode-go 20;
`start-pi-run-if-a-slot-is-free.ts` in the coordinator's scratch gives a run the first pool with room,
in that order).
(Neuralwatt 20,
Neuralwatt flex 22,
opencode-go 20;
`start-pi-run-if-a-slot-is-free.ts` in the coordinator's scratch gives a run the first pool with room,
in that order).
The owner changed the Neuralwatt limits on 2026-11-11 at about 17:05:
"Change flex concurrency to 22-2=20 per model and normal concurrency to 20-2=18 per model.
Neuralwatt said to keep 1 to 2 below the limit because \"a slot frees up a moment after your client sees the response finish,
so a request sent straight away can land as the 23rd\"."
So the pools are Neuralwatt DeepSeek 18,
Neuralwatt DeepSeek flex 20,
Neuralwatt Kimi flex 20 (each per model),
opencode-go 20,
and the qwen plan 4 (comparison runs only);
the Kimi flex 429 of 21:4xZ ("max 22 in flight at once") was that race.
Minutes later:
"Be careful with opencode go as it has a weekly limit and I'm 99% through the weekly limit."
So the opencode-go pool's limit is 0 (no new run goes there) until the owner says the week has reset;
the one run already on it continues,
and if the cap ends it,
it resumes on Neuralwatt.
At about 17:45 the same day,
on the qwen plan (which the 16:35 answer had kept for qwen4-max-preview alone):
"I think there's no point to withholding all Qwen quota to Qwen itself.
Please replace the neuralwatt standard deepseek pool with qwen-token-plan-individual  deepseek-v4.1-flash-1017"
So default runs go first to the pool `qwen-plan-deepseek` (`qwen-token-plan-individual`,
`deepseek-v4.1-flash-1017`,
18 slots,
the size of the pool it replaces),
then to Neuralwatt DeepSeek flex;
standard Neuralwatt DeepSeek takes no new run (limit 0),
and the runs already on it finish there.
Pi lists that model and it answered a test prompt at 17:49.
The plan's own concurrency limit is not stated or measured:
a 429 that names one sets the real number.
A resume whose pool is closed (standard Neuralwatt,
OpenCode Go) now takes the first default pool with room.
And:
"It's Pi's native retry's responsibility to deal with 429s."
The driver on `main` re-prompts after model errors on its own (`MODEL_ERROR_RETRY_CAP` and its siblings in `package/pi-shared/subagent-driver/src/driver-constants.ts`),
and on the driver-port review's 429 both layers retried (Pi at 1,
2 and 4 s,
then the driver three times) before the run ended.
Round 225 (`fix/pi-shared-subagent-driver-leaves-429s-to-pis-native-retry`) takes 429s out of the driver's retry;
`fix/pi-shared-subagent-driver-runs-survive-a-concurrency-429` (driver-side 429 handling,
unmerged since 2026-11-10) does not land,
and round 224,
briefed to bring it onto `main`,
was stopped before its agent started.
Pi's native retry had `retry.maxRetries` unset (Pi 1.5.2's default 3) with `retry.baseDelayMs` 1000,
so it gave up after about 7 s;
asked through the question tool,
the owner picked "Raise maxRetries to 8 (Recommended)",
and `~/.pi/agent/settings.json` now carries `retry.maxRetries` 8 (waits of 1 to 60 s,
about 3 minutes in all,
under `retry.maxAgentDelayMs`' 60 s default),
every other key unchanged.
So a release that carries a jam fix goes out on its own as soon as its gate passes,
other wrapper branches wait for the release after it,
and free slots take jam work first.
On the word-level merge pass the owner wrote the same day:
"there are still ways you haven't tried to make this happen less often,
for example,
using a better algorithm or something."
The pass stays (`package/git-policy/cli/SPEC.md`,
the owner's 2026-11-03 decision),
and an agent is measuring better algorithms against this repository's past merges.

> References below this note that no longer resolve in the tree.
> Each entry gives the value that identifier has now:
> `package/git-policy/cli/doc/closure-lint-suppressions-reader-push-lock-subvolume-index.md`
> is deleted (2026-11-04 `4b1abb1430`) and no path of that name exists today.
> `package/file-enforcer/core/src/watch/notify.ts` is deleted (2026-10-31 `e7b5130459`) and
> `package/file-enforcer/core-rust` serves its job today.

Scratch note 2026-11-08:
the `target/verification/...` records and the `.claude/worktrees/...` folders this document
names never entered the tree.
The first are gitignored outputs of the gate mutation
and interop runs;
the second were lane worktrees removed when their lane closed.
The counts and dates quoted with them are what those runs recorded.

Note 2026-11-08:
`doc/planning/cli-git-commits-never-fail.md` is not in this tree;
it lived on a lane branch and its newest revision is `1fc759ba80` (2026-11-04).
`doc/planning/cli-git-commits-never-fail-review-history-archive.md` never landed either.
`doc/planning/cli-git-closure-lint-suppressions.md` was folded into
`package/git-policy/cli/doc/closure-lint-suppressions.md` on 2026-11-04 by `4b1abb1430`,
and the drafts `doc/closure-lint-suppressions-reader-push-lock-subvolume-index.md`
and `doc/closure-lint-suppressions-service-landing-and-runner-folders.md` never entered the tree.
`doc/runbook/repository-on-the-860-drive-guided-root-script.sh` was replaced by
`doc/runbook/repository-on-the-860-drive-guided-runner.md` on 2026-11-07 by `eb10f2fdb2`.
`package/file-enforcer/core/src/watch/notify.ts` went with the TypeScript file-enforcer on 2026-10-31 by `e7b5130459`.

Note 2026-11-04T22:23:58-05:00:
the program `cli-git-native` is renamed `monochromatic-git-policy-cli`,
the command word `git cli-git` becomes `git monochromatic-git-policy-cli`,
the settings file `cli-git.config.jsonc` becomes `monochromatic-git-policy-cli.config.jsonc`,
and the folders,
logs and service units that carry `cli-git` carry `monochromatic-git-policy-cli`
(the list is in `doc/planning/git-policy-cli-program-rename.md`).
The new names arrive with the first release after this date;
this repository switches its installed program and its settings file when it installs that release.
This record keeps the names of its time.

This page holds only open work and current state of the Git wrapper effort (`package/git-policy/cli`),
per rule H0P.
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

### The coordinating session's open work (2026-12-19T15:02:57-05:00)

This section supersedes the running and queued lists of the 09:30:16 section after it.

#### The chain that releases the old-issue hold

The owner's hold covers every issue filed before 2026-12-18T22:51:20-05:00
and lifts only when Mise is gone from the repository,
this workstation and the Mac
(`doc/planning/the-end-of-mise.md`,
"When the old issues may start").
Steps 1 to 11 and 3b are on `main`;
step 10 landed at 14:56:35.
`task-run` is gone:
step 29's live-scope search prints nothing,
and the ignored leftover folder `package/monorepo-task/cli` was deleted at 15:00.
What is left runs in this order:

1.  Step 12,
    agent `mise-step-12-active-mise-configuration-deleted`,
    finished at 15:08 with every check of the step but the clean checkout without Mise,
    which belongs to step 13;
    it lands after the `chromapm` macOS rows,
    because the landing chain started at 14:57 starts each landing through `mise run`.
2.  Step 13 on this workstation,
    after step 12 lands.
    Read at 15:02:
    `toolchain-daily-update.service` runs `/usr/bin/mise run chromapm:update:daily`,
    `xinyanchen-preview.service` runs `/usr/bin/mise run preview`,
    `~/.bashrc` has two lines naming Mise,
    and the brief starter units and their 22:49:13 timer set `MISE_PATH` and `MISE_BIN`,
    so the starter's launcher must stop needing Mise before Mise goes:
    `start-a-batch.py` in the state folder starts each agent with `mise exec -- node`.
    Its replacement waits for `environment-launcher-command-starts-without-mise`,
    queued 15:06:
    the docs say `launcher exec -- <program>`,
    but at 15:05 nothing provided a `launcher` command
    (no `node_modules/.bin/launcher`,
    no root dependency,
    the package's `dist` unbuilt).
3.  A chromapm release carrying the macOS arm64 rows
    (branch `feat/chromapm-records-macos-arm64-tool-rows`,
    landing third in the chain started at about 14:57).
4.  The Mac,
    by the coordinating session over `ssh m1`
    (the owner's "You do it over ssh (Recommended)" of 2026-12-19,
    quoted in the decision record).
    Read at 15:02:
    macOS 27.2.1 on arm64,
    Mise from Homebrew at `/opt/homebrew/bin/mise`,
    activated by the first line of `~/.zshrc`,
    with `~/.config/mise`,
    `~/.local/share/mise` and `~/.local/state/mise`;
    the Mac's checkout is at neither `~/Monochromatic` nor `/Volumes/MacData/Monochromatic`,
    so find it before the switch.

#### Running and landing

- Landing in turn from about 14:57:
  `fix/core-exec-every-command-case-after-the-noon-landings`
  (the every-command case failed because a cached build replay left `dist` absent),
  `fix/issue-7054-merge-and-daily-update-keep-catalog-entries`
  (the wrapper saves a merge for later while the daily update holds its run lock),
  then the chromapm macOS rows.
  The next wrapper alpha carries 7010,
  7019,
  7034,
  7038,
  7055 and 7054 once 7054 lands.
- `pants-task-targets-take-arguments-again`:
  task targets take arguments again through `pants run` (`mvm/cli:run -- --help` prints the full usage);
  sent back at 14:57 because the landing tool still runs every check through `export-codegen`,
  which breaks on the targets it moved to `run_shell_command`.
  Land it only after the landing tool picks the invocation by target kind.
- `old-toolchain-bin-folder-name-leaves-launcher-and-watch`,
  queued 15:01:
  `//:lint.chromapm-cache-folder-names` has been red on `main` since the environment launcher landed at 10:04,
  on three lines naming the old `.cache/toolchain-bin`
  (a link to `chromapm-bin` on this machine).
- The landing lock serves waiters in arrival order since 14:59:25.
- Wrapper `0.6.1-alpha.118` (7054,
  7055,
  7010,
  7019,
  7034,
  7038):
  release run 50534582296 dispatched at about 15:15 after a green dry run;
  the unit `release-wrapper-alpha-118-after-publish-20261219` waits for its publish,
  then locks,
  installs,
  commits the lock,
  replaces root's copy and runs the gate at Beam with the prefix `gz`,
  logging to `release-wrapper-118.out` and `rented-gate-118.log` in the state folder.
- `feat/chromapm-records-macos-arm64-tool-rows` is on `main` (`20f1be23e04`) with no landing checks run:
  the checks worktree's relink failed three tries,
  and the landing tool then printed `DID NOT LAND`.
  Its checks ran on `main` by hand at 15:17:
  `lint.types`,
  `lint.clippy` and `test` (1543 passed) green,
  `//:chromapm.lock.check` red,
  because the installed chromapm 0.3.0-alpha.6 refuses the new rows
  ("\"macos-arm64\" is not a platform id").
  So the lock and plan went back to their content before the merge at about 15:19,
  keeping the code;
  copies with the rows are in the state folder's `keep/`.
  The rows return after chromapm 0.3.0-alpha.7,
  whose dry run starts after that commit.
  `commit-service-relink-of-the-landing-checks-worktree-fails`
  and `landing-verdict-says-merged-with-checks-not-run` are queued for the two landing defects.

#### Running the driver's commands without Mise

Step 12 deletes the `mise.toml` files that define the driver's Mise tasks,
so from 15:12 on 2026-12-19 the coordinating session runs them directly:
`PATH` is the launcher's declared entries
(`package/environment/launcher/repository-declaration.json` without the old `toolchain-bin`)
plus the 53 folders of `.cache/package-bin-dirs.json`,
written to `mise-free-path.txt` in the state folder;
`pi` resolves only through those package folders.
From `package/pi-shared/subagent-driver`,
`env PATH="$(cat <state folder>/mise-free-path.txt)" ../../../.cache/chromapm-bin/node src/<command>.ts <arguments>`
runs the landing (`land-a-finished-branch-onto-main-one-at-a-time.ts`),
the watch,
the send-back and the report printer
(`print-the-whole-final-message-of-a-run.ts`,
whose output matched the Mise route's at 15:10).
The launcher replaces this once `launcher` is a command.

#### Measured at 14:58

Today's 76 landings spent 130 minutes on checks in all,
under two minutes each on average,
so landing is not what limits the work;
the hold is.

### The coordinating session's open work (2026-12-19T09:30:16-05:00)

This section replaces nothing below it;
the older sections are history this page has not yet been cut down from.

#### What runs the work

- The state folder is `~/temp/agent/small-code-repairs-2026-12-15`:
  `queue.txt`,
  `started.txt`,
  `handled.txt`,
  and `level.txt`,
  which says 24 agents at once.
- The unit `start-each-waiting-brief-from-the-repository-command-20261218` starts each queued brief when a place frees.
  It needs `MISE_PATH` and `MISE_BIN` set,
  and its deadline is 2026-12-18 at 22:33:18.
  The timer `start-each-waiting-brief-from-the-repository-command-20261219` started its successor at 22:34:00 with the same command,
  `MISE_PATH` taken from `mise exec -- printenv PATH` and `MISE_BIN` set to `/usr/bin/mise`,
  and a deadline 43200 seconds later.
  That successor ended at its deadline near 10:34 on 2026-12-19 with no successor of its own,
  so briefs queued after it waited until 10:49,
  when `start-each-waiting-brief-from-the-repository-command-20261219-1050` started with the same command
  and the timer `start-each-waiting-brief-from-the-repository-command-20261219-2250` was set to start the next one at 22:49:13;
  whoever comes after that sets the next timer the same way.
- Ended agents are found with the driver's `wait-for-ended-silent-or-spinning-agents.ts`,
  read with `digest-ended-agents.py` in the state folder,
  landed with `mise run //package/pi-shared/subagent-driver:land-a-finished-branch-onto-main-one-at-a-time`,
  and sent back with the driver's `send-back-an-ended-agent.ts`,
  which since 2026-12-18 at 14:57 clears the agent's handled key itself.

#### Agents running

Each is landed when it ends:

- Landed on 2026-12-19,
  no longer running:
  the workspace writers with `kwin/key-helper` and `music-player/design` (00:58:50),
  `aquati.cat`'s declarations without a cut-over (01:08:41),
  the comparison's fresh copy at 4 to 9 times the old speed (01:12:37),
  and `test-harness/core`,
  `jsonc-edit/core-ts` and `toml-edit/core` (01:13:19).
  `kwin/key-helper:run:dev` and `aquati.cat`'s five publish tasks still read
  `task-run 0 commands, pants 1 commands` in the probe,
  which `the-probe-sees-the-commands-task-run-runs-through-bash` (queued 01:00) fixes;
  a task its package's `task.ts` names gets a prelude under task-run that the comparison does not normalize,
  left alone because the plan deletes every `task.ts`.
- `probe-again-the-machine-renting-tools` cut `mvm/cli`,
  `vm-builder/cli` and `vmsync/cli` over at 0 mismatched,
  and `mvm/cli` reads its provider credentials from the encrypted `.env.local.json` when the environment lacks them;
  it landed at 01:18:20 after one send-back.
  Its landing read RED only on `//:check:files`,
  because the ignored `.config/mise/conf.d/10-bin.local.toml` lacked the new `package/mvm/cli/node_modules/.bin`;
  `file-enforcer write` regenerated it with no tracked change and the check passed.
  A landing that gives a package its first dependency reads RED the same way until that write runs.
- Landed at 22:45:20 as `6335257ec1c`,
  no longer running,
  `ci-setup-puts-pants-on-path-beside-task-run`:
  the first half of the plan's step 22,
  the locked Pants (checked against its sha256) and `node_modules/.bin` on `PATH` in `.github/actions/task-cli-setup/action.yml`,
  with the task-run shims kept.
  `node_modules/.bin` is on `PATH` on this machine too,
  and a generated target in the `workspace` environment spawns bare workspace tools such as `tsrs`.
  Push run 50439367405,
  at `6335257ec1c`,
  ended in success:
  its job log shows `Resolve the pinned Pants archive`,
  the `sha256sum --check --strict` line and `2.33.2` from `pants --version`.
- Landed at 23:08:36,
  no longer running,
  `release-workflows-call-pants-for-packages-already-on-it`:
  steps 24 and 25 for `npm-release.yml`,
  `ide-release.yml` and the preparation line of `music-player-release.yml`,
  each running a generated task with `pants --no-pantsd export-codegen <address>`,
  since `pants run` does not run an `adhoc_tool`.
  `package/ide/app`,
  which has no `package.json`,
  declares its release variables in `pants-tasks.json`.
  `npm-publish.yml` and `pnpr-publish.yml` wait for `config/pnpr`,
  `site-publish.yml` for `ssg/aquati.cat`,
  `kotlin-linter-publish.yml` for `linter/kotlin`,
  and the music-player release's step programs in `package/monorepo-task/core-exec` for step 23.
  `ide-release.yml` and `music-player-release.yml` run only on a version bump or by hand,
  so their rewritten lines are untried until their next release.
  The `npm-release.yml` run on the landing commit,
  50441527577,
  succeeded but skipped "Open or update the version pull request",
  the step holding the rewritten line,
  since its "Select mode" step found no pending version change,
  so that line is untried too until the next changeset;
  the run had no publish job.
- Landed at 23:05:10,
  `doc/planning/the-end-of-mise.md`:
  thirteen ordered steps for removing the rest of Mise after task-run,
  ending in the gate that releases the hold on the old issues;
  its eight open questions wait in `doc/handover/questions-for-the-owner.md` until Pants is done.
- Landed at 22:58:01,
  no longer running,
  `landing-lets-the-wrapper-rebuild-built-file-conflicts`:
  `package/pi-shared/subagent-driver/src/landing-one-branch.ts` refused on its own conflict check
  before the wrapper's merge could rebuild built files,
  so at 22:44:01 the privileged batch's landing printed `NOT merged: conflicts`
  with only the root `BUILD` and `sandbox-deps.json` conflicted.
  The check now only reports,
  and the wrapper's merge decides:
  in a throwaway repository with the installed wrapper a built-file-only conflict landed rebuilt,
  and another conflict still printed `NOT merged: conflicts` and left `main` unchanged.
- Landed at 22:55:58,
  no longer running,
  `toml-test-conformance-finds-its-release-past-the-rate-limit`:
  the release lookup sends `GH_TOKEN` or `GITHUB_TOKEN` when set,
  and the push-checks step passes `github.token`;
  the job token exists only in the workflow environment,
  so passing it by name is the written exception to reading credentials through `env-local-json-core`.
- Steps 23 and later wait for the last package to be cut over:
  the push checks run every package's tasks through task-run,
  so moving them early would stop checking the packages still on it.
  Every package without a `BUILD` at 22:17 has an agent,
  a probe follow-up,
  or this pair.
- Landed at 22:49:04,
  no longer running,
  `route-the-privileged-network-and-guest-batch-through-pants-again`:
  `firewall/ivpn-ipv6-rule-repair`,
  `wg/cli-quicker`,
  `wg/cli-quicker-exempt` and `zfs/request-to-openzfs-kernel-device`,
  each at 0 mismatched on its normal tasks.
  It also carried two `compare.ts` commits,
  `557c4b61f44` and `639d7cc19d7`;
  the probe fix,
  told at 22:50,
  resolves `compare.ts` in favour of its own design when it merges `main`,
- Landed at 23:38:19,
  no longer running,
  `the-probe-compares-the-environment-a-task-is-defined-with`:
  a probe now compares the environment its task is defined with,
  and `compare.ts` keeps this design over `557c4b61f44` and `639d7cc19d7`,
  whose cases it covers.
  It cut over `claude-cpu-cap/daemon`,
  `garage-file-sync/linux-client`,
  `plasma/systemtray-two-rows`,
  `repository-link/check`,
  `terminal-exec/cli` and `crate-release/cli`,
  each probe at 0 mismatched;
  `repository-link/check`'s last normal comparison read 1 mismatched only on `format:dprint`,
  which failed in both arms because the fresh Beam template had no `dprint`,
  and its earlier comparison with the tools installed read 0 mismatched.
- Queued at 23:39 by `queue-probe-again-after-the-probe-fix-lands.py` in the state folder,
  the eight `probe-again-…` agents probe again,
  in parallel,
  the other packages whose normal tasks read 0 mismatched
  (`test-harness/core`,
  `toml-edit/core`,
  `jsonc-edit/core-ts`;
  `config/tofu` and the Qwen listing,
  whose probe also differs in its command sequence;
  `linter/kotlin` and `music-player/android-app`;
  `mutation-test/cli-cargo-mutants`;
  `done/app`,
  `done/variant-postcss` and `pi-shared/subagent-driver`;
  `pi-plugin/openai-fast`,
  already cut over,
  whose `verify:installed` probe also shows a shell and nested-Mise wrapper;
  `ssg/aquati.cat`;
  `mvm/cli`,
  `vm-builder/cli` and `vmsync/cli`).
  Both briefs carry the owner's rule of 2026-12-18
  (`doc/decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md`,
  section "A task's environment may be fixed in the program").
- Landed at 21:03,
  no longer running,
  `the-watch-reports-every-end-of-a-reused-name`:
  `route-the-upstream-fork-mutation-batch-through-pants` ended its first run at 11:28:14,
  which wrote its key to `handled.txt`,
  so the end of its second run at about 20:10 was never reported,
  and its finished branch waited about forty minutes until a check of the slots found it.
  A handled entry now names its run folder;
  entries written before 21:03 are bare keys and keep the old rule,
  so a new agent is still named so its first 40 characters differ from every earlier run's.
- Landed at 21:47:47,
  no longer running,
  `merges-rebuild-the-root-pants-files`:
  the Android,
  development-server and container fuzz branches each failed to land only on the generated root `BUILD` and `sandbox-deps.json`;
  the generator now has `--write --root-only` and `--write --root-build-only`,
  and `builtFiles` entries in `monochromatic-git-policy-cli.config.jsonc` let the wrapper rebuild the two files in such a merge
  (`package/git-policy/cli/README.md`,
  around line 8305).
- Landed at 21:18,
  no longer running,
  `landing-checks-read-only-the-merged-commit`:
  a landing's checks run in a fresh worktree of the merged commit,
  so another writer's uncommitted files in the main checkout no longer decide the verdict.
  Its first version,
  landed at 20:25:51,
  failed every check on unresolved package links,
  printed `DID NOT LAND` for merged branches
  and left its worktree held by a `file-enforcer serve`;
  the version landed at 21:18 waits for the wrapper's relink,
  runs the checks with `FILE_ENFORCER_IDLE_SECONDS=1`,
  the setting `package/file-enforcer/cli/README.md` documents,
  and waits for the server's PID before removing the worktree.
  The first landing on it,
  at 21:30,
  ran `pi-shared/subagent-driver:build`,
  `:lint:types` and `//:check:files` in the worktree,
  all exit 0,
  read `LANDED`
  and left no worktree.
- Landed at 23:50:03,
  no longer running,
  `move-nested-wayland-session-to-pants`:
  `nested-wayland-session/cli` at 0 mismatched on its core,
  container and probe comparisons;
  Beam run-commit guests now link the static podman archive's helpers under `usr/local/lib/podman`.
- The retries of the packages earlier steps left on task-run,
  queued at 18:48,
  each brief naming the report that left its packages:
  `move-the-configuration-packages-to-pants` is the last,
  landed at 23:54:20 after one send-back to merge `main` over a `package/monorepo-task/pants-build/README.md` conflict.
  It cut over `config/opensnitch-ebpf-module-rebuild`,
  `dependency-catalog/cli-tighten.matrix` and `env-local-json/core`;
  `config/pnpr`'s four manual tasks were probed before the probe fix landed,
  so `queue-probe-again-pnpr.py` in the state folder queued `probe-again-the-pnpr-registry-config` at 23:51.
  Their briefs are made by `queue-pants-retries-of-the-packages-earlier-steps-left.py` in the state folder.
  The test harness and file-edit libraries retry landed its declarations at 20:03,
  and the Android retry at 20:14:13;
  neither moved a package.
  The mutation,
  hardware watcher and KWin retry landed at 20:51,
  cutting over `hardware-error/watch` and `mutation-test/cli`;
  `kwin/key-helper`'s `test:unit` walks up to the repository's `.git`,
  which the Pants sandbox lacks.
- Landed tonight,
  no longer running:
  the seven `upstream-fork` mutation packages,
  cut over at 20:48;
  the runner comparison,
  at 20:50,
  which prints each task,
  compares one frozen source copy
  and mends the `qwen-token-plan-individual` and `ask-user-question` regressions
  (the Qwen plugin's `lint` exits 1 under both runners);
  `upstream-fork/conf` and `music-player/readme-gallery`,
  cut over at 21:30
  (`ssg/aquati.cat` differs only in its publish probes and is in the probe follow-ups);
  `runtime-error/bun`,
  `codex-plugin/bash-limit`,
  `rgffplay/cli` and `pi-plugin/openai-fast`,
  cut over at 21:33;
  the declarations of `mvm/cli`,
  `vm-builder/cli` and `vmsync/cli`,
  at 21:39;
  the declarations of `done/app`,
  `done/variant-postcss` and `pi-shared/subagent-driver`,
  at 21:44:18,
  whose new driver declarations also regenerate the `forbidden-strings`,
  `git-policy` and Qwen plugin `BUILD` files;
  `music-player/paired-text`,
  cut over at 21:44:49
  (`music-player/design` stays on task-run:
  its `build:*` tasks write tracked files in the workspace,
  which the generator cannot express yet);
  `upstream-fork/deepmerge-ts.fuzz` and `zfs/request-to-openzfs-kernel-device.fuzz`,
  cut over at 21:49:18,
  the zfs package proven with a C++ compiler in the Beam guest so its cargo lint tasks ran to their end;
  `terminal/app`,
  `search-shadow/cli`,
  `music-player/desktop-app` and `ide/app`,
  cut over at 22:14:48,
  which also took the root `task-run` system binary out since no Pants task calls task-run any more;
  and the music player's Rust lint fix,
  at 20:43.
  The first push run holding that fix,
  50429120432,
  still read `"lint-outcome": "failure"` on nine errors elsewhere:
  six in `ui_deck_labels.rs`,
  `ui_deck_heading_render_tests.rs` and the paired-text `README.md`,
  fixed in `7283b8a4f38`,
  and three over-long shell steps the filesystem identity commit `991d71eaf89` added to `push-checks.yml`,
  now one program,
  `package/fs-id/core/bin/run-host-evidence.ts`,
  in `7dc200030fa`.
  Push run 50433952095,
  at `1878b441f76`,
  no longer showed those nine,
  but still read `"lint-outcome": "failure"` on two missing line breaks in `doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`,
  which that page's writer added at 22:15:32 in `10cee2369e6`.
  Push run 50436827002,
  at `3c9a73ebcf7`,
  printed "The lint printed 321 finding(s),
  none of them an error finding outside the exemptions,
  so this check passes",
  which closed task 1148.
  That run was red on `"toml-edit-fuzz-outcome": "failure"` instead:
  every task of the step passed except the conformance runner's release lookup,
  which GitHub's release API refused with 403
  (`package/toml-edit/core.conformance/src/runner-release.ts:329`,
  a request with no credential);
  the run before passed the same step.
  `toml-test-conformance-finds-its-release-past-the-rate-limit`,
  landed at 22:55:58,
  fixes it.
- Landed at 20:34:44 as `f9ac5647af8`,
  no longer running,
  `pants-tasks-declare-the-environment-names-they-pass-through`:
  `config/tofu` and the Qwen listing read their credentials through `env-local-json-core` in their task programs,
  and the generator accepts `pants.tasks.<task>.env` for a name a program cannot read itself.
  Both packages stay on task-run until the probe fix.
- Landed at 19:41:45,
  no longer running,
  `a-beam-create-waits-for-room-under-the-processor-quota`:
  with sixteen agents on Beam,
  `mvm` gave up when Beam refused a create with `concurrency_limit_reached: cpu quota exceeded`
  at the account's 30 processors;
  a create now waits for room up to a deadline the caller gives.

What stays on task-run with no agent:
`crate-release/cli` (open item 2),
and the task runner's own `monorepo-task/cli`,
`monorepo-task/core-exec` and `monorepo-task/pants-build`,
which steps 22 to 29 of `doc/planning/the-end-of-task-run.md` take last.

#### Units that stand

- `github-refusal-watch-20261218` reads who sends the next refusals from `github.com`;
  see `doc/handover/what-to-check-after-the-owners-next-reboot.md`.

#### Open, in the order to take them

1.  Beam was down from about 00:45 to 01:41:51 on 2026-12-19
    (`beam whoami`:
    `NOT_AUTHENTICATED`,
    "Invalid auth token";
    the owner:
    "It looks like a Beam outage.
    I can't sign in.
    And my already signed in browser shows everything unavailable.").
    Agents that ended during the outage could not delete their machines:
    the `aquati.cat` re-probe's and the workspace writers' were destroyed by hand at 01:45.
    Beam prints no account vCPU limit
    (`package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`,
    section "What is open"),
    and mvm answers a `concurrency_limit_reached` refusal by waiting for room and retrying;
    at 02:27 no machine of this session's agents ran there.
    Checked again at 09:34 on the owner's word that Beam should work:
    `beam whoami` answered with a token,
    and `mvm --backend beam run --vcpus 1 --memory 1 -- uname -srm` made a spot machine,
    printed `Linux 6.18.64 x86_64` and destroyed it in 13 s,
    leaving only the paused `fg-r1`,
    which no run of this session made.
2.  `sandbox-deps.json` is generated from `pnpm-lock.yaml` alone since the landing at 01:38:26:
    pnpm's global virtual store hashes a package with its `link:` dependencies' absolute paths,
    so every checkout had its own store folders
    (`doc/troubleshooting/pnpm-global-virtual-store-hash-includes-workspace-link-path.md`).
    The Git wrapper's rebuild of a conflicted `sandbox-deps.json` works since then,
    after AppArmor's `git` profile was widened at 01:03
    (`doc/troubleshooting/apparmor-git-profile-denies-the-wrappers-built-file-rebuild-folder.md`).
    That landing also added `BUILD` files for 13 packages not cut over,
    because the coordinating session's brief invited it to regenerate every `BUILD` file;
    commit `8298fb2d2c8` took them back,
    and the root `BUILD` was unchanged by both.
    Since the landing at 02:18:17 the generator builds `BUILD` files from `git ls-files` only,
    so ignored files such as `mutants.out/` and `tsconfig.tsbuildinfo` no longer change them,
    and after `10b8970dea2` regenerated `config/pnpr`'s file
    `generate.ts --check` on `main` reads no differing file and only the packages not cut over as missing.
    `mutation-test/cli-cargo-mutants` (01:55:49),
    `config/pnpr` (02:19:52),
    `pi-shared/subagent-driver` (02:50:00),
    `config/tofu` and `agent-harness-shared/qwen-token-plan-individual-listing` (02:56:36) were cut over since 01:48,
    leaving 8 missing at 02:57:
    the two Android packages (agent running),
    `ssg/aquati.cat`,
    `done/app` and `done/variant-postcss` (after the probe fix),
    and the three `monorepo-task` packages (the plan's last steps).
    `done/app` and `done/variant-postcss` declare their environment names but stay on task-run until the probe fix lands:
    their `dev:site` probe reads `task-run 0 commands, pants 1 commands`.
    With `config/pnpr` cut over,
    the `npm-publish` and `pnpr-publish` half of step 24 was ready;
    the agent `npm-and-pnpr-publish-workflows-call-pants` was queued at 02:48.
    It returned at 03:14 and was sent back once,
    because its `publish` task passed two credentials through by name with no written reason;
    it landed at 03:28:00:
    `publish-steps.ts` reads `PNPR_PUBLISH_TOKEN` with `env-local-json-core`,
    and the `config/pnpr` README gives the reason GitHub's per-job OIDC request pair is passed by name.
    The landing read `config/pnpr:build` and `:test:unit` red on a host Podman fault,
    and `//:check:files` red on the stale ignored `10-bin.local.toml`;
    the Podman fault is in `doc/troubleshooting/rootless-podman-invalid-internal-status-when-pause-process-status-is-read.md`,
    section "The inner error seen on 2026-12-19";
    after the Podman repair and `file-enforcer write` all three passed on `main` at 03:42.
    None of the eight rewritten workflow lines has run in GitHub Actions yet.
    The probe fix landed at 03:32:51:
    `kwin/key-helper` `run:dev` and the `aquati.cat` publish tasks now record the same command in both arms.
    Agents `cut-aquati-cat-over-to-pants-after-the-probe-fix` and `cut-the-two-done-packages-over-after-the-probe-fix` were queued at 03:34.
    `linter/kotlin` and `music-player/android-app` were cut over at 03:59:18
    (probes 8 and 16 at 0 mismatched;
    Gradle and `jniLibs` outputs that embed the copy root are masked in `pants-compare.json`),
    leaving 6 missing:
    `ssg/aquati.cat`,
    the two `done` packages and the three `monorepo-task` packages.
    That made the `kotlin-linter-publish.yml` part of step 25 ready (its one `task-run` line;
    `ide-release.yml` and `music-player-release.yml` hold none);
    the agent `kotlin-linter-publish-workflow-calls-pants` was queued at 04:01,
    briefed that the step's two signing secrets need declaring and a written reason under Pants.
    It landed at 04:11:02 (the README gives the reason;
    `JAVA_HOME` needs no passing).
    The `task-run` lines left in CI then were `site-publish.yml` (11,
    waits for `aquati.cat`),
    `push-checks.yml` (5,
    step 23) and `.github/actions/task-cli-setup/action.yml` (5,
    step 22).
    Every push-check run on `main` since the music player's rusqlite commits of 00:53 and 01:05 failed only on lint,
    with 190 errors in those commits' five files;
    the agent `music-player-rusqlite-files-pass-the-push-lint` was queued at 04:55 to mend line breaks and missing rustdoc only.
    `done/app` and `done/variant-postcss` were cut over at 05:00:46
    (normal comparisons and their four manual probes each at 0 mismatched),
    leaving `ssg/aquati.cat` and the three `monorepo-task` packages missing.
    Step 23 needs nothing from `aquati.cat`
    (the plan's section "Migration tooling itself" moves `core-exec` after the workflows switch),
    so the agent `push-checks-and-core-exec-run-through-pants` was queued at 05:03.
    The music player's lint fix landed at 05:09:44 (`da2b8e2fd1b`);
    a wait for the first finished push-check run holding it was started then.
    `ssg/aquati.cat` was cut over at 05:36:02 (probe 33 and normal 25 at 0 mismatched),
    after it was sent back once to revert a `task-run` PATH change:
    `task-run` gets no work beyond keeping tasks starting,
    and the comparison has ignored missing PATH folders since `d294a8ea8e6`.
    Only the three `monorepo-task` packages are missing now,
    which the plan's steps 23,
    26 and 29 move or delete.
    The agent `site-publish-workflow-calls-pants` was queued at 05:38 for `site-publish.yml`'s 11 lines;
    it landed at 05:56:52
    (`pants export-codegen` for target steps,
    `pants run //:node --` on the publish scripts for steps with runtime words,
    every rewritten line untried until the next real publish).
    `task-run` is left in CI only in `push-checks.yml` (step 23,
    agent running) and the setup action's shim (step 22).
    At 06:50 the later steps were split so their parts start while step 23 runs,
    and four agents were queued;
    each pushes a branch and the coordinating session lands them in this order:
    step 23,
    `the-generator-package-runs-through-pants` (step 26's first half:
    `pants-build` cut over,
    its comparison kept),
    `the-ci-setup-action-drops-the-task-run-shim` (step 22),
    then `the-agent-rules-name-pants-commands` and `the-live-documents-name-pants-commands` (step 27 without the root configuration).
    After them come step 26's second half (delete the comparison),
    step 27's root configuration (it removes the `install-task-run` entry every agent still uses),
    step 28 (delete the `task.ts` files `task-run` reads) and step 29,
    one after another.
    Step 23 landed at 07:07:51 (`core-exec` cut over,
    18 compared at 0 mismatched) and step 22 at 07:08:46,
    so no workflow or action names `task-run`;
    a wait for the first finished push-check run holding step 22 was started at 07:09.
    `core-exec:test:unit` was red on `main` before step 23,
    in guards the Pants cut-overs of 2026-12-18 and 2026-12-19 had broken;
    `fix/core-exec-guard-tests-pass-on-main-again` mended each named file with no guard loosened
    and landed at 07:31:57 with the whole run green.
    The step 27 rules branch writes `pants --no-pantsd export-codegen //package/<path>:<target>` (`a:b` is `a.b`);
    the plan's three goal-less Pants checks were corrected in `df3f0377395`.
    Its live-documents branch leaves `task-run` only in the `mvm` Beam backend's shim install,
    which step 29 removes.
    Both wait for `the-generator-package-runs-through-pants`.
    Push-checks run 50485505710,
    the first holding steps 22 and 23,
    was red in four checks that ran through Pants on the runner for the first time:
    the two fuzz bodies start `mise` (`spawnSync mise ENOENT`),
    `core-exec`'s targets name `//:notify-send`,
    which the runner lacks,
    the oxlint step builds `monorepo-task/cli` and `pants-build`,
    which have no `BUILD` file,
    and `monochromatic-lint`'s semantic test got `core/processing-failure`.
    Local landing checks could not see any of them,
    because this workstation has every one of those programs.
    The step 23 agent was sent back at 07:42:49 to mend each in a shell shaped like the runner.
    `landing-checks-run-through-pants` started at 07:34:00
    (the landing command still runs package checks through `task-run`,
    which the plan had not named),
    and `task-ts-readers-move-off-task-ts`,
    step 28's first half,
    at 07:39:10.
    Landed since:
    step 26's first half (`pants-build` cut over) at 07:48:42,
    the agent rules at 07:49:07,
    the live documents at 07:50:42,
    the landing command's checks through Pants at 07:53:17,
    and step 27's root part (`8f564de30d3`:
    the `node` postinstall that wrote the launcher is gone,
    and the lock is regenerated).
    So step 27 is done,
    and the generator check reads only `package/monorepo-task/cli/BUILD` missing.
    Eight `BUILD` files the guard fix had left stale were regenerated in `913d89773e8`.
    Running now:
    the step 23 send-back (the four runner failures),
    step 28's first half,
    `pants-build-comparison-arm-removed` (step 26's second half),
    `mvm-beam-machines-run-tasks-through-pants` (the Beam backend still writes a `task-run` shim)
    and `leftover-live-task-run-mentions-reworded` (comments and READMEs the plan's inventory missed).
    The end of `task-run` is done:
    step 28's halves landed at 08:17:24 and 08:46:57,
    and step 29 (`package/monorepo-task/cli` deleted) at 09:27:42;
    the main checkout's ignored launcher was removed and `command -v task-run` finds nothing in a fresh shell.
    Eleven finished agent worktrees under `.claude/worktrees/` still hold an ignored launcher;
    they go when those worktrees are removed,
    and the two of other sessions (`pi-ci-cargo-shadow-tests`,
    `pi-ci-rust-cli-fy-tests`) are left to them.
    The owner answered the end-of-Mise questions on 2026-12-19
    (`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
    `05ac559d3c2`),
    so from 09:28 agents run Mise steps 1,
    2,
    3,
    3b and 4 and step 9 in three parts,
    plus `file-enforcer-watch-runs-at-login`;
    `mvm-unit-tests-pass-as-a-whole-run` was sent back to point at the moved `processor-allowance.ts`.
    Issue 1658 and the branches held "until Pants" stay held:
    the owner's later "Hold all old issues" covers them,
    and on 2026-12-19 the owner chose to hold old issues until Mise is gone from the Mac too.
    The first push-checks run holding the runner fixes to finish (50496832081,
    commit `170e0f65e9d`) passed 30 checks and failed only `oxlint-packages`:
    `monorepo-task/core-exec` (`max-lines` in `src/import-specifiers-in-source.ts`,
    one `no-nullish-union`),
    `monorepo-task/pants-build` (two `require-tsdoc` in `src/plan.ts`) and `ssg/aquati.cat` (one `no-nullish-union`),
    all still red on `main` at 09:43;
    agent `push-checks-oxlint-green-in-three-packages` fixes them.
    Two of them came in through landings of this session whose specs named `test:unit` and `lint:types` only,
    so every landing spec of a TypeScript package now names `lint:oxlint` too.
    The same run showed `rate-limit-fallback:build.js.node` starting before `:generate.pi-fallback-limits` had written its file
    (the target depends only on `:sources`);
    agent `build-waits-for-the-file-its-generate-step-writes` fixes the generator.
    `file-enforcer-watch.service` is installed and enabled from the branch `feat/file-enforcer-watch-runs-at-login`,
    not yet landed:
    its `MemoryMax=32M` came from the trial's 4,084 kB,
    which measured only the parent process,
    while the watcher child holds about 36 MB,
    so the cgroup hit its cap 1,369 times in its first five and a half minutes;
    the agent was sent back at 09:45 to size the cap from the whole cgroup's `memory.peak`,
    measured 56,868,864 bytes,
    and set `MemoryMax=128M`.
    Three defects found at 09:46 to 09:58 that make agents' checks lie or fail,
    each with its own agent:
    Pants fingerprints the `//:podman` candidates with an empty `PATH`,
    the run's Podman hand-over refuses then,
    so Pants runs the distribution's Podman inside the confined unit,
    which fails with "unable to create a new pause process" (`podman-hand-over-works-when-pants-runs-it`;
    step 29's `podman build` failure was the same);
    three packages' unit tests read files their Pants target does not carry
    (`claude-code-plugin/source`,
    `pi-plugin/rate-limit-fallback`,
    `mutation-test/cli-cargo-mutants`),
    so landings leave exactly those three `test:unit` targets out until their agents land;
    and `package/test-harness/core-matrix/src/matrix.ts` mounts the root `findRootCached({ marker: MISE_MONOREPO })` finds,
    which named the main checkout from inside the landing's linked worktree,
    so step 3's landing at 09:54:10 ran its new container case against the main checkout's older `dist/` and landed RED;
    the step 1 agent was steered at 09:58 to make that mount the checkout the test runs in,
    with a test.
    Rebuilt in the main checkout,
    the same container test still failed its non-root cell with `EACCES` on a tracked file:
    1,987 tracked files of the main checkout had mode 0600 or 0700 on disk,
    the newest written at 01:22:56 that day,
    though Git records them 100644 or 100755 and the umask is 0022.
    The read bits were restored at 09:58,
    and the container test then passed on `main`.
    Agent `tracked-files-are-written-with-their-git-mode` found two causes.
    `makeThePodmanOfARun` in `package/pi-shared/subagent-driver/src/podman-for-a-run.ts` linked a run's `bin/podman` to the tracked `hand-a-podman-command-to-the-manager.ts`
    and then called `chmod(link, 0o700)`,
    which follows the link,
    so every run start since `15e8835d7ff` (2026-11-16) set that tracked script to `0700` whatever the umask;
    the fix drops the `chmod`,
    with a unit test shown red before it,
    and was landing at 11:27.
    The other 1,986 files carry Git's mode with `~0077` applied,
    the umask of the coordinating session that ran before 2026-12-15T14:54:36;
    no file created after that start was found at `0600`,
    and at 11:25 that one script was the only tracked file lacking other-read.
    The file-enforcer login service landed at 09:56:37;
    step 3b conflicted with step 3 in `env-local-json/core` and was sent back at 09:59 to merge `main`,
    landed at 10:15:12,
    and its migration ran on this machine at 10:15:41:
    `~/.config/monochromatic-dev/age.txt` now holds a copy (mode 600,
    same size) and `~/.config/mise/age.txt` stays untouched for rollback,
    as the owner's answer asks.
    Landed besides by 10:16:
    the oxlint fix (10:05:18),
    step 4 (10:09:02),
    the plugin source and `rate-limit-fallback` sandbox fixes (10:09:55,
    10:11:31) and the regenerated `BUILD` files of the packages that read step 4's new decision record (`9e461d7b788`).
    Step 2 was sent back at 10:12 to land in two parts around a file-enforcer release
    (the installed 0.1.4-alpha.7 answers its renamed rule kind with `config-invalid`;
    `doc/planning/the-end-of-mise.md` step 2 records the order),
    and the mutation-test fix and step 9's build-and-test part were sent back to merge `main`.
    By 10:45 these landed besides:
    the build-order generator fix (10:17:51),
    the mutation-test sandbox fix (10:18:46),
    step 9's build-and-test part (10:21:40),
    the Podman hand-over fix (10:23:58,
    its new test red outside a run until the follow-up at 10:42:27),
    step 1 (10:38:11;
    its one red check,
    `git-clone-size/cli:test.unit`,
    falls back to the system temporary folder in the Pants sandbox,
    and step 1's agent fixes it on `fix/git-clone-size-temp-folder-root-in-the-sandbox`),
    and step 2 in its two parts:
    the code at 10:29:12,
    file-enforcer core `0.1.3-alpha.8` and CLI `0.1.4-alpha.8` released through `crate-release` (its `release` targets cannot pass the version words,
    so the dispatch ran as `pants --no-pantsd run //:node -- package/crate-release/cli/bin/dispatch-release.ts ...`),
    the lock at `c387de08462`,
    and the config switch at 10:44:13.
    `file-enforcer-watch.service` was restarted on 0.1.4-alpha.8 with its 128M cap loaded;
    the manager reports `NeedDaemonReload=yes` for it,
    left for the next boot because a reload can end the desktop session.
    Step 9's apps part landed at 11:05:50,
    step 11 (the VM image installs a pinned Pants instead of Mise) at 11:15:50,
    and step 4's Slint part at 11:16:33,
    so steps 1,
    2,
    3,
    3b,
    4,
    9 and 11 are on `main`.
    Step 8 landed at 11:33:06,
    step 5 at 11:34:50,
    step 7 at 11:44:00 and step 6 at 12:13:02,
    so steps 1 to 9,
    3b and 11 are on `main`;
    step 10's agent runs since about 12:16,
    and steps 12 and 13 follow it.
    Step 5's breakage is mended on `main`:
    `core-exec`'s every-command case failed wherever `package/environment/launcher` was never built,
    so its `test.unit` now declares the build of every package whose `bin` names a built file,
    and `pants-build` dropped the unused `toml-edit-core` (both at 12:14:36);
    the closure linter's `dylint-link` lacked `RUSTUP_TOOLCHAIN` without rustup's proxy,
    so the two Dylint packages run Cargo through `//:cargo-with-lock-toolchain`,
    which takes the channel from `rust-toolchain.toml` (12:22:44,
    with `doc/troubleshooting/dylint-link-fails-linking-build-scripts-when-cargo-is-not-a-rustup-proxy.md`);
    and step 6's README test,
    broken when the driver's Markdown line-break pass wrapped the sentence it matches,
    reads the README with its newlines as spaces (`8230dd543ea`).
    Push-checks run 50512211734 on `4933084d2cb` read the whole tree after step 5:
    no build or test failed,
    and its two red checks were older.
    `pnpr-config-drift` lacked the launcher package in `package/config/pnpr/config.yaml`,
    regenerated in `8230dd543ea`.
    `lint` read the whole tree because no passing run was recorded,
    and found 521 `monochromatic-lint` errors that only changed files had been checked for:
    214 in `music-player/truepeak-core` (cleared,
    landed 12:33:39),
    181 in `music-player/desktop-app`,
    119 in the Android app's Rust,
    and seven in `file-enforcer/cli` (two files over 300 code lines),
    `pnpm-shadow/cli`,
    `ide/app`,
    two duplicate README headings and `fy/cli-rust`;
    agents `lint-errors-music-player-desktop-app`,
    `lint-errors-music-player-android-rust` and `lint-errors-file-enforcer-pnpm-shadow-ide-and-docs` clear the rest,
    and the Fs-id Rust port session fixed the `fy` one.
    `//:check:files` was red from 12:02 to 12:32 because 7030's first fix gave chromapm a dependency on itself,
    which `file-enforcer`'s catalog rule refuses;
    the correction enables the seam from the package's targets,
    and `doc/rules-every-pi-brief-carries.md` now has every run run `//:check.files` before its last push.
    The landing lock let three later landings take it ahead of a `--commit-on-main` that waited from 12:17 to about 12:34,
    because every waiter polls a `mkdir` lock every 200 ms;
    agent `landing-lock-serves-waiters-in-arrival-order` makes it first come,
    first served.
    Landed beside the plan:
    7022's last case (a CRLF-only code block re-dated a post) at 11:56:33,
    with the issue left open until a published site build carries it;
    the daily update's notification seam `MONOCHROMATIC_DAILY_UPDATE_NOTIFIER`,
    so its whole-path test records notifications with a stand-in,
    since AppArmor refuses `notify-send` the nested session recorder's private bus
    (the test never reached the owner's desktop);
    the push checks' Oxlint shards at 12:04:44
    (proof run 50511168812 linted the whole tree in four shards of 5 min 28 s to 11 min 15 s);
    7030's chromapm test seam (corrected at 12:32:20);
    7053's cleared deck after a trashed track (12:10:47,
    open until a Music Player release carries it);
    and 7055's version rise counted only against the first parent (12:27:58).
    The next wrapper alpha carries 7010,
    7019,
    7034,
    7038 and 7055,
    and waits for 7054's agent so it can carry that too.
    With the plan's remaining steps chained,
    five issues filed after the old-issue hold and outside it started at 11:38
    (7022,
    7030,
    7053,
    7054,
    7055);
    7025 waits by its own comment until nothing uses the old folder names.
    Wrapper issues 7010,
    7019,
    7034 and 7038 have their fixes on `main` and reach users only with the next wrapper alpha,
    which is best released once 7054 and 7055 land so it carries them too.
    The `git-clone-size` red came from `package/scratch/parent`,
    not from a Git root:
    it put scratch under the nearest `node_modules/.monochromatic`,
    which lies under the system temporary folder when Pants runs its sandbox there;
    the fix falls back to `~/.cache/monochromatic-dev/<name>` and landed at 11:06:58.
    No push-checks run has finished since 15:20Z because the `Oxlint package lint` job stops at its `timeout-minutes: 30`
    when a change selects all 206 packages
    (29 min 25 s in run 50496832081,
    ended at 30 min 15 s in run 50503325331,
    which GitHub shows as `cancelled`);
    agent `push-checks-oxlint-finishes-for-every-package` shards it.
    `music-player/android-app`'s 76 detekt findings in the Kotlin files of `c31335dacfc` were fixed with no rule loosened and no release,
    landed at 11:15:06.
    `ide/app:lint.rustfmt` ran in a container without the root `rustfmt.toml`,
    and so did `nested-wayland-session/cli`'s container format step;
    both now mount it read-only at `/rustfmt.toml`,
    landed at 11:11:21.
    The push checks' lint was red again on errors from pages other sessions committed;
    `8d4e8e6261f` broke two of them at semantic boundaries with no word changed,
    and the ReactOS session committed its other two pages in `d6f76896835` at 06:36,
    after which push-check run 50482531415 passed whole.
    Linting the main checkout reads other sessions' uncommitted working copies,
    so a page CI flags can lint clean here while its edits are in flight;
    lint `git show <commit>:<path>` inside the repository to see what CI saw.
    At 03:01 the probe fix's `aquati.cat` probe sat 24 minutes in `dev`,
    a server and watcher with `timeout = "24h"` that the comparison's 15-second watch limit does not cover (it covers `watch:*` names);
    the probe was ended by process number and the agent steered to pass `--timeout`.
    Ending it left the `dev` arm running,
    so `fix/an-ended-comparison-ends-the-task-arms-it-started` made the comparison end every live arm on `SIGTERM`,
    `SIGINT` or `SIGHUP` (landed 03:22:24,
    its unit test red before and green after).
3.  The pCloud client's log in `/tmp`:
    at 00:36 on 2026-12-19 `/tmp/psync_err.log` held 2.3 GiB of RAM,
    written since the client started on 2026-12-15.
    The owner chose "Empty it and fix logging" and wrote "We own the pcloud client.
    It's in my Aquaticat gh account.
    Fix it."
    The file was emptied,
    the fork `Aquaticat/console-client` took three commits
    (`6b602c8`,
    `15738a3`,
    `abae94f`),
    and the library built from `abae94f` is installed in `/usr/local/lib` since 00:47:01,
    with the drive mounted one second after the restart.
    The backup snapshot of 01:28 succeeded with the new build,
    and the file held 24,574 bytes after it
    (`doc/troubleshooting/pcloud-console-client-writes-every-file-lookup-to-a-debug-log-in-tmp.md`,
    section "Verification").
    The owner's option named errors only or a log on disk;
    the coordinating session kept warnings in `/tmp` instead,
    because errors only would also switch off the client's assert checks,
    and told the owner so.
    Open:
    the snapshot showed the library's own `FOREIGN KEY constraint failed` and rolled-back transactions on `.tmp` files,
    and whether they lose anything on pCloud is not established.
    The libraries the new build replaced stay in
    `~/temp/agent/pcloud-client-quiet-log-2026-12-19/keep/installed-before-2026-12-19/`
    until that scratch folder expires.
4.  The connection retry is finished:
    the wrapper's 0.6.1-alpha.117 carries it with the fix of the ssh relay regression alpha.116's gate found,
    is installed for the account and root since 2026-12-18 at 18:21:55,
    and its gate after release passed 14416 of 14416.
    The next alpha uses `release-wrapper-117.py` in the state folder as its pattern.
5.  `crate-release/cli` was cut over at 2026-12-18T22:38:04 (`55d9345adb0`).
6.  The push checks:
    the run at `9eef9cedd76` failed only on lint,
    from music-player pages another writer committed without semantic line breaks;
    `6aa8df79175` fixed the second batch with no word changed.
    The wait for the first finished run holding that commit was started at 17:03;
    a green run there closes the container ledger and lint work,
    and then the README section "A push every minute" gets its correction.
    Each new commit of those pages without the breaks turns the lint red again.
7.  Two landings at 15:22 were red on `//:check:files`,
    which passed when run again;
    the cause is not known.
8.  The commit service once retried the owed destruction of two clone plans on every pass.
    At 2026-12-19 04:52 `git monochromatic-git-policy-cli doctor` read `removal-plan: pass` and `blocked-removal: pass`:
    no destruction plan stands,
    so the retry is not present and nothing records how it arose.
    If it returns,
    save the doctor's lines and the commit service's journal lines from that pass,
    and brief the fix from them.

Landed since 16:15:
step 18 (the wrapper and its fuzz sidecar run through Pants),
the regeneration that brings the generator check on main back to 0 differences (`ccbec8d21db`),
and the line-break fix of 16 more music-player lines (`6aa8df79175`).

The questions for the owner that wait are in `doc/handover/questions-for-the-owner.md`.
The day's corrections,
the firewall and the VPN path read wrongly for the `github.com` refusals,
are recorded in `doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
section "Refused GitHub connections are survived on our side".

### After the restart: the owner's cleanup, a cap of four runs raised by bisecting, scratch left uncleaned (2026-11-13T10:27:50-05:00)

#### What the owner did and said

The machine came up at 08:56:31.
The owner wrote in the terminal:

- "I rebooted.
  I did a podman system reset -f and deleted some more of my personal data
  and deleted also anything in ~/temp/agent/ last modified before Thursday.
  I put sqfs+zstd archive of them as ~/temp/agent*.zstd ,
  and uploaded them all to pcloud,
  and deleted the older archives locally."
- "I believe this is partially your mess-up.
  I had no idea we had so much stuff in ~/temp/agent/ .
  I believe we need to strengthen our auto-cleanup rules."
- "I've realized both of the disks installed right now would just go boom on a long mv,
  from either direction,
  though that might be an effect of my config.
  I've since set bfq io idle wait to 1 and vm.swappiness to 1,
  which could help with disk somewhat.
  I bought an enterprise SSD which is arriving on Sunday which is supposedly going to help a lot."
- "In the meantime,
  you set your max concurrent pi+sonnet subagents starting from 4,
  then bisecting up until we hit this disk's ceiling.
  We'll re-find the ceiling once the new disk arrives.
  If the new disk still doesn't solve the problems sufficiently,
  we'll look at Sail Research sandboxes and more."

So,
as the project's own rules until the owner changes them:

- This session runs at most four agents at once,
  Pi runs and Sonnet subagents counted together,
  whatever the provider pools would take.
  The pool limits in `package/pi-shared/subagent-driver/src/pool-limits.ts` stay what a provider answers at once;
  they are no longer a number to fill to,
  and "you have 62 slots" in the section "Scope of the work:
  the Git wrapper,
  and the driver,
  mpm and Cargo it is worked on with" is void while the cap stands.
- The cap is raised step by step until this disk's ceiling is found,
  and found again after the new drive is in
  (expected 2026-11-17;
  the owner said on 2026-11-14 at about 14:39 that the arrival slipped from 2026-11-15).
- The scratch folder is to be cleaned by rule,
  not by the owner.
- `podman system reset` replaces the image prune of the wind-down section;
  that step is closed.
- No long move or copy between the two drives in either direction.

#### Readings after the restart

- `df` at 10:27:50:
  `/var/home` 519 GiB free of 1906 (70% used);
  `/var/mnt/encrypted` 1640 GiB free of 3727 (54% used).
- Drives (`lsblk`):
  `nvme0n1` "SPCC M.2 PCIe SSD" 1.9T and `sda` "Samsung SSD 860 EVO 4TB" 3.6T,
  both on `bfq`;
  by size the first is the home drive and the second the build volume.
  `vm.swappiness` reads 1.
- Every reading of this section was taken between 10:27:50 and 10:33:59 (the clock at the first `df` and at the commit that recorded them).
- `/proc/pressure/io` with none of this work's runs going and one sizing walk of this session on the home drive:
  `full avg10=11.64 avg60=12.45 avg300=8.07`.
  That is the baseline the cap's readings are compared with.
- Another session is at work on the same machine (commits about Optique on `main` from 10:16:01 to 10:21:46,
  the unit `pi-optique-input-trace-and-reply-claim-check`,
  container images built within the hour).
  It is not this work,
  is left alone,
  and is load the readings include.
- `~/temp/agent` still held 232,330 MiB (`du`,
  listing in `~/temp/agent/scratch-size-2026-11-13/du-depth-2-in-mib.txt`),
  all of it last modified on 2026-11-12 or later.
  The largest folders,
  in MiB:
  `pkgrepair-repair-off-the-path` 65,984 (its `runs` 36,335,
  `base` 18,169,
  `strace` 7,713);
  `merge-reload-fix` 49,389 (two checkouts of the repository,
  `wt-main` and `wt-alpha13`,
  24.7 GiB each);
  `sonnet-audits` 45,614;
  `kimi-trials` 16,476;
  `module-test-logs` 10,991;
  `pkgrepair-verify` 7,084;
  `pi-runs` 6,740;
  `cli-git-btrfs-fixtures` 5,750;
  `reviews` 3,848.
  Every one was made by a run or subagent of this session and none was removed when its run ended:
  no tool owns their removal,
  and the rule that says to delete superseded scratch was not applied.
- The owner's archive `~/temp/agentModifiedOnNOV11Dirs2026NOV121809.sqfs` (66,996,248,576 bytes) is on the home drive.
- Every scratch path the wind-down section names exists.
- One commit through the wrapper in the main checkout (the one that recorded this section,
  `d04825f518`) took 0.741 s of wall clock;
  real Git was not measured beside it,
  so it is one sample and no comparison.
- The start gate of the Pi launcher refuses a start under 100 GiB free on the build volume (`free-space-floor.ts`)
  and never reads the home drive,
  which is the one that filled on 2026-11-12 and holds every run folder,
  Pi session and container image.

#### Worktrees and branches after the restart

`~/temp/agent/worktree-check-2026-11-13/worktrees.jsonl` has one line per worktree,
from a read-only pass with real Git and one `git ls-remote`.

- Nothing committed is missing from the remote:
  of 153 worktrees,
  64 have their tip as the tip of the remote branch of the same name,
  86 have it in the remote's `main`,
  one is behind its remote branch,
  and the two whose branch has no remote of that name (`test/qwen-review-...`,
  review worktrees with no change of their own) sit on commits `a7e3fcfe58e0` and `5c579487c53a`,
  which remote `fix/` branches hold.
- 56 worktrees hold uncommitted paths.
  The Pi worktrees among them are the runs that ended on 2026-11-12;
  their counts are in the file.
  Two are large:
  `pi-kimi-review-suite-only-failures-of-the-alpha-11-gate-round-231` (17,540 paths) and
  `pi-alpha-10-audit-commit-keeps-non-utf-8-bytes` (403 paths).
  Nothing in any of them is removed before it is read.
- Two entries name folders that no longer exist (`/var/home/user/worktrees/translation-repair` and `verify-coverage`);
  they are not this work's and are left for their owner.
- 86 worktrees whose tip is in `main` are landed work still on disk.

#### The cap and how the ceiling is looked for

- Until the launcher carries the cap,
  this session counts by hand before every start:
  `pi-*` units of this work plus Sonnet subagents going,
  at most four.
  The hourly loop is not set up again before whatever fills free slots reads the cap.
- Steps:
  four,
  then double (eight,
  sixteen,
  ...) until a level fails,
  then halve the gap between the last level that held and the one that failed.
  Only real queued work is run;
  no load is made for the test.
- The owner's answers through the question tool,
  2026-11-13 after 10:34:
  - Whose runs count:
    "Every agent on the machine (Recommended)".
    So the four are every Pi run on the machine,
    whoever started it,
    plus this session's Sonnet subagents;
    with one run of another session going,
    this session starts three.
  - What counts as hitting the ceiling:
    "Measured symptoms,
    but \"a commit through the wrapper takes longer than your rule\"
    is obviously a bad \"symptom\" since that might just say the wrapper is bad."
    So a level fails on the first of two things:
    a Pi run gets no answer to its first prompt in 120 s or ends on a disk error;
    or a 4 KiB write-and-sync probe on either drive takes over 5 s twice in a row (the 5 s is this session's figure,
    offered in the question and not objected to).
    A level is held at least an hour and until its runs have each built once.
    The wrapper's commit time is written beside each reading and fails no level;
    nor do the kernel's stall figures.
  - When a run's scratch is deleted:
    "At run end,
    all but keep/ .
    Oh and I forgot to say all the dir names were extremely cryptic and shouldn't have been."
    So the launcher gives each run one scratch folder and deletes it when the run ends,
    except a `keep/` subfolder for its report,
    logs and measurements;
    a subagent's brief names one folder the same way and its starter deletes it on return;
    and every scratch folder's name says what is in it to someone who was not there.
- At every reading the count of all agent runs on the machine is written beside the figures,
  because the ceiling is the disk's.

#### Started at the level of four (2026-11-13T10:43:42-05:00)

One run of another session was going (`pi-optique-input-trace-and-reply-claim-check`),
so this session started three,
as the list `~/temp/agent/pi-runs/batch-2026-11-13-pass-18-continued-and-two-launcher-changes.json`
(unit `launch-batch-2026-11-13-pass-18-continued-and-two-launcher-changes`,
output in the `.out` file beside the list):

- `integration-pass-18-for-alpha-16`,
  its third run,
  with the brief `integration-pass-18-for-alpha-16-continued-after-the-restart-of-2026-11-13-prompt.md`.
  The second run of 2026-11-12 got further than this document said:
  it wrote section 1 of `~/temp/agent/integration-pass-18/report.md`
  (all nine branches merged at the named tips,
  three repair commits,
  `cargo check --all-targets` green on the tree of `bbb12e1be1`,
  no build at the tip,
  no test compile,
  no Clippy,
  no test and no measurement run),
  and it put the eight edits of the performance judge on `perf/git-policy-cli-performance-judge-measures-the-changed-commit-rule` at `0efb4bcb4d` (on the remote,
  unfinished).
  The worktree is clean and the branch's tip is `5cad071d28` locally and on the remote.
- `start-gate-holds-a-machine-wide-cap-on-agents-and-a-floor-for-the-runs-folder-drive`
  (branch `feat/pi-shared-subagent-driver-` and that name):
  the cap as the owner set it,
  counted in runs,
  settable per command,
  and a 100 GiB floor on the drive of the runs folder
  (the largest scratch folder of one run of 2026-11-12 held 65,984 MiB).
- `launcher-gives-a-run-one-scratch-folder-and-deletes-it-at-run-end-except-keep` (branch `feat/pi-shared-subagent-driver-` and that name).

The probe of the ceiling's criterion runs beside them as the unit `disk-ceiling-probe-level-4-20261113`
(a 4 KiB write-and-sync on each drive every minute for an hour,
readings in `~/temp/agent/disk-ceiling-search-by-agent-count-2026-11-13/keep/probe-readings.jsonl`).
The level of four is judged when the hour is over and each of the three runs has built once.

#### Scratch rules written, and the first removal

- `AGENTS.md` carries three new rules (`e4fed3aa62`):
  `1SF` (one scratch folder for each run or subagent,
  deleted by its starter at its end except `keep/`),
  `SFN` (a scratch folder's name says what it holds and when) and `SZR` (every coordinator pass reports the scratch folder's measured size).
  `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md` tells every Pi run the same (`87c5359b2f`),
  by hand until the launcher makes the folder.
- Removed at 10:42:58,
  exactly the 1041 folders listed in `~/temp/agent/scratch-size-2026-11-13/build-and-dependency-folders-to-delete.txt`
  (cargo `target` folders that carry cargo's mark,
  `node_modules`,
  private cargo homes;
  37,200 MiB by `du`),
  each logged beside the list.
  Folders of another session (`upstream-prototype.O1iPjcqr`,
  `deno-2026-11-13`) were left out.
  `df` read 519 GiB free before and straight after;
  whether that is delayed accounting or shared copy-on-write data is being measured
  (`btrfs filesystem du`),
  and with it how much of the 232,330 MiB is data of its own.
- Still there and next:
  the two checkouts under `merge-reload-fix`,
  the fixture copies under `pkgrepair-repair-off-the-path` and `pkgrepair-verify`,
  `sonnet-audits` and `kimi-trials`.
  Each is read first for a report or measurement that lives nowhere else,
  and for commits a clone holds that the remote does not.

#### The scratch folder is on the build volume and always was (2026-11-13T10:56:16-05:00)

`~/temp` is a symbolic link to `/var/mnt/encrypted/temp`,
made on 2026-10-11 (`stat`).
So `~/temp/agent`,
every run folder under `~/temp/agent/pi-runs` and every scratch folder are on the build volume,
and none of it was ever on the home drive `/var/home`.
This session wrote the opposite on 2026-11-12 and again on 2026-11-13 without resolving the path once.
What that undoes:

- In the wind-down section,
  "Run folders,
  Pi sessions and the journal all live on that drive" and "All of `~/temp/agent` (run folders,
  digests,
  notes,
  scratch scripts) is on the drive that filled" are wrong for the run folders and for scratch.
  On `/var/home` are Pi's session files (`~/.pi/agent/sessions`),
  the container storage (`~/.local/share/containers`) and `~/.cache`;
  the error every run ended on was Pi's write of its session file.
- The scratch folder did not fill the home drive.
  What it took was room on the build volume,
  which read 560 GiB free on 2026-11-12 and 1640 GiB after the owner's deletion of everything there older than 2026-11-12.
  What of this work is on the home drive is being measured (Pi sessions,
  caches,
  wrapper state,
  containers,
  cargo and pnpm stores).
- "`df` read 519 GiB free before and straight after" the removal of 1041 folders was a reading of the wrong drive,
  so "freed almost nothing,
  they were shared copies" is not established.
  The `btrfs filesystem du` figures stand:
  they were taken on the folder itself.
- The first probe of the ceiling wrote both of its files to the build volume:
  every "home" reading from 10:44 to 10:56 is a build-volume reading.
  It was stopped and started again at 10:57 with its home file under `~/.cache`,
  which is on `/var/home`
  (unit `disk-ceiling-probe-level-4-on-the-real-home-drive-20261113`).
  The hour of the level counts from there.
- The start-gate brief asked for a floor on "the drive of the runs folder",
  which is the build volume the gate already reads.
  The run was sent the corrected requirement at 10:58:
  a floor on every distinct volume a run needs,
  found by resolving real paths,
  one of them the volume of Pi's session files,
  at 50 GiB
  (one session's container images took about 20 GB of that drive in an hour on 2026-11-13;
  twenty runs ended once it read 1 GiB free).
  This replaces the reasoning from one run's scratch size given under "Corrections to this section".
- The rules `1SF`,
  `SFN` and `SZR` stand as written;
  they concern the scratch folder wherever it is.
  A rule for what agent work leaves on the home drive (container images above all) waits for the measurement.

#### Issue 6293, filed by the other session at 10:55:20

A throwaway clone run with its own `HOME` and `XDG_RUNTIME_DIR` still got a commit-service unit in the account's real manager,
with its journal under the real `~/.local/state`,
and that unit retries a push to the address `DISABLED` with growing pauses.
`doc/troubleshooting/git-policy-cli-service-units-of-deleted-worktrees.md` says such a run "has no route to a service and refuses every commit";
here the commit was made.
The route as the source reads (posted on the issue at about 11:00,
read and not run):
`src/native/landing/service_route.rs` line 383 reads `DBUS_SESSION_BUS_ADDRESS`,
and `session_bus_path` (`src/native/service/systemd_dbus.rs` line 171)
prefers that variable's `unix:path=` entry over `$XDG_RUNTIME_DIR/bus`,
so a run that changes two variables and inherits the third still speaks to the real manager.
The troubleshooting doc's sentence is about a run "without a bus" and does not cover this case.
Unsetting the third variable alone would,
by that doc,
leave the clone unable to commit at all,
so the skill's sentence cannot simply be extended.
The owner decided both parts through the question tool on 2026-11-13 at about 11:02:

- How a throwaway clone is kept away from the real manager:
  "Private runtime dir is the boundary (Recommended)".
  When `XDG_RUNTIME_DIR` is not the directory the inherited bus belongs to,
  the wrapper does not use that bus and runs its commit service inside the private directory,
  in line with the decision of 2026-11-12 that the service needs no service manager.
  The two alternatives put to the owner and not chosen:
  an explicit throwaway switch (a setting meaning commit,
  never push,
  no unit),
  and correcting the docs only.
- What happens to a push whose address cannot be a remote at all:
  "End the plan at once,
  say so once (Recommended)".
  The plan ends on the first refusal with one line;
  an address that might come back (an unmounted drive,
  a host that is down) keeps its retries.
  Not chosen:
  stop after a few tries,
  and leave it as it is.

The brief is `~/temp/agent/pi-runs/issue-6293-private-runtime-directory-is-the-boundary-and-a-push-to-no-remote-ends-at-once-prompt.md`
(it replaces the investigation brief written before the decision,
which is deleted).
The first part rests on the branch `refactor/git-policy-cli-commit-service-is-started-by-the-wrapper-itself-and-needs-no-service-manager`,
cut off on 2026-11-12 and in the resume queue,
so that resume goes before this run,
and the brief tells the run to build on it and write no second service starter.

#### Integration pass 18 is finished and goes out as 0.6.1-alpha.16 (2026-11-13T11:10:25-05:00)

The third run of the pass worked from 10:44:29 to 11:10:20 (145 turns,
ended `idle` with its report) and made one commit,
the merge of `main` as `9373ceea9e` (5.93 s through the installed wrapper,
push included).
The branch's tip is that commit,
on the remote.
Its whole report is `~/temp/agent/integration-pass-18/report.md`;
the logs are in `~/temp/agent/integration-pass-18-for-alpha-16-scratch/keep/`.
Not approved by anyone;
what the run did and checked itself:

- All nine branches are in at the tips the first brief names,
  with the three repair commits of 2026-11-12;
  this run needed none.
- At the tip:
  `native:build` 32.33 s,
  `native:test:host -- --no-run` 66.20 s,
  `native:test:binary:host -- --no-run` 9.94 s,
  `native:clippy` 36.42 s with no finding,
  `native:build:release` 111.40 s;
  every one exit 0 on the first attempt.
  (On 2026-11-12,
  while a drive filled,
  `native:check` alone took 15 to 46 minutes.)
- The tests each merged branch adds,
  run by name:
  116 runs from 115 names,
  all passed.
  The two controls that failed the gate of `0.6.1-alpha.12` pass.
- Through a wrapper built from the worktree,
  each fixture with its own `HOME` and `XDG_RUNTIME_DIR` and a service started by hand:
  a `git worktree add` in a repository with package-manager state answered in 480 ms while the relink (25 s by the fixture) and the build-state fill ran on in the service;
  the commit that concludes a merge took 54,
  31 and 29 ms against real Git's 5,
  5 and 5 ms,
  the same commit object from both;
  `git worktree remove --force` of a worktree holding a link into a pool took 26 ms and followed no link,
  and a worktree holding a nested subvolume is refused in about 10 ms with the path and four ways forward.
- The question about branch 7:
  the repair of a new worktree's package-manager state runs in the service's slow lane,
  which a landing and its push do not stand behind;
  with nineteen prewarm records queued and the service inside a clone,
  a commit took 45 ms and its push 15 ms.
  Not measured:
  contention on the disk between a large clone and a landing in one process,
  which is the mechanism the 2026-11-12 diagnosis never established.
- Left by the report for the owner:
  the unfinished performance-judge branch (`0efb4bcb4d`) needs a decision on a report recorded before `rawPairedDirectMilliseconds` existed;
  branch 8's `ToolStart::LetGoWithoutAnAnswer` and the line a person reads for it are in this release with wording still open;
  the `HOME`-dependent control of branch 9 fails under a `HOME` too long for a socket name,
  to be fixed as a control or kept as a fixture limit.

The trial merge into `main` with `git merge-tree` was clean (165 files),
and `main` took the branch with `--no-ff` as `71276cb10f` at 11:11:55 (the merge ran 0.76 s on `0.6.1-alpha.15`).
It was dispatched at 11:12:29 from 0.6.1-alpha.15 to 0.6.1-alpha.16 with no gate (an alpha),
workflow run 43460372511;
the bump is on the remote's `main` as `1d0a829ac7`,
and `cargo-publish.yml` run 43460562572 builds the two binaries.

**"No commit goes to `main` between the dispatch and the publication" was a rule of this session's own making,
and it is withdrawn.**
The owner,
2026-11-13:
"that's backwards and implies a defect in our process or CI or whatever."
It first appears in this document on 2026-11-12 (the sections on 0.6.1-alpha.14 and 0.6.1-alpha.15) with no failure recorded as its reason,
and this session told the other session on 2026-11-13 that such a commit "has broken a release before",
which nothing in this document supports.
What the release is built to do,
read from its source:

- `.github/workflows/crate-release.yml` (its header,
  lines 12 to 19) and `package/crate-release/cli/src/push-decision.ts` (line 173 on):
  "main moves every few minutes and a release takes a long while",
  so when `main` moved while the release ran,
  the bump commit is sent again on the new head when none of the paths the release depends on changed,
  and nothing is pushed when one did.
  A commit of documentation or of another package during a release is therefore expected and harmless.
- `cargo-publish.yml` is started on `main` by a dispatch,
  and a run's commit is fixed when the run is made,
  so a commit after that moment cannot change what is built.
- One gap the source shows and no run has shown:
  the publish is started with `--ref main` a moment after the bump is pushed,
  and nothing in it checks that the commit it runs on is the bump commit.
  A commit to the crate's own paths landing in that moment would be published without the release's checks.
  Filed as issue 6294,
  not worked around by holding commits.
- On this machine,
  a commit made on the local `main` while the remote gained the bump commit is a commit behind the remote,
  like any other.
  Tried at once:
  the commit that recorded this (`9dc6859dd5`,
  11:18:02,
  0.9 s) was made while the remote's `main` stood at the bump `1d0a829ac7`;
  the wrapper merged the two as `52c16b435f` ("Merge origin/main into main") at 11:18:03 and pushed,
  and local and remote were equal ten seconds later.
  The release went on undisturbed.
- The other session was told the hold is withdrawn and why.

#### 0.6.1-alpha.16 published and installed (2026-11-13T11:22:21-05:00)

- Published at 11:22:06 with both Linux archives,
  nine minutes and thirty-seven seconds after the dispatch
  (`crate-release.yml` run 43460372511,
  `cargo-publish.yml` run 43460562572;
  crates.io skipped as for every alpha).
  Three commits of this session went to `main` while it ran,
  one of them before the publish run had finished its builds;
  none disturbed it.
- Installed at 11:22:21 with `native:install -- 0.6.1-alpha.16`.
  The install's own sample commit (the toolchain lock,
  `2529462711`) took 821 ms and landed;
  the remote's `main` is at that commit.
  `git --version` names `monochromatic-git-policy-cli 0.6.1-alpha.16`.
- The user manager's journal for 11:22:00 to 11:23:00 holds no line with "reload".
- Agents that were running keep the service of the release that started theirs until it is replaced;
  nothing was restarted.
- A real `git worktree add --detach` of this repository through the installed release,
  with four agents going,
  at 11:22:55:
  **6.97 s**
  (0.97 s user,
  4.07 s system).
  It printed at five seconds that it was taking the snapshot of the main checkout,
  left the six uncommitted paths of the main checkout out,
  and handed the relink of the copied `node_modules` to the commit service to run after it returned.
  On `0.6.1-alpha.15` on 2026-11-12,
  with about forty agents working and a drive filling,
  an add was still running after 339 seconds.
  The two readings differ in release,
  in load and in the state of the drives,
  so this one shows the add returns before the repair,
  and nothing about forty agents.
- The removal of that same worktree with `git worktree remove` (not forced),
  started 15 seconds after the add returned:
  **36.98 s** (0.71 s user,
  26.26 s system),
  exit 0,
  no line printed,
  the worktree gone.
  Pass 18's fixture measured a forced removal at 26 ms,
  "in one step".
  Why the plain removal of a fresh snapshot spends 26 s of system time is not established:
  the walk that proves nothing would be lost,
  a wait for the relink still running in it,
  or file-by-file deletion are the candidates,
  and real Git's own time for the same removal was not measured beside it.
  It goes to the runs on removal in the resume queue as a case to measure with real Git beside it.
- With pass 18 released,
  the condition this document set on 2026-11-12 for starting the runs of rounds 310 to 313 again is met;
  they are in the resume queue with the rest.

#### The launcher's scratch-folder change is finished and waits for its review (2026-11-13T11:38:30-05:00)

The run `launcher-gives-a-run-one-scratch-folder-and-deletes-it-at-run-end-except-keep` ended `idle` at about 11:38 after 231 turns and 47 minutes.
Its branch `feat/pi-shared-subagent-driver-launcher-gives-a-run-one-scratch-folder-and-deletes-it-at-run-end-except-keep` is at `c0a18005c2` on the remote,
six commits ahead of `main`.
Not reviewed and not approved by anyone.
By the run's own report (its whole text is `lastAssistantText` in `~/temp/agent/pi-runs/launcher-gives-a-run-one-scratch-folder-and-deletes-it-at-run-end-except-keep-2/summary.json`):

- The launcher makes `<run name>-scratch` with `keep/` under the scratch root,
  tells the run,
  and empties it except `keep/` at the run's end.
  Its real proof ran the package's own end-of-run step on a made-up ended run inside its own scratch:
  three files and two folders removed,
  `keep/` and the target of a link pointing outside both untouched.
  With the refusal of links taken out,
  the deletion walked through a link and deleted the target's file,
  which is what the guard prevents;
  the saved outputs are in its `keep/guard-proofs/`.
- The end-of-run line gives the sum of the sizes of the files removed and,
  beside it,
  the room of the volume before and after,
  and never calls the sum freed.
- Three readings of the brief it made itself,
  each one condition to change if read otherwise:
  the deletion is done before the launcher lets go,
  so the run's pool place is held until it is over (it measured 2.0 GiB and 22,000 entries in 1.38 s,
  and bounded the step at 1800 s);
  a folder a process of the run still works in is kept,
  as its worktree is,
  and left to `remove-finished-worktrees`;
  the unreadable-folder case is modelled as a mode-000 folder that holds entries.
- Not done,
  and said so:
  a command that lists scratch folders by size with which belong to a going run (rule `SZR` still needs `du`),
  and noticing files a run left outside its folder.
- Found by it and not in its scope:
  the run folders `pi-runs/<name>-<n>` and the reviews folder are never emptied by anything.
- Its own `du` of `~/temp/agent` at 11:24:
  112,941 MiB.

Its own scratch folder held 36 KiB,
all of it `keep/`,
so there was nothing to remove by hand.
Next for it:
the qwen4 review in a worktree of its own,
started when a place is free,
then the merge.
The place it freed went to the resume of `commit-service-is-started-by-the-wrapper-itself-and-needs-no-service-manager` at 11:38:36.

#### The start gate's cap and floors are finished and in review (2026-11-13T11:44:07-05:00)

The run `start-gate-holds-a-machine-wide-cap-on-agents-and-a-floor-for-the-runs-folder-drive` ended `idle` at about 11:44 after 365 turns and an hour.
Its branch `feat/pi-shared-subagent-driver-` with that name is on the remote (`53d5cf44b2` at 11:35:27;
read the tip again before a merge).
Not reviewed and not approved by anyone.
By the run's own report (`lastAssistantText` in its run folder's `summary.json`,
its logs in its scratch folder's `keep/`):

- The gate refuses a start at the cap with the status the retrying start already waits on,
  so a list longer than the free places is started one by one and no longer all at once.
  The cap counts every `pi-*` unit and every launcher of this package;
  an agent it cannot see is counted only through what the caller states
  (`PI_RUNS_OTHER_AGENTS_GOING`).
  A run started by hand without the package's launcher is not counted.
- Floors on three needs,
  each volume found by resolving the folder's real path:
  the build volume as before,
  the volume of the runs folder,
  and the volume of Pi's session files (50 GiB).
  It kept a 50 GiB floor for the runs folder too,
  from the first correction,
  and names `RUNS_FOLDER_FLOOR_BYTES` as the one constant to drop if no separate floor is wanted there.
- `PI_RUNS_FREE_SPACE_BYTES` is replaced by `PI_RUNS_VOLUME_FREE_SPACE_BYTES` and `PI_RUNS_FOLDER_VOLUMES`,
  every use changed with it.
- Left open by it,
  outside its package or its brief:
  `.agents/skills/pi-as-subagent/SKILL.md` still says "The practical limit is 20" and names no cap;
  `doc/handover/agents-at-once-on-this-machine.md` needs its two sentences about the gate replaced at the merge;
  a `sessionDir` in Pi's settings file is not read by the gate,
  only `PI_CODING_AGENT_SESSION_DIR` and Pi's default;
  the package's README failed `markdown/semantic-line-breaks` before this change (70 findings) and still does outside the new sections.

Its scratch folder held 728 KiB,
all of it `keep/`.
Its review (qwen4,
a worktree of its own) was started in the place it freed,
at about 11:45;
the review of the scratch-folder branch takes the place after that.

#### The level of four held; the level of eight started (2026-11-13T11:57:30-05:00)

The readings and the judgment are in `doc/handover/agents-at-once-on-this-machine.md` under "Level 4" and "Level 8".
In short:
sixty readings in the hour,
the home drive never slower than 32 ms,
the build volume 2 ms at the median and 2,157 ms once,
no run lost.
Started for the level of eight,
with four going:
the list `~/temp/agent/pi-runs/batch-2026-11-13-three-resumes-for-the-level-of-eight.json`
(`push-stops-when-fewer-than-a-stated-number-of-bytes-move-in-a-stated-window`,
`commit-is-made-when-its-scratch-reference-cannot-be-proven-and-says-so`,
`index-lock-left-by-a-killed-wrapper-is-cleared-when-its-holder-is-proven-gone`,
each resumed in its own session),
and the qwen4 review of the launcher's scratch-folder change.
The resume queue holds nineteen entries;
issue 6293 is its first and waits for the run on the service that needs no manager,
so the next free place goes to the entry after it
(`reload-fix-brought-onto-main-where-a-program-link-already-is`,
issue 6286).

#### The review of the start gate's change: two defects reproduced, to be answered by its author (2026-11-13T12:10:47-05:00)

The review ran from 11:44:30 to 12:10:47 on `qwen4-max-preview` (the model its feed names) on commit `8f9b026bdc`;
`~/temp/agent/change-reviews/pi-shared-subagent-driver-start-gate-holds-a-machine-wide-cap-on-agents-and-a-floor-for-the-runs-folder-drive/review.md`,
with two reproduction scripts beside it.
Its text says it was written on Kimi K3.1 Pro and checked by `gpt-oss-120b`;
the run's record supports neither,
so its findings stand on what its scripts show.
Weighed by this session:

- **Fix:
  two runs that share a name count as one agent**,
  so the cap lets one more start (reproduced:
  two launchers named `sol-audit`,
  a cap of two,
  the gate answers `start`).
  The fold by name is right for a launcher and its own unit and wrong as a count of agents.
- **Fix:
  a setting of several hundred digits reads as infinity** and switches the cap or a floor off without a word (reproduced:
  the counts line prints `2/Infinity`).
  The same reading is in the pool limits,
  older than this change.
- **Fix:
  one sentence of the README** says the two test settings can only loosen the gate;
  the folder mapping can also tighten it.
- **Dismissed:**
  "the handover file the code names does not exist".
  It is on `main` and was added after the branch left it.
- Examined by the review and not called a defect:
  two gates asked in the same moment can both start,
  landing one above the cap;
  the change's own words allow a count above the level.

The brief that answers it,
`~/temp/agent/pi-runs/start-gate-change-answers-its-review-of-2026-11-13-prompt.md`,
resumes the author in its own session,
adds the two passages outside the package its report named (the skill's "practical limit is 20" and the two sentences of `doc/handover/agents-at-once-on-this-machine.md`),
and is the first entry of the resume queue.
The place the review freed went,
a moment before the review was read,
to the resume of `reload-fix-brought-onto-main-where-a-program-link-already-is` (issue 6286) at 12:10:58;
eight units were going at 12:11:41.

#### The first resumed run of 2026-11-12 is finished: a commit is made when its scratch reference cannot be proven (2026-11-13T12:16:40-05:00)

`commit-is-made-when-its-scratch-reference-cannot-be-proven-and-says-so`,
resumed in its own session at 11:57,
ended `idle` after 63 turns and 18 minutes;
branch `fix/git-policy-cli-` with that name at `c9758832c4` on the remote.
The resume found its session whole and went on from where the full drive had cut it.
Not reviewed and not approved by anyone.
By its own report (`keep/report.md` in its scratch folder,
which held nothing but `keep/` when it ended):

- Eight new controls;
  with the change taken out,
  five of the six that ran failed and two were not reached;
  green at the tip.
  Clippy with `-D warnings` clean.
  Through the built wrapper in a disposable repository with its own `HOME` and `XDG_RUNTIME_DIR`:
  three commits through a read-only reference store,
  each made,
  with real Git in the same state as the oracle.
- The whole `landing::` module:
  1042 passed,
  15 failed,
  4 ignored inside a private PID namespace;
  it says each of the fifteen is a control the namespace or the host falsifies and that it ran each outside and saw it pass.
- **Not done:**
  the package's whole linter never started.
  `lint:monochromatic-lint` waits on `fetch:rust-dependencies`,
  which waited 529 seconds on the shared cargo cache lock before the run ended it,
  and a 14-file run was still going after 25 minutes.
  That wait happened with eight agents going and is written beside the level's readings;
  it is a lock,
  not a drive.
- It calls the branch fit to merge for the code it changes,
  with those two caveats.

Next for it:
its qwen4 review,
then the next integration pass.
The place it freed went to the start gate's author answering its review,
started 12:16:51.

#### The review of the launcher's scratch-folder change: four defects reproduced, all to be fixed before any merge (2026-11-13T12:21:24-05:00)

The review ran from 11:57 to 12:21:24 on commit `c0a18005c2`;
`~/temp/agent/change-reviews/pi-shared-subagent-driver-launcher-gives-a-run-one-scratch-folder-and-deletes-it-at-run-end-except-keep/review.md`,
with five reproduction scripts beside it.
It says another reviewer checked it;
the run's record shows none,
so the findings stand on the scripts.
Weighed by this session:
all four are fixed before this code deletes anything for real,
because each one discards or touches what is still someone's.

- **The end step empties the folder while the run's own work still runs in it.**
  The check for running work is only made on an `idle` end,
  and the scratch folder is not among the folders that count as the run's own,
  in the launcher and in the driver.
  The author's report had said the folder is kept in that case;
  the code does not keep it.
- **An earlier attempt's end step can empty the folder of a new attempt of the same name**,
  because the folder is named by the run's name
  and ownership is not proven again before the emptying,
  which can come half an hour after the readings it relies on.
- **A deletion ended by its own bound is retried at full disk priority for a second whole bound**,
  and no line says the first try was ended.
- **Making the folder follows a symbolic link at its path**:
  it changed the mode of the link's target and made `keep/` inside it;
  a link to nothing ends the start with a raw `ENOENT`.
- Found sound by the review:
  `keep/` survived every reproduction,
  the emptying follows no link and crosses no mount,
  and nothing in the change touches a commit.

The brief that answers it,
`~/temp/agent/pi-runs/launcher-scratch-folder-change-answers-its-review-of-2026-11-13-prompt.md`,
resumes the author in its own session and is the first entry of the resume queue.
Until that is fixed,
reviewed again and merged,
a run's scratch is emptied by hand by the session that started it,
as rule `1SF` says,
and by nothing automatic.
The place this review freed went to the qwen4 review of `fix/git-policy-cli-commit-is-made-when-its-scratch-reference-cannot-be-proven-and-says-so`,
started about 12:21:30.

#### Issue 6295: the Pi driver records a finished run as failed (2026-11-13T12:29:40-05:00)

A run of the other session ended `driver-failed` 120 seconds after its agent had given its report and settled:
"SyntaxError:
Unterminated string in JSON at position 509".
`workTheToolReportedIn` in `package/pi-shared/subagent-driver/src/work-the-run-left-running.ts` (line 131)
parses a `process` tool result out of the feed with nothing around it,
and the feed keeps 500 characters of a result and a cut marker.
Reproduced at about 12:35:
that function,
handed the run's real feed,
throws the same message character for character;
24 records of the feed hold such a result of 509 characters,
the first at line 289
(script and output in `~/temp/agent/issue-6295-driver-fails-on-a-cut-short-process-result-2026-11-13/keep/`).
Filed as issue 6295 with the feed's last lines and the reproduction;
the other session was told its run's report stands.
It can meet any run that used the `process` tool with a long answer,
this work's runs included,
so each ended run's `endReason` is read beside its last message before it is called failed.
A fix has no brief yet;
it belongs with the two launcher changes now being answered,
in the same package,
and is briefed when one of them is merged so the three do not edit the same files at once.

The place that run freed went to the launcher's scratch-folder author answering its review,
started 12:30:02 through
`~/temp/agent/runs-of-2026-11-12-ended-by-the-full-drive/start-the-next-entry-of-the-resume-queue.ts`,
which takes the first entry of the queue that may start,
starts it and takes it off the list,
and starts nothing at or above the level it is given.
A watcher now runs it each time a place comes free.
Eighteen entries are left.

#### The jam fix for a commit whose service does not answer is finished, and issue 6295 marked it failed (2026-11-13T12:33:43-05:00)

`commit-fails-within-a-bound-and-says-why-when-its-service-does-not-answer`,
resumed at 11:10:39,
ended at about 12:33 after 106 turns of the resume and an hour and twenty-two minutes.
Its summary says `endReason: driver-failed` with the message of issue 6295;
its agent had given its whole report first,
so the run is read by that report.
Branch `fix/git-policy-cli-` with that name on the remote.
Not reviewed and not approved by anyone.
By its own report (`keep/` of its scratch folder):

- A commit that finds a stopped or silent service now ends within a bound and says what happened and that the staged work is safe:
  seven controls pass,
  taking 3.6 to 33.2 s each;
  the connect is bounded at 5 s and proved by `getpeername`,
  the greeting is bounded,
  and a line a full pipe cannot take is dropped where it used to hold a landing.
  Clippy with `-D warnings` clean.
- One unit control fails and it says it is not its own:
  `the_wait_for_a_snapshot_made_ahead_is_the_owners_bound_for_an_add` reads a constant no code takes any more,
  and the same assertion fails at the fork point.
  It belongs to the snapshot work and needs an owner.
- **Measured against the rule of the larger of five seconds and twice real Git,
  three alternating rounds each:**
  a commit of 1 path adds 139 ms over real Git's 34 ms;
  of 600 paths,
  2,602 ms over 41 ms;
  of 1,600 paths,
  **6,083 ms over 68 ms,
  over the rule**,
  and 7,123 ms at the fork point,
  so the cost is older than this branch and is in preparation,
  not in the exchange with the service.
  That is the work of the queue entry `commit-of-many-changed-files-is-made-within-five-seconds-of-real-git`,
  which now has a measured case.
- Its text names what it did not fix:
  the service's own 33-second shutdown when it is ended while workers are blocked,
  bounded here on the client's side only.
- It calls the branch fit to merge,
  with the 1,600-path case and that shutdown for a merger to weigh.

Issue 6295 has now marked two finished runs as failed,
this one among them.
Its fix was handed at 12:36,
by a note,
to the run already changing the same file (the launcher's scratch-folder author answering its review),
with what the project requires of it:
a result the driver cannot read never ends a run as failed,
and the question whether the run's work still runs is still answered,
"unknown" counting as work that may run.
This run's scratch folder was emptied by hand to its `keep/` (its reproduction scripts moved in first,
113 MiB of fixtures removed).
The place it freed went to the resume of `add-never-skips-the-cargo-repair-because-of-a-marker-it-carried` at 12:33:44;
seventeen entries are left.
Waiting for a review place:
this branch.

#### The run that brings the fix for issue 6286 onto `main` is finished (2026-11-13T12:36:22-05:00)

`reload-fix-brought-onto-main-where-a-program-link-already-is`,
resumed at 12:10:58,
ended `idle` after 64 turns and 23 minutes;
branch `fix/git-policy-cli-` with that name at `1cb47223f8` on the remote.
Its worktree was clean and was removed by the launcher at the run's end.
It read the three files it had uncommitted when the drive filled,
found them whole,
and did again what the restart had lost (Clippy twice,
the whole test set,
both proof runs,
four measurements,
the gate image).
Not reviewed and not approved by anyone.
By its own report (`keep/` of its scratch folder):

- Nothing of the wrapper asks the user manager for a manager-wide reload:
  no `Reload` member,
  and a guard that fails when any release line asks for one.
  A release change moves the program link;
  a unit at an older text is dropped and started again,
  bounded at 5 s.
- It goes through the manager's five recorded defects one by one with the test for each;
  a manager that does not answer never fails the commit,
  and every wait says what it waits for after 2 s.
- In its fixture the first commit after an install took 162 ms against `main`'s 557 ms and prints no "Updating the commit service...".
- **Three things it wants a reader to know:**
  four test failures that `main` has too (it shows the files are byte-identical to `main` at the commit it merged);
  a service that is truly wedged now costs up to 121 s where it cost about 3 s;
  and a machine that installed `0.6.1-alpha.13` or `0.6.1-alpha.14` pays one unload and start of each worktree's unit on its first commit.
- It says where the path without a manager takes over:
  nowhere,
  on this branch;
  that is the other run's change.
- It calls the branch fit to merge and release.

The 121 s for a wedged service is a cost this branch adds and is weighed at the review,
with the jam fix beside it,
which bounds the same wait from the client's side.
The reviews of this branch and of the jam fix are the first two entries of the queue;
the starter script now starts a review entry through the package's own command for reviews.
The place this run freed went to the resume of `commit-does-not-list-every-reference-on-the-path-it-waits-on` at 12:36:23.
The note about issue 6295 was published to its run at 12:34,
not at 12:36 as the entry on the jam fix says.

#### Two more resumed runs ended: the service that needs no manager says "not yet", and one run measured the cargo lock (2026-11-13T12:39:37-05:00)

**`commit-service-is-started-by-the-wrapper-itself-and-needs-no-service-manager`**,
resumed 11:38:36,
ended `idle` after 130 turns and 58 minutes.
Not reviewed.
By its own report:

- The base is in:
  a service started by the wrapper with no manager and no D-Bus,
  built on musl and glibc,
  twenty controls at the user boundary green with no manager at all,
  no time added that it could measure.
  1,742 of 1,743 tests of the modules it changed pass;
  the one failure and seven more it names are in files its branch leaves byte-identical to its base.
- **Its own answer on a merge:
  not yet,
  for three things.**
  The enhancement (a manager used where there is one) with its two controls is not built;
  an older client retiring a healthy newer service again and again,
  which it says is its own defect,
  is not fixed;
  and the half of the proof that runs with a manager is not run.
- Five choices between two behaviours a person would notice,
  each with its reason:
  a bind over a socket that greets nothing is taken over;
  with `XDG_RUNTIME_DIR` absent it uses `~/.run`;
  `SERVICE_GREETING_SILENCE` is deleted;
  the whole-command lock is narrowed to one start;
  a failing start fails at `START_WAIT` with the log named.
- It ended its turn with that list instead of going on.
  Its continuation is the first entry of the queue
  (`~/temp/agent/pi-runs/commit-service-that-needs-no-service-manager-goes-on-with-what-keeps-it-from-a-merge-prompt.md`):
  the three things,
  and a section saying what the branch already does for issue 6293's case,
  shown by a run,
  for the run that builds that fix on it.

**`add-never-skips-the-cargo-repair-because-of-a-marker-it-carried`**,
resumed 12:33:44,
ended `idle` after 16 turns and 5 minutes:
it had been writing its last report when the drive filled.
Branch `fix/git-policy-cli-` with that name on the remote;
it calls it fit to merge;
its review is the second entry of the queue.
Two things from its report that reach past its branch:

- **An add's reads have no deadline.**
  It held one `open` of a launcher record for 600 s with a preloaded shim and the add waited 90,008 ms until its script ended it,
  printing "still copying the ignored files" while it was in the toolchain repair.
  Reproduced,
  not fixed,
  with its reason in `doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md` on its branch.
- **Cargo's package-cache lock serializes every agent's cargo.**
  Its write-up is `doc/troubleshooting/cargo-package-cache-lock-holds-a-build-for-minutes.md` on its branch (not on `main` yet):
  one exclusive lock for each `CARGO_HOME`,
  taken even with `--offline --locked`;
  on 2026-11-12 a `cargo check` waited 300 s,
  a debug build took 3,250 s of wall clock mostly in that wait,
  and a selection of 37 tests took 256.6 s and lost two tests to the watchdog,
  against 2.9 s with a cargo home of its own whose `registry` and `git` are links to the shared ones.
  Today's 529 s lint wait at the level of eight is the same lock.
  This session's own try at 12:41 shows nothing either way and is no evidence:
  `cargo metadata --offline --locked --no-deps`,
  three times with each cargo home,
  alternating,
  took 99 to 277 ms in both and never printed the lock's line.
  That command was not shown to take the lock at all (with `--no-deps` it may not read the registry),
  and no other cargo was shown to hold it in those two seconds,
  so the probe could not have shown a wait.
  A probe that can needs a control first:
  a cargo home whose lock is held on purpose,
  and a command proven to wait on it.
  Not established:
  whether two cargos with cargo homes of their own can corrupt the shared registry when one of them unpacks a crate the other reads;
  with everything fetched beforehand nothing should be written,
  and that is the condition to prove before every run is given one.

Both runs' scratch folders held only `keep/` at their end.
The two places went to the reviews of the jam fix (12:39:37) and of the issue 6286 run (12:39:46);
eight units were going at 12:40:29.

#### The review of the commit made without a proven scratch reference: a way to lose another command's commit, opened by the change (2026-11-13T12:41:45-05:00)

`~/temp/agent/change-reviews/git-policy-cli-commit-is-made-when-its-scratch-reference-cannot-be-proven-and-says-so/review.md`,
on commit `c9758832c4`,
four reproduction scripts beside it.
Weighed by this session:
both findings are fixed,
and the branch does not merge before the first is closed.

- **A stale marks file lands an earlier attempt's commits on a new base.**
  The sequence:
  the scratch reference of attempt one is refused and the batch is taken from the marks `fast-import` exported;
  the marks file stays;
  another command lands a commit and the branch move is refused,
  so the landing builds the batch again;
  the second `fast-import` is ended by a signal before it writes its marks;
  the fallback reads the first attempt's marks,
  and `update-ref` moves the branch to commits that stand on the old base.
  The other command's commit is no longer in the branch's history.
  Reproduced by the review in Git alone (marks exported after a refused reference,
  marks written only at exit,
  a branch moved to a commit whose parent is not the old value);
  the landing's part is read from the code,
  not run end to end.
- **Checked by this session against `main`:**
  on `main` and so in `0.6.1-alpha.16` that path fails the commit and keeps its tip beside the failure (`service_land_objects_of_batch.rs`,
  lines 168 to 171);
  it is this branch that makes it land.
  The loss is not in the release.
- **A held batch is told "The branch names the commit now"** while the branch has not moved;
  read from the code,
  with the control that checks only the start of the line.

The brief that answers it (`~/temp/agent/pi-runs/commit-made-without-a-proven-scratch-reference-answers-its-review-of-2026-11-13-prompt.md`) resumes the author in its own session and is second in the queue:
the marks an attempt reads are that attempt's own,
an import ended by a signal is no batch,
no batch reaches the branch move unless its first commit stands on the attempt's base,
and the whole sequence is reproduced in the landing itself by a control that fails before the fix.

#### The start gate's author answered its review, and the stale index lock fix is finished (2026-11-13T12:45:48-05:00)

**The start gate's change**,
resumed 12:16:51,
ended `idle` after 158 turns and 27 minutes.
By its own report:
both of the review's scripts reproduced before its fixes and neither does after;
two same-named runs count as two agents;
a setting that cannot be held exactly is refused,
not only one that reads as infinity;
the README's sentence is corrected;
the skill's "practical limit is 20" and the handover file's two sentences are changed on its branch.
Its real `--counts-only` printed "every agent on the machine 8/4":
eight going against the gate's own default of four.
Left open by it:
the default is 4 while the level is 8,
so a session passes the level as `PI_RUNS_MACHINE_CAP=<n>` and one that passes nothing is held to 4
(it kept the level a variable so that a change of level is no code edit);
and the numbered steps of "How to count before a start" in `doc/handover/agents-at-once-on-this-machine.md` still describe the hand count.
Its second review is the first entry of the queue.
When that is back clean it is merged,
and the queue is then handed to the batch command with the level as the cap,
which ends the hand count.

**`index-lock-left-by-a-killed-wrapper-is-cleared-when-its-holder-is-proven-gone`**,
resumed 11:57,
ended `idle` after 111 turns and 46 minutes;
branch `fix/git-policy-cli-` with that name on the remote.
Not reviewed.
By its own report:

- A lock a killed wrapper left is cleared by the next command when,
  and only when,
  the wrapper's own record proves its holder gone
  (a PID file born with the lock,
  a record naming that number,
  that birth identity judged gone on the same boot and namespace,
  a local file system,
  a complete scan finding no holder,
  the name still the judged inode).
  No clock decides anything,
  and only the holder of an exclusive `flock` reaches the unlink.
- Eight binary tests;
  with the pass taken out,
  six fail;
  the two that pass both ways assert keeping.
  355 unit tests pass;
  Clippy clean.
- Found beyond its brief and fixed:
  the forwarded-writer retry ran Git up to 50 times behind a hold that never ends,
  printing its notice each time;
  now one attempt and one notice.
- **Its stated limit,
  which needs the owner:**
  a lock left by a real Git that was killed (a closed terminal,
  an IDE) is still reported and not repaired,
  because it carries no record of the wrapper's.
- It calls the branch fit to merge.
  Its review is the second entry of the queue.

The two places went to the author of the commit made without a proven scratch reference (12:45:48) and the review of the cargo repair fix (12:45:59).

#### The reference listing is off the commit's waiting path; a second review has to be asked for by hand (2026-11-13T12:55:20-05:00)

**`commit-does-not-list-every-reference-on-the-path-it-waits-on`**,
resumed 12:36:23,
ended `idle` after 67 turns and 19 minutes;
branch `perf/git-policy-cli-` with that name on the remote.
Not reviewed.
By its own report:

- From 2,286 timing records:
  `git for-each-ref` over every reference ran in 98.0% of commits,
  7 ms at the median and 26,357 ms at the worst.
  The set is now read from `packed-refs` and the loose files by the package's own reader,
  with one `git for-each-ref` left for what that reader cannot prove.
  Children for each commit go from 13 to 12.
  61 tests pass;
  Clippy clean.
- The child's own work is milliseconds (220 system calls,
  1.18 ms);
  a reader paced at 1,024 bytes every 25 ms stretches it to 3.34 s.
  Why two recorded commits held it for 13.9 s and 26.4 s it did not reproduce and does not claim.
- **Its own limit on what this buys:**
  it "does not fix today's 56 to 199 s commits":
  by the records most of that time is the wrapper's own index write (95 s and 82 s in two landings),
  22.8 s inside the reference step,
  and waits of 17 to 65 s before a landing begins,
  none of which this branch touches and none of which has a paired measurement with real Git.
  ("Today" in its text is 2026-11-12;
  its session is that day's.)
- The paired measurement the changed rule asks for was not made:
  with a private `HOME` and `XDG_RUNTIME_DIR` and no bus the wrapper refuses a commit in 80 ms,
  the same wall issue 6293 is about from the other side.
- It calls the branch fit to merge for what it changes.
  Its review is second in the queue.

**A second review of a branch cannot be asked for with the branch's name.**
`start-reviews-of-finished-branches` answered "already reviewed" for the start gate's branch and started nothing,
while this session's starter script had already printed that it started and taken the entry off the queue.
The script now says "asked for" and points at the command's own output,
and it has a second kind of entry:
a review over a range of its own under a name of its own
(`write-a-brief-for-a-review` and a run on the reviewer's provider and model).
The second review of the start gate,
over `8f9b026bdc...5643dde10d` (six files),
was started that way at 12:56:03.

#### The owner is away for six to ten hours from 2026-11-13T18:48:09-05:00

The owner,
in the terminal at about 18:47:
"I'm going to be away for 6 to 10h.
You keep working."

What that means for the coordinating session until the owner writes again,
by the rules that already stand:

- The queue goes on:
  each run that ends is read and routed
  (a review for an author's answer,
  the findings back to the author,
  a pass for a branch whose review found nothing),
  and each pass that reports fit is merged into `main`,
  released,
  installed and sample-committed,
  in the order they finish.
  Publishing alpha releases of the wrapper stands authorized from earlier in the effort.
- Nothing is asked through the question tool while nobody is there to answer.
  A choice that a recorded decision settles is adopted,
  written under "Adopted while the owner was away" in the section it belongs to,
  and is open to veto.
  A choice no record and no measurement settles is not made:
  the work that needs it waits,
  everything else goes on,
  and the question is kept in the list at the end of this section for the owner's return.
- Nothing destructive beyond what the owner already ordered
  (the deletion of the two old toolchains' build folders,
  going since 18:30:32),
  nothing sent outside this repository other than its own issues and releases,
  and no change to the pools:
  about twenty-five agents stays the most.
- The units this depends on and when each ends by itself:
  the filling unit `fill-free-places-and-put-ended-reviews-back-at-level-24-20261114T085433`
  (started 2026-11-14T08:54:33-05:00 for eight hours,
  so it is started again by 16:54;
  the one at level sixteen was stopped in the same second,
  on the owner's answer that the cap resumes at twenty-four),
  the drive probe at level twenty-four
  (a unit named `disk-ceiling-probe-level-24-` with its start second,
  started within a minute of the filling unit for eight hours;
  it ends with status 3 on two slow home-drive readings in a row,
  and the rule then gives twenty),
  and the waiter of the moment
  (eight hours from its start,
  started again each time it reports).

Questions kept for the owner's return:

- Added 2026-11-15T22:56:00-05:00,
  about the rotation of the credentials,
  to be settled before the owner rotates:
  - A run that is going when a value is changed does not know the new value (the driver reads the values once,
    at a run's start).
    So "rotate when the last run from before the merge has ended" still leaves every run going at that moment unmasked for the new values.
    Two courses,
    neither stopping a run:
    starts are held (the filling unit stopped between two rounds) and the going runs are left to end by themselves before the owner rotates,
    which costs up to a run's wall clock with nothing new started;
    or the owner rotates with runs going and accepts that one of them may print a new value.
    A third,
    a driver that reads the values again during a run,
    is a change to the masking and against "keep the masking work narrow".
  - While the owner edits the store,
    a start that meets a half-written `.env.local.json` is refused (a store that is there and cannot be read stops the run),
    and the scratch starter has already taken the entry off the queue.
    The session stops the filling unit between two rounds for the edit,
    starts one canary run after it,
    and starts the unit again;
    the owner's word before and after the edit is what this needs.
  - Every place that holds each value,
    names only (38 values,
    34 of them held in more than one place):
    `~/temp/agent/secret-environment-values-shown-to-model-providers-by-pi-runs-2026-11-14/keep/every-place-that-holds-each-value-names-only-2026-11-15T2254.md`.
    A key changed in one place and left in another keeps a dead key there.
- Added 2026-11-15T22:34:53-05:00,
  from the run on the automatic push of a branch never pushed
  (tip `c11272e4b6`,
  six controls and no product change:
  a commit on such a branch is pushed to `origin` with its upstream set,
  as `SPEC.md` lines 9204 and 9205 say;
  what pass 53 saw were two `git merge` commands,
  which the trigger declines for a branch with no upstream),
  not blocking work:
  - Should a merge on a branch never pushed push it and set its upstream,
    as a commit there does?
    Today the trigger declines it (`upstream-not-single`) and `SPEC.md` near line 9048 and `README.md` line 556 say so.
  - A declined push says nothing to the person;
    only the trigger's record file explains it.
    Is one line of notice wanted,
    or a README line naming the record file?
  - Three settings the author measured where the rule can be read either way,
    left as built:
    `push.default=nothing` with no upstream and an `origin` (the wrapper pushes;
    plain Git refuses);
    `remote.pushDefault` naming another remote with no `origin` (skipped in silence);
    `branch.<name>.remote` naming another remote with no `.merge` (pushed to `origin`;
    plain Git refuses).
- Added 2026-11-15T02:12:39-05:00,
  from two authors' reports of that hour,
  not blocking work:
  - The review brief's template
    (branch tip `1bcee2933e`,
    in review):
    a review that states "4 of 9 listed files read in full" is counted as covering its change,
    since its statement does not contradict the brief.
    Should a review count only when it states that it read every listed file?
- Added 2026-11-14T22:38:58-05:00,
  from the report of the run on a refused service start
  (`~/temp/agent/controls-of-a-service-start-refused-agree-with-wrapper-2026-11-14/keep/`,
  branch tip `2df2853ed6`,
  in review),
  not blocking work:
  - Before it ends,
    the wrapper now waits up to 250 ms for its log thread to write what was handed to it
    (`WAIT_BEFORE_AN_EXIT`,
    with its measurement beside it:
    a median of 3,160 µs against 3,052 µs on an exit,
    inside the spread).
    Is 250 ms the bound wanted?
- Added 2026-11-14T11:41-05:00,
  each from an author's report of that morning and none blocking work:
  - The commit service started by the wrapper itself (tip `77f5d525e3`):
    does a scope's service that answers after `START_WAIT` get a grace period,
    and is the claim file,
    which is now transient,
    given another name?
  - mpm-shadow's cleanup (tip `3a96da6dbf`):
    are one year for the work limit and one hundred years for the age floor the right largest values?
  - The queue of runs filled from the package,
    its third answer (tip `a634fbf060`,
    added 2026-11-14T17:41-05:00):
    does a put-back finish an interrupted set-aside itself?
  - The commit service that needs no service manager (tip `b896c60d97`,
    added 2026-11-14T15:02-05:00):
    a service that is alive but stopped (a debugger,
    a starved acceptor) reads as recovering,
    and the command ends after up to two minutes;
    is a shorter bound wanted with the same words?
  - mpm-shadow's install removes no version,
    the fresh run's second answer
    (tip `937485686f`,
    added 2026-11-14T19:22-05:00):
    is keeping a version when all 32 claim names are taken the trade wanted?
  - mpm-shadow's cleanup of old versions,
    its fourth answer (tip `b416f1e2b0`,
    added 2026-11-14T16:23-05:00):
    on Windows,
    where no inode is read,
    is the write time alone enough to say an entry is the one judged?
  - mpm-shadow's cleanup of old versions (tip `542b881860`,
    added 2026-11-14T14:48-05:00):
    a `current` link can dangle until the next sync repairs it;
    no store-wide lock is adopted to close that window,
    by the project's rule on concurrency,
    open to veto.
  - The queue of runs filled from the driver package (tip `9a778654e9`,
    added 2026-11-14T13:15-05:00):
    is half an hour the right bound for the notice that the filling has stalled;
    is an entry whose batch gave up waiting for a place at its two-hour deadline put back
    (a fresh run now covers a launcher that fails or gives up)?

##### The deletion ended at 18:49:59

- Both folders,
  512 shards,
  in 19 minutes and 27 seconds from 18:30:32.
  The folder of 2026-11-10 is gone;
  of 2026-11-11 two shards stand with the two root-owned folders named under "Questions kept".
- Free on the build volume:
  1,439 GiB when it began,
  2,299 GiB when it ended.
- Readings it took before each shard:
  six of the build volume over five seconds
  (9,650 ms,
  15,201 ms,
  12,186 ms,
  7,881 ms,
  9,018 ms and 6,104 ms),
  never two in a row,
  so it never stopped itself;
  the home drive's slowest was 98 ms.
- Six shards held test fixtures without permissions that a first removal could not enter;
  opening their permissions and removing again took four of them,
  and the two with root-owned folders stayed.
- The brief of the cargo-shadow cleanup run,
  which had not started,
  now carries these measurements:
  deleting is quick here where a read-only walk was not,
  and a cleaner has to report an entry it cannot remove and go on.
- The hour that judges the level of agents started at 18:51
  (unit `disk-ceiling-probe-level-32-the-hour-that-judges-20261113T1851`).

##### `0.6.1-alpha.19` is installed (2026-11-13T18:53:05-05:00)

Not final and not approved:
read by the coordinating session from the output of `native:release:wait` and `native:install`.

- The release run of pass 21 ended with success and `monochromatic-git-policy-cli-v0.6.1-alpha.19` is published
  with its archives for both Linux targets.
- `native:install -- 0.6.1-alpha.19` began at 18:52:53 and committed the lock.
  The sample commit took 1,208 ms and landed at the first attempt;
  its timing line names `0.6.1-alpha.19` as the release that answered,
  after seeing `0.6.1-alpha.18` and one update round,
  with 739 ms waiting for the answer and 218 ms of preparation.
  The service journal held no line from the sample commit's start onward.
- So the jam fix is in the installed wrapper:
  a commit whose service answers nothing ends within its bound and says why,
  where it waited without end before.
  Not shown on this machine by the installed release:
  the jam itself has not come up since,
  so the bound is shown by the pass's controls and not by a real stall here.
- The next version is `0.6.1-alpha.20`,
  for whichever of passes 22,
  23 and 24 reports fit first.

##### The removal-goes-around answer passed its second review and is pass 25 (2026-11-13T18:55:47-05:00)

Not final and not approved:
the coordinating session's reading of the review,
which ended at 18:49:22.

- The review of `50d55b0b8d`
  (`~/temp/agent/change-reviews/git-policy-cli-removal-goes-around-answers-after-its-first-review/review.md`)
  found no defect that discards a person's data,
  fails a commit or a merge,
  lands a removal twice
  or waits without a bound.
  It built the crate at that commit and ran 32 focused controls,
  all passing,
  and probed that `rmdir` of an empty subvolume root succeeds on this host.
- It reports one finding,
  found by reading and not reproduced:
  when the volume a removal goes around is removed by somebody else during the pass,
  the command prints the notice of a subvolume destroyed in one step with files the service deletes later,
  where the root went by `rmdir`,
  the files were already gone and nothing is queued.
  Weighed:
  the removal is right and only the words are false,
  so it does not hold the branch back;
  it earns a fix because a message naming a deletion still to come sends its reader looking for one.
- One candidate the review dismissed it also calls a real gap:
  a renamed subvolume that nothing deletes,
  when the inline destroy in `hand_over_with` fails after the service has settled the record.
  It loses nothing and waits on nothing,
  and it holds room on the volume whose filling ended twenty runs on 2026-11-12.
  The author is asked whether the sequence can happen as the code stands
  and whether the lines are the change's own or older;
  a run of its own follows from that answer.
- Routed:
  integration pass 25 for `0.6.1-alpha.23`,
  pinned to `50d55b0b8d`,
  queued at the head
  (`~/temp/agent/pi-runs/integration-pass-25-for-alpha-23-prompt.md`);
  the author,
  resumed with its session,
  on the finding and the two questions
  (`~/temp/agent/pi-runs/removal-goes-around-answers-its-second-review-of-2026-11-13-prompt.md`),
  queued behind the two cleanup runs.
  What the author commits comes after the pinned commit and gets a review and a pass of its own.
- The scratch folder `~/temp/agent` measured 321 GiB at 18:55
  (`du`,
  one level deep):
  `change-reviews` 66 GiB,
  `pkgrepair-repair-off-the-path` 65 GiB,
  `sonnet-audits` 45 GiB,
  three run scratch folders of 28 GiB each,
  `kimi-trials` 17 GiB,
  `module-test-logs` 11 GiB.

##### The issue 6299 fix is written and the build-tree correction is in (2026-11-13T19:01:05-05:00)

Not final and not approved:
the coordinating session's reading of two runs that ended at 18:54:36 and 18:57:48.

- **Issue 6299.**
  The fix is on `fix/pi-shared-subagent-driver-a-run-that-settled-and-whose-pi-exited-zero-never-ends-as-driver-failed`
  (tip `7faa687169`;
  report in `~/temp/agent/issue-6299-a-run-that-settled-and-whose-pi-exited-zero-never-ends-as-driver-failed-scratch/keep/report.md`).
  The cause its author measured:
  `workTheToolReportedIn` parsed the `result` of a feed's `tool_end` line as JSON,
  and that field is a preview cut at 500 characters with the length appended,
  so an answer of four-digit length is cut inside a string at position 509.
  The read runs at the idle check,
  which is the 120 s after settling.
  Fifteen summaries carried the error by 18:40,
  the earliest from 2026-11-12T14:23-05:00;
  of the newest 120 runs,
  16 feeds could not be read by the reader as it was.
  The run that wrote the fix ended `driver-failed` by the same defect with its work done.
- The branch keeps a `process` answer whole in a feed record of its own,
  has every reader of a feed or a session read whole lines only,
  and keeps a failed read beside the end reason (`workProblem`) where it used to decide it.
  Its author measured that a reader in the same process sees a line cut in half
  in 17 and in 39 of 1,200 reads of a feed being appended to.
- Limits its author names:
  a run whose leftover work could not be read ends as the run it was,
  not kept open;
  a last line without its line feed is not read;
  the growth of a long feed by the new record is not measured.
- Routed:
  its review is queued at the head
  (`reviewOfBranch`,
  source `package/pi-shared/subagent-driver/src`);
  the issue has a comment with the cause and the branch.
- One unit test of the driver,
  `the silence starts afresh when a compaction ends` in `src/wait-for-an-answer.unit.test.ts`,
  failed once in three runs of the whole suite on that branch and passes alone.
  By the rule `SUF` that is a contention or ordering defect until measured otherwise,
  so a run of its own is queued
  (`~/temp/agent/pi-runs/driver-unit-test-of-the-silence-after-a-compaction-passes-in-its-suite-as-it-does-alone-prompt.md`).
- **Build tree of the wrapper.**
  The author's correction is `446e9e7f6b`,
  which changes `package/git-policy/cli/doc/development-profile-measurements.md` alone
  (one file,
  28 insertions and 6 deletions against the reviewed `bf9c397cf2`,
  read from `git diff --stat`).
  The author measured what the review had read:
  the gate's two environment settings override the manifest's profile,
  so the gate compiled without debug information before the change and after it.
- Routed:
  integration pass 26 for `0.6.1-alpha.24`,
  pinned to `446e9e7f6b`,
  queued at the head
  (`~/temp/agent/pi-runs/integration-pass-26-for-alpha-24-prompt.md`).
  Pass 25 had started at 18:55:49,
  so the two could not share a pass.

##### The discarding-commands answer loses files ten ways; two journal tests are corrected and a third is red (2026-11-13T19:13:13-05:00)

Not final and not approved:
the coordinating session's reading of two runs that ended at 19:06:08 and 19:09:27.

- **Discarding commands** (`0da808e1e0`).
  Its second review
  (`~/temp/agent/change-reviews/git-policy-cli-discarding-commands-answers-after-its-first-review/review.md`)
  built the wrapper at that commit and reproduced ten sequences in which a command the guard lets run
  destroys a file a person made,
  with exit status 0 and no copy,
  each with a control the wrapper refuses:
  a zero-byte pathspec file read as "nothing is written" where Git switches the branch by force;
  quoted pathspec-file entries not unquoted;
  `restore` reading the first `--source` where Git keeps the last;
  four places where a path or a revision that is not UTF-8 is decoded lossily before the lookup
  (`checkout-index --prefix`,
  `read-tree --prefix`,
  `restore --source=`,
  the inline `--pathspec-from-file=` name);
  the interactive clean's cap to one force not keeping a bare repository while its notice says it does;
  an interactive clean through a `!` alias never capped;
  and a `checkout.guess` query ended by a signal read as guessing turned off.
  It found nothing against "Commits should never fail" and no wait without a bound.
- Weighed:
  every one is a reproduced loss through a command the change exists to guard,
  so all ten go back to the author,
  resumed with its session
  (`~/temp/agent/pi-runs/discarding-commands-answers-its-second-review-of-2026-11-13-prompt.md`),
  queued near the head.
  The brief also asks for what the review dismissed:
  the guard's whole-worktree listings are right only while the `require-root` policy refuses guarded forms below the root,
  and that dependence is either written where it can be met or removed.
  The branch stays out of every pass until its third review.
- **Two tests of the journal's start** (`e05bcd57b2`,
  one test file).
  Both failed on `main`;
  the author's reading,
  with the `SPEC.md` lines and the commit `de74ced87d` behind it:
  the code is right and the tests stated a read that waits on a pipe,
  which the project forbids.
  Both were rewritten and each shown failing against a planted break.
- The launcher's review reads no file of a change that touches tests alone,
  so its review is hand-written
  (`~/temp/agent/change-reviews/git-policy-cli-two-tests-of-the-journal-restored-at-start-state-what-a-plan-read-from-a-pipe-does/brief.md`):
  it judges each test by whether it fails when the code is broken,
  and lets the reviewer plant breaks in its own worktree,
  one at a time,
  none left.
  Queued at the head.
- **A third test is red on `main`** for the same cause:
  `a_client_is_greeted_beaten_and_landed_while_the_journals_plan_gives_no_answer`
  in `service_server_greets_before_the_journal_is_restored_tests.rs`.
  Its fixture stands a pipe that no longer holds the read.
  Its subject still matters
  (a service greets,
  beats and lands while its journal's read has not answered,
  and a read can be slow here without a pipe),
  so a fresh run is queued to hold the read through the package's own fault points
  (`~/temp/agent/pi-runs/control-of-the-greeting-before-the-journal-is-restored-states-a-read-the-code-can-still-make-prompt.md`).
- A wording corrected in briefs from here on:
  "nothing you run reaches this machine's service manager" read as a limit that forbids `systemd-run --user --scope`,
  which the rules file requires.
  The sentence now says that no fixture of the package's tests reaches it
  and that a capped scope for the agent's own commands is no contradiction.
  Briefs queued before 19:10 carry the older sentence.
- Started since 18:55:
  pass 26,
  the review of the issue 6299 fix,
  and the commit-forms author.

##### The issue 6299 fix is in `main`; two authors' answers go to review; two lock-wait tests are red on `main` (2026-11-13T19:38:05-05:00)

Not final and not approved:
the coordinating session's reading of three runs that ended between 19:30:47 and 19:34:03,
and of its own commands.

- **Issue 6299.**
  The review of `7faa687169`
  (`~/temp/agent/change-reviews/pi-shared-subagent-driver-a-run-that-settled-and-whose-pi-exited-zero-never-ends-as-driver-failed/review.md`)
  found no defect:
  it read the thirteen changed source files whole,
  built the package in a copy,
  wrote and ran four probes
  (the reading order and a cut preview,
  a failed read keeping the end reason,
  writer and reader ordering across 200 runs,
  whole lines of a session),
  and ran the changed unit suites and the two end-to-end tests.
  The review run itself ended `driver-failed` by the defect under review,
  with its review written.
- `main` had changed one document of the driver since the branch began
  (`0ece9aeaec`),
  so the merged code is the reviewed code.
  Merged as `47a403a0e2` at 19:36:16;
  the commit `1803914631` closes the issue.
- After the merge the package's type check failed in the main checkout,
  because its tests import the built output and that was older than the merge
  (`has no exported member 'PROCESSES_RECORD_KIND'`).
  After `mise run //package/pi-shared/subagent-driver:build` the type check is clean
  (`~/temp/agent/driver-type-check-on-main-after-the-issue-6299-merge-2026-11-13/keep/`).
  The launcher's commands run from source,
  and the counts command answered after the merge.
  What a run that ends from here on shows
  (`idle` where it was `driver-failed`,
  or a `workProblem` beside the end reason) is still to be read from the next runs that end.
- **Guards refuse with an opt-out**
  (tip `193ad97fc6`).
  The author ran the second review's reproductions,
  saw both findings,
  and fixed them with three controls each shown failing first:
  a deletion refused because the name is already gone counts as done
  (asked of Git,
  never read from the refusal's words),
  and the last finished record of a capture drops its ref.
  Cost on the waiting path,
  round by round:
  `git status` +0.84 ms median,
  a merge that carries an edit -1.23 ms median.
  Its review over `main...193ad97fc6` is queued at the head.
- **Reload fix,
  the two observations**
  (tip `ca3b4f34d5`,
  after the pinned `575c585373` that pass 22 carries).
  No wait of the unload can end a commit any more
  (the functions return a value that cannot be an error),
  with a control that failed before;
  the link's message now says exactly when a commit cannot be written.
  Its review over `575c585373...3cd5317f1b` is queued at the head;
  a pass follows it once pass 22 is in `main`.
  The author names a sentence in `doc/planning/git-wrapper-reload-remedy.md`,
  outside the package,
  that still carries the older condition;
  it is corrected with that follow-up.
- **Two tests are red on `main` on this machine**,
  found by the guards-refuse author on a worktree of `main`'s tip:
  `merge_never_fails::a_merge_waits_for_a_held_index_lock_and_then_lands`
  and `merge_never_fails::a_merge_that_waits_out_a_live_holder_is_saved_and_not_failed`.
  A merge that meets a held `index.lock` ends after about three seconds with "held by an owner nothing proves alive",
  because the scan finds no holder and could not look at 689 processes of other accounts.
  That is a merge that fails where the project says it waits,
  on any machine that runs containers and system services.
  (Wrong in both halves,
  corrected 2026-11-13T22:32:01-05:00 in the section "Two reviews with defects,
  two authors finished,
  and a correction":
  the merge saves itself and exits 0,
  `SPEC.md` says it never waits for another program's command,
  and the two controls are the stale side.)
  A fresh run is queued near the head
  (`~/temp/agent/pi-runs/merge-that-meets-a-held-index-lock-waits-for-its-live-holder-on-a-machine-with-other-accounts-processes-prompt.md`).
- Also from that author,
  now in briefs:
  a worktree's `target/debug` can hold a wrapper binary older than the branch after the shared build folder was cleaned;
  a probe asks Cargo where its binary is and checks the version and time.
  Whether cargo-shadow should leave such a copy at all is for the cargo-shadow cleanup run's report to say.

##### Pass 22, the reload fix, is in `main` and `0.6.1-alpha.20` is dispatched (2026-11-13T19:45:38-05:00)

Not final and not approved:
written by the coordinating session from the pass's report and its own commands' output.

- **Pass 22** reported at 19:37:19 that its branch is fit to be released
  (`~/temp/agent/integration-pass-22-for-alpha-20-scratch/keep/report.md`).
  The reviewed commit `575c585373` merged with no conflict.
  One thing met:
  the finished-records control that reached `main` in pass 20 set `ClientConfig.units_record_dir`,
  a field the reload fix removed,
  so the binary test target stopped compiling until the pass took that one line out (`9f16d2ee03`).
  Build,
  both test compiles and Clippy pass at its tip `2d2f28b903`,
  which holds `main` up to `8f55758715`;
  the 21 controls the branch adds pass at every tip;
  the 74 binary tests of the modules it touches pass.
- Its measurements:
  a commit of one changed file through its release build added 59,
  26 and 25 ms over real Git in the same round
  (the first round holds the fixture's first provisioning);
  installed over a running service of `0.6.1-alpha.19` in a container with 1,259 loaded units,
  the first commit landed in 123 ms with no manager-wide reload asked,
  the unrelated session service stayed alive,
  and the one reload the container's manager recorded was the older release's own.
- The branch's own proof task refused to pass,
  as its documentation says it must when its control arm proves nothing:
  the only `0.6.1-alpha.13` build at hand provisions through `systemd-run` and leaves no unit template to change.
  A real `0.6.1-alpha.13` or `0.6.1-alpha.14` release build would give that arm something to meet.
  Not run since.
- Before the merge:
  `main` held seven commits the pass's tip did not,
  none of them under `package/git-policy/`
  (`git diff --stat` of the one merge among them,
  `47a403a0e2`,
  against its first parent names the driver's files alone),
  so the merged wrapper is the tree the pass checked.
  Merged as `33ba2a906b` at 19:43:48.
- `mise run //package/git-policy/cli:native:release -- 0.6.1-alpha.19 0.6.1-alpha.20` dispatched run `43536177931`;
  `native:release:wait` is going in the unit `gpc-release-wait-0-6-1-alpha-20`.
  Then the install and a sample commit.
- What the merge unblocked:
  the branch `af735d6330` (the commit that does not land says what stopped it) was held until the reload fix was in `main`.
  Its author is resumed to bring it onto `main`,
  dropping each case `main` already answers since `0.6.1-alpha.19`
  (`~/temp/agent/pi-runs/commit-that-does-not-land-says-what-stopped-it-is-brought-onto-main-with-the-reload-fix-prompt.md`),
  queued.
- **Every pass still going was checked against a `main` that did not hold pass 22.**
  Before each is merged,
  `git log <pass tip>..main -- package/git-policy/` is read;
  where it lists anything,
  the pass merges `main` again and reruns its build,
  both test compiles and its controls before the merge into `main`.
  Both breaks of this kind today had no textual conflict and sat in a test target alone.

##### The review of the empty-tree fix meets "Merge when shown to narrow"; the wg tests are read and four of five change the host; six more runs read (2026-11-15T21:05:52-05:00)

Not final and not approved;
written by the coordinating session.
Reviews are by Kimi K3.1 Pro while the Qwen quota is dry.

- **The fix for the empty-tree commit** (`3882e11ddf`,
  whole range against `main`,
  19 of 19 files and the whole diff,
  both wrappers built from archived sources).
  The review's conclusion:
  three findings remain and none is an outcome `main` does not also have or have worse.
  The pair that shows the narrowing is the reviewer's own,
  at the seam both builds have (`service-staged`),
  since the branch's control waits for a marker `main` lacks:
  `keep/staged-ordinary-main.log`,
  exit 0 with `files=[]`;
  `keep/staged-ordinary-tip.log`,
  exit 1 with `HEAD` unchanged.
  The branch's control with the index lost after the capture passes at the tip with exit 0 and both files (`keep/direct-index-tip.log`).
  What discriminates is "no commit lands with a tree other than the one asked for",
  not "the commit succeeds".
  The three findings:
  a message's value spelled `--fixup=reword:HEAD` switches the tree check off,
  and with the index lost after the capture the empty tree lands (high,
  tip;
  `main` lands it for every message);
  an index gone before the first capture is refused where `main` lands the empty tree (a commit that fails,
  narrower than `main`);
  a sweep that finished is taken for a volume that cannot answer (tip and `main`,
  at function level).
  The two property tables pass on a refused row.
  **A reading of this session,
  not run:**
  `the_form_of_the_commit` compares to the exact text `--amend`,
  and `gitcli(7)` says "git commit --amen behaves as if you typed git commit --amend";
  so an abbreviated amend would be held to an ordinary commit's parents and refused with its index intact,
  where `main` makes it.
  The author measures that first.
  The owner,
  asked with this stated:
  "Merge anyway;
  the fix follows".
  **So:**
  the branch goes into a pass of its own after pass 56 is in `main` (both touch the binary test target),
  then a release and the gate.
  That release is the one after pass 56's.
  The pass reports the explicit control that asserts exit 0,
  since a green table says nothing about refused rows.
  After the install:
  count the text "cannot be told after" and "is not the one this command asked for" in the commit services' journals,
  to see whether the new stops fire in practice.
  Author's tenth run queued first at 21:03:28 (the measurement into `keep/abbreviated-options-measured.md` first,
  then the findings,
  the tables,
  and the span for a drawn tree the owner asked for).
- **wg lifecycle branch,
  the five tests read from their sources** (a same-vendor agent's reading,
  with file and line;
  nothing was run by it).
  Confined:
  `cli-quicker:test:integration:block` (no `sudo`;
  every `nft`,
  `ip` and `sysctl` call runs inside `unshare --user --net --map-root-user`).
  Not confined:
  `:bypass` (veth ends with addresses in the host's namespace,
  a `wg-quicker-sentinel-*` unit in the system manager,
  queries to the host's resolver);
  `:route` (writes `/etc/opensnitchd/system-fw.json` as root and the daemon reloads);
  `cli-quicker-exempt:test:functional` (23 tests as root in the host's cgroup root,
  the shared BPF pin folder and lock,
  a sentinel unit;
  it cannot end green as written);
  `:test:functional:protocols` (one root test on one throwaway cgroup;
  whether it disturbs the live watcher could not be told by reading).
  Against `main`,
  by reading:
  F2,
  F3,
  F5 and F6 are the same code there;
  F4 is worse there (no deadline at all);
  F7's code is absent there.
  The owner's answers are in "Owner decisions in force",
  round eighteen:
  the four in a VM,
  the branch merged with its findings fixed on `main`.
  The confined test ran at the tip in a throwaway worktree (removed after) and ended with exit 0 and its line "wg-quicker traffic block integration passed";
  its whole output is `~/temp/agent/wg-lifecycle-tip-the-one-confined-test-run-2026-11-15/keep/test-integration-block-at-cd83212379-output.txt`.
  **The branch is merged into `main` as `5242fb4202` (2026-11-15T21:07:12-05:00)**:
  95 files,
  all under `package/wg` but one troubleshooting doc,
  no conflict.
  Nothing is deployed,
  and nothing is deployed until the six findings are answered and reviewed and the four privileged tests have run in a VM.
  Two fresh runs queued at about 21:08 on top of `main`:
  the six findings (ninth in the queue),
  and the four privileged tests made to run in a virtual machine (seventeenth).
- **Landing never waits**,
  seventh run ended at `c9bde6d446` (four findings answered per its report).
  Review queued third at 21:03:28 (50 code files).
  Passes 29 and 34 wait on it.
- **Reviews that ended with reproduced findings,
  each author queued again by 21:11:24:**
  the review brief writer for every kind of code file (`0b12de46fc`,
  four:
  a rename hides the old code,
  `tests.rs` taken for code,
  a deleted test gives an impossible task,
  paths with an apostrophe or a backslash;
  sixth run);
  the review brief writer for tests alone (`58c53b167b`,
  three:
  a missing reviews folder ends the batch,
  a change name with a slash,
  a truncated record;
  tenth run);
  the owed-push control (`ec33aef65b`,
  one,
  in test support:
  `remove` deletes a fixture while a landing-note writer still runs,
  since that thread is not in the count it waits for;
  second run);
  a tool command that says nothing (`79ef7325d6`,
  11 of 11 files,
  three:
  an accepted recovery prompt taken for a finished turn;
  the recovery message leaves out a command the same abort ended;
  a later notice threshold blocks an earlier ending threshold;
  fourth run);
  the lock-holders folder (`b0ea691cc1`,
  18 of 18 files,
  four,
  the first also through the built executable:
  a `HEAD` of `ref: \0` that real Git rejects passes the repository proof and a lock file there is unlinked;
  the pre-exec writer appends through a linked record folder;
  a stale record snapshot is unlinked after a live child appended to it;
  a linked lock root counts as a complete walk;
  eighth run,
  eighth in the queue).
- **The gate-script unit test's fixture Git** (`cc7f52e8d7`):
  two reproduced at one line,
  the caller's `GIT_DIR` and dates reaching the fixture,
  so that a fixture commit lands in the caller's repository.
  Author's second run queued at 20:49:05.
- **Two authors ended at about 21:27 and 21:30,
  reviews queued at 21:31:44:**
  the commit that does not wait behind the service's writes,
  fourth run,
  at `6d67fbc5fb` (16 code files;
  per its report the runtime guard now follows calls and found this branch's own path first,
  then 35 files of `service/` and `landing/` whose tasks still reach a blocking function,
  listed so that the list can only shrink;
  a regression of its own found and fixed,
  6,135 ms back to 103 ms;
  cost ratio 0.96);
  the one settle wait of the binary controls,
  from the two branches that each repaired it,
  at `7b8eb40e99` (one code file that is not a test).
- **The specification's statement of how the automatic removal reads processes** ended at 21:34 at `323260fa9c` (one insertion in `SPEC.md`,
  comments in two source files,
  no message changed).
  Review queued at 21:39:47.
  Its report notices,
  by reading and without a run,
  three things in `worktree/worktree_process_inside.rs` on `main`:
  a process table that cannot be listed answers "nothing works there",
  so the removal goes on with no proof;
  paths are compared as text,
  so a worktree reached through a link or a bind mount reads as elsewhere;
  a file mapped and then closed is not seen.
  The first is outside the gap the owner accepted.
  A fresh run is queued at 21:39:47 (fourteenth in the queue) to produce each,
  fix the first,
  and argue from the records whether the other two are defects or limits.
- **Landed removal** (`09fd2138d7`,
  whole range,
  22 of 22 files,
  against a binary built from that commit):
  one thing reproduced,
  and it loses a commit.
  A reflog lock file (`.git/logs/HEAD.lock`,
  as a killed Git can leave one) is read as a surviving reflog,
  so the removal of a detached worktree that alone names a commit is allowed;
  after `git gc --prune=now` the commit object is gone (`worktree/worktree_removal_keeps_git_work.rs`,
  lines 682 to 698 and 904 to 925).
  That file is absent from `main` (`git show main:<path>` answers that the path does not exist),
  so this is on the unmerged branch only.
  Author's eighteenth run queued at 21:45:59,
  tenth in the queue:
  a generated control over every file under `logs` and `refs` that is not a name,
  and the same question put to its other proofs.
- **The launcher that ends when its run has ended** (`35d724bdbe`,
  whole range):
  six things,
  each reproduced.
  Concurrent queue writes discard an entry;
  a concurrent settler deletes the only recovery record of a start in progress;
  an entry name escapes the runs folder and overwrites a file;
  the timeout's forced kill is lost when the caller exits;
  a launcher is left out of the going set while its wake path still resumes that run;
  a finished batch entry keeps its place and stalls the queue.
  The first belongs to the queue-as-a-folder branch by the owner's answer,
  so the author keeps its control and builds no second answer;
  the other five are its own.
  Fourth run queued at 21:53:05,
  seventeenth in the queue.
- **Landing never waits** (`c9bde6d446`,
  whole range,
  49 of 49 files):
  four things.
  Reproduced:
  a reused process number makes a second relink replace and then lose a launcher record that was kept after a kill (`repair/package_repair_toolchain.rs` lines 424 to 439,
  529 to 540);
  an end of the connection before the service reads a wake is answered as a hand-over that succeeded,
  so a landed commit can stay unpushed (`service/service_client.rs` lines 570 to 599).
  By reading:
  the removal of a journal's stage falls back to a plain `remove_dir_all` with no bound.
  Trigger by reading,
  state reproduced:
  a failed staging marker makes every prewarm attempt refuse the moved-aside state.
  Author's eighth run queued at 22:11:00,
  fourth in the queue,
  and asked whether `main` has each.
  Passes 29 and 34 keep waiting.
  Read in `main`'s own files at 22:14 (reading,
  no run on `main`):
  the first three are there in the same shape.
  `repair/package_repair_toolchain.rs` line 425 has the counter as a `static` that starts at zero in each process,
  line 436 the name `<record>.removing-<pid>-<token>`,
  line 438 a plain `rename`,
  and line 538 the test that a process of that number exists,
  with no birth;
  `service/service_client.rs` lines 564 to 581 reject `Wrote::Ended` alone and answer `Ok(())` when `read_message` gives nothing;
  `worktree_copying/worktree_copy_journal_removal.rs` line 445 falls back to `std::fs::remove_dir_all(path)`.
  The fourth is in code only the branch has (`note_that_a_filling_made` and `a_filling_made_this` do not occur in `main`'s `package_repair_prewarm_job.rs`).
- **The service logs of a control under a limit**,
  fresh run ended at 22:09 at `b0f446fe7b` (four files,
  test support).
  Review queued at 22:11:00.
- **Checkout migration** (`28254ad188`,
  whole range,
  15 of 15 files):
  three things reproduced,
  two of which lose a person's bytes.
  A write to the source after its last check publishes the old bytes,
  with nothing recorded as left out;
  a parked destination file rewritten to the same size and timestamp is removed as superseded;
  a later pass that is interrupted cuts the earlier passes' uncarried entries out of the durable record.
  The names the findings turn on (`unchanged_since`,
  `source_path_still_names`,
  `self.recorded`) occur nowhere under `main`'s `subvolume/` folder (searched,
  no hit),
  so by name this code came with the branch;
  whether `main` does the same under other names is what the author is asked to show.
  Fourth run queued at 22:15:10,
  twelfth in the queue.
- **Two authors ended,
  reviews queued at 22:14:35:**
  copy owner and transaction owner spelled another way (`b029539d9b`,
  seven code files);
  the branch that keeps a Pi run out of the main checkout,
  sixth run (`b3c4479719`,
  sixteen code files;
  sixth in the queue,
  since until it is in `main` every run can write there).
- **Two more fresh runs from the owner's answers,
  queued at 22:16:31:**
  the fixer writing the quote's marker on a line it breaks inside a blockquote
  (the linter's README,
  lines 148 to 152,
  says the opposite today;
  the run leaves the flags to the run that makes `--fix` follow oxlint);
  and cargo-shadow's test task ending with a status of its own when it left tests out (`package/cargo-shadow/cli/mise.toml`,
  the task at line 22,
  ends with 0 today in both cases).
- **Two driver decisions of the owner carried to their authors:**
  "Do not count the commit service" went as a note into the inbox of the going scan-for-work author at 22:17:08;
  the thin review started once more on another model ("the other of the pair;
  Sonnet while Qwen is dry") was appended at 22:17:29 to the brief of the review-briefs author,
  which still waits in the queue.
  The third (a stray worktree removed after a bound) is in the note kept for the two-starts author.
- **The list of questions kept for the owner is cut to what is open (22:36):**
  of its 31 entries,
  28 went whole and three were cut to their open parts,
  each against an answer quoted in "Owner decisions in force" (twenty of those answers were checked to stand outside the list before the edit).
  What was taken out and why,
  entry by entry:
  `~/temp/agent/handover-questions-kept-list-pruned-2026-11-15/keep/proposed-list-and-what-was-taken-out.md` (a Claude agent's reading,
  a second pass and no independent review).
- **Killed-Git lock** (`8c97544dfa`,
  15 of 15 files):
  the five things of the review before are not raised again;
  one new thing,
  reproduced with the production binder:
  `Binder::finish` waits 250 ms for a late binder and returns with no record,
  so a command that follows on a volume with equal births refuses to clear the lock,
  and a wrapper killed after the wait never writes it.
  `lock_watch.rs` is not in `main`.
  Seventh run queued at 22:30:50,
  thirteenth in the queue.
- **The automatic push of a branch never pushed** (fresh run,
  `c11272e4b6`):
  no path departs from `SPEC.md` lines 9204 and 9205,
  and no product code was changed.
  What pass 53 saw were two `git merge` commands;
  the trigger declines a merge on a branch with no upstream and says nothing,
  and its record file holds both declines.
  Six controls,
  four of which fail with the no-upstream arm taken out.
  They are tests alone,
  so their review waits for the brief writer for tests (the package's writer refused the range).
  Its three open points are first in the kept list.
- **Credential masking,
  rehearsed before `main` moves (22:26 to 22:36):**
  in a detached worktree at `main` (`.claude/worktrees/rehearsal-of-the-masking-merge-2026-11-15`,
  commit `695429964b`,
  never pushed) the merge of `2f303f1bc9` is clean;
  the starter's own `mise exec -- pnpm install --offline --frozen-lockfile` makes the two links the driver package lacks (`env-local-json-core`,
  `ownership-marker-foreign-borrowed`) and changes no tracked file;
  the build passes,
  the type check passes once the package is built (before a build it fails on the stale `dist`,
  as it does in `main`),
  and the unit tests print 205 `[PASS]` and no `[FAIL]`,
  the masking suites among them.
  A run whose Pi does not report the masking armed ends with `masking-not-armed` and is given no prompt (`take-the-first-prompt.ts`,
  lines 331 to 345 of the tip),
  so a merge without the links would end every start on the machine.
  In this session's own process,
  the driver's reader read 38 values (35 from the store,
  which declares 35 names;
  the rest from Pi's two files,
  `.bashrc`,
  the age identity and the environment),
  and each of the 38,
  put through the driver's masking inside a sentence,
  came out as its marker;
  a made-up string was left as it was.
  Names and counts alone were printed (`~/temp/agent/rehearsal-of-the-masking-merge-2026-11-15/keep/`).
  The filling unit was restarted at level 19 (22:34:03) so that a canary run started from the rehearsal tree keeps the machine at its cap of 20.
- **Credential masking is in `main` (merge `5470c30f3f`,
  2026-11-15T22:41:02-05:00),
  and every Pi run started since has it armed.**
  Before `main` moved,
  a canary run started from the rehearsal tree's own starter (unit `pi-canary-of-the-masking-merge-run-from-the-rehearsal-tree`) read its values
  (35 from the store,
  three and one from Pi's two files,
  one from `.bashrc`,
  the age identity,
  one from the unit's environment;
  none unread),
  had the masking's command registered in its Pi,
  was given its prompt,
  made three tool calls and ended idle with exit 0.
  The three links `main`'s driver package then lacked (`env-local-json-core`,
  `ownership-marker-foreign-borrowed`,
  Pi's own package) were made by hand before the merge,
  as the install makes them,
  so that no start could fail between the merge and the install;
  the merge and `mise exec -- pnpm install --offline --frozen-lockfile` ran in one call,
  and `git diff` between the rehearsed commit and `main` is empty for the driver and the lock.
  A second canary through `main`'s own batch starter armed the same counts and ended idle with exit 0.
  What this does not show:
  a real value in a real run's tool result (the canaries printed none,
  by the ban);
  that rests on the in-process check of all 38 values and on the review's 143 checks with made-up values.
  What it does not cover:
  runs started before the merge go on unmasked until they end (17 units were going;
  the latest wall clock among them allows 2026-11-16T14:38:25-05:00);
  Claude Code sessions,
  this one among them,
  are not Pi runs and are not masked;
  `mcp-auth.json` is not among the driver's sources.
  Noticed by reading and given to the author:
  `free-form-arguments-of-pi.ts` imports Pi's package at run time while `package.json` lists it under `devDependencies`.
  The author's sixth run (three fixes,
  three stated limits) was queued at 22:45:21,
  third in the queue.
  The names for the rotation,
  38,
  names only:
  `~/temp/agent/secret-environment-values-shown-to-model-providers-by-pi-runs-2026-11-14/keep/`.
- **Four more runs read (22:37 to 22:39):**
  reviews queued at three new tips:
  the discarding guard after its fourth run (`9b4ab2ed6b`,
  with the decisions on record appended to its brief),
  the renamed subvolume handed over (`855f96cc71`),
  the held-push holder (`86d00f412d`).
  Add-never-skips (`85a9f8523f`,
  14 of 14 files):
  four reproduced,
  each a check on a name followed by an act on that name:
  Cargo given a `/proc/self/fd` path that names Cargo's own process;
  the mirror fallback cleaning a replacement before finding its claim gone;
  a directory swapped after its claim is read and removed whole;
  a marker swapped after its identity check and unlinked.
  Thirteenth run queued at 22:38:55 with a suggestion of this session's,
  labelled as such:
  one object checked and acted on (a held descriptor),
  and a source guard for these files.
- **After the masking merge (22:45 to 22:49):**
  the rehearsal worktree is removed and the two canaries' branches,
  which held no commit of their own,
  are deleted;
  the filling unit is back at level 20 (`fill-free-places-and-put-ended-reviews-back-at-level-20-20261115T224712`,
  eight hours from 22:47:12);
  no launcher outlived a run and no going run was silent for twenty minutes.
- **The push of a branch that is not checked out** (`986a82bbab`,
  23 of 23 files):
  four reproduced with the built executable.
  A repair takes bytes equal to a recorded tip for proof that the move wrote a checkout,
  and writes a person's staged edit away in a worktree the move never touched;
  with the branch attached in two worktrees only the first found is advanced or recorded,
  so the other's next commit can record the old tree over the published merge;
  a takeover claim is written as `repair-claim` and read by a reader that takes only `repair-owner`,
  so a crash after it blocks every later repair;
  the startup sweep builds its Git from the overlay alone,
  with no `HOME`,
  so a branch-move record makes every ordinary command end with status 2.
  `main` holds one of the files named (`auto_push_reconcile_branch_advance.rs`);
  the author is asked to show per finding whether `main` has it.
  Twelfth run queued at 22:48:47.
- **The review brief's template** (author's sixth run,
  `cc2e91e8d8`):
  review queued at 22:48:55 (23 code files).
  Its two open points are adopted as built,
  open to veto:
  a plain line after a sentence saying the review stopped counts by the grammar;
  a header inside a code fence is refused.
  Whether that refusal names the fence in its words is left with the author's next change,
  since a diagnostic names its cause.
- **Commit does not wait behind the service's writes** (`6d67fbc5fb`,
  16 of 16 files):
  three reproduced by probes against the library,
  each with a positive control.
  A service whose registration was refused goes on with a board of its own,
  a second service sees itself alone and confirms a withdrawal the first then lands (the probe showed the confirmation and the request still held;
  the step into the landing is by reading);
  the check behind a withdrawal reads holder files on the one landing thread with no bound (a FIFO with no writer held it for good);
  the registration's `sync_all` runs before the service accepts clients.
  Fifth run queued at 22:54:45,
  also asked why its own guard listed none of the three.
- **After the masking merge,
  added to each round:**
  `list-the-runs-that-ended-since-a-time-without-their-masking-or-with-a-failed-driver.ts` (none of the three runs that ended between 22:41 and 22:52);
  the masking author,
  whose sixth run is going as a resumed session with the masking armed,
  got a note that a value changed during a run is a limit to state;
  the driver package's built output in the main checkout,
  which dated from 2026-11-13,
  was built again (no start uses it;
  the package's type check does).
- **Integration pass 56 is in `main` (`b04d915684`,
  2026-11-15T22:56:49-05:00).**
  Its report (`~/temp/agent/integration-pass-56-scratch/keep/report.md`) answers fit at `ae69ee6996`:
  seven branches at the commits its brief named,
  no conflict;
  the library suite 7,940 of 7,940;
  the binary suite 1,230 of 1,232,
  the two being the lock-holders controls on the gate's list,
  which fail alone too;
  the door against the built program,
  a commit in 294 ms and a `git add` beside it in 18 ms with the service's standard error a full pipe nobody reads.
  Before the merge `git log ae69ee6996..main -- package/git-policy/ toolchain.lock.json Cargo.lock` printed nothing.
  Release `0.6.1-alpha.44` was dispatched through the repository's task (run 43801129426);
  install,
  sample commit and gate follow when it is published.
- **Queued on the strength of pass 56 (22:57 to 22:59):**
  integration pass 57,
  the fix for the commit with the empty tree alone,
  at `3882e11ddf` and not at its author's later tip,
  first in the queue,
  with a control that ordinary and abbreviated commits still end with status 0;
  the stopped-push author's fifth run (merge `main`,
  show its review's case with the door in,
  and say per caller which side of "Only where another command can be held" it is on);
  a fresh run that makes the binary controls remove the `rn-*` and `rt-*` folders they make.
  The private fixture root is queued after that run ends,
  since both change the controls' support files.
- **Two more reviews (22:54,
  22:55):**
  the resumed wake's folder (`34514a502f`,
  8 of 8 files),
  three reproduced in the driver's summary writer and start guards:
  two writers share one temporary inode and the failed one's bytes are published;
  a temporary name left by a kill lets a later writer truncate a published summary;
  a folder of an attempt killed before its summary is taken again and its standard error truncated.
  By reading,
  `main`'s writer uses one fixed temporary name and `main`'s keeper opens with `w` on a first start,
  so all three shapes may stand in `main`;
  the author is asked to show it.
  Second run queued at 23:01:02.
  The settle wait of the binary controls (`7b8eb40e99`,
  test support and tests alone):
  two reproduced,
  a record that moves between folders behind two empty readings,
  and the earlier name of the data folder never listed when both exist.
  Second run queued at 23:01:02;
  the branch goes into a pass of test support once pass 57 is in,
  at whichever tip a review has read.
- **`0.6.1-alpha.44` is published and installed (23:05:15,
  lock commit `0f07c4f0ee`).**
  The publish run was 43801228548;
  the sample commit took 4,401 ms (one sample;
  `0.6.1-alpha.43`'s took 1,674 ms,
  and no spread was measured for either,
  so the difference says nothing by itself).
  The fuzz sidecar's type check on `main` ended with status 0.
  The container gate runs on `0f07c4f0ee` (unit `gpc-gate-wrapper-next-alpha-on-0f07c4f0ee-20261115T230531-0500`).
- **The abbreviated options are measured,
  and this session's reading was right.**
  The drawn-shadow-tree author's tenth run (`b92347ebd3`) ran both wrappers:
  `git commit --amen -- a.txt` and `git commit --no-only --amen` end with status 0 on `main` and are refused at `3882e11ddf` ("the commit Git built is not the one this command asked for"),
  the branch unmoved and the edit kept;
  the same for abbreviated `--fixup`.
  That is the case the owner settled with "Merge anyway;
  the fix follows",
  so pass 57,
  which is going at `3882e11ddf`,
  got a note saying so.
  The author's fix reads the form with the crate's own port of Git's option table;
  its review is queued (23 code files),
  fourth in the queue.
- **Four runs read (22:59 to 23:02):**
  the branch that keeps a Pi run out of the main checkout (`b3c4479719`,
  16 of 16 files):
  a scope cannot be started from inside the generated unit ("Argument list too long",
  reproduced,
  cause not isolated),
  which would stop a run from running almost anything;
  a run that is read-only in the main checkout can still move `main` with `update-ref`;
  a manager probe that fails once lets the install run unconfined;
  three `realpath` calls with no bound;
  a path with a newline refused.
  Seventh run queued at 23:06:57,
  fifth in the queue,
  the scope first.
  That review also measured the scratch root against its brief:
  `du` of `~/temp/agent` gave 385,064,849,408 bytes (about 359 GiB).
  Copy owner and transaction owner (`b029539d9b`,
  7 of 7 files):
  a tag in capitals keeps a lock from a boot that has ended;
  a stale record with a birth spelled another way is alive,
  silently,
  for as long as another process holds its number;
  the current namespace's number with a leading zero is refused as foreign after two minutes.
  Second run queued at 23:06:57;
  what becomes of a record whose holder can be shown neither alive nor gone is not decided,
  and the author is asked to build the state and its words and to put the rest as a question.
  Issue 6293 (`149568cbe6`):
  its five by-reading findings each produced by a control and answered,
  per its report;
  a narrow review of that delta is queued.
  It still waits for the no-manager branch.
- **The gate on `0.6.1-alpha.44` failed 6 of 9,173** (`0f07c4f0ee`,
  ended about 23:17;
  the gate on `0.6.1-alpha.43` failed 3 of 9,148).
  The standing three are still there (`owed_push`,
  `repository_naming_commit`,
  `service_no_manager`).
  Three are new to every kept list:
  two of `service_stop_ends_its_gits` (the service prints "stopped:
  2 pieces of work were still unfinished after 24 seconds,
  so the service ends now" and then does not end until the test's alarm,
  signal 14 where 15 is expected)
  and `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes` (the merge hands the removal to the service and returns;
  the control looks for the worktree to be gone at once).
  Pass 56 ran the same suite once on this machine outside the container and all three passed there.
  The failing lines are kept in `~/temp/agent/gate/keep/panics-of-the-failing-tests-of-the-gate-on-0f07c4f0ee-2026-11-15T230531.txt`.
  Two fresh runs,
  one per cause,
  started at 23:30:
  each measures both releases' builds in the gate's container first.
  Not established:
  that pass 56's writer thread for diagnostic lines is the cause of the first pair;
  it is the one change to released code in the range and is named to the run as a place to look,
  no more.
  The no-manager author's thirteenth run reports a like sight on its own branch after merging `main`:
  a service stopped by a signal "writes nothing" where `main` writes its exit line.
- **Six more runs read (23:14 to 23:30):**
  service logs of a control under a limit (`b0f446fe7b`):
  the memory-limit control now counts a commit that landed while its command failed as working (by reading),
  which loosens a control,
  so the branch goes into no pass;
  one invalid byte empties the log (reproduced).
  Second run queued.
  Review brief says what the change is (`cc2e91e8d8`,
  23 of 23 files):
  a statement quoted in a list item's fence is taken for the review's own;
  a record that is a named pipe makes the save wait for ever;
  an unreadable record ends the save for every review.
  Seventh run queued.
  The no-manager branch's thirteenth run (`6252178bd3`):
  the five claims answered;
  four controls still fail (two of its fixture's,
  two new after its merge of `main`).
  Fourteenth run queued,
  sixth in the queue.
  Cargo-shadow's recycled namespace number (`e6e6c21726`),
  cargo-shadow's two tests (`ae2b9de5ea`) and the gate-script unit test (`a2ab26a324`):
  each reports its answer;
  the first two change tests alone by the package's reading and wait for the brief writer for tests,
  the third has its review queued for Sonnet.
- **The last three reviews on Kimi ended (23:36 to 23:40) and their authors are queued again:**
  held-push holder (`86d00f412d`,
  3 of 3 files,
  three reproduced:
  a padded birth tag reads a live holder as gone and gives its item to a second claimant;
  another spelling of the boot hides the proof that the holder is dead;
  a birth of whitespace strands a dead service holder),
  third run;
  the renamed subvolume handed over (`855f96cc71`,
  three reproduced and one by reading:
  the budget of attempts is passed by callers at once and gone round by two requeues),
  fifth run;
  the discarding guard (`9b4ab2ed6b`;
  the five findings before it no longer happen;
  three new,
  each through the built executable:
  `checkout-index --prefix` without a trailing slash checked at the wrong destination,
  a revision that is not UTF-8 read lossily,
  a hidden change of the executable bit alone reset),
  fifth run.
  No review is on Kimi any more.
  The queue as a folder (`3ddf381a25`):
  its second run says itself that it is not done (its walk still leaves an entry with no home in one round,
  lint and unit tests fail,
  three test files deleted,
  no measurements);
  third run queued.
- **The first start through the closed pool table works:**
  the main-checkout author's seventh run started at 23:38:12,
  twenty-six seconds after the merge,
  and was at its seventh turn at 23:45.
  This session's round check called it gone for a minute:
  it looked for a unit named `pi-pi-run-…`,
  and a run whose own name starts with `pi-` keeps that name for its unit.
  The check is corrected.
  The scratch starter builds the same doubled name when it asks whether an entry's run is already going,
  so for such a name it would not see a going run;
  noted,
  not yet changed,
  since an entry of a going run is not in the queue.
- **The first review by Claude Sonnet is read and accepted as a review (23:38 to 23:46,
  about seven and a half minutes).**
  The SPEC's removal rule at `323260fa9c`:
  it states its range,
  read 2 of 2 listed files,
  built nothing and shows why (every changed Rust line is a comment,
  by a script),
  ran three scripts,
  and its transcript names `claude-sonnet-5-5` for 93 answers.
  It is an independent review:
  the author is a Pi run on another vendor's model.
  What it found:
  the module's doc says the notice states the accepted gap and the notice does not;
  the sentence the owner's decision withdrew is still stated flat in a second file,
  four test names or messages,
  the README and two more comments;
  and one thing in the code's behaviour,
  reproduced on the arithmetic alone (65 of 300 rounds):
  the age comparison reads a process that starts within about ten milliseconds after the folder is made as older than it,
  so the "Accept the gap" rule can reach a process that is younger than the worktree.
  By reading:
  the Git-directory exemption does nothing for a linked worktree,
  since both call sites pass a folder outside it.
  The words go back to the SPEC's author (second run queued).
  The two things in the code are **not yet with any run**:
  they are in `worktree_process_inside.rs`,
  where the fresh run on an unreadable process table works,
  and two runs never edit one file at once;
  a fresh run for them is queued when that one has ended.
  The review's worktree is removed.
  The second Sonnet review (two starts of one run name,
  `16166773fb`,
  24 files) started at about 23:48;
  the third (issue 6293's five answers) is being prepared.
  The filling level is 17,
  leaving three places.
- **Done on the owner's ticked answers:**
  the install folder of 0.5.34 (`~/.local/share/monochromatic-dev/toolchain/cargo/monochromatic-git-policy-cli/`,
  two programs of the old name,
  18 MiB,
  no process inside) is deleted with the link that pointed at it;
  three old-name launcher files of the global store that led into it are moved to the scratch folder that holds the checkout's;
  no unit of the old name `cli-git@` exists in the user manager any more (all 68 wrapper units carry the new name),
  so there was none to remove.
- **Queue of runs as a folder:**
  the author of `7f8d9e5abb` is queued with the decision,
  and the review of the lock version is taken out of the queue (kept in `keep/entry-taken-out-2026-11-15T2046-review-of-the-queue-claims-lock-version.json`).
- A fresh,
  documents-only run is queued to bring the wrapper's `SPEC.md` in line with the decisions of the evening.

##### The masking's fifth run ends and its review on the narrow line is queued first; a claim made to the owner about the wg branch is withdrawn (2026-11-15T20:43:37-05:00)

Not final and not approved;
written by the coordinating session.
Reviews are by Kimi K3.1 Pro while the Qwen quota is dry.

- **A wrong statement of this session to the owner,
  withdrawn.**
  The question on the wg lifecycle branch (`cd83212379`) said the branch "carries fixes for a hook that stalls `up` or `down` for ten minutes and for a concurrent `up` destroying another tunnel".
  That came from branch names read by a preparing agent and was not checked.
  The newest review of that very tip (round 274,
  2026-11-12,
  `~/temp/agent/reviews/wg-lifecycle-branch-made-fit-to-merge/review.md`) reproduced six defects on it,
  among them exactly those two:
  a second `up` of one interface fails and its rollback deletes the first tunnel's link,
  rules and kill switch,
  after which traffic leaves outside the tunnel (F2);
  two `up` commands of two interfaces share one policy table (F3);
  the watcher's readiness bound fails a healthy start under load (F6);
  a hook that backgrounds a child holds the lifecycle for ten minutes (F4);
  the operation lock has no deadline (F5);
  a signal during the last `up` step is ignored (F7).
  No later commit answers them:
  `cd83212379` (2026-11-11T23:10:20-05:00) is the newest wg branch.
  The question also called the five never-run tasks ones that "take the live tunnel down and up";
  that is said of the deploy steps in the landing report,
  and the five tasks are tests that their task descriptions place in disposable namespaces:
  `cli-quicker:test:integration:bypass`,
  `:block`,
  `:route`,
  and `cli-quicker-exempt:test:functional` and `:test:functional:protocols`.
  The owner answered "You run them now.
  sudo passwordless."
  on those statements.
  What is done on that answer:
  the five tests are run once a reading of their sources shows they stay inside their namespaces (an agent is reading them,
  nothing is run yet);
  the merge is held,
  and the correction is put to the owner.
- **Credential masking**,
  fifth run ended 20:35:41 at `2f303f1bc9`.
  Per its report:
  both points of the narrow line shown by controls
  (every declared value printed as it is gets masked,
  in five arrangements of store and environment;
  the caller's session is refused by name and only one module can hand out a file to rewrite);
  the rename window stated as a limit that no other run's file can lose content by;
  the continued `export` line kept and reported as beyond the line;
  limits in one section of the package's troubleshooting doc.
  Review queued second in the queue at 20:42:46 (36 files),
  hand-written to the line:
  the plain case and no damage are answered by building and running,
  anything else is listed as a limit and does not hold the merge.
  When that review shows both points:
  merge,
  canary start,
  names-only scan,
  then the list of names to the owner for the rotation.
- **Killed-Git lock**,
  sixth run ended at `8c97544dfa`:
  the withdrawn sentence is gone and the record's answer is back (a lock with no PID file is left and reported,
  with the command that clears it);
  the walk has both arms and four live foreign writers beside every row;
  per its report `main` has none of the five.
  Review queued (15 code files).
- **Add never skips the Cargo repair**,
  twelfth run ended at `85a9f8523f`:
  one generated control over every seam,
  and every directory a filling may remove carries a claim file made with it.
  Its report repeats,
  by reading,
  that `main` has the shapes of findings one to four.
  Review queued (14 code files).
- **Push of a branch that is not checked out**,
  eleventh run ended at `986a82bbab`:
  the ninth review's four findings answered.
  The state it leaves for the project is unchanged:
  a path at the old tip whose write another program's index lock refuses for the whole wait ends in the command being stopped.
  Review queued (23 files),
  told that this choice is open and not a finding.
- **Work record the service settles** (`7e4d5fa34f`,
  whole range,
  5 of 5 files,
  eleven new tests run):
  two things reproduced,
  both in what a message says:
  a last recovery is reported as work that will run again;
  a directory that could not be read is reported as a record somebody removed.
  Author's second run queued at 20:43:31,
  thirteenth in the queue.

##### Three reviews end with findings and their authors are queued again; the owner's mpm-shadow and cargo-shadow answers are in three waiting briefs (2026-11-15T20:20:57-05:00)

Not final and not approved;
written by the coordinating session.
Reviews are by Kimi K3.1 Pro while the Qwen quota is dry.

- **Issue 6293** (`12a18711db`,
  narrow review of five fix commits,
  the merge's hand-made part and two commits after;
  29 of 29 files).
  The review built the package,
  ran eleven named modules and took each of the five fixes out to see its control fail;
  all held.
  It lists five things,
  each by reading and none reproduced:
  a service a manager started can be ended between the check that it is preparing and the act (`service_server_start_by_the_wrapper.rs` lines 227 to 234);
  the base start can answer `DidNotGreet` after a claim (lines 241 to 253);
  the note is removed before the after-commit writer has ended on the path where the worktree is gone (`service_main.rs` lines 401 to 405);
  `*.writing` names are left by a kill or a failed write;
  `same_place` calls `std::fs::canonicalize` twice with no bound (`service_session_of_the_runtime_directory.rs` lines 133 to 141).
  Author's eighth run queued at 20:20:53,
  fourteenth in the queue:
  a control that produces each first,
  or the lines that rule it out;
  whether `main` has each.
  The adopted order stands:
  the no-manager branch settles first,
  and this branch merges its tip only then.
- **Scan for work a run left running** (`3fd0963ae7`,
  whole range,
  12 of 12 files):
  three things,
  two reproduced with the real watch loop and the real record writer.
  A send that resolves with `{ ending: "silence" }` lets an accepted wake end as `idle`;
  a record with no birth makes running work vanish from the scan;
  a process number reused before the feed line is written binds the old answer to the new process.
  Author's third run queued at 20:19:58,
  twelfth in the queue.
  Its brief also carries the owner's answer to the question its own report left open
  ("A shorter limit,
  then end as failed"):
  a run kept by a scan that cannot be read ends as failed after a stated,
  measured span,
  with its worktree kept.
- **Renamed subvolume handed over** (`2e6fe78702`,
  whole range,
  9 of 9 files):
  one thing,
  reproduced on a real disposable Btrfs fixture.
  An attempt file is written before the delete is queued,
  so a kill between the two,
  once per remaining attempt,
  spends the whole budget;
  the next command then queues nothing and reports attempts no service made.
  The review found no data loss and no commit made twice.
  Author's fourth run queued at 20:19:58,
  tenth in the queue;
  it also says whether `main` has this.
- The owner's mpm-shadow and cargo-shadow answers of the evening were appended at 20:12 to the briefs of three authors still waiting in the queue
  (mpm-shadow removal of old versions,
  mpm-shadow install that removes no version,
  cargo-shadow removal of old toolchain folders);
  the appended texts are kept in `~/temp/agent/notes-to-send/` under names starting `decisions-of-2026-11-15-for-`.
  Six decisions from those answers are in no run yet,
  each a task of its own:
  the launcher refusing an unfinished version with words;
  a held good copy put back when its install is proven dead;
  a control group where available with a named exception list;
  cargo-shadow's own non-zero status when it skipped tests;
  images of containers exited for 24 hours removed;
  old-style build folders retired after seven idle days.
- Round checks at 20:11:35:
  20 Pi units going,
  none silent for twenty minutes,
  no launcher outlived a run,
  no process inside an ended run's worktree,
  six changed files in the main checkout.
- A script kept for the next rounds:
  `~/temp/agent/runs-of-2026-11-12-ended-by-the-full-drive/queue-an-author-resume-after-checking-its-session-its-last-run-and-its-prompt.ts`.
- The agent preparing the last older questions for the owner has not reported.

##### Pass 56 is queued with the door for diagnostics; sixteen ended runs are read and routed; the firewall and three small removals are done (2026-11-15T20:04:22-05:00)

Not final and not approved:
what reviews and authors report,
how the coordinating session weighed them,
and what it did on the owner's answers of the evening.

**Integration pass 56 is queued first (20:02:01).**
Brief:
`~/temp/agent/pi-runs/integration-pass-56-with-the-door-for-diagnostics-and-six-branches-of-tests-and-comments-prompt.md`.
Seven branches at these tips:

- `093e5d4aab`,
  the door for diagnostics,
  the one that changes code the wrapper is built from.
  Its review (6 of 6 files,
  reproduced) found a command's own direct write to standard error still waiting for its reader;
  the owner's answer of the evening ("Only where another command can be held") makes that the intended behaviour for a one-shot command.
  So the release that follows this pass is `0.6.1-alpha.44`.
- `b193af3bdf`,
  the shared wait's fix:
  its review reproduced a false timeout when a command killed itself before a delayed wait.
  Test support.
- `aee5c756a2`,
  `e031918c33`,
  `12942c99dd`:
  as recorded at 19:08:31.
- `b8ad219841`,
  the wrapper under the gate container's Git:
  its review reproduced one query taking the seam another armed and holding it.
  Under `#[cfg(test)]`.
- `ac8e10f27a`,
  the long-runtime-directory controls:
  one finding by reading,
  a stale cleanup entry removing a folder another run made at the same name.
  Test support.

The six others go in by the owner's "Yes,
tests too";
the brief tells the pass to leave out any of them whose merge changes a file the wrapper is built from.
Each open finding in tests still needs an owner;
none has a run yet.

**Back with their authors,
runs queued:**

- The landing that never waits,
  `da9c767270`:
  its review (48 of 48 files,
  the wrapper built,
  six controls run) reproduced four:
  a staging name that only looks right lets a prewarm record delete an unrelated directory;
  a failure to list descendants is taken for an empty process tree;
  a cancelled queued slow job keeps the slow place;
  the look for a landed record has no bound (4,096 records,
  deadline 1 ms,
  took 120 ms).
  Seventh run queued fifth (20:03:50).
  Passes 29 and 34 keep waiting on it.
- The held push's holder,
  `bc5f76067f`:
  two reproduced,
  pulling opposite ways:
  a birth of blank space makes a live owner gone;
  a birth in another spelling makes a gone owner immortal.
  Second run queued eighth (20:03:50),
  with a table of cases as its control and the `SPEC.md` sentence the owner said to correct.

**Reviews queued for authors' new tips** (positions as the script printed them,
counted from zero):
the lock-holders folder `b0ea691cc1` (3),
the landed removal `09fd2138d7` (3,
before the former was put in),
the checkout migration `28254ad188` (8),
the owed-push control `ec33aef65b` (9),
the resumed wake's folder `34514a502f` (12),
the queue's claims `7f8d9e5abb` (14),
the driver's suites under load `34f33041af` (16).

**Read and not yet routed:**
cargo-shadow's two tests `f0c4ca0150` (two findings,
both in test files:
a helper that waits on an inherited pipe past its deadline,
reproduced;
a regression its control can miss);
the review of the branch that keeps a Pi run out of the main checkout (`0aaf6a11d7`),
not yet opened.

**Done on the owner's answers of the evening:**

- The firewall,
  per program.
  Two rule files written as root,
  modelled on the owner's codex rule,
  each pattern ending in named programs:
  `000-allow-monochromatic-built-tools.json` (`mpm-shadow`,
  `cargo-shadow`,
  `file-enforcer`,
  `monochromatic-browserslist` at `package/<their folder>/target/(debug|release)/<name>` in the checkout or a worktree,
  and the `mpm-shadow` and `cargo-shadow` launchers in `.cache/toolchain-bin` and `.cache/toolchain-launchers`,
  for the checkout's three paths) and `000-allow-tool-managers-in-agent-throwaway-homes.json` (`pnpm`,
  `uv`,
  `cargo-binstall` under `installs/<name>/…`,
  and `rustup`,
  `cargo`,
  `cargo-binstall`,
  `go` under `bin/`,
  below the three agent scratch roots).
  Thirty-eight per-program rules they replace (29 allow,
  9 reject) were moved to `/etc/opensnitchd/rules.removed-2026-11-15/`.
  The daemon's log shows the ruleset reloaded for both files at 19:59:19.
  What was written and moved:
  `~/temp/agent/firewall-per-program-allow-rules-written-2026-11-15/keep/what-was-written-and-moved.txt`.
  Not written:
  a pattern for the build volume,
  because no built program was found there to take its shape from;
  and nothing for `pnpr`,
  which no package of that name builds.
  The owner's own older rule still allows any name in the launcher folders at the checkout's two old paths;
  it was left as it is.
- The two root-owned folders under `/var/mnt/encrypted/cargo-build/toolchain/nightly-2026-11-11/` were looked at (empty folders and two small files) and removed with `sudo rm`.
  Three more `wg-quicker-*` folders stand beside one of them,
  owned by this account.
- The three files of the old name `cli-git-native` were moved from the main checkout's `.cache` to
  `~/temp/agent/old-name-cli-git-native-launcher-files-moved-out-of-the-main-checkout-cache-2026-11-15/`.
- The fuzz sidecar's type check on `main` with pass 55 in:
  exit 0 (`~/temp/agent/gate/keep/fuzz-sidecar-type-check-on-main-with-pass-55-in-2026-11-15T1959.txt`).
- The string after `PNPR_SECRET=` that no tracked file holds:
  no commit on any ref adds or removes it;
  it stands eighteen times in one Claude Code transcript last written 2026-09-17,
  beside `PNPR_PUBLIC_URL` and `RUST_LOG` on the same lines.
  Compared in memory with the 45 values the repository's environment holds now:
  equal to none.
  So by these three readings it is not the secret in use;
  the store's own `PNPR_SECRET` stays on the rotation list as before.
- Test leftovers at the top of `~/temp/agent`:
  of 3,670 `rn-*-0` and `rt-*-0` folders,
  1,830 older than a day with no process inside were deleted at about 20:05;
  1,840 stay (changed within a day,
  or a process works inside).
  Lists:
  `~/temp/agent/test-leftover-runtime-folders-deleted-2026-11-15/keep/`.
- The masking's author,
  whose fifth run is going,
  got a note at 20:05:49 with the narrow line and what it means for each of the four findings it is answering
  (`~/temp/agent/notes-to-send/note-for-the-masking-author-the-line-at-which-masking-is-finished-2026-11-15T2010.md`;
  the file's name runs five minutes ahead of the clock it was written by).
- Two more authors queued at 20:07:20:
  the branch that keeps a Pi run out of the main checkout (`0aaf6a11d7`,
  sixth run,
  seventh in the queue:
  its review reproduced four:
  the wait for the dependency unit gives up after 30 seconds and Pi starts while the install runs;
  a failed install is printed and ignored;
  a run based at a bare repository cannot commit;
  every successful file read leaves its timer alive) and cargo-shadow's two tests (`f0c4ca0150`,
  second run,
  fifteenth).

**Started from the owner's answers at 20:09:44** (fresh runs queued,
positions counted from zero):
the automatic push of a branch never pushed (10;
`SPEC.md` lines 9204 and 9205 already say "pushed to `origin` with `--set-upstream`",
so the question had been settled by the record and pass 53's sighting is a defect to find);
every build of the wrapper on the lock's dated nightly (12);
`monochromatic-lint --fix` following oxlint's (20);
`hall-monitor` to `package-paused` (22).
The four retired rule codes are in the owner's `forbidden-strings.append.local.txt` as section `local-047`.
Waiting for pass 56 to be in `main`,
because they change the files it carries (`testing/runtime_directory_folders.rs`,
`testing/test_support.rs`):
the tests removing their own `rn-*-0` and `rt-*-0` folders,
and the binary tests' private fixture root.

**Owed from the owner's answers and not started** (each a run or an act of its own;
the four named as started are no longer owed):
the `rn-*-0` and `rt-*-0` folders older than a day deleted and the tests made to clean up;
`monochromatic-lint --fix` following oxlint's;
the IDE's wrap tests moved to the CSS rule;
images of containers exited for 24 hours removed by cargo-shadow's cleanup;
every build on the lock's nightly (gate image and release workflow);
the binary tests' fixture root made private;
the four retired rule codes into the owner's local file;
the mount unit's stop;
the dead old-name units and the 0.5.34 folder;
the tests of `wg-quicker-exempt` that leave root-owned files;
the masking's line ("plain case and no damage") into its author's brief and its next review;
the mpm-shadow,
cargo-shadow and driver answers into their authors' briefs;
the restart of a thin review on another model;
and the remaining questions an agent is preparing.

##### Integration pass 55 is in `main`; seven other runs ended during the owner's questions and are not yet read (2026-11-15T19:47:56-05:00)

Not final and not approved:
what the pass reports and what the coordinating session did.

Pass 55 reported fit at `ec1215f55f` and was merged as `e4a33a35e5` at 19:47:56.
`git log ec1215f55f..main -- package/git-policy/ toolchain.lock.json Cargo.lock` was empty,
and what the merge changed is thirteen files under `src/native/binary/`,
test support and tests alone,
so no release follows.
It carries the shared wait of the binary controls (`e12b36fd81`,
by the owner's "Merge now,
fix after") and the three gate controls (`8182b750e7`).

From its report (`~/temp/agent/integration-pass-55-scratch/keep/`):

- One repair of its own,
  `079ddfc8a5`:
  a control `main` gained after the branch's base asserted the old sentence of the shared wait;
  it now asserts its own intent.
  Test code.
- Whole library suite once:
  7,928 of 7,929 passed;
  the one failure,
  `invocation::started_as_git::tests::a_record_of_a_live_process_above_continues_the_chain_through_relays`,
  passes alone and fails when an unrelated live process happens to have the number it assumes free.
  Nobody owns it yet.
- Binary suite twice:
  four failed each time.
  Two are the `cli-git-lock-holders` folder left (the gate's known two);
  one is the checkout migration control that fails only inside the suite;
  one is the shared wait's own new control `a_command_that_never_ends_is_ended_at_its_bound`,
  the review's first finding reproduced
  (the inner `timeout` won the race at an equal deadline).
  Its fix (`b193af3bdf`) has its review;
  a gate before that fix can be red at it.

Ended between 19:23 and 19:43 and still to be read,
in the order they ended:
the review of the shared wait's fix,
the resumed wake's folder (author),
the landed removal's seventeenth run (author),
the checkout migration's third run (author),
the review of the branch that keeps a Pi run out of the main checkout,
the review of the long-runtime-directory controls.

##### Two fresh runs end: a diagnostic written to a pipe nobody reads held a commit and a `git add` for good on `main`'s code, and the guess in a settlement's line is gone (2026-11-15T19:19:21-05:00)

Not final and not approved:
what two authors report and what the coordinating session queued.

**A write to a pipe its caller does not drain,
tip `093e5d4aab`.**
Report:
`~/temp/agent/wrapper-write-to-a-pipe-its-caller-does-not-drain-2026-11-15/keep/report.md`.
Reproduced by the author with the binary built before its change,
a real commit service whose standard error is a named pipe filled to the kernel's capacity and read by nothing,
three rounds,
each bounded at ten seconds:
`git commit` never returned (three of three),
a `git add` beside it never returned (three of three),
`.git/index.lock` was left,
and the commit had already landed.
The line it stood in was a `[debug]` line of the shadow pool,
printed with `index.lock` present.
With a reader on the same pipe nothing waited.
After the change:
the commit took 353 to 448 ms and the `git add` 16 to 20 ms,
no lock left.

What it built:
every `warn` and `debug` line goes through one door,
a queue of 256 written by one thread;
a caller waits for its own line at most 250 ms and only while the reader still takes lines;
a line can be lost when the queue is full (counted and said on the stream when the reader returns) or when the process ends with lines queued.
A source guard,
`source_guard::diagnostic_door`,
shown failing on a planted line.
Cost inside the spread of one unchanged arm.
Its whole suite run once:
7,940 run,
7,940 passed.
Two binary controls fail,
both on a `cli-git-lock-holders` folder,
the same on a worktree at `main` without the change (two of the gate's three).

The review is queued third (19:19:21):
`git-policy-cli-write-to-a-pipe-the-caller-does-not-drain-the-door-and-its-guard`,
six code files that are not tests.

Its four questions,
as it put them,
and what the session does with each:

- A dropped line also written to the timing log;
  the 250 ms ceiling;
  a durable line when a process stopped waiting for its reader.
  The author's own defaults stand (no;
  keep;
  no),
  adopted by the session and open to veto:
  each only adds a record,
  and none changes what is lost.
- Whether the hand-written writes to standard error and the commit's reports (about sixty files,
  its row six) go through the door next.
  **Kept for the owner**:
  that would make an error's own text and a command's last words lines that can be dropped after 250 ms,
  which is a different trade from a `debug` line,
  and no record settles it.

**The stop of a stopped push (`944eacedc7`) no longer waits for a door to exist;
it waits for this one to be in `main`.**
The author of the door says of that branch:
a caller that says what a stop returned after the stop has given its things back needs nothing else,
since the saying can no longer wait for a reader.
When the door's review finds no defect and a pass has carried it,
the stop's author merges `main` and shows its review's case.

**The work record a service settles,
tip `7e4d5fa34f`.**
Report:
`~/temp/agent/work-record-service-settles-single-owner-scratch/keep/report.md`.
The gate log's 106 lines ending "its lease probably ran out and another instance took the work over" were counted:
105 in passing tests;
in all 100 written by the built service the writing instance was younger than the lease it blamed
(64 ms to 38 s of uptime against 120 s),
so none could have been a takeover.
One hundred were a repository or work directory removed under the service at a test's teardown.
No occurrence shows a record with two owners the code should not allow.
The change is the line:
it now says what is read from the record's own directories and what became of the work.
Eight controls committed first and all failing;
233 of 233 in the changed modules;
the container gate not run.
The review is queued twelfth (19:19:21),
five code files that are not tests.

Two runs measured the whole scratch root against their briefs and said so:
290 GiB by one at about 18:30,
235 GiB by this one.

Round checks at 19:19:25:
twenty Pi units going,
none silent for twenty minutes,
no launcher that outlived a run,
no process inside an ended run's worktree.

##### The owner answers three questions; the fix for the commit with the empty tree answers its six claims and has a review under the new merge rule (2026-11-15T19:16:58-05:00)

Not final and not approved:
what the owner decided,
what one author reports,
and what the coordinating session queued.

**The owner's three answers** are quoted in "Owner decisions in force",
"Answers of the evening":
a fix that narrows a data-loss window `main` has goes in once it is shown to narrow and its newest built-and-run review reproduced nothing new with the branch;
the automatic removal's gap for a hidden process older than the worktree is accepted;
the rule `DQK` is in `AGENTS.md` (`03a7878535`).
The two questions they answer are gone from "Questions kept for the owner's return".

**The drawn shadow tree,
tip `3882e11ddf` (the fix for the commit that lands with the empty tree).**
The author's ninth run ended at 19:09:40.
Its report:
`keep/report-the-form-table-and-the-removal-that-keeps.md` in the run's scratch folder.
It committed six controls first (`69277e4ebf`),
then six fixes (`22fd58ed87`),
merged `main` with `0.6.1-alpha.43` (`a55680a249`),
and reports for each claim of the eighth review that its control failed at the tip and that `main` does not have it,
the code being this branch's:

- `--fixup=amend:` with a path landed no files;
  answered by a table of commit forms,
  each with its own branch.
  The pathless line the review named is refused by the wrapper's own policy before it reaches the guard.
- A reftable store whose list names a missing table was called whole;
  whole is now the list and every table it names.
- A sweep's claim was released while its removal ran;
  the claim now travels into the removal's thread.
- A second attempt used a path whose removal was unfinished;
  the old tree is renamed aside in one step and the path answered only when free.
- The two waits on a file system that does not answer:
  **not produced on this machine**,
  by the author's word;
  answered by shape (the question goes through a helper with a ceiling of 50 ms,
  and a tree nobody could ask about is kept).

Each fix taken out and put back with its failing output;
cost against its own earlier tip inside the spread (ratio medians 1.010 and 1.019).
One binary control fails at its tip,
`repository_naming_commit::a_commit_that_names_another_repository_lands_there_and_leaves_this_one_alone`,
and the author ran it on merged `main` too,
where it fails the same way (it is one of the gate's three).

Under the owner's rule this tip needs a review that builds and runs.
Queued second (19:16:58):
`review-git-policy-cli-drawn-shadow-tree-a-table-of-commit-forms-and-a-removal-that-keeps-its-claim`,
nineteen files,
with paragraphs asking for the branch's control run against a wrapper built from `main` and from the tip,
and for each thing reproduced at the tip whether `main` has it too.
When that review reproduces nothing new with the branch:
a pass for this branch,
a release,
the gate.

**The accepted gap gets its words.**
`doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md` has the amendment.
A fresh run to state the rule and the gap in `SPEC.md` and in the comments and messages is queued behind it
(`~/temp/agent/pi-runs/spec-states-how-the-automatic-worktree-removal-reads-processes-and-the-gap-it-accepts-prompt.md`).

##### Two follow-up reviews end, one with no defect and one with the miss already kept for the owner; three branches wait for pass 56 (2026-11-15T19:08:31-05:00)

Not final and not approved:
what two reviews (Kimi K3.1 Pro) report and how the coordinating session weighed them.

**The runtime a build finished with is kept when the caller gave up,
tip `e031918c33`:
no defect found.**
Review:
`~/temp/agent/change-reviews/git-policy-cli-runtime-a-build-finished-with-is-kept-when-the-caller-gave-up-the-control-and-its-seam/review.md`
(the one listed file and the test file read in full;
the changed control run alone and inside its module of fifteen,
all passed).
The change to `foundation/lazy_runtime.rs` is under `#[cfg(test)]`;
the two commits beyond `main` are test code.
Fit for the next pass.

**A process holding a file open in a worktree,
tip `12942c99dd`:
one thing,
and it is the question kept at 03:06:17.**
Review:
`~/temp/agent/change-reviews/git-policy-cli-process-holding-a-file-open-the-two-wordings-after-pass-54/review.md`
(one of one listed file;
reproduced with a stand-in process table).
A process of this account older than the worktree,
whose table of open files cannot be read,
is taken to hold nothing there,
though it can have opened a file there after the worktree was made.
The review of 09:20:57 found the same,
and it was weighed then:
`doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md`,
lines 440 to 460,
states the age rule and its cost,
the other answer refuses every removal on a desktop whose login services hide their tables,
and which of the two holds is the owner's (kept in "Questions kept for the owner's return",
2026-11-15T03:06:17).
`main` has the rule since pass 54.
What this tip adds to `main` is one commit of comments in `worktree_process_inside.rs`
(no changed line of that file is code,
by a count of changed lines that do not begin a comment) and six lines of its tests.
Fit for the next pass;
the finding changes nothing until the owner answers.

**Pass 56 waits for pass 55,
with its reason.**
Three tips are fit and none changes code the released wrapper runs:
`aee5c756a2` (address-space controls),
`e031918c33` (kept runtime) and `12942c99dd` (file holder's comments).
Pass 55 is going and changes the same test target (the binary controls' support).
A pass assembled now would be checked against a `main` that lacks pass 55,
which is the failure recorded on 2026-11-13 (two breaks with no textual conflict,
both in a test target alone),
and it would run both whole suites a second time after the merge.
So pass 56 is briefed when pass 55 is in `main`,
and takes whichever further follow-ups have a review by then
(`ac8e10f27a` and `b8ad219841` are with their reviewers).
It makes no release unless something in it changes code the wrapper runs.

Round checks at 19:08:31:
twenty Pi units going,
none silent for twenty minutes,
no launcher that outlived a run,
no process inside an ended run's worktree.

##### Four reviews end with findings; two of them found what the coordinating session's own briefs had told the authors to build (2026-11-15T19:03:49-05:00)

Not final and not approved:
what four reviews (Kimi K3.1 Pro) report and what the coordinating session queued.
The four reviews ended between 18:50:25 and 18:56:33.

**The session's doing,
twice.**
Two of the briefs it wrote for the round before stated an idea of its own as the shape to build,
and each review found that idea built as written.
Both sentences are withdrawn in the new briefs,
each named as the session's and not the project's.

- The killed-Git lock's brief of the round before said the PID file "is never required" for a binding.
  `package/git-policy/cli/SPEC.md` in `main`,
  under "The rule:
  a lock is removed only on a proof about its holder",
  had settled the opposite at lines 11081 to 11085 and 11148 to 11152:
  a lock with no PID file is unproven,
  "a live foreign writer's lock cannot be told from it",
  and such a lock "is left and reported".
  The session had not read that section before it wrote the brief.
- The add-never-skips brief of the round before offered "the descriptor of the directory it was made in" as proof of having made an entry.
  A descriptor of the parent says nothing about which entry stands under a name inside it.

**The lock a killed Git left,
tip `412fb03192`:
five things,
three reproduced,
two by reading.**
Review:
`~/temp/agent/change-reviews/git-policy-cli-lock-a-killed-git-left-what-the-wrapper-saw-is-the-evidence/review.md`
(14 of 14 files;
three tests through the production binder and `clear_one` in a disposable copy).

- A live foreign writer's lock,
  made while a watched child lives and with no PID file,
  is bound to the child and unlinked once the child has gone.
  Reproduced.
  This is the withdrawn sentence built.
- A kill before the binder's asynchronous write leaves a lock with equal birth times unprovable.
  Reproduced.
- A clearance on the PID file's proof alone,
  killed after it unlinked the PID file,
  leaves a lock nothing can prove.
  Reproduced.
- The resident service never switches the watch on.
  By reading.
- Opening the watch walks the roots with no deadline before Git starts,
  on a runtime worker.
  By reading.

Read in `main` at 19:04 and not run:
`main` holds `lock/abandoned_lock_proving.rs` and neither `lock_watch.rs` nor `lock_bindings.rs`,
and its `clear_one` unlinks the lock first (line 262) and the PID file after (line 270),
the other order from the branch's.
So by that reading none of the five is in the installed release.
The author's sixth run is queued fifth (19:02:07):
the record's sentences quoted,
a second arm for its walk (a live stranger's lock at every step still stands),
a control first for the two read claims,
and the blocking guard left to the run that already owns widening it.

**Add never skips the Cargo repair,
tip `e0064f633d`:
four things,
each reproduced.**
Review:
`~/temp/agent/change-reviews/git-policy-cli-add-never-skips-the-cargo-repair-a-name-is-no-proof-of-having-made/review.md`
(13 of 13 files and the whole diff;
four tests that plant another command's entry at the seam between two real functions;
each failed on the assertion that the entry still stands).

- A failed clone removes a staging directory another command made after the marker was written.
- A marker a killed filling left lets the next filling remove a replacement staging directory.
- An old filling clones into a replacement worktree through absolute paths;
  the Cargo half of this is by reading.
- Marker cleanup unlinks a file renamed over the marker after it was read.

This is the fourth review in a row to find an entry removed on the strength of a name,
each at a seam the one before had not looked at.
The author's twelfth run is queued sixth (19:02:07) with one generated control over every seam of a filling
(another command's entry planted between every two steps and at every kill point,
asserted to stand) before any fix.

Read in `main`'s `repair/package_repair_prewarm_job.rs` between 18:55 and 19:01 and not run:
`names_for` writes the marker and makes no directory (line 266);
`fill_the_staging` clones to the absolute `names.staging` (line 810) and on a refusal calls `remove_dir_all` on that path (line 812);
a marker a killed filling left makes the next one `remove_dir_all` both usual names (lines 258 and 259).
So the first three shapes are,
by reading,
in `0.6.1-alpha.43` as installed here.
What it takes:
another command putting a directory at a worktree's staging name inside a window of one filling.
The author is asked to show per finding whether `main` has it by its control,
not by reading.

**The discarding guard,
tip `f2b308d075`:
six things,
each reproduced against the built executable;
one is a decision,
five stand.**
Review:
`~/temp/agent/change-reviews/git-policy-cli-discarding-guard-a-path-it-cannot-place-is-never-no-path/review.md` (45 of 45 files).

- Shell aliases pass the guard:
  settled by the owner's "Forward them unguarded".
  Not a defect;
  the author is asked only to read the sentence that documents it as a person who lost an edit would.
- `--ignore-skip-worktree-bits` lets `checkout-index`,
  `checkout` and `restore` overwrite an edit a `skip-worktree` mark hides.
- The caller's global `--literal-pathspecs` empties two of the guard's own reads (`ls-files` for hidden edits;
  the index paths of `checkout-index --prefix`).
- A forced `mv` onto a destination that is itself a link is checked at the link's target,
  where Git replaces the link.
- `checkout -f --recurse-submodules` discards an edit inside a submodule the outer status hides.

The author's walk of 60 rows held each form's options fixed and treated every link as the file it reaches.
Its fourth run is queued seventh (19:02:07) with three axes for the walk
(options that widen what a form writes,
the caller's global options reaching the guard's own reads,
what a submodule holds) and the link row corrected,
and is asked per finding whether `main` has it.

Deferred,
with its reason:
the owner's "Sweep on another trigger" for the `discarded/` folder goes to a fresh run of its own once this branch has settled,
not into this resume (one agent,
one thing) and not beside it (two runs in one helper at once is the failure recorded at 18:31:31).

**Controls of a service under an address-space limit,
tip `aee5c756a2`:
two things,
both in test support.**
Review:
`~/temp/agent/change-reviews/git-policy-cli-controls-of-a-service-under-an-address-space-limit-the-two-facts-kept-apart/review.md`
(six of six listed files;
four of the branch's controls run,
all passed).

- The limited log and the recovery log are read while the copier thread may still hold bytes,
  so text can come out under the wrong label.
  Reproduced (4,096 bytes read at once,
  8,192 once settled).
- `settle_the_service_log(bound)` takes its bound once per caller ahead of it.
  By reading.
  A count shows the function in `main` too.

What the branch holds beyond `main` is two commits to `binary_fault_limits_tests.rs` and a merge.
By the owner's "Yes,
tests too" the tip is fit for the next pass as it stands.
A fresh run for the two findings is queued thirteenth (19:03:49),
starting at that tip.

Round checks at 18:55:05:
nineteen Pi units going,
none silent for twenty minutes,
no launcher that outlived a run,
no process inside an ended run's worktree.

##### The driver's scan for work a run left running answers its review: recorded work is told from a later process at its number (2026-11-15T18:45:24-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

The author's second run on
`fix/pi-shared-subagent-driver-scan-for-work-a-run-left-running-treats-a-process-that-has-gone-as-gone`
ended at 18:39:14 with the tip `3fd0963ae7`
(a merge of `main` on top of `7f772a87ae` and `c2d5ce1c6a`).
Its report is `keep/report.md` in `~/temp/agent/scan-for-work-a-run-left-running-scratch/`,
and its last message answers the three findings of the review of `8d7e5b4a5c`:

- **A reused process number.**
  A `processes` feed line now carries the start time the kernel gave each process,
  and the scan counts recorded work as running only when the state is not one an ended process holds
  and the start time equals the recorded one.
  A record with no start time counts as gone.
- **A wake whose send failed.**
  The catch covers the read alone;
  a failed send is a state of its own,
  sent once,
  with the run kept from ending idle until a reply settles.
- **A good read clears the note of a failed one**,
  so a failure after a good read is recorded again.

The author took each fix out and quotes the failing output of seven new tests;
the package's whole suite exited zero with no failing group by its log.
The review of `main...3fd0963ae7` is queued tenth
(`pi-shared-subagent-driver-scan-for-work-recorded-work-is-told-from-a-later-process-at-its-number`,
twelve code files that are not tests).

What the author reports and left alone,
each open:

- Six summaries under the runs folder carry the `ESRCH` failure and ended `idle`,
  where the brief expected two.
- A run kept because its scan cannot finish ends on its wall clock,
  which can be hours.
  Whether it gets a shorter bound of its own is a cost decision nobody has made.
- A helper in a `systemd-run --scope` of its own is seen by the scan while the run lives
  only when its working folder is inside the run's folders;
  the driver never signals one.
  Which of those limits explains the 42 scopes this session stopped on 2026-11-14 the kept table cannot say,
  and nothing was built to stop helpers.
- The start time is read synchronously as the feed line is written,
  with one lint suppression recorded in `doc/lint/sync-read-of-one-process-line.md` of the package.
  The review is asked nothing extra about it by this session;
  LN3 is the rule it is held against.

Round checks at 18:45:09:
twenty Pi units going,
none silent for twenty minutes,
no launcher that outlived a run,
no process inside an ended run's worktree,
six changed files in the main checkout.

##### A held push's holder spelled another way was taken for gone, and so was a claim's owner; four more readers in `main` have the shape by reading and get a run (2026-11-15T18:39:51-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The holder of a held push** (`bc5f76067f`),
  fresh run ended 18:34:03.
  Its account:
  of eleven other spellings of one live holder's identity,
  eight made the reader answer "gone";
  the cost is a push made too early
  (the branch's automatic push,
  or a person's,
  publishes a commit whose post-commit checks have not answered),
  not a lost push,
  and no push runs twice.
  The reader of a single-owner claim had the same shape and took the item from a live owner.
  Both now answer unknown for a part not in the spelling the wrapper writes,
  the answer `main` already has for the `index.lock` mark;
  the fix was taken out and its controls failed.
  Review queued tenth
  (3 code files that are not tests).
- **Left alone by that run,
  with lines,
  and in `main`**:
  the same shape,
  by reading,
  in the owner of a worktree copy
  (`worktree_copying/worktree_copy_owner.rs:245`,
  `candidate/candidate_private_index.rs:227`) and the owner of a transaction
  (`transaction/transaction_owner.rs:240`,
  `merge/merge_isolation_recovery_records.rs:223`).
  The four files stand in `main`.
  A fresh run is queued thirteenth
  (`copy-owner-and-transaction-owner-spelled-another-way-are-never-taken-for-gone`):
  a control for each place,
  the fix through the one answer `main` has,
  what a wrong "gone" costs there,
  and one more look across all of `src/native/` for a reader that decides "gone" without that answer.
- Kept from the report for a decision on wording:
  the sentence in `SPEC.md`,
  "Nothing releases a held record by judging a process",
  which the settlement by verdict contradicts.
- Two things that run did against its brief,
  both disclosed by it:
  `printenv CARGO_TARGET_DIR`
  (it printed nothing;
  the brief of that day forbade `printenv` without the words "not even for one name",
  which briefs since carry),
  and a `du -sh` of the whole scratch root as its first command.
  The second gave a figure nobody else may take:
  **290 GiB** for `~/temp/agent`,
  in seconds.
- Read at 18:39:00:
  six changed files in the main checkout;
  no launcher had outlived a run;
  no process inside a worktree whose run was not going;
  20 runs going,
  none silent for twenty minutes.

##### Three runs on tests end; two of them repaired one helper two ways, which the coordinating session caused, and one fresh run makes them one (2026-11-15T18:31:31-05:00)

Not final and not approved:
what three authors report and what the coordinating session queued.

- **The package-repair controls** (`7248162765`),
  fresh run ended 18:25:34.
  Its account:
  the wrapper writes the record it hands over before the add answers
  (shown by a control that reads the queue at the answer);
  the window was the controls' own,
  in the shared wait `settle_service_work`,
  which summed three listings in an order in which a record a claim moves is in none.
  The wait now reads `claimed` last and settles on two empty readings;
  the controls wait for pnpm's own record.
  A side finding it keeps:
  a record's modification time is no measure of when it was written,
  since a claim stamps it again.
- **The two binary controls that fail inside their suite** (`bf47616d2a`),
  fresh run ended 18:26:31.
  Its account:
  `child_bound::a_git_step_past_…` was the control's own
  (it assumed its own sampler ran inside the window;
  the margin went from one second to five with the measurement beside it);
  `package_repair::quiet_runs_the_repair_and_says_nothing_about_success` it did not reproduce in any arm
  (alone at four,
  one and a quarter CPU,
  its module three times,
  three copies side by side);
  it found three ways the same `settle_service_work` reads "no record there" with one there
  (a listing it could not make counted as zero;
  the queue folder spelled one way where the wrapper reads either;
  the claim's passage) and repaired those,
  saying it cannot tell which the failing runs met.
- **Both changed `settle_service_work` in `binary_support_observation.rs`,
  each in its own way.**
  That is the coordinating session's doing:
  it gave the `quiet_runs_the_repair` sighting to one brief and the package-repair controls to another,
  so two runs owned one helper.
  No review of either alone is queued.
  A fresh run is queued ninth
  (`settle-wait-of-the-binary-controls-is-one-function-from-the-two-branches-that-each-repaired-it`):
  merge both,
  one function with every property either gave it,
  each still shown by its author's control,
  then the whole binary suite once.
  Pass 55's two inputs change the same files
  (`binary_support_observation.rs`,
  `binary_package_repair_tests.rs`,
  `binary_tests.rs`);
  the brief says so and asks for a merge of `main` once the pass is in.
- **The gate script's unit test** (`cc7f52e8d7`),
  fresh run ended 18:27:34:
  only `native-gate-main-tip.unit.test.ts` built its throwaway checkout through the ambient `PATH`,
  and so through the installed wrapper;
  it now uses the fixture helper the other tests use,
  which has a file of its own.
  The package's unit tests:
  109 passed,
  the two known files failing.
  Review queued fourteenth.
  It moved its six misplaced files out of the main checkout as asked at 16:20
  (copies compared equal first) and reports the main checkout names none of its paths;
  the count there has read six at every round since 16:32.
  Kept from its report:
  36 notes that name deleted `git-policy-gate-main-tip-*` checkouts,
  with the question whether they are swept;
  and that the rule "a fixture never runs the wrapper" stands only in the helper's doc,
  which by the repository's placement rule belongs in that package's docs and needs no decision.
- Read at 18:30:11:
  six changed files in the main checkout;
  no launcher had outlived a run;
  no process inside a worktree whose run was not going;
  19 runs going,
  none silent for twenty minutes.

##### The commit that does not wait behind the service's writes fails its third review with four things, and the guard against blocking calls on a worker did not see one of them (2026-11-15T18:25:53-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The commit that does not wait behind the service's writes** (`4aaaa51c56`),
  its third review,
  ended 18:20:29:
  15 of 15 files,
  four things;
  for each it says what it ran and what it read.
  - A service that could not take a place of its own in the journal says it "cannot tell whether it is alone",
    then answers `Withdrawn` for a request another service admits
    (run through the board's own interface with a `services` folder that could not be written;
    no branch write was run).
  - A place made under its final name and written afterwards,
    left at no bytes by a kill,
    reads as `Unknown` for good and switches early withdrawal off for that journal
    (the leftover was run;
    the kill was read).
  - After an outer restore that gave no answer,
    the saved pushes and the watch notes are looked for under an empty path and so never retried
    (the fallback's state was run;
    the whole start was read).
  - The watch note's check before its hand-off calls `std::fs::canonicalize` on the runtime's worker
    (`strace` showed the `readlink` on the runtime's thread;
    a file system that does not answer was read).
  Weighed:
  the first is "could not tell" taken for the best case;
  the second a record published before it is whole;
  the third a fallback that invents a value;
  the fourth the class of this branch's last review again.
  **`source_guard::blocking_code_off_the_runtime` passes at that tip with the call in it**,
  reached from an `async fn` through two plain functions;
  the author is asked what the guard reads,
  to widen it with this path as its first failing case,
  and to report what else it then finds.
  That guard is in `main`.
  Read in `main` between 18:26:09 and 18:27:01:
  this path is not on a worker there.
  `started_watch.remember(own)` is called at `service/service_server.rs:356` inside `serve_in_a_landing`,
  a plain function,
  where it holds the start
  (the slow start this branch exists for);
  the connection handler's use of `instance_of` at `service_server_connection_handling.rs:281` is inside `run_blocking_job`;
  `landing/service_claim_watch.rs` has no `async fn` in `main`.
  So the branch brought this path onto a worker,
  and `main` is shown no instance of it.
  The guard's blind side,
  a blocking call reached through plain functions,
  is the same in `main`;
  whether anything else there goes through it is what the widened guard will say.
  The author's fourth run is queued seventh.
- Read at 18:24:54:
  six changed files in the main checkout;
  no launcher had outlived a run;
  no process inside a worktree whose run was not going;
  20 runs going,
  none silent for twenty minutes.

##### The push of a branch that is not checked out fails its ninth review with four reproduced things; cargo-shadow's two tests that passed or failed by the run were the tests' own (2026-11-15T18:14:37-05:00)

Not final and not approved:
what one review and one author report,
how the coordinating session weighed them,
and what it queued.

- **The push of a branch that is not checked out** (`7aef6368e7`),
  its ninth review,
  ended 18:08:50:
  23 of 23 files,
  four things,
  each reproduced by a script.
  - A `git switch` between the repair's reading of `HEAD` and its `git apply --index` stages the merge on an unrelated branch,
    and the record is let go.
  - A `git symbolic-ref` that fails with status 128 is read as a detached `HEAD`:
    the only repair record is deleted and the next commit records a reversal of the merge.
  - A switch away before the repair's first read leaves the old tree staged on another branch,
    and later sweeps skip the record because its branch is not the one shown.
  - Taking a dead repair owner's place by renaming the fixed path can move a live record and put it back over a third,
    leaving two live owners.
  Weighed:
  the first and third are one thing
  (the repair is about a worktree's index and files and was keyed to the branch the worktree shows);
  the second is "could not tell" read as an answer,
  against the author's own control of the round before;
  the fourth is the takeover built on a rename,
  the shape a review faulted on another branch this week.
  The author's eleventh run is queued sixth.
  Nothing of this branch is in `main`.
- **cargo-shadow's two tests that pass or fail from run to run**,
  fresh run ended 18:12:28 at `f0c4ca0150`,
  two test files changed.
  Its account,
  each cause shown by widening the window and by the old form failing:
  - `tests/shim.rs`:
    the helper read the child's two pipes only after its exit,
    so a child that printed more than a pipe holds stood in its write and the helper's own clock called that a loop.
    It caught one such child standing seventeen minutes in `anon_pipe_write`.
    The helper now reads both streams from the start and shows a loop by the launcher's own trace.
  - `round_thirteen_tests.rs`:
    the fixture announced a process number with one `fs::write` and the test killed the writer before parsing it;
    the fixture now publishes by rename and the test reads before it kills.
  Review queued thirteenth.
  **Left with no owner by that run,
    and said so**:
  `round_fourteen_tests::a_recycled_time_namespace_number_never_reads_a_live_launcher_as_gone` passes alone and failed in five of six whole-suite runs
  (the freed namespace number was not reused in eight attempts,
  the suite's other tests taking numbers from the same allocator).
  The author writes that repairing it changes what a certification row's evidence is.
  Read against the contract at 18:16
  (`doc/planning/cargo-shadow-guarantees.md`,
  the status paragraph and guarantee A1):
  no namespace number decides anything about a start time,
  and the reuse of the freed number is the control's asserted prerequisite,
  the thing that makes it fail if a rule comparing a recorded namespace number returns.
  A fresh run is queued fifteenth
  (`cargo-shadow-control-of-a-recycled-time-namespace-number-makes-its-schedule-inside-the-whole-suite`):
  measure how this kernel hands out the numbers and who takes them,
  make the schedule inside the whole suite with the assertions as they are,
  and describe without building anything that would move the control out of the ordinary test task or change a prerequisite.
  A sighting for the driver's silent-command subject from the same report:
  a tool call ended at its 900 s bound while its `systemd-run --scope` payload lived ten minutes more,
  the bound standing on the caller and not on the payload.
- Read at 18:13:04:
  six changed files in the main checkout;
  no launcher had outlived a run;
  no process inside a worktree whose run was not going;
  19 runs going,
  none silent for twenty minutes.

##### Issue 6293 answers its five findings, three of them the same as claims just sent to the branch it stands on; the order of the two branches, and a narrow review (2026-11-15T17:57:30-05:00)

Not final and not approved:
what one author reports,
what the coordinating session measured,
what it changed in a brief it had queued,
and the order it adopted for two branches,
open to veto.

- **Issue 6293**
  (the private runtime directory as the boundary;
  a push to no remote ends at once),
  its author's seventh run,
  ended 17:48:26 at `12a18711db`.
  Its account:
  the last review's five programs all reproduced at its tip before any change;
  five fix commits,
  each with a control that fails without it
  (a push's arrival read for every destination;
  a service keeps its note while it can still write and claims before it binds;
  a manager start that sees no greeting keeps a live service that is preparing;
  no two writers share a temporary file;
  two spellings of one path are one path);
  `main` merged.
  Its report says the `main` it merged was "passes 44–46,
  0.6.1-alpha.36";
  by Git the merge's second parent is `e39ea74e8a`,
  today's 16:33:36,
  which holds pass 53 and not pass 54.
- **The two branches,
  measured**:
  issue 6293 was cut from the branch of the commit service the wrapper starts itself and both went on.
  Under `package/git-policy/` it holds 41 commits that branch lacks and lacks 38 of that branch's,
  and 72 of `main`'s.
  Against `main` issue 6293 changes 79 code files that are not tests
  and the other branch's reviewed range changed 78;
  how many are the same files was not counted.
- **Three of issue 6293's five fixes answer what the review of the other branch claimed by reading an hour before**
  (a missing note read as gone;
  the shared temporary name of the real-Git record;
  the end of a service at the manager's deadline),
  in functions both branches carry.
  The brief queued at 17:26 for the other branch's thirteenth run called those unreproduced and asked for a control and a fix of its own for each,
  which would have given one defect two answers in the same files.
  **Corrected before that run began**
  (its run folder did not exist and the queue held its entry at the fourth place with that brief):
  for those three,
  the control is issue 6293's,
  run at its own tip;
  where it fails,
  the suggestion is to take issue 6293's fix commit as it is;
  where it passes,
  the claim stays a claim.
  The session's advisor was asked before this was routed
  (a second pass by the same vendor's model,
  not an independent review),
  and the correction is its.
- **The order,
  adopted and open to veto**:
  the commit service the wrapper starts itself settles first;
  issue 6293 then merges that tip and `main`,
  and what is left is its own subject
  (destinations of a push,
  the session boundary).
  Neither goes into a pass before that.
- **A narrow review of issue 6293 is queued seventh**,
  written by hand:
  the five fix commits since the tip its last review read (`8da90399b2`),
  what its merge of `main` changed by hand
  (as `git show --remerge-diff` prints it,
  4,454 lines of the diff's 5,385),
  and the two commits after;
  29 files listed;
  a build and each fix taken out are asked for.
  A review of `main...12a18711db` would have been both branches whole.
  **A measure of the session's read wrong and corrected by the advisor**:
  the count of "79 files against the other branch" was the same range as against `main`,
  since Git found several merge bases and took a commit of `main`;
  it says nothing of what issue 6293 adds over that branch.
- Read at 17:52:40:
  six changed files in the main checkout;
  no failed start in the new filling unit's journal;
  no launcher had outlived a run;
  no process inside a worktree whose run was not going;
  20 runs going,
  none silent for twenty minutes.

##### The landing that never waits answers its three findings; its review is queued third, with what it must build to count (2026-11-15T17:47:55-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The landing that never waits**,
  its author's sixth run,
  ended 17:43:00 at `da9c767270`,
  with `main` at release `0.6.1-alpha.43` merged in.
  Its account:
  - the review's window script reproduced the first finding at the old tip
    (exit 1,
    the commit landed,
    eighteen finished records);
    the look for what landed now reads every finished record the journal holds,
    at most `DONE_RETAINED`,
    1,024;
    with the fix the same script exits 0.
    The look costs about 26 microseconds a record by its measurement,
    so about 27 ms at the most records the journal keeps;
  - a signal a descendant refused is no longer thrown away:
    the step's words say the helper could not be ended and was left running;
  - a helper that detaches itself on purpose is outside what the end reaches;
    nothing was built,
    the doc says what the end covers,
    and **it withdraws its earlier report's claim** that the tree covers such a helper.
    Whether such a helper is to be ended is not in the project's record.
  - **Left unrun,
    and said so**:
    the window script against a wrapper built from `main`.
    `main` has the same sixteen-record window by its lines;
    that it loses a landed commit's answer there is read,
    not shown.
  - Cost of a landing:
    medians 53.6 against 53.95 ms,
    paired median +0.1 ms inside a spread of −1.9 to +2.5.
- Its review is queued third,
  48 files listed,
  with paragraphs that state the three findings,
  the author's account as something to hold against the code,
  and that a review which builds and runs nothing clears nothing.
  **Passes 29 and 34 wait on that review.**
- The unit that fills free places was restarted at level 20 before its eight hours ran out.
- Read at 17:47:24:
  six changed files in the main checkout;
  no launcher had outlived a run;
  no process inside a worktree whose run was not going;
  20 runs going,
  none silent for twenty minutes.

##### The masking fails its fourth review with four reproduced things and stays out of `main`; the commit service the wrapper starts itself answers on the manager and goes back with five claims; the driver's run kept out of the main checkout answers (2026-11-15T17:26:32-05:00)

Not final and not approved:
what one review and two authors report,
how the coordinating session weighed each,
and what it queued.

- **The masking of secret values** (`feb531cd46`),
  its fourth review,
  ended 17:19:45:
  33 of 33 files,
  made-up values only,
  four things,
  each reproduced by a script.
  Weighed:
  - an append after the last identity check is lost at the rename:
    this is the window the author's last report states as a limit,
    so it is no new defect by itself;
    it reaches further than stated because of the next one;
  - a resumed run rewrites the original session of another run when Pi's answers carry no session path
    (a fallback to `options.session` where the run had chosen its own copy):
    a defect,
    and the one that makes the window bite;
  - a value the store declares and the driver's environment already holds is armed by neither pass,
    so it is printed unmasked:
    a defect in the thing the branch exists for;
  - `export NAME=word\` continued on the next line arms a text Bash never exported:
    the shell reader's class a second time.
  **The masking is not merged and the owner's rotation still waits.**
  The author's fifth run is queued second
  (the fallback first,
  then the limit said again as it then stands;
  the names to arm taken from what the store declares and not from what one reader returned;
  the shell reader held against real Bash over a made table and not hand-picked rows).
  The counts of four reviews:
  twelve,
  ten,
  eight,
  four.
- **The commit service the wrapper starts itself**,
  its author's twelfth run,
  ended 17:18:45 at `6bb47a824a`.
  Its account:
  of seventeen failing names thirteen pass with a measured cause each
  (a fixture ending a service the wrapper then started again;
  a fixture bound equal to the shipped ceiling;
  six controls that encoded `main`'s manager and timings),
  four stand open;
  the review's five scripts show no defect at its tip.
  **On the manager,
  which settles what was kept for the owner**:
  a manager is asked where there is one,
  as an enhancement,
  and the detached start follows with no message where there is none;
  what the branch removed is the manager watch with `zbus` and `bumpalo`,
  not the enhancement.
  That is the recorded decision
  ("Remove systemd as a hard dependency.");
  the question is withdrawn.
  It did not merge `main`
  (pass 54 arrived while it measured).
  A breach it reports itself:
  it ran `git remote set-url --push origin DISABLED` in its linked worktree,
  which shares the repository's config;
  read at 17:23:
  no push URL is set and `origin` holds `main`'s tip.
- **The review of that branch at `567ae37198`**
  (ended 16:01,
  built nothing) listed 61 files where the queue line counted 78.
  Measured now:
  of the seventeen its brief left out,
  fifteen are files the branch deletes,
  which the brief writer does not list.
  Its five claims went to the author's thirteenth run,
  queued fifth,
  a control first for each;
  the two that signal a process by bare number are asked as one thing
  (a handle the kernel ties to the process,
  and only for what the command can prove it started).
- **The driver's run that cannot write into the main checkout**,
  its author's fifth run,
  ended 17:21:05 at `0aaf6a11d7`:
  the worktree's install now runs inside a capped unit of the run's own with the checkout read-only
  (it ran in the launcher with the launcher's access);
  the folders a unit may write are asked of Git for eight layouts and one that holds the checkout is refused;
  the read's bound covers the open.
  Review queued tenth
  (15 code files that are not tests).
  Until it is in `main`,
  every Pi run on this machine can still write into the main checkout.
- Read at 17:23:29:
  six changed files in the main checkout;
  no launcher had outlived a run;
  no process inside a worktree whose run was not going;
  20 runs going,
  none silent for twenty minutes.

##### The gate on `0.6.1-alpha.43` fails 3 of 9,148 where the gate before failed 16; each of the three has a run going (2026-11-15T17:22:53-05:00)

Not final and not approved:
what the package's container gate measured on `main` at `145d6a1484`,
read by the coordinating session.

- **The gate**,
  unit `gpc-gate-wrapper-next-alpha-on-145d6a1484-20261115T170641-0500`,
  ended 17:22:37:
  9,145 of 9,148 passed,
  3 failed,
  28 skipped,
  in 670.8 s.
  The four gates before it failed 26,
  18,
  13 and 16.
  Lists kept:
  `~/temp/agent/gate/keep/failing-tests-of-the-gate-on-145d6a1484-against-the-four-gates-before-it.txt`
  and `panics-of-the-failing-tests-of-the-gate-on-145d6a1484-2026-11-15T172253.txt` beside it.
- **Gone with pass 54**,
  every one the pass was to carry:
  the seven tests under the gate container's Git,
  the process holding a file open,
  the three of the long runtime directory with the three `service_provision_refusals`.
  Also not failing in this gate,
  with no change of theirs merged:
  `package_repair::quiet_runs_the_repair_and_says_nothing_about_success` and
  `foundation::lazy_runtime::…a_build_that_finishes_while_the_caller_gives_up_is_kept`;
  one gate without a failure is no evidence either is fixed,
  and both keep their runs.
- **The three that fail**:
  - `repository_naming_commit::a_commit_that_names_another_repository_lands_there_and_leaves_this_one_alone`
    and `service_no_manager::a_commit_with_no_service_manager_stops_plainly_and_changes_nothing`,
    in each of the four gates before:
    both find a `cli-git-lock-holders` folder a command left.
    Owner:
    the lock-holders folder's author,
    seventh run going.
  - `landing::service_land::owed_push_tests::a_landed_commit_holds_its_push_where_no_round_runs_it`,
    in one of the four gates before:
    `remove only the fixture: … DirectoryNotEmpty` at `testing/test_support.rs:363`.
    Owner:
    the run on the owed-push control that removes its fixture while its service still writes there,
    going.

##### The shared wait of the binary controls answers its review: one ending by the command's own start, and no signal to a bare number (2026-11-15T17:17:52-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The shared wait of the binary controls**,
  its author's second run,
  ended 17:13:06 at `b193af3bdf`,
  five commits after the `e12b36fd81` that pass 55 takes.
  Its account:
  the first finding reproduced as the review stated it.
  The wait's deadline is now the command's own start plus the bound;
  the waiter learns of the exit without reaping,
  so the child still holds its number when the wait decides;
  the two signal calls go through a pinned handle and to a group its unreaped leader still pins.
  It first made the wait the only timer on the command,
  measured that five controls then failed
  (the wrapper read the harness process as a launcher continuing its chain),
  and took that shape out.
  Four new controls;
  four of ten failed against the old wait;
  each fix taken out and put back with its failing output.
  Its suite:
  1,221 of 1,224 passed,
  the three being the two `cli-git-lock-holders` controls and `subvolume::the_command_migrates_…` in the suite alone.
  It left three things and says so:
  one clock tick of early ending,
  a `SIGKILL` at the instant of the bound read as the bound's,
  and how `native_git_output` reads a status.
- Its review is queued tenth,
  `main...b193af3bdf`,
  the two support files with their tests.
  Pass 55 goes on at `e12b36fd81` as decided;
  these five commits follow when their review finds nothing.
- Read at 17:17:30:
  six changed files in the main checkout;
  no launcher had outlived a run;
  no process inside a worktree whose run was not going;
  20 runs going,
  none silent for twenty minutes.

##### The gate's failing control of a runtime kept when the caller gave up was the control's own; the fuzz check holds with pass 54 in; pass 55 goes (2026-11-15T17:12:03-05:00)

Not final and not approved:
what one author reports and what the coordinating session measured and queued.

- **The runtime a build finished with,
  kept when the caller gave up**
  (`foundation::lazy_runtime::tests::a_build_that_finishes_while_the_caller_gives_up_is_kept`,
  a gate failure),
  fresh run ended 17:07:31 at `e031918c33`.
  Its account:
  the code keeps the runtime at every order that can be reached
  (the build's send before the caller's last read;
  the caller's close before the send,
  where the failed send hands the runtime back and the helper keeps it);
  the control looked once at an instant before the helper's keep,
  a margin it measured at a median of 31 microseconds.
  It changed the control and one seam used by tests alone;
  the reproduction was committed first (`904560e107`) and fails in the gate's words,
  and fails again with the fix taken out.
  The range changes `lazy_runtime.rs` (16 lines) and its tests;
  review queued tenth.
  Kept from its report:
  two sibling controls are still ordered by sleeps;
  a process that lost its runtime would spend the whole 60 s `RUNTIME_BUILD_PATIENCE` per task and end with status 4.
- **A breach of the credential rule by that run,
  with no value shown**:
  it ran `printenv CARGO_TARGET_DIR`,
  which every brief forbids for any name,
  and reports that it printed nothing.
  The name is no credential.
- **The fuzz sidecar's type check** on `main` with pass 54 in:
  exit 0 at 17:07:07,
  the wrapper checked at `0.6.1-alpha.43`.
- **Pass 55 is going**,
  as are the authors of the landing that never waits and of the lock-holders folder,
  and the review of the masking.
- Read at 17:11:40:
  six changed files in the main checkout;
  no failed start and no brief refused since 16:56;
  no launcher had outlived a run;
  no process inside a worktree whose run was not going;
  20 runs going,
  none silent for twenty minutes.
  The queue held 81 entries at 17:09,
  no name twice.
  Free at 17:09:
  484 GiB on the home drive,
  1,920 GiB on the repository's.

##### Integration pass 54 is in `main`, `0.6.1-alpha.43` is released and installed, its gate runs; the fix for the empty-tree commit goes back with six claims; pass 55 is queued (2026-11-15T17:06:41-05:00)

Not final and not approved:
what the coordinating session merged,
released and installed,
what two reviews report,
and what it queued.

- **The review of pass 54's repair**,
  ended 17:00:14:
  no defect.
  6 of 6 files read;
  the package built;
  the guard control run unchanged
  (passed) and with a reach into `service_main` planted in a disposable copy
  (failed,
  naming the server file);
  the fault-limit control that reads the status passed;
  `EXIT_NO_WORKER` has one definition and no use of the old path anywhere in the repository,
  the fuzz sidecar included.
- **Merged**:
  `main` held nothing in the wrapper that the tip lacked
  (measured at the merge).
  Integration pass 54 is `b22cecc955`,
  2026-11-15T16:57:36-05:00,
  33 files.
- **Released**:
  `0.6.1-alpha.43`,
  dispatched 16:57:47 through the repository's workflow
  (run 43766557759;
  its bump is `85111e751c` on `main`;
  the build and publish ran as `cargo-publish.yml` run 43766654186),
  published by 17:05:48 with archives for both Linux targets.
- **Installed on this machine** at 17:06:33
  (lock commit `fe2d0c9b52`,
  then the merge of `origin/main`,
  `145d6a1484`).
  The sample commit took 1,674 ms;
  the service journal shows no entry since it began.
- **The gate** runs on `145d6a1484`
  (unit `gpc-gate-wrapper-next-alpha-on-145d6a1484-20261115T170641-0500`),
  and the fuzz sidecar's type check beside it.
- **The drawn shadow tree,
  the fix for the commit with the empty tree** (`7cf716d791`),
  its eighth review,
  ended 17:03:45,
  18 of 18 files,
  six things it calls blockers.
  **It built no wrapper and ran none of the package**
  (a listing of the tests ran out its own bound while compiling);
  for two it showed real Git's behaviour.
  By the reading adopted here it clears nothing and its six are claims:
  `--fixup=amend:` classed with `reword` and so left out of the tree guard;
  a reftable store with one table gone called whole;
  a sweep letting its claim go while its removal thread still runs;
  a second attempt building in a path whose removal is not finished;
  two waits on a file system that does not answer.
  The author's ninth run is queued second,
  a control first for each.
  **`main` and the release installed at 17:06 still carry the window** in which a commit lands with the empty tree.
  This branch has now had eight reviews,
  each of which found further ways;
  whether a branch that narrows a window `main` has may go in while reviews still find what is left of it is a question for the owner,
  kept.
- **Pass 55** is queued first:
  the shared wait of the binary controls at `e12b36fd81` and the three gate controls at `8182b750e7`,
  both test support.
  It makes no release.
- **Four follow-up reviews** are queued
  (the address-space controls `aee5c756a2`,
  the file holder `12942c99dd`,
  the long runtime directory `ac8e10f27a`,
  the Git-version author `b8ad219841`).
  **A premise of the section of 16:28:15 was wrong,
  and measured here**:
  with the pass merged,
  the range of each against `main` is not its follow-up alone.
  Each branch merged `main` after the tip the pass took,
  Git finds more than one merge base and uses the older `main`,
  and the ranges change 9,
  2,
  14 and 10 files.
  So three of the four are reviews of the whole branch again;
  they were left queued,
  since a whole review covers the follow-up too and a reviewer's hour costs less than another round of hand-written briefs.
- **The two starts of one run name**,
  its author's second run,
  ended 16:52:31 at `16166773fb`;
  review queued.
  It asks three things that are decisions
  (numbers in unit names;
  a bound after which a worktree with no proof of its maker is removed;
  what a pinned run number that is taken does),
  kept with its report.
- **The run that sat in a named pipe sat in another.**
  After the first signal its command went on to `strings` of `…/service-standard-error.pipe`,
  again in `wait_for_partner`,
  for 36 minutes.
  At 16:57:05 the session sent `SIGTERM` to that reader and to the command's own shell,
  process 2151757,
  so that the run's tool call returns and it reads its notes.
  At 17:04:51 no run was silent.

##### The driver's launcher that ends with its run answers its four findings; the main checkout is back to its six changed files (2026-11-15T16:33:12-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued and measured.

- **The launcher that ends when its run has ended**,
  its author's third run,
  ended 16:28:28 at `35d724bdbe`:
  the four findings answered.
  Its review is queued fifteenth
  (`main...35d724bdbe`,
  38 code files that are not tests).
  From its report,
  kept:
  - a start whose batch the manager cannot describe now settles as `batch-state-unread` and stays where it is,
    so a filling starts nothing for that entry until a manager answers;
  - a wrapper process whose working folder is a run's worktree still counts as the run's own work,
    bounded at thirty minutes,
    because a second rule for what a run's own work is "needs a decision";
  - its worktree's package links were broken at the start
    (the wrapper had given up relinking the package state);
    `pnpm install --offline --frozen-lockfile` failed with `ERR_PNPM_LOCKFILE_RESOLUTION_VERIFICATION`
    (`TARBALL_URL_MISMATCH`),
    and the same without `--offline` restored them in 4.2 s and changed no tracked file;
  - it named two processes as leaked holders of a lock,
    1152579 and 3806443,
    and did not signal them.
    Looked at 16:34:
    neither exists any more.
- **The main checkout shows six changed files again** (16:32:58).
  The run whose edits stood there took them out after the note of 16:20.
- Read at 16:32:59:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 16:19;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes
  (the run that sat in a named pipe goes on).

##### The backlog of the two hours, routed: ten reviews read, eight authors sent back, sixteen answers queued for review or held for the pass, and what waits on what (2026-11-15T16:28:15-05:00)

Not final and not approved:
what ten reviews and sixteen authors report,
how the coordinating session weighed each,
what it queued,
and what it deferred with the reason.

###### The ten reviews

- **The landing that never waits** (`dbee36149c`),
  47 of 47 files,
  the executable built,
  the three controls run,
  and the fourth claim driven through a real client and service behind a proxy that drops answers:
  that drive passed
  (exit 0 with the commit).
  Three things:
  a landed commit exits 1 when seventeen more land before it gives up,
  because the look for what landed reads the newest sixteen finished records
  (reproduced;
  the constant stands in `main` too,
  at `service_commit_looking_for_what_landed.rs:57`,
  which is read and not run there);
  a refused signal to a descendant is thrown away and the step says "was ended" (by reading);
  a helper that detached itself is outside the drop's reach while the doc says otherwise
  (by reading).
  Author's sixth run queued second.
  **Passes 29 and 34 go on waiting.**
- **The landed removal** (`d351b65746`),
  22 of 22 files,
  built and probed:
  nothing against the round's subject;
  one thing in the reading of the command line,
  reproduced with a control beside it:
  `git worktree remove <path> --no-force`,
  an option after the operand,
  is taken for no removal and forwarded,
  and a hidden edit is deleted.
  `main` has no such typed reading at all
  (no `RemovalShape::NotARemoval` in its `worktree/`).
  Author's seventeenth run queued fourth.
- **The lock-holders folder** (`551084db3c`),
  17 files read,
  built,
  three things reproduced:
  a record path that cannot be used fails a good commit before Git starts;
  a link at `.git/worktrees` lets a wrapped `git status` delete a file outside the repository;
  `--git-dir` naming an ordinary folder lets the same command delete a file there.
  `main`'s `git_directory_roots.rs` has no `read_dir`,
  which is all that was looked at;
  the author is asked to run the three scripts against `main`.
  Author's seventh run queued third.
- **The three gate controls** (`8182b750e7`),
  3 of 3 files,
  five things,
  all in the two readers of test support
  (a named pipe in the queue waits for good;
  a fill that settles during the scan is reported as nowhere;
  an older record of the same path decides;
  the per-thread CPU sum can go down;
  a zombie counts as alive).
  Test code:
  **cleared for the next pass at `8182b750e7`**;
  author's third run queued for the five.
- **The stop of a stopped push** (`944eacedc7`),
  9 of 9 files,
  one blocker,
  reproduced:
  the warning moved out of the stop is said by each caller afterwards through the same blocking write,
  so the caller waits for good instead.
  That is the wider subject another run owns
  (a write to a pipe its caller does not drain);
  a note with the review's place went to that run's inbox,
  and **this branch waits for that run's door** and gets no run of its own until then.
- **The checkout migration** (`cd7206407c`),
  14 of 14 files,
  four things,
  three reproduced as tests:
  a destination written in place during the copy is overwritten
  (identity is device and inode alone);
  a source path replaced during the copy is deleted with the old tree;
  a second run does not read the list of entries left out and deletes the only copy;
  and the stated window between comparison and rename.
  Author's third run queued fifth.
- **The commit service the wrapper starts itself** (`567ae37198`),
  61 files read where the queue line counted 78,
  and **nothing built or run**:
  it clears nothing.
  Five claims by reading
  (a sweep of a stopped worktree deleting a new service's journal;
  two writers of the real-Git record leaving a mixed path;
  the manager fallback killing another command's service;
  a number reused between the identity check and `kill`;
  a two-second hand-over bound applied after the ten-second start).
  **Deferred,
  and why**:
  the author's twelfth run is going;
  the five go to it as claims,
  a control first for each,
  when that run has ended,
  with the seventeen files the review's list left out named.
- **The review brief's coverage** (`22f715b325`),
  21 of 21 files,
  four things reproduced,
  each a way the command says "covered" or exits 0 with a change unreviewed
  (the merge log asked of the moving name;
  an existing folder answered as nothing to review;
  a path with a line break dropped;
  completion lines quoted in a code fence taken for the review's own).
  Author's sixth run queued.
- **mpm-shadow's install that removes no version** (`acc855a2f3`),
  27 of 27 files,
  built,
  four things reproduced
  (recovery deletes before it honours a lock it could not read;
  recovery follows a link at a tool's folder out of the store;
  the recovery marker's write empties a file through a link;
  a stale claim's clearing unlinks a live one).
  Author's sixth run queued.
- **mpm-shadow's removal of old versions** (`eb8eb4f3c0`),
  15 files,
  four things,
  three reproduced
  (a Cargo package id with `..` deletes outside the store;
  a current lock that went leaves a loaded pin unprotected;
  output cut at the ceiling returned as success;
  and `current` repointed between the last look and the deletion,
  by reading).
  Author's fifth run queued.

###### The sixteen authors

- Thirteen answers have their review queued at the tip Git names now:
  the drawn shadow tree `7cf716d791`
  (the fix for the commit with the empty tree;
  first after the pass's repair),
  the masking `feb531cd46`,
  the push of a branch that is not checked out `7aef6368e7`,
  the commit behind the service's writes `4aaaa51c56`,
  the killed-Git lock `412fb03192`,
  the discarding guard `f2b308d075`,
  the add that never skips `e0064f633d`,
  the renamed subvolume `2e6fe78702`,
  the brief writer for tests `58c53b167b`
  (it built "one folder,
  one maker,
  no takeover"),
  the brief writer for every kind `0b12de46fc`,
  the silent tool command `79ef7325d6`,
  the empty last answer `d525bcf531`,
  and mpm-shadow's stale launchers `0b83194a4a`.
- **Deferred until pass 54 is in `main`,
  and why**:
  four branches the pass carries have follow-up commits of doc sentences or test code after the tip it merged
  (the Git-version author `b8ad219841`,
  the file holder `12942c99dd`,
  the long runtime directory `ac8e10f27a`,
  the address-space controls `aee5c756a2`).
  Against `main` today each range is the whole branch;
  once the pass is merged each is its follow-up alone,
  and their reviews are queued then.
- **Deferred to the discarding guard's author after its review**:
  the owner's answer on the folder of saved copies
  (a trigger for the sweep),
  as a thing of its own.
- **Pass 55**,
  queued when pass 54 is merged:
  the shared wait of the binary controls at `e12b36fd81`
  (the owner's "Merge now,
  fix after") and the three gate controls at `8182b750e7`.
  Both change the binary suite's own support,
  so the whole binary suite decides.
- Read at 16:28:
  the review of pass 54's repair is going
  (its folder holds `logs/`);
  the queue holds 78 entries.

##### Two hours with a question open: the owner's two answers, pass 54 reported fit and its repair in review, a run ended inside a named pipe, and another run's edits found in the main checkout (2026-11-15T16:22:30-05:00)

Not final and not approved:
what happened while a question stood with the owner,
what the coordinating session did on the answers,
and what it still owes.

- **A gap of this session's,
  said plainly.**
  The question tool was called at about 14:01 and answered at about 16:15.
  In between the session did nothing:
  no run that ended was read,
  no review routed,
  no round check run.
  27 runs ended in that time
  (10 reviews,
  16 authors and the pass);
  the queue went from 85 entries to 58 as the filling unit started what stood in it.
  Each of the 27 is read and routed in the sections that follow this one.
- **The owner's two answers** are under "Owner decisions in force",
  "Answers of the afternoon":
  the shared wait of the binary controls goes into a pass at `e12b36fd81` with its fix following
  ("Merge now,
  fix after");
  the folder of earlier saved copies keeps being swept,
  on another trigger
  ("Sweep on another trigger").
  The first withdraws this session's hold of 14:00:27.
  Its author's second run,
  queued then with a brief that says the branch waits,
  had begun before the answer came;
  its report is read against the answer and not against the brief's framing.
  The second goes to the discarding guard's author after the run it is in or has ended,
  as a thing of its own.
- **Integration pass 54,
  second round**,
  ended 15:15:26 at `fd4cdfa059`,
  which holds `main` at `2bb2c9b8ae` and which `origin` holds:
  **fit to be released,
  by its own account.**
  - The repair is one commit,
    `e80ef39149`,
    six files,
    20 lines in and 19 out:
    `EXIT_NO_WORKER` stands in `service/service_runtime_build_report.rs`,
    beside the words a task that cannot get a worker ends the service with;
    the three servers import it from there;
    the guard control is not edited and passes alone and in the suite.
  - The long runtime directory's controls are merged at `394ae7444a`.
    The two modules of the runtime directory's length pass with a home of 10,
    22 and 61 bytes,
    25 of 25 each:
    the knife edge is gone.
  - The whole library suite once:
    7,929 of 7,929.
    The whole binary suite once:
    1,214 of 1,218.
    The four:
    the two `cli-git-lock-holders` controls of the gate's list,
    which fail alone too;
    `subvolume::the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree`,
    suite only,
    as in round one;
    and `package_repair::pnpm_runs_after_the_snapshot_rung`,
    new this round,
    which passes alone and with its module and reads the service's work without waiting for it
    (the same family as the gate's `quiet_runs_the_repair…`).
  - **Before the merge**:
    the repair is code that is not a test,
    so its commit has a review of its own,
    queued first at 16:21:35
    (the commit's diff of 121 lines,
    six files to read,
    the control run unchanged and with a reach into `service_main` planted).
    The coordinating session read the diff as well and found a constant moved with its value and nothing else;
    that is a second pass by the same vendor and not the review.
    `main` holds nothing in the wrapper that the tip lacks
    (measured 16:21).
- **A run sat for 157 minutes in the open of a named pipe.**
  `wrapper-write-to-a-pipe-its-caller-does-not-drain-never-holds-up-another-command-1`:
  its tool command's inner shell,
  process 2151762,
  stood in the kernel's `wait_for_partner` with `/dev/null` as its input and no child.
  The session sent it `SIGTERM` at 16:20:53
  (a first try at 16:20:44 with the shell's own `kill` and a long option failed and sent nothing),
  and put a note into the run's inbox.
  The note was delivered nine seconds before the signal went out and says the signal was sent;
  it is true as of 16:20:53.
- **A going run's edits stand in the main checkout.**
  `gate-script-unit-test-builds-its-throwaway-checkout-without-the-installed-wrapper-1` wrote five changed files and one new file under `package/git-policy/cli/bin/` there between 16:04 and 16:18,
  so the main checkout shows twelve changed files where six are usual.
  They are the run's work and were not touched;
  a note in its inbox asks it to take them into its worktree and put those six paths back,
  and to say how its paths came to point there.
  Every Pi unit runs the driver from the main checkout;
  these six files are tests and test support of the wrapper's `bin/` and no unit loads them.
- Read at 16:19:31:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 13:58;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  19 runs going,
  one silent for twenty minutes or more
  (the one named);
  the probe's last three readings at level 20 are in its file with no slow pair.

##### A test harness that could signal a number no longer its own is held back although it is test code; the driver's silent command has one finding; mpm-shadow's removal answers all five (2026-11-15T14:00:27-05:00)

Not final and not approved:
what two reviews and one author report,
how the coordinating session weighed it,
and what it queued.

- **The shared wait of the binary controls** (`e12b36fd81`),
  its first review,
  ended 13:55:21,
  2 of 2 files,
  two things:
  - the inner `timeout` and the harness's wait carry one deadline,
    and where the inner one fires first its `SIGKILL` is classified as the command ending by itself
    (reproduced with the parent held back 100 ms);
  - the kill at the bound goes to the child's number after the waiter thread may have reaped it,
    so a process group that was given that number meanwhile is killed instead
    (by reading).
- **Weighed,
  and an adoption open to veto**:
  this branch is test support,
  and by the owner's answer of 2026-11-15 a finding in test code does not hold a wrapper branch.
  The second finding is held back all the same,
  by this session's reading:
  the harness runs on the host beside every other agent's processes of the same account,
  and a `SIGKILL` to a number that may have a new owner is the thing the rule added at `1b899ad61c` forbids a run to do
  (a run signals only a process it started).
  Measured on `main`:
  its wait has no `process_group(0)`,
  no raw `kill` and no `recv_timeout`
  (it asks the supervisor for a kill by child),
  so the gap is this branch's and `main` does not carry it.
  The author's second run is queued ninth:
  one ending known from who ended it;
  a signal sent only while the child is held unreaped,
  through a `pidfd`.
- **The driver's tool command that says nothing** (`292331333a`),
  its second review,
  ended 13:54:38,
  the nine code files and the whole diff
  (the three files of the range its list left out are stand-ins for tests),
  one thing,
  reproduced:
  the new end `silent-command-unanswered` is counted as evidence of how long work takes,
  so hours of silence would move the limit that says when a run is overdue.
  The author's report had called the omission deliberate and gave no reason.
  Its third run is queued eighth:
  the reason;
  and every end saying,
  where the ends are declared,
  whether its length is the length of work,
  so that a new end cannot be forgotten.
- **mpm-shadow's removal of old versions**,
  its author's fourth run,
  ended 13:58:14 at `eb8eb4f3c0`:
  all five findings of the ninth review reproduced and answered.
  One reader of names strips removal and deletion prefixes any number deep;
  recovery asks the locks before it is handed anything,
  and keeps a deletion when any lock could not be read;
  a request's deadline is a ceiling with its reason,
  so the compiler found all nine call sites
  (one hour for a step,
  sixty seconds for a worktree listing,
  each with what it was sized on);
  the bounded wait no longer joins its readers.
  Six controls failing first,
  five cut-outs each failing without its fix;
  878 tests pass;
  cost inside the spread.
  It too says the machine is under a CPU budget with power-saver,
  which it was not
  (the section of 13:45:24).
  Its review is queued tenth
  (`main...eb8eb4f3c0`,
  15 code files that are not tests).
- Read at 13:58:54:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 13:51;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  19 runs going,
  none silent for twenty minutes.

##### Measured: no commit lands while its wrapper fails under an address-space limit; the landing that never waits and the lock-holders folder answer their reviews, and both go to review (2026-11-15T13:52:18-05:00)

Not final and not approved:
what three authors report,
how the coordinating session weighed it,
what it queued,
and one thing it deferred.

- **The open question of 12:02:14 is answered by measurement.**
  The address-space controls' author,
  seventh run,
  ended 13:50:13 at `aee5c756a2`,
  read the branch's commit count before and after the limited attempt and before the recovery,
  two rounds at each room,
  with the search answering 50 MiB:
  at 42,
  44,
  47,
  48 and 49 MiB the count stayed at one and the service answered nothing;
  at 50,
  51 and 56 MiB the commit landed and the wrapper returned success.
  **No commit landed while its wrapper failed,
  at any room tried.**
  The `outcome=landed` both earlier reviews read was the recovery's.
  What stands for the owner is the other half:
  below the boundary the wrapper ends on `SIGSEGV` (42 and 44),
  on exit status 127 (47 and 48) or on `SIGABRT` (49),
  with nothing landed and the repository recoverable.
  The control now keeps the two facts apart
  (`returned_success` from the wrapper's exit;
  `landed` from the commit count),
  and labels the limited attempt's log apart from the recovery's.
  One test file;
  16 of 16 `fault_limits::` controls pass.
  **Its review is deferred,
  and why**:
  the range against `main` still holds the whole branch,
  which pass 54 brings in at `d2ff69077b`;
  once that is merged the same range is these two commits alone,
  and it is queued then.
  Its report says its checks ran "on the budgeted,
  power-saver CPU";
  neither was in force
  (the section of 13:45:24).
- **The landing that never waits**,
  its author's fifth run,
  ended 13:47:12 at `dbee36149c`:
  all four claims held,
  all four the branch's own and none `main`'s.
  Three have a control that failed first:
  a prewarm record naming a folder the wrapper did not stage is refused before anything is read or removed;
  dropping a child that leads no group ends every process it started,
  read before the leader is signalled;
  a routing retry waits for a place and not for silence
  (`none_alive` is deleted).
  The fourth,
  `ServiceGoneUnconfirmed` skipping the landed look,
  is fixed by one match with no catch-all over all 38 failures,
  and **has no control**,
  which the author names as the round's gap.
  A landing costs the same
  (paired median −1.2 ms of 56,
  inside the spread).
  Its review is queued second
  (`main...dbee36149c`,
  47 files listed),
  with paragraphs asking the reviewer to drive that fourth case through a real client and service,
  and to say whether "every process the child started" can name one it did not.
  Passes 29 and 34 wait on that review.
- **The lock-holders folder**,
  its author's sixth run,
  ended 13:47:50 at `551084db3c`:
  the review's five findings answered,
  each control shown failing with its fix out
  (a linked `refs` root is not walked;
  a record that cannot name a Git that has already become Git does not fail the command;
  a link or a named pipe at the record's path fails the start before a Git runs;
  nothing between `fork` and `exec` allocates,
  held by a source control of its own).
  Asked to run the linked-`refs` case against `main`,
  it says `main` has neither the first nor the second finding in the review's shapes,
  and has the same window between spawning and naming for the third.
  No measurable cost
  (a commit 59.5 against 60.0 ms).
  1,017 of 1,017 tests of its modules.
  Its review is queued sixth
  (`main...551084db3c`,
  20 code files that are not tests).
  It is what answers the two `cli-git-lock-holders` controls that still fail in the gate and in pass 54.
- Read at 13:51:33:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 13:42;
  no launcher had outlived a run
  (one review's launcher printed "not understood",
  which a review's launcher does);
  no process worked inside a worktree whose run was not going;
  19 runs going,
  none silent for twenty minutes.

##### Integration pass 54 is not fit as it stood, for one guard control; it goes on with the repair and one more branch, and no release is made; three authors report (2026-11-15T13:45:24-05:00)

Not final and not approved:
what one pass and three authors report,
how the coordinating session weighed it,
and what it queued.

- **Integration pass 54**,
  ended 13:38:08 at `dc735adcc2`,
  which holds `main` at `6c352a0ca2` and which `origin` holds.
  Its own answer:
  **not fit to be released as it stands,
  for one thing.**
  - The three branches went in at the named commits with no conflict.
    Build,
    both test compiles and Clippy are green after each merge;
    the two guard modules pass,
    26 of 26;
    each branch's own controls pass by name.
  - The whole library suite once at four CPUs:
    7,922 of 7,923.
    The one,
    alone as well:
    `service::service_main::tests::the_service_setup_and_its_words_are_used_only_by_the_service_mode`.
    The address-space branch put the constant `EXIT_NO_WORKER` into `service_main` and three server files import it from there,
    and that control allows `service_main::` in `main.rs` alone.
    It is not among the gate's sixteen,
    and the branch's reviews read those lines and did not run that control.
  - The whole binary suite once:
    1,215 of 1,218.
    Two are the `cli-git-lock-holders` controls of the gate's list,
    which fail alone too;
    the third,
    `subvolume::the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree`,
    fails in the suite and passes alone,
    stopped by a lock-holder record another wrapper process wrote into `.git` while the control copied it.
  - Of the gate's sixteen,
    fourteen pass at this tip.
  - Noticed by the pass and kept:
    eleven controls of the runtime-directory length pass with a home of ten bytes and fail with one of twelve;
    `bin/native-gate-main-tip.unit.test.ts` cannot pass where `git` is the wrapper and no user manager answers;
    the push trigger declined the pass's merge commits for a branch with no upstream.
- **Weighed,
  and what was queued first in the queue**:
  no merge and no release from `dc735adcc2`.
  The pass goes on with its own agent,
  still as one thing,
  this branch fit to be released:
  - the repair is the pass's first way and not its second:
    the constant leaves the setup module for one the servers may use,
    and the guard control is not edited.
    A guard is not loosened without a decision that it should be,
    and an allow-list entry would make the next reach into `service_main` easier.
  - one more branch comes in at `394ae7444a`,
    the long runtime directory's controls,
    cleared at 13:08;
    it is also what answers the knife edge of the home's length that the pass noticed.
    **This replaces the pass 55 that the section of 13:08:01 deferred**:
    one round of the suites carries both.
  - then both whole suites once more,
    since the wrapper's source changes.
  A review of the repair's commits is owed before the merge
  (a change to code that is not a test),
  and is queued when the pass reports its tip.
- **The landed removal**,
  its author's sixteenth run,
  ended 13:42:06 at `d351b65746`:
  an annotated tag,
  a tree or a blob that only a dying name holds now keeps the worktree,
  whether the name is a per-worktree reference,
  a reflog or the detached `HEAD`;
  a reference is read holding its own object and not the commit it peels to.
  A walk of 21 rows;
  two plants shown failing;
  it found and fixed a defect of its own first version.
  Cost against its last tip:
  a paired median of 5.5 ms inside a spread of hundreds.
  Its review is queued third
  (`main...d351b65746`,
  22 code files that are not tests);
  when clean,
  a pass,
  then the removal guard's author is resumed.
- **The discarding guard**,
  its author's second run,
  ended 13:40:28 at `a669f1723c`:
  the owner's two decisions are built.
  Every `!` alias is forwarded;
  a forced clean deletes a nested repository and logs it,
  with no copy;
  the SPEC states the hole once for both guards.
  The folder of earlier saved copies is no longer swept,
  because the sweep's only trigger was a save
  (a question for the owner,
  kept).
  A forced clean costs 27 to 33 ms on the branch where `main` takes 17 to 20,
  "cause unfound".
  **The third run deferred at 12:58 is now queued**,
  fifth:
  the two findings of the review that stand
  (a path the guard cannot place is never "no path";
  a write outside the worktree is guarded where it lies),
  a walk of every path spelling against real Git,
  and the ten milliseconds split by steps.
- **The review brief that says what the change under review is**,
  its author's fifth run,
  ended 13:39:09 at `22f715b325`:
  one generation pinned to a commit whatever the integration branch does between two questions,
  and a review folder written whole or not at all,
  never into a folder that is there.
  201 suites pass.
  Its review is queued tenth
  (`main...22f715b325`,
  21 code files that are not tests).
  Its two open questions meet the tests branch's takeover,
  whose author was asked at 12:39 whether a takeover is needed at all;
  the answer to both comes from that run.
- **Two reports this round name a power-saver profile or a CPU budget as still in force.**
  Measured at about 13:45:
  the profile is `balanced`,
  and `cpu.max` of `app.slice` and of `background.slice` under the user manager reads `max`;
  no unit of the temperature hold is active.
  The hold ended at 10:45:27.
  A timing in a report that leans on it is read as unexplained.
- Read at 13:42:40:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 13:35;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  18 runs going,
  none silent for twenty minutes.

##### The checkout migration answers its review: it places without ever replacing, and says which of its two halves its controls hold; its review is queued (2026-11-15T13:36:13-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The checkout migration that does not refuse its own repository**,
  its author's second run,
  ended 13:31:16 at `cd7206407c`
  (its merge of `main`,
  `8086ad59d2`,
  is inside that tip):
  the review's three findings answered.
  An entry that was another kind of thing when the carry reached it is counted and named,
  and `--remove-old` refuses while any such entry stands.
  A file is placed at a free name with `renameat2(RENAME_NOREPLACE)` and never replaces;
  an entry the pass saw is replaced only while the name still holds that very object;
  a filesystem without the call refuses.
  Each notice's reader says which first lines it accepts,
  and the classifier takes them from there.
- **What it says against itself**,
  kept here because a review should hold it:
  with the classifier half of the first fix taken out,
  all four controls still passed,
  so the copy path is what the controls hold and the classifier is a second net no control fails for;
  and a window between the comparison and the replacing remains,
  stated in the module's doc with the reason an exchange cannot close it.
- Cost:
  20,000 files in 200 folders,
  the real command,
  both arms alternating:
  median ratio 1.027,
  inside one arm's own spread
  (4.12 to 10.64 s unchanged).
  406 of 406 tests of the modules it changed,
  5 of 5 binary migration controls,
  Clippy clean.
- Its review is queued ninth
  (`main...cd7206407c`,
  14 code files that are not tests).
- Read at 13:35:53:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 13:15;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes;
  integration pass 54 is one of them.

##### The commit service the wrapper starts itself has `main` merged in, with twenty-six suite failures put down to the machine; it gets a review and a run for the measured cause; the driver's brief writer goes back with two findings (2026-11-15T13:17:41-05:00)

Not final and not approved:
what one author and one review report,
how the coordinating session weighed it,
and what it queued.

- **The commit service that the wrapper starts itself and that needs no service manager**,
  its author's eleventh run,
  ended 13:11:15 at `567ae37198`,
  with `main` wholly merged
  (fifteen conflicts,
  each resolved by reading both sides).
  `main`'s manager watch is gone with the manager,
  `zbus` with it,
  and the controls that assert what a manager said are removed or rewritten;
  the control `service_no_manager::a_commit_with_no_service_manager_stops_plainly_and_changes_nothing` now asserts that the commit is made.
  The library suite once:
  7,810 of 7,811,
  the one its own and fixed after.
  The binary suite once:
  1,169 of 1,196,
  27 failed,
  of which 26 are not among the gate's standing names;
  four failed alone and were rewritten or removed,
  and the report puts the rest down to the fixture's readiness wait,
  its 120-second bound,
  or memory "under the power-saver budget".
  The review's five scripts were not run again after the merge.
- **Weighed**:
  - A test that passes alone and fails in its suite has a cause until it is measured,
    and the machine is not one.
    The power-saver profile ended at 10:45:27,
    and this branch changes how a service is started,
    so a readiness wait that runs out is where a defect of its own would show.
    The author's twelfth run is queued tenth for the merged tip's evidence alone:
    the binary suite once at its tip and once at `main` the gate's way,
    compared by name,
    a cause from its own output for every name that differs;
    the five scripts again.
  - It is also asked to say,
    building nothing,
    whether the wrapper at this tip uses a manager anywhere when there is one,
    and what a machine running the installed release under its `cli-git@.service` units does at the first commit after this branch is installed.
    The record
    (section "The owner adds to the systemd answer")
    says the service needs no manager and uses one only as an enhancement;
    the author's report of 2026-11-13 counted that enhancement among what kept the branch from a merge,
    and this merge removes the manager's code.
    **Whether that is what was decided is not this session's to settle**;
    the answer goes to the owner with the facts.
  - A review of the whole range at the merged tip is queued eleventh
    (`main...567ae37198`,
    78 code files that are not tests),
    beside the author's run and not after it,
    since what it reads is the code and not the suite.
    Its count of files read is held against 78 when it reports.
- **The driver's brief writer for every kind of code file** (`2b6532d992`),
  its fourth review,
  ended 13:12:52,
  11 of 11 files,
  two things,
  each reproduced with real Git history and a passing control beside it:
  a branch that deletes a code file and changes its test gets a brief that says the change is to tests alone,
  because removed paths are filtered out before the kind of a change is decided;
  and a file name shown with escapes that also holds an apostrophe cannot be read back as the brief says.
  The author's fifth run is queued ninth:
  the kind of a change from every path the range touches whatever was done to it;
  a spelling a shell gives back byte for byte,
  held by a round trip.
- Read at 13:15:27:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 13:06;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### The long runtime directory's controls are cleared for the next pass with one finding in a test helper; the stop of a stopped push now writes nothing on its path, and its review is queued (2026-11-15T13:08:01-05:00)

Not final and not approved:
what one review and one author report,
how the coordinating session weighed it,
what it queued,
and one thing it deferred.

- **The long runtime directory's controls** (`394ae7444a`),
  their third review,
  ended 13:01:58,
  of the whole range against `main`.
  One finding,
  in a test helper:
  `a_link_past_the_path_limit` leaves out the separator and lands its link two bytes past the limit where it says one
  (shown with the real control under `strace`:
  42 bytes against a longest of 40),
  and its control asserts only the side.
  The review ran the package's check and every control of the four touched modules under a short home and a 200-byte one;
  all passed.
- **Coverage,
  held against the range**:
  the range changes 14 files,
  all of them tests,
  test support,
  the README,
  and two files of the gate's tooling.
  The review read the whole diff and five support files in full;
  the queue line counted six,
  and the sixth is `testing/test_support.rs`
  (5 lines changed),
  whose 19 controls the review ran.
  The two tooling files were read here:
  one is a comment,
  the other adds `SPEC.md` to the list of files the gate's image carries,
  which a control reads.
  **No file of the wrapper that is not a test changes.**
- **Weighed**:
  by the owner's answer of 2026-11-15
  (open findings in test code do not hold a wrapper branch) the branch is cleared for the next pass at `394ae7444a`.
  It is what answers six of the sixteen failures of the gate on `0.6.1-alpha.42`.
  The author's fourth run is queued thirteenth for the helper,
  and for an assertion of the made length in every helper that builds a path to a stated length.
- **Deferred,
  and why**:
  integration pass 55 is not queued yet.
  Pass 54 is still going,
  and a pass is merged only when `main` holds nothing in the wrapper that its tip lacks;
  a pass 55 started before 54 is in `main` would have to be done again.
  It is queued when pass 54 is merged,
  with this branch and whatever a review has cleared by then.
- **The stop of a stopped push**,
  its author's fourth run,
  ended 13:02:43 at `944eacedc7`:
  nothing on the path of a stop writes any more.
  The owed line,
  the sweep's notice and the refused-spawn note are returned as words,
  and whoever asked for the stop says them after the push's place is given back.
  The control
  (a standard error nobody drains) fails in 30 s with the write put back and passes in under half a second without;
  the cost of a stop is the same with a full and with a drained pipe
  (medians 221.5 ms both,
  eight rounds interleaved).
  Its review is queued seventh
  (`main...944eacedc7`,
  9 code files that are not tests).
- Read at 13:06:37:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 13:01;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### The third of the three gate controls is settled: its failure was the control's own, like the other two, and the machine's memory is excluded; its review is queued (2026-11-15T13:01:41-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The three controls that failed for the first time in a gate**,
  their author's second run,
  ended 12:57:01 at `8182b750e7`
  (its merge of `main`,
  `a93d20e344`,
  is inside that tip).
  The third control,
  which the first run could not reproduce,
  is reproduced and explained:
  the control read what a filling's clean had displaced while the filling still ran,
  because its wait counted records standing in `pending`,
  `claimed` and `recovering` and a filling the drain runs stands in `held`;
  the control's own teardown then ended the clean with `SIGKILL`,
  which is the "stopped by signal 9" line the gate printed.
  With a clean made to take eight seconds,
  the reader that did not wait failed two runs of three.
  The reader now waits while the record stands in any of the four states,
  and the control's failure says where the record stands and what the service said.
  **This corrects the first run's report**,
  which left the machine's memory as a possible cause.
  It found no fault in `package_repair_cargo_lock.rs`.
  102 of 102 tests of the three controls' modules pass in the newest gate image;
  Clippy is clean.
- Its review is queued eleventh
  (`main...8182b750e7`,
  3 code files that are not tests).
- Read at 13:01:18:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 12:54;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### Four wrapper reviews at once: the fix for the empty-tree commit leaves a door open, the push branch loses its repair record six ways, and two guards are stepped around; three authors go back and one waits for its run to end (2026-11-15T12:58:11-05:00)

Not final and not approved:
what four reviews and one author report,
how the coordinating session weighed them,
what it queued,
and one thing it deferred.

- **The drawn shadow tree,
  which carries the fix for the commit with the empty tree** (`5db0fbc6e9`),
  its seventh review,
  ended 12:50:22,
  17 of 17 files,
  three things,
  each reproduced in a disposable copy with a pause at one instruction:
  - where the tree that was asked for cannot be captured,
    the expected tree becomes `None` and the guard is skipped,
    so `build_with_git` again hands back a commit with the empty tree
    (the review did not drive the branch update after it);
  - a scratch tree whose removal already owns the claim is handed out for use;
  - the pool's sweep lets its claim go before it removes,
    and a live fill loses its staging tree.
  **So the next pass does not carry this branch**,
  and `main` with the installed release keeps the window its author showed.
  Counted again at 12:58:11:
  of 201 commits on every ref since 08:20 today,
  none has the empty tree.
  The author's eighth run is queued first:
  "could not tell" is never "nothing to check" (one answer with three cases,
  and a build whose scratch went is built again);
  one function removes a tree for all three sweeps;
  a control that removes the scratch at each instruction of a build.
- **The push of a branch that is not checked out** (`777c491325`),
  its eighth review,
  ended 12:51:39,
  21 of 21 files,
  eight things,
  each reproduced against real disposable repositories.
  The record that promises a checkout's repair is deleted when the branch moved on,
  when a read failed,
  when a patch failed,
  and when a cleanup was refused;
  two commands take over one dead repair owner;
  the fast-forward in another worktree runs although its record could not be written;
  the startup gate names paths that still hold the old tip and clears the commit;
  one query has no ceiling in all.
  After seven of them a later commit records an older tree over a merge.
  The author's tenth run is queued fourth,
  with four of the eight put as one sentence
  (a record ends on proof and on nothing else,
  through one function that takes the proof).
  **The author's question for the owner stays open and was not answered in the brief**:
  the gate is asked only to keep the author's own rule
  (a path at the old tip that no person edited is brought forward singly),
  and to say which state is left when that cannot be done inside the bound.
- **The discarding guard** (`2f3e2785ed`),
  its first review of the whole range,
  ended 12:53:06,
  41 files read,
  three things,
  each reproduced with the built executable:
  a forced `git mv` whose destination is an absolute path inside the worktree overwrites an untracked file;
  `git checkout-index --force --prefix=` pointing outside the worktree,
  absolute or with `..`,
  overwrites a file there;
  and a repository put at a path the guard had already saved is deleted with no copy.
  The third rests on the saving aside that the owner's answer of 11:07 removes
  ("Delete and log").
  **Deferred,
  and why**:
  the author's second run,
  for the owner's two decisions,
  is going
  (its branch stands at `186e370de9`),
  and one agent gets one thing.
  The two findings that stand go to the author in a third run when the second has ended,
  with whatever that run's report changes.
- **The add that never skips the Cargo repair** (`edaabb664f`),
  its tenth review,
  ended 12:54:29,
  13 of 13 files.
  **It built and ran nothing of the package**:
  two things by reading
  (a fallback target recorded as the usual one,
  so recovery deletes another command's folder;
  a worktree removed and made again at one path gives two owners two lease files for the same names),
  and one with Cargo's own behaviour shown
  (full metadata fails offline where the clean succeeds).
  They go back as claims,
  a control first for each.
  The author's eleventh run is queued sixth.
- **The shared wait of the binary controls**,
  a fresh run,
  ended 12:50:50 at `e12b36fd81`:
  the wait keeps a bound of its own and says how a command ended;
  the whole binary suite before and after,
  compared by name,
  differs in one control that went from failing to passing and in five new ones.
  Its review is queued tenth
  (`main...e12b36fd81`,
  2 code files that are not tests).
- Read at 12:54:58:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 12:49;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes;
  integration pass 54 is one of them.

##### The commit that does not wait behind the service's writes: its review finds the slow work arrived on the runtime's only worker, and a withdrawal one service cannot see; the author goes back (2026-11-15T12:51:15-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The commit that does not wait behind the service's writes** (`c024c12583`),
  its second review,
  ended 12:43:18,
  of the whole range against `main`:
  11 of 11 files and the whole diff,
  three things,
  two reproduced by building the branch in a disposable copy and running a control,
  one by reading.
  - A second live service of one journal answers `Withdrawn` for a request the first is landing,
    because the decision that a service holds a request moved from a file in the journal into that service's memory
    (reproduced).
  - The wait for the restored journal now stands on the runtime's only worker,
    so a client that connects meanwhile gets no greeting
    (reproduced);
    with the 60-second ceiling that outlasts the client's five seconds of silence
    (by reading).
  - The write of the watch note stands on the same worker with no bound
    (by reading).
- **Read on `main`**:
  `service_server.rs` calls `restored_within` at line 350 and `started_watch.remember` at line 356,
  on the serving thread by the review's account;
  the branch moved them into a task of the runtime.
  All three are the branch's own.
- **The records that bear on it**
  (searched in `doc/decision/` and `doc/planning/` before the brief was written):
  `doc/planning/git-policy-cli-full-tokio.md`,
  lines 885 to 897
  (blocking calls run on the blocking pool,
  "never on a worker",
  bounded by a watcher);
  `doc/planning/cli-git-resident-service.md`,
  lines 348 to 357 and 718 to 724
  (production runs one service per journal;
  a development run and the binary controls give several services one journal,
  which the journal is built to carry).
- **Weighed**:
  all three go back.
  Two are one thing,
  no call that can block stands on a runtime worker,
  asked for as one door and a source guard;
  for the first the author chooses between a decision every service of the journal can read
  (an exclusive create,
  no lock) and an answer that is true when a service cannot know,
  and shows the cost against last round's measurement.
  Its third run is queued seventh.
  The release that was to carry this branch's faster start waits on it
  (the slow start of `0.6.1-alpha.41`).
- Read at 12:49:56:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 12:42;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### The driver's launcher that ends with its run: eight reproduced findings, three its own and five the queue's, which a second branch also carries; each goes to one run (2026-11-15T12:44:42-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
what it queued,
and one check of the queue this machine runs on.

- **The launcher that ends when its run has ended** (`090e416990`),
  its first review of the whole range,
  ended 12:38:13,
  35 of 35 files,
  eight things,
  each reproduced with the branch's source in disposable state
  (the manager through the code's own seam,
  one with a real child process).
- **Five are the queue's**,
  in three files the range adds
  (`filling-free-places-from-a-queue.ts`,
  `queue-of-runs.ts`,
  `settling-the-starts-a-filling-watches.ts`):
  a filling with an old snapshot deletes a set-aside record another filling just wrote,
  and the entry is then nowhere;
  two writers each rename a whole copy over the queue and one insertion is lost;
  a filling takes out by name whatever now stands under it,
  a corrected entry included;
  two fillings both start one entry;
  recovery drops the record of a batch that is still active and a second is started.
- **Three are the launcher's**:
  an old summary of an earlier attempt hides a new launcher before its unit exists,
  so a second gate answers `start` for a name a live launcher holds;
  a start that gave up at its deadline is set aside and not put back,
  because the reason is read from the last line a batch printed;
  and the timeout of a resumed launcher sends `SIGTERM` and goes on waiting,
  so a launcher that ignores it holds its caller for good.
- **Measured before weighing**:
  `main` holds `going-runs.ts` and `run-command.ts` and none of the three queue files;
  this range adds them;
  the queue filling's branch
  (`a634fbf060`) adds them too and is not inside this one.
  Two branches cannot both bring those files to `main`.
- **Weighed**:
  one thing to one run.
  The launcher's author goes back for its three
  (third run,
  queued tenth),
  told to build nothing for the five and to say first where its three queue files came from and what its subject needs of them.
  The five were appended as sightings to the brief of the queued fresh run that builds the claim before a start
  (it had not begun),
  with the review folder to read.
- **Corrected 2026-11-15T12:49:19-05:00,
  after a second reader of this session's work asked what had been measured**.
  Two things in this section were written from an ancestry check and a guessed name,
  and one of them was wrong:
  - "The queue filling's branch adds them too" held for two of the three files.
    Measured:
    `a634fbf060` holds `filling-free-places-from-a-queue.ts` and `queue-of-runs.ts`,
    and neither `settling-the-starts-a-filling-watches.ts` nor `start-of-a-queue-entry-the-filling-watches.ts`,
    which stand on the launcher's branch alone.
    The two branches part at `df2ef53f69`,
    where neither queue file exists,
    so each added the two on its own side.
  - So the split is **four and four**,
    not three and five.
    The recovery that drops an active batch's record is in a file of the launcher's own and is its author's,
    and the launcher's brief as first written told its author to build nothing in a file its own second finding has to change.
    Both briefs were corrected before either run began
    (no run folder of the launcher's third run;
    one queue entry still carries the claims brief,
    which is what "it had not begun" should have rested on).
  - Looked at on `main`:
    its `going-runs.ts` has none of the words `runEnded`,
    `summary.json` or `stillGoing`,
    and its `run-command.ts` passes `killSignal: 'SIGKILL'` with its timeout.
    By those words the old-summary and the timeout findings are this range's own
    and the driver that runs every Pi unit today does not carry them;
    the author is asked to say so for each of its four.
  - The look at the scratch queue now covers both halves:
    no entry of the eight was lost,
    and no name stands twice in the queue file.
- **The queue this machine runs on is written the same way**:
  the scratch put script renames a whole copy over the queue file and takes no lock,
  and the filling unit writes the same file.
  Checked at 12:45:19 for the eight entries queued since 12:01:
  each is in the queue under its name or has a run folder;
  none is lost.
  That is one look and no proof against the next;
  the package's claim design is what removes it,
  and until then a queued entry is looked for again when its turn does not come.
- Read at 12:42:50:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 12:38;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### The driver's takeover of a review folder fails its eighth review with two more orders of steps, and the author is asked whether a takeover is needed at all; mpm-shadow's install branch answers (2026-11-15T12:39:01-05:00)

Not final and not approved:
what one review and one author report,
how the coordinating session weighed it,
and what it queued.

- **The brief writer for a change to tests alone** (`baed9b0a1b`),
  its eighth review,
  ended 12:33:21,
  18 of 18 files and the whole diff,
  two things,
  both reproduced by driving the branch's functions with one step held:
  a slower taker's rename moves aside the ticket a faster taker has just made,
  so two starts hold the one ticket and the slower can remove the faster's owner record;
  and an "inactive" answer of the service manager,
  taken before the look at the dead owner,
  is used again after the review's unit became active.
- **Weighed**:
  both go back,
  and with them a question the count of rounds raises.
  The takeover is a lock built from renames with a liveness judgement in its middle,
  and each of the last reviews found one more order of its steps.
  The repository's rule is lock-free first:
  an exclusive create and one owner per item.
  The author is asked to weigh,
  before fixing the two,
  a review folder that is never taken over
  (a start that finds the name taken takes a name of its own beside it,
  and a dead starter's folder is a leftover),
  a suggestion of the coordinating session's and not a requirement,
  against a takeover that is one compare-and-take with the manager asked again at the instant of taking,
  shown by a walk over every pair of steps.
  Its ninth run is queued eighth.
- **mpm-shadow's install that removes no version in use**,
  a fresh run's fifth,
  ended 12:36:57 at `acc855a2f3`:
  the fifth review's findings answered.
  A crate name,
  a version,
  a tool id and a link name that are not one directory name are refused,
  and nothing is removed outside the store;
  a version never claimed keeps its archives through a recovery;
  a zombie is no live holder;
  a process that hides what it runs keeps the version.
  884 of 884 tests pass;
  the cost is inside one arm's spread.
  **Counted on this machine**:
  511 processes of this account,
  11 of which hide what they run,
  so by the rule an install's removals and `prune` keep every version they judge until those 11 end.
  Its three questions for the owner join the kept ones:
  every version kept for the hidden processes or something narrower;
  whether one bad row makes a whole lock unreadable;
  whether a control group around each program is worth the helpers it would end.
  Its review is queued ninth
  (`main...acc855a2f3`,
  27 code files that are not tests).
- Read at 12:38:00:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 12:27;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  19 runs going,
  none silent for twenty minutes.

##### The landing that never waits: its review read the whole range, ran nothing of the package, and makes four claims; the author goes back with a control asked for each (2026-11-15T12:28:14-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The landing never waits** (`7a6504e5b6`),
  its fourth review,
  ended 12:22:42,
  of the whole range against `main`.
  **Coverage**:
  46 files read in full;
  the range changes 47 code files that are not named as tests
  (3 added,
  44 changed),
  and the one the brief did not list is `testing/parallel_test_support.rs`,
  which is test support.
  **It built and ran nothing of the package**;
  one of its four rests on a small program that shows how the operating system behaves,
  and three are read from the code.
  By the reading adopted here,
  such a review clears nothing and its findings are claims that need a control first.
- **The four claims**:
  a prewarm record whose `stagedIn` names an unrelated folder with a base name of the maker's shape has that folder deleted,
  since the cleanup checks the name alone and the decoder takes any path;
  a service gone silent whose withdrawal is unanswered
  (the new `ServiceGoneUnconfirmed`) skips the look at the journal and the branch,
  so a commit that landed is reported as unknown and the command fails;
  a dropped Git child that leads no process group has its helpers left running,
  because the group signal answers `ESRCH`
  (the mechanism is the part that was run);
  and a routing retry waits for no routing look to be alive where one free place would do,
  so a stuck look elsewhere can end a commit as `Unavailable`.
- **Weighed**:
  all four go back as claims.
  For each the author is asked for the control first,
  and then for the fix at the place that makes the next instance impossible,
  or for what stands in the way where the control cannot be made to fail;
  and to say which of the lines `main` holds too.
  Looked at here and no further:
  `main`'s `package_repair_prewarm_job.rs` has no `give_back_the_staged_state`.
  The author's fifth run is queued third.
  **Passes 29 and 34 go on waiting on this branch.**
- Read at 12:27:07:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 12:17;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### The lock a killed Git left: four ways a kill still strands a lock for good, and the author goes back; the driver's silent tool command answers its review (2026-11-15T12:18:13-05:00)

Not final and not approved:
what one review and one author report,
how the coordinating session weighed it,
and what it queued.

- **The lock a killed Git left,
  for a reference lock** (`0fe1e01e9f`),
  its fourth review,
  ended 12:12:41,
  14 of 14 files,
  four things,
  three reproduced with a harness and an unlink interposer and one in part.
  Each ends in a lock nothing clears and a commit that exits 128 on it from then on:
  - a Git killed after it made the lock and before it made its PID file leaves a lock the tracker skipped,
    so no binding was written;
  - a clearance killed between its two unlinks leaves the lock and the binding without the PID file,
    and the binding's reader needs the PID file;
  - the bounded runner watches its Git and never records its start,
    so its bindings prove nothing;
  - past 32 locks of one child the tracker drops the rest silently
    (the truncation is reproduced;
    the later failure is by reading).
- **Weighed**:
  all four go back,
  as one invariant:
  what the wrapper saw
  (a watched child took this lock) is the evidence,
  written whether or not Git got as far as its PID file,
  and with the proof that the child is gone it alone clears;
  every watched start is recorded by the one function that starts it;
  a clearance killed at any instruction is finished by the next command;
  no count drops a lock silently.
  The control asked for is a walk that kills after each step of a take and of a clearance.
  The author's fifth run is queued fifth.
- **The driver's tool command that says nothing**,
  its author's second run,
  ended 12:15:42 at `292331333a`:
  the review's four scripts fail their assertions against the new tip.
  A call is told from another by its `toolCallId`;
  the run ends a silent command only when every call in flight has outlived what it declared;
  each of the abort,
  the settling and the message is done,
  refused or unanswered,
  and a step that got no answer ends the run as `silent-command-unanswered`,
  never `idle`;
  an abort that ended nothing no longer resets the clock.
  Eight controls,
  seven failing at the old tip;
  194 suites pass.
  Its review is queued ninth
  (`main...292331333a`,
  12 code files that are not tests).
- Read at 12:17:12:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 12:08;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  19 runs going,
  none silent for twenty minutes;
  integration pass 54 is one of them.

##### The driver's brief writer for every kind of code file answers its third review; its review is queued (2026-11-15T12:08:39-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The brief writer that reads every kind of code file**,
  its author's fourth run,
  ended 12:03:41 at `2b6532d992`:
  both findings answered.
  One answer per row now feeds the plan,
  the brief's text and the status line;
  a path is under the files to read or under the files left out,
  never both;
  code of an unlisted kind beside a test gets the requirements for code and its notice.
  The table's test now drives `writeReviewBrief` for each of the 64 rows and checks the brief's own text and the line.
  Three controls,
  each failing with its fix out;
  199 suites pass,
  the linter and the type check are clean.
  It did not touch `review-brief.ts` or the template,
  so the coverage branch meets no change of this one there.
  Its review is queued eighth
  (`main...2b6532d992`,
  11 code files that are not tests).
- Read at 12:08:20:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 12:00;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### A correction: nothing shown says a commit landed while its wrapper failed under an address-space limit; the log two reviews and this session read holds the recovery's commit (2026-11-15T12:02:14-05:00)

Not final and not approved:
a claim of the coordinating session's that is withdrawn,
what one review shows,
and what was queued.

- **Withdrawn.**
  The sections of 10:08:02 and 10:53:13 say that,
  with the room planted below the boundary,
  the service landed the commit and the wrapper did not return success,
  and the owner was told at about 11:01 that a wrapper "ended on `SIGSEGV` after the service had already landed the commit".
  That rested on an `outcome=landed` line in the log a failing assertion quoted.
  The review of the changed message,
  ended 11:56:22,
  one of one file,
  the control run unchanged
  (it passed) and planted one mebibyte below the search's answer,
  shows where that line comes from:
  `run_case` runs the recovery,
  which always makes one more commit,
  before it reads the service's log,
  so the log holds both.
  In its planted run the limited attempt's service logged `started`,
  `ready` and `exiting`,
  and no answer;
  the `outcome=landed` is the recovery's.
  **Whether a limited attempt's commit ever lands while its wrapper fails is open.**
  Both earlier sentences carry a correction in place.
- **What stands**:
  the wrapper ended on `SIGSEGV` at 44 MiB in the author's planted run and on `SIGABRT`
  ("memory allocation of 144 bytes failed") at 49 MiB in this review's;
  the repository recovered in both.
  The first review's finding of 10:01,
  that the message said the commit did not land while the log said it had,
  rested on the same combined log,
  and the message it faulted is not shown to have been untrue.
- **The review's two findings**,
  both in the one test file:
  the message now says the quoted log "answers whether a commit landed",
  and that log is the combined one;
  and every other use of `landed` in the file
  (the search's predicate,
  the sweeps' tallies,
  two negative assertions) speaks of a commit while reading the wrapper's exit alone.
- **Queued**,
  seventh:
  the author's seventh run,
  told plainly that last round's message to it rested on a misreading,
  to take the limited attempt's log before the recovery and keep the two apart,
  to make each use of `landed` read the fact it speaks of,
  and to answer the open question with the control itself at both planted rooms.
  The branch is in pass 54 as it stands;
  this is test code and follows it.
- Read at 12:01:00:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 11:56;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### The lock-holders folder's sixth review: the step between `fork` and `exec` keeps the rule against self-invocation, and five things are found around it; the author goes back (2026-11-15T11:57:05-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The lock-holders folder** (`58cd4d9f7c`),
  its sixth review,
  ended 11:51:44,
  17 of 17 files and the whole diff,
  five things,
  four reproduced with a harness that calls the branch's functions,
  one by reading.
- **On the record against self-invocation**,
  which the review's brief asked it to hold the change against:
  **both places keep it**.
  The step between `fork` and `exec` makes a folder,
  reads `/proc/self/stat`,
  writes its line and closes descriptors;
  it starts no executable and writes no shell text,
  and the command then becomes the real Git.
  The `current_exe` use is a test's.
- **The five**:
  a `refs` that is a link to a folder outside the repository is walked,
  and a file there with the name and the evidence of an abandoned lock is deleted;
  a commit can land and then be reported as stopped,
  when the parent cannot add the child's identity after the child has become Git,
  and a retry lands a second;
  a FIFO at the record path holds the forked child before `exec`,
  and the parent inside `spawn`;
  the child appends its line through a link into a person's file;
  and,
  by reading,
  the error branches of the step before `exec` allocate,
  which can wait for good on an allocator lock another thread held at the fork.
- **Weighed**:
  all five go back,
  as four shapes:
  a walk never leaves the repository through a link,
  at its root or below;
  what stands at the wrapper's own record path is a plain file or nothing is written there,
  by one opener for parent and child;
  once the child has become Git nothing the wrapper fails to write stops Git or fails the command;
  the step before `exec` allocates on no path.
  The author's sixth run is queued fourth,
  and is asked to run the first case against a wrapper built from `main`:
  `main`'s pass also lists folders with `read_dir`,
  and whether one of its roots can be a link is not shown either way.
- Read at 11:56:11:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 11:47;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### Three reviews, all with findings: both mpm-shadow branches lose data a lock or a person still names, and the journal branch misreports two entries; all three authors go back (2026-11-15T11:49:08-05:00)

Not final and not approved:
what three reviews report,
how the coordinating session weighed them,
and what it queued.

- **mpm-shadow's removal of old versions** (`45c0b46705`),
  its review,
  ended 11:42:47,
  15 of 15 files,
  five things,
  each reproduced
  (the fifth at one of its call sites):
  - a bounded child whose grandchild holds a pipe keeps the request past its deadline;
  - recovery deletes trees pending deletion before it has read any lock,
    so a version a current lock names is deleted;
  - a removal interrupted in its usual way leaves a doubly prefixed name that is read as another version,
    so the lock does not match and the remainder is deleted;
  - recovery deletes the only complete archive while its replacement is still downloading,
    and says it put the archives back;
  - eight entry points pass no deadline at all,
    so a postinstall program that never exits holds an install,
    and a commit hook that runs it,
    for good.
- **mpm-shadow's stale launchers** (`d6f52428e3`),
  its review,
  ended 11:42:59,
  13 of 13 files,
  six things,
  five reproduced:
  - a publish that gave up waiting for the guard overwrites another publish,
    a race the code's comments accept;
  - a late install of the same tool puts an older launch record back;
  - two seconds of contention on the records' lock fail the install,
    and a commit hook with it;
  - a link folder that cannot be listed is taken as proof that no link reaches a launcher,
    which is then retired and leaves a dangling link;
  - retirement unlinks an alias a person made,
    proving the target and not the entry;
  - and,
    by reading,
    the proof of a launcher's record reads without the bounded reader.
- **The journal branch** (`ce1b113d79`),
  its review,
  ended 11:44:23,
  eight of eight files,
  two things,
  both reproduced:
  the fallback to standard error writes every entry with the service's identifier,
  whoever it was recorded for;
  and an entry that was dropped is answered as sent.
  The review saw two `fixture_guard` tests fail in a broader run and set them aside as not of the changed lines;
  the author is asked which they are.
- **Weighed**:
  all thirteen go back.
  Measured on `main` after this was first written,
  and corrected:
  `main` holds none of `store_trim.rs`,
  `store_versions.rs` and `stale_launchers.rs`,
  nor the records' lock,
  and its publish takes its guard without giving up,
  so the deletions and the overwritten publish are the branches' alone.
  **The missing bound is in the released program,
  and wider there**:
  `main`'s runner waits on every program it starts with `command.output()` and has no deadline at all
  (`toolchain/runner.rs:185`);
  the removal branch brings the bounded runner and leaves eight call sites without one.
  The removal author's brief asks for a request type that cannot say "no deadline".
  The briefs ask for shapes and walks,
  not items:
  one reader of the store's names that takes them apart with the constants that built them,
  asked together with the locks before anything is deleted;
  a request type with no "no deadline" value;
  three answers
  (these,
  none,
  could not tell) wherever a removal rests on what reaches something;
  a writer that gave up a guard leaves its change for the next install and does not write.
  Queued:
  the journal author's sixth run sixth,
  the removal author's fourth ninth,
  the stale launchers' third tenth.
  The two mpm authors are each told the other branch exists and touches the runner and the publishing.
- Read at 11:47:21:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 11:41;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  19 runs going,
  none silent for twenty minutes.

##### The landed removal has the owner's two decisions built and goes on to the two tag findings; the file holder's words get two more wordings (2026-11-15T11:42:31-05:00)

Not final and not approved:
what one author and one review report,
and what the coordinating session queued.

- **The landed removal**,
  its author's fifteenth run,
  ended 11:36:51 at `177112aac1`:
  both decisions of 10:59 are built.
  Every `!` alias is forwarded with no judgement,
  no refusal and no opt-out asked;
  a plain alias
  (a word list Git expands) is still judged,
  as the decision's words leave it.
  The look for a repository inside an ignored folder is out with its bounds;
  the deletion is logged by the line the automatic route already printed,
  which names each ignored directory and each repository with its branch tips.
  The SPEC states that a shell alias that removes a worktree is not looked at,
  and why.
  An ordinary removal costs 35.0 ms,
  2.8 ms less than at `5ca2149aea` and 17.2 ms more than `main`'s 17.8 ms,
  which is the guard's own work.
  Clippy clean;
  882 `worktree::` tests and 39 binary removal controls pass.
  Named and left:
  a removal a person types prints no log line,
  before and after;
  only the automatic route does.
- **Its sixteenth run** is queued third,
  for the two findings of the review of `5ca2149aea` that stand in code it kept:
  an annotated tag named only by a per-worktree reference,
  or only by a per-worktree reflog,
  is lost on removal.
  The brief asks for the guard's question to be of objects of any kind and not of commits,
  with a walk of every kind of name that dies with a worktree through every kind of object it can hold.
- **The review of what the file holder added after `3c43b9142a`**,
  ended 11:36:55,
  two of two files read,
  the module's tests run
  (17 of 17),
  no message a test depends on.
  Two wordings:
  the control of the unreadable descriptor table names the wrong miss
  (a process that changes into the worktree is found there;
  the miss is one that opens a file in it);
  and the summaries of the age rule leave out two cases that keep the worktree
  (an unreadable worktree age,
  and equal ages).
  Both are doc lines and messages,
  so by the owner's rule they do not hold the branch,
  which is in pass 54;
  the author's fourth run is queued for them.
- Read at 11:41:31:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 11:33;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### The driver's brief writer for a change to tests alone answers its seventh review; its review is queued (2026-11-15T11:34:05-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The brief writer that takes a change touching tests alone**,
  its author's eighth run,
  ended 11:29:25 at `baed9b0a1b`:
  the review's two findings held and are answered.
  A dead owner's review folder is taken by one start alone
  (the record is re-read under a ticket and moved aside by a rename only one start can do;
  with the fix out both starts took it).
  The owner record now names the review's unit,
  and a takeover asks the service manager:
  a unit that is active,
  starting,
  reloading or stopping keeps the folder;
  one that is inactive,
  failed or not there lets it be taken;
  any other answer,
  no answer among them,
  keeps it.
  198 suites pass and the linter is clean.
  Left alone and named:
  the queue can still start a unit after a takeover in one window,
  which needs the launcher to read the claim.
  Its review is queued eighth
  (`main...baed9b0a1b`,
  18 code files that are not tests).
- **Three branches now meet in the review brief**:
  this one
  (a claim on the folder),
  the coverage branch
  (the folder written whole,
  back with its author) and the writer for every kind of code file
  (the plan and the brief's text,
  back with its author).
  The coverage author's queued brief is told of this branch's owner record and to build no claim of its own.
  Whichever reaches `main` second merges the first.
- Read at 11:33:41:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 11:27;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### The review brief's coverage branch goes back with two findings: a reference that moves between two Git questions, and a folder written in parts (2026-11-15T11:28:14-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The driver's review brief that says what the change is** (`6e7021c03e`),
  its fourth review,
  ended 11:22:57,
  17 of 17 files,
  two things,
  both reproduced by driving `writeReviewBrief`:
  the writer pins the branch's tip and leaves `main` as a name,
  so a merge that lands between its two Git questions makes a real change "nothing to review";
  and a second write into a folder that already holds a review overwrites the diff and the record and can then fail at the brief,
  leaving an old brief beside a new diff.
- **Weighed**:
  both go back.
  This machine merges into `main` many times an hour and its runs are killed at any instruction,
  so neither is a rare case here,
  and both are cheap to close for good:
  every name turned into a commit once and every later question asked of those commits;
  a review folder written whole or not at all.
  The author's fifth run is queued seventh
  (`~/temp/agent/pi-runs/review-brief-coverage-answers-its-fourth-review-of-2026-11-15-prompt.md`).
  The starter's stopgap stays until this branch is in `main`.
- Read at 11:27:20:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 11:17;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### The released wrapper can land a commit with the empty tree when a file of its scratch goes: shown on `main`, fixed on a branch whose review is now second in line; the checkout migration's review finds two ways a person's file is lost (2026-11-15T11:18:47-05:00)

Not final and not approved:
what one author and two reviews report,
how the coordinating session weighed them,
and what it queued.

- **The drawn shadow tree**,
  its author's seventh run,
  ended 11:13:14 at `5db0fbc6e9`.
  Asked first whether `main` has the sixth review's first two findings:
  - **The second,
    yes.**
    The review's script against a wrapper built from `main`:
    with the commit's private index gone from its scratch at a pause,
    the commit landed with the empty tree,
    exit 0,
    and the tracked file left history.
    That is in the release installed here.
  - The first
    (a merge's commit with one parent) was not shown on `main`:
    `main` has no pause at that place to hold,
    and the author read the removal rule there and tried no unattended reproduction.
  - On the branch,
    before its change,
    all three reproduced.
  **The fix**:
  the tree and the parents a commit is asked for are captured before Git builds,
  and the built commit is held against them before the request is made and before the real repository's merge state is touched;
  a difference is not landed,
  one more build is made from the captures,
  and a second difference is reported plainly.
  Every entry of the scratch can go at any instant without changing what lands.
  The sweep now takes a tree's claim whole before removing it,
  and the maker claims it as it is made.
  Not covered,
  said in the code:
  an amend's parents,
  and `--fixup=reword:` and `--fixup=amend:`,
  whose commit carries the base's tree by design.
  Cost inside the machine's spread
  (an ordinary commit 69.0 to 64.4 ms,
  ratio's median 0.925).
  Its review is queued second
  (`main...5db0fbc6e9`,
  17 code files that are not tests).
- **Measured again for the empty tree**:
  of the 145 commits on any ref since 08:20 today,
  each with a tree of its own,
  none has the empty tree;
  with the morning's count,
  none of the commits since 2026-11-01 has it.
  What takes a file out of a live commit's scratch on `main` is the sweep for age or something outside the wrapper;
  how often that can meet a commit is not measured.
- **The checkout migration** (`311a65f852`),
  its review,
  ended 11:15:19,
  seven of seven files,
  three controls added to a copy of its tests,
  all three failing:
  a record replaced by a directory between the listing and the decision has its contents counted as vanished,
  and the old tree is deleted with a person's file in neither tree;
  an old notice now carried over is renamed over a file another command made at the destination during the copy;
  and a notice in the spelling of an earlier release
  (`cli-git push notice 1`) is not known as the wrapper's own,
  so the deletion is refused for it.
  **Weighed**:
  all three go back.
  The first two are one thing,
  a look and a later act on something that can have changed,
  and the brief asks for the deciding look and the act to be of one opened thing,
  for a publish that never replaces,
  and for a table of every such place in the pass.
  The author's second run is queued fourth.
- **The landed removal's review** of `5ca2149aea`,
  ended 11:16:22,
  22 of 22 files,
  six things,
  all reproduced through the built wrapper.
  Four are in the look for a repository inside an ignored folder
  (a root with a byte that is not UTF-8;
  a bare repository;
  a query that climbs to the outer repository;
  a FIFO at a nested `.git` that blocks without a bound),
  and fall away with that look,
  which the owner's answer of 10:59 takes out.
  **Two stand**:
  a per-worktree reference that names an annotated tag loses the tag object,
  since only the peeled commit is kept among the objects the guard protects;
  and an annotated tag held only by a per-worktree reflog loses the tag and its commit,
  since every reflog name is taken for a commit.
  The author's fifteenth run had started before the review ended;
  the two go to it in a sixteenth,
  when the fifteenth has ended.
- Read at 11:17:25:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 11:10;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  18 runs going,
  none silent for twenty minutes.

##### A warning written to a pipe nobody drains holds a stopped push for good: the stop's author goes back, and the wider thing gets a run of its own; the discarding guard and the unheld branch's push answer (2026-11-15T11:12:43-05:00)

Not final and not approved:
what one review and two authors report,
how the coordinating session weighed it,
and what it queued.

- **The stop of a stopped push** (`67c565e1f4`),
  its third review,
  ended 11:06:05,
  five of five files read:
  no loss of data,
  no doubled commit or merge and no overwritten lock found;
  one thing,
  reproduced at the boundary of `settle_locks`.
  A stop that cannot sweep its locks says so through `warn`,
  which writes to standard error with no bound;
  with the caller's standard error a full pipe the write never returned,
  the stop never returned,
  and later pushes of the repository stay behind it.
  The review could not run a named test under a disposable home
  (`mise` answered `failed to decrypt sops file`),
  the gap the review brief's own run has.
- **Weighed**:
  it goes back,
  and it is one instance of something `main` has everywhere.
  `warn` is called from 77 files of the package that are not tests
  (counted on `main` at `522e865c9d`),
  all through one function,
  `foundation/diagnostic_log.rs` `write_line`.
  A process that blocks on a full pipe is ordinary;
  the harm is a blocked process that holds what another command waits for.
  The record `doc/planning/cli-git-no-unbounded-waits.md` lists every kind of wait and no write to the wrapper's own standard error.
  So two runs:
  the stop's author,
  fourth run,
  queued fourth,
  for the stop's own path
  (nothing on it writes to a caller's pipe until the stop has given back what others wait on);
  and a fresh run,
  queued ninth,
  for the wider thing
  (a survey of every such write with what is held,
  two reproductions,
  one shape at the door,
  a source guard):
  `~/temp/agent/pi-runs/wrapper-write-to-a-pipe-its-caller-does-not-drain-never-holds-up-another-command-prompt.md`.
- **The discarding guard**,
  a fresh run,
  ended 11:00:13 at `2f3e2785ed`:
  one reading of a command line,
  one spelling of a path,
  one answer for edits a mark hides,
  a pathspec file read once,
  `HEAD` read as Git reads it;
  the two windows stated as limits in the SPEC;
  no measurable cost on 20,000 files;
  221 and 143 named tests pass.
  It left the save and its refusal of a shell alias alone,
  and the owner decided both at 11:07
  ("Answers on waking,
  third round"):
  its second run is queued for them,
  and the review of `2f3e2785ed` is queued
  (42 code files).
- **The push of a branch that is not checked out**,
  ninth run,
  ended 11:00:23 at `777c491325`:
  the review's four reproductions failed as reported at the old tip;
  the record of a moved branch now ends by handing itself on,
  is deleted only on a proof read at that moment,
  and a command that waits for it waits at most five seconds;
  a kept record costs one file read where it cost a `worktree list`
  (16.4 to 5.8 ms,
  faster in 60 of 60 pairs).
  Its question on which rule clears a record is kept for the owner.
  Review queued
  (21 code files).
- Read at 11:10:36:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 11:04;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  20 runs going,
  the cap,
  none silent for twenty minutes.

##### Three more answers of the owner are acted on; the commit that does not wait behind the service's writes answers its review and has the slow start reproduced (2026-11-15T11:00:48-05:00)

Not final and not approved:
what the owner answered,
what one author reports,
and what the coordinating session queued.

- **The owner's three answers of 10:59** are under "Owner decisions in force",
  "Answers on waking,
  second round".
  A shell alias is forwarded unguarded and an ignored repository is deleted as ignored:
  both go the other way from the landed removal's tip `5ca2149aea`.
  Its author's fifteenth run is queued second,
  to take the refusals and the look out and to state the hole in `SPEC.md`
  (`~/temp/agent/pi-runs/landed-removal-two-decisions-of-2026-11-15-shell-aliases-forwarded-and-ignored-repositories-deleted-prompt.md`).
  A review of `5ca2149aea` had started before the answers and goes on;
  what it finds in the parts that come out falls away with them.
  The briefing rule in `AGENTS.md` names both folders since `73ee82f26d`.
- **The commit that does not wait behind the service's writes**,
  its author's second run,
  ended 10:54:00 at `c024c12583`:
  the review's three claims shown and answered
  (a commit held 6,156 ms against a bound of 5,000 at the old tip and 46 ms at the new;
  a taken request told it was not taken;
  a wait's words naming the landing's own write).
  **The slow start of `0.6.1-alpha.41` is reproduced and has its cause**:
  with the removal of old finished batches' records held where the service's loop stands,
  the first commit took 6,081 ms;
  moved beside the loop,
  226 ms.
  The start's steps that must stay now name themselves in the journal and to the client when they pass one second.
  Two arms interleaved:
  a median ratio of 1.011.
  Its review is queued fifth
  (`main...c024c12583`,
  11 code files that are not tests).
- **Queued since the section before this one**:
  the reviews of what the file holder and the address-space controls added after their reviewed commits,
  each written by hand and told to run the controls
  (fourth and fifth at 10:57);
  the sighting of the gate's first-time failure is in the brief of the fresh run for the controls that fail only inside a suite.
- Read at 10:57:32:
  the main checkout shows its six changed files;
  no failed start and no brief refused since the cap went to 20;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  18 runs going,
  none silent for twenty minutes;
  Tctl 75.1 degrees.

##### The owner is back: the limits are lifted, the cap is 20, pass 54 is queued under the new rule; the gate on `0.6.1-alpha.42` failed 16; the masking's third review finds eight more (2026-11-15T10:53:13-05:00)

Not final and not approved:
what the owner said,
what the gate,
three reviews and seven authors report,
and what the coordinating session did.

- **The owner's word and four answers** are under "Owner decisions in force",
  "Answers on waking":
  the temperature limits are lifted and stay lifted;
  the cap steps to 20 under the probe;
  the rotation keeps waiting for the masking;
  a wrapper branch goes into a pass while its only open findings are in doc comments or test code.
- **The container gate on `522e865c9d`** (`0.6.1-alpha.42`) ended 10:47:27:
  16 of 9,128 failed.
  `a_record_of_another_boot_is_gone_and_one_of_another_machine_is_unknown` **passes in the gate's image**,
  which is what pass 53 could not show.
  Against the four gates before it
  (`~/temp/agent/gate/keep/failing-tests-of-the-gate-on-522e865c9d-against-the-four-gates-before-it.txt`,
  panics beside it):
  - one fails for the first time,
    `package_repair::quiet_runs_the_repair_and_says_nothing_about_success`
    (`left: 0`,
    `right: 1` at `binary_package_repair_tests.rs:311`);
    the fresh run queued for the package-repair controls that fail only in a suite owns it,
    and this sighting goes into its brief;
  - three of `service_provision_refusals_before_the_wait` are back
    (they failed in three of the four gates before and not in the last):
    "the tag … does not fit 7 bytes,
    and a digest of it needs eight",
    which depends on how long the gate run's own folder name is;
    the long runtime directory's author answers them on its branch;
  - `owed_push` did not fail this time;
  - the rest are the standing ones:
    seven of the Git version,
    two of the long runtime directory,
    the file holder,
    and three the lock-holders folder and the no-manager branch answer.
- **Integration pass 54** is queued first,
  under the owner's answer,
  with three branches at fixed commits:
  the wrapper under the gate container's Git at `7ff40e4876`
  (open:
  three doc sentences in the tests' helper),
  the process that holds a file open at `5c004e8d95`
  (open:
  the review of what was added after `3c43b9142a`),
  and the address-space controls at `d2ff69077b`
  (open:
  the review of one assertion's message).
  Brief:
  `~/temp/agent/pi-runs/integration-pass-54-with-the-wrapper-under-the-gates-git-the-file-holder-and-the-address-space-controls-prompt.md`.
  Eight of the gate's sixteen failures are the subject of two of its branches
  (seven of the Git version and the file holder);
  whether they pass in the gate's image is for the gate after the release to show.
  Queued after it at 10:58:
  the masking author's fourth run
  (second in the queue) and the Git-version author's run for the three sentences.
  Measured for the masking's `\uXXXX` finding,
  counts only:
  of the 41 string tokens in Pi's two credential files none is written otherwise than `JSON.stringify` writes it,
  so it meets nothing on this machine today.
- **The review of the Git-version branch's two rewritten sentences**
  (ended 10:48:15,
  by reading) finds three more sentences:
  `Itself` is also answered after the bound ran out,
  when the query ended by its own doing between the bound and the helper's signal;
  so the overview's "answers whether that bound ran out" is more than the answer holds;
  and `QueryAnswer::output` holds what the pipes gave up to the end of the grace after the ending,
  not "before it went".
  They go back to the author as wording,
  after the pass has taken the branch.
- **The address-space author**,
  sixth run,
  ended 10:47:59 at `d2ff69077b`:
  the message now names the wrapper's ending and its standard error.
  With the room planted below the boundary the wrapper ended on **signal 11** (`SIGSEGV`) at 44 MiB,
  and the repository recovered.
  (Corrected 2026-11-15T12:02:14-05:00:
  this sentence first said "after the service had landed the commit".
  The `outcome=landed` line it rested on can be the recovery's own commit,
  which the control always makes before it reads the log;
  see the section of that time.)
  How a wrapper ends when its address space runs out is what the control is about;
  a segmentation fault there has no owner and no record yet.
- **The file-holder author**,
  third run,
  ended 10:50:27 at `5c004e8d95`:
  one doc line and three assertion messages,
  no assertion changed;
  839 of 839 `worktree::` tests.
- **The lock-holders author**,
  fifth run,
  ended 10:46:08 at `58cd4d9f7c`:
  the three findings answered;
  the Git a wrapper starts now writes a line naming itself between `fork` and `exec`,
  so a wrapper killed between starting a Git and naming it leaves that Git named;
  a start whose child cannot write its line fails.
  The cost is inside the machine's spread
  (medians 58.5 and 60.5 ms,
  the same binary twice agreeing to the millisecond).
  Its review is queued third,
  with a paragraph that holds the change against `doc/planning/cli-git-no-self-invocation.md`
  (the child's step and one allowed use of `current_exe`) and asks what the step between `fork` and `exec` may wait on.
- **The add that never skips the cargo repair**,
  tenth run,
  ended 10:40:34 at `edaabb664f`:
  the ninth review's four findings answered;
  it reports its own probe that wrote into the main checkout and `/tmp` at about 09:25,
  and that it removed what was left.
  Review queued seventh
  (13 code files).
- **The long runtime directory's controls**,
  third run,
  ended 10:43:13 at `394ae7444a`:
  the controls ask a chooser for a folder with room;
  five gate controls pass in the gate's newest image with its sources.
  Review queued eighth
  (6 code files that are not tests).
  **It counted what tests have left at the top of `~/temp/agent`**:
  5,530 entries,
  of which 1,675 are `<prefix><digits>` folders and 3,255 `rt-` or `rn-` folders of the tests' helpers,
  none removed.
  Its branch makes such folders inside an owned folder from now on;
  the ones that are there have no owner yet.
- **The journal branch**,
  fifth run,
  ended 10:37:16 at `ce1b113d79`:
  three findings answered;
  it reports that one of its commands measured `~/temp/agent` as a whole,
  which its brief forbids.
  Review queued fifth
  (8 code files).
- **The credential masking's third review**
  (ended 10:39:52,
  31 of 31 files,
  made-up values only):
  **eight more**,
  seven reproduced and one part by reading:
  an append between the last check and the rename is lost
  (the second time this is found);
  a `;` after an exported value arms the wrong text;
  a `\uXXXX` spelling in a credential file is not masked;
  an unreadable store and an unreadable age identity are taken for absent and the run starts;
  a session named through a free-form Pi argument is not masked before the start;
  missing session statistics skip the last masking and the run ends `idle`;
  an error of the kept standard error's file is unhandled.
  Five of the eight are classes the author's last report had as closed.
  **Not merged;
  the rotation waits,
  by the owner's answer.**
  The author's fourth run is being written with the advisor's shape:
  no flat list,
  one function that tells absent from could-not with a walk of every source through absent,
  unreadable and readable,
  and the question whether values can come from the interpreter that produces them.
- Read at 10:53:13:
  17 Pi units going;
  Tctl 71.6 degrees with no gate running.

##### The landing that never waits and the lock a killed Git left both answer their third reviews; both reviews are queued (2026-11-15T10:33:06-05:00)

Not final and not approved:
what two authors report and what the coordinating session queued.

- **The landing never waits**,
  its author's fourth run,
  ended 10:29:20 at `7a6504e5b6`:
  the review's program printed `REPRODUCED` at the old tip
  (dropping a slow job's waiter gave back its place of slow work while the job kept its general place).
  The place of slow work now travels with the job that runs,
  in the same object as the general place,
  and goes back when the job's work ends;
  a caller that gives up gives up its wait and nothing else.
  A look that finds no place after the ceiling leaves the trash for a later look,
  with words naming which operation holds the places and for how long,
  and asks again after five seconds;
  pushes and upkeep go on.
  Left with its reason:
  the answering place is still taken on the frame.
  Two controls,
  committed first and failing at the old tip;
  a landing's cost inside each arm's own spread
  (medians 92.05 against 89.6 ms);
  Clippy clean,
  both guard modules by name,
  the twelve changed modules with no failed run.
  The file name of its report carries tomorrow's date;
  the commits' times are today's.
  Its review is queued third
  (`main...7a6504e5b6`,
  47 code files that are not tests).
  **Passes 29 and 34 wait on that review.**
- **The lock a killed Git left,
  for a reference lock**,
  its author's fourth run,
  ended 10:28:11 at `0fe1e01e9f`:
  the review's three controls failed at the old tip as the review reports,
  run from a copy with the runner's own 120-second bound raised to 900
  (the build did not fit under the temperature limit).
  A record is now removed only when every number in it is gone and no walking lock and no standing pin names one,
  asked inside the sweep at the removal;
  a PID file is removed by a clearance before the lock's name is freed,
  never after;
  a folder a watch meets late is watched and then read,
  and what stands there is reported and never bound,
  which is the stated limit.
  A table in `SPEC.md` lists every place in the range where one step reads and a later step acts.
  Costs inside one arm's spread;
  `lock::` 420 of 420,
  the binary controls 18 of 18.
  Its review is queued fourth
  (`main...0fe1e01e9f`,
  14 code files that are not tests).
- **The fuzz sidecar's type check** on `main` with pass 53 in ended 10:29:02 with exit 0,
  and its output shows it checked the wrapper at `0.6.1-alpha.42` and the sidecar.
- **The temperature**,
  read at 10:32:36,
  with the container gate running:
  56.9 degrees,
  budget 32.0 threads,
  15.0 in use,
  no event at or over the limit since 05:06:20.
- Read at 10:32:39:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 10:27;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.

##### `0.6.1-alpha.42` is installed and its sample commit took 1,123 ms; the gate on it is started; the stale launchers answer their eighth review (2026-11-15T10:28:31-05:00)

Not final and not approved:
what the release and one author report,
and what the coordinating session started.

- **`0.6.1-alpha.42`** was published 10:27:29 and installed on this machine at 10:28:16
  (lock commit `522e865c9d`).
  The sample commit took **1,123 ms**;
  its timing line reads 1,085 ms in all,
  721 ms to submit,
  131 ms to reach the service and 590 ms waiting for the answer,
  `outcome` landed.
  The sample under `0.6.1-alpha.41` had taken 5,612 ms,
  of which 3,628 ms passed in a new service's start-up.
  This sample also met a new service,
  read in the user journal:
  started 10:28:15.909,
  ready 2 ms later,
  rules warmed in 10 ms,
  "removed the records of 24 old finished batches" 31 ms after the start,
  answered `outcome=landed` at 10:28:16.502.
  So the same start-up steps took about 31 ms here,
  with more records to prune than the 10 of the slow start;
  the slow start is one sighting,
  not reproduced by this one,
  and its cause is still not known.
  The author's run that carries the sighting is still queued.
- **The container gate** on `522e865c9d` was started 10:28:31
  (unit `gpc-gate-wrapper-next-alpha-on-522e865c9d-20261115T102831-0500.service`);
  its verdict is waited for.
  It answers what pass 53 could not:
  whether `a_record_of_another_boot_is_gone_and_one_of_another_machine_is_unknown` passes in the gate's image.
  The fuzz sidecar's type check on `main` is running.
- **mpm-shadow's stale launchers**,
  a fresh run's second,
  ended 10:23:03 at `d6f52428e3`:
  one claim now orders every maker of a launcher against its retirement.
  Seven controls,
  each failing with its fix out,
  pass together;
  835 of 835 tests pass and Clippy is clean.
  Measured with both binaries on the fixtures' own file system,
  seven rounds,
  ranges disjoint:
  an install with nothing to do takes 0.55 times the base's time
  (58.58 to 32.35 ms),
  one that retires a launcher 0.77 times
  (104.35 to 80.03 ms).
  A first round with the tip's binary on another file system had read 2.19 times,
  because a launcher cannot be hard-linked across file systems and is copied;
  both logs are kept.
  The stated limit:
  a process that already holds a descriptor can write through it after the last look,
  which no order of steps closes;
  a write before the last judgement is seen and the entry put back.
  Its review is queued seventh
  (`main...d6f52428e3`,
  13 code files that are not tests).
- **The temperature**,
  read at 10:27:44:
  54.3 degrees,
  budget 32.0 threads,
  3.4 in use,
  no event at or over the limit since 05:06:20.
- Read at 10:27:47:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 10:19;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.

##### Integration pass 53 is in `main` and `0.6.1-alpha.42` is dispatched; the brief writer for every kind of code file goes back with two findings (2026-11-15T10:20:50-05:00)

Not final and not approved:
what one pass,
one review and one author report,
and what the coordinating session did.

- **Integration pass 53** ended 10:14:53 at `d76695df29`,
  which holds `main` as it stood,
  and reports fit:
  build,
  both test compiles,
  Clippy with warnings denied,
  both guard modules
  (26 of 26),
  the review's four controls
  (4 of 4);
  in both whole suites only four failures,
  each known at `main` on this machine
  (three on the gate's list;
  the checkout migration's control,
  whose fix is in review);
  the two known TypeScript failures and no other.
  What it could not show and says so:
  that `a_record_of_another_boot_is_gone_and_one_of_another_machine_is_unknown` passes in the gate's image,
  which the release's gate answers.
  **Merged** as `9e3862b4f8` (10:19:45),
  after checking that `main` held nothing in the wrapper that the tip lacked.
  **Release `0.6.1-alpha.42` dispatched** at 10:19:55
  (run 43729271505);
  the install,
  the sample commit,
  the gate and the fuzz sidecar's type check follow.
- **What the pass left as questions**:
  whether the push queue sets an upstream for a branch it has never pushed
  (kept for the owner);
  who owns the two gate-list failures on the lock-holders folder and the migration control
  (the lock-holders branch,
  with its author,
  and the migration branch,
  in review);
  and that `held_push_holder_and_verdict` still compares a boot and a birth as text
  (the fresh run queued at 07:17 owns it).
  The pass's agent ran `printenv CARGO_TARGET_DIR`
  (one name,
  empty);
  the next pass's brief says where to read a build folder from.
- **The driver's brief writer for every kind of code file** (`89c1554737`),
  its review,
  ended 10:14:58,
  11 of 11 files,
  two things,
  both reproduced by driving `writeReviewBrief`:
  material a test may read is listed to be read in full and,
  lines later,
  said to be left out;
  and code of an unlisted kind beside a test is reviewed as a change to tests alone,
  with no requirements for code and no notice.
  **Weighed**:
  both go back.
  The author is asked for one function that answers everything a brief and a status line say for a row of its table,
  and for the walk of all 64 rows to check the brief's own text.
  Its fourth run is queued ninth.
- **The process that holds a file open in a worktree**,
  its author's second run,
  ended 10:16:18 at `2bfd8be2b2`:
  the rule's doc now says what it is and what it misses,
  49 lines added and 29 removed in one file,
  comment lines only.
  The author found the same "cannot" in three lines of the tests' file
  (a control's doc and two assertion messages) and left them,
  because its brief forbade a change to a test.
  Its third run is queued first,
  for those three lines alone;
  one review then reads everything added after `3c43b9142a`.
- **The temperature**,
  read at 10:19:19:
  56.1 degrees,
  budget 32.0 threads,
  10.9 in use,
  no event at or over the limit since 05:06:20.
- Read at 10:19:22:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 10:12;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going,
  none silent for twenty minutes.
  Neither resumed session is named by the credential scan.

##### The wrapper under the gate container's Git: the review of the words finds two sentences left that still say who ended a query (2026-11-15T10:13:11-05:00)

Not final and not approved:
what one review reports and what the coordinating session queued.

- **The review** of the words added after `d73a209b3e`,
  ended 10:08:05,
  two of two files read whole,
  by reading
  (which its brief allowed for a change of comments alone):
  what the author changed is true of the code.
  Two sentences the author did not change still promise what the stated limits take back:
  the module's overview says the helper "says who ended" the query;
  and the doc of `QueryEnding::Itself` says the query "ended by itself",
  while the code answers `Itself` for every status a wait saw before the bound ran out,
  a signal from another process among them.
  No other defect in the two files.
- **Weighed**:
  both are what the brief asked the review to look for,
  and both go back,
  as two sentences and nothing else.
  The author's eighth run is queued first
  (`~/temp/agent/pi-runs/wrapper-under-the-gate-containers-git-two-sentences-that-still-say-who-ended-the-query-prompt.md`),
  asked also to read both files once more for the same promise and to list what it finds.
  The review after it reads what is added after `aeae08fa24`.
- **The temperature**,
  read at 10:12:27:
  59.8 degrees,
  budget 32.0 threads,
  17.6 in use,
  no event at or over the limit since 05:06:20.
- Read at 10:12:30:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 10:06;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.

##### The credential masking answers its second review and goes to a third, with made-up values only; the address-space assertion's message goes back (2026-11-15T10:08:02-05:00)

Not final and not approved:
what one author and one review report,
how the coordinating session weighed them,
and what it queued.

- **The credential masking**,
  its author's third run,
  ended 10:05:58 at `03efc1467b`:
  all ten reproductions of the second review ran against the old tip,
  and the three shapes asked for are built.
  The mask is applied to data
  (the value serialised once as Pi does,
  masked,
  parsed back,
  its shape compared),
  and where it fails nothing of the original is handed on,
  with `details` set explicitly because Pi reads an omitted one as unchanged.
  One matcher for every stream holds back the longest tail that may still become an armed value.
  Every source and every kept place answers covered,
  not there,
  or could not,
  and "could not" stops the run before Pi starts or ends it as `session-unmasked`.
  A table of every road from an armed value to a provider or a kept file is in the troubleshooting doc,
  with how more were looked for in Pi's installed source;
  two writes are named and not covered
  (Pi's crash log;
  bash messages that the RPC mode never makes).
  Ten controls fail with their fix out.
  37 values are armed here before and after,
  the shortest of ten characters.
  The cost on a transcript of 400 messages went from 0.181 to 0.517 ms.
  198 suites pass.
  The author states that no credential's value reached its tool results.
- **Its third review** is queued second,
  on Kimi,
  with the brief written by the package's writer
  (31 files to read) and extended by the same three paragraphs as the second
  (the range;
  made-up secrets in a disposable home only,
  no real Pi and no provider;
  what the change must hold).
  **The masking is still not merged,
  the canary is not run,
  and the owner's rotation still waits.**
- **The assertion added to the address-space control** (`2616009887`),
  its review,
  ended 10:01:55,
  the one file read in full,
  the control run unchanged
  (it passed) and with the room planted below the boundary
  (the assertion fired),
  the totals found right,
  one thing,
  reproduced:
  the new message says "the commit there did not" land,
  while the service's log quoted in the same failure says `outcome=landed`.
  The field it asserts is the wrapper's own exit,
  not whether the service made the commit.
- **Weighed**:
  it goes back,
  as words and one field:
  a failing control says what happened,
  and what happened is that the wrapper did not return success.
  The author's sixth run is queued first
  (`~/temp/agent/pi-runs/controls-of-a-service-under-an-address-space-limit-make-the-new-assertions-message-true-prompt.md`);
  the review after it reads what is added after `2616009887`.
  What the planted case showed is worth its own line:
  at a room below the boundary the service landed the commit and the wrapper did not return success.
  (Corrected 2026-11-15T12:02:14-05:00:
  that the limited attempt's commit landed is not shown.
  The log the failure quotes is read after the recovery,
  which always makes a commit of its own,
  so its `outcome=landed` can be the recovery's;
  see the section of that time.)
  How the wrapper ended there is what the message does not say,
  and so is not known from this run.
  The assertion before it,
  that the repository recovered,
  had passed.
- **The temperature**,
  read at 10:06:35:
  58.6 degrees,
  budget 32.0 threads,
  20.8 in use,
  no event at or over the limit since 05:06:20.
- Read at 10:06:39:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 09:52;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.

##### The wrapper under the gate container's Git: the helper's words now state its two limits; the review of that delta is queued first (2026-11-15T09:53:05-05:00)

Not final and not approved:
what one author reports and what the coordinating session checked and queued.

- **The author's seventh run**,
  ended 09:47:53 at `aeae08fa24`:
  sentences only,
  no code and no test.
  `QueryEnding::AtTheBound` now means that the bound ran out and the last status the wait returned was the signal the helper sends,
  with the sentence that a query killed by that signal from elsewhere in that instant reads the same;
  and what is bounded is the answer,
  not every thread that served it.
  The author found two sentences that were false and not only strong
  (`QueryAnswer::ending` said "never by the query's status";
  the tests' module doc said no status is read as the bound's doing),
  both contradicting the code since the round before,
  and corrected them in the same change.
  Clippy exit 0;
  32 of 32 named tests pass.
- **Checked here**:
  the delta from `d73a209b3e` to `aeae08fa24` under `package/` touches two files,
  the helper and its tests,
  and all 46 changed lines are comment lines.
- **Its review** is written by hand,
  for that delta alone and with the two limits stated in its brief
  (`~/temp/agent/change-reviews/git-policy-cli-wrapper-under-the-gate-containers-git-the-words-added-after-its-sixth-review/`),
  and queued first,
  on Kimi.
  Its brief says a result by reading counts for this change,
  since no code changed;
  that is an exception to the reading that a review which ran nothing clears nothing,
  adopted for a delta of comments alone and open to veto.
  A clean review sends the branch to a pass,
  and seven of the gate's standing failures with it.
- **The temperature**,
  read at 09:52:10:
  53.9 degrees,
  budget 32.0 threads,
  5.8 in use,
  no event at or over the limit since 05:06:20.
- Read at 09:52:11:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 09:45;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.

##### The landed removal answers: an alias the wrapper cannot read is refused; a suggestion of the coordinating session collided with a recorded rule; the checkout migration answers (2026-11-15T09:46:57-05:00)

Not final and not approved:
what two authors report,
what the coordinating session got wrong and measured,
and what it queued.

- **The landed removal**,
  its author's fourteenth run,
  ended 09:43:59 at `5ca2149aea`:
  the review's three scripts reproduced at the old tip and do not at the new.
  - **The brief's suggestion collided with the project's record.**
    The coordinating session had suggested that the Git a shell alias reaches be the wrapper.
    The author built it,
    then read `doc/planning/cli-git-no-self-invocation.md`
    (the wrapper never starts its own executable,
    whether as a child,
    a hook command or a shim it writes,
    and never writes shell text),
    and took every line of it out.
    The brief should have named that record:
    the records under `doc/planning/` were not searched before the suggestion was written,
    only what the session remembered of `doc/decision/`.
  - What stands in its place:
    an alias whose command is one plain Git command line is judged as that command
    (an inner `-C`,
    `--git-dir`,
    `--work-tree`,
    `--namespace` or `--attr-source` is refused as naming another repository);
    **every other `!` alias is refused**,
    with its text and the opt-out,
    `!echo hello` among them.
    The stated limit:
    a plain alias whose value runs a program by an absolute path.
  - A repository inside an ignored folder is refused when it names a commit the removing repository does not;
    an ignored folder with no repository,
    and a repository with no commit,
    are deleted as decided.
    The look is bounded at 50,000 entries or ten seconds and costs 25.6 ms on 20,000 ignored files.
  - An ordinary removal costs 2.8 ms more
    (41.6 against 39.6 ms);
    884 `worktree::` tests pass.
  - The author's own mistake,
    reported by it:
    a cost arm built from an uncommitted tree was restored over its edits,
    which it applied again from its session.
  Its review is queued third
  (`main...5ca2149aea`,
  22 code files that are not tests).
- **Measured for the refusal of shell aliases**:
  the Git configuration this checkout reads holds no alias at all,
  so on this machine today the refusal stops nothing.
  **Adopted,
  open to veto,
  and kept as a question**:
  the refusal stands for the review and the pass.
- **The checkout migration**,
  a fresh run,
  ended 09:41:19 at `311a65f852`:
  the migration refused its own repository because a record the wrapper itself wrote during the copy was missing at the destination.
  The comparison now holds a migration to what a person or Git put there;
  the wrapper's own records are named once,
  by the names the code that writes them uses,
  and a file counts as the wrapper's only when it carries the writer's own mark.
  Kinds with no mark still count and can still refuse,
  which the module states.
  Controls fail with the fix out;
  354 library tests and the five binary controls pass.
  Its review is queued eighth
  (`main...311a65f852`,
  seven code files that are not tests).
- **A note to the lock-holders author**,
  whose fifth run had started with a suggestion of the same session in its brief
  (the process about to be Git writes its own record between `fork` and `exec`):
  the record on self-invocation is named to it,
  with the session's reading that code in the forked child starts no second copy of the wrapper,
  and that the record stands over the suggestion if the author reads it otherwise.
- **The temperature**,
  read at 09:45:49:
  53.6 degrees,
  budget 32.0 threads,
  5.2 in use,
  no event at or over the limit since 05:06:20.
- Read at 09:45:50:
  the main checkout shows its six changed files;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 09:39;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.

##### The address-space controls answer their one finding by a measurement; a review of the one added commit is written by hand and queued (2026-11-15T09:40:57-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The controls of a service under an address-space limit**,
  their author's fifth run,
  ended 09:35:21 at `dfa97b5998`
  (the change is commit `2616009887`,
  thirteen lines added to one test file;
  the rest is a merge of `main`).
  Which of the two was true:
  the case above the boundary lands.
  Measured with the control's own machinery in a scope of four CPUs:
  the search answered 50 MiB,
  and a commit landed at the answer and at seven sizes from one to ten mebibytes above it,
  three rounds each,
  24 of 24.
  So the doc keeps its sentence and the control now asserts it,
  with a message that names the room and carries the service's words.
  With the room taken down to a size the search refuses,
  the control fails in 3.1 s with that message;
  unchanged it passes.
  16 of 16 `fault_limits::` controls pass.
- **Its review** reads that one commit and nothing before it,
  by the scope adopted at 09:22:40,
  since the range before was read whole at `f24d1b9ebd`.
  The package's writer takes no change to tests alone,
  so the folder is written by hand
  (`~/temp/agent/change-reviews/git-policy-cli-controls-of-a-service-under-an-address-space-limit-the-assertion-added-after-their-third-review/`,
  a diff of 32 lines),
  and the review is queued third,
  on Kimi,
  at the commit itself.
  A clean review sends the branch to a pass.
- **The temperature**,
  read at 09:39:57:
  55.3 degrees,
  budget 32.0 threads,
  9.8 in use,
  no event at or over the limit since 05:06:20.
- Read at 09:40:00:
  the main checkout shows its six changed files and no more;
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 09:34;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.

##### A going run wrote into the main checkout's root; the stop of a stopped push answers, and the doubled bound it fixes is in `main` (2026-11-15T09:35:46-05:00)

Not final and not approved:
what the round's check found,
what one author reports,
and what the coordinating session did.

- **Two untracked entries appeared at the main checkout's root**,
  seen at 09:34:18 because the count of changed files there was eight where it is six:
  a folder `rt-a/` holding one file of two bytes,
  and a link `rt-b` to a name that does not exist,
  both made at 09:25:33.
  Among the feeds written in the forty minutes before,
  one names the link's target:
  the going run `add-never-skips-the-cargo-repair-because-of-a-marker-it-carried-10`
  (not named by the credential scan).
  Its command probed `renameSync` onto a dangling link in three places,
  `/tmp`,
  a folder under the scratch root,
  and the main checkout,
  ran `rm -rf rt-a rt-b` in each before making them,
  and afterwards removed only the two in `/tmp`.
  Nothing in the main checkout had those names before,
  so nothing of a person's was removed.
- **Done**:
  the coordinating session removed `rt-a/` and `rt-b` at 09:35:46,
  after reading what they were;
  the count is six again.
  The run got a note in its inbox
  (`~/temp/agent/notes-to-send/your-probe-of-rename-wrote-into-the-main-checkout-and-into-tmp-2026-11-15T0940.md`)
  with both rules and their reasons.
  The note states the removal's time as 09:41 and its own as 09:40;
  both were written before the clock was read and are wrong by about five minutes.
- **What it shows**:
  one more sighting that a Pi run can write into the main checkout,
  this time by a plain `cd` there,
  and that `/tmp` is still used.
  The branch that keeps a run out of the main checkout is with its author.
  Each round's count of the main checkout's changed files is what caught this,
  nine minutes after it happened.
- **The stop of a stopped push**,
  its author's third run,
  ended 09:29:56 at `67c565e1f4`:
  the helper that runs a job "no longer than" a duration now holds one instant for both of its waits.
  **The helper is `main`'s**,
  not the branch's:
  every caller in released code gave it a ceiling and could wait twice that
  (the stop's sweep up to twice 18.1 s;
  the after-commit state up to twice 60 s;
  six steps of the landing and four of the service's work loop,
  120 s where 60 s was meant).
  Each caller is listed with its bound before and after.
  Two controls fail with the fix out
  (1.40 s against a ceiling of 1 s) and pass with it.
  Its review is queued fifth
  (`main...67c565e1f4`,
  five code files that are not tests).
  For whoever reads the release that carries it:
  ten steps of the service now give up at half the time they did,
  which is what their ceilings always said.
- **The temperature**,
  read at 09:34:17:
  55.4 degrees,
  budget 32.0 threads,
  8.5 in use,
  no event at or over the limit since 05:06:20.
- Read at 09:34:20:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 09:25;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.

##### The process that holds a file open in a worktree: its review reproduces the miss the owner's open question is about; the doc goes back, the code stays (2026-11-15T09:26:29-05:00)

Not final and not approved:
what one review reports,
what the coordinating session read to weigh it,
and what was queued.

- **The review** of `3c43b9142a`,
  ended 09:20:57,
  read the one code file of the range in full
  (the queue line of 08:42 also counted one),
  found nothing against the control or against the hole the author closed,
  and reports one thing,
  reproduced with a stand-in process table:
  a process of this account older than the worktree,
  whose working folder is elsewhere and whose table of open files cannot be read,
  is answered "outside",
  though it may have opened a file there after the worktree was made.
- **Read**:
  that is the rule,
  and the rule is the question kept for the owner at 03:06:17
  (a hidden process younger than the worktree keeps it;
  an older one is the named miss;
  the other answer refuses every removal on this desktop).
  `main` already applies the same age rule to a working folder it cannot read
  (`started_before` in `worktree/worktree_process_inside.rs`),
  and before this branch it answered "holds nothing" for every process whose table it could not read.
  The branch narrows a hole `main` has.
- **Weighed**:
  the code stays until the owner answers.
  Two sentences go back,
  for saying more than the code can keep:
  the doc of `started_before` says a process older than the worktree "is outside it",
  which is a bet and not a proof,
  and the comment on an unreadable table does not say what the rule leaves.
  The author's second run changes those words alone
  (`~/temp/agent/pi-runs/process-holding-a-file-open-in-a-worktree-states-the-miss-its-age-rule-leaves-prompt.md`,
  queued second at 09:26:29);
  the review after it reads the delta with the limit stated,
  as adopted at 09:22:40.
- **For the owner's question of 03:06:17**,
  one more fact:
  a review has now reproduced the miss for open files as well as for a working folder,
  and the sentence in released code that calls an older process "outside" is on `main` too.
- **The temperature**,
  read at 09:25:24:
  56.0 degrees,
  budget 32.0 threads,
  13.4 in use,
  no event at or over the limit since 05:06:20.
- Read at 09:25:27:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 09:17;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.

##### The wrapper under the gate container's Git: a sixth review finds two more things in the test helper; both are limits, and the doc is what goes back (2026-11-15T09:22:40-05:00)

Not final and not approved:
what one review reports,
what the coordinating session read and measured to weigh it,
what the advisor said,
and what was queued.

- **The review** of `d73a209b3e`,
  ended 09:12:56,
  read three files in full and found no defect in what the branch is for.
  Two things in the tests' bounded helper,
  both reproduced:
  a query killed by a `SIGKILL` of its own or from outside,
  after the bound's last look and before the helper's signal,
  is reported as ended at the bound;
  and after an answer that says a descendant still holds a pipe,
  the helper's reader and writer threads stay blocked while the descendant holds it.
- **Read and measured**:
  - `waitid(2)` fills in the child's number,
    the child's user,
    the signal and how the child ended,
    and nothing about who sent the signal
    (the manual on this machine),
    so no code can tell the two deaths apart;
  - the helper has four callers outside its own tests,
    all queries of real Git
    (`--version` and reads of configuration),
    all asserting that the query ended by itself inside its bound and that nothing holds its output;
    in the first case the bound has run out and such a test fails with either answer,
    and none of them leaves a descendant on its pipes;
  - the package's tests run under `cargo nextest run`,
    which starts a process for each test
    ([nextest's own account][nextest-process-per-test]),
    so a blocked thread ends with its test;
  - the queue line of 08:42 said the range changes four code files and the review listed three.
    The fourth is `testing/test_support.rs`,
    one line that re-exports the helper's names,
    so the review's reading stands.
- **Weighed**,
  after the advisor was asked:
  neither earns code,
  and the branch is still not sent to a pass on a dismissal.
  Both are sentences of the helper's doc that promise more than code can keep,
  which is why six rounds on this helper have not converged.
  The author's seventh run changes those sentences into stated limits and nothing else
  (`~/temp/agent/pi-runs/wrapper-under-the-gate-containers-git-states-two-limits-of-its-test-helper-prompt.md`,
  queued first at 09:22:40).
- **Adopted,
  open to veto**:
  the review after that run reads the commits added after `d73a209b3e` and nothing before them,
  with the two limits stated in its brief,
  since the whole range was read at that commit.
  A clean review of that delta sends the branch to a pass.
  The question kept for the owner,
  whether a branch whose only open findings are in tests may go to a pass,
  is not answered by this and stays.
- **A check added to every round**:
  before a review clears a branch,
  the count of code files the queue line gave for its range is held against the count the review says it read,
  and a file the review did not list is named and looked at.
  For pass 53 the two agree
  (five and five).
- **The temperature**,
  read at 09:17:32:
  55.3 degrees,
  budget 32.0 threads,
  8.0 in use,
  no event at or over the limit since 05:06:20.
- Read at 09:17:34:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 08:59;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.

[nextest-process-per-test]: https://nexte.st/docs/design/why-process-per-test/#:~:text=nextest%20runs%20each%20test%20in%20a%20separate%20process

##### Three reviews with findings (the lock-holders folder, the empty last answer, the silent tool command); the review brief answers; level 17 held its eight hours (2026-11-15T09:02:15-05:00)

Not final and not approved:
what three reviews and one author report,
how the coordinating session weighed them,
and what it did.

- **The lock-holders folder** (`3ac1254a73`),
  its fifth review,
  ended 08:56:34,
  16 of 16 files,
  three things,
  each reproduced against the built wrapper,
  none a repeat:
  - a symbolic link among `.git/worktrees` is followed,
    and a `HEAD.lock` in a folder outside the repository was unlinked;
  - a pass in the main worktree removes the record a linked worktree's `index.lock` needs and leaves the lock,
    and a commit there then fails on it;
  - a wrapper killed between starting Git and recording it leaves a lock no record explains,
    and a commit then fails on it.
- **Weighed**:
  all three go back.
  For the third,
  a suggestion marked as one:
  the process about to be Git writes its own record between `fork` and `exec`,
  since a parent that writes after the start always has a window and a child held for its parent deadlocks.
  The author is asked whether `main` has the second and third.
  It is also told of the process its last run left.
  Its fifth run is queued second
  (`~/temp/agent/pi-runs/lock-holders-folder-answers-its-fifth-review-of-2026-11-15-prompt.md`).
- **The driver's run whose last answer is empty** (`f50acb1bf3`),
  its seventh review,
  ended 08:55:30,
  20 of 20 files,
  two things,
  both reproduced,
  both in how a message is kept aside,
  nothing in what such a run is asked to do:
  two files whose inode numbers differ above 2^53 are taken for one and the claimed message is removed
  (`lstat` without exact numbers);
  a publication cut short and then an orphan's recovery give one message two kept names.
  **Weighed**:
  both go back,
  both small.
  The first is far from this machine's numbers:
  files written within the hour before 09:05 on the btrfs that holds both the run folders and the repository carry inode numbers of 742,143,321 and 20,758,558,
  against 2^53 at 9,007,199,254,740,992.
  Its fix is one option of one call.
  The author's eighth run is queued twelfth.
- **The driver's silent tool command** (`6b86edc7f6`),
  its first review,
  ended 08:55:49,
  9 of 9 files,
  four things,
  each reproduced against stand-ins that speak Pi's protocol:
  a recovery prompt nobody answers lets the run end `idle`;
  ends that come out of order take the wrong call out of the tally,
  because calls are matched by the tool's name and not by their identity;
  ending one command that is due ends a peer whose longer bound has not run out,
  because the abort is of the whole operation;
  an abort nobody answers is recorded as an ending.
  **Weighed**:
  all four go back.
  The author's second run is queued seventh.
  Until this branch is in `main` the round's own check for silent runs stays.
- **The review brief that says what the change under review is**,
  its author's fourth run,
  ended 08:58:33 at `6e7021c03e`:
  four findings answered with controls that fail with their fix out
  (a review file is put in place by a link that only one writer wins;
  a range is of the tip and not of the branch's name;
  spans are compared byte for byte);
  the fifth stays the owner's question of 05:45:58.
  199 suites pass.
  The line the starter prints for an unfinished review now names the review and says that none was started.
  Its review is queued ninth
  (`main...6e7021c03e`,
  seventeen code files that are not tests).
  **Adopted,
  open to veto**,
  for the author's second open question:
  a dot name a killed writer left in a review's folder stays,
  since nothing reads it and removing a live writer's would be worse.
- **The drive probe at level 17** ended at about 09:00 after its eight hours without two slow readings in a row,
  so the level stands.
  Since the snapshot cleanup ended at 01:45:02:
  434 readings,
  27 of them a second or more,
  one on the home drive
  (1,361 ms) and 26 on the repository's drive
  (longest 14,842 ms).
  The next probe at level 17 was started at 09:02 for another eight hours
  (background task `ba4wnljg6`).
- **The temperature**,
  read at 08:59:55:
  53.5 degrees,
  budget 32.0 threads,
  8.9 in use,
  no event at or over the limit since 05:06:20.
- Read at 08:59:56:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 08:46;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going,
  none silent for twenty minutes.
  None of the three resumed sessions is named by the credential scan.
  The queue held 86 entries at 09:02:15.

##### mpm-shadow: an install that removes no version goes back with four findings and one stated limit; the removal of old versions answers and goes to review (2026-11-15T08:47:49-05:00)

Not final and not approved:
what one review and one author report,
how the coordinating session weighed them,
what it read on `main`,
and what it queued.

- **An install removes no version** (`3f4ac7efdf`),
  its fifth review,
  ended 08:43:46,
  25 of 25 files,
  five things,
  each reproduced in a disposable copy through the package's own test task,
  none a repeat:
  - a lock row whose `packageId` is `../../outside` makes the cleanup read and delete a folder outside the store;
  - a removal killed before it claims the version leaves its downloads under a removing name,
    and the recovery deletes them though the version is still there;
  - a child stopped at its bound can leave a descendant in a session of its own that writes after `run` returns;
  - a killed child nobody has collected counts as a live owner,
    so later installs and removals of that version wait out its claim;
  - a version held by a process that cannot be described is taken for unused.
- **Weighed**:
  four go back.
  The third is taken as a limit and gets a sentence in the runner's doc:
  reaching a descendant that left its parent's group and parentage takes a control group around each child,
  and ending everything in one would also end helpers meant to outlive the command.
  For the last,
  the branch is asked to answer as the removal of old versions already does
  (keep what such a process may hold),
  which keeps the two branches alike until the owner answers the question kept at 05:22:17.
  The author's fifth run is queued tenth
  (`~/temp/agent/pi-runs/mpm-shadow-install-removes-no-version-answers-its-fifth-review-of-2026-11-15-prompt.md`).
- **Read on `main`**,
  because the first deletes outside the store:
  `main` holds neither `toolchain/store_trim.rs` nor `toolchain/store_versions.rs`.
  The cleanup the finding is in exists on the branch alone,
  so the installed `mpm-shadow` does not have it.
- **The removal of old versions**,
  its author's third run,
  ended 08:42:14 at `45c0b46705`:
  the eighth review's eight tests all failed at the old tip and seven pass now;
  the eighth is written against the old shape and its two halves have controls of their own.
  Thirteen places that removed or renamed,
  five of them with nothing proving the object,
  are now one function that reads the facts again at the instant it acts and answers "kept" for anything it could not read whole.
  Nine controls each fail with their fix out.
  Counted here,
  read-only:
  109 versions,
  49.6 GiB;
  the decision before would remove 27 versions,
  25.3 GiB,
  and all 27 are kept by the rule for the fifteen processes that cannot be described,
  as the question kept at 05:22:17 says.
  872 tests and 89 controls pass.
  Its review is queued eleventh
  (`main...45c0b46705`,
  fifteen code files that are not tests).
- **The temperature**,
  read at 08:46:30:
  53.9 degrees,
  budget 32.0 threads,
  6.2 in use,
  no event at or over the limit since 05:06:20.
- Read at 08:46:30:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 08:41;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.
  The queue held 86 entries at 08:47:49.

##### Two authors answer and go to review: the wrapper under the gate container's Git, and the process that holds a file open in a worktree (2026-11-15T08:42:01-05:00)

Not final and not approved:
what two authors report and what the coordinating session queued.

- **The wrapper under the gate container's Git**,
  its author's sixth run,
  ended 08:38:37 at `d73a209b3e`:
  both findings of its fifth review answered in the tests' bounded helper.
  The helper owns its wait
  (`try_wait` each millisecond,
  no second thread that collects the query),
  signals the group it leads at the bound,
  and takes the ending from the status the wait returns,
  never from whether the signal could be sent;
  that also closes one of the two findings weighed as a limit at 07:35,
  without more code.
  An input a descendant still holds is said in the answer
  (`input_held`) and no longer ends in a panic.
  Both controls fail with the fix out,
  the first at a seam
  (`waitid(WNOWAIT)`) and not by a count of attempts.
  The typed-value sweep takes 31.5 s where it took 24.9 s with the blocked wait,
  which the author reports as the cost.
  47 of 47 named tests pass at four CPUs with `main` at `0.6.1-alpha.41` merged.
  Its review is queued third
  (`main...d73a209b3e`,
  four code files that are not tests).
  Seven of the gate's standing failures wait on this branch.
- **The process that holds a file open in a worktree**,
  a fresh run,
  ended 08:37:09 at `3c43b9142a`.
  The gate's failure
  (`worktree_process_inside`,
  in two gates) was the control's:
  the walk of the process table ran before the helper `tee` held its file,
  which takes a third of a millisecond here.
  The control now waits for the helper's own word,
  and a second control makes both orders happen.
  The author also found a hole in the reading itself:
  a process whose working folder is readable and whose table of open files is refused
  (`EACCES`) was answered "holds nothing".
  It is now "may hold one",
  bounded by the same age rule a hidden folder gets;
  unbounded it kept every worktree on this machine,
  because one long-lived program of the desktop refuses that table.
  No cost to a removal is measurable
  (ratios 0.93 to 1.01 over five interleaved rounds).
  Left alone and named:
  a process table that cannot be listed still answers "nothing inside".
  Its review is queued seventh
  (`main...3c43b9142a`,
  one code file that is not a test).
  The change to the reading meets the question kept for the owner at 03:06:17
  (the removal guard and hidden processes);
  this branch uses the rule that question is about
  (a hidden process younger than the worktree keeps it),
  so the owner's answer there decides this one too;
  the question is still open.
- **The temperature**,
  read at 08:41:30:
  56.3 degrees,
  budget 32.0 threads,
  15.2 in use,
  no event at or over the limit since 05:06:20.
- Read at 08:41:32:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 08:35;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The queue held 86 entries at 08:42:01.

##### The driver's brief writer for tests: nothing found in what it does with a change to tests; two findings about who owns a review's folder (2026-11-15T08:36:37-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The brief writer that takes a change to tests alone** (`b51b230eb2`),
  its seventh review,
  ended 08:31:20,
  16 of 16 files,
  two things,
  both in the claim of a review's folder:
  - reproduced:
    two starts each take over a dead owner's folder,
    because the taker removes the owner's path after its look and without asking whether it is still the record it read;
    both return as owner and both write the folder's files;
  - by reading:
    the owner recorded is the command that writes the brief,
    and the review's unit outlives that command;
    with the command killed after the unit started,
    the next start of that branch takes the folder and starts a second review beside the first.
- **Weighed**:
  both go back.
  The first is the lock-free rule not yet met
  (one atomic step that only one taker wins).
  The second is a claim,
  to be shown by a control with a stand-in unit first;
  if it holds,
  the folder's owner is the review's unit and a taker must see that unit gone by the manager's own answer.
  The author's eighth run is queued ninth
  (`~/temp/agent/pi-runs/review-brief-writer-for-tests-answers-its-seventh-review-of-2026-11-15-prompt.md`).
  Until this branch is in `main`,
  a review of a change to tests alone is still written by hand.
- **The temperature**,
  read at 08:35:34:
  61.5 degrees,
  budget 32.0 threads,
  24.6 in use
  (17 runs going where 14 were going six minutes before,
  pass 53's unit among them),
  no event at or over the limit since 05:06:20.
- Read at 08:35:37:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 08:29;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.
  The queue held 86 entries at 08:36:37.

##### The record of another boot is clean and goes to pass 53; the push stop and the killed-Git lock go back; two gate controls have their cause; the launcher goes to review (2026-11-15T08:32:03-05:00)

Not final and not approved:
what three reviews and two authors report,
how the coordinating session weighed them,
and what it did.

- **The record of another boot** (`5879fd0613`),
  its review,
  ended 08:26:06,
  five of five files,
  four controls run by name,
  **no defect found**.
  It goes to **integration pass 53**,
  queued first
  (`~/temp/agent/pi-runs/integration-pass-53-with-a-holders-identity-spelled-another-way-never-taken-for-gone-prompt.md`).
  One of the gate's standing failures is this branch's.
- **The stop of a stopped push** (`2da23e4478`),
  its second review,
  ended 08:26:00,
  four of four files,
  one thing,
  reproduced:
  the helper that runs a job "no longer than" a duration applies the whole duration to the wait for a permit and again to the wait for the job,
  so a stop with a ceiling of one second answered after 1.35 s,
  and can take almost twice its ceiling.
  **Weighed**:
  it goes back;
  the branch's name is that a stop ends within its bound.
  The author is asked to fix the helper with one deadline and to list its other callers.
  Its third run is queued sixth.
- **The lock a killed Git left,
  for a reference lock** (`6c2272132b`),
  its third review,
  ended 08:25:04,
  13 of 13 files,
  three things,
  each reproduced with the production functions,
  none a repeat,
  and nothing against the limit the SPEC states for the bounded runner:
  a sweep at the same time removes the process record a new lock's binding needs;
  clearing an old lock removes the PID file a new lock at that name inherited;
  a lock made together with its folder is not in the watch
  (the code's own comment says it is missed).
  In each the lock stays and the next commit fails on it.
  **Weighed**:
  all three go back,
  as one shape,
  with the table of looked-then-acted places asked for first.
  Its author's fourth run is queued eighth.
- **The three gate controls that failed for the first time**,
  a fresh run,
  ended 08:24:49 at `760ed393d2`.
  Two have their cause,
  in the test both times,
  shown by arms in both gate images:
  the reader of a process's CPU counters lost a thread between listing it and reading its file;
  the stand-in journal read nothing until the commit returned,
  so on a slow machine its socket filled and one entry fell back to standard error
  (the image before pass 51 fails the same way at a quarter of a CPU,
  so pass 51 is not the cause).
  Both fixed in the tests,
  with a guard for the first.
  The third,
  `real_cargo_leaves_a_stale_lockfile_as_checked_out`,
  did not fail in eleven arms;
  the gate's lines say the fill's first clean was ended by a signal 9 from outside the runner.
  All three passed in the two gates since.
  The author's second run is queued thirteenth,
  to settle the third by the run it named and to make that control's failure say the fill's own reason;
  its review follows.
  That author ran `printenv CARGO_TARGET_DIR`
  (one name,
  no credential) and `du` of the whole scratch root once
  (223 GiB),
  and says so;
  its next brief names both.
- **The driver's launcher ends when its run has ended**,
  its author's second run,
  ended 08:26:58 at `090e416990`.
  Its review is queued fourteenth
  (`main...090e416990`,
  35 code files that are not tests).
  Two things it noticed and left:
  a `putEndedReviewsBack` test can fail when a summary and its bound fall in one millisecond
  (added as a sighting to the queued brief on the driver's suites);
  and a wrapper process whose folder is a run's worktree counts as that run's own work,
  which is how three launchers waited six hours,
  now bounded at thirty minutes.
- **Two processes an ended review left**,
  named by that author and stopped by the coordinating session at 08:30:26:
  scopes `run-p1152543-i34590644.scope` and `run-p3806427-i41497819.scope`,
  each one `node` holding a lock of the pnpm override lock shim's review with a timer that never ends,
  23 and 19 hours old,
  working in that review's folder,
  with no going run of that review.
  Both are gone.
- **The temperature**,
  read at 08:29:09:
  52.1 degrees,
  budget 32.0 threads,
  3.6 in use,
  no event at or over the limit since 05:06:20.
- Read at 08:29:13:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 08:23;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  14 runs going,
  none silent for twenty minutes.
  None of the three resumed sessions is named by the credential scan.
  The queue held 87 entries at 08:32:03.

##### The drawn shadow tree: a file lost from a commit's scratch can end in a commit nobody wrote; the address-space controls have one small finding left (2026-11-15T08:25:36-05:00)

Not final and not approved:
what two reviews report,
how the coordinating session weighed them,
what it measured,
and what it queued.

- **The drawn shadow tree** (`2c9848ce0a`),
  its sixth review,
  ended 08:18:41,
  15 of 15 files,
  the wrapper built,
  four things,
  three reproduced through the built wrapper at the branch's own pause after the shadow is built,
  none a repeat:
  - with `MERGE_HEAD` deleted from the shadow,
    a merge's commit exits 0 with one parent,
    and the real `MERGE_HEAD` is removed;
  - with the private `commit.index` deleted,
    the commit exits 0 with the empty tree,
    every tracked file gone from history;
  - with the shadow's `reftable` deleted,
    the commit fails with Git's I/O error and is not built again;
  - by reading:
    the sweep lists a tree as stale and removes it later without asking again,
    which needs a step of the wall clock inside a window of microseconds.
- **Weighed**:
  all four go back.
  The first two are the gravest outcome a commit has,
  whoever removes the file.
  The author is asked to hold the commit that Git made against what was captured
  (its parents;
  its tree,
  or at least never the empty tree where the captured index held entries)
  before the branch moves and before the real merge state is touched,
  as a suggestion marked as one,
  and to say why its shape covers every file and every instant.
  It is asked first whether `main` has the first two,
  by a run against the wrapper built from `main`.
  Its seventh run is queued second
  (`~/temp/agent/pi-runs/drawn-shadow-tree-answers-its-sixth-review-of-2026-11-15-prompt.md`).
- **Measured here**,
  because the second could have happened already:
  of 15,161 commits on every ref of this repository since 2026-11-01,
  none has Git's empty tree.
  That says no commit here ended that way;
  it does not say `main` cannot do it,
  which the author's run decides.
- **The controls of a service under an address-space limit** (`f24d1b9ebd`),
  their third review,
  ended 08:19:53,
  six of six files,
  the binary tests compiled and four controls run by name,
  one thing,
  by reading,
  and no other defect:
  the case above the boundary may be refused without the control failing,
  because any landing of the sweep satisfies the count.
  Read here as well:
  the control's doc says that case "carries the landing",
  and the assertions do not hold it to that.
  **Weighed**:
  small,
  and still worth its fix,
  so by the reading adopted at 05:45 it counts as open.
  Its author's fifth run is queued fifth,
  asked to find which is true
  (the case always lands,
  or the doc says too much) and to write that.
  It is the last thing between this branch and a pass.
- **The temperature**,
  read at 08:23:21:
  56.3 degrees,
  budget 32.0 threads,
  15.5 in use,
  no event at or over the limit since 05:06:20.
- Read at 08:23:22:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused in either filling unit since 08:13;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  Neither resumed session is named by the credential scan.
  The queue held 86 entries at 08:25:36.

##### The gate on `0.6.1-alpha.41` fails 13 of 9,125: pass 52's three library tests pass; the filling unit is restarted (2026-11-15T08:17:41-05:00)

Not final and not approved:
what the gate printed and what the coordinating session read from it.

- **The gate** on `d28b29240c` ended 08:17:21:
  9,125 run,
  9,112 passed,
  13 failed,
  28 skipped,
  751 s,
  under the CPU budget and the power-saver profile as the two gates before it
  (`~/temp/agent/gate/keep/failing-tests-of-the-gate-on-d28b29240c-against-the-four-gates-before-it.txt`;
  panics in `panics-of-the-failing-tests-of-the-gate-on-d28b29240c-2026-11-15T075908.txt`).
  All owed steps of this release are done.
- **Against the gate on `0.6.1-alpha.40`**
  (18 failed):
  - the three library tests of pass 52 pass
    (`a_lane_that_panics…`,
    `a_step_left_running_on_the_runtime…`,
    `a_server_that_takes_the_connection…`);
  - three of the five controls of the long runtime directory pass,
    with nothing changed in them
    (`service_provision_refusals_before_the_wait::tests::` three times).
    In the gate before,
    each of them stopped on a tag that "does not fit 7 bytes",
    in threads numbered 106734 and up;
    in this gate the tests near them carry five-digit numbers.
    That fits the review of that branch,
    which found the room these controls leave depends on the width of the process number;
    this gate did not show it by itself.
    The branch is with its author;
  - `owed_push_tests::a_landed_commit_holds_its_push_where_no_round_runs_it` fails,
    as in two of the four gates before,
    on its fixture's removal
    (`DirectoryNotEmpty`);
    it has a run that owns it.
- **What stands**,
  12 that failed in each of the four gates before:
  seven of the Git version
  (with its author for its test helper),
  two of the long runtime directory
  (with its author),
  one of the record of another boot
  (review queued),
  and two that the lock-holders branch answers
  (review queued).
- **The unit that fills free places** was restarted between two of its rounds at 08:15:31,
  at level 17,
  as `fill-free-places-and-put-ended-reviews-back-at-level-17-20261115T081531`
  for another eight hours;
  the unit before it had been due to end at about 09:00.

##### The lock-holders folder answers its four findings and goes to review; the push of a branch that is not checked out goes back with four races (2026-11-15T08:15:00-05:00)

Not final and not approved:
what one author and one review report,
how the coordinating session weighed them,
and what it did.

- **The lock-holders folder**,
  its author's fourth run,
  ended 08:09:23 at `3ac1254a73`:
  the four findings answered,
  each control failing with its fix out
  (the fourth hangs until an outer bound of 90 s without its fix and answers in 48 ms with it).
  A Git child whose record cannot be written is stopped and reaped before it can take a lock;
  a child that already died is still named,
  from `/proc/<pid>/stat`,
  which keeps its start tick until its parent reaps it;
  this holds at every place the wrapper starts a Git that may take a lock.
  The walk goes over exact lock names;
  every record is opened as a plain file;
  above 4,096 records the proof answers "unknown".
  The author first built the other shape
  (the child held in `pre_exec` until the record is written) and found that it deadlocks every start,
  because `Command::spawn` waits for the child to reach `execve`.
  No cost is measurable
  (ratio 0.98 over eight interleaved rounds).
  The author confirms by its own run that `main` still has the first finding's window.
  639 library tests and 38 binary tests pass at four CPUs.
  Its review is queued fourth
  (`main...3ac1254a73`,
  nineteen code files that are not tests).
- **That run's summary carries a work problem**,
  `ESRCH: no such process, read '/proc/1111152/comm'`:
  one more sighting of the driver's scan of leftover work reading a process that ended meanwhile,
  which has an author.
- **That run left one process**,
  found by the round's check and stopped by the coordinating session at 08:14:19:
  scope `run-p1632651-i89661822.scope`,
  started 06:33:55,
  one task,
  the branch's own test binary run with `--exact` for its new control
  `a_git_that_dies_before_its_identity_is_read_is_still_named_and_its_lock_is_cleared`,
  3 min 30 s of CPU,
  asleep since.
  It is the deadlock the author describes,
  left from the shape it gave up.
  The author's own check for leftovers filtered `ps` by the names of its tools and did not see a test binary.
- **The push of a branch that is not checked out** (`4ca7aebcdb`),
  its seventh review,
  ended 08:08:56,
  19 of 19 files,
  four things,
  each reproduced against the production functions at the branch's own test windows,
  none a repeat:
  an edit staged between the list of stale paths and their write is overwritten in the index and the file;
  a record whose writer is alive is skipped and the commit that follows records the old tip's tree as a child of the merge;
  an `update-ref` whose answer comes after its deadline leaves the record naming the resident service for its whole life;
  a checkout that publishes its `HEAD` after the listing of holders loses its only record.
- **Weighed**:
  all four go back;
  each loses a person's edit or makes a commit that reverses a merge.
  All four are one shape,
  looked and then acted,
  as the findings of the six reviews before were.
  The author is asked for a table of every such place in the range and which kind each now is,
  before the code;
  what a command does when another owner's repair outlasts its bound is left to it,
  to come back as a question for the owner where the project's sentences cannot all hold.
  Its ninth run is queued seventh
  (`~/temp/agent/pi-runs/push-of-a-branch-that-is-not-checked-out-answers-its-seventh-review-of-2026-11-15-prompt.md`).
- **The temperature**,
  read at 08:13:21:
  56.6 degrees,
  budget 32.0 threads,
  15.6 in use,
  no event at or over the limit since 05:06:20.
- Read at 08:13:24:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 08:09;
  no launcher had outlived a run;
  16 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.
  The queue held 86 entries at 08:15:00.

##### The landing that never waits has one finding left; the driver's brief writer for every kind of code file answers and goes to review (2026-11-15T08:10:33-05:00)

Not final and not approved:
what one review and one author report,
how the coordinating session weighed them,
and what it queued.

- **The landing that never waits** (`ff4fc2a1fb`),
  its review,
  ended 08:07:34,
  45 of 45 files and the diff to its last line,
  **one thing**,
  reproduced at the blocking budget's own interface,
  the service's sequence around it by reading:
  a look of the slow lane that runs out at its 120 s gives back its slow-work permits,
  while the jobs it started keep their general places until they really end.
  Replacement work then takes the freed permits and the last general place:
  three slow jobs under a limit of two,
  every general place held,
  and each later round of pushes and upkeep refused for as long as the first storage operations stay stuck
  (`general places free=0`,
  a job of the client's path `NotRun`,
  and `Ran` once the sleepers were let go).
- **Weighed**:
  it goes back.
  It needs storage operations stuck past two minutes,
  which this machine's home drive has come near
  (stalls of up to 109 s on 2026-11-15),
  and it breaks the branch's own sentence,
  that slow work never takes the places the rest needs.
  The author is asked to tie the permit to the job and not to the waiter,
  and to list every other permit or place tied to a waiter whose work outlives it.
  Its fourth run is queued fifth
  (`~/temp/agent/pi-runs/landing-never-waits-answers-its-third-review-of-2026-11-15-prompt.md`).
  Passes 29 and 34 still wait on this branch.
- **The driver's brief writer reads every kind of code file**,
  its author's third run,
  ended 08:04:26 at `89c1554737`:
  the three findings answered.
  What a change is
  (tests,
  code,
  or nothing a review reads) is one table of 64 rows,
  generated from the rule and walked by a test;
  a file a review cannot judge is left out by name with the reason;
  Git's listings are asked with `-z` and read byte for byte,
  so a name Git would quote is the name the brief shows
  (seven hard names by `core.quotePath` on and off,
  14 of 14).
  Three controls fail with their fix out.
  199 suites pass on the second whole run;
  two timing-sensitive driver tests failed in the first and passed alone,
  the subject of the run queued at 06:57.
  It touched `review-brief.ts` and the brief template,
  which the review brief's coverage branch also changes;
  whichever goes into `main` second merges the other.
  Its review is queued twelfth
  (`main...89c1554737`,
  eleven code files that are not tests).
- **The temperature**,
  read at 08:09:00:
  52.4 degrees,
  budget 32.0 threads,
  5.6 in use,
  no event at or over the limit since 05:06:20.
- Read at 08:09:01:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 08:03;
  one launcher had outlived its finished run and was stopped
  (the long runtime directory's review);
  no process worked inside a worktree whose run was not going;
  15 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.
  The queue held 86 entries at 08:10:33.

##### Three reviews, each with reproduced findings: the landed removal, the journal branch, the long runtime directory's controls (2026-11-15T08:06:19-05:00)

Not final and not approved:
what three reviews report,
how the coordinating session weighed each finding,
and what it queued.

- **The landed removal** (`746040080c`),
  its ninth review,
  ended 07:58:56,
  22 of 22 files,
  three things,
  each reproduced through the built wrapper,
  none a repeat:
  - a shell alias with an inner `-C` is checked in the command's repository and removes in another,
    where the direct removal had been refused;
  - an alias whose shell builds the words
    (`!action=remove; git worktree $action`) passes the check of its text and deletes a worktree with its hidden edit;
  - an independent repository inside an ignored folder of the worktree is in none of the checks,
    and the unforced removal deleted it with the only name of its commit.
- **Weighed**:
  all three go back.
  The first two are one thing:
  nine reviews have each found an alias its text's reader does not cover,
  and a text a shell will run cannot be read to the end.
  The author is asked to say why its shape leaves no such spelling,
  with a suggestion,
  marked as one,
  that the guard stand where the removal is asked for
  (the Git a shell alias reaches being the wrapper).
  The third meets the owner's "Delete ignored,
  spare busy" of 2026-11-12,
  which was asked and answered about files Git ignores.
  **Adopted,
  open to veto,
  and kept as a question**:
  a Git directory holding a commit no other repository names is Git work and not an ignored file,
  so the removal refuses,
  names it,
  and has the opt-out;
  an ignored folder with no repository in it is deleted and logged as decided.
  The author is also asked for the cost of that look on a worktree with a large ignored tree,
  with a bound.
  Its fourteenth run is queued third
  (`~/temp/agent/pi-runs/landed-removal-answers-its-ninth-review-of-2026-11-15-prompt.md`).
  The removal guard stays held behind it.
- **The service a test starts and the user journal** (`d6219a98ee`),
  its fourth review,
  ended 08:00:12,
  8 of 8 files,
  three things,
  each reproduced at a seam,
  none in what the service does:
  the panic for a service that left early can quote nothing because it does not wait for the copy;
  letting the copy seam go sends 64 permits and leaves a sixty-fifth copier waiting;
  the source guard's mask does not read an escaped character literal,
  so `'\"'` hides a start with inherited streams from both layers of the guard.
  **Weighed**:
  all three go back,
  each small;
  the third is a guard that a legal spelling walks past.
  Its fifth run is queued tenth.
- **The long runtime directory's controls** (`0bcc1fc7fc`,
  a change to tests,
  their support and the image),
  its second review,
  ended 08:02:09,
  8 of 8 files,
  built into an image and run over homes of three lengths and process numbers of two widths,
  four things,
  all reproduced:
  - **dismissed**:
    the boundary controls take their lengths from the code's own constants,
    so a planted one-byte error leaves them passing.
    Both planted errors did fail a control in the same run,
    one of them the control that binds against the kernel,
    and the project's rule for tests is that values come from the named constant;
  - the helper that picks a parent leaves a directory wherever it picks,
    this machine's `~/temp/agent` among the places;
  - the control for a runtime directory that cannot be made leaves its file and link,
    and the next run with the same process number fails on them;
  - two binary controls still pass or fail by the length of `HOME`.
  Its third run is queued sixth.
  The author is asked to count,
  and not remove,
  what earlier runs of these controls left directly under `~/temp/agent`.
  Five of the gate's standing failures wait on this branch.
- **The temperature**,
  read at 08:03:08:
  53.8 degrees,
  budget 32.0 threads,
  7.0 in use,
  no event at or over the limit since 05:06:20.
- Read at 08:03:11:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 07:53;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going,
  none silent for twenty minutes.
  None of the three resumed sessions is named by the credential scan.
  The queue held 86 entries at 08:06:19.

##### `0.6.1-alpha.41` is installed; its sample commit took 5.6 s behind the new service's start-up reads of its state directory (2026-11-15T08:00:08-05:00)

Not final and not approved:
what the release's steps printed,
what the coordinating session measured,
and where it sent the measurement.

- **Release `0.6.1-alpha.41`**
  (pass 52):
  published 07:57:03,
  installed 07:58:14
  (`git --version` names it),
  lock commit `d28b29240c`.
  The container gate started 07:59:08 on `d28b29240c`
  (log `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-d28b29240c-20261115T075908-0500.log`;
  its verdict is waited for in the background).
  The fuzz sidecar's type check on `main` exited 0 at 07:59:48.
- **The sample commit took 5,612 ms**
  (5,577 ms in its timing line,
  4,706 of them waiting for the service's answer),
  where the five installs before took 1,366 to 2,452 ms.
  It landed.
  It is over the five seconds of the commit-time rule.
- **Where the time went**,
  from the `at_ms` of the service's own lines:
  the new service was ready at 07:58:09.566 and warmed its rules by 09.575;
  its line "removed the records of 10 old finished batches" came at 13.203,
  3,628 ms later;
  the batch was formed at 14.428.
  The same span in the two starts before was 106 ms (47 records) and 40 ms (13 records).
- **Read on `main`**
  (`service/service_server.rs`,
  the lines before that log line):
  on the landing thread,
  before it reads the queue,
  the service restores its plan and watch,
  settles open batches,
  removes old finished records,
  and reads what landed,
  all in its state directory on the home drive;
  a request that arrives meanwhile waits,
  as the comment there says.
  Which of those steps took the 3.6 s is not known,
  no line says it.
  The drive probe,
  once a minute,
  read the home drive at 23 ms and 2 ms on either side,
  which neither shows nor rules out a stall of a few seconds.
  Pass 52 changed no code on this path
  (three test files and `foundation/lazy_runtime.rs`).
- **Sent to** the author of the commit that does not wait behind the service's writes to another drive,
  whose second run was still queued:
  the sighting is added to its brief as one more place of its own sentence,
  with the rule that nothing lands before the recovery is over left standing.

##### The credential masking is not ready: its second review finds ten more roads; the twelve-hour commit has its cause, on its branch alone (2026-11-15T07:55:03-05:00)

Not final and not approved:
what one review and one author report,
how the coordinating session weighed them,
and what it queued.

- **The credential masking** (`0f8b0387a9`),
  its second review,
  ended 07:48:39,
  27 of 27 files,
  ten things,
  each reproduced with made-up values,
  a stand-in Pi and Pi's own installed functions;
  no real Pi,
  provider or credential file was used.
  A value still reaches a provider or a kept file:
  a resumed session's old messages in a compaction request;
  standard error cut at the hold-back boundary;
  a value as an object's key;
  a `toJSON` method the mask keeps;
  the details of a tool result that was withheld.
  A run starts or ends as clean although something was not covered:
  an age identity that cannot be read;
  a shell assignment the reader cannot give;
  a session rewrite that fails after the feed is closed.
  Somebody else's data is lost:
  an entry appended while the session is replaced;
  a file in the output folder that Pi never made.
  **So the masking is not merged,
  the canary is not run,
  and the owner's rotation still waits.**
- **Weighed**:
  all ten are worth their fix.
  Two reviews found twenty-two roads between them and the second found none of the first's again:
  each fix held,
  and the list of roads was complete neither time.
  The author is resumed,
  its third run,
  and asked for three shapes in place of ten answers:
  the mask works on what will be serialised and hands back plain data;
  one matcher for every stream holds back whatever may still become a match;
  every source and every kept place has three answers,
  and "could not" stops the run or makes its end not clean
  (`~/temp/agent/pi-runs/value-of-the-secret-environment-answers-its-second-review-of-2026-11-15-prompt.md`,
  queued fourth).
- **The commit service started by the wrapper itself**,
  its author's tenth run,
  ended 07:51:49 at `d26f339e8e`.
  The commit that ran twelve hours has its cause,
  shown by a bounded rerun
  (99,475 `connect` calls in about seven seconds):
  the loop that reaches the service took one arm,
  `StartAttempt::Greeted => continue`,
  past its bound and its pause,
  and a look's patience fell to one millisecond while the answer was read for a second.
  Fixed,
  with a control that fails at its own ten seconds without the fix.
  **That arm is not in `main`**:
  a search of `main` finds no `StartAttempt::Greeted` and no `start_seamed`;
  both are in files the branch adds.
  The review's five scripts no longer reproduce,
  and its six findings are answered.
  The branch stands 431 commits behind `main` and a merge stops at fifteen conflicts,
  among them `landing/service_messages.rs`,
  which pass 51 also rewrote.
  The author is resumed,
  its eleventh run,
  for that merge and the whole round after it
  (`~/temp/agent/pi-runs/commit-service-started-by-the-wrapper-takes-main-as-it-stands-prompt.md`,
  queued thirteenth);
  its review follows.
- **The temperature**,
  read at 07:53:20:
  54.3 degrees,
  budget 32.0 threads,
  8.6 in use,
  no event at or over the limit since 05:06:20.
- Read at 07:53:20:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 07:47;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  Neither resumed session is named by the credential scan.
  The queue held 86 entries at 07:55:03.

##### Integration pass 52 is in `main` and `0.6.1-alpha.41` is dispatched; the driver's notice of a silent tool command is built and goes to review (2026-11-15T07:48:14-05:00)

Not final and not approved:
what one pass and one author report and what the coordinating session did.

- **Integration pass 52** ended 07:46:28 at `070536cef5`,
  which holds `main` as it stood
  (`9bfdd11f91`,
  with passes 50 and 51 in it),
  and reports fit:
  the whole library suite with no failure,
  the tests the branch exists for passing by name inside it;
  two failures in the binary suite,
  both on the gate's known list;
  the two known TypeScript failures and no other.
  One thing it names before a release:
  `subvolume::the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree`
  failed once in a whole-suite run and passed alone,
  on no gate list;
  that control has a run that owns it.
  **Merged** as `ce4cba8bb6` (07:47:50),
  after checking that `main` held nothing the tip lacked.
  **Release `0.6.1-alpha.41` dispatched** at 07:48:00
  (run 43715673005);
  the install,
  the sample commit,
  the gate and the fuzz sidecar's type check follow.
  Three of the gate's eighteen standing failures are this branch's.
- **The driver notices a tool command that says nothing**,
  a fresh run,
  ended 07:43:11 at `6b86edc7f6`.
  "Said nothing" is no record of any kind from Pi,
  which is the record's own activity clock.
  After 600 s a `silence` line is written to the feed and into the summary,
  naming the command;
  after 3,600 s the command is ended the way the wall clock ends one,
  and the agent is told what was ended and why.
  Both values are options of the driver and come from a measurement of 2,346 feeds.
  A long honest command is not told from a hang:
  the ending sits above every honest silence measured,
  and an agent that knows a command will run long gives it the tool's own `timeout`,
  which the driver waits out and sixty seconds more.
  Controls fail with the fix removed,
  among them a descendant that holds the pipe.
  193 suites pass in the last whole run;
  four different existing tests failed in four earlier whole runs and pass alone,
  which is the subject of the run queued at 06:57.
  The launchers do not pass the new options yet,
  so the defaults hold for every run once this is in `main`.
  Its review is queued tenth
  (`main...6b86edc7f6`,
  twelve code files that are not tests).
  One commit's body does not name `README.md` although it changed it;
  the author says so and did not amend.
- **The temperature**,
  read at 07:47:23:
  52.1 degrees,
  budget 32.0 threads,
  2.7 in use,
  no event at or over the limit since 05:06:20.
- Read at 07:47:26:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 07:34;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The queue held 86 entries at 07:48:14.

##### The wrapper under the gate container's Git: a fifth review of its test helper; two findings go back, two are weighed as a limit by a measurement (2026-11-15T07:35:49-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The wrapper under the gate container's Git** (`c5a3fdf410`),
  its fifth review,
  ended 07:29:52,
  three of three files,
  four things,
  all in the tests' bounded helper:
  - reproduced:
    a query that left with its own status is reported as ended at the bound,
    because the ending is taken from whether the signal could be sent
    (`ending=AtTheBound code=Some(137)`,
    at a bound of one millisecond,
    on the thirty-first attempt);
  - reproduced:
    a query that answered leaves the helper in a panic after five seconds when a detached descendant still holds its input;
  - by reading:
    a kill of the group after the waiter collected the query could reach a new group of the same number;
  - by reading:
    the helper's own test kills a descendant by a number read back from a file after the descendant may have left.
- **Weighed**:
  the two reproduced ones make the helper say something untrue of what it did,
  and its doc promises the opposite;
  they go back.
  The two by reading both need the kernel to give a freed process number out again within microseconds,
  or within eight seconds.
  Measured here at 07:35:
  the largest process number is 4,194,304,
  and 92,150,289 processes were started in 167,920 s of uptime,
  about 549 a second,
  so the numbers come round about every two hours.
  Either sequence needs some thousand times that rate.
  They are taken as a limit and need no change.
  The author is resumed,
  its sixth run
  (`~/temp/agent/pi-runs/wrapper-under-the-gate-containers-git-answers-its-fifth-review-of-2026-11-15-prompt.md`,
  queued third).
- **What this costs**:
  the branch's own subject,
  the wrapper and its controls under the Git the gate's container installs,
  has had no finding since its second review;
  the last four rounds were all about one helper of its tests,
  and seven of the gate's eighteen standing failures wait on it.
  The question kept for the owner at 04:25:14
  (may a branch whose only open findings are in tests go to a pass) is this branch's question;
  the reading adopted there stays until the owner answers.
- **The temperature**,
  read at 07:34:26:
  55.1 degrees,
  budget 32.0 threads,
  12.0 in use,
  no event at or over the limit since 05:06:20.
- Read at 07:34:27:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 07:29;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.
  The queue held 87 entries at 07:35:49.

##### A review that read and ran nothing sends the commit behind the service's writes back with three claims (2026-11-15T07:29:43-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The commit that does not wait behind the service's writes to another drive** (`70486fc752`),
  its review,
  ended 07:24:48,
  eight of eight files and the diff,
  three things,
  all by reading;
  it ran nothing.
  By the reading adopted here,
  such a review clears nothing and its findings are claims that need a control first:
  the landing thread still opens and reads `<id>.decision` on the service's own drive for every request,
  with no bound,
  before the group's landing begins;
  a request the landing thread has taken is still said to be "not taken yet";
  and the line that says what a queue wait was in names the commit's own last write.
  **Weighed**:
  the first,
  if a control shows it,
  means the branch's sentence is not yet true,
  a read of that drive on the waiting path being the same dependence the write was;
  the second and third are what a waiting person reads,
  which the branch added.
  The author is resumed,
  its second run,
  with a control for each claim first
  (`~/temp/agent/pi-runs/commit-does-not-wait-behind-the-services-writes-answers-its-review-of-2026-11-15-prompt.md`,
  queued seventh).
- **The temperature**,
  read at 07:28:58:
  55.9 degrees,
  budget 32.0 threads,
  12.9 in use,
  no event at or over the limit since 05:06:20.
- Read at 07:29:02:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 07:17;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The resumed session is not named by the credential scan.
  The queue held 87 entries at 07:29:43.

##### The gate on `0.6.1-alpha.40` fails 18 of 9,124, every one a standing failure; two authors answer; a reading about the held push's holder gets a run (2026-11-15T07:17:57-05:00)

Not final and not approved:
what the gate printed,
what two authors report,
and what the coordinating session queued.

- **The gate** on `8e48a7a853` ended 07:17:54:
  9,124 run,
  9,106 passed,
  18 failed,
  28 skipped,
  741 s,
  under the CPU budget and the power-saver profile as the gate before it.
  All 18 failed in each of the four gates before
  (`~/temp/agent/gate/keep/failing-tests-of-the-gate-on-8e48a7a853-against-the-four-gates-before-it.txt`;
  panics in `panics-of-the-failing-tests-of-the-gate-on-8e48a7a853-2026-11-15T065910.txt`).
  Against the gate on `0.6.1-alpha.39`
  (26 failed):
  - the three refused-start controls pass,
    as pass 50 showed in the gate's images
    (`service_mode::` twice,
    and the provisioning control under its new name);
  - **the three that failed for the first time there pass here**
    (`an_idle_service_runs_no_work`,
    `a_service_on_the_journal_stream…`,
    `real_cargo_leaves_a_stale_lockfile…`),
    on the same held-down machine and with pass 51's code still in.
    So they come and go from run to run;
    one passing gate does not say why,
    and the fresh run that looks for their cause stays queued;
  - `lazy_runtime`'s control and `worktree_process_inside`'s pass here as well.
  What stands:
  seven of the Git version
  (review queued),
  five of the long runtime directory
  (review going),
  three library tests
  (pass 52 queued),
  two of the lock-holders folder
  (with its author),
  one of the record of another boot
  (review queued).
  All owed steps of this release are done.
- **The stop of a stopped push**,
  its author's second run,
  ended 07:12:27 at `2da23e4478`:
  a stop with no worker still reaps its child and judges the locks it left;
  a stop answers inside its bound while the blocking pool cannot sweep,
  and the sweep is recorded as owed with the repositories named.
  Every wait of a stop is listed with its bound in the module's doc.
  Both controls fail with the fix out
  (a zombie;
  300.6 ms against a bound of 100 ms).
  Two new constants,
  50 ms for the reap after the kill and 200 ms for the sweep after the stop,
  are marked by the author as questions for the owner;
  kept.
  Its review is queued eighth
  (`main...2da23e4478`,
  four code files that are not tests).
- **The record of another boot**,
  its author's second run,
  ended 07:13:25 at `5879fd0613`:
  the review's capitals reproduced,
  and two more respellings made a live holder gone
  (a leading zero on the start tick,
  a space before the birth).
  A part not in the one spelling the wrapper writes now answers "unknown";
  a control of five arms fails with the fix out.
  Its review is queued ninth
  (`main...5879fd0613`,
  five code files that are not tests).
- **From that author,
  a reading about `main`**:
  `landing/held_push_holder_and_verdict.rs` compares the held push's `boot/pid/birth` text the same way.
  Read by this session on `main`:
  `boot != current_boot_id()` answers "gone",
  and a live process whose birth differs as text answers "gone".
  What a wrong "gone" costs there is not known.
  A fresh run is queued twentieth to show it by controls and close it
  (`~/temp/agent/pi-runs/held-push-holder-spelled-another-way-is-never-taken-for-gone-prompt.md`).
- **The temperature**,
  read at 07:17:05 with the gate near its end:
  54.5 degrees,
  budget 32.0 threads,
  7.6 in use,
  no event at or over the limit since 05:06:20.
- Read at 07:17:06:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 07:11;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going;
  the long runtime directory's review 25 minutes into a build under its own thirty-minute bound.
  The queue held 87 entries at 07:17:55.

##### The driver's handling of an empty last answer is answered a seventh time and goes to review (2026-11-15T07:12:02-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **A run whose last answer is empty is asked to go on and never ends as finished**,
  its author's seventh run,
  ended 07:07:08 at `f50acb1bf3`,
  `main` merged.
  The review's four scripts reproduced at the old tip.
  What changed:
  a scan for work that cannot be read is a third answer,
  neither "work runs" nor "none",
  so the run waits within the bounds it has and is never told to go on;
  a process the kernel reports dead and unreaped is a driver that is gone,
  so its claim is recovered;
  reads and removals tolerate a folder another pass took away,
  and a keep recognises its own publication and makes no second copy.
  Seven controls fail with the fix out.
  190 suites pass.
  The author made two earlier controls of its own deterministic.
  Its review is queued twelfth
  (`main...f50acb1bf3`,
  23 code files that are not tests).
- **A run silent for twenty minutes,
  left alone**:
  the review of the long runtime directory sits in a command it started under `timeout 1800`,
  a build in a scope of four CPUs.
  It has a bound of its own,
  so nothing is ended;
  the next round reads it again.
- **The temperature**,
  read at 07:11:41:
  56.0 degrees,
  budget 32.0 threads,
  12.2 in use,
  no event at or over the limit since 05:06:20.
- Read at 07:11:43:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 07:00;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going.
  The queue held 86 entries at 07:12:02.

##### The lock a killed Git left is answered: one list says what a Git directory is; its review is told the one limit the branch states (2026-11-15T07:01:26-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The lock a killed Git left,
  for a reference lock**,
  its author's third run,
  ended 06:56:30 at `6c2272132b`,
  `main` merged.
  Both of the review's programs reproduced at the old tip.
  The second finding is answered:
  one list
  (`lock/git_directories_of_the_repository.rs`) now says what a Git directory is,
  for the pass and for the watch
  (the invocation's,
  the common one,
  every linked worktree's registration and every submodule's);
  `objects` and `logs` are skipped only directly below a folder of that list,
  and nothing under `refs/` is asked what it is.
  A control names references and namespaces called `objects`,
  `logs`,
  `worktrees`,
  `modules`,
  `HEAD` and `packed-refs`,
  each found and cleared,
  and fails with the fix out.
  Cost:
  paired median plus 0.3 ms on 38.9 ms,
  the differences on both sides of zero.
  The first finding stands by a dependency the branch states:
  the bounded runner writes no record of its child in this range,
  and that record comes with the lock-holders branch.
- Its review is queued tenth,
  with a brief the package wrote and two paragraphs added by hand:
  the range,
  and that the missing record of the bounded runner is a stated limit and not a finding,
  while a place where the code claims more than that is one
  (`~/temp/agent/change-reviews/git-policy-cli-lock-a-killed-git-left-for-a-reference-lock-answers-after-its-second-review/brief.md`).
  This is the second review brief extended by hand this night;
  the first was the masking's.
  Both need the same thing the package's writer cannot yet take:
  a paragraph of what the review must know beyond the diff.
  That belongs to the review brief's template,
  whose fresh run is going.
- **The temperature**,
  read at 07:00:44:
  56.9 degrees,
  budget 32.0 threads,
  13.9 in use,
  no event at or over the limit since 05:06:20.
- Read at 07:00:48:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 06:55;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The queue held 86 entries at 07:01:26.

##### `0.6.1-alpha.40` is published and installed on this machine and its gate is running; the last two unowned test problems get runs (2026-11-15T06:59:10-05:00)

Not final and not approved:
what the release's steps printed and what the coordinating session queued.

- **`0.6.1-alpha.40`** (integration pass 50):
  published 06:57:38 by GitHub's record
  (both Linux binaries);
  installed on this machine at 06:58:46 through the package's install task,
  which committed the lock
  (`8e48a7a853` is `main` after it).
  `git --version` prints `monochromatic-git-policy-cli 0.6.1-alpha.40, shadowing git at /usr/bin/git`.
  The sample commit took 1,447 ms;
  the service's journal held no line for it.
  The install's output is
  `~/temp/agent/install-of-0-6-1-alpha-20-on-this-machine-2026-11-13/keep/install-of-0.6.1-alpha.40-output.txt`.
- The container gate on `8e48a7a853` started 06:59:10
  (unit `gpc-gate-wrapper-next-alpha-on-8e48a7a853-20261115T065910-0500`,
  log `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-8e48a7a853-20261115T065910-0500.log`),
  again under the CPU budget and the power-saver profile.
  Expected to pass now,
  by pass 50's own runs in the gate images:
  the three refused-start controls
  (`service_mode::` twice and the provisioning control,
  which this release renames).
  The fuzz sidecar's type check on `main` with pass 50 in
  (at `619e92b5af`) ended 06:59:52 with exit 0.
- **Two more fresh runs** for test problems no run owned:
  - `bin/native-gate-main-tip.unit.test.ts` builds its throwaway checkout through the installed wrapper,
    so it fails with the session bus address unset and leaves units in the user's manager with it set
    (`~/temp/agent/pi-runs/gate-script-unit-test-builds-its-throwaway-checkout-without-the-installed-wrapper-prompt.md`,
    queued seventeenth).
  - cargo-shadow's two tests that pass or fail from run to run,
    reported 2026-11-14 with no failing output kept
    (`~/temp/agent/pi-runs/cargo-shadow-two-tests-that-pass-or-fail-from-run-to-run-have-their-cause-removed-prompt.md`,
    queued eighteenth).
  With these,
  every failing test named in this night's reports has a branch,
  a review,
  a pass or a queued run.
- The queue held 85 entries at 06:59:00.
- The next release of the wrapper is `0.6.1-alpha.41`.

##### Tests that fail inside a suite and pass alone, which no run owned, get two fresh runs (2026-11-15T06:57:30-05:00)

Not final and not approved:
what the coordinating session queued,
and why.

- Four tests were named this night by passes and authors as failing inside a whole suite and passing alone,
  with no run that owned them.
  By the project's rule such a test is a contention or ordering defect until measured otherwise.
  Two fresh runs from `main` are queued,
  one thing each:
  - the wrapper's two binary controls:
    `child_bound::a_git_step_past_its_bound_fails_the_commit_and_names_the_class`
    (pass 51:
    failed in the suite after 27.0 s with the commit succeeding although steps were stopped,
    passed alone in 7.5 s) and `package_repair::quiet_runs_the_repair_and_says_nothing_about_success`
    (pass 50's second round:
    the stand-in pnpm left no record,
    passed alone).
    The first may be the program's defect and not the test's,
    which the run is asked to decide by a run
    (`~/temp/agent/pi-runs/two-binary-controls-that-fail-inside-their-suite-and-pass-alone-have-their-cause-removed-prompt.md`,
    queued fifteenth).
  - the driver's two suites:
    `drive-pi-subagent` and `watch-pi-run`,
    each failing once at the default width with the machine busy
    (`~/temp/agent/pi-runs/driver-suites-that-fail-inside-a-loaded-run-and-pass-alone-have-their-cause-removed-prompt.md`,
    queued sixteenth).
  Both are told to make a slow machine by cutting the CPU share of the test's own container or scope,
  and by nothing else.
- Still with no run of its own:
  `bin/native-gate-main-tip.unit.test.ts`,
  which builds a throwaway checkout through the installed wrapper and so fails with the session bus address unset;
  cargo-shadow's two flaky tests.
- The queue held 83 entries at 06:57:30.

##### The review brief writer for a change to tests alone is answered a sixth time and goes to review (2026-11-15T06:55:46-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The review brief writer takes a change that touches tests alone**,
  its author's seventh run,
  ended 06:51:03 at `b51b230eb2`,
  `main` merged.
  The sixth review's two findings are answered by one owner record for a review's folder,
  taken only after there is something to review:
  two branches whose names give one folder are both briefed and the second start is refused before it asks for a brief;
  a starter that was killed leaves a record naming a dead process,
  which the same branch takes again.
  The controls fail with the fix taken out,
  among them one that really kills a child.
  The whole suite passes
  (197 suites),
  run four test files at a time,
  because two runs at the default width failed in two different timing suites that each pass alone
  (`drive-pi-subagent`,
  `watch-pi-run`);
  both failing outputs are kept.
  No run owns those two timing suites.
  Its review is queued eleventh
  (`main...b51b230eb2`,
  sixteen code files that are not tests).
  It did not touch `review-brief.ts` or `material-of-a-review.ts`,
  which the coverage branch changes.
- The author used `env -u … HOME=…` inside one command and says so;
  it printed no environment.
- **The temperature**,
  read at 06:55:24:
  54.4 degrees,
  budget 32.0 threads,
  9.2 in use,
  no event at or over the limit since 05:06:20.
- Read at 06:55:25:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 06:49;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The queue held 82 entries at 06:55:46.

##### Integration pass 50 is in `main` at a tip that holds pass 51, and `0.6.1-alpha.40` is dispatched; the masking answer goes to review with made-up values; the review brief's check goes back for four things (2026-11-15T06:52:18-05:00)

Not final and not approved:
what one pass,
one review and one author report,
how the coordinating session weighed them,
and what it did.

- **Integration pass 50**,
  its second run,
  ended 06:48:30 at `21db3a5a0a`,
  which holds `main` as it stood
  (`e1438a2946`) with pass 51 in it.
  The merge of `main` met none of the branch's four files,
  by text and by meaning
  (the words pass 51 adds are written by the calling process itself and never pass the log queue).
  Build,
  both test compiles and Clippy as `0.6.1-alpha.39`;
  both guards,
  the branch's module and pass 51's modules by name at four CPUs;
  the three gate controls in the gate image the brief named and in the newer one.
  Whole suites,
  under the CPU budget:
  library 7,905 of 7,908 in 412 s
  (220 s before the budget),
  binary 1,211 of 1,215 in 408 s
  (315 s).
  Five failures are on both gate lists.
  Two are on neither:
  `package_repair::quiet_runs_the_repair_and_says_nothing_about_success` failed in the suite and passed alone;
  `subvolume::the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree`
  failed four of seven single runs,
  each time on a lock-holder record a child of its fixture wrote late.
  The second has a run that owns it;
  the first has none.
  The pass says where it broke a rule:
  three probes ran `cargo nextest` past the package's task and left a second build cache at
  `/var/mnt/encrypted/cargo-build/1d/65427926f9bdac`.
  **Merged** as `3d22736568` (06:50:28),
  after checking that `main` held nothing the tip lacked.
  **Release `0.6.1-alpha.40` dispatched** at 06:50:37
  (run 43710867907);
  the install,
  the sample commit,
  the gate and the fuzz sidecar's type check follow.
- **The credential masking**,
  its author's second run,
  ended 06:45:32 at `0f8b0387a9`.
  All twelve findings and the warning reproduced at its old tip.
  The report lists every sink with the one point before it:
  a tool's result,
  every message Pi keeps
  (a `message_end` hook,
  which is what makes compaction clean),
  the ordinary request,
  the feed,
  the summary,
  kept standard error,
  and the session file at rest,
  which is masked whole after the run because no hook stands before some of its entries.
  A place the run cannot cover makes it not start.
  37 values are armed on this machine,
  the shortest ten characters,
  before and after.
  Cost:
  0.002 ms for a 20,000-character result with nothing to mask.
  The wait this session found at 05:31 and 05:57 was a read of a pipe with the fix out;
  each control now fails inside a bound of its own.
  Its review is queued sixth,
  with a brief the package wrote and two paragraphs added by hand:
  the range,
  and that every value used as a secret is made up in a disposable home,
  with no real credential file read,
  no real Pi started and nothing sent to a provider
  (`~/temp/agent/change-reviews/pi-shared-subagent-driver-value-of-the-secret-environment-answers-after-its-review/brief.md`).
  Still owed after a clean review,
  in this order:
  one real canary start with its armed count read,
  the merge,
  a names-only scan of a real run,
  then the question tool to the owner with the three limits.
  The rotation waits for that.
- **The review brief's coverage check** (`0e676c38da`),
  its third review,
  ended 06:45:14,
  sixteen of sixteen files,
  five things,
  four reproduced:
  saving the last message overwrites a review written in between;
  a killed save leaves a partial review no retry repairs
  (by reading);
  a reviewer killed after its early write is never started again;
  a branch that moves between two reads gives a diff and a commit that disagree;
  a range ending in a no-break space is refused.
  **Weighed**:
  four are worth their fix.
  The third is the question kept for the owner at 05:45:58
  (does the starter start such a review again by itself),
  so it is not the author's to change;
  the author checks that the command says plainly which review is unfinished.
  The author is resumed,
  its fourth run
  (`~/temp/agent/pi-runs/review-brief-coverage-answers-its-third-review-of-2026-11-15-prompt.md`,
  queued ninth).
- **The temperature**,
  read at 06:49:56:
  53.1 degrees,
  budget 32.0 threads,
  5.1 in use,
  no event at or over the limit since 05:06:20.
- Read at 06:50:00:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 06:39;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going,
  none silent for twenty minutes.
  No resumed session is named by the credential scan.
  The queue held 82 entries at 06:52:18.

##### The removal guard answers its three findings and waits, unreviewed on purpose, for the landed removal (2026-11-15T06:39:53-05:00)

Not final and not approved:
what one author reports and what the coordinating session decided.

- **The removal guard**
  (a removal refuses a worktree a process works in and logs each ignored file it deletes),
  its author's tenth run,
  ended 06:35:14 at `5db8e64c00`,
  `main` merged.
  The three findings given to it are answered,
  each with a control that fails with its fix taken out:
  the last look is the last thing the wrapper does before the destroy,
  on every route
  (the deletion listing and its `begun` line moved before the look;
  on the forwarded route the look stands after the lifecycle's copy recovery and directly before Git starts);
  a nested registration that cannot be read keeps the worktree and is named.
  The author also lists every place in its files where a failed read becomes "none".
  1,386 tests of the guards and the worktree modules pass;
  the binary removal modules 44.
- **Not sent to review now**,
  on purpose:
  the two findings held back
  (an alias goes past it;
  the target's own hidden edit and detached commit are not asked about) still reproduce at this tip,
  as the author records,
  and a review would report them again.
  They close when this branch merges the landed removal,
  which carries the one reading of a removal's command.
  Order unchanged:
  the landed removal's review
  (queued fourth),
  a pass,
  `main`,
  then this author merges it and answers the two,
  then its review.
- From its report,
  for the run that owns the checkout migration's control:
  `subvolume::the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree` passed 3 of 3 on this branch and 2 of 3 on `main`,
  interleaved,
  and its message names a lock-holder record the migration refuses to drop.
- **The service manager** reports `degraded`:
  43 of its 482 units are failed transient scopes that test runs left
  (counted 06:33).
  They are left as they are.
- **The temperature**,
  read at 06:39:51:
  53.5 degrees,
  budget 32.0 threads,
  5.5 in use,
  no event at or over the limit since 05:06:20.
- Read at 06:39:53:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 06:32;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.

##### mpm-shadow's install that removes no version is answered a fourth time and goes to review (2026-11-15T06:33:26-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **mpm-shadow,
  an install removes no version a lock names or a process runs**,
  the fresh run's fourth run,
  ended 06:28:15 at `3f4ac7efdf`,
  `main` merged.
  867 of 867 tests pass in release;
  Clippy 0.
  Cost over 20 interleaved rounds of two release binaries:
  an install that takes no tool,
  ratio median 0.947 (0.560 to 1.072);
  an install that removes an old version,
  ratio median 0.984 (0.902 to 1.160);
  one arm against itself spreads as wide,
  so none that can be measured.
  Two of the review's tests do not fail inside their own fixtures,
  and the author says why for each.
  Its review is queued twelfth
  (`main...3f4ac7efdf`,
  25 code files that are not tests).
  Its open questions,
  left with the review:
  whether a refusal after two seconds is the right answer for an install that meets a live removal of its archives,
  and whether a name made of device and inode should reach the size record on disk.
- The author ran `systemctl --user show-environment` once and says so;
  it printed `HOME` and `LANG` and nothing else.
  It met the user's service manager not answering,
  which is the stop of 05:23 recorded in the section of 2026-11-15T05:53:33-05:00.
- **The temperature**,
  read at 06:32:51:
  61.5 degrees,
  budget 32.0 threads,
  23.0 in use,
  no event at or over the limit since 05:06:20.
- Read at 06:32:54:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 06:27;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The queue held 84 entries at 06:33:26.

##### Three authors answer: the landing stages under a name only its maker can make and holds no lock, the landed removal refuses on `FETCH_HEAD`, and the fixture's wait keeps what it did not see end (2026-11-15T06:28:33-05:00)

Not final and not approved:
what three authors report and what the coordinating session queued.

- **The landing that never waits**,
  its author's third run,
  ended 06:26:04 at `ff4fc2a1fb`.
  All three of the review's claims held,
  each shown by a control first.
  The answer to the first two is the lock-free shape asked for:
  a filling stages under a name only its maker can make
  (`<destination>.monochromatic-prewarm.<pid>~<birth identity>~<pid namespace>.<hex instant>`),
  so ownership is the name;
  the marker,
  the lock,
  the claim and four lock helpers are deleted,
  and no lock is left in the module.
  A leftover is a name whose maker is gone;
  a live maker,
  an unreportable one and any name not of this release are left alone.
  The destination is published by a rename that never replaces.
  Every caller of the "no place" answer is listed;
  the journal removal now leaves the stage and says so.
  One caller is left and named:
  the prewarm's record still turns "no place" into a failure,
  because the kind is lost at a text boundary.
  Its review is queued third
  (`main...ff4fc2a1fb`,
  46 code files that are not tests).
  Integration passes 29 and 34 wait on it.
- **The landed removal**,
  its author's thirteenth run,
  ended 06:23:30 at `746040080c`.
  The review's three scripts reproduced at the old tip and three controls fail with the fixes taken out.
  A `!` alias is read as Git reads a command line,
  inner global options included.
  A nested registration is followed by its bytes,
  and one that cannot be resolved refuses the removal and is named.
  `FETCH_HEAD` is a naming record:
  the list was written again from Git's own documentation,
  with what is in and what is out and why.
  How often an ordinary fetch reaches the new refusal:
  a plain `git fetch` and a `git pull` leave references that name what they fetched,
  so the removal goes;
  `git fetch <url> <branch>` leaves none,
  so the removal is refused with the sentence and the opt-out.
  Cost:
  paired difference minus 2.5 ms with a spread of 16.8 ms,
  so none that can be measured.
  Its review is queued fourth
  (`main...746040080c`,
  22 code files that are not tests).
  When it is clean it goes to a pass,
  and the removal guard merges it after.
- **The controls of a service under an address-space limit**,
  its author's fourth run,
  ended 06:26:36 at `f24d1b9ebd`:
  the fixture's wait for its log copies keeps a copy it did not see end,
  so a second wait cannot answer that it ended;
  a control puts two callers on one fixture,
  released by a barrier and not a sleep,
  and fails with the fix taken out
  (`[false, true]` against `[false, false]`).
  Its review is queued thirteenth
  (`main...f24d1b9ebd`,
  six code files that are not tests).
  The same helper was changed on the journal branch by another author;
  the two meet in `binary_support_fixture_service*.rs` when both are merged.
- **The temperature**,
  read at 06:27:51:
  59.1 degrees,
  budget 32.0 threads,
  21.8 in use,
  no event at or over the limit since 05:06:20.
- Read at 06:27:53:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 06:22;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  15 runs going,
  none silent for twenty minutes.
  The queue held 84 entries at 06:28:33.

##### The gate on `0.6.1-alpha.39` fails 26 of 9,119, three of them for the first time, on a machine held down for its temperature (2026-11-15T06:24:26-05:00)

Not final and not approved:
what the gate printed,
how the coordinating session read it,
and what it queued.

- **The gate** on `f82fc29fc3` ended 06:21:58:
  9,119 run,
  9,093 passed,
  26 failed,
  28 skipped,
  837 s
  (the gate before,
  on `7edb782568`,
  took 690 s and failed 22).
  The log is `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-f82fc29fc3-20261115T060018-0500.log`;
  the panics and the comparison with the four gates before are in `~/temp/agent/gate/keep/`
  (`panics-of-the-failing-tests-of-the-gate-on-f82fc29fc3-2026-11-15T060018.txt`,
  `failing-tests-of-the-gate-on-f82fc29fc3-against-the-four-gates-before-it.txt`).
- **Standing**,
  failed in all four gates before:
  21,
  the same as before
  (the Git version,
  the long runtime directory,
  the refused service starts,
  the lock-holders folder,
  the library tests,
  the record of another boot);
  each has a branch with an author,
  a review or a pass.
- **Failed in one of the four before**:
  `foundation::lazy_runtime::tests::a_build_that_finishes_while_the_caller_gives_up_is_kept`
  and `worktree::worktree_process_inside::tests::a_real_process_holding_a_file_open_is_found_in_the_hosts_own_table`
  (the second has a fresh run queued).
- **Failed for the first time**,
  three,
  all in the binary suite:
  - `a_record_nothing_announced_is_found::an_idle_service_runs_no_work`:
    the service's counters could not be read,
    and the service's last line says it was ended by a signal 8 ms after it started.
  - `commit_timing::a_service_on_the_journal_stream_sends_native_entries_that_join_the_clients_record`:
    standard error held a line,
    `automatic maintenance ran maintenance_ms=220`,
    where the test expects none.
  - `package_repair::real_cargo_leaves_a_stale_lockfile_as_checked_out`:
    the bytes a clean displaced were not kept,
    and the service said a Cargo build directory could not be filled.
  **Read**:
  two things differ from the gate before,
  the code
  (integration pass 51) and the machine
  (this gate ran under the CPU budget and the power-saver profile).
  Which one each failure belongs to is not known,
  and it is not guessed here.
  A fresh run is queued fifth to put each on the code or on the speed by a run in the gate's two images,
  with the test's own container capped,
  and to remove the cause where it is
  (`~/temp/agent/pi-runs/three-gate-controls-that-failed-for-the-first-time-on-a-held-down-machine-have-their-cause-found-prompt.md`).
  By the owner's answer of 2026-11-14,
  a gate's failures do not hold the next release.
- **The wrapper under the gate container's Git**,
  its author's fifth run,
  ended 06:17:46 at `c5a3fdf410`:
  the review's reproduction reproduced at its old tip;
  the helper's input is written on a thread of its own,
  so a full pipe no longer holds the bound;
  the control failed after 60 s without the fix and answers in about 2.1 s with it.
  Its review is queued seventh
  (`main...c5a3fdf410`,
  four code files that are not tests).
  Seven gate failures wait on it.
- **The temperature**,
  read at 06:22:18 after the gate:
  54.4 degrees,
  budget 32.0 threads,
  4.5 in use.
  Over the controller's 325 samples while the gate ran,
  the highest was 63.6 degrees at 06:18:14;
  over its 1,178 samples since the power-saver profile took hold at 05:06:20,
  the highest was 66.0 at 05:10:54.
- Read at 06:22:20:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 06:14;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  The queue held 84 entries at 06:24:26.

##### Two authors answer: the push of a branch that is not checked out, and the service a test starts that writes no line into the journal (2026-11-15T06:15:47-05:00)

Not final and not approved:
what two authors report and what the coordinating session queued.

- **The push of a branch that is not checked out**,
  its author's eighth run,
  ended 06:12:18 at `4ca7aebcdb`
  (the report names `122d34fb6c` as pushed;
  that commit is inside the tip,
  and origin holds the tip).
  The sixth review's three findings are answered:
  an automatic merge that landed is confirmed before its failure is answered,
  by a look in the resident service's work loop and never on a command's path
  (a fetch and an ancestor query,
  median 11.5 ms against 2.3 ms for one Git query,
  60 interleaved rounds);
  a record its writer left is finished by a later command while that writer lives;
  a checkout a reset left holding the old files is brought to the branch,
  and a person's edit beside a leftover is kept and named.
  1,003 tests of the changed modules pass;
  Clippy 0.
  Left open by the author and said:
  the sweep still removes a record whose branch moved past its new commit,
  so a path a later advance does not touch can keep an earlier leftover.
  Its review is queued tenth
  (`main...4ca7aebcdb`,
  nineteen code files that are not tests).
  This author is in its eighth run and did not run out;
  the reading adopted for a sixth run or later concerns an author that says it ran out.
- **The service a test starts writes no line into the journal**,
  its author's fourth run,
  ended 06:10:06 at `d6219a98ee`.
  The fixture's wait for its log copies keeps what it did not see end,
  so a wait that gave up does not make the next one answer true
  (the note of 05:14 said so;
  a control calls the wait twice across a give-up).
  The guards read source with comments and strings masked,
  with an adversarial control.
  A window of the journal with ten changed controls and one deliberate failure held the fixture's quoted lines on the runner's identifier and no service line.
  The author records a mistake of its own:
  a `git restore --source=HEAD` took its uncommitted work with one demo edit,
  and it applied the work again from its notes.
  Its review is queued eleventh
  (`main...d6219a98ee`,
  eight code files that are not tests).
- **The gate** on `f82fc29fc3` was active at 06:14:37.
- **The temperature**,
  read at 06:14:34:
  58.5 degrees,
  budget 32.0 threads,
  21.0 in use,
  no event at or over the limit since 05:06:20.
- Read at 06:14:37:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 06:09;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going,
  none silent for twenty minutes.
  The queue held 83 entries at 06:15:47.

##### Two reviews: mpm's removal of old versions deletes in more places than it judges, and a boot part in capitals makes a live holder gone (2026-11-15T06:11:15-05:00)

Not final and not approved:
what two reviews report,
how the coordinating session weighed them,
and what it queued.

- **mpm-shadow,
  removal of old versions** (`e9af93e68a`),
  its eighth review,
  ended 06:05:01,
  seven of seven files,
  eight things,
  each reproduced with a test of its own:
  a downloads folder replaced after the inventory is deleted unjudged,
  under a proof that is always true;
  a moved-aside copy that changed after its record is deleted as a duplicate;
  recovery finishes a deletion while a live process works inside the tree;
  an open leftover download is not protected;
  a partly deleted downloads tree is put back beside a replacement version;
  a permission error is taken as proof that downloads are orphaned;
  the work limit cannot end the pass's Git child;
  and the order of removal reads the root's time,
  not the newest write inside.
  All worth their fix.
  **Weighed**:
  the rule the author wrote last round,
  that what the pass cannot see is protected,
  was applied where the pass judges,
  and the pass deletes in more places than it judges
  (a version's downloads,
  the recovery of a killed pass,
  leftovers).
  The author is resumed,
  its third run,
  and asked for a list of every removal and rename with its proof first,
  then one function through which everything goes
  (`~/temp/agent/pi-runs/mpm-shadow-removal-of-old-versions-answers-its-eighth-review-of-2026-11-15-prompt.md`,
  queued tenth).
  This code is not in `main` and not in a release:
  `store_trim.rs` is absent from `main`.
- **The record of another boot** (`1c3a90ddaa`),
  its review,
  ended 06:06:29,
  four of four files,
  one thing,
  reproduced:
  a marker whose boot part is the current boot's digits in capitals passes the new validation,
  is then compared as text,
  and a live holder is judged gone and its `index.lock` unlinked.
  **Weighed**:
  the wrapper writes that part itself in the kernel's spelling,
  so it needs a marker written by something else;
  it is worth its fix all the same,
  because a second spelling of one boot is no proof of another,
  and a lock goes only on proof.
  The author is resumed,
  its second run,
  for that and for the same question of every other part of the identity
  (`~/temp/agent/pi-runs/record-of-another-boot-answers-its-review-of-2026-11-15-prompt.md`,
  queued fourth).
  One gate failure waits on it.
- **The gate** on `f82fc29fc3` was active at 06:09:46.
- **The temperature**,
  read at 06:09:46 with the gate running:
  60.5 degrees,
  budget 32.0 threads,
  29.7 in use,
  no event at or over the limit since 05:06:20.
- Read at 06:09:46:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 05:57;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  none silent for twenty minutes.
  No resumed session is named by the credential scan.
  The queue held 83 entries at 06:11:15.

##### `0.6.1-alpha.39` is published and installed on this machine; its container gate is running (2026-11-15T06:00:29-05:00)

Not final and not approved:
what the release's steps printed.

- Published 05:59:21
  (`cargo-publish.yml` run 43706187294,
  both Linux binaries;
  the alpha label is not published to crates.io).
- Installed on this machine at 05:59:50 through the package's install task,
  which committed the lock as `f82fc29fc3`.
  `git --version` prints `monochromatic-git-policy-cli 0.6.1-alpha.39, shadowing git at /usr/bin/git`.
  The sample commit took 1,652 ms;
  the service's journal held no line for it.
  The install's whole output is
  `~/temp/agent/install-of-0-6-1-alpha-20-on-this-machine-2026-11-13/keep/install-of-0.6.1-alpha.39-output.txt`.
- The container gate on `f82fc29fc3` started 06:00:18
  (unit `gpc-gate-wrapper-next-alpha-on-f82fc29fc3-20261115T060018-0500`,
  ten CPUs and 20 GiB by its own unit,
  log `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-f82fc29fc3-20261115T060018-0500.log`).
  It runs under the CPU budget and the power-saver profile,
  so its time is not comparable with earlier gates'.
  Its verdict is read when it ends and compared with the gates on `d7a2f6a013` and `7edb782568`;
  the three library tests,
  the three refused-start controls and the others on those lists are expected red again,
  since no branch that fixes them is in this release.
- The fuzz sidecar's type check on `main` with pass 51 in
  (`mise run //package/git-policy/cli.fuzz:lint:types`,
  at `26d66d0043`) ended 06:01:17 with exit 0.
- Read at 06:00:29:
  58.6 degrees,
  budget 32.0 threads,
  20.0 in use.
- The next release of the wrapper is `0.6.1-alpha.40`.

##### Integration pass 50 reports fit at a tip that lacks pass 51 and goes back to take `main`; a second test file of the masking author hung (2026-11-15T05:58:04-05:00)

Not final and not approved:
what one pass reports and what the coordinating session did.

- **Integration pass 50** ended 05:52:24 at `962135bcb9`
  (the log line that leaves its thread only when the stream holds every byte) and reports fit:
  the merge was clean;
  the three gate controls pass in the gate's own image with the merged source and fail there without it,
  with the gate's own panics;
  library suite 7,899 of 7,902,
  binary suite 1,213 of 1,215,
  every failure on both gate lists and none on neither.
  One of the gate's names,
  `service_provision::a_runtime_directory_no_address_can_hold_is_refused_at_once`,
  is renamed by the branch,
  so a later gate cannot fail it under that name.
  **Not merged**:
  its tip holds `main` to `7ee64c07ea`,
  and `main` has since taken pass 51,
  six commits that touch the wrapper.
  By the rule every pass's brief carries,
  a branch is fit only at a tip that holds `main` as it stands.
  The pass is resumed at the head of the queue to merge `main` and do the whole round again
  (`~/temp/agent/pi-runs/integration-pass-50-takes-main-as-it-stands-with-pass-51-in-it-prompt.md`).
  Integration pass 52,
  next in the queue,
  starts from a `main` that holds pass 51.
- From the pass's report,
  a thing no run owns:
  `bin/native-gate-main-tip.unit.test.ts` builds a throwaway checkout through the installed wrapper,
  so with the session bus address unset,
  as the rules require,
  it fails,
  and with it set it would leave commit-service units of throwaway repositories in the user's manager.
- **The masking author's command hung a second time**:
  after the third test file was ended at 05:31,
  its loop went on to the fourth,
  `node src/secret-value-masking-extension.unit.test.ts`,
  which then sat 26 minutes with no CPU time used.
  The round's check for silent runs showed it at 05:57;
  the process was ended at 05:57:20.
  The author already holds the note that a control which hangs must be made to fail within a bound.
- **The release**:
  the workflow run 43706095626 ended in success at about 05:53 and its version commit is in `main`
  (`04054f11e8` merges it);
  the release itself was not yet listed at 05:58:17,
  and the package's wait for it is running.
- Read at 05:57:05:
  55.1 degrees,
  budget 32.0 threads,
  5.9 in use;
  no lock word,
  no failed start,
  no launcher that outlived a run,
  no leftover process;
  17 runs going.
  The queue held 83 entries at 05:58:04.

##### Integration pass 51 is in `main` and `0.6.1-alpha.39` is dispatched; what stopped the service manager for three minutes is found: a review's stand-in Git (2026-11-15T05:53:33-05:00)

Not final and not approved:
what one pass and two authors report,
a cause found,
and what the coordinating session did.

- **Integration pass 51 reports fit and is merged** as `50a05dc552` (05:51:07):
  the commit service of a unit the manager no longer holds is asked to start by name.
  Its tip `ad54c15981` held `main` to `7ee64c07ea`;
  the four commits `main` had beyond it touch no file of the wrapper and no lock.
  What the pass showed:
  - against a real manager in a container,
    the wrapper at the merged tip handed a merge's push over and left the unit loaded and active;
    a wrapper built from `main` before the merge printed the wait,
    declined the hand-over with "the commit service did not start" and left the remote behind `HEAD`.
    The arrangement tells the two apart.
  - library suite 7,900 of 7,903,
    binary suite 1,208 of 1,215.
    Of the 22 tests the gate on `7edb782568` failed,
    8 fail on this machine and 14 pass.
    Failing and on no gate list:
    `subvolume::the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree`
    (the lock-holders folder,
    with its author),
    and `child_bound::a_git_step_past_its_bound_fails_the_commit_and_names_the_class`,
    which failed in the suite after 27.0 s and passed alone in 7.5 s.
    No run owns the second.
  - it met its own subject live at 05:35:
    the installed `0.6.1-alpha.38` printed the wait for a unit the manager did not hold,
    in its own worktree.
  **Release `0.6.1-alpha.39` dispatched** at 05:51:35 through the repository's workflow
  (run 43706095626).
  The install on this machine,
  the sample commit,
  the container gate and the fuzz sidecar's type check follow.
- **What stopped the user's service manager from 05:23:38 to 05:26:43 is found.**
  The review of the lock-holders folder built a stand-in Git whose script ran
  `wrapper=$PPID; ( sleep 0.2; kill -CONT "$wrapper" ) & kill -STOP "$wrapper"`
  (written 05:23:10).
  The number was the manager's:
  process 5289 was in state `T` with no tracer.
  The reviewer looked for the manager at 05:26:22,
  read its status at 05:26:30 and sent `kill -CONT 5289` at 05:26:41;
  the manager's journal begins again at 05:26:43.
  Found by searching the commands of the 29 runs whose feeds were written in those minutes,
  none of them named by the credential scan
  (`find-the-commands-of-runs-that-stop-or-freeze-a-process-in-a-window-of-time.ts`,
  kept in the scripts' folder).
  Integration pass 51 saw the same state from its side.
  The review's reproduction as it stands delays its parent with `strace` and stops nothing,
  so its author can run it.
  **Against a repeat**:
  the rules every Pi brief carries say now that a run signals only a process it started,
  by the number its own command got back,
  never a number from `$PPID`,
  and that a probe which stops its parent runs in a process namespace of its own
  (`1b899ad61c`;
  the namespace command was run here first and showed its own three processes and no others).
  The CPU pressure of 05:23:49 was a neighbour in time and no cause.
- **The drawn shadow tree**,
  its author's sixth run,
  ended 05:45:07 at `2c9848ce0a`:
  both of the review's findings reproduced and answered
  (a partly removed shadow is recognised at the three points a build reads it,
  for 52.9 µs against 4.5 µs per attempt;
  the service keeps the connection its answer went out on until the client holds its own claim).
  Its review is queued eighth
  (`main...2c9848ce0a`,
  fifteen code files that are not tests).
- **The commit that waited behind the service's writes to another drive**,
  a fresh run,
  ended 05:46:51 at `70486fc752`.
  The two slow commits of 2026-11-15 00:54 and 00:57 waited inside one step that is no Git child:
  the landing board wrote a decision file into the service's state directory,
  on the home drive,
  before its group was landed.
  Which of two writes held the first is not established,
  because the service wrote no line in those minutes;
  a wait past five seconds now names its step.
  The fix claims the group in memory.
  Control:
  5,975 ms queued with the write held,
  0 ms at the fix.
  Cost with nothing slow:
  median ratio 0.986 over 25 interleaved pairs.
  Its review is queued ninth
  (`main...70486fc752`,
  eight code files that are not tests).
- **The temperature**,
  read at 05:49:40:
  56.9 degrees,
  budget 32.0 threads,
  13.6 in use,
  no event at or over the limit since 05:06:20.
- Read at 05:49:40:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start and no brief refused since 05:36;
  one entry in the file of entries taken out of the queue,
  the one already handled;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going,
  none silent for twenty minutes.
  The queue held 82 entries at 05:53:33.

##### A review dropped from the queue without a word is found and put back; three reviews send the lock-holders folder, the stop of a push and the bounded Git helper back (2026-11-15T05:45:58-05:00)

Not final and not approved:
a miss of this session's checks,
what four reviews and one author report,
how the coordinating session weighed them,
and what it queued.

- **A queued review was taken out of the queue at 05:22:40 and nothing said so.**
  The starter's change of 02:22 worked as written the first time it was exercised:
  the package's brief writer refused the range of the long runtime directory's answer
  (`main...0bcc1fc7fc`,
  "nothing to review under `package/git-policy/cli/src/native`":
  the range changes tests,
  their support and the image's file list alone),
  the entry was kept in
  `~/temp/agent/runs-of-2026-11-12-ended-by-the-full-drive/keep/entries-taken-out-of-the-queue-because-their-brief-could-not-be-written.jsonl`,
  and the queue went on.
  But the script that starts several entries passes on only some of the starter's lines,
  and "BRIEF NOT WRITTEN" was not among them,
  so the journal held only the task runner's "ERROR task failed",
  which this session's check did not look for.
  Found at 05:44 by counting those lines:
  69 in the filling unit's journal,
  68 of them the known jam of 02:12 and this one.
  **Done**:
  the line is passed on now;
  each round reads the kept file's line count
  (one);
  and the review is written by hand,
  as the same branch's earlier review was,
  with its range,
  its diff and the eight files it changes,
  and queued second
  (`~/temp/agent/change-reviews/git-policy-cli-long-runtime-directory-controls-answer-after-their-review-a-change-to-tests-their-support-and-the-image/`).
  Five gate failures wait on that branch.
  This session had queued that entry itself;
  its own check of the range counts code files differently from the package's.
- **The lock-holders folder** (`429503238b`),
  its fourth review,
  ended 05:37:40,
  eleven of eleven files,
  four things,
  each reproduced:
  a child killed before its identity is recorded leaves a lock nobody can prove abandoned,
  and the next commit fails with `File exists`;
  one record under the usual name hides a contradicting record,
  and a lock is unlinked on half a proof;
  with `GIT_INDEX_FILE` elsewhere,
  every `.lock` file beside that index is a candidate,
  and a person's `important.lock` was unlinked;
  a FIFO at the record's path holds a Git start before its ceiling begins.
  All worth their fix.
  The code of the last three is new on the branch
  (`records_of_number`,
  `write_a_record_line_once` and that `lock_roots` are absent from `main`).
  **The first may be in the released wrapper**:
  `main` also calls `note_child_started` after a spawn
  (`invocation/forwarding.rs`,
  line 299),
  and the author is asked to run the review's arm against that path and say so plainly.
  Read on `main` at 05:47:
  `run_real_git_naming` spawns the child,
  then calls `note_child_started`,
  and `note` in `lock/lock_holder_records.rs` gives up at line 337 when the child's identity cannot be read,
  with nothing returned to the caller.
  So the order the review faults is in the released code.
  And `main`'s proof keeps such a lock:
  `proved_gone_writer` in `lock/lock_holder_record_reads.rs` answers nothing when no record names the process number
  ("no record at all is unknown,
  and keeps it"),
  so the next command meets the lock,
  waits its bounded wait and reports it.
  So by reading,
  all three links of the review's sequence are in the released code.
  It needs a Git killed between taking its lock and the wrapper's read of its identity,
  which the review opened with a 100 ms delay planted in the parent;
  how often that happens unplanted is not known.
  The author's brief says this and asks for the review's arm run against `main` first,
  and for a fix that covers every place the wrapper starts a Git.
  The author is resumed,
  its fourth run
  (`~/temp/agent/pi-runs/lock-holders-folder-answers-its-fourth-review-of-2026-11-15-prompt.md`,
  queued sixth).
  Two gate failures wait on it.
- **The stop of a stopped push** (`374f34c4b9`),
  its review,
  ended 05:34:48,
  two of two files,
  two things,
  both reproduced:
  with the ceiling spent and no runtime worker,
  the killed child's last handle and the sweep of its locks are dropped with a future that is never polled
  (a zombie and a staging file left;
  the same fixture before the change reaped and swept),
  so the branch brought it;
  and the inline sweep stands outside the whole-stop bound.
  The author is resumed,
  its second run
  (`~/temp/agent/pi-runs/push-stopped-at-its-window-answers-its-review-of-2026-11-15-prompt.md`,
  queued fifth),
  and asked whether the second was there before its range.
- **The wrapper under the gate container's Git** (`f6aaf6d9e5`),
  its fourth review,
  ended 05:34:16,
  three of three files,
  one thing,
  reproduced:
  the bounded helper of the tests writes its input before its bounded wait begins,
  so a megabyte given to a child that never reads holds it.
  **Weighed**:
  no test reaches it
  (one caller passes input,
  lines of at most 262 characters,
  to real Git;
  the others pass none),
  and this session first meant to dismiss it and send the branch to a pass.
  It did not:
  the helper's doc says "Nothing waits without a bound",
  a hung test file held a run for six hours this night,
  and a finding this session would still have fixed is an open finding,
  which by the reading adopted at 04:25:14 keeps a branch from a pass.
  The author is resumed for that one thing,
  its fifth run
  (`~/temp/agent/pi-runs/wrapper-under-the-gate-containers-git-answers-its-fourth-review-of-2026-11-15-prompt.md`,
  queued third).
  Seven gate failures wait on it.
- **The review brief's coverage**,
  its author's third run,
  ended 05:32:06 at `0e676c38da`:
  a review file is finished only with a completion line of fixed words;
  an already-written review that does not cover its change no longer slips past;
  the record of what a review read is written before its brief;
  198 suites pass.
  Its review is queued ninth
  (`main...0e676c38da`,
  sixteen code files that are not tests).
  Adopted from its open questions,
  labelled,
  open to veto:
  a file carrying both the "still going" and the "complete" line counts as unfinished;
  a review folder older than the completion line is answered as having none.
  Its third question is kept for the owner.
- **The temperature**,
  read at 05:36:32:
  58.5 degrees,
  budget 32.0 threads,
  18.4 in use,
  no event at or over the limit since 05:06:20.
- Read at 05:36:33:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start since 05:27;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going,
  none silent for twenty minutes.
  No resumed session is named by the credential scan.
  The queue held 84 entries at 05:45:58.

##### Four runs sat for hours inside one command each and nothing noticed; a commit of an unmerged branch ran twelve hours; three reviews are routed and pass 52 queued (2026-11-15T05:33:25-05:00)

Not final and not approved:
a defect of the driver and of this session's checks,
what was done,
what two reviews report,
and what the coordinating session queued.

- **Found only because one run ended at its wall clock with its first words as its last.**
  The fresh run on the launcher that ends with its run
  (started 2026-11-14 13:23) ended at 05:23:04 after 57,600 s.
  Its feed:
  twenty-one minutes of reading,
  then one `bash` command,
  `cd -- "${HOME}/temp/agent" && rg -l … . | head -30`,
  from 1,284,897 ms to 57,600,250 ms.
  Fifteen and a half hours in a search of the scratch root.
  Its branch never moved.
- **This session then compared every going run's feed with the clock**,
  which no check of its rounds had done.
  Three of sixteen had written nothing for 105,
  378 and 724 minutes,
  each inside one command:
  - integration pass 50:
    `rg` over the whole scratch root for a report its brief had mentioned without a path;
    that was this session's brief.
  - the masking author:
    `node src/secret-values-of-this-machine.unit.test.ts`,
    run with the fix taken out,
    waiting 378 minutes with no CPU time used.
  - the author of the commit service that needs no manager:
    a reproduction whose child was `monochromatic-git-policy-cli -C …/work/repo commit -m one -- file.txt`,
    built from that branch,
    **running 725 minutes with 8,662 s of user and 14,171 s of system CPU**,
    and a service instance sixteen minutes old with 818 s of CPU.
    A commit that neither ends nor fails.
    **That code is on an unmerged branch,
    not in `main` and not in a release.**
  The record of those processes is
  `~/temp/agent/runs-of-2026-11-12-ended-by-the-full-drive/keep/processes-that-held-three-pi-runs-silent-for-hours-2026-11-15T0530.txt`.
- **Done at 05:31**:
  `SIGTERM` to the one hung process of each
  (the `rg`,
  the test file,
  the commit and its service),
  nothing else of any run,
  and a note into each run's inbox saying what ran how long and what was ended.
  At 05:32 no going run was silent for twenty minutes.
  No run was stopped.
- **What it cost**:
  one agent place for fifteen hours,
  one for twelve,
  one for six,
  pass 50 for an hour and three quarters;
  and the commit burned about half a core for twelve hours,
  part of what heated the machine.
- **Against a repeat**:
  each round of this session now lists going runs silent for twenty minutes or more with their processes
  (`list-the-processes-of-each-going-run-whose-feed-is-silent.ts 20`,
  kept in the scripts' folder);
  a fresh run is queued for the driver itself
  (`~/temp/agent/pi-runs/driver-a-tool-command-that-says-nothing-for-a-stated-time-is-noticed-and-does-not-hold-its-run-for-hours-prompt.md`,
  sixth);
  briefs written from now on say never to search the scratch root as a whole and to bound long commands.
  The wall-clock run is resumed with its session
  (queued tenth).
- **The user's service manager did not answer for about two minutes**:
  the drive probe's two readings of 05:24:10 and 05:25:30 could not count units
  (its `systemctl` call ran into its twenty seconds),
  one start of the filling unit failed at 05:25:50 with `spawnSync systemctl ETIMEDOUT`,
  and the manager's journal shows a burst of units started in one second at 05:26:43.
  It followed the end of the wall-clock run's unit at 05:23:04 by a minute.
  `systemctl --user list-units --all` took 19 ms at 05:27:30,
  and three starts have succeeded since.
  Looked into at 05:36 without finding the cause,
  which was found at 05:51 and is in the section of 2026-11-15T05:53:33-05:00
  (a review's stand-in Git stopped the manager with a signal);
  what the first look read:
  - the manager's own journal lines stop at 05:23:38 and begin again at 05:26:43,
    three minutes and five seconds,
    with six units started in that one second,
    so it took no request in between;
  - both drives were fast in those minutes
    (the probe's writes took 1 ms and 6 ms at 05:24:10 and 05:25:30),
    so it was not a drive stall;
  - no reload of the manager is logged;
  - the CPU watcher logged CPU pressure of 58.1 at 05:23:49 and its clearing at 05:24:19,
    two and a half minutes before the manager answered again;
  - the manager is one thread and has used 23,040 s of CPU in 44.6 hours.
  What would show a repeat:
  a reading of the drive probe with its count of units at -1.
  There are two since level 17 began,
  both in this incident.
- **The repository's drive stalls singly**,
  seen while reading the probe:
  since the snapshot cleanup ended,
  16 of 229 readings at level 17 took a second or more,
  15 of them on the repository's drive,
  the longest 14.8 s at 04:04:17 and 13.8 s at 05:34:57;
  none twice in a row,
  so the level stands.
- **The landed removal** (`dfd6fab13e`),
  its eighth review,
  ended 05:20:35,
  21 of 21 files,
  three things,
  each reproduced against the built wrapper and each ending with a commit that a collection removed:
  an alias `!git -C <repository> worktree remove` goes past the guard,
  because the reader of a shell alias declines an inner global option;
  a nested worktree whose path is not UTF-8 is decoded lossily,
  taken for gone and deleted with its detached commit;
  and a commit named only by `FETCH_HEAD` goes with its worktree.
  All worth their fix.
  The author is resumed,
  its thirteenth run
  (`~/temp/agent/pi-runs/landed-removal-answers-its-eighth-review-of-2026-11-15-prompt.md`,
  queued fourth).
- **Adopted,
  labelled,
  open to veto**:
  `FETCH_HEAD` is a naming record like the others,
  and a removal is refused when it holds the only name of a commit.
  It had been left out as a question for the owner.
  The review made a commit a person created that only `FETCH_HEAD` names,
  the wrapper cannot tell such a commit from one that can be fetched again,
  and the rule in `SPEC.md`,
  "What never discarding a person's data means",
  then gives one answer:
  refuse,
  with the opt-out.
  The author is asked to show how often an ordinary fetch reaches the refusal.
- **The library tests that failed inside the suite** (`2c37b9a4c3`),
  their review,
  ended 05:23:38:
  the one code file read in full,
  no defect found,
  seven tests run by name and passing.
  So the review ran,
  and the branch goes to a pass:
  **integration pass 52** is queued at the head
  (`~/temp/agent/pi-runs/integration-pass-52-with-three-library-tests-that-failed-in-the-suite-made-to-pass-prompt.md`).
  The review ran the tests one at a time;
  the pass's whole-suite run is the one the branch exists for.
  Passes 50 and 51 go beside it.
- **The temperature**,
  read at 05:26:55:
  54.1 degrees,
  budget 30.3 threads,
  8.1 in use,
  no event at or over the limit since 05:06:20.
- Read at 05:26:55:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  one failed start in the filling unit's journal,
  the one named here;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  14 runs going then,
  16 at 05:33.
  No resumed session is named by the credential scan.
  The queue held 83 entries at 05:33:25.

##### The landing goes back a third time, for a marker and a lock that two fillings can both hold; mpm's removal of old versions is answered and is inert on a desktop (2026-11-15T05:22:17-05:00)

Not final and not approved:
what one review and one author report,
how the coordinating session weighed them,
and what it queued.

- **The landing that never waits** (`a7a6958f9d`),
  its second review,
  ended 05:20:07,
  45 files and the diff,
  three things,
  all by reading;
  the one test it ran concerns none of them,
  so they are claims.
  A cleanup with nothing to clean makes a marker and leaves it,
  and the next filling takes that marker as proof and removes another command's staging folder;
  a `flock` that was refused on a marker just made is bound to `_held_now` and dropped,
  so two fillings both own the names;
  and the new "no place" answer is turned back into the whole removal,
  in place,
  by a caller that treats every error alike.
  All three name lines and a sequence.
  **Weighed**:
  the first two are the cost of the design the last round chose,
  a shared name,
  a marker and a lock on the marker,
  three facts read at different instants.
  The project's rule is lock-free first.
  The author is resumed,
  its third run,
  with a control for each claim first,
  and asked why two fillings share a name at all:
  a staging folder only its maker can have,
  made by an exclusive create,
  is owned by having been made
  (`~/temp/agent/pi-runs/landing-never-waits-answers-its-second-review-of-2026-11-15-prompt.md`,
  queued second).
  Integration passes 29 and 34 go on waiting.
  The review's compile took 7 m 44 s under the CPU budget.
- **mpm-shadow,
  removal of old versions**,
  its author's second run,
  ended 05:16:14 at `e9af93e68a`,
  `main` merged.
  The review's four programs all reproduced at its old tip.
  The rule is in the module's doc:
  every protector of a version,
  the read that knows it,
  and that a read which fails or is partial means protected.
  Seven controls,
  each failing only for its own fix.
  863 of 863 tests;
  Clippy 0.
  **What the rule costs**,
  counted on this machine:
  175 locks,
  109 versions,
  49.6 GiB;
  the old decision would remove 27 versions,
  25.3 GiB;
  with the rule all 27 stay,
  because 15 of this account's processes cannot be described.
  The pass is inert on a desktop.
  That is kept as a question for the owner.
  Its review is queued seventh
  (`main...e9af93e68a`,
  seven code files that are not tests).
- **Corrected**:
  the launchers named `…second-review-…` are the ordinary launchers of range reviews;
  the filling unit's words for starting any range review are "asked for the second review".
  The line appeared this night only because this session added it to what its check prints.
  The three reviews it named are going.
- **The temperature**,
  read at 05:22:15:
  55.0 degrees,
  budget 28.8 threads,
  9.3 in use,
  profile `power-saver`.
- Read at 05:20:49:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 05:06;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  15 runs going.
  The resumed session is not named by the credential scan.
  The queue held 83 entries at 05:22:17.

##### The owner sleeps and the CPU is held under 80 degrees; six runs are routed, among them two reviews that send mpm's stale launchers and the killed-Git lock back (2026-11-15T05:08:56-05:00)

Not final and not approved:
an instruction of the owner's,
what three reviews and four authors report,
how the coordinating session weighed them,
and what it queued.

- **The owner's words,
  about 04:51**:
  "I need to go to sleep for a few hours.
  Keep CPU temp lower than 80 degrees until I say I've finished sleeping for today."
  What was done and measured is in `doc/handover/claude-cpu-cap-and-thermal-watch.md`,
  "CPU held under 80 degrees while the owner sleeps".
  For this work it means:
  **from 04:53 every run's CPU is under a quota that moves with the temperature,
  and from 05:06 the machine's power profile is power-saver**,
  so commands run slower and a timing measured in this window is not comparable with one outside it.
  From 04:55 to 04:59 a mistake of this session's held all work to one and a half threads.
  A control with a tight deadline that fails in this window is weighed with that in mind;
  the briefs written since say so to their agents.
- **mpm-shadow's stale launchers** (`c115e9ec4e`),
  the eighth review of that work,
  ended 04:49:42,
  twelve of twelve files,
  six things,
  five by a test compiled against a copy of the source.
  An install beside another is left with a link to a launcher the other just deleted;
  the repair of a killed run's leftovers checks and then unlinks,
  and deletes a file put there between;
  an entry of the postinstall record that cannot be read is skipped and its launcher deleted;
  a guard held five seconds makes publishing a lock or plan fail;
  a growing file is read without bound
  (read).
  Those five are worth their fix and go back to the run that owns the branch.
  The sixth,
  an edit through a descriptor opened earlier and made after the last judgement,
  is weighed as a limit to be stated and not chased:
  a holder of an open descriptor can write after any look.
  (`~/temp/agent/pi-runs/mpm-shadow-stale-launchers-answers-its-eighth-review-of-2026-11-15-prompt.md`,
  queued ninth.)
- **The lock a killed Git left on a reference** (`ca936e0b93`),
  its second review,
  ended 04:51:40;
  the first review's five things are answered.
  Two new ones reproduced with real Git:
  the bounded runner's child now gets a binding and still no record of its start,
  so its lock is never cleared and the next commit fails with status 128;
  and a reference named `HEAD` makes its folder look like a Git directory,
  so the `objects` namespace beside it is skipped.
  The second is the author's own
  (a Git directory is known from what the wrapper was told,
  never from what a folder holds).
  The first needs the record that the lock-holders branch brings
  (`429503238b`,
  in review);
  the author is told to make the review's program its control if `main` holds that record when it merges,
  and otherwise to record its output and build nothing.
  (`~/temp/agent/pi-runs/lock-a-killed-git-left-for-a-reference-lock-answers-its-second-review-of-2026-11-15-prompt.md`,
  queued fourth.)
- **The controls under an address-space limit** (`7e9e3c2f3c`),
  their second review,
  ended 04:57:29:
  one thing,
  by reading,
  and it ran nothing
  (`mise` could not decrypt under its disposable home).
  The claim:
  a wait for the log's copies that gives up drops the receivers it took,
  so the next wait answers that every copy ended.
  The author is resumed for a control first
  (`~/temp/agent/pi-runs/controls-of-a-service-under-an-address-space-limit-answer-their-second-review-of-2026-11-15-prompt.md`,
  queued fifth),
  and the journal branch's author,
  whose run was going and whose brief names that wait as a shape to take,
  got a note at 05:08.
- **The wrapper under the gate container's Git**,
  its author's fourth run,
  ended 04:59:14 at `f6aaf6d9e5`.
  The helper keeps its own bound now:
  the query runs in a process group of its own,
  is ended and reaped at the bound,
  and "ended by the bound" is said only when the helper did that;
  a held pipe is left to its holder after a 250 ms grace and said.
  It measured the other waits and found the same two defects in `observe`,
  the shared wait of about 1,200 binary controls
  (8,005 ms against a one-second bound;
  a command's own `SIGKILL` reported as the bound),
  and left it,
  as one function was its round.
  Its review is queued second.
  **A fresh run is queued for `observe`**
  (`~/temp/agent/pi-runs/shared-wait-of-the-binary-controls-keeps-its-own-bound-and-says-how-a-command-ended-prompt.md`,
  fifteenth).
- **The long-runtime-directory controls**,
  their author's second run,
  ended 04:55:23 at `0bcc1fc7fc`.
  The linked-spelling control passes in all four arrangements;
  both planted comparisons now fail their controls,
  quoted.
  It found a third control of the same class outside its range
  (`service_instance::tests::one_socket_address_holds_a_name_of_the_longest_length_and_no_more` overflows in a home of about 87 bytes or more)
  and says the two binary controls the review noticed come from the shared fixture maker;
  neither has an owner yet.
  The five gate controls pass in two gate images.
  Its review is queued third;
  this time the range holds one code file that is not a test,
  so the package's writer takes it.
- **The record of another boot**,
  a fresh run,
  ended 04:54:17 at `1c3a90ddaa`.
  The wrapper now answers "unknown" for a boot part that is not 32 hex digits and a namespace part that is not digits,
  so a record whose shape is no writer's keeps its lock;
  two new controls failed before the change.
  It says no build of the branch inside the container exists:
  the attempt did not finish in 40 minutes under this machine's load.
  Its review is queued sixth.
- A launcher named `…second-review-git-policy-cli-push-stopped-at-its-window-ends-within-its-bound` started at 05:02:46 while that review's first run had written no summary and its review file read "NOT FINAL".
  The launcher check does not understand the name.
  Whether the first run died in the minutes held to one and a half threads is not yet read;
  the next round reads it.
- Read at 05:06:43:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 05:00;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  No resumed session is named by the credential scan.
  The queue held 83 entries at 05:08:56.

##### The landing's author shows three of the four claims hold and one cannot be reached, fixes them, and goes to review again (2026-11-15T04:49:50-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The landing that never waits**,
  its author's second run,
  ended 04:45:02 at `a7a6958f9d`,
  `main` merged.
  The review that had not run made four claims;
  the author gave each a control first.
  - Two fillings of one workspace:
    held,
    and worse than claimed,
    since the first filling then meets the second's file and its error arm removes the shared staging,
    target and marker.
    Now the marker file is held by the filling that claims it,
    under an exclusive `flock` taken in the open that publishes it and released by the kernel when that filling ends;
    a filling that cannot take it stages under its own name and touches nothing of the other's.
    Every removal is listed with whose folder it can be.
  - The lane's deadline leaves a tool's descendants:
    held,
    with a real `sleep` in the tool's group still running after the owning future was dropped.
    Now the drop of the child ends the whole group it leads.
  - An elapsed wait for a place answered as cancelled:
    the arm is wrong by reading and **no state reaches it**;
    the control passes at the old tip and with the fix out,
    because the job path answers "no place" before the fallback is entered.
    The author did not reword it;
    the next change removes the arm with the fallback.
  - A refused thread runs the storage call on the runtime's task:
    held.
    Now a refused thread is "no place",
    never work on the task.
  It also found that merging `0.6.1-alpha.38` made two controls red that counted the whole bound where this branch keeps one place back,
  and changed them to count the places.
  Clippy 0;
  both guards;
  the fourteen changed modules with no failed run;
  the binary landing controls all pass.
  No cost measured this round;
  it says nothing here touches a commit's path.
  It uses a lock
  (`flock` on the marker),
  with its reason written beside it,
  where the project's rule asks for lock-free first;
  the review weighs that.
  Its review is queued second
  (`main...a7a6958f9d`,
  46 code files that are not tests).
  Integration passes 29 and 34 wait on it.
- Read at 04:49:22:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 04:43;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The queue held 81 entries at 04:49:50.

##### The stop of a stopped push has its cause and a fix; three library tests that failed in the suite are green; a migration that refuses its own repository gets a fresh run (2026-11-15T04:44:34-05:00)

Not final and not approved:
what two fresh runs report and what the coordinating session queued.

- **A push stopped at its window ends within its bound**,
  a fresh run,
  ended 04:39:06 at `374f34c4b9`.
  The cause of the three `push_minimum_rate` controls that fail in the gate:
  `stop_push` read its bound afresh in two waits after the ceiling it states,
  the wait after the kill and the wait in `settle_locks`,
  so a stop whose member the kernel had not yet released took the stop's ceiling of 18.1 s plus a 5 s grace;
  with the 7 s window that is the gate's 30.4 s.
  Not the retry,
  not the sweep,
  not the window,
  each measured.
  The change makes the ceiling the whole stop's bound;
  the waits take what is left.
  A control at the code's seam:
  1.334 s against a 1.000 s bound with the fix out,
  1.086 s with it in.
  The three controls' wait is derived from the window,
  the ceiling and a measured fixture allowance
  (29.1 s),
  and they ran in 15.4 to 19.2 s on this machine and three of three in the gate's image.
  Clippy 0;
  guards 26 of 26;
  `SPEC.md` and two docs state the bound.
  It noticed and left alone:
  a server-name query that runs after the stop,
  inside the push's measured time,
  with a 30 s bound of its own,
  which could account for the gate's longest sighting of 57.6 s;
  no run owns that yet.
  Its scratch folder is named for 2026-11-16,
  a date not yet come;
  the name is wrong and the content is today's.
  Its review is queued fifth
  (`main...374f34c4b9`,
  two code files that are not tests).
- **The library tests that pass alone and fail inside the suite**,
  a fresh run,
  ended 04:42:05 at `2c37b9a4c3`.
  It found that "pass alone,
  fail in the suite" does not hold for three of the four on today's code:
  three failed for causes of their own,
  now fixed in three files,
  one of them a line of shipped code
  (a read of the runtime's built flavour replaced by its sibling,
  one atomic load);
  the fourth's cause was already removed on `main`.
  The library suite before:
  3 of 7,897 failed;
  after:
  none of 7,898.
  Clippy 0.
  Its review is queued sixth
  (`main...2c37b9a4c3`,
  one code file that is not a test).
  Three of the gate's standing failures wait on it.
- **A sighting it reported and left**,
  now a task of its own:
  `subvolume::the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree` fails two runs in three alone,
  because a wrapper process writes its own `cli-git-lock-holders` record while the migration copies,
  the catch-up counts that record as an entry the new subvolume lacks,
  and the migration refuses its own repository.
  Two other agents saw that control flaky today.
  That is a command failing for a reason of the wrapper's own.
  A fresh run is queued
  (`~/temp/agent/pi-runs/checkout-migration-does-not-refuse-its-own-repository-for-a-record-a-wrapper-wrote-during-the-copy-prompt.md`,
  thirteenth).
- Its other sighting,
  `commit::native_commit_waiting_notice::tests::a_step_that_appeared_after_the_ceiling_look_is_still_stopped`,
  passes alone and writes to no disk;
  the run reads its 19.2 s failure as the start of a process or the paging-in of the binary from a stalled drive.
  Not measured;
  no run owns it.
- Read at 04:43:27:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 04:35;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going.
  The queue held 82 entries at 04:44:34.

##### The removal guard goes back for three findings and has two held for the landed removal's branch; the review brief's coverage goes back for a placeholder taken as finished (2026-11-15T04:37:15-05:00)

Not final and not approved:
what two reviews report,
how the coordinating session weighed them,
and what it queued.

- **Removal refuses a worktree a process works in** (`f8509847f6`),
  its seventh review,
  ended 04:30:55,
  23 of 23 files,
  five things,
  four of them by a script against the built wrapper.
  - Reproduced:
    on the subvolume route the last look comes before the deletion listing and the destroy follows with no look;
    with the listing held and a nested worktree registered and edited meanwhile,
    the removal returned 0 and the edit was gone,
    and the removal's own log named the file as changed and then as deleted.
  - Read:
    on the plain forwarded route the wrapper recovers pending worktree copies after its last look and before Git.
  - Reproduced:
    a nested registration whose `gitdir` cannot be read is skipped,
    and the removal deletes the nested edit.
  - Reproduced:
    an alias whose value is `!git worktree remove` goes past the guard,
    which reads the caller's words.
  - Reproduced:
    the guard never asks about the target's own Git work;
    an edit hidden by `--assume-unchanged` or `--skip-worktree`,
    and a commit on a detached `HEAD` no reference names,
    go with an unforced removal.
- **Weighed**:
  all five are real.
  The first three are this branch's and go back to its author,
  its tenth run:
  the last look is the last thing the wrapper does before the destroy,
  on every route;
  what could not be read was not proved absent.
- **The last two are held,
  on purpose**.
  The landed removal's branch
  (`dfd6fab13e`,
  in review) carries exactly those two things:
  one place that says which command an invocation is and where it runs,
  aliases and `!` aliases included,
  and the questions about a target's own hidden edits and stranded commits.
  Two readings of an alias in one program would come to disagree.
  So the order is:
  the landed removal is reviewed and reaches `main` first;
  then this branch merges it and sends its guard's questions through that one reading,
  with this review's scripts for the two findings as the controls.
  The author is told so and asked to say where its guard takes the words it decides on.
  **Integration pass 41 as briefed is superseded by this order**:
  its brief names the removal guard at an older tip,
  and a new brief is written when the landed removal's review is in.
- **The review brief's coverage check** (`bfe448b896`),
  its second review,
  ended 04:32:14,
  15 of 15 files;
  the first review's six things are answered.
  Two new ones reproduced:
  a `review.md` that a reviewer wrote early and marked as unfinished is accepted as a completed review once the reviewer is killed;
  and a review already written that does not cover its change is skipped by the starter,
  which then answers 0 where the save command answers 1.
  Both worth their fix.
  One thing decides the first:
  every agent's report in this repository is marked "not final and not approved",
  finished reviews included,
  so that marking cannot be what tells a placeholder from a finished review.
  The author is asked for a line of its own with fixed words for "this review's runs are still going" and one for "complete",
  given by the brief's template and read by the check
  (`~/temp/agent/pi-runs/review-brief-coverage-answers-its-second-review-of-2026-11-15-prompt.md`,
  queued sixth,
  its third run).
  This session's hand-written briefs have asked reviewers for such an early file since 02:23;
  until the branch is in `main`,
  each review's first lines are read by hand,
  as before.
- Read at 04:35:33:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 04:30;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  Neither resumed session is named by the credential scan.
  The queue held 81 entries at 04:37:15.

##### The commit-service fix is reviewed clean and starts integration pass 51; the address-space controls and the lock-holders folder are answered and go to review (2026-11-15T04:31:37-05:00)

Not final and not approved:
what one review and two authors report,
and what the coordinating session queued.

- **The commit service of a unit the manager no longer holds** (`78750dd149`),
  its second review,
  ended 04:25:36:
  ten of ten files and the diff,
  no defect found.
  It ran 57 of the package's tests by name
  (the client's reach of the service,
  the messages,
  the hand-off and the ownership of a commit's scratch tree),
  all passing.
  It says it used the package's stand-ins and probed no real manager.
  So the review ran,
  and the branch goes to a pass.
- **Integration pass 51** is queued at the head for that one branch
  (`~/temp/agent/pi-runs/integration-pass-51-with-the-commit-service-of-a-unit-the-manager-no-longer-holds-asked-to-start-prompt.md`).
  Its brief asks it to run the author's proof against a real manager in a `podman` container once at the merged tip,
  and once with the wrapper of `main`,
  where the hand-over must fail,
  as the positive control.
  Pass 50 goes beside it;
  each meets the other through `main`.
  This is the fix for the commits that Git made and rolled back on this machine under `0.6.1-alpha.36`.
- **The controls of a service under an address-space limit**,
  their author's third run,
  ended 04:28:08 at `7e9e3c2f3c`.
  The control now waits for the limited service's own exit,
  at most 10 s,
  and requires the status the program gives when it has no worker,
  now a named constant in `service_main.rs` in place of a bare 4.
  With the three exits planted out the control fails
  (where the review's run passed);
  with the copier held back the moved controls pass.
  It lists every read of a copied log and what each decides.
  **It had already built a wait for the copier** before the note of 04:19 reached it
  (`dcdd99f5c2`:
  the copier signals its end on a channel and `settle_the_service_log` waits for it);
  by the note it left that in place.
  The journal branch's author,
  whose resume had not started,
  has that commit named in its brief with leave to read it and a suggestion to take the same names,
  so that the second branch to reach `main` does not bring a second wait.
  Its review is queued fourth
  (`main...7e9e3c2f3c`,
  six code files that are not tests).
- **The lock-holders folder**,
  its author's third run,
  ended 04:28:25 at `429503238b`,
  `main` merged.
  The four findings answered,
  each control quoted failing with its fix out:
  a lock a dead Git left in the Git directory and one beside an index Git was told to use are cleared on the record the common directory holds;
  the proof reads the record of the number the lock names;
  the Git run under a ceiling names its child the moment it exists.
  It lists every Git start and whether it is named,
  and says how pass 49's rule and its change meet.
  Cost:
  not measurable inside the spread
  (medians 56 and 63 ms,
  the same arm against itself reaching 267 ms).
  Clippy 0;
  guards and `lock::` 414 of 414;
  the gate's two controls pass on this machine and in the gate's image.
  Its review is queued fifth
  (`main...429503238b`,
  thirteen code files that are not tests).
  Two of the gate's standing failures wait on it.
- Read at 04:30:10:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 04:24;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The queue held 81 entries at 04:31:37.

##### The wrapper under the gate container's Git goes back a third time, for one test helper whose bound another program keeps (2026-11-15T04:25:14-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The wrapper under the Git the gate's container installs** (`253b4238cc`),
  its third review,
  ended 04:19:43.
  The range's files read in full;
  again nothing found in the two production files.
  Two things reproduced,
  both in the one helper the last round added,
  `real_git_within`,
  each by a program that imports the file and runs it:
  a descendant in a session of its own that holds the child's pipe makes the call outlast its bound
  (4,002 ms against one second);
  and a child that exits 124 or 137 by itself,
  or dies by a signal before the bound,
  is reported as ended by the bound,
  its status and output lost.
- **Weighed**:
  both follow from one choice,
  that `/usr/bin/timeout` keeps the bound and the helper guesses from a status what it did.
  Neither changes what the program does,
  and the fixture's queries of real Git start no such descendant.
  But the branch added the helper to make "no test waits without a bound" true,
  and the first finding shows it is not;
  the fix is one function.
  So the branch still does not go to a pass with a finding open,
  by the loop's own rule.
  The author is resumed,
  its fourth run:
  the helper keeps its own bound and knows by its own act whether it ended the child
  (`~/temp/agent/pi-runs/wrapper-under-the-gate-containers-git-answers-its-third-review-of-2026-11-15-prompt.md`,
  queued second).
- **What this costs**:
  seven of the gate's standing failures wait on this branch.
  Its production change has stood through three reviews with nothing found;
  three rounds have gone to its tests.
  That a wrapper fix waits on its tests' helpers is the rule working as written,
  and it is slow;
  the owner may want it otherwise,
  and the question is kept with the others.
- Read at 04:24:15:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 04:18;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The resumed session is not named by the credential scan.
  The queue held 81 entries at 04:25:14.

##### The journal branch goes back for a race in the fixture's log copier and a guard that a URL blinds; its third finding is weighed down to a line of documentation (2026-11-15T04:19:50-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **A service a test starts writes no line into the machine's user journal** (`2d001c892e`),
  its third review,
  ended 04:13:41,
  eight of eight files.
  It ran the 21 guard tests and the four new fixture tests,
  all passing,
  and two scripts of its own.
  - Reproduced:
    the read of a failed service's log races the thread that copies it;
    on one CPU,
    first try,
    the writer had closed with its marker written and the log read as empty.
  - Reproduced:
    a URL earlier on a line hides `Stdio::inherit()` from both guards,
    since `//` inside `https://` is taken for a comment and every `.stderr(...)` call counts as a stream that was given.
  - Read:
    a control that fails panics with the service's words in the message,
    and where the test runner's output is the journal,
    those words reach the journal.
- **Weighed**:
  the two reproduced findings are worth their fix.
  The third is taken differently,
  as this session's reading and open to veto:
  the requirement is that a service a test starts never writes into the journal by itself;
  what a failing test prints is the test's report and goes where its runner's output was sent,
  and the review before this one asked that a failure show what the service wrote.
  So the panic keeps the words;
  the author is asked to write the edge down and to make the quoted block recognisable as a quotation,
  and to say so if it finds the reading wrong.
- **The same race was found from another side** two hours earlier,
  by the review of the controls under an address-space limit,
  and that author had been asked to make such a read wait for the copier.
  Two branches would each have built that wait.
  The copier's file is the journal branch's
  (271 lines of it changed there),
  so the wait is given to the journal branch's author,
  and the going run on the address-space controls got a note at 04:19 to leave the copier alone,
  observe the exit itself,
  and list the reads that would still need the wait.
- The author is resumed,
  its fourth run
  (`~/temp/agent/pi-runs/service-a-test-starts-writes-no-line-into-the-journal-answers-its-third-review-of-2026-11-15-prompt.md`,
  queued fifth).
- Read at 04:18:23:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 04:11;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The resumed session is not named by the credential scan.
  The queue held 81 entries at 04:19:50.

##### The killed-Git lock refuses to write a record it cannot check, and the review brief's coverage answers from one table; both go to review (2026-11-15T04:12:00-05:00)

Not final and not approved:
what two authors report and what the coordinating session queued.

- **The lock a killed Git left on a reference**,
  its author's second run,
  ended 04:10:54 at `ca936e0b93`,
  `main` with pass 49 merged.
  - The gravest finding is answered by refusing to write a wrong record:
    a record claims the folder
    (device and inode the watch opened,
    compared when it is written,
    in its name,
    when it is read,
    and again just before the `unlink`),
    the file,
    the PID file's number in that folder against the child's identity,
    and that the run was complete.
    A folder that says it moved away makes the run record nothing.
    Records of the old shape are read by no one and swept,
    so their locks are kept.
  - The review's four programs,
    run against the new tip,
    now fail at their defect assertions;
    its planting program no longer compiles,
    since writing a record demands the folder's identity.
  - **It says one thing it did not do**:
    the brief asked it to run those programs before changing anything,
    and it read the review's recorded outputs and began with controls.
  - The drain stops at a stated count;
    one way of starting a watched Git serves the bounded runner and the asynchronous one;
    `objects` and `logs` are skipped only directly below a Git directory.
  - Five controls committed red;
    Clippy 0;
    guards 26 of 26;
    `lock::` 412 of 412;
    cost +0.4 ms and +0.7 ms paired,
    inside the spread.
  - It names what stays open:
    a command the wrapper hands straight to Git by `exec` cannot be watched;
    the commit service's own `update-ref` is unwatched;
    the bounded runner still writes no child record,
    which is the lock-holders branch's half.
  Its review is queued third
  (`main...ca936e0b93`,
  twelve code files that are not tests).
- **The review brief's coverage check**,
  its author's second run,
  ended 04:07:15 at `bfe448b896`.
  One table both commands answer from;
  fewer files than listed,
  no count,
  and "cannot be told" all answer 1,
  and a repeated save answers what the first did.
  A range is written and read as a Markdown code span,
  with nothing removed from inside.
  A test asks `git check-ref-format` about every printable byte at the start,
  middle and end of a branch name
  (285 questions,
  about 7 s) and requires each accepted name back byte for byte.
  Each control quoted failing with its fix out.
  Build,
  type check and lint 0;
  196 suites pass.
  It says old reviews now answer 1 where they answered 0,
  and leaves two questions:
  whether a coverage failure should also show in the starter's list of statuses,
  and whether the brief writer should write the reading record before the brief,
  which would close the kill window the review found.
  The second is a suggestion this session passes to whoever next works on that writer;
  nothing is decided.
  Its review is queued fourth
  (`main...bfe448b896`,
  fifteen code files that are not tests).
- Read at 04:11:27:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 04:07;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going.
  The queue held 82 entries at 04:12:00.

##### The commit-service fix has both claims shown to hold, a table of answers, and a real manager in a container; it goes to review again (2026-11-15T04:07:32-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The commit service of a unit the manager no longer holds**,
  its author's second run,
  ended 04:02:53 at `78750dd149`,
  `main` with `0.6.1-alpha.38` and `zbus` 6.3.0 merged.
  - Both claims of the review that had not run were given a control and both held;
    each control was committed red.
  - The table is in the module's doc:
    the manager's last answer
    (a state,
    not held,
    silent) against what this command asked
    (nothing,
    a start,
    a reset and start,
    a restart),
    with the sentence of each cell.
    "Asked" means an explicit call of this command and never a connection,
    since the client cannot tell whose connection made a socket start its unit;
    for `activating` the sentence says a start is under way and that this command asked for nothing itself.
  - The leg left unproved before:
    in a `podman` container with its own manager on a private bus,
    no network,
    the manager answers "not loaded" for a stopped unit and starts it when asked by name;
    with both units stopped,
    a merge through the wrapper handed its work over,
    the remote held the merge and the unit was active.
    The binary from before the fix showed the original sighting there.
  - `zbus` 6.3.0 changes nothing the client decides on:
    the builds with 6.2.1 and 6.3.0 printed the same 32 lines in the container.
  - Clippy 0;
    both guards;
    the changed modules 72 of 72;
    the binary controls of a start 64 of 67,
    the three being reds already standing.
  It noticed that a `target/debug` binary it ran held code older than its build,
  and could not tie it to a commit;
  it used that run only for what it showed.
  Its review is queued second
  (`main...78750dd149`,
  ten code files that are not tests).
- A container named `serene_driscoll` that two reports mention as not theirs was gone when read at 04:08
  (`podman ps --all` listed none).
- Read at 04:07:07:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 03:59;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The queue held 81 entries at 04:07:32.

##### The wrapper under the gate container's Git bounds every process its tests start and goes to review again (2026-11-15T03:59:40-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The wrapper under the Git the gate's container installs**,
  its author's third run,
  ended 03:55:04 at `253b4238cc`,
  `main` with `0.6.1-alpha.38` merged.
  It reproduced both findings first in the gate's base image.
  Every process start in the seven files the branch changes now has a bound:
  the version query,
  the modified wrapper build,
  the four global-argument queries,
  the direct metadata query and the typed-value sweep through one new test helper that ends a child at its bound and reaps it,
  and five bare waits of the forwarding tests.
  Both controls were committed without the bound and failed,
  then the fix;
  the fix taken out again reproduced the two failures.
  On the guards it reports that none refuses an unbounded start in a test:
  `source_guard::blocking_code_off_the_runtime` matches these spellings but reads release sources only,
  and the fixture's watchdog names no query and is armed only by a fixture.
  It describes the guard such a rule would need and did not build it;
  no run owns that yet.
  Clippy 0;
  72 of 72 and 18 of 18 on this machine and the same in the gate's base image.
  Its review is queued second
  (`main...253b4238cc`,
  four code files that are not tests).
  Seven of the gate's standing failures wait on it.
- Read at 03:59:16:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 03:49;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The queue held 81 entries at 03:59:40.

##### The landed removal's twelfth run answers its seventh review with three rules and goes to review (2026-11-15T03:50:16-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **The landed removal never destroys a nested repository,
  a detached worktree,
  a late commit or a hidden edit**,
  its author's twelfth run,
  ended 03:45:42 at `dfd6fab13e`,
  `main` merged.
  It ran the review's scripts first:
  all four findings reproduced at its old tip.
  Answered as three rules,
  each in one place:
  which command this is and where it runs
  (a built-in,
  a plain alias,
  an alias of an alias,
  a `!` alias whose value is one plain `git` command;
  a `!` alias with no readable `git` command is left to Git,
  and it says so);
  what the removal takes
  (the target and every registration inside it,
  asked on both routes,
  so a nested worktree's hidden edit is asked about);
  names compared as Git compares them
  (a capital `HEAD` is no longer dropped).
  With the four fixes planted out the review's scripts reproduce again and six controls fail;
  restored,
  24 of 24 pass at four CPUs.
  Cost against `8858f843ee`,
  interleaved,
  spread 2.6 ms first:
  +5.6 ms paired at the median;
  no Git start added on the ordinary routes.
  It names the lines where another agent's branch
  (the words a guard decides on) would meet its three functions.
  Its review is queued sixth
  (`main...dfd6fab13e`,
  21 code files that are not tests).
  Integration pass 41 waits on this review and on the removal guard's.
- Read at 03:49:53:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 03:43;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The queue held 81 entries at 03:50:16.

##### mpm-shadow's stale launchers, taken over by a fresh run, answer their seventh review and go to review (2026-11-15T03:43:27-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **mpm-shadow,
  stale launchers** (each removal proves the entry it removes),
  the fresh run that took the branch over,
  ended 03:38:34 at `c115e9ec4e`.
  Nine controls,
  each quoted failing with its fix taken out,
  all nine passing with the fixes in.
  Two things it found in the earlier author's own controls and says plainly:
  one control passed with its fix out,
  three runs of three,
  and was changed to wait for the blocked writer;
  another cannot be made red from its own two terms
  (size and modification time),
  because the content digest the run added proves more,
  so the control that goes red there is the run's own.
  Cost against `68bc782526`,
  interleaved,
  spread first:
  with nothing to do 0.97 times,
  inside the spread;
  retiring one launcher 1.07 to 1.20 times over three rounds,
  7 to 21 ms more,
  because the 5.6 MB launcher is read and digested twice.
  Clippy 0;
  827 of 827 tests passed.
  It did not merge `main`,
  and lists seven things it noticed and left alone,
  among them that placing a launcher replaces whatever stands at its name without the proof a retirement now needs.
  Its review is queued sixth
  (`main...c115e9ec4e`,
  twelve code files that are not tests).
- Read at 03:43:01:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 03:29;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The queue held 81 entries at 03:43:27.

##### The scratch root measures 354 GiB; four repository copies that ended reviews left are deleted (2026-11-15T03:37:51-05:00)

Not final and not approved:
a measurement by the coordinating session and one deletion.

- **Measured at 03:30** with `du` at depth one:
  `~/temp/agent` 354,154 MiB.
  Its largest folders:
  `change-reviews` 136,281;
  `pkgrepair-repair-off-the-path` 65,966;
  `sonnet-audits` 45,612;
  `record-of-another-boot-control-passes-in-a-container-scratch` 26,722;
  `kimi-trials` 16,476;
  `module-test-logs` 11,106;
  `pkgrepair-verify` 7,084;
  `pi-runs` 6,756.
  The scratch root is on the repository's drive,
  which had 1,997 GiB free of 3,727.
- **Inside `change-reviews`**,
  four folders of about 27 GiB each were whole copies of the repository that driver reviews made to build in:
  the start gate's cap from one file (third review),
  the start gate's machine-wide cap,
  the settled run that never ends as failed,
  and the brief writer for tests (third review).
- **Checked before deleting** each copy:
  the review's report,
  brief and reproductions stand outside it;
  no review unit of that name was going;
  no process had its working folder inside
  (464 processes read);
  Git does not have it registered as a worktree;
  the reviewed commit is held by a branch
  (`33bda3e7d2`,
  `7faa687169`,
  `8f9b026bdc`),
  and the fourth copy's `.git` file points at its review worktree's own Git folder in the repository.
  All four reviews are superseded by later reviews or by what is in `main`.
- **Deleted at 03:37:36**,
  those four paths by name,
  at disk weight 1.
  `change-reviews` then measured 27,800 MiB.
  Free space on the drive read 2,044,230 MiB right after,
  no higher than before to the gigabyte:
  either the copies shared their data with the checkout they were copied from,
  or the filesystem had not yet given the space back.
  Read again at 03:38:35,
  a minute after the deletion returned:
  2,044,118 MiB free,
  1,544,534 MiB used,
  so the space had not come back,
  and a deletion of plain files on this filesystem is settled within a transaction.
  The deletion therefore freed close to nothing on the drive.
  The filesystem is btrfs with `compress=zstd:3`
  (`findmnt`),
  where `du` counts a file's size before compression and counts data shared between copies once per copy;
  so the 354 GiB that `du` gives for the scratch root is an upper bound,
  not what the drive would get back.
  The drive's own figure is 1.37 TiB of data used of 2.98 TiB allocated
  (`btrfs filesystem df`).
  Which share of the difference is compression and which is sharing was not measured,
  since the copies are gone.
- **Kept on purpose**:
  the build trees of three reviews whose authors' resumes are queued and may run the reviews' reproductions against them
  (long runtime directory 4,727 MiB,
  add-never-skips 8,189 MiB,
  issue 6293's fifth review 3,839 MiB);
  each goes when its author's answer is in.
- **The other large folders,
  looked at 03:39 and kept**,
  none with a process working inside:
  - `pkgrepair-repair-off-the-path` and `pkgrepair-verify`
    (last written 2026-11-13 and 2026-11-12)
    are the scratch of the work that took the package repair off an add's waiting path.
    The repository's docs cite them by path:
    this file in fourteen lines,
    `doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md`,
    and `doc/handover/agents-at-once-on-this-machine.md`.
    They stay as cited evidence;
    their `stage-…` build folders are the only part that could go,
    and only if the filesystem's own measurement shows they hold space of their own.
  - `sonnet-audits` and `kimi-trials`
    (written 2026-11-09 to 2026-11-13) hold the audits of releases alpha.10,
    alpha.12 and alpha.14;
    the Kimi audit of alpha.14's LFS is still open work,
    so they stay.
  - The record-of-another-boot scratch belongs to a run that is queued or going.
  A measurement with `btrfs filesystem du` of what these folders hold alone and what they share was started at 03:40 as its own unit at disk weight 1.
- **That measurement,
  ended 03:45:05** (`btrfs filesystem du --summarize`;
  "exclusive" is what no other file shares,
  counted before compression):
  - `pkgrepair-repair-off-the-path`:
    63,408 MiB in all,
    13,372 exclusive;
  - `sonnet-audits`:
    38,889 in all,
    1,929 exclusive;
  - `kimi-trials`:
    15,641 in all,
    15,626 exclusive;
  - `change-reviews` after the deletion:
    27,445 in all,
    25,991 exclusive.
  So these four folders hold about 57 GiB that a deletion could give back,
  against 1,996 GiB free:
  nothing here presses on the drive,
  and nothing more is deleted for space.
  The tool could not read one file,
  a fixture a review made unreadable on purpose
  (`change-reviews/pnpm-override-lock-shim-takes-over-a-lock-whose-holder-is-gone/home/fixture-a-read-error-takeover-2/.auth.json.lock`).

##### The long-runtime-directory controls go back to their author: one still fails by the width of a process number, and two let a one-byte change through (2026-11-15T03:30:00-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The long-runtime-directory controls** (`a7f7bfd1df`,
  tests,
  their shared support and the image's file list;
  the brief written by hand),
  their review,
  ended 03:24:29,
  eight of eight files.
  It built the source in a folder of its own and ran 26 named controls in four arrangements:
  a home of two characters and of two hundred,
  a process number of two digits and of seven,
  inside a process-number namespace.
  All 26 passed in three of the four;
  three of five planted one-byte changes were caught;
  two controls at once chose separate folders;
  with every candidate folder too long the controls said so plainly.
  Three things reproduced:
  - with a home of 200 characters and process number 10,
    the link the linked-spelling control makes comes to exactly 107 bytes with the socket's suffix,
    a path address,
    while the directory itself is abstract,
    so the control fails;
    with a seven-digit process number it passes;
  - the control of the parent's choice never tries a limit equal to the first choice,
    so `>` changed to `>=` passes;
  - the control of the folder's name reads the name's length and not its bytes,
    so `>=` changed to `>` passes.
- **Weighed**:
  all three worth their fix.
  The first is the requirement the branch exists for,
  one path further in than the change reached.
  The author is resumed,
  its second run,
  asked to list every path whose side of the socket limit a control depends on and to fix each there,
  and to test every comparison of the helpers at its boundary by what the result is
  (`~/temp/agent/pi-runs/long-runtime-directory-controls-answer-their-review-of-2026-11-15-prompt.md`,
  queued second).
  Five of the gate's standing failures wait on this branch.
- **Noticed by the review and not entered as findings**,
  given to the author to weigh:
  two binary controls outside the range also fail with a 200-character home;
  the changed controls leave their empty per-process parent folder behind.
  The review also says its first Cargo launches wrote build output outside its own folder,
  into the machine's shared build directory,
  before it set both target variables;
  it did not walk or delete that directory.
- **The review's folder holds 6,953 MiB**,
  of which 4,727 MiB are its two build trees
  (`mutation-target`,
  `isolated-test-target`).
  They are kept for now,
  because the author's first step runs the review's reproductions against those built binaries;
  they are deleted once the author's answer is in.
  The drive that holds the scratch root had 1,997 GiB free of 3,727 at 03:30.
- Read at 03:29:07:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 03:11;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The resumed session is not named by the credential scan.
  The queue held 81 entries at 03:30:00.

##### The push of a branch that is not checked out goes back to its author: its new record can keep a stale worktree stale, and a commit there reverses a published merge (2026-11-15T03:12:30-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The push of a branch that is not checked out** (`cae78e1d7e`),
  its sixth review,
  ended 03:07:10,
  17 of 17 files.
  It built a copy with three tests of its own;
  each reproduced.
  - An automatic push whose merge the remote accepted,
    and whose connection then dropped,
    is reported as failed and never looked up:
    the automatic arm returns before the look at the remote that the explicit arm has,
    and the local branch stays behind.
  - A record of a moved branch whose owner is the resident service is skipped at every later sweep,
    because that owner is alive;
    the worktree stays at the new tip with the old files for as long as the service runs,
    and a commit there reverses the merge.
  - After a mixed `git reset` the index agrees with the new tip while the files are old;
    recovery compares index with `HEAD` alone,
    calls the checkout right and deletes the record;
    `git commit --all` then commits the old files over the merge.
- **Weighed**:
  all three worth their fix.
  The second and third are in the record the last round added,
  and both end with a published merge undone by an ordinary commit,
  which is the harm the branch exists to prevent.
  **None of it is in `main`.**
  The author is resumed,
  its eighth run,
  with one sentence asked for first:
  when a record of a moved branch is finished
  (every worktree on that branch shows the new tip in index and files,
  or holds a person's own changes,
  which are left)
  (`~/temp/agent/pi-runs/push-of-a-branch-that-is-not-checked-out-answers-its-sixth-review-of-2026-11-15-prompt.md`,
  queued fifth).
- Read at 03:11:43:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 03:05;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The resumed session is not named by the credential scan.
  The queue held 81 entries at 03:12:30.

##### The removal guard's ninth run answers its sixth review and goes to review; integration pass 50 has started (2026-11-15T03:06:17-05:00)

Not final and not approved:
what one author reports and what the coordinating session queued.

- **Removal refuses a worktree a process works in**,
  its author's ninth run,
  ended 03:01:26 at `f8509847f6`,
  `main` with `0.6.1-alpha.38` merged.
  It ran the review's scripts first and saw each finding at its old tip.
  Answered:
  the decision "Delete ignored,
  spare busy" is cited where the deletion meets a reader;
  one reader of registrations serves the sweep,
  the guard,
  the nested question and the record,
  so a detached nested worktree's edit is asked about;
  a path is built from bytes;
  a hidden process in the command's own control group,
  or younger than the worktree,
  keeps the worktree;
  the last look is asked after the deletion listing and just before Git;
  a kept record is read through a reader a pipe cannot block.
  Each control quoted failing with its fix out.
  Clippy 0;
  guards and `worktree::` 900 passed;
  the library once,
  4 of 7,935 failed,
  three on the gate's list and `lazy_runtime…a_build_that_finishes_while_the_caller_gives_up_is_kept`,
  which a fresh run already has as its task;
  the binary once,
  5 of 1,238 failed,
  all on the gate's list.
  It names the window that is left:
  the wrapper cannot look inside Git's own run.
  Its question on hidden processes is kept for the owner.
  Its review is queued fifth
  (`main...f8509847f6`,
  24 code files that are not tests).
  Integration pass 41 waits on that review and on the landed removal's author.
- **Integration pass 50** started
  (run folder `integration-pass-50-…-1`).
- Read at 03:05:52:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 03:00;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The queue held 81 entries at 03:06:17.

##### The landing's review read and did not run, so passes 29 and 34 still wait; the journal branch's answer goes to review (2026-11-15T03:01:09-05:00)

Not final and not approved:
what one review and one author report,
how the coordinating session weighed them,
and what it queued.

- **The landing that never waits** (`fc620ef950`),
  its review,
  ended 02:55:29,
  34 of 34 files and the diff.
  It says it built and ran nothing,
  so it clears nothing,
  and its four findings are claims:
  two fillings of one workspace still remove each other's staging folder,
  because the owner flag covers one file and the error arm removes the whole shared folder;
  the slow lane's two-minute deadline drops a package tool's future and kills the group's leader alone,
  leaving descendants beside a retry;
  a wait for a place that times out is matched as a closed semaphore and reported as cancelled,
  so work that never began uses up a try;
  when no thread can be started the storage call runs on the runtime's own task,
  where the lane's deadline cannot fire.
  All four name lines and a sequence and are cheap to show or refute at the code's seams,
  so the author is resumed:
  a control for each claim first
  (`~/temp/agent/pi-runs/landing-never-waits-answers-its-review-of-2026-11-15-prompt.md`,
  queued third,
  its second run).
  Integration passes 29 and 34 go on waiting,
  and with them the next reading of the commit-time lines.
  The answer is reviewed again,
  and that review must run.
- **A service a test starts writes no line into the machine's user journal**,
  its author's third run,
  ended 02:57:06 at `2d001c892e`.
  The four findings answered:
  a service's entry goes through the service's own sink and the sender refuses inside the service;
  a root's words are kept until its fixture is made fresh;
  the early-exit panic quotes the service's log;
  the guard's reader finds a start by its chain
  (31 counted entries holding 54 starts).
  Each control quoted failing with its fix out.
  Its own window in the journal:
  no line says a service started.
  Clippy 0;
  the changed binary modules 252 of 255,
  the three failures those already red on `main`.
  It says one control the review suggested does not ship,
  because two drives of it never reached the state,
  and says what stands in its place.
  It noticed 2,459 runtime folders
  (528 KiB) that test runs of every session leave in the shared scratch;
  no run owns that yet.
  Its review is queued fourth
  (`main...2d001c892e`,
  eight code files that are not tests).
- Read at 03:00:02:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 02:52;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The resumed session is not named by the credential scan.
  The queue held 81 entries at 03:01:09.

##### The driver's empty last answer and the review brief's template go back to their authors; a review that read fewer than all its files is taken as not covering (2026-11-15T02:53:28-05:00)

Not final and not approved:
what two reviews report,
how the coordinating session weighed them,
and what it queued.

- **The driver's empty last answer** (`dced95c897`),
  its sixth review,
  ended 02:47:32,
  19 of 19 files,
  four things.
  Reproduced:
  when the scan for work left running throws,
  the driver takes that for a list proved empty and sends the go-on prompt while the build it saw may still run;
  a driver that is dead and not yet reaped keeps its start time,
  is taken for alive,
  and its claim is never recovered;
  a kill between the link to a kept name and the removal of the claim makes the next recovery publish the message a second time.
  Read:
  two recoveries of one gone driver can remove folders under each other,
  and one ends its run as `driver-failed`.
  All weighed as worth their fix.
  Five reviews have each found the next place in the life of a claim,
  so the author is asked to write that life down once,
  every state on disk,
  every step and what a kill after it leaves,
  and to hold the code to it
  (`~/temp/agent/pi-runs/driver-empty-last-answer-answers-its-sixth-review-of-2026-11-15-prompt.md`,
  queued ninth,
  its seventh run).
- **The review brief's template** (`1bcee2933e`),
  its review,
  ended 02:51:51,
  nine of nine files and the diff,
  six things,
  each reproduced,
  none in the template itself:
  all are in the check of whether a finished review covers its change.
  The combined command exits zero after a review failed that check;
  "0 of 2 files read" is accepted;
  with no reading record a review that states nothing exits zero;
  a second save of the same valid review exits 1;
  an underscore in a branch name is stripped from the stated range;
  a comma or semicolon in a branch name is read as a second range.
  All weighed as worth their fix.
  The author is resumed and asked for one table both commands answer from,
  and for a reading of the range that returns any reference Git accepts byte for byte
  (`~/temp/agent/pi-runs/review-brief-says-what-the-change-is-answers-its-review-of-2026-11-15-prompt.md`,
  queued fourth).
- **Adopted,
  labelled,
  open to veto**:
  a review covers its change only when it states the range it was given and that it read every listed file.
  The repository's rule for a review is that it reads the paths its prompt names,
  whole files and the diff;
  the author's earlier choice that "4 of 9 files read in full" counts does not follow from it.
  The question kept for the owner at 02:12 stays open as a veto of this reading.
- Until that branch is in `main`,
  the starter's stopgap that appends the scope to each brief stays,
  and this session goes on reading each review's stated range and coverage by hand.
- Read at 02:52:11:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 02:46;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  16 runs going.
  Neither resumed session is named by the credential scan.
  The queue held 81 entries at 02:53:28.

##### A clean review starts integration pass 50; a review shows the lock watch can license the deletion of a live writer's lock, which is not in `main` (2026-11-15T02:49:35-05:00)

Not final and not approved:
what three reviews and one author report,
how the coordinating session weighed them,
and what it queued.

- **The controls of a refused service start** (`8784e0a823`),
  their review,
  ended 02:42:05:
  both files read in full,
  no defect found.
  It ran the changed module's six tests
  (a blocking full stream,
  a nonblocking full stream,
  a reader that makes room during the wait,
  a partial write,
  a closed reader,
  the queue's bounds) and two of the gate's controls of a refused start;
  all passed.
  So the review ran,
  and the branch goes to a pass.
- **Integration pass 50** is queued at the head for that one branch
  (`~/temp/agent/pi-runs/integration-pass-50-with-a-log-line-that-leaves-its-thread-only-when-the-stream-holds-every-byte-prompt.md`).
  Three of the gate's standing failures are what the branch began with.
  The pass is the first to run the wrapper's tests under `nightly-2026-11-15` and `zbus` 6.3.0,
  and its brief asks which compiler and library its build used.
  It also asks for the three gate controls in the gate's newest image,
  with the fix and,
  as a positive control,
  without;
  and for the unit tests of `bin/`,
  known red,
  one time.
  The release that carries it is `0.6.1-alpha.39`.
- **The lock a killed Git left on a reference** (`6a506fc03f`),
  its review,
  ended 02:44:09,
  eleven of eleven files and the call sites around them,
  five things.
  - The first,
    reproduced through the production binder:
    a watched folder that is renamed away and made again has the old inode's events delivered under the new folder's pathname;
    the tracker joins them with the new folder's PID file and binds another Git's lock to the watched Git's identity;
    after the watched Git is killed,
    a later command clears that lock while its real holder still runs.
    The control lock with no false binding was refused.
    That is two writers under one lock,
    the gravest thing a review of this work has reported.
    **It is on a branch and not in `main`**:
    `lock_watch.rs` and the binder are not released.
  - A Git run under a ceiling is neither watched nor recorded
    (reproduced);
    the asynchronous runner never starts the binder
    (mechanism reproduced,
    consequence read);
    a reference under a namespace named `objects` or `logs` is never watched
    (reproduced);
    the drain of the watch has no bound and can outlast its Git
    (read).
  All weighed as worth their fix.
  The author is resumed with one rule put first:
  a binding is a licence to delete,
  so a watch may miss a lock and must never bind a wrong one;
  what a binding claims is checked against the things themselves when it is written
  (`~/temp/agent/pi-runs/lock-a-killed-git-left-for-a-reference-lock-answers-its-review-of-2026-11-15-prompt.md`,
  queued fifth).
  The start under a ceiling is also in the lock-holders author's task,
  for the record of a child's start;
  each brief names the other's part and expects a merge at `forwarding.rs`.
- **The review-brief writer for a change to tests alone** (`a81284aa26`),
  its sixth review,
  ended 02:42:12,
  twelve of twelve files,
  nothing found in how a path is shown,
  two things reproduced in the names two branches share:
  a branch with nothing to review reserves the name and a reviewable branch after it is refused;
  and two starters at once write one review folder,
  so a reviewer whose worktree is one commit reads the brief and diff of another.
  The author had named the second and left it.
  Both weighed as worth their fix:
  this session's starter makes one call per review,
  so a guard inside one call guards nothing here.
  The author is resumed,
  its seventh run
  (`~/temp/agent/pi-runs/review-brief-writer-for-tests-answers-its-sixth-review-of-2026-11-15-prompt.md`,
  queued ninth).
- **The push of a branch that is not checked out**,
  its author's seventh run,
  ended 02:42:04 at `cae78e1d7e`.
  The four findings answered:
  a person's file at a path the repair would write is left alone;
  a failed worktree listing is not read as no worktree;
  the move writes a durable record before `update-ref`,
  swept at every command;
  an index that agrees while the worktree holds the merge is reported as holding.
  Seven controls,
  each quoted failing with its fix out.
  Cost:
  +13.1 ms paired at the median over the rounds without a stall,
  the price of the one durable write,
  kept as a question for the owner.
  It names one state it left open:
  a worktree registered after the listing whose own `reset` read the old tip,
  killed before the second listing.
  914 tests pass on the merged tree.
  Its review is queued third
  (`main...cae78e1d7e`,
  17 code files that are not tests).
- Read at 02:46:49:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 02:38;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  15 runs going.
  Neither resumed session is named by the credential scan.
  The queue held 81 entries at 02:49:35.

##### The wrapper under the gate container's Git has no finding in its code and two in its tests; it goes back for those (2026-11-15T02:39:22-05:00)

Not final and not approved:
what one review reports,
how the coordinating session weighed it,
and what it queued.

- **The wrapper under the Git the gate's container installs** (`0394659183`),
  its second review,
  ended 02:34:30.
  Both production files of the range read in full,
  no defect found in them;
  three targeted tests passed against Git 2.56.1,
  and a probe of 125 wrapped and direct results for spellings of `index.maxPathLen` found no mismatch.
  Two things reproduced in test files the range changed:
  `git --version` is run with no bound in `binary/binary_resolution_tests.rs` (line 48) and in `repo_read/git_metadata_tests.rs` (line 63),
  the second before the test's fixture and its watchdog exist;
  with a Git that never answers,
  each test gave no verdict until the review's own deadline ended it.
- **Weighed**:
  the reader's change itself stands reviewed with nothing found.
  The two findings are small and real:
  the project holds a test to "nothing waits for good" as it holds the program,
  and the package has bounded helpers for this.
  So the branch is not sent to a pass with them open;
  the author is resumed at the head of the queue for them alone,
  asked to list every process a test of its range starts and to say whether a guard should have refused an unbounded one
  (`~/temp/agent/pi-runs/wrapper-under-the-gate-containers-git-answers-its-second-review-of-2026-11-15-prompt.md`,
  queued second).
  Seven of the gate's standing failures wait on this branch.
- Read at 02:38:40:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 02:22
  (counted with `rg --count`;
  the first form of that check read the status of the wrong command in its pipe and is corrected);
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  17 runs going,
  the cap.
  The resumed session is not named by the credential scan.
  The queue held 81 entries at 02:39:22.

##### The controls under an address-space limit and the commit-service fix go back to their authors; the second review read and did not run (2026-11-15T02:30:27-05:00)

Not final and not approved:
what two reviews report,
how the coordinating session weighed them,
and what it queued.

- **The controls of a service under an address-space limit** (`d2d874b3fc`,
  tests alone,
  the brief written by hand),
  their review,
  ended 02:24:44.
  It read both files and the service's files they exercise,
  built a disposable copy,
  planted six breaks one at a time and ran one named control against each.
  Four of the controls caught their break.
  Two things reproduced:
  the control of a service that ends before it listens passes when the service's three exits are replaced by returns and the service stays alive for twenty seconds,
  because it reads the log line and never the exit;
  and the same assertion fails a correct service when the thread that copies the log is held for 250 ms,
  because nothing waits for that thread.
  Both weighed as worth their fix,
  and as one mistake:
  what the service said is read as what it did.
  The author is resumed and asked to observe the exit itself,
  and to list every other read of a copied log
  (`~/temp/agent/pi-runs/controls-of-a-service-under-an-address-space-limit-answer-their-review-of-2026-11-15-prompt.md`,
  queued seventh).
  The hand-written brief did its work:
  the review states its range,
  both files,
  and every run.
- **The commit service of an unloaded unit** (`fc0b529839`),
  its review,
  ended 02:26:33,
  nine of nine files.
  It says it built and ran nothing.
  By the project's rule a review counts by what it ran,
  so this one clears nothing,
  and its two findings are claims:
  a service that is `activating` at the ceiling is described as never asked to start,
  though the client's own connection started it;
  and the manager's repeated "no such unit" after a start was asked is dropped and reported as silence.
  Both are about the words a person reads,
  both are the collapse the change itself was made to remove,
  one step later,
  and both are cheap to show or refute with the fixture the author already has.
  The author is resumed:
  a control for each claim first,
  then one table of the manager's answers against what the client has done,
  and the leg its report left unproved,
  a real manager,
  in a container
  (`~/temp/agent/pi-runs/commit-service-of-an-unloaded-unit-answers-its-review-of-2026-11-15-prompt.md`,
  queued third).
  The answer is reviewed again,
  and that review must run.
- Read at 02:29:21:
  no `ELOCKED` and no `rmdir` line in the user journal since the lock shim's merge;
  no failed start in the filling unit's journal since 02:22;
  no launcher had outlived a run;
  no process worked inside a worktree whose run was not going;
  14 runs going.
  Neither resumed session is named by the credential scan.
  The queue held 82 entries at 02:30:27.

##### This session's queue stood still for nine minutes on one entry and is moving again; the drive's stalls ended with the snapshot cleanup (2026-11-15T02:23:19-05:00)

Not final and not approved:
an error of this session's tooling,
what was done about it,
and what the probe shows.

- **The queue stood still from 02:12:19 to 02:21:55.**
  The entry at its head was the review of the long-runtime-directory branch
  (`main...a7f7bfd1df`).
  The package's command that writes a review's brief answered "nothing to review under package/git-policy/cli/src/native",
  since it reads that range's one file there as a test;
  this session's queueing script had counted that file as code and let the entry in.
  The starter threw,
  left the entry at the head,
  and failed the same way every round:
  four rounds by the unit's journal
  (02:12:19,
  02:14:53,
  02:17:27,
  02:20:02).
  Nothing started in that time and the count of runs fell from 17 to 12.
  It was found at 02:21 when this session looked at why the count was under the cap,
  not by any check.
- **Done**:
  the entry was taken out at 02:21:55 and runs started again
  (14 going at 02:23:19).
  The starter now takes an entry whose brief cannot be written out of the queue,
  keeps it whole with the command's words in
  `keep/entries-taken-out-of-the-queue-because-their-brief-could-not-be-written.jsonl`,
  and ends with status 0,
  the reason written at the line;
  the edited script was checked to parse and its new branch has not run yet.
  The branch's review is written by hand,
  as for the other change with no code file that is not a test
  (`~/temp/agent/change-reviews/git-policy-cli-long-runtime-directory-controls-in-the-gate-container-a-change-to-test-support-and-the-image/brief.md`,
  queued second).
  Each round's checks now include whether the filling unit wrote "a start failed" since the round before.
- **Two scripts of this session disagree on what a test is**,
  the queueing check and the package's writer,
  and a third,
  the brief writer for every kind of code file,
  is in review to settle it in the package.
  Until that is in `main`,
  the starter's new branch keeps a disagreement from stopping the queue.
- **The stalls ended with the snapshot cleanup**,
  as on the night before.
  `snapper-cleanup.service` ended at 01:45:02.
  At level 17 before that,
  from 01:00:46:
  43 readings,
  ten a second or more on either drive.
  After it,
  to 02:23:05:
  39 readings,
  none a second or more,
  the slowest 116 ms,
  with 12 to 17 agents,
  a container gate and the daily update running.
  The cap stays at 17;
  whether it goes back up is the question already kept for the owner,
  and this is evidence for it
## Git wrapper and shadows

### Where the work stands at 2026-12-16T23:53:20-05:00

This section holds what is open now.
Rewrite it when the state changes,
and move what lasts to its own document.

#### What the owner decided on 2026-12-16, and what is left of it

- Pants takes over the tasks,
  and agents start tasks with `task-run` until then
  ([decision](../decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md)).
- Everything has to be able to run on Beam,
  and four components are released
  ([decision](../decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md)).
- A merge in conflict is parked,
  and built files are built again
  ([decision](../decision/cli-git-a-merge-in-conflict-is-parked-and-built-files-are-built-again.md)).
- A protection that would keep something useful out allows it (rule `BKU` in `AGENTS.md`).

#### The next wrapper alpha

`0.6.1-alpha.109` is installed.
`main` holds the mends of issues 6992,
6993,
6995,
6996,
7000,
7001,
7002 and 7004 since 2026-12-16.
None of them is released.
The installed service tries again and again to remove worktrees another program holds:
it took 28 % of one processor over five hours that evening,
and 6996 ends that.

1.  Land what the agents of 2026-12-17 finished (changed 2026-12-17T16:17:09-05:00).
    Wrapper 0.6.1-alpha.110 is released and installed,
    root's own copy is the same version,
    the checkout's mount is shared,
    and a ZFS worktree can be made and removed again
    ([what was done as root](../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md)).
    The owner reboots next.
    After it,
    look first whether the checkout and the worktrees are mounted and shared
    and whether one worktree can be made and removed,
    then land the branches.
    All agent runs of that day ended by themselves,
    their branches are on `origin`,
    and their reports stand in `final` messages of the runs under `~/temp/agent/pi-runs`
    until the daily clean-up takes them.
    For the alpha after this one:
    a clone is searched through every copied worktree it carries before it is handed over (issue 7029),
    every command reads all worktree registrations (issue 7028),
    a refused removal leaves its unmount request open (issue 7031),
    and a worktree whose creation was cut off cannot be removed (issue 7002,
    its branch is finished).
    A rented machine prepared before commit `7d210390335` fails every test that pushes through the service,
    because root owned the state folder there.
    The refusal of a forced push to `main` (issue 7009,
    [decision](../decision/the-git-wrapper-refuses-a-forced-push-to-main.md))
    and the package links of a new worktree (issue 7010) are on `main`.
    Until 7010 is released,
    a fresh worktree's links can lead nowhere for minutes or for good,
    and `mise exec -- pnpm install --offline --frozen-lockfile` from its root repairs them in seconds.
2.  Release,
    install,
    and see that the service stays quiet.
    The wrapper names one exact version of the scanner,
    so it has to name `forbidden-strings` 0.7.0 by then.
3.  Time ten worktree adds,
    then close 6974.
4.  Try each issue named here with the installed program,
    then close it.
    For 7002 remove the half-made worktree `pi-tests-keep-their-throwaway-repositories-to-themselves` with it.
5.  Finished worktrees that Steam holds go then too
    ([the decision and the trial](../decision/cli-git-zfs-forced-removal-authority-and-reach.md)).
    For that the checkout's mount becomes shared,
    which needs the owner's word because it changes the host.
6.  Measure the commit shapes (issue 6358).

One state can still destroy a person's files unseen:
a discard can write outside the worktree (issue 6383).
The wrapper will name each file overwritten there after the command has run,
and refuse nothing
([decision](../decision/the-git-wrapper-only-warns-when-a-command-overwrites-a-file-outside-the-worktree.md)).
The branch that ends in `a-discard-that-writes-outside-the-worktree-is-seen` builds it.
Issues 6383 and 6426 name further states and stay open
([what the branches held for the ZFS switch still hold](../../package/git-policy/cli/doc/what-the-branches-held-for-the-zfs-switch-still-hold.md)).

The wrapper's check,
Clippy and tests belong on a machine at Beam,
because this computer's memory and disk are the bottleneck
([the commands](../../package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)).
Name those commands in every brief that changes the wrapper.

The setting `builtFiles` stays out of `monochromatic-git-policy-cli.config.jsonc` for now.
Building them again was slow and is mended on `main` since 2026-12-17:
a merge with one bundle went from 133 s to 14 s,
one with nine from seven to seventeen minutes to one to two and a half.
The setting goes in once a release that knows it is installed.

#### The way to `task-run` and to Pants

Agents start a package's task with `task-run` since 2026-12-16 (rules `CM3`,
`CM5` and `CM6` in `AGENTS.md`).
It is a command in every checkout,
and it hands a package without a `task.ts` over to `mise run`.
The tasks of the root stay with `mise run`.

The owner wants Pants in place and `task-run` gone as soon as possible:
no work goes into `task-run` beyond keeping today's tasks starting,
and the tasks for Pants come first when a place for an agent is free.
Beside the pilot three branches prepare the move:
`every-task-is-sorted-by-what-it-needs-from-pants`,
`a-generator-writes-the-pants-files-from-the-task-files` and `the-push-checks-start-through-pants-without-mise`.
None of them goes to `main` before the owner has seen the numbers of the pilot.

The Pants pilot is the first stage of the migration.
Its page is `doc/planning/task-slice-pants-pilot.md`
on the branch that ends in `what-pants-costs-with-many-checkouts-and-one-package`.
Two parts have ended:

- All nine tasks of one package run in a sandbox that makes its own package links,
  and a second checkout takes over the finished result byte for byte.
- A program writes the Pants files of 2,930 of 3,253 package tasks,
  and of none of the 71 root tasks yet.
- The process Pants leaves behind holds 143 to 161 MiB for each checkout and never ends by itself.
- A build of half a second looks slower with Pants:
  a reused result took 3.6 s without the process Pants leaves behind,
  against 0.45 s for `task-run` building afresh.
  The two sides did not run in the same place:
  Pants in a container with 4 processors and 12 GiB,
  `task-run` on the machine itself with 3 processors and 4 GiB,
  in turns and timed by the same script.
  So the third part measures both in one place.
  With that process running,
  a build took 1.9 s,
  but there the task ran again,
  so nobody has measured a reused result with it yet.
- A second generator,
  on the branch `feat/a-generator-writes-the-pants-files-from-the-task-files`,
  was tried with four unlike packages.
  All 36 tasks that end did so with the same exit code under `mise` and Pants,
  and 34 left the same files.
  The other two differ only in what `cargo-shadow` writes,
  because Pants starts Cargo without it.
  Pants prints what a task says on standard error,
  with a prefix.
- Every one of the 3,325 tasks is sorted on the branch `docs/every-task-is-sorted-by-what-it-needs-from-pants`.
  444 of them never end (watchers and servers),
  so Pants cannot reuse a result of theirs.
  2,510 share their text with others,
  in 99 groups.
- On GitHub it starts on Linux.
  There is no Pants for Windows,
  on macOS the task finds no `node`,
  and it cannot choose the checks of a push yet.

The third part measures what decides the matter:
the tasks that take 10 to 160 s,
from which length on reuse gains,
and how often agents would find a finished result.
The owner is asked with those numbers,
and nothing is built around them before the answer.
`pants-findings-for-the-generator.md` waits for it too.

#### Releases the owner chose

An issue closes only when its users got the mend by the normal way,
so each release is followed by a use of the installed program and then by closing what it mended.

- `nested-wayland-session` 0.7.0 is published and installed.
  Issue 7007 stays open:
  a client now and then gets half the frame callbacks,
  in the released version too.
- `logger-core` 0.5.0 and `fs-path-core` 0.2.3 are on npm.
  Issues 2349 and 2352 wait for a use of the installed package that shows their mend.
- `forbidden-strings` 0.7.0 and `forbidden-regex` 0.1.3 are on crates.io,
  and the programs for eight platforms are on GitHub.
  The issues that waited for them are closed.
  The scanner inside the wrapper becomes the new one with the next wrapper alpha.
- The editor 0.2.0 is published for x86-64 and ARM64.
  Nobody has opened its window on ARM64,
  and the release says so
  ([the owner's answer](../decision/ide-releases.md)).
- The music player has the most mends waiting,
  and another session works there.
  Its release is not part of this list.

- The next linter release has to read workflows with YAML anchors
  (task `the-linter-reads-a-workflow-with-yaml-anchors`).
  An installed linter ends every lint on a rule it does not know,
  so a new rule goes into the settings only after the release that has it is installed.

`@monochromatic-dev/type-guard-core` is on `main` and not on npm.
Publish it before the first release of `config-rolldown` or `watch-restart-cli`,
if their built files import it then.

#### Branches that stay unmerged

- `fix/unit-tests-run-against-what-was-just-built` waits for Pants,
  by the owner's word of 2026-11-10.
- `fix/a-value-under-the-empty-key-can-be-read-and-deleted`.

#### Agents

How many run at once and what bounds them is in [agents at once on this machine](agents-at-once-on-this-machine.md).
The scripts of the coordinating session share one lock for everything they write to `main`,
until the wrapper that parks a merge is installed.

#### Work on Beam, and the checks of a push

`mvm --backend beam run-commit -- <command>` runs any command on a fresh machine at Beam
that holds one pushed commit of this repository
([README](../../package/mvm/cli/README.md)).
A call without a name uses the machine that belongs to the worktree it is made in,
a second caller of a machine at work is refused,
and an idle machine pauses by itself.
Containers start there without a setting of their own.

The checks GitHub runs after a push to `main` rarely came to an end,
because each push started a quick check of its own and those filled every runner place.
Since 40854c9f5aa one quick check runs and one waits
([README](../../package/monorepo-task/core-exec/README.md)).
Seen on GitHub on 2026-12-17:
overtaken runs are green and take no runner,
and replaced heavy checks are named as moved.
A heavy check that ends was not seen yet.

The job `quick checks` ends green even when a check inside it failed.
The last job,
`one status for this commit`,
names the red ones,
so read that one.
Of what the run for `cbed1528019` named on 2026-12-17 this is left:

- the lint of `.github/actions/music-player-*/action.yml`
  (task `the-music-players-workflow-steps-hold-one-command-each`);
  the Codex session that worked on the music player in the main checkout is gone
  (the owner,
  2026-12-18 05:00:
  "The codex session is now dead."),
  so no session holds the music player now;
  asked the same night whether this session lands its lint fixes for the music player,
  the owner chose "Land the fixes (Recommended)";
  its five branches and every other music-player branch on `origin` are deleted
  (`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
  section "The music player's old branches go from `origin`");
  issues 96,
  97,
  98,
  108,
  128,
  136,
  201,
  260 to 263 and 275 start only once Mise is completely removed
  (the owner,
  the same night:
  "Sorry,
  changed my mind - the old issues must not be started before mise is completely removed.",
  which replaced the answer "Start them after Pants wave 2").
  That hold covers every old review issue,
  not only the numbered ones:
  asked at 2026-12-18T22:51:20-05:00 whether the other ready-for-agent issues may fill free agent slots before Mise is removed
  (for example 1618,
  1649 and 1762),
  the owner chose "Hold all old issues (Recommended)",
  so free slots go to the Pants and Mise work;
  and the music player is still not released;
- the lint of one workflow whose YAML anchors the linter cannot read
  (task `the-linter-reads-a-workflow-with-yaml-anchors`);
- the fuzzing of the logger,
  which covers a line more or less from run to run
  (task `the-loggers-fuzzing-covers-the-same-lines-each-time`).

Lint a file there without `--config`.
`.github/actions` and `.github/workflows` have settings of their own with the rules for shell steps,
and `--config` with the file of the root replaces them,
so the linter then finds nothing.

The rule `rust/avoidable-closure` still warns at 2,283 places of the wrapper.
GitHub's check leaves that rule out,
but the package's own lint on this machine stays red through it.
The places lie in 655 files,
so they come after the release of the next alpha.
Until a finished run is green,
`main` is checked by what each landing runs here,
so every landing runs the lint of the packages it touches.

### Current workstation at 2026-12-15T13:59:02+00:00

The checkout is on ZFS.
The signed native package manager was verified across all 32 checkouts.
Keep the original checkout and its separate snapshot for rollback.
The first workstation reboot passed.
Two more worktrees mounted and retired after the previous seven removals.
The [release verification](#release-verification) covers the Git wrapper,
chromapm and all three shadows.
Keep this session focused on their maintenance.
The [earlier work log](../audit/cli-git-work-log-2026-11-27.md) preserves the previous rounds and their open questions.

#### Local resources and overflow

The owner changed the resource policy on 2026-12-14 at 13:28 UTC.
Use local resources first for every kind of work.
On 2026-12-15 the owner added that work is preferably offloaded once any local resource is at 75% or more
(60% since 2026-12-16),
and that `beam` falls back to on-demand capacity when spot is unavailable.
For external compute use `beam`,
spot first.
Do not provision OVH.
Earlier provider directions are historical.
The worker for the earlier combined checks was released at 12:46 UTC.
The provider and Kubernetes showed no remaining pools,
nodes or volumes.
The cost and cleanup record is in `a209202e35`.
The generic rule `LXO` is in `1884f69a94`.
The [compute decision][compute] records the separate provider choice.
Codex used local tests and cached images for the system package work and the wrapper checks.
No external compute was provisioned after the change.

#### One package manager in every checkout

Use `chromapm.plan.jsonc`,
`chromapm.lock.json` and `chromapm.env.json`.
The owner extended the switch to all older worktrees at 13:02 UTC.
Use only `chromapm`,
including for a worktree that predates it.
The public operations include `add`,
`setup`,
`store status`,
`store prune`,
`cache delete` and `prune`.
Only an adjacent launch record selects a tool to start.

The main checkout reports 68 tools in sync.
The account reports 59.
All 160 launcher checks across 32 checkouts resolved to the signed binaries and their own lockfiles.
The main checkout uses the [published pins][milestone-pins].

- [Git wrapper][git-live] `0.6.1-alpha.108`,
  published 2026-12-15T22:13:34Z,
  in the main checkout and the account.
  The root handler stays on `0.6.1-alpha.106`.
  Older checkouts pin `0.6.1-alpha.103`.
- [Chromapm][manager-live] `0.3.0-alpha.5`.
  Older checkouts pin `0.3.0-alpha.2`.
- [Cargo shadow][cargo-live] `0.1.5-alpha.54`.
  Older checkouts pin `0.1.5-alpha.51`.
- [pnpm shadow][pnpm-live] `0.1.3-alpha.12`.
  Older checkouts pin `0.1.3-alpha.11`.
- [Search shadow][search-live] `0.2.3-alpha.15`.
  Older checkouts pin `0.2.3-alpha.13`.

The generated lock in `93ea3a3a96` changed only Git after the five releases in `d074d9a132`.
The account kept its other 58 entries too.
Use the [workstation record][deployed-git] for deployment evidence and reversal.

The 28 older worktrees are gone since 2026-12-15T17:54:44-05:00,
so what this page says of older checkouts and their pins is history.
Every commit only they named has a local branch `chore/kept-from-worktree-<name>-<number>`,
and the few edits they held uncommitted are committed to their own branches.
How a half-deleted one is settled:
put back the tracked files that are gone,
which brings its ignore rules back,
then remove it with the plain command when it is clean.

In the 28 older worktrees `chromapm list` reported six differences and exited with status 1.
The three new reports concern system packages.

- The older pnpm links still name the managed `12.29.0` instead of the matching system command.
- The older dprint pin is `0.66.3` and the system command is `0.67.1`.
- The cached uv `0.13.14` matches the old pin.
  The command link still names the system executable,
  now `0.13.15`.

The following three reports predate the reboot.
The [daily update][daily-release-pins] advanced `watchexec` from `2.8.0` to `2.9.1`,
`cargo-binstall` from `1.29.0` to `1.30.0` and `npm:agent-browser` from `0.45.0` to `0.45.1`.
The archived manager and the installed one had already reported these three differences.
A frozen install can replace shared tools.
Naming two tools in a private checkout still asked for an unrelated language server.
The [install command][install-contract] processes the whole lock.
Leave other sessions' shared tools alone.
Keep the other checkouts' pins and edits intact.
The timer still runs `chromapm:update:daily`.

[milestone-pins]: https://github.com/Aquaticats/Monochromatic/commit/93ea3a3a96132d1cbcf27c6e5d883e5ed197edfd
[install-contract]: ../../package/chromapm/cli/README.md#adding-a-tool-with-install
[daily-release-pins]: https://github.com/Aquaticats/Monochromatic/commit/74d42b4b36ded8af72c7940593b3db925e87f3da
[git-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.108
[manager-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.5
[cargo-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-cargo-shadow-v0.1.5-alpha.54
[pnpm-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-pnpm-shadow-v0.1.3-alpha.12
[search-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-search-shadow-v0.2.3-alpha.15

Ten peers first fast-forwarded to `fc8cb2282c`.
Their archive checks now follow the renamed `chromapm-build-binary` job.
Seventeen others received scoped updates.
The last peer was in a merge when this work started.
In `join-of-the-two-cargo-shadow-alpha-18-fix-branches` the changes are in the working directory only.
The original merge parent and every index entry are unchanged.
Leave that merge to its owner.
Keep the existing local edits in both affected READMEs separate from the migration.
The private record has the originals and a check of the owners' individual edits.

Codex checked the 28 linked worktrees again after the instruction and link updates.
Those changes have 27 scoped commits and one working copy in the open merge.
All existing `AGENTS.md` files carry `LXO`,
`LCR` and `RQB`.
The one partial checkout with `AGENTS.md` already deleted still has that deletion.
Keep the 28 linked worktrees on their own pins.
The older checkouts can warn about a shared executable that is newer than their own pin.
Some older locks also predate the lint update in `41687cf9dd`.
Keep the prior locks and their managed copies available for rollback.

The two standalone Rust measurement programs and their guide now use the `chromapm` path and Rust 2024.
Codex compiled both with warnings denied.
The corrected instructions are committed in 26 checkouts.
The existing merge has the edits in its working copy.
Two partial checkouts still lack the files.
All 25 named branches matched GitHub and four checkouts were detached.
The three affected paths in each revision are recorded under `example-paths-20261214/` in the private inventory.

Codex checked the release documentation separately with the test source in each checkout.
The [first release under the new archive name][native-package] remains available.
Older checkouts can consume the published musl archives without changing their own GNU release jobs.
The documentation check passes on the 23 complete working copies.
Four others still have local deletions of the required sibling guides or base image record.
Two lack the test source.
The isolated copies with the missing documentation supplied passed for all 27 copies with a test.
Keep those deletions intact.
The evidence and supplemental copies are under
`~/temp/agent/shadows-after-zfs-20261214T1024Z/system-packages/archive-doc-tests/`.

[native-package]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.2

The four incomplete checkouts without Oxlint sources can install the locked tools after
[the dispatcher fix][dispatch-fix].
The checkout without a root `mise.toml` used the signed executable directly.
Some partial checkouts lack the usual ignore files and show `.cache/` or
`.config/mise/conf.d/30-toolchain-env.local.toml` as untracked.
Those files are generated locally.
Never stage them.
All 64 available identity comparisons passed.
Three partial checkouts lack the test sources.

The new project and account cleanup path units are enabled.
Both services consumed the first install marker and exited successfully.
The [Cargo cleanup record][cargo-mount-history] explains the retired clone paths.
The latest removal left no unresolved requests or staging claims.
Check the [two independent holds][cargo-holds] when a pin stays unreadable after a mount record retires.
The Git container tests now leave their logs and disposable folders under the same package directory.
The private inventory and undo instructions are under
`~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/`.
The earlier `before-verified-shadow-releases/` directory holds the old launchers,
the prior binaries and the saved account copy of llama.cpp ROCm `b1405`.
Scheduled pruning kept `b1407` and retired `b1405`.

[dispatch-fix]: ../../mise.toml
[cargo-mount-history]: ../troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md
[cargo-holds]:
  ../troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md#two-independent-holds-on-2026-12-14

The owner asked to use libraries already in the catalog whenever they reduce owned production lines.
Rule `LCR` landed in `3706f92320`.
Exclude tests and comments and count the integration code.
Cargo now uses Jiff for calendar arithmetic and RustCrypto for Git object names.
The two files and dependency declarations together lost 161 production lines.
The registry timestamp fixes and comparison with Git on PATH are in `1581441d2e`.
All 23 focused tests and Clippy passed.

#### System packages selected on this workstation

Codex merged [issue 6316](https://github.com/Aquaticats/Monochromatic/issues/6316) in `d642541d6d`.
The [selection rules][distro-selection] apply on writable Arch,
CachyOS,
Debian,
Ubuntu and Alpine systems.
A full install or inventory checks ownership,
the exact upstream version and every required command.
The managed installer handles unknown systems and incomplete or differing packages.
The verified project archives remain managed.
A partial update retry keeps its own prerequisites.

The frozen installs after the reboot selected 12 system packages in the project and 13 in the account.
Alpine virtual packages with no files no longer interfere with the ownership check.
The system upgrades brought pnpm `12.29.0`,
uv `0.13.15` and dprint `0.67.1` into line with the project pins.
The project refreshed seven command links and the account refreshed six.
The pnpm shadow still comes first on PATH and delegates to the matching system program.
A private frozen installation used six system commands from five real CachyOS packages with no download.
Both inputs and three competing binaries retained their hashes.
The Ubuntu and Alpine controls read real cached package metadata with stand-in executables.
The installed manager checks current worktree declarations again before removing a command or a package.
An unreadable declaration keeps the affected installation.

[distro-selection]: ../decision/chromapm-adoption.md#distro-package-manager-preference-2026-11-17t163103-0500

#### Release verification

GitHub published the five alphas and skipped crates.io for each.
The [rollout record][five-published] covers the 18 archives and the offline install.
The active manager checked the public releases again and reproduced the committed lock.
The private evidence is in `~/.local/state/monochromatic-dev/shadow-milestone-20261215T104321Z/`.
See `verification/milestone.json` for each tag,
source revision,
digest and test count.

- Git distinguishes a managed ZFS snapshot from ordinary file cloning.
  The doctor retains the individual missing folders and gives recovery advice once.
  Keep the [sidecar checks][sidecar-check] and the [fixture directory rule][helper-setup].
- Chromapm requests gzip on [GitHub release lists][release-network].
  It limits both the compressed and decoded response to 32 MiB.
  An interrupted read can retry once within the existing deadline.
  A named update or install reuses a failed lookup when that failure already prevents writing the lock.
  A fresh command can try again.
- Cargo previews a verified retirement on a dry run.
  Use the [mount history procedure][cargo-mount-history] and [grouped pin diagnostics][pin-report].
- All three shadows reuse the resolved executable when checking launcher records.
  When the real `pnpm` is missing,
  keep the active launcher first and put the real program behind it on `PATH`.
  The message distinguishes the running program from a separate copy with the same version.

#### Git after the first reboot

On December 15 the [workstation boot][first-boot] passed all 23 probe steps.
The checkout device number changed from 150 to 66.
Its dataset GUID and the worktree parent's inode stayed the same.
The gate accepted the trusted record.
There were no live clones at startup.
The two new lowercase worktrees created after boot mounted through ZED and were removed after merge.
The scheduled Cargo service retired each matching mount observation after Git confirmed destruction.
After a separate session's later removal the original 67 mount entries and both comments matched byte for byte.
A fresh preview read every pin and kept all eight dated nightlies.

Git alpha.105 could register a clone the handler would never mount.
The [name check][bad-name] now happens before a fresh registration.
For managed clones use lowercase ASCII letters,
digits and interior hyphens.
The full dataset name must fit in 249 bytes to leave room for `@ready`.
A fresh unsupported path can use ordinary Git.
An existing binding or an occupied destination still needs inspection.
On a ready boot the results directory can be absent if a complete check finds no clone.
Use [the live journal check][hidden-journal] if the usual event query is empty.
After a lost mount event,
run ordinary `git status --short` in the original checkout.
The global `--no-optional-locks` flag can skip the retry.
The child-only setting `GIT_OPTIONAL_LOCKS=0` allowed it in the signed guest test.

The release check on `aabd615fee` passed all 14,047 selected native tests,
Clippy and all three TypeScript checks.
The run skipped 65 tests.
The first run had caught a stale expectation in the unmounted clone report.
The corrected test checks the observed state and both diagnostic commands.
Pi contributed the focused doctor change.
Sonnet reviewed the cumulative production change.
The [installed release record][deployed-git] covers the signed guest runs and exchange.
The [Cargo fixture repair][fixture-cleanup] is test code only.
No Cargo release was needed.

[first-boot]: ../runbook/zfs-checkout-migration-and-boot-setup.md#first-workstation-reboot-on-december-15
[hidden-journal]: ../runbook/zfs-checkout-migration-and-boot-setup.md#when-the-active-journal-is-hidden-by-the-zfs-mount
[bad-name]: ../troubleshooting/git-zfs-worktree-name-accepted-by-the-client-and-refused-at-mount.md
[fixture-cleanup]: ../troubleshooting/cargo-shadow-removal-tests-left-read-only-folders-after-a-nextest-archive-replay.md

#### Checks for the preceding five releases

On the release source `06e1a74edd`,
the [combined local check][batch-control] passed 14,029 native tests and Clippy.
Nextest skipped 65 tests.
The TypeScript run passed 392 suites in 168 files,
type checking and Oxlint.
The four latest package runs passed 1,526 chromapm tests,
1,645 Cargo tests,
224 pnpm tests and 354 search tests.
They skipped 8,
30,
1 and 1 respectively.
Cargo,
pnpm and search share byte-for-byte identical code for the shadow identity check.
Change them together.

Codex integrated the changes and checked the local builds,
guest,
workstation and GitHub results.
Pi supplied narrowly scoped drafts.
Sonnet reviewed the five releases separately.
The owner approved the [removal rules][retirement-decision].
This report cites no owner review of the implementation.

[batch-control]: ../../package/git-policy/cli/mise.toml
[sidecar-check]: ../troubleshooting/git-wrapper-fuzz-lock-and-test-only-features.md
[helper-setup]: ../troubleshooting/git-wrapper-helpers-on-the-wrong-test-filesystem.md
[release-network]: ../troubleshooting/opensnitch-1-8-auto-reject-blocks-toolchain-updates.md#chromapm-release-checks-at-2026-12-15t0323320000
[pin-report]: ../troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md#reading-both-holds-in-one-pass
[retirement-decision]: ../decision/managed-zfs-removal-after-merge-and-cargo-mount-retirement.md

[zed-operator]: ../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md
[snapshot-read]: ../troubleshooting/apparmor-git-cannot-read-the-commit-in-an-hourly-checkout-snapshot.md

#### The workstation switched to ZFS on 2026-12-13

The checkout is live at `/home/user/Monochromatic`.
Do not run the migration again.
The [cutover record][checkout-page] covers the original worktree trials,
space measurements and the rollback procedure.
The private record is at `~/.local/state/monochromatic-dev/zfs-cutover-20261213T205526Z/`.
Keep the original checkout in root custody and its separate home snapshot.
The owner authorized removal only of 48 verified nested copies on the new dataset.
The seven top-level peers and 29 registrations stayed.
All prior Git changes survived,
including one unresolved merge.
Leave these edits to their owners.

The [event daemon][zed-operator] and the boot gate are enabled.
The checkout mount is private and the live probe passed.
The live mounts and their unmounts returned matching receipts under [enforcing profiles][guest-policy].
The key helper is running.
The existing Cargo cleanup service is running again.
The Git service answered.
The [guest switch and rollback][kept-tree] remain the recovery reference.
For rollback [withdraw the verified drop-in first][cancel-stop] while the mount is active.

#### Installed Git release and automatic cleanup

The [root handler][deployed-git] matches the signed x86-64 GNU build of `0.6.1-alpha.106`,
and so did the Git clients until `0.6.1-alpha.107` replaced them on 2026-12-15
([what that release fixed](../troubleshooting/openzfs-snapshot-request-succeeds-and-still-lists-the-eagain-of-its-first-run.md)).
The executable is 35,437,928 bytes.
The preceding root handler is beside it at `.provider-before-0.6.1-alpha.106`.
ZED kept its process and enforcing profile.
The Cargo cleanup service runs the signed `0.1.5-alpha.54`.

After a merge the [automatic removal checks][automatic-removal] apply only to newly proven clones.
Require a matching creation record,
the exact managed lock,
the live dataset and all ordinary checks,
including ignored files and running processes.
An eligible removal can destroy the clone and its own snapshots.
An ignored directory goes with the worktree,
including a repository nested inside that directory.
Keep older or ambiguous clones for manual handling.

The alpha.104 service removed seven new eligible worktrees after merges.
All seven branch tips survived on GitHub.
The original 29 registrations remain.
Three of the seven clones had snapshots of their own.
Each Git completion receipt matched the exact live mount observation.
After the last scheduled retirement the mount history matched all 67 original rows and both comments byte for byte.
The following dry run read all pins across the 29 checkouts and kept all eight installed nightlies.
For pin checks Cargo uses the history it read at the start of the pass.
Check the following pass before treating a blocked pin as unresolved.
Missing or stale evidence,
a reused path or an offline filesystem must keep protection.

Use [background status](../../package/git-policy/cli/README.md#checking-status-in-the-background) for callers that poll.
Keep optional locks enabled in interactive shells.
The [startup measurements][startup-cost] and [earlier ZFS add trials][zfs-add-cost] predate this installed build.

[automatic-removal]:
  ../../package/git-policy/cli/README.md#what-a-worktree-snapshot-holds-and-when-the-wrapper-removes-one
[five-published]: ../runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha105-and-the-shadow-releases-at-2026-12-15t1113450000
[deployed-git]: ../runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha106-after-the-reboot
[startup-cost]: ../../package/git-policy/cli/doc/what-the-git-wrapper-and-launcher-spend-on-a-background-command-2026-12-14.md#the-zfs-release-at-2026-12-14t0214260000
[zfs-add-cost]: ../../package/git-policy/cli/doc/where-a-zfs-worktree-add-spends-its-time-2026-12-14.md#the-installed-release-at-2026-12-14t0217410000

#### Remaining build checks

The [GitHub run on the merged doctor changes][merge-ci] passed the quick and heavy Linux jobs.
The aggregate failed the full-tree lint step.
Codex counted 17,748 Markdown line break errors in 1,265 files.
The list and counts match the [earlier release-list run][example-check] exactly.
None was in the five CLI packages.
The log contained no Rust errors.
Keep unrelated Markdown repairs separate.
The [December 15 Linux checks][fixture-push] also passed with the same 17,748 errors in the aggregate.
Newer pushes superseded the merge and corrected test runs.

[fixture-push]: https://github.com/Aquaticats/Monochromatic/actions/runs/49542289738

[merge-ci]: https://github.com/Aquaticats/Monochromatic/actions/runs/49465885748
[example-check]: https://github.com/Aquaticats/Monochromatic/actions/runs/49458929214

The [Dylint build failure][dylint-blocker] still prevents the separate closure check on the pinned nightly.
At 04:51 UTC on December 15 crates.io still listed `dylint_linting` 6.6.0 as its latest release.
The ordinary invocation also reproduced the [missing toolchain environment][dylint-driver] in the driver build.
The separate library build reached the rejected macro.
Keep the exemption narrow and check the upstream release before retrying.

[dylint-driver]: ../troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md

#### Remaining workstation checks

- The owner chooses subsequent reboots.
  Follow [the boot checks](../runbook/zfs-checkout-migration-and-boot-setup.md#after-the-boot) each time.
  A mounted checkout hides the immutable directory underneath.
  The installed doctor listed 29 missing recorded folders at the last exchange.
  A completed removal can leave a valid root record.
  Keep the records and use fresh names.
  An absent folder alone cannot prove destruction.
- The `0.6.1-alpha.98` client refused two clean Git LFS images during removal.
  The change in `ae3f65f693` passed on the second clone with the very same index and mount.
  It keeps the refusal when the original index cannot separate the timestamps or a field differs.
  Check `git -C <worktree-path> status` before retrying an inconclusive removal.
  For an interrupted removal,
  wait for the child processes to finish and inspect the files with
  `git monochromatic-git-policy-cli cancel-worktree-removal -- <slot>` from the original checkout.
  Two force flags can end eligible processes.
- The [private mount check][private-loss] can miss confined holders.
  The service and client check independently.
  A report of unreadable namespaces requires attention even after a successful unmount.
- The [staging rules][staging-rules] keep an interrupted removal's claim if the cache device changed.
  In the guest the matching case cleared all four names including the temporary copy.
  The released `cancel-worktree-removal` restored both unmounted clones whose staging evidence had cleared.
  Removal then succeeded without force.
  On the changed device the mount returned but the cancellation reported an identity mismatch.
  The folder and its evidence stayed intact.
  The [guest controls][checkout-checks] verified the printed recovery command.
  The final sweep had no refusals and the guest and temporary service are gone.
  Keep older folders without a trusted claim in place.
  See [claim handling][staging-record],
  [namespace reading][namespace-read] and [request reversal][reverse-request].
- Keep the [checkout mount check first][owner-answers].
  After a device number change keep refusing older records without [trusted dataset evidence][trusted-dataset].
  The [reboot checks][device-refusal] and [guest restore][checkout-checks] describe the tested conditions.
  Retain the [startup checks](../troubleshooting/git-zfs-start-probe-timeout-reports-no-step.md)
  and the [private mount][private-loss] and [snapshot checks][snapshot-loss].
- The commit server handles [lost notifications][lost-retry] with a 30 second retry ceiling.
  The [pass measurements][pass-cost] informed the [sweep allowance][wrapper-checks].
  Allow one second in a minute starting with the first charge.
  A running pass finishes.
  After the allowance is spent a waiting clone without an answer can still get one.
  Other work stays marked for an eligible event after expiry.
  No timer wakes an idle machine for this.
- [Sanoid](../runbook/zfs-sanoid-coverage-and-the-space-guard.md#workstation-coverage-on-2026-12-13)
  covered both new datasets.
  The [Kopia policy][checkout-policy] still excludes this checkout.
  The [permanent snapshot reads][snapshot-read] concern the older home snapshots.
  No off-machine backup of current changes is confirmed.
  Use a representative history of snapshots and clone lifetimes before revising retention.

- The [live removal test][wrapper-checks] for issue 6648 is recorded under
  **Remove a merged worktree while the real service is removing it**.
  Keep the service race separate from a fresh request with no matching folder or registration.
  The cause of the original report remains unknown.

#### Check the installed shadows

- The [static archive decision][shadow-archives] covers both Linux architectures for chromapm and the three shadows.
  The Git wrapper still publishes GNU builds.
- Cargo includes the [grouped base reads][grouped-reader],
  [compiler cache check][compiler-cache] and
  [packed commit check](../troubleshooting/cargo-shadow-packed-delta-commit.md).
  It verifies [full commit IDs][explicit-id] locally when the native reader can prove the object is a commit.
  The median wrapper time in that fixture fell from 51.19 ms to 8.82 ms.
  The test used a stand-in for Cargo and measured no compilation.
  Keep the configured compiler and the [failed-check diagnostic][frozen-error].
  The [performance decision][judgment] allows an unused private directory after a killed install.
- The search shadow bounds each redirected stream at 8 MiB and keeps a terminal attached.
  Preserve the direct terminal when only one stream is redirected.
- The [OVH worker][compute] was retired.
  The provider reported no pools or nodes.
  [OpenSnitch denied kubectl at a new path][kubectl-allow].
  The exact allowance restored access to the free control plane.
  Kubernetes confirmed zero workers and zero persistent volume claims.
- For a fresh Btrfs fixture use a new folder under `/mnt/encrypted/temp/agent/cli-git-btrfs-fixtures`.
  The [filter test][filter-test] checks that smudge ran and the caller met its deadline.
  A filter that never started used to count as a pass.

[kubectl-allow]: ../troubleshooting/opensnitch-asks-again-for-kubectl-at-a-new-path.md
[filter-test]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md#the-btrfs-filter-deadline-control-at-2026-12-14t0116450000

[guest-policy]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md
[namespace-read]: ../troubleshooting/apparmor-refuses-the-mount-namespace-of-a-zfs-removal.md
[reverse-request]: ../troubleshooting/a-refused-zfs-removal-unmounts-the-worktree-on-a-later-event.md
[cancel-stop]: ../troubleshooting/why-stopping-zfs-worktree-reconciliation-was-canceled.md
[staging-record]: ../../package/git-policy/cli/doc/release-pass-findings-2026-11-27.md
[staging-rules]: ../decision/cli-git-zfs-staging-under-cache.md
[judgment]: ../decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md
[shadow-archives]: ../decision/static-musl-release-archives-of-the-four-shadow-tools.md
[explicit-id]:
  ../../package/cargo-shadow/cli/doc/an-explicit-commit-id-and-the-cost-of-verifying-it-2026-12-14.md
[grouped-reader]:
  ../../package/cargo-shadow/cli/doc/reading-a-group-of-base-lockfiles-during-cargo-install-and-update-2026-12-13.md
[compiler-cache]:
  ../../package/cargo-shadow/cli/doc/the-cost-of-asking-rustc-for-its-version-in-a-frozen-install-2026-12-13.md
[frozen-error]: ../troubleshooting/cargo-shadow-reports-a-configuration-failure-as-stale-lockfiles.md
[dylint-blocker]: ../troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md
[lost-retry]: ../decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md
[private-loss]: ../troubleshooting/git-zfs-removal-deletes-snapshots-while-a-private-copy-is-mounted.md
[snapshot-loss]: ../troubleshooting/git-zfs-removal-reports-snapshot-loss-before-any-delete.md
[trusted-dataset]: ../decision/cli-git-zfs-slot-identity-store-format.md
[device-refusal]: ../troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md
[pass-cost]: ../planning/cli-git-zfs-lost-last-event-triggers-design.md
[wrapper-checks]:
  ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md
[checkout-checks]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md
[owner-answers]: ../decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md
[checkout-policy]: ../troubleshooting/kopia-skips-the-checkout-and-an-explicit-snapshot-restores-no-files.md
[checkout-page]: ../runbook/zfs-checkout-migration-and-boot-setup.md
[kept-tree]: ../troubleshooting/git-zfs-migration-leaves-the-original-checkout-writable-while-unmounted.md
[split-result]: the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md
[compute]: ../decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md

### How the work is laid out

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

### Standing directions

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
  one whole container gate runs on `main` per batch of merges;
  a design branch merges as a proposal and stays one until accepted;
  Sonnet passes run only at a release,
  over everything merged since the last one
  (`doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md`).
- Authorization to dispatch an alpha still follows [the release timing rule](../../AGENTS.md#when-to-release).
  The [dispatch decision][judgment] permits alpha releases without a new request.
  Ask before other releases.
- This session covers the Git wrapper,
  `chromapm`,
  Cargo,
  pnpm and search.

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
