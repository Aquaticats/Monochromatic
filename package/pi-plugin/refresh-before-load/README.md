# The Pi plugins of this repository, and the refresh that keeps what Pi loads current

## The window this package closes

Pi loads every plugin of this repository from a **built** file under its `dist/`,
and Git ignores those files.
Only a run's start rebuilds them (`package/pi-shared/subagent-driver`,
"The built files Pi loads").
So a session started by typing `pi` loads whatever the last run's start left behind:
merge a fix to a plugin at 10:00:00,
type `pi` at 10:00:30,
and that session runs the code from before the merge and prints nothing about it.

`package/pi-plugin/refresh-before-load` is a Pi extension whose entry is TypeScript source,
so it has no built file and cannot itself go stale.
It starts the driver's own refresh from the session's `session_start`,
in a child process,
and returns at once,
so no Pi start waits for a build.
When the refresh rebuilt a file it says so in the session,
with one sentence of its own about what this session keeps,
and asks Pi to reload the session's extensions.
When nothing was rebuilt it says nothing and reloads nothing,
and a refresh that refused says so once,
as a warning.

What that buys,
measured (see "What a reload does,
measured"):

- the first Pi start after a merge rebuilds the files,
  so the **next** Pi start runs them,
  including every Pi a driver starts;
- the session that rebuilt them says what it rebuilt,
  and that it still runs the code it imported;
- nothing waits:
  the person's start is answered before the refresh ends.

## What Pi does at start, measured

Measured 2026-11-30 in a disposable home under `~/temp/agent/`,
with the installed `@earendil-works/pi-coding-agent` 1.7.0
(`package/agent-harness-shared/advisor/node_modules/.bin/pi`),
a made-up `settings.json` naming stand-in plugins,
and `--mode rpc --offline --no-session` or `--help`.
No request reached a model provider.

- **Pi awaits a factory that returns a promise,
  before it continues starting.**
  `docs/extensions.md:213`:
  "If the factory returns a `Promise`,
  Pi awaits it before continuing startup."
  `dist/core/extensions/loader.js:576-599` loads one extension after another,
  `:536-546` awaits `factory(load.api)`,
  and `:607-609` accepts a `.ts` entry.
  Measured:
  a first plugin whose factory slept 500 ms,
  rewrote the second plugin's built file,
  and slept 500 ms more delayed the second plugin's import by the whole second.
  That is why this plugin's factory returns at once.
- **Pi awaits what a handler returns too.**
  `dist/core/extensions/runner.js`,
  the `await handler(event, ctx)` of `emit`:
  a `session_start` handler that awaited a build would hold the session's start the same way.
  So the handler starts the work and returns;
  the answer arrives when it arrives.
- **A factory has no UI;
  a `session_start` handler has one.**
  Measured:
  `pi.ui` was `undefined` inside the factory,
  while the context of a `session_start` handler had a `notify` function,
  and the RPC run answered with
  `{"type":"extension_ui_request","id":"…","method":"notify","message":"…","notifyType":"info"}`.
- **Only a command context can reload,
  and Pi cannot reload while the agent is running.**
  `docs/extensions.md`,
  "ctx.reload()":
  "Tools run with `ExtensionToolContext`,
  not `ExtensionCommandContext`,
  so they cannot call `ctx.reload()`,
  and Pi cannot reload
  while the agent is running … run the command from `agent_settled`".
  Measured:
  a prompt of `/reload` sent over RPC reached the model as an ordinary user message,
  because Pi's own slash commands are the client's;
  an extension's own command,
  sent with `pi.sendUserMessage('/its-name', { expandPromptTemplates: true })`,
  was handled as a command and no model request followed it.
- **A settings entry imports before an auto-discovered folder and before a package.**
  `package-manager.js:77-85` ranks a settings `extensions` entry 2,
  a user auto-discovered folder 3,
  and a package's own resources 4.
  Measured in the account's shape,
  with this plugin under `extensions` and a stand-in plugin under `packages`:
  this plugin's factory ran first,
  and the stand-in plugin's module was imported from its built file afterwards.
- **A plugin in the repository's own `.pi/extensions/` loads first only when the session starts already trusted.**
  It ranks 0 (`package-manager.js:77-85`),
  but with `defaultProjectTrust: "ask"` Pi loads the user-scope extensions first,
  in a bootstrap pass taken while the project is still untrusted
  (`dist/core/resource-loader.js:365-371,376-380,570-584`),
  and imports the project's extensions after them.
  Measured,
  in alternating arms:
  trusted by `trust.json` alone,
  the settings plugin ran first;
  trusted by `--approve`,
  the project's plugin ran first.
- **A Pi with no credentials loads every extension and exits zero.**
  The disposable home had no `auth.json`;
  Pi printed a warning on its standard error and still imported every extension.

## What a reload does, measured

Measured 2026-11-30 in the same disposable home,
with a probe extension that only registers a command calling `ctx.reload()`,
and a stand-in plugin whose built `.mjs` was rewritten behind the running session.
Each module recorded,
in a log file,
when it was evaluated and when its `session_start` factory ran.

```text
1796072012835 module-evaluated: probe-extension (.ts, under extensions)
1796072012837 session-start: probe-extension (.ts, under extensions) (reload) factory-ran
1796072012838 session-start: standin (.mjs, under packages) BEFORE (reload) factory-ran
```

The probe's TypeScript module was evaluated again by the reload.
The built `.mjs` was not:
its factory ran again from the module Pi had already imported,
so the session kept the code it had.
The same held with that `.mjs` named directly as an `extensions` entry,
so the settings key is not what decides it.

The line where Pi's source explains it:
`dist/core/extensions/loader.js:492-495`,
where `loadExtensionModule` serves a cached factory while `isCurrentCacheToken` holds,
so the module is not imported again,
and the cache keeps the factory it built from the bytes it read first.
`docs/extensions.md` promises only that `ctx.reload()` runs "the same reload flow as `/reload`";
nothing in it says a changed built file is read again.

What follows for this repository:
every plugin of it is a built `.mjs`,
so a reload does not bring a rebuilt file into the session that rebuilt it.
A Pi **started after** the rebuild loads it,
which is what the plugin's second line tells the person.
The plugin still sends the reload,
because the owner's answer of 2026-11-30 asks for it and a later Pi may import the module again;
the test in `src/index.unit.test.ts` covers the command and the loop guard either way.

## The context a late answer uses

Pi invalidates an extension context on reload,
session replacement and disposal,
so a captured context or `pi` API throws
`This extension ctx is stale after session replacement or reload`
when a background answer uses it afterwards
(`dist/core/extensions/runner.js:489`,
and `dist/core/agent-session.js:1087-1098` for disposal).
The plugin therefore keeps the fresh context and API Pi hands over
on every `session_start` and `agent_settled`,
and forgets them on `session_shutdown`,
which Pi emits before it invalidates the runtime.
A refresh or local file write that finishes while the session lives
shows its line on that fresh context;
one that finishes after the session was torn down
drops its answer instead of touching the stale one.
In `--print` mode Pi disposes the session after the answer,
so a rebuild that finishes afterwards exits cleanly with no stale-context error;
in RPC mode a reload hands a fresh context to the next `session_start`,
which a pending answer uses.

## The local generated files of the session's checkout

The plugin's `session_start` handler also runs `file-enforcer write --outputs local` once for the checkout the session
opened in,
taken from the session context's `cwd`,
walked up to the nearest folder holding both `.git` and
`file-enforcer.config.jsonc`.
A folder that is no such checkout,
and a repository whose root holds no config,
get
nothing and no message.
A session confined to a linked worktree writes in that worktree alone,
because the walk stops
at the worktree's own `.git` file.
`--outputs local` keeps committed outputs out of what this writes.

The write starts in the background like the plugin refresh and the handler returns before it answers,
so the start
does not wait.
Its warning uses the live session context too,
so a write that finishes after a session replacement warns the fresh session,
and one that finishes after shutdown shows nothing.
A configuration that cannot be read,
a missing `file-enforcer` program and a write that fails each
show one warning line in the session through `context.ui.notify`,
naming the checkout and the first diagnostic.
A healthy run shows nothing.

Measured in a disposable fixture checkout with a stand-in model endpoint and the installed Pi 1.10.0:
with the
plugin the first answer of both rounds read the old copy and the second answer read the new one,
while without the
plugin every answer of both rounds read the old copy;
with a planted two-second delay in front of `file-enforcer`,
the answers read the old copy through the third turn and the new one at the fourth.
The turns are counts of real host
turns;
the write was the real `file-enforcer` 0.1.4-alpha.3 on the fixture.

## Where this plugin has to sit

It has to be **loaded** in the session,
which any of these does:

- **an entry of `extensions` in the account's settings** (`~/.pi/agent/settings.json`,
  or the folder `PI_CODING_AGENT_DIR` names),
  which is what
  `pants --no-pantsd export-codegen //package/pi-plugin/refresh-before-load:put-this-plugin-first-in-the-account-settings` installs.
  That target runs in the workspace environment and passes `--install`,
  so the entry names the checkout path rather than a Pants sandbox path.
  The entry script's `--remove` takes the entry out,
  and its `--check` says where it stands and changes nothing;
  run it directly with
  `node package/pi-plugin/refresh-before-load/src/put-this-plugin-first-in-the-account-settings.ts --check`,
  because a Pants `adhoc_tool` takes fixed arguments.
