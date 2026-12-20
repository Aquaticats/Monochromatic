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
- **mvm's Google Cloud rounds are all on `main`**.
  Left:
  issue 7038 closes after the next real-ZFS guest run at Beam from `main` passes,
  and no Beam run is started only to close it.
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
- **The daily update checks only what it moved (issue 7117,
  at 2026-12-20T12:18:36-05:00)**:
  on `main` since 2026-12-20 12:14:01,
  as the decision record of 2026-12-19 has it in its section "The daily update checks only what it moved,
  and the design is to be built".
  The unit runs the source file,
  so the run of 2026-12-21 at 00:14 uses it.
  That first run is one full pass over every check,
  because no list of failed packages exists yet and the pass writes it;
  the run after it is the first that shows a normal night's length.
  Read both from the journal,
  tell the owner each length,
  comment on the issue,
  and close it after a normal night ran as designed.
  A clean night sends no notification,
  as before;
  a report on every night is not built
  (the decision record's section "Adopted without asking,
  open to the owner's veto:
  a clean night of the daily update stays silent" says where the code would change).
  Not decided:
  what a move of the TypeScript compiler or of a linter selects.
  That run is also the first whole run under the mended CPU cap,
  and the first under a heavy load without the Pants store's lock holder:
  walk the store and count `MDB_` lines before trusting its issues.
- **Rounds that harden the daily update and its neighbours (issues 7118 and 7119,
  at 2026-12-20T12:18:36-05:00)**:
  the round `daily-update-and-pants-goals-end-a-misuse-deterministically` built a guard test for Pants goal and target pairs,
  failed-step issues with exit status 1 after the other steps (the owner's answer of 10:39),
  a hold for an exactly patched package,
  and the file name in the parse line.
  Its second run checks the other packages whose message strings it changed,
  and has a note that the selected-checks rewrite is on `main` and shares its files:
  it merges `main` and carries its change onto that shape.
  When it ends:
  read,
  land with `core-exec`'s build,
  lint and unit tests,
  and comment on both issues;
  they close after a later night shows a failed step as an issue with a failing status.
  Issue 7119 may be the cached build of issue 7129;
  the round on that issue says whether it is.
- **The rest of the tsrs move (issue 6965,
  at 2026-12-20T12:18:36-05:00)**:
  the decision record of 2026-12-19 has the order in its section "The rest of the tsrs move starts,
  stable release first".
  On `main`:
  `tsrs` 7.1.0,
  both Oxlint plugin packages on its API,
  the `typescript` pin at 7.1.2,
  type-aware lint on `tsrs-lint` with `oxlint-tsgolint` gone,
  and the first piece of the last step (the workspace's last callers of TypeScript's own compiler run `tsrs`).
  The issue has a comment of 12:08 with what was checked on `main`.
  Two pieces are left.
  The IDE's language server (`tsrs-last-step-the-ide-starts-the-tsrs-language-server`) is written;
  its agent is on a second run to mend two tests of `//package/ide/app:test.bin` that are red on `main`
  (they read `BUILD` for text the generated file holds encoded),
  and it lands with `ide/app:test.bin` and `ide/app:lint.types`.
  The mutation-test container (`tsrs-last-step-the-mutation-test-container-checks-types-with-tsrs`) still runs.
  After both:
  one sweep of the manifests that still name `typescript`,
  then the closing comment.
- **A worktree add goes through while another command holds the index lock (issue 7120,
  at 2026-12-20T12:27:53-05:00)**:
  on `main` since 2026-12-20 12:11:45,
  released as the wrapper's `0.6.1-alpha.122`,
  installed for the account at 12:24 and for root at 12:25:00
  (the earlier root copy is kept beside it as `.provider-before-0.6.1-alpha.122`).
  One add and one removal through the new copies went through.
  The issue has a comment with what was shown.
  Left before it closes:
  one real add that overlaps a commit's hold of the index lock and goes through,
  read from the commit service's journal (`journalctl --user`,
  the lines that carry `lock_hold_ms=`) against the times of the adds since the install;
  the lock is never held on purpose to stage it.
  A removal that meets a held lock still refuses,
  as the decision leaves it.
  Met on the way:
  a removal started the moment an add returned cancelled itself once and named mounts in other namespaces as holders;
  a minute later the same removal went through,
  and what blocked the first is not established.
  The install task left the machine-global lock one release behind,
  so every `git` command warned until `chromapm update --global cargo:monochromatic-git-policy-cli` was run;
  the wrapper agent's second run has that as a note.
  This session's own launcher,
  `start-a-batch.py` in the state folder,
  holds a shared file lock so that no merge of this session lands between an add's record and its snapshot (issue 6974);
  weigh it against the repository's rule on locks now that the release is installed.
- **Two real-ZFS guest controls fail by their place in the order (issue 7130,
  at 2026-12-20T12:18:36-05:00)**:
  the round on issue 7120 found them in a whole guest run and named the cause
  (the recipe makes the checkout's mount private,
  the held-folder check wants it shared,
  and the first test that prepares the real handler makes it shared).
  The same agent mends it as its second run,
  on its branch,
  which lands a second time.
  It also reads whether one source-rule test is red on today's `main`.
  When it ends:
  read,
  land with the wrapper's document lint and placement tests,
  and close issue 7130 after a whole guest run from `main` is green;
  issue 7038 waits for the same run.
- **Merges land while the daily update runs (issue 7116,
  at 2026-12-20T12:18:36-05:00)**:
  the owner chose it at 10:39,
  and the decision record of 2026-12-19 has the option's text in its section of that name.
  The round's first run built it:
  the update reconciles with a merge that landed,
  by a three-way merge after every command,
  before its commit and on restore,
  with no lock,
  shown on a real throwaway repository;
  the wrapper no longer reads the update's run lock nor parks merges for it;
  reports and issues name the commits that landed during the run.
  Its second run carries that onto the selected-checks rewrite,
  which reached `main` first.
  When it ends:
  read how it joined the two,
  land with `core-exec`'s build,
  type check and unit tests and the wrapper's placement tests,
  release a wrapper alpha with it and install it for the account and root,
  and close issue 7116 after a merge has landed during a daily update.
  Until then,
  a merge the wrapper saved under the run lock is landed again with the landing tool once the update has ended,
  and its one ref under `refs/cli-git/kept/` is deleted.
- **New worktrees whose package links were not made (issue 7122,
  at 2026-12-20T11:10:29-05:00)**:
  from 10:16 to 10:42 on 2026-12-20 the wrapper's offline relink of a new worktree failed twelve times,
  because pnpm's metadata folder lacked three mirrors the lock names;
  one online install at 10:44 mended the cache.
  The owner allowed the wrapper one install with the network in that case
  (decision record of 2026-12-19,
  section "The wrapper may use the network once when a new worktree's offline relink lacks metadata").
  The round `wrapper-relink-fetches-once-when-offline-metadata-is-missing-issue-7122` builds it since 11:01,
  and the landing tool's part is in the round on the landing tool.
  Until both have landed:
  after a landing that changes `pnpm-lock.yaml`,
  run `pnpm install --offline --frozen-lockfile` in a fresh worktree and the same without `--offline` when it fails.
  Three wrapper rounds run at once (issues 7120,
  7116 and 7122):
  one alpha can carry all three.
- **Misuse is met in what we ship,
  by a program (at 2026-12-20T11:10:29-05:00)**:
  the decision record of 2026-12-19 has the owner's words in its section
  "What we ship is hardened against misuse deterministically,
  before and after",
  and the survey is `doc/planning/misuse-shapes-across-what-we-ship-and-what-to-harden.md`.
  Issue 7115 is closed:
  `mvm remove-template` removed real kept templates on this machine and on Google Cloud,
  and nothing but the kept firewall rule,
  router and NAT stood there afterwards.
  `mvm --memory` keeps its name by the owner's answer.
  The round `landing-tool-and-driver-commands-refuse-what-they-cannot-do-and-exit-non-zero` runs since 10:47:
  the landing tool exits non-zero when a specification did not land
  (adopted by this session,
  open to the owner's veto),
  holds its turn only for the merge so that the checks of several landings run side by side,
  and fetches missing metadata for its checks worktree;
  the driver's commands refuse an option they do not know.
  The launcher's `--cpu` becomes `--cpu-percent` in a round of the session "shared-search-bundle.zip";
  this session's launcher takes the option's name from the source that will run.
- **No old issue is started for now (at 2026-12-20T11:10:29-05:00)**:
  asked "Can we parallelize better?",
  this session measured that every round on the day's work ran,
  that the day's 48 finished runs met no rate-limit refusal,
  and that 246 issues marked ready for an agent were idle;
  the owner chose to start none of them
  (decision record of 2026-12-19,
  section "No old issue is started for now").
  The starter that launches queued briefs runs as the user unit named in `the-starter-unit-now.txt` of the state folder,
  for twelve hours from 09:18.
- **Two defects a real run met on 2026-12-20,
  each with its round (at 2026-12-20T11:15:13-05:00)**:
  a commit message of this session quoted the owner's sentence on issue 7120,
  which begins with a closing word,
  and GitHub closed that issue when the commit reached `main`;
  it is reopened,
  the commit carries a correcting comment,
  and the round `wrapper-refuses-a-commit-message-whose-closing-word-would-close-an-issue-7124` makes the wrapper refuse such a message (issue 7124).
  Until it is released,
  quote no sentence in a commit message in which such a word stands before an issue's number.
  Issue 7125,
  a plugin unit test that made folders in the watched workspace,
  is fixed on `main` and closed.
  When the round on issue 7124 ends:
  read and land;
  the issue closes after a released wrapper refused such a message.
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
- **Two tests of the driver package that failed once in a whole run (issue 7126,
  at 2026-12-20T11:17:24-05:00)**:
  the session "shared-search-bundle.zip" met them in its round on the launcher's CPU option;
  the round on the landing tool and the driver's commands,
  which runs in that package,
  got both as a note,
  with the report that an agent's own offline install inside its run still failed for missing metadata after the account's cache was whole.
  Read what that round found of both when it ends.
- **mvm makes the router and Cloud NAT a region lacks,
  and keeps them (issue 7128,
  at 2026-12-20T11:40:26-05:00)**:
  the decision record of 2026-12-19 has the owner's choice in its section of that name,
  with what was measured:
  one pair stands in one region,
  the project lists 43 regions,
  its quota is 10 routers,
  and an idle NAT held no address.
  A first Google Cloud run now tries the cheapest priced zone first (on `main` since 11:36:13),
  so a default run picks a region without a NAT and fails until this is built:
  set `MVM_GCLOUD_ZONES` to the region that has the pair until then.
  The mvm round builds it as its second run,
  `mvm-remove-template-removes-a-real-kept-template-issue-7115`,
  sent back at 11:38.
  When it ends:
  read,
  list Google Cloud,
  land with both `mvm` packages' checks,
  and close the issue after a default run from `main` exits 0 in a region that had no NAT.
- **A landing leaves its checks worktree standing (at 2026-12-20T12:18:36-05:00)**:
  three landings of 2026-12-20 printed that the checks worktree could not be removed,
  `EBUSY` on `rmdir`,
  and landed all the same;
  a plain `git worktree remove` of that folder a minute later exited 0 each time.
  The round on the landing tool has it as a note,
  and a second note on the send-back command,
  which cannot find a branch named for its change once the run's worktree is gone
  (make the worktree again with `git worktree add .claude/worktrees/pi-<run name> <branch>` before sending back).
  Until that round has landed,
  list `landing-checks-` worktrees after a landing and remove what stands through the wrapper.
- **A build answered from Pants' cache writes no built files (issue 7129,
  at 2026-12-20T12:18:36-05:00)**:
  `pants --no-pantsd export-codegen //package/<path>:build` exits 0,
  prints another run's output and writes nothing when any checkout already built the same sources;
  the issue holds the real run and the control.
  The round `pants-build-a-build-always-leaves-its-built-files-in-the-checkout-issue-7129` mends the generator.
  Until it lands:
  pass `--no-local-cache` to a build whose files a test,
  type check or program is about to read,
  and build the main checkout that way after a landing whose built programs people run.
  The landing tool's checks build in a clone that carries the main checkout's built files,
  so a check that reads built files can be red or green on older ones.
  The tool hands its environment to its checks,
  so start every landing with `PANTS_LOCAL_CACHE=false` in its environment until the round has landed.
  The first run of the daily update's selected checks writes its list of failed packages from one full pass:
  read in the journal whether that pass's builds really ran before trusting the list.
  When the round ends:
  read its measured cost and choice,
  land with the generator's checks,
  and rebuild what the main checkout runs.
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
  the toolchain lock names `0.6.1-alpha.122`,
  installed for the account and for root;
  it carries the change of issue 7120.
  Three more rounds change the package on 2026-12-20 (issues 7116,
  7122 and 7124),
  and one mends two guest controls (issue 7130);
  the next alpha carries what has landed of them,
  released and installed for both without a gate by the owner's word on alpha gates.
  Install with `pants --no-pantsd run //package/git-policy/cli:native.install -- <version>`,
  then move the machine-global lock's row too,
  then replace root's copy by step 2 alone of the runbook's section "The release that unmounts at the slot",
  and remove one throwaway worktree through it before trusting removals.
  Branch `chore/november-fixes-tried-together` holds 21 commits that are not on `main`:
  merges that tried November's fix branches beside each other,
  and fixes of November for old issues (the web demos' stylesheets,
  raw console logging in two packages).
  It stays as it is,
  because the owner starts no old issue for now.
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
