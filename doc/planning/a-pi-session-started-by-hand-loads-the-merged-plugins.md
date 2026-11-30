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
  (`dist/core/extensions/loader.js:576-599`,
  the loop at `:584` and the awaited factory at `:536-546`;
  `:607-609` accepts a `.ts` entry).
  Measured:
  a first plugin whose factory slept 500 ms and rewrote the second plugin's built file
  delayed that import by the whole sleep,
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

### A. An extension loaded from source, first in the account's Pi settings

How it works:
a plugin folder whose `pi.extensions` names `./src/index.ts`,
so it has no built file and cannot go stale.
Its factory runs the driver's own refresh (`refresh-the-built-files-of-the-pi-plugins.ts`,
with `--quiet-when-current`) as a child Node process,
and Pi awaits that factory before importing the next plugin.
The factory registers a `session_start` handler that shows the refresh's line once the session exists.

What it installs for good:
one account file,
`~/.pi/agent/settings.json`,
with this repository's plugin folder as the FIRST entry of its `extensions` array.
The repository change is `package/pi-plugin/refresh-before-load`.

Window:
none for a Pi that starts after the entry is in place.
A Pi already running keeps what it loaded.

What a person sees:
one line in the session,
only when something was rebuilt or could not be,
for example `pi plugins: 1 of 17 built files … were older than main at … and were rebuilt … : rate-limit-fallback`.

What it breaks:
a start pays the refresh when a merge moved a source a bundle is made from,
which the driver measured at 3.03 s for all seventeen plugins,
and 72 to 101 ms when nothing moved.
If the entry is ever appended instead of kept first,
the plugin silently stops covering the window:
the plugins it would rebuild are already imported.
It also runs in every Pi on this machine,
including each run's,
where the launcher's refresh has already done the work.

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
and it rebuilds seventeen bundles after each of the moves that touch `package/`,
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

### Not offered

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
  A leaves no window at all and tells the person in the session,
  and it covers every way a Pi can start.
  B leaves a window of the refresh's own length,
  says nothing in a session,
  and watches one branch.
- B over C:
  both install the same two unit files,
  but B acts at the move itself and does nothing while `main` stands still,
  where C leaves up to a minute and wakes every minute.
- C over D:
  C covers every way a Pi starts,
  any process and any path,
  at the cost of the window.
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
  Its factory runs the refresh,
  and a `session_start` handler shows the line once.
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

Red then green,
in a disposable home with a throwaway Git checkout and a stand-in plugin whose built file was older than its source:
red,
the session ran the older file and said nothing;
green,
with the plugin first in the settings,
the session ran the rebuilt file and showed the refresh's line;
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

To check where the entry stands,
without changing anything:

```sh
mise run //package/pi-plugin/refresh-before-load:put-this-plugin-first-in-the-account-settings -- --check
```

## What is open

- Whether the entry is already in the account's settings:
  this round wrote nothing under `~/.pi`,
  so the answer is the owner's.
- A session that was already running keeps the code it loaded.
  Whether `/reload` re-reads a built file was not verified.
- The cost of the refresh in the main checkout itself was not measured:
  the fixture's no-op cost is 90 to 119 ms,
  and a refresh there would write to the main checkout,
  which a run may not do.
- The behaviour under `defaultProjectTrust` for a Pi a person starts was measured only through the trust store and `--approve`,
  not in the interactive TUI.
- This round could not run `pnpm install`,
  so the new package holds no dependency links of its own.
  Its tests ran against a sibling package's `node_modules`,
  symlinked in only for that,
  and that link is not committed:
  a normal install is what a later reader needs before running them.
- The refresh was not run against the main checkout by this round,
  because a refresh there writes there and a run may not.
  What the plugin's cost is in that checkout is therefore the fixture's figure,
  not a measurement of the account's.

## The question for the owner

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
> A session that is already running keeps the code it loaded under every option.
>
> Option A,
> install the plugin (recommended).
> How it works:
> a plugin loaded from TypeScript source,
> so it has no built file and cannot go stale;
> Pi waits for its start-up work before it loads the next plugin,
> and that work is the same refresh a run's start does.
> It stores for good:
> the plugin folder is already in the repository;
> the step installs it as the FIRST entry of the extension list
> in `~/.pi/agent/settings.json`,
> and `--remove` takes it out again.
> It gives up:
> a start pays the refresh when a merge moved something a plugin is built from (3.03 s for all seventeen),
> and nothing at all otherwise;
> and if the entry is ever appended rather than kept first,
> the plugin silently stops helping.
> Example:
> at 10:00:30 you type `pi`;
> the session says "rebuilt:
> rate-limit-fallback" and runs the merged code.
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
> the launcher prints "rebuilt:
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
> A leaves no window and tells you in the session,
> and covers every way a Pi starts;
> B leaves a few seconds and says nothing,
> and watches one branch.
> B over C:
> same install,
> but B acts at the move itself and is idle while `main` stands still,
> where C leaves a minute and wakes every minute.
> C over D:
> C covers every way a Pi starts;
> D misses a path typed in full,
> an editor,
> or a script.
> D over E:
> D covers a typed `pi` and prints a line;
> E covers nothing.
> Both A and B,
> in that order,
> is also available.
