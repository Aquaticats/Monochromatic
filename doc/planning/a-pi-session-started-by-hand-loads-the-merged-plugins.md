# A Pi session a person starts by hand loads the merged plugins

Written 2026-11-30T06:05:00-05:00 by the round that measured it.
Unapproved and non-final;
the owner declares completion.
What is done,
checked and open is stated at the end,
and the question for the owner is the last section.

## The window

Pi loads each of this repository's plugins from a built file in the main checkout,
and Git ignores those files (`doc/troubleshooting/a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds.md`).
A run's start brings them up to the main checkout's commit (`package/pi-shared/subagent-driver`,
"The built files Pi loads").
A session a person starts by typing `pi` does not:
merge a fix at 10:00:00,
type `pi` at 10:00:30,
and that session runs the code from before the merge and prints nothing about it.

Example of the thing to be fixed,
in one command,
from the control this round ran in a disposable home:
a stand-in plugin's built file held `FIRST`,
its source said `THIRD`,
and

```text
standin-version: FIRST
```

was the whole of what the session said.

## What Pi does at start, measured

Installed `@earendil-works/pi-coding-agent` 1.7.0,
a disposable home with made-up settings,
stand-in plugins writing millisecond lines,
and no request to a model provider.

- Pi imports one extension after another and awaits each factory before importing the next
  (`docs/extensions.md:213`:
  "If the factory returns a `Promise`,
  Pi awaits it before continuing startup";
  `dist/core/extensions/loader.js:576-599`,
  the loop at `:584` and the awaited factory at `:536-546`;
  `:607-609` accepts a `.ts` entry).
  No document of Pi's defines the order across settings keys;
  the order this page uses is the one measured below and read from `package-manager.js:77-85`.
  Measured:
  a first plugin whose factory slept 500 ms,
  rewrote the second plugin's built file,
  and slept 500 ms more delayed that import by the whole second,
  and the second plugin read the rewritten file.
- A factory has no UI:
  `pi.ui` was `undefined` inside it.
  From a `session_start` handler the context has `notify`,
  and RPC mode answered with an `extension_ui_request` naming the message.
- Settings entries import before a folder auto-discovered in `<agent dir>/extensions/`
  (`package-manager.js:77-85`),
  which is the opposite of what the 2026-11-30 gate read inferred.
- A plugin in this repository's own `.pi/extensions/` imports first only when the session starts already trusted.
  Trusted by `--approve`,
  it ran before every settings plugin and its rebuild landed.
  Trusted by the trust store alone,
  every settings plugin was imported first,
  because Pi runs a bootstrap pass over the user-scope extensions while the project is still untrusted
  (`dist/core/resource-loader.js:365-371`,
  `:570-584`).

## Candidates

### A. An extension loaded from source, in the account's Pi settings

How it works,
as built after the owner's answer of 2026-11-30:
a plugin folder whose `pi.extensions` names `./src/index.ts`,
so it has no built file and cannot go stale.
Its factory returns at once,
so no Pi start waits for it (`docs/extensions.md:213`).
On the session's `session_start` it starts the driver's own refresh
(`refresh-the-built-files-of-the-pi-plugins.ts`,
with `--quiet-when-current`) in a child Node process,
in the checkout this plugin was loaded from whatever folder Pi was started in,
and returns before the refresh answers.
When the refresh rebuilt a file it shows the refresh's line with one sentence of its own about what the session keeps,
and asks the session to reload its extensions through a command of its own that calls `ctx.reload()`,
sent once the agent is idle (`agent_settled`),
because Pi cannot reload while the agent runs.
When nothing was rebuilt,
nothing is shown and nothing reloads;
a refusal is shown once,
as a warning.

What it installs for good:
one account file,
`~/.pi/agent/settings.json`,
with this repository's plugin folder as an entry of its `extensions` list.
Today that list does not exist:
the account's settings name this repository's eighteen plugin folders under `packages` and hold no `extensions` key
(counted on 2026-11-30),
so the entry is the only one in a new `extensions` list.
By Pi 1.7.0's source an `extensions` entry is loaded before a `packages` entry
(`package-manager.js:77-85`),
which is why the entry goes there and not into `packages`.
The repository change is `package/pi-plugin/refresh-before-load`.

