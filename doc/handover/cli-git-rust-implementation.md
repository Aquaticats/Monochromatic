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

### The coordinating session's open work (2026-12-19T18:48:58-05:00)

This section supersedes the open-work sections written at 15:58:27,
16:35:52 and 18:24:28.
The state folder is `~/temp/agent/small-code-repairs-2026-12-15`;
its `level.txt` is ignored, since there is no agent count and where work runs follows `AGENTS.md` rule `LXO`,
and the starter unit `start-each-waiting-brief-from-the-repository-command-20261219-1050.service` starts queued briefs as soon as they are queued.
The driver's commands run without Mise as section "Running the driver's commands without Mise" says.

#### The old-issue hold

Mise is gone from the repository,
this workstation and the Mac:
step 13's clean checkout built with `//:prepareAndBuild` and landed at 18:03 (`fix(*): a clean checkout builds and runs without Mise`),
and the checkout's ignored Mise leftovers (`.config/mise`,
`.mise`,
`mise.local.toml`) were removed at 17:58 with copies in `~/.local/share/monochromatic-dev/mise-removal-2026-12-19/checkout-leftovers`.
The owner's word of 16:16 keeps the hold until the other open work below is handled
(`doc/planning/the-end-of-mise.md`,
"When the old issues may start");
task 1126 then starts the held issues.

#### Open work and what clears it

- **file-enforcer's PATH files in every checkout:**
  the fix landed as `476e98eb1c6`,
  so a landing's `//:check:files` is red only until the installed file-enforcer carries it.
  `release-file-enforcer-shell-path-every-checkout.py` in the state folder releases core and command line,
  locks and installs the command line,
  restarts `file-enforcer-watch.service` and runs `//:check.files`;
  commit the lock change it leaves.
- **chromapm takes Node from the distribution:**
  the code landed at 18:06 without its plan and lock change,
  because the installed `0.3.0-alpha.8` refuses `options.systemPackage`;
  the change is kept as `keep/chromapm-node-plan-change/plan-and-lock.patch` in the state folder.
  The guard that keeps a managed copy a running process uses landed as `3a1a9fbfc68`.
  After the file-enforcer release (both write `chromapm.lock.json`),
  release `monochromatic-chromapm` `0.3.0-alpha.9`,
  lock the `chromapm` row,
  install,
  apply the plan hunk,
  run `chromapm install --lockfile-only`,
  install,
  check `.cache/chromapm-bin/node` names `/usr/bin/node` (nodejs 26.15.1),
  and try a real `sudo chromapm install` with `nodejs` absent in a container.
- **The virtual model spends the allowance that expires first:**
  the owner's answers of about 18:45 are in the 2026-12-19 decision record,
  section "The virtual model spends the allowance that expires first".
  The running agent `writer-uses-neuralwatt-free-daily-energy-first` carries them,
  widened through its `inbox/` at 18:44.
  If it reports that code outside the virtual model must change,
  that report goes to the owner.
  Land its branch,
  then check that Synthetic takes requests while its credits sit full.
