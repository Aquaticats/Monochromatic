# cli-git implementation handover

## Scope of the work: the Git wrapper, and the driver, mpm and Cargo it is worked on with

The owner has said more than once that this session focuses on the Git wrapper
(`package/git-policy/cli`) and what it directly depends on to be fast and correct:
the btrfs volume it runs on,
LFS through the wrapper,
its release and install.
On 2026-11-13 the owner made the session responsible for the driver
(`package/pi-shared/subagent-driver`),
the wrapper,
mpm and Cargo,
and said that an issue found there is fixed by the session or by a run it starts,
not parked as a filed issue or as a question
(`doc/decision/cli-git-wrapper-owner-answers-2026-11-05-to-2026-11-14.md`).
What stays the owner's is what the rules reserve whatever the package:
anything sent outside this repository,
anything destructive,
and a choice no measurement settles.
Within the wrapper,
jams come first:
the owner wrote on 2026-11-10,
"Prioritize fixing the jams and release jam fixes asap.",
and a release carrying a jam fix goes out on its own as soon as its gate passes.

On 2026-12-18 the owner held every issue filed before 2026-12-18T22:51:20-05:00
until Mise is gone from the repository,
this workstation and the Mac;
on 2026-12-19 at about 16:16 the owner added that open work outside the held issues is handled first
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
sections "When the held old issues may start" and "Other open work goes before the held issues";
`doc/planning/the-end-of-mise.md`,
"When the old issues may start").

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

### The coordinating session's open work (2026-12-19T19:13:07-05:00)

This section supersedes the open-work sections written at 15:58:27,
16:35:52,
18:24:28 and 18:48:58.
The state folder is `~/temp/agent/small-code-repairs-2026-12-15`.
There is no agent count,
and where work runs follows `AGENTS.md` rule `LXO`:
the starter unit `start-each-waiting-brief-without-a-count-20261219-1925.service` starts queued briefs as soon as they are queued.
The driver's commands run without Mise as section "Running the driver's commands without Mise" says.

#### The old-issue hold has ended

The hold the owner set on 2026-12-18 over every issue filed before 2026-12-18T22:51:20-05:00
ended with the reboot of 2026-12-19T20:51:57-05:00,
as the owner directed ("Reboot before starting all the held issues.");
issue 7038 started first at 21:36,
and issues 7025 and 1109 followed.
Every issue in "Issues filed before 2026-12-18T22:51:20-05:00" is open to work.

#### Open work and what clears it