Window:
a session that is reloaded keeps the code it imported.
Measured on Pi 1.7.0:
a reload re-evaluates a TypeScript extension but does not import a built `.mjs` again,
so the session that rebuilt a file runs the older code until Pi is started again,
and the next Pi start runs the rebuilt file.
Its line says so.

What a person sees:
one line in the session when a file was rebuilt (the refresh's own,
plus what this session keeps),
one line when the refresh refused,
and nothing at all when every built file was current.
The refresh's line reads,
in the account's shape and measured on 2026-11-30:

```text
pi plugins: 1 of 1 built files in <checkout> were older than main at <commit> and were rebuilt, so this start loads them: package/pi-plugin/standin
```

What it breaks:
a start pays one extra Node process that reads a record and says nothing,
and the rebuild when one is owed.
Measured 2026-11-30 in four interleaved rounds,
from the spawn of Pi to the answer of its first RPC command:
1.03 to 1.40 of the control for a start with nothing to rebuild,
and 1.00 to 1.12 for a start that rebuilt one bundle,
against a control arm whose own round-to-round spread is 1.07,
so no added wait is resolved at this host's noise;
the refresh's line arrives 309 to 332 ms after the start,
always after that answer.
The rebuild itself is the driver's own work,
about 3 s for all eighteen bundles by the driver's record.
It also runs in every Pi on this machine,
including each run's,
where the launcher's refresh has already done the work:
measured with the driver itself,
nothing to rebuild and a rebuild landing inside the first turn both answered the first prompt,
kept both turns and the one tool call,
and ended `idle` with Pi exit 0.

### B. A user `.path` unit watching the branch's reflog

How it works:
`PathChanged=/home/user/Monochromatic/.git/logs/refs/heads/main`,
a file Git appends to at every move of `main`,
starting a oneshot service that runs the same refresh command.
Refs here are file-backed (no `reftable` folder),
and the reflog was last written by the merge that moved `main`.

What it installs for good:
two unit files in `~/.config/systemd/user`,
installed by a repository task as `toolchain:timer:install` installs the daily update.

Window:
the refresh's own length after each move,
a few seconds,
during which a session started at that moment loads the old file.

What a person sees:
nothing.
The unit's output goes to the journal,
not to a session.

What it breaks:
nothing in a session;
it runs about as often as `main` moves (241 times in one day,
measured by the gate read),
and what systemd does with a move that arrives while the service runs is not documented,
so the service must re-read `HEAD`
before it ends.
Its syntax was checked with `systemd-analyze --user verify`,
which answered clean.

### C. A user timer every minute

How it works:
the same service,
started by a `OnCalendar` timer.

What it installs for good:
the same two unit files.

Window:
up to a minute,
plus the refresh.

What a person sees:
nothing.

What it breaks:
nothing,
but it wakes every minute whether or not `main` moved,
and it rebuilds eighteen bundles after each of the moves that touch `package/`,
which the gate read measured at 110 of 241 a day.

### D. A `pi` launcher earlier on `PATH`

How it works:
a launcher named `pi` runs the refresh,
prints what changed,
and then starts the real `pi`.

What it installs for good:
the launcher and the `PATH` line that puts it first.
The repository already does this for `git`,
`cargo`,
`pnpm`,
`mpm` and the search tools.

Window:
none for the launches it sees.

What a person sees:
the line on the terminal before Pi takes it over.

What it breaks:
it covers only launches that find `pi` through that folder.
A path typed in full,
an editor,
or a script naming the binary skips it,
and `type -a pi` in a session lists 23 launchers of this repository's packages,
so there is no single `pi` to shadow.

### E. Nothing

How it works:
no change.

What it installs for good:
nothing.

Window:
until a run starts or someone runs `mise run //package/pi-shared/subagent-driver:refresh-pi-plugins` by hand.