- **The muse-ember-1.1 trial:**
  both pairs and the Vercel copies have ended;
  the repeat runs `repeat-2-writer-google-cloud-in-place-of-beam-studied` and `repeat-2-vercel-ember-google-cloud-in-place-of-beam-studied` measure run-to-run spread.
  A background wait in the session runs `ember-vs-deepseek-per-run-costs.py` (state folder) when both end;
  then send the owner a notification with the per-run costs (the owner asked for one),
  write `doc/planning/muse-ember-1-1-as-writer-trial.md`,
  and judge the clone-destruction branches' quality beside cost and time.
  Each Ember run that called the advisor tool carries that call's cost in Pi's run total,
  on the model the advisor picked (`openai/gpt-6-astra` or Neuralwatt's `mimo-v2.6-pro`);
  the script reports it apart.
- **mvm's Google Cloud backend and its local,
  Beam,
  Google provider:**
  the design page landed;
  the owner answered its questions (decision record,
  "The design's questions,
  answered at about 18:40").
  Round 1,
  `mvm-google-cloud-round-1-setup-and-probe`,
  runs:
  it creates the IAP firewall rule,
  one Cloud Router and Cloud NAT and one probe machine,
  and deletes the machine.
  Read its report before round 2.
- **Pi:**
  the stale-context crash fix landed as `ffbae38d814` and Pi loads it from the checkout;
  the owner was notified at about 18:47.
  Its install task fails inside the Pants sandbox;
  agent `refresh-before-load-install-task-reads-the-workspace` is queued.
  Vercel Token Pass is installed (seven models);
  the owner adds its key with `/login vercel-token-pass`.
- **The filings:**
  `ivpn/desktop-app#719` with pull request `#720`,
  and `evilsocket/opensnitch#1727` with pull request `#1728`,
  are all ready for review and named in their troubleshooting records.
  A maintainer's reply is the owner's to answer.
- **Wrapper `0.6.1-alpha.118`:**
  its gate after release passed at Beam at 18:15:47 and left no machine.
  Close issues 7054 and 7055 after reading a merge on `main` that exercised each fixed path.
  The next wrapper release carries `ca707552658` (a worktree whose index is gone can be removed);
  after it,
  remove the worktree `pi-tests-keep-their-throwaway-repositories-to-themselves`.
- **Landings in flight:**
  `fix/landing-find-selects-the-branch-named-exactly` and `fix/clone-destruction-plans-of-2026-12-17-prove-their-clone` are being landed.
  `fix/music-player-he-aac-desktop-test-passes` ended with no source change
  (the test failed only where the host's AppArmor rule denied FFmpeg's read of the fixture);
  read its branch's two commits before landing or closing it.
- **Other queued or running fixes:**
  `cargo-shadow-tests-left-out-under-pants-run` (175 tests skipped for lack of `XDG_RUNTIME_DIR`),
  `fuzz-targets-keep-their-pants-timeout` (building its container at 18:47),
  `wg-quicker-exempt-unit-target-runs-its-rust-tests`,
  and the home-path sweep of `doc/troubleshooting` (a to n).
- **Unchanged from earlier:**
  branch `fix/a-value-under-the-empty-key-can-be-read-and-deleted` stands unmerged on `origin`;
  `@monochromatic-dev/type-guard-core` is not on npm;
  the two owed clone destructions of 2026-12-17 wait for the clone-destruction fix to land and be released;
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

### Held issues filed before 2026-12-18T22:51:20-05:00

The owner holds every issue filed before 2026-12-18T22:51:20-05:00 until Mise is gone
from the repository,
this workstation and the Mac:
"Sorry,
changed my mind - the old issues must not be started before mise is completely removed."
and "Hold all old issues (Recommended)"
(`doc/planning/the-end-of-mise.md`,
"When the old issues may start").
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
  held by the old-issue hold;
  branch `fix/unit-tests-run-against-what-was-just-built` stays unmerged.
- 1762 Unit tests bound wall-clock elapsed time that the parallel test:unit runner can stretch past.
  Held:
  "Hold all old issues (Recommended)";
  "the old issues must not be started before mise is completely removed".
- 6358 Hold a wrapped Git commit to the larger of five seconds and twice real Git's time.
  The owner's question of 2026-12-07 still waits in the owner list;
  held by the old-issue hold.
- 6383 Review and merge the Git wrapper's guard against discarding work (held).
  Owner chose "Only warn" for a file overwritten outside the worktree;
  branch `fix/a-discard-that-writes-outside-the-worktree-is-seen` is merged,
  and three states remain missing
  (`package/git-policy/cli/doc/what-the-branches-held-for-the-zfs-switch-still-hold.md`);
  held by the old-issue hold.
- 6426 git-policy-cli:
  held branches for a push of an unchecked-out branch,
  the relink wake,
  the landing,
  the retiring service and the stopped push,
  with their review state.
  A package repair's clone can still delete another command's file that stands at the destination
  (`package/git-policy/cli/doc/what-the-branches-held-for-the-zfs-switch-still-hold.md`);
  held by the old-issue hold.
- 6996 git-policy-cli:
  every command tries to remove a held worktree and prints a line
  for each leftover staging record.
  Fix on `main` since 2026-12-16;
  held by the old-issue hold.
- 7004 git-policy-cli:
  an add waits five minutes to settle a clone another mount namespace holds,
  then goes the way that was open at once.
  Fix on `main` since 2026-12-16;
  held by the old-issue hold.
- 7010 git-policy-cli:
  the package links of a new worktree lead nowhere for minutes,
  because the repair waits for a service that is not there.
  Fix carried by `0.6.1-alpha.118`;
  held by the old-issue hold.
- 7019 git-policy-cli:
  a push that could not ask Git says the branch names no commit,
  and hides the reason.
  Fix carried by `0.6.1-alpha.118`;
  held by the old-issue hold.
- 7022 ssg-aquati.cat:
  a commit that only moves line breaks marks posts as updated
  and reorders the front page.
  Fix landed 2026-12-19 and stays:
  owner chose "Keep both (Recommended)";
  held by the old-issue hold.
- 7025 chromapm:
  the folders .cache/toolchain-* take its name,
  and nothing is left of the old one.
  Owner:
  "We should eliminate .cache/toolchain-* .
  Because it should be called chromapm."
  Step one landed 2026-12-17;
  step two waits until nothing uses the old names
  (`doc/runbook/chromapm-cache-folder-names-between-the-steps.md`);
  held by the old-issue hold.
- 7030 chromapm:
  three prune tests count the unreadable processes of the whole machine.
  Fix landed 2026-12-19 and stays:
  owner chose "Keep both (Recommended)";
  held by the old-issue hold.
- 7034 git-policy-cli:
  mono/dependent-version-bump never settles on a merge of main that brings a new package.
  Fix carried by `0.6.1-alpha.118`;
  held by the old-issue hold.
- 7038 git-policy-cli:
  the real-ZFS guest recipe cannot prepare on Beam's current image,
  which has no kernel headers or BTF for its kernel.
  Fix carried by `0.6.1-alpha.118`;
  held by the old-issue hold.
- 7053 Music Player desktop can show the previous elapsed time after trashing the playing track.
  Fix landed 2026-12-19;
  open until a Music Player release carries it;
  held by the old-issue hold.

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
