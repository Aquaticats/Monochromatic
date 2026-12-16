# How generated files are applied by themselves (issue 6266)

Proposal of 2026-12-16 for the project's owner.
It is unapproved and non-final and nothing here counts as decided.
No owner acceptance is cited.
Checks ran in throwaway copies with their own homes and fixture times and ratios are fixture figures.

## What happens today
`file-enforcer` derives files from sources (`package/file-enforcer/cli/README.md`).
`CLAUDE.md` and `committed/gen.txt` are committed outputs while
`.claude/skills` and `.factory/skills` are gitignored local outputs
(`.gitignore:197` and `:199`) made by a `mirror` of `.agents/skills`
(`file-enforcer.config.jsonc:48-49`).

Nothing applies drift automatically here:
- `mise run sync:files` is `file-enforcer write` (`mise.toml:1947-1950`).
  No timer or hook runs it and `enter` is commented out (`mise.toml:64`).
  Only `prepare:pnpm:others:files` calls write (`mise.toml:1876-1878`).
- `file-enforcer watch` exists (`mise.toml:1956-1958`) but nothing starts it;
  its server starts on demand and exits when idle
  (`package/file-enforcer/cli/README.md`).
- The daily update calls `sync:files` in main
  (`package/monorepo-task/core-exec/src/daily-update-plan.ts:352-359`)
  and its timer is active (`systemctl --user` read-only query).
- The Git wrapper never calls `file-enforcer` (searched `package/git-policy/cli/src`).
- Claude's SessionStart hook `ccssh` is async
  (`.claude/settings.local.json:211-213`) and Pi `session_start` returns before
  `refresh-before-load` ends while the refresh runs in the plugin's checkout not the session's
  (`package/pi-plugin/refresh-before-load/src/index.ts:23`).
- `claude-cpu-watch` ticks every 2 seconds in main under a 256M unit
  (`package/claude-cpu-cap/daemon/systemd/claude-cpu-watch.service:17-23`).

Issue 6266 records sightings on 2026-11-07 and later 2026-11-11 and 2026-12-16.
In a throwaway copy `check --outputs local` exited 1 naming both mirrors and
a committed change made `check --outputs committed` exit 1 naming `committed/gen.txt`.
`write --outputs committed` exited 0 with `written: 0` and left stale mirrors
while `write --outputs local` wrote both.

## Owner's words on record
Issue 6266 body owner 2026-11-07:

> "The entire point of file-enforcer is auto manage drifted files and auto apply them."

Owner Git-wrapper constraint from issue 6266 body 2026-11-07,
recorded in `doc/decision/cli-git-zfs-boot-units-start-at-boot-and-the-reload-guard.md`
and guarded by `package/git-policy/cli/src/checking_the_source_tree_against_the_rules/no_start_at_login_tests.rs`:

> "Were you implying our wrapper or something in it auto starts itself on system startup or user login?
> It should never do that!
> Follow Bazel."
> "Systemd units are fine."

## Options
### 1. Git wrapper after a command that changed files
The wrapper would ask the worktree's `file-enforcer` server to run `write`
in the background after a file-changing Git command.
It covers every worktree and main and leaves configuration errors to the background run.
It gives up edits without a later Git command,
a background write racing the next command or commit,
and a clean merge whose stale generated file lands in the merge commit.
Forwarded commands replace the wrapper process
(`package/git-policy/cli/src/main.rs:45`) so this changes how they run.
Its condition must decide whether `git add` and `git commit` count
because a working-tree-only condition misses an edit then commit.
With a prototype that spawns `write` after a command:
- In a linked worktree an edit then trigger updated its mirrors and left main unchanged.
- A clean fast-forward merge then trigger updated mirrors and `committed/gen.txt` shown modified against `HEAD`.
- A conflicted merge trigger wrote markers into mirrors and `committed/gen.txt` while sources stayed unmerged.
- A truncated source then `git status` trigger wrote empty mirrors;
  a file-changing-only trigger skips status but `git add` mid-edit can see a half file.
- Invalid config gave exit 2 `config-syntax` and missing `config-missing` while Git exited 0.

