# The Pi plugins of this repository, and the rebuild before Pi loads them

Unapproved and non-final:
the change is on branch `fix/refresh-before-load-rebuilds-before-pi-loads`,
and the owner declares completion.

## The window this package closes

Pi loads every plugin of this repository from a **built** file under its `dist/`,
and Git ignores those files.
A session started by typing `pi` loads whatever the last build left behind:
merge a fix to a plugin at 10:00:00,
type `pi` at 10:00:30,
and without this plugin that session runs the code from before the merge and prints nothing about it.

`package/pi-plugin/refresh-before-load` is a Pi extension whose entry is TypeScript source,
so it has no built file and cannot itself go stale.
Its factory awaits the driver's own refresh,
and Pi awaits that factory before it imports the plugins that follow this one in settings order.
So a changed plugin is rebuilt before its built file is imported,
Pi is never reloaded,
and the session runs the current code every start.

What that buys:

- the first Pi start after a merge rebuilds the changed files before loading them,
  so that same start runs them,
  including every Pi a driver starts;
- a start with nothing to rebuild pays no build,
  and says nothing;
- a start that rebuilt something shows the refresh's own line once in the session;
- a start whose refresh refused or failed logs the line and goes on with the builds that exist.

## What Pi does at start, from its source

Read from the installed `@earendil-works/pi-coding-agent` 1.10.0:

- **Pi imports extensions one at a time and awaits each factory before the next import.**
  `dist/core/extensions/loader.js:597-610`
  loops over the paths in order and awaits `loadExtension`,
  which awaits `loadExtensionModule` (`:571-582`),
  and `initializeExtension` awaits `factory(load.api)` (`:551-565`).
  `docs/extensions.md:213` says:
  "If the factory returns a `Promise`,
  Pi awaits it before continuing startup."
- **A settings `extensions` entry loads before a `packages` entry.**
  `dist/core/package-manager.js:66-85`
  ranks a user settings entry 2 and a package resource 4,
  and `toResolvedPaths` sorts by that rank before `loadCurrentExtensionSet`
  passes the ordered paths to `loadExtensionsCached`
  (`dist/core/resource-loader.js:520-535`).
- **A factory has no UI;
  a `session_start` handler has one.**
  Measured 2026-11-30 in a disposable home on Pi 1.7.0:
  `pi.ui` was `undefined` inside the factory,
  while the context of a `session_start` handler had a `notify` function,
  and the RPC run answered with
  `{"type":"extension_ui_request","id":"…","method":"notify","message":"…","notifyType":"info"}`.
  So the factory keeps the refresh's line and the first `session_start` shows it through the session's UI.
- **A plugin in the repository's own `.pi/extensions/` loads first only when the session starts already trusted.**
  It ranks 0 (`package-manager.js:66-85`),
  but with `defaultProjectTrust: "ask"` Pi loads the user-scope extensions first,
  in a bootstrap pass taken while the project is still untrusted
  (`dist/core/resource-loader.js:365-371,376-380,570-584`),
  and imports the project's extensions after them.
  Measured 2026-11-30,
  in alternating arms:
  trusted by `trust.json` alone,
  the settings plugin ran first;
  trusted by `--approve`,
  the project's plugin ran first.
- **A Pi with no credentials loads every extension and exits zero.**
  The disposable home had no `auth.json`;
  Pi printed a warning on its standard error and still imported every extension.

The rebuild reaching the later plugin's import was also measured on 2026-12-19
in a throwaway fixture checkout and home on Pi 1.10.0,
with a stand-in plugin under `packages` whose built file said `OLDER` and whose source said `REBUILT`:

- without this plugin,
  `pi --print` loaded the stand-in from its stale built file and the module reported `OLDER`;
- with this plugin under `extensions`,
  the factory rebuilt the stand-in before Pi imported it,
  and the same run reported `REBUILT`,
  with exit 0 and no `Reloaded keybindings` line.

## What the refresh is

