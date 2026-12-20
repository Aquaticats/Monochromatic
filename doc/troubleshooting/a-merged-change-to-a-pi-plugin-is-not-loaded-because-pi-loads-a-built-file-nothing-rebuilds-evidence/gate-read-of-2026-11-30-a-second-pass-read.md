# Gate read of the Pi plugin refresh questions

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

A second-pass read,
unapproved and not final.

Read by one Claude session (Sonnet 5.5) from 2026-11-30T05:05 to 2026-11-30T05:36 (-05:00).
The author of the round is the same vendor,
so this is a second pass and not an independent review.
Nothing in the repository or on the machine was changed.
Git was run only as plain `git`,
only to read.
This file is the one thing written;
the two scratch scripts and their output files were copied into this file and removed (see "Cleanup").
Every finding names whether it was read from code,
measured,
or inferred.
No test,
build,
refresh task or Pi run was started (a hard limit),
so nothing about the code path was reproduced.

What I read beyond the named sources:
the other plugins' `rolldown.node.config.ts` files,
`package/config/rolldown/src`,
`pi-start-check.ts` and `checks-before-a-start.ts`,
the batch and pool launchers,
the installed Pi's loader,
docs and `pi-ai` entry files,
`man githooks` and `man systemd.path`,
the round's `keep/` folder,
the owner's hand-rebuild table,
and `package/search-fetch/pi-plugin`.
Two of my commands showed more than I wanted to see,
and neither is copied into this file:
the tail of `.git/logs/refs/heads/main` printed a committer's name and address,
and `systemctl --user cat` of the daily-update units printed their `Environment=` lines (a bus address and a `PATH`,
as unit text,
not the process environment).
I did not print the environment,
`~/.pi/agent` files (counts of matching lines only),
`feed.jsonl` or a Pi session file,
and did not read `pi-start-check.json`.

## Result in short

Counts by seriousness:
3 block asking,
9 should be fixed before asking,
5 minor.

- Hook option (finding 1):
  this repository's `git` starts every Git with hooks switched off,
  so a Git hook cannot work here.
- Question 2 (finding 2):
  not the owner's.
  Its options differ in cost,
  one is unsound by the round's own text,
  and the cost is paid after almost half of all moves of `main` (110 of 241 in a day),
  not "per merge".
- Question 1 (finding 3):
  has no ranking,
  no example,
  internal labels,
  and a dead option.
- A run can load an older built file with no line saying so:
  yes,
  in several states.
  Live today:
  the plugin `package/search-fetch/pi-plugin` (finding 5).
  By code:
  a start whose `git rev-parse HEAD` fails prints nothing (finding 8),
  and also finding 9 and finding 11.

## The two questions, copied word for word from the round's report

Source:
`~/temp/agent/pi-plugin-a-merged-change-to-a-pi-plugin-is-what-the-next-pi-run-loads-scratch/keep/report.md`,
lines 182 to 209 (scratch that expires).

```text
## Questions for the owner

1. **A person's own Pi session, after a merge and before any run starts.**
   `mise run //package/pi-shared/subagent-driver:refresh-pi-plugins` is the hand command,
   and the next run's start does it automatically; between those, a session loads the file built before
   the merge.
   How should that window be closed?
   - A `systemd --user` timer that runs the same task every minute.
     It works, and it needs a unit installed in the account; a session still loads a file up to a minute old.
   - A Git hook (`post-merge`, `post-checkout`) in the main checkout, installed by a repo task.
     It works exactly at the event and needs no polling; it writes into the shared Git directory, which
     every worktree shares, and it fires for a person's own `git pull` too.
   - Nothing: accept the window, and let the next run or the hand command close it.
     It changes nothing for good and gives up the guarantee for a hand-started session.
   - Fix Pi's `@earendil-works/pi-ai` alias upstream, then load TypeScript source for all sixteen
     (candidate A). It closes the window completely and for every Pi on the machine; it needs a Pi release,
     and it gives up the built file as the thing Pi runs.
2. **The five plugins whose built bytes moved with no change of their own.**
   `thinking-default`'s new bytes are the same code with its imports reordered: the bundler's output shape,
   not a behaviour change.
   Should the refresh rebuild every plugin on every merge, as it does now, or should it record each bundle's
   module list at build time so it rebuilds only what changed?
   - Rebuild every plugin: sound today, 3.03 s per merge, no new build metadata.
   - Record the module list per build (a rolldown plugin in `@monochromatic-dev/config-rolldown`): rebuilds
     less, is exact about what a bundle is made from, and changes the shared config all ~90 packages build
     with.
   - Record only the sources a plugin's own `src/` names: cheapest, and it would have reported
     `cost-dismissal` current when its bytes had changed.