- **After the reboot of 2026-12-19 20:51:57**:
  the after-reboot page's checks are done but for the ones it still lists
  ([what to check after the owner's next reboot](what-to-check-after-the-owners-next-reboot.md));
  the starter `start-each-waiting-brief-after-the-reboot-20261219-2055` and the agent watch run again.
- **A merge saved under the daily update's run lock does not land by itself (issue 7116,
  at 2026-12-20T09:33:09-05:00)**:
  the wrapper saves such a merge on a ref under `refs/cli-git/kept/`,
  and once a plain commit moves `main` it never lands,
  because the wrapper does not make a signed saved merge again and this repository signs.
  Until that is mended,
  land the branch again with the landing tool after the update has ended and delete that one ref.
  Round 7 of mvm met it on 2026-12-20;
  its ref is deleted.
- **mvm's Google Cloud rounds are all on `main`**:
  round 7 landed at 09:26:15 and the fixes of round 6's live run at 09:29:51 on 2026-12-20,
  each with its build,
  type check and unit tests green.
  Left:
  issue 7038 closes after the next ZFS run at Beam from `main`,
  and issue 7115 asks for the `mvm` command that removes a kept template.
- **Issue 1109** (Windows guest-agent check after the VirtIO switch) is fixed on branch
  `fix/mvm-windows-guest-agent-check-after-virtio-switch-issue-1109` and not landed:
  the owner's "Ignore Win and mac until I say so."
  covers mvm's Windows guests
  (decision record of 2026-11-29),
  and the round was started without checking it.
  The issue carries a comment and stays open until the owner lifts the word.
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
- **Pants' store after the damage of 2026-12-20**
  ([the record](../troubleshooting/pants-2-33-opens-its-lmdb-store-twice-in-a-process-and-concurrent-runs-corrupt-a-shard.md)):
  the repository runs Pants 2.34.0,
  and the unit that held shared locks was stopped at 09:31:12 on 2026-12-20,
  with the store walked whole right after.
  What is shown is the mechanism,
  one open of a lock file for a run;
  a heavy load without that unit is not.
  The daily update of 2026-12-21 00:49 is the first:
  before trusting an issue it files,
  walk the store with the record's walker and count the `MDB_` lines in its journal.
  If damage returns,
  the record keeps the unit's script.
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
- **A daily update takes too long;
  the owner expects about a minute (at 2026-12-20T10:49:50-05:00)**:
  the decision record of 2026-12-19 has the owner's words and answer in its section
  "A daily update finishes within a minute",
  and issue 7117 has the measurements.
  The run of 2026-12-20 08:40:19 took 43 min 46 s:
  32 min 19 s for the pass before the update under a CPU cap of two threads,
  2 min 25 s for its three update groups,
  and 8 min 23 s for the second pass once the cap was lifted,
  in which every check ran again,
  because each check's cache key holds both root locks and the run had just moved one.
  The cap is mended and installed (`CPUQuota=2800%` since 09:41:34).
  The proposal is on `main` as `doc/planning/a-daily-update-that-finishes-within-a-minute.md`,
  and its questions do not go to the owner as it has them:
  a gate read by a Claude Sonnet subagent found that its recommended option moves the checks out of the run,
  which the owner's chosen option keeps in it,
  that no measured path reaches a minute,
  that several figures differ from the journal,
  and that options are missing.
  The read is `gate-read-of-the-daily-update-proposal-2026-12-20.md` in the state folder,
  which scratch keeps for a day.
  The proposal's author was sent back at 10:35 as run 2 of `proposal-for-a-daily-update-that-finishes-within-a-minute`,
  to correct the page and to put the read into `doc/planning/`.
  When it ends:
  read,
  land,
  and put the questions that stay to the owner in the question tool;
  nothing of it is built before the owner's yes.
  The daily update of 2026-12-21 at 00:14 is the first whole run under the mended cap,
  and the first under a heavy load without the Pants store's lock holder:
  walk the store and count `MDB_` lines before trusting its issues.
- **The rest of the tsrs move (issue 6965,
  at 2026-12-20T10:49:50-05:00)**:
  the decision record of 2026-12-19 has the order in its section "The rest of the tsrs move starts,
  stable release first".
  Step one is on `main` since 10:04:22 on 2026-12-20:
  the repository runs `tsrs` 7.1.0.
  Step two moves both Oxlint plugin packages onto the tsrs API and the `typescript` pin to 7.1.2;
  it is on `main` since 10:47:36,
  landed with the builds and type checks of both packages,
  and both packages' unit tests then passed on `main` (2 of two runs at exit 0,
  run with `--no-watch-filesystem`).
  Next:
  brief step three,
  type-aware lint from `oxlint-tsgolint` to `tsrs-lint`;
  then the watch task,
  the IDE path and the mutation-test container.
  The first plugin package's unit tests write folders into its fixture tree,
  and a Pants that watches the workspace starts them again:
  run them with `--no-watch-filesystem` until that is mended.