- **a folder in this repository's `.pi/extensions/`**,
  which needs no account change and depends on the repository starting trusted.

Position within the list no longer decides whether a session runs the rebuilt code:
a rebuild cannot reach a session that has already imported a file,
whichever plugin of the list this one is.
The install task still puts the entry **first**,
and that is the shape this package was measured in;
it also costs nothing and keeps the order right on a Pi release that does re-read a built file.

A session that was already running keeps the code it loaded,
and so does a Pi session that is reloaded,
until Pi is started again.

## What a start pays

The refresh runs as its own Node process,
`src/refresh-the-built-files-of-the-pi-plugins.ts` of the driver,
with `--quiet-when-current`,
started after the session exists.
Measured 2026-11-30 in the fixture checkout,
four rounds of three arms interleaved in one host,
each arm timed from the spawn of Pi to the answer of its first RPC command
(the moment a driver's own start counts as ready):

```text
round arm     milliseconds_to_first_answer   milliseconds_to_the_refresh_line
1     control 229.1                          none
1     current 321.6                          none
1     rebuild 257.5                          331.9
2     control 226.2                          none
2     current 235.0                          none
2     rebuild 234.1                          309.4
3     control 239.1                          none
3     current 246.3                          none
3     rebuild 238.3                          314.3
4     control 223.5                          none
4     current 235.1                          none
4     rebuild 234.9                          308.7
```

`control` is a Pi with the account's shape and no `extensions` entry,
`current` is a Pi with this plugin whose built files were already current,
and `rebuild` is a Pi with this plugin and one built file older than the checkout.
The ratios to the control of the same round are 1.03 to 1.40 for `current` and 1.00 to 1.12 for `rebuild`,
while the control arm's own round-to-round spread is 1.07:
no added wait is resolved at this host's noise.
The refresh's own line arrives 309 to 332 ms after the start,
always after the first answer,
so nothing of the rebuild sits on the start's path.

When the refresh does build,
it is the driver's own work:
its record measured the whole set of eighteen bundles at about 3 s,
and a `rebuild` arm here built one stand-in bundle in under a second.
A refresh that cannot run,
and a refresh that exits non-zero without a word,
are shown as a warning in the session,
and Pi loads the plugins it was going to load either way.

## What a driven run pays

A driver starts a Pi over RPC and sends its first prompt as soon as Pi is ready,
and most Pi sessions on this machine are those.
Measured 2026-11-30 with `package/pi-shared/subagent-driver` itself,
in the disposable home,
against a stand-in model endpoint:

- nothing to rebuild:
  two turns,
  one tool call,
  the answer delivered,
  `endReason: idle`,
  Pi exit 0,
  and no line about a refresh;
- one built file older than the checkout,
  with the rebuild landing inside the first turn:
  the same two turns and one tool call,
  the answer delivered,
  Pi exit 0,
  and the refresh's line and this plugin's sentence shown in the session;
- the same,
  with the session left up ten seconds after it settled so the reload really ran inside it:
  `session-start .mjs (reload)` in the plugin's own log,
  no turn lost,
  no error,
  and the reload command absent from the session file,
  so no model ever saw it.

## Tests

`src/index.unit.test.ts` and `src/put-this-plugin-first-in-the-account-settings.unit.test.ts` run with
`pants --no-pantsd export-codegen //package/pi-plugin/refresh-before-load:test.unit`.
The first imports the same files Pi loads,
which is deliberate:
this package declares no build task,
and a test of a built copy would prove nothing about what Pi runs.
The second runs the install target in a disposable home with its own settings file,
covering an entry that is missing,
one that is present but not first,
and one that is already first,
with unrelated settings kept and no read or write of the account's own file.

What the suite covers:
the refresh entry and the checkout it is resolved from,
the words the entry is given,
that the factory returns at once and starts nothing,
that a `session_start` starts the refresh and returns before it answers,
the one line a session is shown and what a rebuild adds to it,
that nothing is shown and nothing reloads when every file was current,
that a refusal is a warning and reloads nothing,
that the reload waits for `agent_settled` when the agent is running,
that a reload's own `session_start` starts no refresh (the loop guard),
that a pending refresh answer in `--print` mode is dropped after `session_shutdown` and a stale context,
that a pending answer in RPC mode is shown on the fresh context Pi hands a reload,
that the local file write warning is dropped or shown on the fresh context the same way,
that the registered command calls `ctx.reload()`,
the settings folder and file,
reading a settings file that is absent,
present or broken,
writing one,
and the extension list with this plugin in it.

No `verify:extension` task runs here,
and an unexpected registration is allowed by it,
because Pi loads this package from TypeScript source and the package builds no file,
so there is no built extension for the shared fake host to import;
instead the case `registers the reload command and the three handlers, and starts no refresh of its own`
in `src/index.unit.test.ts` compares the three event names and the command name exactly
(`:791` and `:792`),
so a registration nobody reviewed fails it.

That the plugin actually does this in a real Pi was measured outside the suite,
in a disposable home with the account's settings shape:
red,
the session ran the older built file and nothing said so;
green,
the session showed the refresh's line and this plugin's sentence,
the reload ran,
and the **next** start ran the rebuilt file.

The probe and the driven-run logs are kept beside
`doc/planning/a-pi-session-started-by-hand-loads-the-merged-plugins.evidence/`.