```

## How the refresh runs, from a run's start to the build

Read from code,
whole files,
in this order.
Paths are under `package/pi-shared/subagent-driver/src/`.
`README.md` alone means `package/pi-shared/subagent-driver/README.md`;
the wrapper's is written wrapper `README.md` (`package/git-policy/cli/README.md`).

- The call is `start-pi-run-in-a-worktree.ts:295-301`.
  It passes `options.checkoutFolder`,
  which `checkoutFolderOf` (`start-pi-run-in-a-worktree.ts:105`) resolves to the
  repository's main checkout even when the command runs inside a linked worktree
  (`checkout-of-a-command.ts:293-296`,
  through the worktree's `commondir`).
  So a run started in a worktree refreshes the main checkout's files,
  which is right:
  the account's Pi settings name the main checkout's plugin folders.
  Only `--checkout-folder` can point it elsewhere.
- What owes a build:
  `pluginPackagesOfACheckout` (`reading-the-plugin-packages-of-a-checkout.ts`) reads every folder
  directly under `<main>/package/pi-plugin`,
  and `builtFilesOfPluginFolder` (`built-files-of-the-pi-plugins.ts:117-168`)
  keeps a folder whose first `pi.extensions` entry does not end in `.ts`.
  A folder anywhere else is never read.
- When it builds:
  `git rev-parse HEAD` in the main checkout (`bringing-the-built-files-of-the-pi-plugins-up-to-date.ts:100-124`)
  is compared with the commit in `.cache/pi-plugin-built-files.json` (`stampIsCurrentFor`,
  `built-files-of-the-pi-plugins.ts:362-372`).
  A different commit runs `git diff --name-only <recorded> <head> -- package pnpm-lock.yaml pnpm-workspace.yaml`
  (`bringing...:149-194`).
  An empty answer records the new commit and builds nothing;
  anything else claims and builds every plugin.
- What it builds:
  `node <main>/node_modules/rolldown/bin/cli.mjs --configLoader native --config rolldown.node.config.ts`
  in each plugin folder,
  all at once (`building-every-pi-plugin-that-owes-a-build.ts:385-391`),
  from the working tree of the main checkout,
  not from the commit.
- A build fails:
  the file that was there stays,
  a line is made (`built-files-of-the-pi-plugins.ts:440-453`),
  nothing is recorded (`building...:432-439`),
  `current` is false,
  and the start goes ahead
  (`start-pi-run-in-a-worktree.ts:295-301` never reads `current`).
  The line is printed on the launcher's own standard error (`start-pi-run-in-a-worktree.ts:299-301`) and nowhere else.
- Two starts:
  one creates `.cache/pi-plugin-built-files.claim` with `O_EXCL`
  (`the-record-and-the-claim-of-a-pi-plugins-refresh.ts:244-268`);
  the other waits up to sixty seconds for a record naming the commit (`building...:265-324`).
- `main` behind or ahead of `origin/main`:
  not consulted.
  The refresh knows only the local `HEAD` of the main checkout and does not check the branch name,
  so a checkout standing on another branch is built and recorded as "main at <commit>" in the line.
- Uncommitted plugin source in the main checkout:
  not consulted for the decision,
  but built when a refresh runs
  (finding 9).

## Findings, by seriousness

### Blocks asking the owner

#### Finding 1: the Git hook option cannot work in this repository

Seriousness:
blocks asking.
Where:
the report's Question 1,
second option ("It works exactly at the event").
Basis:
read from documentation and files;
not run.

What is wrong:
the option says a hook "works exactly at the event" and "fires for a person's own `git pull` too".
This repository's `git` is its own wrapper,
and the wrapper switches every hook off.

Evidence:

- `package/git-policy/cli/README.md:330-361`:
  "monochromatic-git-policy-cli supports no external hook program",
  every real Git it starts runs with `-c core.hooksPath=/dev/null/cli-git-no-hooks` and `-c hook.<event>.enabled=false`
  for every event,
  "there is no setting that brings a hook back",
  and only a script that starts `/usr/bin/git` directly still runs hooks.
- wrapper `README.md:4890-4900`,
  about the merge the wrapper makes:
  "no hook runs around it at all,
  `post-merge` included".
  wrapper `README.md:1334-1335`:
  "Git's `post-checkout` hook runs on no rung".
- `git` on this session's `PATH` is the wrapper (`git --version` says it is shadowing `/usr/bin/git`),
  and `~/.local/bin/git` is a symlink to the wrapper's launcher.
  I could not see the owner's interactive `PATH` (printing the environment was forbidden);
  it may differ.
- `git config --get core.hooksPath` answered no value (exit status 1).
  `.git/hooks` already holds executable files named `post-checkout`,
  `post-commit`,
  `post-merge` and `pre-push`;
  each has two lines naming git-lfs.
  They are the shims `git lfs install` writes,
  which the wrapper names as the expected case (wrapper `README.md:362-370`).
  A repo task that installs a `post-merge` hook there would overwrite or have to chain the LFS shim,
  and would make every commit print the wrapper's `external-hooks-unsupported` warning (wrapper `README.md:363-367`).

What each way `main` moves does,
under native Git and under this wrapper
(native column from `man githooks`,
read locally;
the wrapper column from the wrapper README lines cited in this finding):

- A merge commit made here.
  Native Git:
  `post-merge` (`githooks(5)`:
  "invoked by git-merge(1)").
  This wrapper:
  none;
  the merge is built from objects and the checkout moved with `git merge --ff-only`
  (wrapper `README.md:4888-4900`).
- A fast-forward by `git merge --ff-only` or `git pull`.
  Native Git:
  `post-merge` (inferred from the same man page text;
  not run).
  This wrapper:
  none.
- A commit made here.
  Native Git:
  `post-commit`.
  This wrapper:
  none;
  its commit service writes objects and then runs `git update-ref` (wrapper `README.md:5596-5612`).
- A branch moved without touching the working tree (`git update-ref`,
  the commit service's branch write).
  Native Git:
  only `reference-transaction` sees it (it runs for any ref update);
  `post-merge`,
  `post-commit` and `post-checkout` do not.
  This wrapper:
  none.
- A push from another worktree into this branch.
  Native Git refuses to update a checked-out branch by default (from memory of Git's default;
  not checked here,
  and the `receive.denyCurrentBranch` key was not read),
  so in practice this is the `git update-ref` case.
- `post-checkout` fires for `checkout`,
  `switch`,
  `clone` and `worktree add`,
  and for none of the four ways listed here,
  natively or under the wrapper.

What would mend it:
drop the option from the question.
It is not a choice the owner can make;
the wrapper's own README has already made it.

#### Finding 2: Question 2 is not a question for the owner, and its cost is stated in the wrong unit

Seriousness:
blocks asking.
Where:
report lines 199-209;
`README.md:189`;
record line 295.
Basis:
measured (git history,
a read-only script) and read.

What is wrong,
in three parts.

First,
the options differ only in cost.
The third option ("record only the sources a plugin's own `src/` names") is unsound by the report's own text:
it "would have reported `cost-dismissal` current when its bytes had changed".
The other two give the same bytes;
one is cheaper to run and costlier to build.
The project's rule for that case is to pick the one that buys the better result,
record it,
and leave a veto open.

Second,
"3.03 s per merge" is the wrong unit.
The trigger is any move of `main` that touches `package/` or either root file,
not a merge that touches a plugin.
A move of `main` is a first-parent commit.
A plain `git log --since` counts every reachable commit,
including those that arrived inside merged branches,
and read 1097 for the same day;
my first run used that count and is superseded by the figures here.
Measured with `git rev-list --first-parent` and `git log --first-parent --name-only` at about 2026-11-30T05:32:
in 24 hours `main` moved 241 times (148 merges and 93 direct commits);
110 of those moves touch `package`,
`pnpm-lock.yaml` or `pnpm-workspace.yaml`,
and 2 touch `package/pi-plugin`.
So the refresh rebuilds all seventeen after 110 moves a day,
about one every thirteen minutes on average,
for sources that moved in a plugin's own folder on 2.
How many starts pay it depends on how far apart starts are;
no start times were read,
so "most starts" is an inference.
At the reading of about 05:08 the record named `059db1f982`,
34 paths under `package` had changed since,
and none under `package/pi-plugin`;
that state ended at 05:27:31,
when a start wrote a new record (head `2234101507`) and rewrote all seventeen files.

Third,
"rebuild every plugin" is not exact in every state:
it builds the working tree and stamps `HEAD` (finding 9);
a single failed plugin makes the other sixteen rebuild at every start until it is mended,
because one record covers all
(`building...:432-439`);
and the files are rewritten in place even when their bytes are identical (finding 6).
The module list as the report describes it shares the first and the third;
per-plugin records would remove the second under either option.
None of these separates the two exact options by what they deliver,
so none makes the question the owner's.

An exact option the list misses:
gate the refresh by each plugin's workspace dependency closure,
read from the `package.json` files the refresh already reads (`workspace:*` in `dependencies`,
`devDependencies`,
`peerDependencies`,
transitively),
plus `pnpm-lock.yaml` and `pnpm-workspace.yaml`.
A plugin whose closure no commit touched is not rebuilt;
any doubt (a manifest that cannot be read) rebuilds it.
It needs no new build metadata and no change to the shared rolldown config.
Measured,
folder level,
from a throwaway script (see "Measurements"):

- over the last 24 hours (first-parent),
  8 of the 110 package-touching moves touch the closure (dependencies,
  dev and peer) of at least one plugin,
  5 with `dependencies` alone (that count would miss `config-rolldown`,
  a dev dependency,
  so use the wide one),
  and 2 moves touch a lock file;
  the gate would rebuild after 10 of 241 moves,
  against 110 today;
- positive control against the owner's hand rebuild of 2026-11-30 (`results.tsv`):
  of the thirteen bundles whose bytes changed,
  every one had first-parent moves in its closure since its old build time (3 to 35 with `dependencies` alone),
  including the five that no file of their own explained (`cost-dismissal` 12,
  `model-retirement` 3,
  `neuralwatt` 14,
  `qwen-token-plan-individual` 3,
  `thinking-default` 20);
  `rate-limit-fallback`,
  built a few minutes before,
  had 0.
  The closure test never said "nothing changed" for a bundle that changed.
  Limits:
  the control counts moves since a build up to a month old,
  so it shows no missed change,
  not a tight bound;
  it counts folders,
  so a move that touched only tests or docs inside a closure folder counts;
  and `thinking-default`'s change was the bundler's import order,
  which moved with `pnpm-lock.yaml`
  (117 lock-file moves in that span),
  so the lock files are in the gate for that reason.

Verdict,
which is firm:
Question 2 is not the owner's,
because its options give the same bytes and differ in cost,
and the project's rule for that is to pick,
record,
and leave a veto open.
Rebuild-everything,
as merged,
stands until something cheaper is built and shown.

Suggestion,
unbuilt and unshown,
for the record with a veto open:
the closure gate,
per plugin,
with rebuild-everything as the answer whenever a manifest cannot be read.
Reason:
it keeps the guarantee rebuild-everything gives (a skipped plugin is one whose inputs did not move),
removes most of the cost from the path of every start (the project's rule is to make what a start adds cheaper or move
it off the waiting path),
shrinks what a failed plugin drags along,
and it is the cost the Question 1 options multiply
(finding 3).
The round's module list is a refinement of this,
and stays available if the owner prefers it.
Not prototyped.

#### Finding 3: Question 1 as written cannot be answered from its text, and its price depends on Question 2

Seriousness:
blocks asking.
Where:
report lines 184-198.
Basis:
read from the question's text against the project's question rules;
the cost estimate is arithmetic on measured figures.

What is wrong:

- No ranking and no recommendation at all,
  in a question the project's rule says must rank by what each option delivers,
  with a reason for each adjacent pair.
  The round's own ranking (B > C > D > A > E > F > G,
  report lines 117-129) is about its candidates,
  not these options,
  and it leans on effort ("is dead until a published wrapper ships it",
  "needs a unit installed").
  `toolchain-daily-update.timer` is repo precedent for a user unit installed by a repo task
  (`mise run toolchain:timer:install`,
  read from the header of `~/.config/systemd/user/toolchain-daily-update.timer`).
- No concrete example for any option;
  no statement of what each stores for good
  (the timer:
  two unit files in `~/.config/systemd/user`;
  the hook:
  a file in the shared Git directory,
  which collides with the LFS shims of finding 1;
  the upstream route:
  nothing in the account but a Pi upgrade).
- Internal labels the owner has not been given:
  "candidate A",
  "the same task",
  "the hand command",
  "`@earendil-works/pi-ai` alias".
- "all sixteen" omits the plugin the account's Pi also loads from `package/search-fetch/pi-plugin` (finding 5).
- The timer's price ("every minute",
  "works,
  and needs a unit") hides the cost that matters:
  with the present trigger
  (finding 2) a minute-timer rebuilds seventeen bundles at each tick that follows one of the 110 triggering moves a day.
  My estimate from the round's own figures:
  110 moves times 17 builds times 0.63 s of rolldown (report line 221) is about 20 minutes of CPU a day,
  against under two minutes with the gate of finding 2 (10 moves).
  Estimate,
  not a measurement.
  So Question 2 has to be settled first;
  and it is not the owner's,
  so it is settled here.
- The upstream option describes a defect fix and says it "closes the window completely";
  finding 4 and the Question 1 section of this review show neither is accurate.

What would mend it:
the wording at the end of this review.

### Should be fixed before asking

#### Finding 4: the upstream option and the record's "Pi's defect" claim are contradicted by Pi's own documentation

Seriousness:
should be fixed before asking.
Where:
record lines 347-415 ("Upstream filing decision",
claim 2);
report lines 196-198.
Basis:
read from the installed Pi 1.7.0 (`package/agent-harness-shared/advisor/node_modules/@earendil-works/pi-coding-agent`).

What is wrong:

- The record says an alias that swallows documented subpath exports is "a defect in Pi and not in the extension",
  and that `docs/extensions.md` "names five specifiers and not the wildcard exports".
  The "Available Imports" table (`docs/extensions.md:155-166`) is a closed list:
  `pi-coding-agent`,
  `pi-agent-core`,
  `typebox` (three forms),
  `pi-ai`,
  `pi-ai/compat`,
  `/models`,
  `/oauth`,
  `/providers/all`,
  and `pi-tui`,
  with "Pi maps these imports to its own copies".
  The alias map (`dist/core/extensions/loader.js:65-88`) mirrors that list exactly.
  `pi-ai/utils/*` and `pi-ai/api/*` are not on it.
  The record's own constraint 3 says "not stated either way";
  the table says which subpaths are supported.
  (The record also miscounts:
  there are eleven specifiers in six rows,
  not five.)
  Reading the doc,
  a maintainer is likely to treat the request as a feature,
  not a defect.
- A route inside this repository exists for most of it.
  `@earendil-works/pi-ai/compat` (documented) does `export *` from every `api/*.lazy.js`
  (`pi-ai/dist/compat.js:12-21`),
  and the root export (`dist/index.js:21`) re-exports `utils/transcript`.
  Import sites of `api/*.lazy` (`package/pi-shared/model-review/src/provider-streams.ts:16-24` nine times,
  `neuralwatt/src/provider.ts:28`,
  `qwen-token-plan-individual/src/provider.ts:32`) and of `utils/transcript`
  (`agent-harness-shared/advisor/src/advisor-client.ts:18`,
  `openai-fast/src/*`) can move to documented specifiers.
  What has no documented route:
  `utils/estimate` (`rate-limit-fallback/src/request-size.ts:7`,
  the plugin the incident was found on) and `api/simple-options` and the non-lazy `api/openai-*-responses`
  (`openai-fast/src/priority-stream.ts:17-22`).
  So four of the six failing plugins could plausibly load from source after an in-repo rewrite (not tried);
  two cannot without a local helper or an upstream request.
- Loading source costs something the round did not measure:
  Pi loads every entry through jiti with `moduleCache: false`
  (`loader.js:487-516`,
  read),
  so the ten plugins that load today would be transpiled at every Pi start.
  Not measured here either.
- Filing upstream is an external action the round was not authorised for (record lines 409-415),
  and checks 4 and 5 (contribution rules,
  duplicates) were not done.
- "Closes the window completely" is not true:
  a session already running keeps the code it loaded
  (`loadExtensionsCached` caches factories by path,
  `loader.js:604`);
  whether `/reload` re-reads a settings-named built file was not verified.

What would mend it:
state the upstream route as a longer project (an in-repo rewrite for four plugins,
a request for two,
a measured start cost) and not as an alternative that closes the window now.

#### Finding 5: a plugin Pi loads is outside the refresh's folder, and its built file is older than its source today

Seriousness:
should be fixed before asking.
Where:
`reading-the-plugin-packages-of-a-checkout.ts` (reads only `package/pi-plugin`);
record lines 107-111;
report line 229.
Basis:
measured (counts and file times),
partly inferred (content not rebuilt).

What is wrong:

- `package/search-fetch/pi-plugin/package.json:19-21` declares `pi.extensions: ["./dist/final/node/index.mjs"]`,
  and has a `rolldown.node.config.ts`.
- The account's Pi settings name it:
  `grep -c 'search-fetch/pi-plugin' ~/.pi/agent/settings.json` is 1
  (the count of lines naming `package/pi-plugin` stays 16;
  17 lines name a path under `Monochromatic/package/`).
- Its built file is dated 2026-11-08 00:09:33,
  and is still that after the full refresh of 05:27:31;
  9 commits since touch `package/search-fetch/pi-plugin/src` or `package/search-fetch/core/src`,
  the newest at 2026-11-10T00:19:19-05:00.
- A name that commit `da1cfa8da2` (2026-11-09) added,
  `createLinkupTool`,
  appears twice in the built file;
  the source before that commit has it twice,
  the source now six times.
  Content was not rebuilt (no builds allowed),
  so this is strong evidence,
  not proof.
- The record says 16 "is every plugin of this repository except `auto-mode` and `current-time-context`"
  (lines 107-111) and the report says "this repository's are all there" (report line 229).
  Both are wrong by this one.

So today,
with the refresh working as merged,
a run loads an older built file for this plugin with no line.
The refresh never reads its folder.

What would mend it:
read the plugin folders from the places Pi is told to load them,
or from every `package.json` under `package/` that declares `pi.extensions`
(18 `package.json` files declare a `pi` field:
17 under `package/pi-plugin`,
and `package/search-fetch/pi-plugin`).
The round chose the folder over the settings to avoid reading the account's settings;
the second way needs neither.

#### Finding 6: five plugins' builds write their file in place, so the "renamed into place" claim is false for them

Seriousness:
should be fixed before asking.
Where:
`README.md:197-199`,
record lines 304-306,
`bringing...:10-12`;
`package/config/rolldown/src/index.node.ts:401-424`.
Basis:
read from code,
and corroborated by directory times;
not reproduced.

What is wrong:

- The atomic rename is `atomicOutputDirectoryPlugin`,
  used by `nodeConfig` (`index.node.ts:250`) and not by `perEntryNodeConfig` (`index.node.ts:401-424`:
  plugins `basePlugins` and `binShebangPlugin`,
  `dir: outputDir`,
  `cleanDir: false`,
  no staging directory).
- Five plugins build with `perEntryNodeConfig`:
  `ask-user-question`,
  `model-retirement`,
  `neuralwatt`,
  `qwen-token-plan-individual`,
  `rate-limit-fallback` (their `rolldown.node.config.ts`).
  The others use `nodeConfig` or its default.
- The package's own docstring says why that matters:
  "A file written in place also shows a reader its first bytes
  before its last ones" (`atomic-output-dir.ts:12`).
- Observed,
  in the main checkout at 05:33:
  after the refresh of 05:27:31,
  `package/pi-plugin/advisor/dist/final/node`
  and `thinking-default`'s (rename-built) have a directory time of 05:27,
  because renaming files in changes a directory;
  `rate-limit-fallback`'s (2026-11-19 11:53) and `neuralwatt`'s (2026-11-07 23:10),
  built by `perEntryNodeConfig`,
  have old directory times although their `index.mjs` files were rewritten at 05:27:31,
  which is what an in-place overwrite looks like.
  All eleven other configs I read re-export the default (`export { default }`) or call `nodeConfig`,
  so they are rename-built.
- Two refreshes (04:25:03 and 05:27:31) each rewrote every plugin's file,
  bytes changed or not.
  A Pi loading one of those five during that instant can read a short file.
  Pi then prints `Failed to load extension` and runs without that plugin,
  with no line from the refresh.
  Probability is small;
  every unattended trigger in Question 1 (timer,
  path unit,
  start-time plugin) multiplies it.

What would mend it:
add the atomic plugin to `perEntryNodeConfig`,
or build to a staging file and rename only when the bytes differ (which also stops touching unchanged files).
The first is the owning tool (`@monochromatic-dev/config-rolldown`).

#### Finding 7: the start's Pi check is remembered for ten minutes and does not see a rebuild

Seriousness:
should be fixed before asking.
Where:
`pi-start-check.ts:61` (`PI_START_CHECK_MEMORY_SECONDS = 600`) and `rememberedPiStartCheck`;
`building...:34-37`;
`README.md:190`;
report line 222.
Basis:
read from code.

What is wrong:
the refresh skips each package's `build` gate (`agent-settled-notification` has one) and says the start's own
`pi --help` question "still loads every plugin and reports one that cannot load".
That question's answer is reused for ten minutes,
keyed on the session's `PATH`,
`HOME` and folder only
(`pi-start-check.ts:406-450`,
`rememberedPiStartCheck`).
Nothing passes the refresh's result to it (`start-pi-run-in-a-worktree.ts:307-321`),
and `runsFolder` does reach `piProblemIn` (`checks-before-a-start.ts:330-336`),
so the memory is in play.
So a refresh that rebuilds within ten minutes of a passing check,
which is the usual case when starts are minutes apart,
is never checked,
and a bundle that cannot load reaches the run as the run's first-turn failure.

What would mend it:
ignore the remembered answer when the refresh rebuilt anything,
or put the record's commit in its key.

#### Finding 8: the refresh is silent when the commit cannot be read, and a batch shows no refresh line at all

Seriousness:
should be fixed before asking.
Where:
`bringing...:317-324`;
the test `bringing...unit.test.ts:351-375`;
`start-through-the-retrying-start.ts:89-106`.
Basis:
read from code and a test;
not run.

What is wrong:

- `git rev-parse HEAD` failing returns `lines: unreadable`,
  which is empty unless a manifest or record was unreadable
  (`bringing...:317-324`).
  The case's test is named "says that the commit could not be read" and asserts `refresh.lines` is `[]`
  (`bringing...unit.test.ts:372`).
  The by-hand task says it (`refresh-the-built-files-of-the-pi-plugins.ts:62-67`);
  a start says nothing.
  The README's promise (`README.md:200-213`) that any other failure "ends in one line naming what stopped it"
  does not cover this one.
  Causes include the wrapper refusing the call,
  `git` missing from the launcher's `PATH`,
  or a damaged repository.
- Where the lines go:
  the launcher's standard error.
  In a batch the child's standard error is only kept as a tail and written out when an entry fails
  (`start-through-the-retrying-start.ts:103-106`,
  `start-pi-runs-from-a-batch-list.ts:94-99`;
  the layers between the batch and the launcher were not traced).
  A successful batch entry's "could not rebuild `X`" line reaches nobody.

What would mend it:
a line for the unreadable commit;
and write the refresh's lines where the coordinator reads them
(the run folder,
or standard output).

#### Finding 9: the record trusts the commit alone; three states pass unseen, one of them with a false assurance

Seriousness:
should be fixed before asking.
Where:
`built-files-of-the-pi-plugins.ts:362-372`;
`bringing...:341-352`;
`bringing...:369`.
Basis:
read from code;
each state not reproduced.

What is wrong:
`stampIsCurrentFor` compares only `head`.
The recorded `files` fingerprints are written and carried over (`bringing...:369`) and never compared with the disk
(`fingerprintOf` is called only inside `buildOne`,
`building...:138,157`).
So with the commit unchanged:

- A built file deleted,
  replaced or rebuilt by hand from other sources is never noticed.
  The by-hand task then prints "every built file ... is current" (`refresh-the-built-files-of-the-pi-plugins.ts:67`).
  A missing file makes Pi drop the plugin silently (`loader.js:628-629` keeps only entries that exist).
- The build reads the working tree.
  Uncommitted plugin source in the shared main checkout (the wrapper's README describes it as a checkout many sessions
  work in) is baked into the file on the next refresh,
  and the line says "main at <commit>".
  The report's "a dirty main checkout ... is not refreshed" (report lines 217-219) is half true:
  it is not refreshed by itself;
  it is built whenever another commit triggers a refresh.
- The build reads the installed `node_modules`.
  A merge that moves `pnpm-lock.yaml` and lands before `pnpm install` can make a start rebuild from the old install,
  print "were older than main ... and were rebuilt,
  so this start loads them",
  and record the new commit as current;
  after the install nothing changes the commit,
  so nothing rebuilds.

What would mend it:
compare the recorded fingerprints with the files at each start (seventeen reads and hashes),
and add the install's state (for example the modification time of `node_modules/.modules.yaml`) and a dirty-tree
check on `package` to the decision,
with a line when the tree is dirty.

#### Finding 10: claim handling, three cases that wait the full bound and say something untrue

Seriousness:
should be fixed before asking.
Where:
`bringing...:384-409`;
`building...:265-324`;
`the-record-and-the-claim...:309-336`.
Basis:
read from code;
the claim tests only cover a fresh claim (`bringing...unit.test.ts:403-465`).

What is wrong:

- A dead holder:
  `removeAClaimNobodyHolds` removes a claim older than sixty seconds,
  but its result is ignored,
  and the start then goes to `waitForAnotherStartsRefresh` (`bringing...:401-408`) and waits sixty seconds for a record
  nobody is writing,
  then prints "another start is still rebuilding".
  The docstring of `removeAClaimNobodyHolds` says a start takes the claim over;
  the call site does not claim again.
  A killed process is a normal event here,
  so the first start after a crash loses a minute and loads older files.
- A failed holder:
  a build that fails records nothing (`building...:432-439`) and releases the claim;
  every start that waited for it looks only for a record (`building...:296-309`),
  never at the claim file,
  and waits the full bound,
  then prints the same untrue line.
- A slow holder:
  each build may take 120 s (`building...:65`) and a claim is taken over after 60 s
  (`the-record-and-the-claim...:323`),
  so a refresh on a loaded host is not protected from a second one.
  Safe by identical bytes only where writes are atomic (finding 6).

What would mend it:
claim again after removing a dead claim;
make a waiter return to the claim when the claim file is gone and no record names the commit;
take the claim over only after the build bound.

#### Finding 11: a merge between the refresh and Pi's own start is not covered

Seriousness:
should be fixed before asking.
Where:
`start-pi-run-in-a-worktree.ts:295-301` against `:331-343`,
`:363`,
`:408-419`.
Basis:
read from code.

What is wrong:
the refresh runs first,
then the preflight,
the worktree add,
the turn cap,
and only then the unit that starts Pi.
The worktree add can take minutes (the comment at `:88-93` cites a silent half hour,
issue 6563).
A plugin merge landing in that span is loaded by the run as the older file,
with no line.

What would mend it:
run the check again immediately before the unit starts;
it costs about the same as a no-op refresh.

#### Finding 12: the cost figures have no kept evidence and one comment contradicts the code

Seriousness:
should be fixed before asking.
Where:
`README.md:189,214`;
record lines 294-299;
report lines 158-167 and 245;
`the-record-and-the-claim...:67-70`.
Basis:
read from the kept files in the round's `keep/`.

What is wrong:

- 3.03 s appears in no file of `keep/`.
  The report says it is "the builds alone,
  in a scope of this run" (line 245).
  It is one figure with no repeats and no control arm.
  The files' own times give a different view:
  the refresh of 05:27:31 wrote all seventeen files between 05:27:31.063 and 05:27:31.807 and the record at .829,
  so the writes spanned under a second;
  when that refresh began was not recorded,
  so its wall time is not known.
- "8 to 12 ms" and "0.6 % to 0.9 %" are not in `keep/start-cost-alternating-arms.txt`.
  That file holds 66 to 82 ms for the standalone process against 1213 to 1277 ms for `pi --help`,
  which is about 5 to 6 percent.
  The in-process figures may be right;
  they were not kept.
- "Both exited 0,
  wall 277 ms" (record lines 252-253) is in neither `two-starts-*.txt` file.
- The comment at `the-record-and-the-claim...:67` says "built six at a time";
  `Promise.all` builds all seventeen at once
  (`building...:385-391`),
  unbounded,
  in the caller's cgroup.

What would mend it:
keep the raw timings in the record,
report the cost as a ratio to a control with its range,
and fix the comment or cap the builds.

### Minor

#### Finding 13: small gaps in the build's own answers

Seriousness:
minor.
Basis:
read from code.

- A build killed by its 120-second bound has status -1;
  the line prints `(-1)` and drops `answered.problem`
  (`building...:171-175`),
  so the reader is not told it timed out.
- A build that exits 0 and leaves no file counts as success (`after.problem` is set only for errors other than "missing"),
  records the commit as current,
  and Pi drops the plugin silently.
- Only the first built entry of a manifest is owed (`built-files-of-the-pi-plugins.ts:154-168`);
  every plugin today declares one.

What would mend it:
print `problem` for a killed build,
treat a missing built file after a build as a failure,
and owe every built entry.

#### Finding 14: wording of "main"

Seriousness:
minor.
The line and README say "main";
the code reads `HEAD` of the main checkout and never checks the branch.
A checkout standing on another branch (a conflict being resolved,
a detached `HEAD`) is built and described as `main`.
`--checkout-folder` can name a checkout whose files the account's Pi never loads;
the README does not say so.
Where:
`bringing...:100-124` (`headOf`),
`built-files-of-the-pi-plugins.ts:414-415` (the line's words),
`README.md:177-181`,
`start-pi-run-in-a-worktree.ts:105-113` (the checkout option).
Basis:
read from code.

What would mend it:
say `HEAD` and the branch in the line,
say nothing of `main` when the branch is another,
and document that `--checkout-folder` refreshes that checkout's files only.

#### Finding 15: sessions already running

Seriousness:
minor,
but no option in Question 1 addresses it.
A session started before a merge keeps the code it loaded.
Pi documents `/reload` (`docs/extensions.md:9,1514-1530`);
whether a reload re-reads a settings-named built file,
given the extension cache (`loader.js:604`),
was not verified.
Worth one sentence in the question so the owner does not read "window closed" as "running sessions current".
Basis:
read from Pi's documentation and loader;
the `/reload` behaviour not run.

What would mend it:
the sentence in the question;
and,
if the guard of the Question 1 section is built,
a session notice
that names a plugin rebuilt after the session loaded it.

#### Finding 16: record text that does not match its sources

Seriousness:
minor.
The "How to see it" commands compare a built file's time with the newest commit;
after the refresh every file's time is refreshed whether its bytes changed or not,
so the first command shows "fresh" when the refresh changed nothing,
which is true but no longer says whether anything was rebuilt.
The record's counts of settings lines and of specifiers are those of finding 4 and finding 5.
Where:
the record's lines 33-64 ("How to see it"),
107-111 (the settings count),
118-171 (the alias text).
Basis:
read from the record against the files.

What would mend it:
have "How to see it" read the record's fingerprints,
and correct the two counts.

#### Finding 17: stale-chunk removal in builds with hashed chunks

Seriousness:
minor.
`spawn` and `bash-poke` emit hashed chunks (`state-D1-FYGGh.mjs`,
`rolldown-runtime-BWQy0gfJ.mjs`).
`nodeConfig` removes what a build no longer emits after the new files are in place (`index.node.ts:252`,
`removeStaleFiles: output.cleanDir === true`,
default `cleanDir: true` at `:229`).
A Pi that read the old entry just before the entry's rename and imports its old chunk just after the removal fails to load.
The window is a few filesystem operations.
Whether those entries import the chunk statically was not examined.
Basis:
read from code;
not reproduced.

What would mend it:
keep the previous build's hashed chunks for one more refresh,
or confirm the entries never import them after load.

## Names every state in which a run can load a file older than `main`'s source with no line

Yes,
such states exist.
Read from code unless marked.

- The plugin `package/search-fetch/pi-plugin` (finding 5):
  live today,
  by file times and one name count.
- The commit cannot be read (finding 8):
  the start prints nothing;
  the test asserts it.
- A batch start:
  any refresh line,
  including "could not rebuild",
  is not shown for a successful entry (finding 8).
- A merge between the refresh and Pi's start (finding 11).
- The record names `HEAD` but the file was deleted,
  replaced,
  or built from another tree or an older install (finding 9).
  The install case does print a line,
  but one that says the files were brought up to date.
- A run started by running the driver by hand,
  or from a checkout named with `--checkout-folder`:
  the README admits the first (`README.md:151-155`);
  the second is not documented.
- A session started before the merge (finding 15):
  inherent to every option.
- A bundle that cannot load after a rebuild within ten minutes of a passing check (finding 7):
  not an older file,
  but equally unreported.

## Question 1's options checked against the real mechanism

### Git hook

Dead here (finding 1);
the matrix is in that finding.

### User timer

- When nothing changed it costs a process a minute:
  the kept standalone measurement is 66 to 82 ms for the refresh alone (report evidence file),
  so on the order of a hundred seconds of CPU a day plus a `git rev-parse` through the wrapper (45 ms in the report).
  Through `mise run` it costs more;
  that was not measured.
- When something moved,
  with the present trigger it pays all seventeen builds at each tick that follows one of the 110
  triggering moves a day (finding 2).
- What it stores for good:
  two unit files in `~/.config/systemd/user`.
  Precedent:
  `toolchain-daily-update.timer` is installed by `mise run toolchain:timer:install` (read from its header).
  `systemctl --user list-timers` also shows `rclone-bisync-garage.timer` at five-minute spacing,
  so a short timer is not unusual on this account.
- Safe while a Pi loads the file:
  for twelve of seventeen plugins yes (rename);
  for five no (finding 6).
- Window:
  up to one tick plus the build.

### Nothing

How would a person know their session loaded an older file?
They would not.
A hand-started `pi` prints no refresh line:
the lines come from the launcher.
The only means are to run the by-hand task,
to compare `.cache/pi-plugin-built-files.json`'s `head` with `git rev-parse HEAD`,
or to run the record's `stat` and `grep` commands,
and the first of those can say "current" for the states in finding 9.

### The upstream route

Finding 4.

### Options the list misses

#### A start-time plugin of this repository (a guard that runs the refresh)

Design:
a new source-loaded plugin whose `pi.extensions` names `./src/index.ts`,
so it has no built file and cannot go stale.
Its factory is `async` and spawns `node <driver>/src/refresh-the-built-files-of-the-pi-plugins.ts`
(a standalone entry;
it needs neither the driver's modules in jiti nor `await using` support),
then keeps the lines
and shows them in the session.
Why it can work,
from Pi's code:
extensions load one after another and each factory is awaited
(`loader.js:576-599`,
`initializeExtension` at `:536-546`;
`docs/extensions.md:213`:
"If the factory returns a Promise,
Pi awaits it before continuing startup").
So the refresh finishes before the next plugin's file is imported.
Order:
`discoverAndLoadExtensions` loads the project's `.pi/extensions`,
then the global `agentDir/extensions`,
then explicitly configured paths (`loader.js:689-725`);
the resource loader sorts by `resourcePrecedenceRank`
(`package-manager.js:77-85`),
which ranks a user-scope `local` source before a user-scope settings entry.
So a guard file placed in `~/.pi/agent/extensions/` would load before the settings-named plugins.
That is an inference from code;
it was not run,
because a stand-in `pi --help` was outside the limits.
Possible breakers:
(1) the order inference is wrong,
in which case the guard must be listed first in the settings;
(2) it runs in every Pi,
including each run's Pi,
where the launcher's refresh has already made it a no-op;
(3) a rebuild runs inside the person's start,
so the wait lands on a hand-started session
(rare once finding 2's gate is in);
(4) it needs a one-time account edit outside the repository.
No disqualifier found;
it stands,
conditional on (1).
What it gives that no other option does:
every start path is covered (typed `pi`,
`pi --help`,
the driver by hand,
other tools),
the window is zero,
and the person is told in the session.

#### A user `.path` unit on the branch's reflog

Design:
`PathModified=~/Monochromatic/.git/logs/refs/heads/main` and a service that runs the refresh entry.
Checked:
the repository's refs are files-backed (no `reftable` folder;
`refs/heads/main` and `logs/refs/heads/main` are plain files,
both last written at 05:12:08 while I read),
and the reflog is appended at every move of `main`.
The wrapper's merge,
commit and fast-forward all end in a branch write,
so none needs a hook.
`man systemd.path`:
`PathModified=` fires on writes,
and `PathChanged=` when a file open for writing is closed.
No polling;
the default trigger limit (200 per two seconds) is far above one move a minute.
Costs:
two unit files installed by a repo task like the timer's;
a window of the refresh's own length (seconds) after each move;
nothing in the session;
about 240 short runs a day,
one per move of `main` (a `git rev-parse`,
and a `git diff` after a move).
Unverified:
what systemd does with a trigger that arrives while the service is running
(`man systemd.path` is silent),
so the service must re-read `HEAD` before it ends and loop if it changed.
Not created,
because no unit may be created in this read.
It stands;
it dominates the minute timer (no polling,
a smaller window,
same install cost).

#### A `pi` launcher ahead on `PATH`

`type -a pi` in this session lists 23 entries,
all `node_modules/.bin/pi` of repository packages and none at account level (`~/.local/bin/pi` does not exist),
so there is no single `pi` to shadow;
a launcher would have to sit ahead of all of them.
The repository has the pattern (`.cache/*-shadow-bin`,
`package/cargo-shadow`,
`mpm-shadow`,
`pnpm-shadow`,
`search-shadow`).
Covers only launches that find `pi` through that folder;
not a path typed in full,
an editor,
or a script that names the binary.
Adds one process hop per start (66 to 82 ms measured standalone for the refresh).
Gives a line on the terminal before Pi takes it.
No disqualifier;
it stands with a narrower reach.

#### The daily update's own task

`toolchain:update:daily` is the in-repo writer that moves `pnpm-lock.yaml` and the bundler,
the one event that changes every bundle with no plugin source change.
Running the refresh at its end is cheap and owned in the repository.
It does not cover merges of plugin source by people or runs;
it can be an addition,
not an option.

## Question 2

Settled in finding 2:
not the owner's;
rebuild-everything stands as merged,
and the closure gate is a suggestion,
unbuilt,
with a veto left open.

## Measurements and method

Everything here was read-only.
Scripts ran in a capped transient scope (`systemd-run --user --scope`,
`CPUQuota=100%`,
`MemoryMax=2G`,
`TasksMax=64`,
`IOWeight=1`).

Method of the closure counts (second run;
the first run counted every reachable commit and is superseded):
read every `package.json` below `package/` that names a package (252 found);
for each Pi plugin (19 packages under `package/pi-plugin` or declaring `pi.extensions`,
including `auto-mode` and `package/search-fetch/pi-plugin`) take the transitive set of `workspace:*` dependencies,
once with `dependencies` only
and once with `devDependencies` and `peerDependencies` added;
then run `git log --first-parent --since="24 hours ago" --name-only -- package pnpm-lock.yaml pnpm-workspace.yaml`
(a merge lists its paths against its first parent under that flag;
checked on `c3bab4715d`) and count the moves with a path inside any folder of a closure,
and the moves touching either lock file.
The positive control reads the owner's hand-rebuild table
(`~/temp/agent/pi-plugins-rebuilt-in-the-main-checkout-2026-11-30/keep/results.tsv`) and counts first-parent
moves between each plugin's old build time and 2026-11-30T02:22:00-05:00 that touch its closure.
The times in that table are local;
the hour of clock change on 2026-11-01 can move the oldest by an hour,
which does not matter at these counts.

Output of the 24-hour count (second run,
about 2026-11-30T05:32):

```text
plugins read: 19; workspace packages read: 252; first-parent commits touching package or the two root files in 24 h: 110
package/pi-plugin/advisor: closure(dependencies)=6 folders, commits=1; closure(+dev,peer)=17 folders, commits=2
package/pi-plugin/agent-settled-notification: closure(dependencies)=5 folders, commits=0; closure(+dev,peer)=15 folders, commits=1
package/pi-plugin/ask-user-question: closure(dependencies)=5 folders, commits=1; closure(+dev,peer)=16 folders, commits=2
package/pi-plugin/auto-mode: closure(dependencies)=6 folders, commits=1; closure(+dev,peer)=17 folders, commits=2
package/pi-plugin/bash-poke: closure(dependencies)=7 folders, commits=1; closure(+dev,peer)=15 folders, commits=1
package/pi-plugin/cost-dismissal: closure(dependencies)=3 folders, commits=0; closure(+dev,peer)=15 folders, commits=1
package/pi-plugin/current-time-context: closure(dependencies)=3 folders, commits=0; closure(+dev,peer)=16 folders, commits=1
package/pi-plugin/goal: closure(dependencies)=6 folders, commits=2; closure(+dev,peer)=17 folders, commits=3
package/pi-plugin/guardrail: closure(dependencies)=6 folders, commits=1; closure(+dev,peer)=17 folders, commits=2
package/pi-plugin/model-retirement: closure(dependencies)=5 folders, commits=1; closure(+dev,peer)=15 folders, commits=1
package/pi-plugin/neuralwatt: closure(dependencies)=8 folders, commits=0; closure(+dev,peer)=20 folders, commits=5
package/pi-plugin/openai-fast: closure(dependencies)=3 folders, commits=1; closure(+dev,peer)=15 folders, commits=2
package/pi-plugin/qwen-token-plan-individual: closure(dependencies)=5 folders, commits=0; closure(+dev,peer)=16 folders, commits=1
package/pi-plugin/rate-limit-fallback: closure(dependencies)=2 folders, commits=1; closure(+dev,peer)=14 folders, commits=2
package/pi-plugin/spawn: closure(dependencies)=5 folders, commits=0; closure(+dev,peer)=17 folders, commits=1
package/pi-plugin/statusline: closure(dependencies)=5 folders, commits=0; closure(+dev,peer)=16 folders, commits=1
package/pi-plugin/terminal-title: closure(dependencies)=7 folders, commits=1; closure(+dev,peer)=18 folders, commits=2
package/pi-plugin/thinking-default: closure(dependencies)=4 folders, commits=1; closure(+dev,peer)=16 folders, commits=2
package/search-fetch/pi-plugin: closure(dependencies)=10 folders, commits=0; closure(+dev,peer)=21 folders, commits=5
commits touching the closure of at least one plugin: dependencies only 5; with dev and peer 8; of 110
commits touching package/pi-plugin directly: 2
first-parent commits (moves of main) in 24 h, whatever they touch: 241
moves touching either lock file: 2; moves the closure gate (dev and peer closure, or a lock file) would rebuild for: 10
```

Output of the positive control (second run;
columns:
plugin,
whether the hand rebuild changed its bytes,
moves in its closure with `dependencies` only,
moves with dev and peer added,
moves touching either lock file):

```text
plugin | bytes changed by hand rebuild | commits in closure (dependencies only) | commits in closure (+dev,peer) | commits touching pnpm-lock or pnpm-workspace
advisor | yes | 16 | 32 | 69
agent-settled-notification | yes | 3 | 7 | 19
ask-user-question | yes | 23 | 49 | 117
bash-poke | no | 4 | 5 | 4
cost-dismissal | yes | 12 | 33 | 99
current-time-context | no | 7 | 43 | 117
goal | yes | 17 | 32 | 62
guardrail | no | 3 | 5 | 5
model-retirement | yes | 3 | 7 | 27
neuralwatt | yes | 14 | 36 | 56
openai-fast | yes | 18 | 44 | 117
qwen-token-plan-individual | yes | 3 | 7 | 21
rate-limit-fallback | no | 0 | 0 | 0
spawn | yes | 21 | 45 | 117
statusline | yes | 20 | 46 | 117
terminal-title | yes | 35 | 60 | 117
thinking-default | yes | 20 | 54 | 117
```

Other read-only facts quoted in this review,
with the command that gave each:

```text
git rev-list --first-parent --count --since='24 hours ago' HEAD            241 moves of main (148 of them merges)
git rev-list --count --since='24 hours ago' HEAD                           1097 reachable commits (not moves)
git diff --name-only 059db1f982 HEAD -- package/pi-plugin                  (empty at the 05:08 reading)
git config --get core.hooksPath                                            no value, exit 1
grep -c (a pattern) ~/.pi/agent/settings.json                     16, 1, 17, 1 (counts only)
stat of the built files and of .cache/pi-plugin-built-files.json           05:27:31.063 to 05:27:31.829 on 2026-11-30
```

## Cleanup

Copied into this file and then removed by literal path:
the two scripts and a backup of an earlier draft of this file in
`~/temp/agent/gate-read-of-the-pi-plugin-refresh-questions-2026-11-30/`,
and the output files,
the verbatim copy of the questions and the first-run outputs in its `keep/` folder.
Left:
this file,
`~/temp/agent/gate-read-of-the-pi-plugin-refresh-questions-2026-11-30/keep/review.md`.
After the removal I listed both folders and `systemctl --user list-units --all 'run-*'`:
only this file was left and no scope of this read was running.

## The questions as I would put them

Question 2 is not put to the owner.
Verdict:
it chooses between options that give the same bytes and differ in cost,
and the third option is unsound.
Rebuild-everything,
as merged,
stands.
The line to give the owner,
as a record with a veto open,
and only once the gate is built and shown:
"The refresh now
rebuilds a plugin only when a move of `main` touched a folder in that plugin's workspace dependency closure or one of
the two lock files,
and rebuilds everything when it cannot read the manifests;
before,
it rebuilt everything after any move that touched `package/`,
110 of 241 moves in a day.
Say if you want the old way back."

Question 1,
in the form I would put it:

> Pi loads each of this repository's plugins from a built file in the main checkout.
> That file is rebuilt only when a run is started through the driver,
> which compares the commit `main` stands at with a
> record and rebuilds the plugins when package sources moved.
> Example:
> at 10:00:00 you merge a fix to the `rate-limit-fallback` plugin;
> at 10:00:30 you type `pi` in a terminal.
> Nothing has rebuilt its file,
> so that session runs the code from before your merge and prints nothing about it,
> until some run starts or you run `mise run //package/pi-shared/subagent-driver:refresh-pi-plugins`.
> How should sessions you start yourself get the merged code?
>
> A Git hook is not on the list:
> this repository's `git` runs every Git with hooks off,
> so it cannot fire here.
> Filing a fix upstream is not on the list either:
> it needs a decision of its own,
> and it would not close this window now.
> A session that is already running keeps the code it loaded under every option.
>
> Option A,
> a small plugin that Pi loads from source before the others (Recommended).
> How it works:
> a new plugin folder whose entry is TypeScript source,
> so it has no built file and cannot go stale;
> Pi waits for its start-up function before it loads the next plugin;
> that function runs the same refresh as a run's
> start and shows in the session which files it rebuilt or could not.
> Stores for good:
> the plugin folder in the repository,
> and a one-time entry in the account's Pi extension folder
> (`~/.pi/agent/extensions/`),
> which is the one thing you would add by hand.
> Gives up:
> the refresh's wait lands on a session you start by hand,
> only when a plugin's inputs moved,
> and it relies on
> Pi loading that folder first,
> which is inferred from Pi's code and not yet shown by a run.
> Example:
> at 10:00:30 you type `pi`;
> the session says "rebuilt:
> rate-limit-fallback",
> then loads the new file.
>
> Option B,
> a user unit that runs the refresh whenever `main`'s reflog is written.
> How it works:
> a `.path` unit watches `.git/logs/refs/heads/main`,
> a file Git appends to at every move of `main`,
> and starts a service that runs the refresh;
> a repo task installs it,
> as `toolchain:timer:install` does for the daily update.
> Stores for good:
> two unit files in `~/.config/systemd/user`.
> Gives up:
> a window of the refresh's own length,
> a few seconds,
> after each move,
> during which a session you start loads
> the old file;
> nothing is shown in a session;
> what systemd does with a move that arrives while the service runs is not
> documented,
> so the service has to re-check before it ends.
> Example:
> you merge at 10:00:00;
> the unit has the file rebuilt by about 10:00:03;
> `pi` at 10:00:01 may still load the old one.
>
> Option C,
> a user timer every minute.
> How it works:
> the same service started by a timer.
> Stores for good:
> two unit files,
> as B.
> Gives up:
> up to a minute of window,
> and it wakes up every minute whether or not `main` moved.
> Example:
> merge at 10:00:00,
> timer ticks at 10:00:40,
> `pi` at 10:00:20 loads the old file.
>
> Option D,
> a `pi` launcher ahead of the package folders on `PATH`.
> How it works:
> a small launcher named `pi` runs the refresh,
> prints what it rebuilt,
> then starts the real `pi`.
> Stores for good:
> the launcher and the `PATH` entry that puts it first (the repository already does this for `git`,
> `cargo`,
> `pnpm`,
> `mpm` and the search tools).
> Gives up:
> it covers only launches that find `pi` through it (not a path typed in full,
> an editor,
> a script that names the
> binary),
> and adds a process to each start.
> Example:
> you type `pi`;
> the launcher prints "rebuilt:
> rate-limit-fallback" and starts Pi;
> `/usr/bin/env node /path/to/pi` skips it.
>
> Option E,
> nothing:
> the next run's start,
> or the by-hand task,
> closes the window.
> How it works:
> no change.
> Stores for good:
> nothing.
> Gives up:
> a hand-started session loads an older file and nothing tells you;
> the only way to know is to run the
> by-hand task or compare `.cache/pi-plugin-built-files.json` with `git rev-parse HEAD`.
> Example:
> you merge at 10:00:00 and type `pi` at 10:00:30;
> if no run started since,
> it loads the file from the last run's start.
>
> Ranking:
> A > B > C > D > E,
> by what each gives a session you start by hand.
> A over B:
> A leaves no window and tells you in the session,
> and covers every way a Pi can start;
> B leaves a window of seconds,
> says nothing in the session,
> and watches only the one branch.
> B over C:
> both install a unit,
> but B acts at the move itself and does nothing when `main` has not moved,
> where C leaves a window up to a minute and wakes every minute.
> C over D:
> C covers every way a Pi starts (any process,
> any path),
> at the cost of the window;
> D has no window for the launches it sees but misses a path typed in full,
> an editor,
> or a script.
> D over E:
> D covers the usual typed `pi` and prints a line;
> E covers nothing and says nothing.
> Where A's order inference fails a one-time check,
> B becomes first.
> (Ranking is mine and judged on delivery,
> not on effort.
> Not one of A to D was built or run in this read.)

The wording is long because each option has to say how it works and what it leaves in the account;
the shortest form keeps A,
B and E.
"Both A and B,
in that order" is reachable and should be offered as an option.

## What is sound

- The decision key and its cheap path:
  `git rev-parse HEAD` against a record,
  then a `git diff` limited to the paths a bundle can come from,
  including the two root files;
  a failure of that diff rebuilds (the safe direction) (`bringing...:149-194`).
- A start never refused by this work;
  every failure the code expects ends in a line or in silence by design,
  and an unexpected throw is caught and reported (`bringing...:223-255`).
- The claim is created with `O_EXCL` and removed on dispose;
  a stampede after one merge builds once (the kept two-start files show one rebuild and one silent start).
- The record is written by a temporary file and a rename (`the-record-and-the-claim...:145-184`),
  and it is not written when a build failed,
  so a failure is retried (`building...:432-439`).
- The refresh resolves a worktree to the main checkout,
  which is what the account's Pi settings name.
- Twelve of seventeen plugins are written by rename,
  shared chunks first and entries last (`atomic-output-dir.ts:135-183`).
- The Pi citations in the record check out against the installed 1.7.0:
  `loader.js:73`,
  `:61`,
  `:607-609`,
  `:619-635`,
  `pi-manifest.js:7-19`,
  `docs/extensions.md:211`,
  `:298`.
- The refresh is observed at work twice:
  `.cache/pi-plugin-built-files.json` was written at 04:25:03 (head `059db1f982`)
  and again at 05:27:31 (head `2234101507`),
  and each time all seventeen files carry the same second.
- The round correctly rejected committing the built files (`doc/decision/dist-in-git.md`),
  a symlink or pointer file,
  and an in-wrapper rebuild that needs a wrapper release.

## What I did not check, and why

- No build,
  test,
  Pi run or refresh task ran (hard limit),
  so no finding about the code path was reproduced,
  and the guard's load order,
  the `.path` unit's behaviour while the service runs,
  and the closure gate's soundness beyond the positive control are inferences.
- I did not read `~/.pi/agent/settings.json` (forbidden);
  only counts of matching lines:
  16 for `package/pi-plugin`,
  1 for `search-fetch/pi-plugin`,
  17 for `Monochromatic/package/`,
  1 for `current-time-context` or `spawn`.
  So I do not know the settings' order or whether the account's Pi loads from other places.
- I did not look at any `feed.jsonl` or Pi session file.
- I did not read the owner's interactive `PATH` (printing the environment is forbidden),
  so whether the owner's `git` is the wrapper is shown for this session and for `~/.local/bin/git` only.
- I did not run the by-hand task,
  so what it prints in the state of finding 9 is read from code.
- I did not check whether `/reload` re-reads built files (finding 15).
- I did not measure the jiti start cost of source loading,
  the in-process refresh cost,
  or the 17-way build at start.
- I did not check the upstream project's contribution rules or issues.
- I did not review the code for lint or style,
  only for what the questions rest on.
- The closure script counts folders,
  not modules;
  a plugin that imports a workspace package it does not declare would be
  missed (pnpm's strict `node_modules` makes that fail to resolve,
  which I did not verify here).
  The 24-hour counts are for one day,
  and a commit that touches only tests or docs inside a closure folder counts.