- **A worktree add goes through while another command holds the index lock (issue 7120,
  at 2026-12-20T10:49:50-05:00)**:
  the decision record of 2026-12-19 has the owner's words in its section of that name.
  The refusal is made in `preflight_the_add` of the wrapper's ZFS add,
  which ends the add with a failure for every source refusal but an unfinished merge.
  The round `wrapper-worktree-add-goes-through-while-another-command-holds-the-index-lock-issue-7120` runs since 10:32.
  It first answers,
  with a run,
  what the route does when a command takes `index.lock` just after the preflight;
  then it serves such a source with no lock and no wait where that is sound,
  else with the wait the package already has,
  and the ladder's own checkout is the floor.
  When it ends:
  read,
  land with `Refs #7120`,
  release an alpha and install it for the account and for root,
  watch one add during a landing commit,
  then close the issue.
  The three-second retry loop the issue names is in no launcher of this session;
  the session "shared-search-bundle.zip" was asked where it lives.
  This session's own launcher,
  `start-a-batch.py` in the state folder,
  holds a shared file lock so that no merge of this session lands between an add's record and its snapshot (issue 6974);
  weigh it against the repository's rule on locks once the fix is released.
- **Merges land while the daily update runs (issue 7116,
  at 2026-12-20T10:49:50-05:00)**:
  the owner chose it through the question tool at 10:39,
  and the decision record of 2026-12-19 has the option's text in its section of that name.
  The round `merges-land-while-the-daily-update-runs-issue-7116` runs since 10:45.
  It proves first that the update can guard its own writes,
  builds that guard in `package/monorepo-task/core-exec`,
  and only then takes the parking of merges under the update's run lock out of the wrapper.
  When it ends:
  read its proof first.
  A guard that cannot be made sound goes back to the owner,
  as the option's text says;
  otherwise land,
  release a wrapper alpha with it,
  and close issue 7116 after a merge has landed during a daily update.
  A merge saved for another cause is not decided by the answer.
- **Misuse is met in what we ship,
  by a program (at 2026-12-20T10:49:50-05:00)**:
  the decision record of 2026-12-19 has the owner's words in its section
  "What we ship is hardened against misuse deterministically,
  before and after".
  No rule for agents answers a misuse.
  The survey is on `main` as `doc/planning/misuse-shapes-across-what-we-ship-and-what-to-harden.md`.
  The round `daily-update-and-pants-goals-end-a-misuse-deterministically` runs since 10:05
  (a test that fails when a text pairs a Pants goal with a target that does not take it;
  a failed step of the daily update opens an issue,
  and since the owner's answer of 10:39 the run then exits 1;
  a patch keyed to an exact version holds its package;
  issues 7118 and 7119).
  `mvm remove-template` is on `main` since 10:34:11 (issue 7115):
  its landing ran no check (the next item says why),
  and the six checks of both `mvm` packages then passed on `main` by hand,
  the new suites among them.
  Issue 7115 closes after one real removal of a kept template with it.
  `mvm --memory` keeps its name,
  by the owner's answer of 10:39,
  so nothing is built there.
  The round `landing-tool-and-driver-commands-refuse-what-they-cannot-do-and-exit-non-zero` runs since 10:47:
  the landing tool's `--line` exits non-zero when a specification did not land,
  which this session adopted without asking and recorded as open to the owner's veto;
  the driver's commands refuse an option they do not know;
  a note whose rename failed leaves nothing behind;
  and a landing whose checks worktree could not be relinked fetches what is missing and runs its checks.
  The launcher's `--cpu` becomes `--cpu-percent` in a round of the session "shared-search-bundle.zip";
  this session's launcher takes the option's name from the source that will run.
