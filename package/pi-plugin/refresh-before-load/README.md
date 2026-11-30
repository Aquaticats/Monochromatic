# The Pi plugins of this repository, and the refresh that keeps what Pi loads current

## The window this package closes

Pi loads every plugin of this repository from a **built** file under its `dist/`,
and Git ignores those files.
Only a run's start rebuilds them (`package/pi-shared/subagent-driver`,
"The built files Pi loads").
So a session started by typing `pi` loads whatever the last run's start left behind:
merge a fix to a plugin at 10:00:00,
type `pi` at 10:00:30,
and that session runs the code from
before the merge and prints nothing about it.

`package/pi-plugin/refresh-before-load` is a Pi extension whose entry is TypeScript source,
so it has no built file and cannot itself go stale.
Pi imports it before the plugins it rebuilds,
its factory runs the driver's own refresh,
and Pi waits for that factory
before it imports the next plugin.
A Pi session started by hand therefore loads the merged code,
and says in the session what the refresh rebuilt or could not.

## What Pi does at start, measured

Measured 2026-11-30 in a disposable home under `~/temp/agent/`,
with the installed `@earendil-works/pi-coding-agent` 1.7.0
(`package/agent-harness-shared/advisor/node_modules/.bin/pi`),
a made-up `settings.json` naming two stand-in plugins whose factories write millisecond lines to a log,
and `--mode rpc --offline --no-session` or `--help`.
No request reached a model provider.

- **Pi imports one extension after another,
  and awaits each factory before importing the next.**
  `dist/core/extensions/loader.js:576-599` (`loadExtensionsInternal` awaits `loadExtension`,
  which awaits `initializeExtension`,
  which awaits `factory(load.api)`),
  and the same file at `:607-609` accepts a `.ts` entry.
  Measured:
  a first plugin whose factory slept 1 000 ms and rewrote the second plugin's built file delayed the second plugin's import
  by the whole second,
  and the second plugin logged the rewritten marker.
- **The order is the settings list,
  and settings entries come before auto-discovered folders.**
  `dist/core/package-manager.js:77-85` ranks a settings entry 2 and an auto-discovered folder 3,
  and `:765-777` adds settings entries
  before discovery.
  Measured with a `.js` file in `<agent dir>/extensions/` and one settings entry:
  the settings entry imported first,
  both for the factory and for the module import.
  The guard read of 2026-11-30 inferred that a folder in `<agent dir>/extensions/` loads before settings-named plugins;
  that is wrong,
  and this measurement is what replaces it.
- **A plugin in the repository's own `.pi/extensions/` loads first only when the session starts already trusted.**
  It ranks 0 (`package-manager.js:77-85`),
  but with `defaultProjectTrust: "ask"` Pi loads the user-scope extensions first,
  in a
  bootstrap pass taken while the project is still untrusted (`dist/core/resource-loader.js:365-371,376-380,570-584`),
  and imports the project's extensions after them.
  Measured,
  in alternating arms:
  trusted by `trust.json` alone,
  the guard ran after the settings plugin;
  trusted by `--approve`,
  it ran first and the settings plugin loaded the rebuilt file.
- **A factory has no UI;
  a `session_start` handler has one.**
  Measured:
  `pi.ui` was `undefined` inside the factory,
  while the context a `session_start` handler receives had a `notify` function,
  and the RPC run answered with
  `{"type":"extension_ui_request","id":"…","method":"notify","message":"…","notifyType":"info"}`.
- **A Pi with no credentials loads extensions and exits zero.**
  The disposable home had no `models.json` and no `auth.json`;
  Pi printed `Warning: No models available.` on its standard error and still imported every extension.

## Where this plugin has to sit, and what that depends on

The refresh buys a session nothing unless this plugin is imported **before** the sixteen plugins of `package/pi-plugin/`,
because a file already imported keeps the code it was imported with.
Two placements do that:

- **First entry of `extensions` in the account's settings** (`~/.pi/agent/settings.json`,
  or the folder `PI_CODING_AGENT_DIR` names).
  Covers a `pi` typed anywhere,
  and is what
  `mise run //package/pi-plugin/refresh-before-load:put-this-plugin-first-in-the-account-settings` installs.
  Its `--remove` puts the list back,
  and `--check` says where the entry stands and changes nothing.
- **A folder in this repository's `.pi/extensions/`.**
  Covers a `pi` typed in the repository,
  needs no account change,
  and requires that the repository is trusted without asking,
  which Pi's `defaultProjectTrust` setting or the trust store decides.
  It is not what this package ships,
  because it covers only one working folder and depends on a trust decision at the settings level.

A session that was already running keeps the code it loaded under either placement:
Pi's extension cache is keyed on the path
(`loader.js:604`),
and whether `/reload` re-reads a built file was not verified.

## What a start pays

The refresh runs as its own Node process,
`src/refresh-the-built-files-of-the-pi-plugins.ts` of the driver,
with `--quiet-when-current`.
Measured in one folder,
three interleaved rounds,
with a checkout whose built files are current:
`node -e 0` took 18,
16 and 14 ms,
and the refresh took 119,
96 and 90 ms,
so the plugin adds about 72 to 101 ms beyond a bare Node start and prints nothing.
When a merge moved a source a bundle is made from,
the same command builds the plugins,
which the driver's own record measured at 3.03 s for all seventeen.

A refresh that cannot run,
and a refresh that exits non-zero without a word,
are shown as a warning in the session,
and Pi loads the plugins it was going to load either way.

## Tests

`src/index.unit.test.ts` runs with `mise run //package/pi-plugin/refresh-before-load:test:unit`.
It imports the same files Pi loads,
which is deliberate:
this package declares no build task,
and a test of a built copy would prove nothing about what Pi runs.

What the suite covers:
the refresh entry it resolves,
the words it gives that entry,
the folder it runs it in,
its own lines and its own failures,
the one line a session is shown and that it is shown once,
the settings folder and file,
reading a settings file that is absent,
present or broken,
writing one,
and the extension list with this plugin first,
moved there or taken out.

That the plugin actually closes the window in a real Pi was measured outside the suite,
in a disposable home,
with a stand-in plugin
whose built file was older than its source:
red without the plugin (the session ran the older file),
green with it (the session ran the rebuilt file,
and the session showed the refresh's line).
