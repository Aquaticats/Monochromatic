# Pi 1.12.0 throws "Extension runtime not initialized" when an extension reads getSettings during factory load

Status:
unapproved and incomplete.
Checked on 2026-12-27,
against `@earendil-works/pi-coding-agent` 1.12.0 installed under
`package/pi-plugin/bash-poke/node_modules/@earendil-works/pi-coding-agent`.
Checked:
the loader runtime stub,
the loader factory call,
the runner binding of `getSettings`,
and a probe of the exported runtime and loader from the package folder.
Open:
hosted-source permalinks for the Pi citations,
and a run of an extension through a real Pi session that reads `getSettings` in its factory.

## Symptom

An extension factory that calls `pi.getSettings()` fails to load.
Pi reports:

```text
Failed to load extension "<path>": Extension runtime not initialized. Action methods cannot be called during extension loading.
```

Calling `runtime.getSettings()` on a fresh runtime created by `createExtensionRuntime()` throws the same message:

```text
Extension runtime not initialized. Action methods cannot be called during extension loading.
```

The same call succeeds inside an event handler once Pi has bound the session runtime.

## Root cause

`createExtensionRuntime()` initializes every action method to a throwing stub.
In `dist/core/extensions/loader.js:122-132`:

```js
// package/pi-plugin/bash-poke/node_modules/@earendil-works/pi-coding-agent/dist/core/extensions/loader.js
const runtime = {
    sendMessage: notInitialized,
    sendUserMessage: notInitialized,
    appendEntry: notInitialized,
    appendUsage: notInitialized,
    setSessionName: notInitialized,
    getSessionName: notInitialized,
    setLabel: notInitialized,
    getActiveTools: notInitialized,
    getAllTools: notInitialized,
    getSettings: notInitialized,
```

The extension API delegates `getSettings()` to that runtime in `dist/core/extensions/loader.js:370-372`:

```js
// package/pi-plugin/bash-poke/node_modules/@earendil-works/pi-coding-agent/dist/core/extensions/loader.js
getSettings() {
    assertActive();
    return runtime.getSettings();
},
```

`initializeExtension` awaits the factory with that unbound runtime in `dist/core/extensions/loader.js:557-562`:

```js
// package/pi-plugin/bash-poke/node_modules/@earendil-works/pi-coding-agent/dist/core/extensions/loader.js
async function initializeExtension(factory, extensionPath, resolvedPath, cwd, eventBus, runtime) {
    const extension = createExtension(extensionPath, resolvedPath);
    const load = createExtensionAPI(extension, runtime, cwd, eventBus);
    try {
        await factory(load.api);
        load.commit();
```

`ExtensionRunner.bindCore` replaces the stub before handlers run in `dist/core/extensions/runner.js:225`:

```js
// package/pi-plugin/bash-poke/node_modules/@earendil-works/pi-coding-agent/dist/core/extensions/runner.js
this.runtime.getSettings = actions.getSettings;
```

The public declaration still advertises `getSettings(): Settings` on `ExtensionAPI` in `dist/core/extensions/types.d.ts:1376-1377`,
without saying that it is unavailable during factory load.

For the shell setting specifically,
Pi's `SettingsManager.getShellPath()` normalizes `shellPath` in `dist/core/settings-manager.js:784-786`:

```js
// package/pi-plugin/bash-poke/node_modules/@earendil-works/pi-coding-agent/dist/core/settings-manager.js
getShellPath() {
    const shellPath = this.settings.shellPath;
    return shellPath ? normalizePath(shellPath) : shellPath;
}
```

Pi's `getShellConfig` in `dist/utils/shell.js:123-174` uses an explicit `shellPath` when present,
then `/bin/bash`,
then `bash` on `PATH`,
then `sh` on Unix;
it does not read `$SHELL`.

## Verification

Installed version:
`@earendil-works/pi-coding-agent` 1.12.0,
from `package/pi-plugin/bash-poke/node_modules/@earendil-works/pi-coding-agent/package.json`.

Runnable probe from `package/pi-plugin/bash-poke`:

```sh
node --input-type=module -e "import { createExtensionRuntime, createEventBus } from '@earendil-works/pi-coding-agent'; import { loadExtensionFromFactory } from './node_modules/@earendil-works/pi-coding-agent/dist/core/extensions/loader.js'; const runtime = createExtensionRuntime(); try { runtime.getSettings(); } catch (error) { console.log('runtime: ' + error.message); } let factoryError = ''; try { await loadExtensionFromFactory(async (pi) => { pi.getSettings(); }, process.cwd(), createEventBus(), runtime, 'probe'); } catch (error) { factoryError = error.message; } console.log('factory: ' + factoryError);"
```

Output:

```text
runtime: Extension runtime not initialized. Action methods cannot be called during extension loading.
factory: Extension runtime not initialized. Action methods cannot be called during extension loading.
```

Working pattern:
resolve the shell inside the `user_bash` handler,
where `pi.getSettings()` is bound,
as `package/pi-plugin/bash-poke/src/index.ts` does.
Failing pattern:
call `pi.getSettings()` directly in the extension factory,
or resolve the shell before registering handlers.

## Verified workarounds

`package/pi-plugin/bash-poke/src/index.ts` passes a resolver to `registerBashPoke` and calls
`pi.getSettings().shellPath` only when a `user_bash` command arrives.
Tradeoffs:

- Every `!` line resolves the shell again,
  including the executable probe Pi itself also does per command.
- A caller that invokes the loaded handler without binding a Pi session runtime,
  such as the package's discovery test,
  must supply a `getSettings` result for that handler.
  `package/pi-plugin/bash-poke/src/discovery.unit.test.ts` sets
  `result.runtime.getSettings = () => ({})` in the visible-command case.

Reading Pi's `settings.json` files directly in the factory would avoid the runtime stub,
but would have to reproduce Pi's global and project merge and overrides,
so it was rejected.

## What does not work

- Calling `pi.getSettings()` in the extension factory throws before any handler registers.
- Treating the runtime from `createExtensionRuntime()` as bound fetches only throwing stubs for action methods.

## Upstream filing decision

This is Pi's intentional loading boundary,
which rejects action methods during extension loading with its own message,
so the consumer workaround belongs in bash-poke and nothing is filed upstream.