Cost on the fixture in seven interleaved turns:
`git status` with detached trigger spawn divided by without one was 0.74 to 1.45;
spawn took 1.2 to 2.3 ms;
background write 11 to 27 ms warm or 61 ms cold;
all outputs ratio 0.99 to 1.84 (19 to 31 ms vs 17 to 20 ms committed-only).

### 2. Login user service watching the main checkout
A systemd user unit enabled at login would run `file-enforcer watch` in main.
It writes both output sides and applies about 203 ms after an edit.
A new worktree through the wrapper copies main's ignored state so starts current;
an existing linked worktree does not because an edit inside left its mirror stale.
It gives up safety during edits:
- Truncating a source and waiting 400 ms wrote empty mirrors and completing it restored them.
- A clean merge updated mirrors and `committed/gen.txt` shown modified against `HEAD`.
- A conflicted merge wrote markers into mirrors and `committed/gen.txt` while sources stayed unmerged.
- Missing config at start made watch exit 2 `config-missing` and invalid config emitted `config-syntax`
  but stayed alive and updated after the fix.
  Removing config emitted `config-unreadable` and recovered when restored.
  Without `Restart` the unit stays dead after that exit;
  I started no unit because the host service manager must not be asked to act.
- `watch --outputs committed` exited 2 `usage-error` so watch cannot pick one side.

Cost on the fixture in five interleaved turns against an identical copy without the watcher:
`git status` ratio 0.72 to 1.24 and source edit ratio 0.28 to 1.64 both under 0.5 ms noise;
startup 36 ms and latency 203 to 205 ms.

### 3. Same service started on demand
Option 2's watcher started by hand or another program not at login.
Same coverage hazards and costs while running.
It gives up availability after reboot crash or missing-config exit until started.
Watch was tested but login start was not due the service-manager rule.

### 4. Session-start hooks write the session's checkout
The existing Claude SessionStart hook and Pi `session_start` extension
could run `file-enforcer write` for the checkout a session starts in.
It covers every Claude and Pi worktree at start with no resident process
and leaves config errors to the hook child.
It gives up other tools' sessions and edits or merges during a long session until the next start.
It gives up a guarantee that the write finishes before skills are read
because Claude's hook is async and Pi returns before its child ends;
Pi's refresh path also refreshes main not the session's.
`.claude/settings.local.json` is ignored so a fresh clone has no hook;
new worktrees get it only through the wrapper's ignored-state copy.
On a throwaway copy a one-shot `write` from a linked worktree updated its mirrors and left main unchanged.
Invalid or missing config exited 2 with option 1 codes which an async hook can log without stopping the session;
a merge after the hook stayed stale until next write.
If hook starts a watcher it inherits option 2 results per worktree.
Cost in seven interleaved turns of a stand-in hook with detached write spawn vs same process without:
ratio 0.79 to 1.16.
Added spawn 1.2 to 2.3 ms and a synchronous write holds session start 20 to 30 ms warm or 61 ms cold.

## More programs that run anyway
The commit service runs one instance per worktree starting at first commit
and exits after three idle hours (`package/git-policy/cli/README.md`
and `service_server_batch_and_idle_limits.rs:78`).
It has an after-commit work queue that does not hold the commit (`service_work.rs`).
It could carry option 1's write without spawn per command but misses uncommitted edits
merges without commit conflict resolutions and stale generated files in landed commits.
Read in source not tried.

The daily update runs `sync:files` once a day on main
(`package/monorepo-task/core-exec/src/daily-update-plan.ts:352-359`);
it fails before that step if an earlier group fails;
it commits only owned dependency paths;
it cannot cover linked worktrees mid-session merges or a day's delay.

`claude-cpu-watch` as trigger is left out because extending a 2-second 256M CPU guard
from main ties generation to an unrelated service and still misses linked worktrees.

## Ranking
Option 1 > option 4 > option 2 > option 3.

Option 1 beats option 4 because it acts after commits merges and checkouts in every worktree during a session
while option 4 acts only at session start.
Option 4 beats option 2 because it runs in each worktree at session start
while option 2 covers only main misses existing linked worktrees and rewrites partial edits and conflict markers.
Option 2 beats option 3 because it restarts at login after reboot while option 3 stays off until started.
