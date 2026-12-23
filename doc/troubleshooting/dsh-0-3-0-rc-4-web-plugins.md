# DSH 0.3.0-rc.4 skips linked web plugins and fails to load Advisor

## Symptom

For [issue #7127](https://github.com/Aquaticats/Monochromatic/issues/7127),
`dsh --profile web --help` printed `dsh: skipping profile bundle` for Advisor,
NeuralWatt,
Qwen Token Plan Individual and Conversation rewind.
Help still printed the web flags.
Starting the server after changing just the engine requirements exposed another failure in Advisor.

## Root cause

The [compatibility check][engine] reads the linked manifest before loading a plugin.
An explicit `engines.dsh` lets workspace packages use `catalog:` for their peers.

```ts
// packages/boot/app-boot/src/plugin-compatibility.ts:57
if (Object.hasOwn(engines, 'dsh')) {
  const range = engines.dsh
  if (typeof range !== 'string') throw new Error('Plugin manifest engines.dsh must be a string')
  return satisfies(runtimeVersion, range) ? {} : { 'engines.dsh': range }
}
```

The workspace manifests required `0.2.2-rc.3`.
Rewind `0.17.1` required `>=0.2.1-rc.1 <0.3.0-0`.
Both exclude the installed host.

The old Advisor build then failed with
`The requested module '@deepseek-ai/dsh-session' does not provide an export named 'appendPluginRecord'`.
The [session store][store] now writes records.
The session interface and record declaration still belong to `@deepseek-ai/dsh-session`.

```ts
// packages/core/session-store/src/index.ts:156
export function appendPluginRecord<K extends Extract<keyof PluginRecordMap, PluginRecordType>>(
  session: SessionInterface,
  type: K,
  data: NoInfer<PluginRecordMap[K]>,
): SessionSeq {
  return commitPluginRecord(session as Session, type, data)
}
```

### Separate host startup failures

The published `dsh-web` and `dsh-file-reference` packages both failed with
`ERR_MODULE_NOT_FOUND` and `Cannot find package 'zod'` in `lib/typert.host.js`.
The [generator][generator] emits a runtime import.
Neither installed manifest declared it.
This extends the [web package diagnosis](dsh-0-2-2-rc-3-web-startup.md#verified-package-repair) to file references.

```ts
// packages/typert/generator/src/emitter.ts:195
if (schemas.definitions.length > 0) lines.push('import { z } from \'zod\'', '')
```

On Node `26.15.1` with `NODE_OPTIONS=--permission-audit`,
initializing an empty workspace registry failed with
`ERR_ACCESS_DENIED` and `fsync API is disabled when Permission Model is enabled.`
The [JSON storage writer][sync] syncs its temporary file before replacement.

```ts
// packages/storage/storage-json/src/atomic.ts:29
await handle.writeFile(data, 'utf8')
await handle.sync()
```

## Verified repair

Commit `5cc752e3214` aligns the engines and pnpm catalog with `dsh --version`.
Commit `33ad4f827c2` uses the session store and updates the adapter tests for Cordis service registration.
The workspace still requires the exact tested prerelease.
No compatibility exemption was added.

For the [existing Rewind installation](../decision/dsh-rewind-plugin-adoption.md),
the profile update preserved the Cordis settings and workspace links.

```sh
# ~/.dsh/profiles/web/package.json
dsh plugin --profile web add --save-exact --ignore-scripts dsh-rewind-plugin@0.29.0
```

For this pnpm installation,
add the missing dependencies in the project that supplies the `dsh` executable.
The entries apply only to this release and installation.
A later global install can replace that project.

```yaml
# pnpm-workspace.yaml in the installation project for @deepseek-ai/dsh
packageExtensions:
  '@deepseek-ai/dsh-web@0.3.0-rc.4':
    dependencies:
      zod: 4.6.6
  '@deepseek-ai/dsh-file-reference@0.3.0-rc.4':
    dependencies:
      zod: 4.6.6
```

```sh
# DSH_INSTALL_DIR points to that project with its existing pnpm-lock.yaml.
pnpm --dir "$DSH_INSTALL_DIR" install --ignore-scripts --prefer-offline --config.enable-global-virtual-store=true
```

## Verification at 2026-12-20T21:03:33-05:00

Codex implemented and checked this revision on Linux x64 with pnpm `12.29.0`.
The request was "Fix <https://github.com/Aquaticats/Monochromatic/issues/7127> by moving all to latest dsh."
No owner acceptance or subsequent use is recorded here.

The builds,
type checks,
Oxlint and unit tests passed for the affected packages.
Advisor appended and read back an ignorable operation record.
Both providers passed thinking level and request parity checks against the installed adapter.
The frozen lockfile check passed and `sandbox-deps.json` matched the regenerated graph.

The [profile copy procedure](dsh-rc5-profile-startup.md#verification) kept credentials and sessions out of the check.
The final copy included the user Cordis patch and an initialized disposable workspace registry.

```sh
# HOME is disposable and DSH_HOME is its .dsh directory containing profiles/web.
dsh --profile web --help
dsh --profile web --host 127.0.0.1 --port 0 --no-open
```

Help produced empty stderr.
The Plugins panel showed the workspace bundles and Rewind.
`pluginManager/listPlugins` returned `fiberPhase: active` for `include:advisor`,
`include:neuralwatt`,
`include:qwen-token-plan-individual`,
`include:dsh-rewind-plugin`,
`include:cost-dismissal` and `include:search-fetch-mcp`.
`llm/listProviders` returned both provider IDs.
The copied profile's `llm-pi-ai` settings listed 27 NeuralWatt and 16 Qwen model entries.
These counts describe the configuration at verification time.
Qwen kept the snapshot without a credential.
No inference or file restore was attempted.

## What does not work

Changing the engine alone leaves the old Advisor import in the build.
Checking help alone misses both activation and storage failures.
Granting write access to the scratch directory did not enable `fsync` in audit mode.

For an empty disposable home,
`NODE_OPTIONS=--no-permission-audit dsh --profile web --host 127.0.0.1 --port 0 --no-open` initialized the registry.
This turns off auditing for that process and its children.
The installed command activated the plugins with the original environment and an initialized registry.
The [inspector warning][inspector] remained under audit mode.
That run does not establish that future storage writes will succeed.

## Upstream filing decision

The engine pins and Advisor import belong here.
The missing runtime dependencies belong to the packages publishing the generated code.
Both packages expose the affected host files.
The installation repair verified that declaring the dependencies restores activation.
The [contribution guide][contributing] directs reports to Discussions and declines external pull requests.
[Web][web-report] and [file references][file-report] already have reports.
There is nothing to add upstream.

[engine]: https://github.com/deepseek-ai/deepseek-harness/blob/22a53e17f6b4c38096bfa655da76c46f2f9887b3/packages/boot/app-boot/src/plugin-compatibility.ts#L57-L60
[store]: https://github.com/deepseek-ai/deepseek-harness/blob/22a53e17f6b4c38096bfa655da76c46f2f9887b3/packages/core/session-store/src/index.ts#L156-L161
[generator]: https://github.com/deepseek-ai/deepseek-harness/blob/22a53e17f6b4c38096bfa655da76c46f2f9887b3/packages/typert/generator/src/emitter.ts#L192-L196
[sync]: https://github.com/deepseek-ai/deepseek-harness/blob/22a53e17f6b4c38096bfa655da76c46f2f9887b3/packages/storage/storage-json/src/atomic.ts#L27-L32
[inspector]: node-permission-audit-leaves-node-without-an-inspector-so-v8-coverage-writes-nothing.md
[contributing]: https://github.com/deepseek-ai/deepseek-harness/blob/22a53e17f6b4c38096bfa655da76c46f2f9887b3/CONTRIBUTING.md?plain=1#L9-L13
[web-report]: https://github.com/deepseek-ai/deepseek-harness/discussions/15023
[file-report]: https://github.com/deepseek-ai/deepseek-harness/discussions/15880