What a person sees:
nothing,
which is the problem.

What it breaks:
nothing,
and it gives up the guarantee for a hand-started session.

### Placements and options not offered

- The repository's own `.pi/extensions/` as the only placement.
  It needs no account change and covers a `pi` typed in the repository,
  and it was measured:
  it loads before the settings entries only when the session starts already trusted
  (`dist/core/resource-loader.js:365-371,:570-584`),
  so with `defaultProjectTrust: "ask"` and the trust store alone it loaded after them.
  Under the design built here the position in the list no longer decides whether a session runs the rebuilt code,
  because a rebuild reaches no session that already imported a file,
  so the account entry is kept for the reach it has rather than for the order.
- A Git hook.
  This repository's `git` is its own wrapper,
  and `package/git-policy/cli/README.md:331-361` says it "supports no external hook program":
  every real Git it starts runs with `-c core.hooksPath=/dev/null/cli-git-no-hooks` and every hook event disabled,
  and "there is no setting that brings a hook back".
  `README.md:4897` says of the wrapper's own merge that "no hook runs around it at all",
  and the lines after it name `post-merge`;
  `README.md:1334` says `post-checkout` "runs on no rung".
  `.git/hooks` already holds the four shims `git lfs install` writes.
  A hook cannot fire here.
- Filing a Pi fix upstream.
  It needs a decision of its own,
  and it would not close this window now:
  a running session keeps what it loaded.

## Ranking

A > B > C > D > E,
by what each gives a person who types `pi` after a merge.

- A over B:
  A tells the person in the session what was rebuilt and that this session keeps the code it imported,
  and it needs no unit;
  B leaves a window of the refresh's own length,
  says nothing in a session,
  and watches one branch.
  Both reach only a repository whose plugins they rebuild:
  A rebuilds the checkout it is loaded from,
  which is this repository whichever folder Pi starts in,
  and B rebuilds the main checkout.
- B over C:
  both install the same two unit files,
  but B acts at the move itself and does nothing while `main` stands still,
  where C leaves up to a minute and wakes every minute.
- C over D:
  C covers every way a Pi starts,
  any process and any path,
  at the cost of the window and of saying nothing in a session,
  where A says what it did.
  D has no window for the launches it sees,
  and misses a path typed in full,
  an editor,
  or a script naming the binary.
- D over E:
  D covers a typed `pi` and prints a line;
  E covers nothing and says nothing.

Ranked on delivery,
not on the work each takes.

## What is built

`package/pi-plugin/refresh-before-load`:

- `src/index.ts` is the extension entry,
  loaded from source.
  Its factory returns at once;
  a `session_start` handler starts the refresh,
  shows what it answered,
  and a command of its own reloads the session once the agent is idle.
- `src/refreshing-the-pi-plugins-before-pi-loads-them.ts` resolves and starts the driver's refresh and turns its words into lines.
- `src/the-first-extension-of-the-pi-settings.ts` reads,
  writes and rewrites the one settings list,
  through a temporary file and a rename.
- `src/put-this-plugin-first-in-the-account-settings.ts` is the one step a person takes:
  `--install`,
  `--remove` or `--check`.
- `src/index.unit.test.ts` covers the lot.
  It declares no build task and imports its own source on purpose:
  Pi loads those very files,
  so a test of a built copy would prove nothing.

The driver's by-hand entry gained `--quiet-when-current`,
which says nothing when every built file is current.

The control,
red then green,
in a disposable home with a throwaway Git checkout whose settings have the account's shape
(the stand-in plugin under `packages`,
this plugin under `extensions`),
and a stand-in plugin whose built file was older than its source,
all of it run with the final source of this package and recorded in
`a-pi-session-started-by-hand-loads-the-merged-plugins.evidence/`:

- red,
  with no `extensions` key:
  `pi --help` printed `standin-module: OLDER`,
  the word of the built file,
  while the committed source said `FIFTH`,
  and nothing said so;
  the built file and the refresh's record were unchanged afterwards.