- **New worktrees whose package links were not made (issue 7122,
  at 2026-12-20T10:49:50-05:00)**:
  from 10:16 to 10:42 on 2026-12-20 the wrapper's offline relink of a new worktree failed twelve times,
  nine of them with pnpm's `ERR_PNPM_NO_OFFLINE_META`,
  because pnpm's metadata folder held thirteen of the sixteen `@napi-rs/tar` mirrors the lock names.
  One landing merged its branch and ran no check for it.
  One online `pnpm install --frozen-lockfile` in a fresh worktree at 10:44 fetched the three,
  and the same offline command then passed.
  What wrote the partial set at 10:10 is not established.
  Left:
  the worktrees whose relink failed still hold the main checkout's copied links
  (their names are in the records under `.git/monochromatic-git-policy-cli/work/failed`),
  and after any landing that changes `pnpm-lock.yaml`,
  run the offline command in a fresh worktree and the online one when it fails,
  until the round on the landing tool has landed.
  The starter that launches queued briefs runs as the user unit named in `the-starter-unit-now.txt` of the state folder,
  for twelve hours from 09:18.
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
  `0.3.0-alpha.11` is released,
  locked (`708e1bda43e`) and installed:
  only the chromapm cache folders are read or written,
  the checkout's old `.cache/toolchain-*` entries are deleted,
  and issue 7025 is closed.
  `0.3.0-alpha.10` is released,
  locked (`abd5c5c5476`) and installed:
  a `sudo` launch installs distribution packages
  (the released binary passed in a throwaway CachyOS container),
  and the checkout's `node`,
  `npm` and `npx` links are gone.
  The daily update's global install at 01:29:56 removes the global links of distribution tools;
  the units that named them now name the programs.
  Branch `fix/chromapm-keeps-a-link-a-systemd-unit-names` holds a withdrawn,
  unchecked commit (`60dad7fe0f3`,
  made with `--no-verify`,
  which rule `CLG` forbids),
  never to be merged.
  Its worktree is removed after `0.6.1-alpha.120` (see "The Git wrapper").