The refresh is not reimplemented here.
It is the same command by hand
(`pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:refresh-pi-plugins`),
run in the checkout this plugin was loaded from:
`package/pi-shared/subagent-driver/src/refresh-the-built-files-of-the-pi-plugins.ts --quiet-when-current`.
It resolves the main checkout,
reads the commit it stands at,
and rebuilds what owes a build.
`--quiet-when-current` keeps a start silent when every built file is already current.

The plugin awaits that command inside its factory.
When the refresh rebuilt a file,
the factory keeps the refresh's line and the first `session_start` shows it once as information.
When nothing was rebuilt,
the start says nothing.
A refresh that refuses,
exits non-zero,
or is stopped at its bound is logged to standard error,
and Pi starts with the builds that exist.

The plugin's bound is the refresh's own:
the driver bounds one build at 120 seconds
(`package/pi-shared/subagent-driver/src/building-every-pi-plugin-that-owes-a-build.ts`),
the plugins build at once,
and a start that meets another start's refresh waits up to 60 seconds for it
(`package/pi-shared/subagent-driver/src/the-record-and-the-claim-of-a-pi-plugins-refresh.ts`),
which leaves 180 seconds for one round plus that wait.
The refresh's own bound is what stops a build;
this one keeps a wedged child process from holding the start past the refresh's bounds.

The refresh always runs in the checkout this plugin was loaded from,
never in the folder Pi was started in,
so a session started in another repository,
or in a folder with no repository above it,
refreshes this checkout just the same.

## The context a late answer uses

Pi invalidates an extension context on reload,
session replacement and disposal,
so a captured context or `pi` API throws
`This extension ctx is stale after session replacement or reload`
when a background answer uses it afterwards
(`dist/core/extensions/runner.js:489`,
and `dist/core/agent-session.js:1087-1098` for disposal).
The plugin keeps the fresh context Pi hands over on every `session_start`,
and forgets it on `session_shutdown`,
which Pi emits before it invalidates the runtime.
A local file write that starts in the background
uses that live context for its one warning:
one that finishes while the session lives shows its line on the fresh context,
and one that finishes after the session was torn down drops its answer instead of touching the stale one.
A show of the rebuilt line whose context turned stale is dropped the same way.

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

The write starts in the background and the handler returns before it answers,
so it does not hold the start.
A configuration that cannot be read,
a missing `file-enforcer` program and a write that fails each
show one warning line in the session through `context.ui.notify`,
naming the checkout and the first diagnostic.
A healthy run shows nothing.
A reload's own `session_start` starts no local write.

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

It has to be **loaded** in the session before the plugins it rebuilds.
An entry of `extensions` in the account's settings
(`~/.pi/agent/settings.json`,
or the folder `PI_CODING_AGENT_DIR` names)
ranks ahead of a package resource,
which is what
`pants --no-pantsd export-codegen //package/pi-plugin/refresh-before-load:put-this-plugin-first-in-the-account-settings` installs.
That target runs in the workspace environment and passes `--install`,
so the entry names the checkout path rather than a Pants sandbox path.
The entry script's `--remove` takes the entry out,
and its `--check` says where it stands and changes nothing;
run it directly with
`node package/pi-plugin/refresh-before-load/src/put-this-plugin-first-in-the-account-settings.ts --check`,
because a Pants `adhoc_tool` takes fixed arguments.

A project folder in this repository's `.pi/extensions/` also loads,
but only when the repository starts trusted,
and user-scope settings extensions load before it when Pi asks for trust.

Position in the list decides whether a session loads the rebuilt code:
an extension listed before this plugin is imported before this plugin's factory runs,
so its built file is the older one.
The install task puts this entry **first** for that reason.

A session that was already running keeps the code it loaded until Pi is started again.

## What a start pays

Measured 2026-12-19 in the throwaway fixture checkout and home described above,
with one stand-in plugin whose source said `REBUILT` and whose built file was reset to `OLDER` before each rebuild arm.

On the shared fake Pi extension host
(`package/pi-shared/extension-verification`),
each arm calls this plugin's factory and awaits it,
the way Pi does while loading extensions.
`control` is the same plugin with the refresh replaced by an immediate clean answer,
`current` runs the real refresh with every built file current,
and `rebuild` runs the real refresh with the stand-in's built file stale:

```text
round arm     milliseconds registrations
1     control 0.2          event:session_start,event:session_shutdown
1     current 81.6         event:session_start,event:session_shutdown
1     rebuild 188.6        event:session_start,event:session_shutdown
2     control 0.0          event:session_start,event:session_shutdown
2     current 77.3         event:session_start,event:session_shutdown
2     rebuild 184.1        event:session_start,event:session_shutdown
3     control 0.1          event:session_start,event:session_shutdown
3     current 80.7         event:session_start,event:session_shutdown
3     rebuild 314.8        event:session_start,event:session_shutdown
4     control 0.0          event:session_start,event:session_shutdown
4     current 81.4         event:session_start,event:session_shutdown
4     rebuild 192.8        event:session_start,event:session_shutdown
```

A current start paid about 77 to 82 ms for starting the refresh and finding nothing to build;
a start with one plugin rebuilt paid about 184 to 315 ms.
The rebuilt arm's stand-in module reported `REBUILT` every round,
so the rebuild landed before the later plugin's import.
No reload command was registered.

With the real `pi --print --offline --no-session` on the same fixture and home,
timed from starting the Pi process to its exit,
interleaved in four rounds.
`control` has no `extensions` entry,
`current` has this plugin under `extensions` and every built file current,
`rebuild` has this plugin and resets the stand-in's built file to `OLDER` before the run:

```text
round arm     milliseconds exitCode standinWord reloadLine refreshLine
1     control 328.9        0        REBUILT     false      false
1     current 590.7        0        REBUILT     false      false
1     rebuild 539.5        0        REBUILT     false      false
2     control 310.9        0        REBUILT     false      false
2     current 389.5        0        REBUILT     false      false
2     rebuild 528.6        0        REBUILT     false      false
3     control 308.9        0        REBUILT     false      false
3     current 500.6        0        REBUILT     false      false
3     rebuild 579.6        0        REBUILT     false      false
4     control 368.6        0        REBUILT     false      false
4     current 479.4        0        REBUILT     false      false
4     rebuild 734.0        0        REBUILT     false      false
```

Every run exited 0,
showed no `Reloaded keybindings` line and no refresh line on standard output,
and the rebuild runs' stand-in module reported `REBUILT`,
not the `OLDER` built file that was on disk before the run.
The same fixture with no plugin and the stale `OLDER` built file reported `OLDER`,
which is the red control.
The current and rebuild arms sit inside the control arm's spread and this host's load noise,
so these four rounds do not resolve the extra 80 ms the fake host measures,
while the stand-in's word shows the rebuild reached its import.

A refresh that cannot run,
one that exits non-zero without a word,
and one stopped at its bound
are logged to standard error,
and Pi loads the plugins it was going to load either way.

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
that the factory registers only `session_start` and `session_shutdown`,
that the factory awaits the refresh before it resolves,
that a rebuilt file's line is shown once on `session_start` as information,
that nothing is shown and nothing is logged when every file was current,
that a refusal is logged and shows nothing in the session,
that a refresh that could not be started or exceeded its bound is logged and Pi still starts,
that a stale context drops the rebuilt line,
that a reload's own `session_start` starts no local write,
that the local file write warning is dropped or shown on the fresh context the same way,
the settings folder and file,
reading a settings file that is absent,
present or broken,
writing one,
and the extension list with this plugin in it.

No `verify:extension` task runs here,
and an unexpected registration is allowed by it,
because Pi loads this package from TypeScript source and the package builds no file,
so there is no built extension for the shared fake host to import;
instead the case `registers the two session handlers and awaits the refresh in its factory`
in `src/index.unit.test.ts` compares the two event names exactly,
so a registration nobody reviewed fails it.

That the plugin actually does this in a real Pi was measured outside the suite,
in a disposable home with the account's settings shape:
red,
the session ran the older built file and nothing said so;
green,
the session loaded the rebuilt file after this plugin's factory rebuilt it,
Pi was never reloaded,
and the **next** start found nothing to rebuild and said nothing.

The earlier reload-based design and its evidence are kept in
`doc/planning/a-pi-session-started-by-hand-loads-the-merged-plugins.md`
and its evidence folder as history.