- a refusal,
  with this plugin loaded and the checkout's working tree holding changes:
  the session showed the driver's own line as a warning,
  `pi plugins: the working tree of <checkout> holds 2 changed path(s) under package, … so nothing was rebuilt …`,
  once,
  and nothing reloaded.
- green,
  the same state with the working tree clean:
  the session showed the refresh's line and this plugin's sentence,
  and the reload ran (the stand-in's `session_start` fired again with reason `reload`,
  and its module was not evaluated again).
- the next start,
  with nothing to rebuild:
  `standin-module: FIFTH` and nothing about a refresh.

The earlier round's control,
with the plugin's factory doing the rebuild,
is kept in its own report:
listed first,
the session ran the rebuilt file;
listed last,
the refresh ran and the session still ran the older file.
The command's `--check` answered not-first and exited non-zero,
`--install` moved the entry to the front and kept the rest of the file,
and `--remove` took it out again.

## The one step, and its undo

```sh
mise run //package/pi-plugin/refresh-before-load:put-this-plugin-first-in-the-account-settings -- --install
```

What it changes:
the `extensions` array of `~/.pi/agent/settings.json` (or of the folder `PI_CODING_AGENT_DIR` names).
It puts `/home/user/Monochromatic/package/pi-plugin/refresh-before-load` first and drops any earlier copy of that same path,
so every other entry keeps its order.
It writes through `settings.json.refresh-before-load.tmp` and a rename.
It prints the path and the count,
never the file's contents.

Undo:

```sh
mise run //package/pi-plugin/refresh-before-load:put-this-plugin-first-in-the-account-settings -- --remove
```

What it costs once:
the file is rewritten as JSON with two-space indentation,
so a hand-made layout elsewhere in it may change once.
The keys and values are kept as they were,
and a file that cannot be read is refused rather than overwritten.
The writer is this package's own (`src/the-first-extension-of-the-pi-settings.ts`),
not Pi's:
it writes through `settings.json.refresh-before-load.tmp` and a rename,
and whether a running Pi and this writer can overwrite each other's change was not examined.
`--remove` for an account that had no `extensions` key leaves `"extensions": []` behind.

To check where the entry stands,
without changing anything:

```sh
mise run //package/pi-plugin/refresh-before-load:put-this-plugin-first-in-the-account-settings -- --check
```

## What is open

- Whether the entry is already in the account's settings:
  counted on 2026-11-30,
  the file holds no `extensions` key and no entry for this plugin,
  and it names this repository's eighteen plugin folders under `packages`.
  The install itself is the briefing session's to run after this branch merges.
- A session that was already running,
  or reloaded,
  keeps the code it imported,
  and on Pi 1.7.0 a reload does not import a built `.mjs` again,
  measured by the package's own probe and written up in its `README.md`.
  A later Pi release may change that,
  and nothing here would know.
- The cost of the refresh in the main checkout itself was not measured:
  the fixture's arms are 223 to 322 ms to the first answer,
  and a refresh there would write to the main checkout,
  which a run may not do.
- The behaviour under `defaultProjectTrust` for a Pi a person starts was measured only through the trust store and `--approve`,
  not in the interactive TUI.
- The package's dependency links:
  `package/pi-plugin/refresh-before-load/node_modules/@monochromatic-dev` holds the links the worktree's install made
  (`caught-value-core`,
  `test-harness-core`),
  and Pi cannot load the plugin without the link to `caught-value-core`.
  A reader who installs this worktree needs a normal install before either the tests or Pi run.
- No driven run of the driver was made against the main checkout,
  because a refresh there writes there and a run may not.
  The driven-run arms were made in the fixture checkout with a stand-in model endpoint.

## The question for the owner

Asked on 2026-11-30 and answered the same day;
the answer and the design it settles are under "What was decided and built,
2026-11-30T15:11:57-05:00" at the end of this page.
The question is kept as it was put,
with the facts the gate read corrected:

> Pi loads each of this repository's plugins from a built file in the main checkout,
> and only a run's start rebuilds it.
> Merge a fix at 10:00:00,
> type `pi` at 10:00:30,
> and that session runs the code from before your merge and prints nothing about it.
> Should the plugin that closes this be installed?
>
> A Git hook cannot do it here:
> this repository's `git` runs every Git with hooks switched off.
> A Pi fix upstream is a longer project and would not close the window now.
> A session that is already running keeps the code it loaded under every option,
> and on Pi 1.7.0 so does a session that is reloaded.
>
> Option A,
> install the plugin (recommended).
> How it works:
> a plugin loaded from TypeScript source,
> so it has no built file and cannot go stale;
> its start-up function returns at once,
> and on the session's `session_start` it starts the same refresh a run's start does,
> in the checkout it was loaded from,
> whatever folder you started Pi in.
> When the refresh rebuilt a file the session says so and reloads its extensions;
> when it did not,
> the session says nothing.
> It stores for good:
> the plugin folder is already in the repository;
> the step adds it to the extension list in `~/.pi/agent/settings.json`,
> and `--remove` takes it out again.
> It gives up:
> one extra Node process at every start (1.03 to 1.40 of a start without it,
> against that arm's own 1.07 spread),
> and the rebuild when one is owed (about 3 s for all eighteen bundles by the driver's record);
> a session that is reloaded keeps the code it imported,
> so the rebuilt files are what the next Pi start loads;
> and it reaches only the checkout it is loaded from,
> which is this repository whichever folder Pi starts in.
>
> Option B,
> a user unit that runs the refresh whenever `main` moves.
> How it works:
> a `.path` unit watches `.git/logs/refs/heads/main`,
> a file Git appends to at every move,
> and starts a service.
> It stores for good:
> two unit files in `~/.config/systemd/user`,
> installed by a repository task.
> It gives up:
> a window of the refresh's own length,
> a few seconds,
> after each move,
> during which a session loads the old file;
> nothing is shown in a session;
> and it runs whenever `main` moves,
> about 240 times a day.
> Example:
> you merge at 10:00:00;
> the file is rebuilt by about 10:00:03;
> a `pi` at 10:00:01 may still load the old one.
>
> Option C,
> a user timer every minute.
> How it works:
> the same service,
> started by a timer.
> It stores for good:
> the same two unit files.
> It gives up:
> up to a minute of window,
> and a wake-up every minute whether or not `main` moved.
> Example:
> merge at 10:00:00,
> timer ticks at 10:00:40,
> `pi` at 10:00:20 loads the old file.
>
> Option D,
> a `pi` launcher earlier on `PATH`.
> How it works:
> a launcher named `pi` runs the refresh,
> prints what changed,
> then starts the real `pi`.
> It stores for good:
> the launcher and the `PATH` line that puts it first.
> It gives up:
> it covers only launches that find `pi` through it,
> not a path typed in full,
> an editor,
> or a script.
> Example:
> you type `pi`;
> the launcher prints "pi plugins:
> 1 of 18 built files in /home/user/Monochromatic were older than main at <commit> and were rebuilt,
> so this start loads them:
> rate-limit-fallback" and starts Pi.
>
> Option E,
> nothing.
> How it works:
> no change.
> It stores for good:
> nothing.
> It gives up:
> a hand-started session loads the older file and nothing tells you.
> Example:
> you merge at 10:00:00 and type `pi` at 10:00:30;
> if no run started since,
> it loads what the last run's start left.
>
> Ranking:
> A > B > C > D > E,
> by what each gives a session you start by hand.
> A over B:
> A tells you in the session what it rebuilt and that this session keeps the code it imported,
> and needs no unit;
> B leaves a few seconds,
> says nothing,
> and watches one branch.
> Both rebuild the main checkout,
> so neither reaches a Pi started in another repository.
> B over C:
> same install,
> but B acts at the move itself and is idle while `main` stands still,
> where C leaves a minute and wakes every minute.
> C over D:
> C covers every way a Pi starts and says nothing in a session;
> D misses a path typed in full,
> an editor,
> or a script.
> D over E:
> D covers a typed `pi` and prints a line;
> E covers nothing.
> Both A and B,
> in that order,
> is also available.

## What was decided and built, 2026-11-30T15:11:57-05:00

Unapproved and non-final;
the owner declares completion.
Written 2026-11-30 from the owner's answers in the question tool and from what this round measured and changed.

The owner answered the question above with:

> Yes,
> after two checks,
> but it doesn't have to delay Pi start.
> Use hooks.

and,
asked which hooks were meant,
chose "Pi's own events (Recommended)".
The answers are in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The plugin that refreshes Pi's built plugin files".

The two checks were the reach of the plugin and a control run in the account's own settings shape.
Both are done:

- Reach:
  the refresh now runs in the checkout this plugin was loaded from,
  read from the plugin's own URL,
  never in the folder Pi was started in.
  The old code handed the child `process.cwd()` while a comment above it said the opposite.
- The control,
  in the account's shape (a stand-in plugin under `packages`,
  this plugin under `extensions`):
  red and green,
  both kept in `a-pi-session-started-by-hand-loads-the-merged-plugins.evidence/`.

What was built,
event by event:

- **The factory** starts nothing and returns at once (`docs/extensions.md:213`:
  Pi awaits a promise a factory returns).
- **`session_start`** starts the driver's refresh in a child process and returns before it answers
  (Pi awaits a handler's returned promise too,
  `dist/core/extensions/runner.js`,
  the `await handler(event, ctx)` of `emit`).
- **The answer**:
  nothing rebuilt means nothing shown and nothing reloaded;
  a rebuilt file shows the refresh's own line and one sentence of this plugin's about what the session keeps,
  and asks for a reload;
  a refusal is shown once,
  as a warning,
  and reloads nothing.
- **The reload** is a command of this plugin's own that calls `ctx.reload()`,
  sent with `pi.sendUserMessage('/refresh-before-load-reload', { expandPromptTemplates: true })`
  once the agent is idle:
  at once when it already is,
  and from `agent_settled` when it is not.
- **The reload's own `session_start`** is the one reason that starts no refresh,
  which is the loop guard,
  and a test drives both reasons and fails when the guard is taken out.

What was measured,
and what it changes:

- **A reload does not bring a rebuilt bundle into the session that rebuilt it.**
  On Pi 1.7.0 a TypeScript extension is evaluated again by a reload and a built `.mjs` is not:
  its factory runs again from the module Pi had already imported.
  So the session that rebuilt a file keeps its code until Pi is started again,
  and the next start runs the rebuilt file.
  This is why the plugin's second sentence exists,
  and why this page no longer says a rebuild closes the window for the session
  that caused it.
- **A start pays no wait that this host can resolve.**
  Four interleaved rounds,
  timed from the spawn of Pi to the answer of its first RPC command:
  1.03 to 1.40 of the control for a start with nothing to rebuild,
  1.00 to 1.12 for one that rebuilt a bundle,
  against a control arm whose own spread is 1.07;
  the refresh's line arrives 309 to 332 ms after that answer.
- **A driven run loses nothing.**
  With the driver itself and a stand-in model endpoint:
  nothing to rebuild and a rebuild landing inside the first turn both answered the first prompt,
  kept both turns and the one tool call,
  and ended `idle` with Pi exit 0;
  with the session left up after it settled,
  the reload ran inside it,
  the reload command never appeared in the session file,
  so no model saw it.

What is still other rounds' work,
as the owner's answer says:

- the `.path` unit that rebuilds at each move of `main`;
- installing the entry into the account's settings,
  which the briefing session runs after this branch merges.

One thing this page once counted there is done:
the plugin bundles that were written in place are renamed into place,
for both of the shared rolldown config's families,
on `main` since its merge of 2026-11-30
(`package/config/rolldown/src/atomic-output-dir.ts`),
so a Pi that loads a plugin while a refresh writes it reads one whole file.

Evidence:
`a-pi-session-started-by-hand-loads-the-merged-plugins.evidence/` beside this page,
holding the red,
green and refusal runs,
the reload probe,
the start-cost arms and the driven-run logs.
