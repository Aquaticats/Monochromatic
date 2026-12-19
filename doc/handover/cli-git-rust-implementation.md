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

### The coordinating session's open work (2026-12-19T15:58:27-05:00)

This section supersedes the running and queued lists of the 09:30:16 section after it.

#### The chain that releases the old-issue hold

The owner's hold covers every issue filed before 2026-12-18T22:51:20-05:00
and lifts only when Mise is gone from the repository,
this workstation and the Mac
(`doc/planning/the-end-of-mise.md`,
"When the old issues may start").
Steps 1 to 12 and 3b are on `main`,
and `task-run` is gone from the live tree.
Step 12 merged at 15:14:19 (`44e10e3851d`) with its landing checks skipped by a failed relink;
its checks ran on `main` by hand at 15:24 and passed
(586 cases across six packages,
the rule and skill lints and `//:check.files`).
What is left:
the clean-checkout part of step 13's check,
agent `step-13-clean-checkout-runs-without-mise` (queued 16:05).
When it passes,
the gate in "When the old issues may start" is met
and task 1126 starts the held issues.

Done on 2026-12-19:

- This workstation (16:03 to 16:05),
  with no user-manager reload:
  copies in `~/.local/share/monochromatic-dev/mise-removal-2026-12-19`;
  `~/.bashrc` lost its two Mise lines;
  `toolchain-daily-update.service` was rendered by the installer's own `main` with the `systemctl` calls skipped,
  and `xinyanchen-preview.service` runs the same `python3` server,
  both written for the next login;
  until then `toolchain-daily-update-until-next-login.timer`
  and `xinyanchen-preview-until-next-login.service` stand in;
  `sudo pacman --remove mise` (the owner's "You remove it (Recommended)");
  Mise's three state folders removed.
  `~/.config/mise/age.txt` stays as the legacy fallback of the owner's age answer.
  `command -v mise` prints nothing in a fresh bash or fish.
- The Mac (16:14),
  over `ssh m1`:
  chromapm 0.3.0-alpha.7 built from the checkout at `/Volumes/MacData/Monochromatic`
  with the lock's Rust nightly
  (it is not on crates.io and its release has no macOS binary yet;
  `chromapm-releases-ship-a-macos-arm64-binary` is queued),
  kept at `/Volumes/MacData/mise-removal-2026-12-19/chromapm-root/bin/chromapm`;
  the locked tools installed;
  Claude Code from Homebrew's stable cask;
  `~/.zshrc`'s activation line became a guarded `PATH` entry for the checkout's tools;
  `brew uninstall mise` and Mise's folders removed,
  copies in that same folder.
  A fresh login zsh finds no `mise`,
  and `node`,
  `pnpm` and `claude` run.

#### Running and landing

- Wrapper `0.6.1-alpha.118` is released and installed for the account and root (lock commit `a2c44c30d5e`).
  Its gate after release did not run:
  on the rented machine Pants found no `rolldown`,
  because nothing puts the checkout's `node_modules/.bin` on `PATH` there since Mise left;
  `wrapper-rented-gate-finds-rolldown-without-mise` is fixing that,
  and the gate runs again after it lands.
- chromapm `0.3.0-alpha.7` is released and installed here,
  and the macOS arm64 rows are back in the lock (`88093863005`,
  31 tools;
  `//:chromapm.lock.check` passes).
  That lock change turned `core-exec`'s `playwright.Dockerfile` digest case red;
  the case now keeps only glibc Linux rows,
  a commit waiting on the landing lock.
- The task-argument fix (`41cf0119745`),
  the `launcher` fix and the landing verdict fix (`b60d3cbf5bd`) are on `main`;
  the last two are running their landing checks.
- `commit-service-relink-of-the-landing-checks-worktree-fails` is running:
  two landings on 2026-12-19 merged and then skipped every check on a failed relink.
- Two slips of the coordinating session's own scripts cost about 20 minutes:
  the release scripts waited for an await marker their wait commands printed elsewhere,
  and the first Mise-free `PATH` lacked `~/.local/bin`,
  where `beam` lives.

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

#### Measured at 14:58

Today's 76 landings spent 130 minutes on checks in all,
under two minutes each on average,
so landing is not what limits the work;
the hold is.

### Open work outside the held issues (2026-12-19T16:35:52-05:00)

The coordinating session's state folder is `~/temp/agent/small-code-repairs-2026-12-15`;
its `level.txt` says 24 agents at once,
and the timer `start-each-waiting-brief-from-the-repository-command-20261219-2250.timer`
starts the next waiting-brief run at 22:49:13 on 2026-12-19.

- **Issues 7054 and 7055** were filed after the hold's cutoff and are open.
  `0.6.1-alpha.118` carries their fixes.
  Once its gate after release has run,
  verify each with the installed wrapper and close it (rule UQC).
  Issue 7054:
  a merge into the main checkout lands while the daily update holds its run lock,
  and the daily update writes back a catalog without the entry the merge added.
  Issue 7055:
  `mono/changed-package-version-bump` raises a package on a merge into `main`
  that changed it only against the side parent.
- **Branch `fix/a-value-under-the-empty-key-can-be-read-and-deleted`** stands unmerged on `origin`,
  two commits ahead of `main`:
  `test(kv-store-core): pin empty-key round trip and parity across both stores`
  and `fix(kv-store-core): store the empty key verbatim in the async store`.
- **The worktree `pi-tests-keep-their-throwaway-repositories-to-themselves` still stands**
  under `.claude/worktrees/`,
  its branch already merged into `main`;
  issue 7002 closed and this half-made worktree was left to remove with it.
- **`@monochromatic-dev/type-guard-core` is not on npm** (checked 2026-12-19);
  its README says "Ready to publish."
  Publish it before the first release of `config-rolldown` or `watch-restart-cli`
  if their built files import it.
  Neither of those two packages is on npm either.
- **Two owed clone destructions stand again.**
  Every wrapper command in this worktree prints
  "The owed destruction of the plan ... did not run:
  the clone's identity could not be proved before its destroy,
  so the plan stands and a later command or the commit service tries again."
  for the two plan files written on 2026-12-17 in
  `<common Git dir>/monochromatic-git-policy-cli/clone-destruction-plans/`
  (`ls` in that folder names them).
  At 04:52 on 2026-12-19 `git monochromatic-git-policy-cli doctor` read
  `removal-plan: pass` and `blocked-removal: pass`,
  so no destruction plan stood then;
  nothing records how they arose.
  Next:
  save the doctor's lines and the commit service's journal lines from one pass,
  then brief the fix from them.
- **Two landings at 2026-12-18T15:22 read red on `//:check:files` and passed when run again**;
  the cause is not known.
- **The push checks:**
  the first finished run holding the music-player semantic-line-break fixes
  ended red in `Oxlint package lint`;
  later pushes superseded or cancelled the next runs.
  A green run holding it closes the container-ledger and lint work,
  and the README section "A push every minute" then gets its correction.
  Each new commit of those music-player pages without the line breaks turns the lint red again.
- **The pCloud client's library logs `FOREIGN KEY constraint failed`** and rolled-back transactions
  on `.tmp` files during a snapshot.
  Whether anything is lost on pCloud is not established;
  the installed build and its records are in
  [the pCloud client's log troubleshooting page][pcloud-log].
- **The unit `github-refusal-watch-20261218`** reads who sends the next refusals from `github.com`;
  see [what to check after the owner's next reboot](what-to-check-after-the-owners-next-reboot.md).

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
[pcloud-log]: ../troubleshooting/pcloud-console-client-writes-every-file-lookup-to-a-debug-log-in-tmp.md