- **The Git wrapper:**
  `0.6.1-alpha.120` is released and installed for the account and root (22:06:04,
  no gate,
  by the owner's word on alpha gates).
  With it the worktrees made before the reboot came out:
  73 checks worktrees landings left,
  `pi-chromapm-keeps-a-link-a-systemd-unit-names`,
  `ban-intel-mac-lock`,
  `pi-the-last-patterns-that-need-none-are-gone`
  (its draft was the body of ieviev/resharp#5;
  copies under `~/temp/agent/landing-checks-leftovers-removal-2026-12-19/keep`),
  and nine more whose content `main` holds;
  11 worktrees and 11 clones stand at 22:16,
  the pool at 45%.
  Left:
  `pi-tests-keep-their-throwaway-repositories-to-themselves` goes with `0.6.1-alpha.121`,
  which carries the indexless removal and was started at 22:56:51 as unit `release-wrapper-alpha-121`;
  `november-fixes-tried-together` waits for the round that settles five branches of 2026-12-15 to 17 that never reached `main`;
  one clone of 2026-12-17 stands unmounted with no worktree,
  left by `ban-intel-mac-lock`'s removal for the commit service to destroy,
  so read `zfs list` for it on the next pass.
  Issue 7055 is closed:
  the ZFS landing `f0f3c934599` met its case and raised nothing.
  Close issue 7054 after reading a merge that landed while the daily update held its run lock (the update runs at 01:29).
  Close issue 7038 (ZFS on Beam,
  landed `f0f3c934599`) after the next real-ZFS guest run at Beam from `main` passes;
  no Beam run is started only to close it.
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
- **Two worktrees with stale locks:**
  chromapm's install of 19:08 named `.claude/worktrees/ban-intel-mac-lock` and `.claude/worktrees/pi-the-last-patterns-that-need-none-are-gone` as worktrees whose lock is behind,
  which keeps two old Rust nightlies installed.
  Read at 19:28:
  `ban-intel-mac-lock` is a ZFS clone on a detached commit already in `main` (2026-12-17),
  still registered by the wrapper,
  where Git sees 40,699 changed files,
  which looks like a clone whose index is gone;
  `pi-the-last-patterns-that-need-none-are-gone` is a mounted ZFS dataset with no `.git`,
  left by an unfinished removal,
  whose branch is merged,
  holding a few ignored files including `resharp-merged-issue.local.md`,
  whose content is not known to live elsewhere.
  Neither is removed by hand:
  remove both through the wrapper after its next release,
  which carries `ca707552658` (a worktree whose index is gone can be removed),
  after reading that file.
- **Unchanged from earlier:**
  branch `fix/a-value-under-the-empty-key-can-be-read-and-deleted` stands unmerged on `origin`;
  `@monochromatic-dev/type-guard-core` is not on npm;
  the unit `github-refusal-watch-20261218`
  (see [what to check after the owner's next reboot](what-to-check-after-the-owners-next-reboot.md)).

#### Running the driver's commands without Mise

Step 12 deletes the `mise.toml` files that define the driver's Mise tasks,
so from 15:12 on 2026-12-19 the coordinating session runs them directly:
`PATH` is the launcher's declared entries
(`package/environment/launcher/repository-declaration.json` without the old `toolchain-bin`)
plus the 53 folders of `.cache/package-bin-dirs.json`,
the system folders and `~/.local/bin` (where `beam` lives),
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

### Issues filed before 2026-12-18T22:51:20-05:00

The owner held every issue filed before 2026-12-18T22:51:20-05:00,
first until Mise was gone,
as `doc/planning/the-end-of-mise.md` says in "When the old issues may start",
and then until the reboot of 2026-12-19T20:51:57-05:00;
all of them are open to work since that reboot.
Each line below names its issue and any owner's words recorded for it.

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
- 6383 Review and merge the Git wrapper's guard against discarding work (held).
  Owner chose "Only warn" for a file overwritten outside the worktree;
  branch `fix/a-discard-that-writes-outside-the-worktree-is-seen` is merged,
  and three states remain missing
  (`package/git-policy/cli/doc/what-the-branches-held-for-the-zfs-switch-still-hold.md`);
  open to work since the hold ended.
- 6426 git-policy-cli:
  held branches for a push of an unchecked-out branch,
  the relink wake,
  the landing,
  the retiring service and the stopped push,
  with their review state.
  A package repair's clone can still delete another command's file that stands at the destination
  (`package/git-policy/cli/doc/what-the-branches-held-for-the-zfs-switch-still-hold.md`);
  open to work since the hold ended.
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
- 7010 git-policy-cli:
  the package links of a new worktree lead nowhere for minutes,
  because the repair waits for a service that is not there.
  Fix carried by `0.6.1-alpha.118`;
  open to work since the hold ended.
- 7019 git-policy-cli:
  a push that could not ask Git says the branch names no commit,
  and hides the reason.
  Fix carried by `0.6.1-alpha.118`;
  open to work since the hold ended.
- 7022 ssg-aquati.cat:
  a commit that only moves line breaks marks posts as updated
  and reorders the front page.
  Fix landed 2026-12-19 and stays:
  owner chose "Keep both (Recommended)";
  open to work since the hold ended.
- 7025 chromapm:
  the folders .cache/toolchain-* take its name,
  and nothing is left of the old one.
  Owner:
  "We should eliminate .cache/toolchain-* .
  Because it should be called chromapm."
  Step one landed 2026-12-17;
  step two is committed on branch `fix/chromapm-toolchain-folders-keep-their-own-names-issue-7025` on 2026-12-19 and removes the links and the code that knew the old names;
  open until that branch lands and a chromapm release carries it;
  open to work since the hold ended.
- 7030 chromapm:
  three prune tests count the unreadable processes of the whole machine.
  Fix landed 2026-12-19 and stays:
  owner chose "Keep both (Recommended)";
  open to work since the hold ended.
- 7034 git-policy-cli:
  mono/dependent-version-bump never settles on a merge of main that brings a new package.
  Fix carried by `0.6.1-alpha.118`;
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

[deployed-git]: ../runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha106-after-the-reboot
[judgment]: ../decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md
[split-result]: the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md
[compute]: ../decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md
