# Pi 0.87 breaks auto-mode judge context and model-review provider requests

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths in this record are updated to their current location,
> and historical package names below keep their original text:
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Note 2026-12-16T23:25:58-05:00:
`package/pi-plugin/current-time-context/src/pi-test-harness.ts` is now `package/pi-plugin/current-time-context/src/test-support.ts`,
moved 2026-12-06 in `6b018d0697`.

Updating the workspace Pi packages from 0.85.1 to 0.87.1
(`@earendil-works/pi-coding-agent`,
`@earendil-works/pi-ai`,
`@earendil-works/pi-agent-core`) broke `package/pi-plugin/auto-mode` in two independent ways,
and a third defect kept both invisible to type checking.

Note 2026-11-09T16:49:15-05:00:
these citations in this record name paths that no longer exist.
`package/pi-plugin/auto-mode/src/visible-context.ts` left the tree on 2026-10-19 in `7ac15b19b4`.
`package/pi-shared/model-selection/src/types.ts` is now `package/agent-harness-shared/model-selection/src/types.ts`,
moved 2026-10-20 in `b710410e81`.
`package/advisor/core/src/advisor-client.ts`
moved 2026-10-20 in `093f32832a`.

## Symptom

Every guarded tool call in a Pi session returned this tool result instead of running:

```text
Unsupported Pi session message role.
```

The session file behind the failure
(`~/.pi/agent/sessions/--var-home-user-Monochromatic--/2026-09-22T22-20-40-582Z_01a0cb34-f505-738b-bad3-7ab0c7b00692.jsonl`)
contains one message entry with `role: "system"`,
`content: ""`,
named `sections`,
and a `toolsAdded` list.

## Root causes

### Hand-copied transcript projection threw on a new role

Pi 0.87 persists the system prompt and tool loadout as `role: "system"` session messages
(`AgentSession._preparePromptAndToolLoadout` in `dist/core/agent-session.js`),
and a compaction entry can carry one as `entry.systemMessage`.
`package/pi-plugin/auto-mode/src/visible-context.ts` reimplemented Pi's entry-to-message conversion by hand
and ended its per-role `if` chain with `throw new Error('Unsupported Pi session message role.')`.
That throw gave no compile-time signal when the union grew,
and at runtime it failed judge-context construction for every guarded call.

Pi's own interactive renderer handles the same union differently
(`addMessageToChat` in `dist/modes/interactive/interactive-mode.js`):
`case "system"` draws nothing,
and `default` is a compile-time exhaustiveness check that renders nothing at runtime.

`agent-session.js` is byte-identical between 0.87.0 and 0.87.1,
and both versions persist system messages,
so the 0.87.0 to 0.87.1 step did not introduce this behavior;
the workspace lockfile moved from 0.85.1 straight to 0.87.1.

### Direct provider dispatch sent no system prompt and no tools

pi-ai 0.87 provider modules take a `TranscriptContext`
whose prompt and tools live in transcript system messages,
and only `normalizeContext()` (`dist/utils/transcript.js`) builds one.
Public entry points normalize (`dist/models.js`,
`dist/compat.js`),
but the direct `api/*.lazy` modules that `package/pi-shared/model-review/src/provider-streams.ts` calls do not:
`resolveTranscript` passes the context through unchanged.
model-review passed a raw `{ systemPrompt, messages, tools }` context,
so auto-mode and goal reviewer requests went out with no system prompt and no tools
while still forcing `tool_choice` to the verdict tool.

A local capture server proved the wire body.
For `anthropic-messages`,
the raw context sent `system` absent,
`tools` empty,
and `tool_choice: { type: "tool", name: "render_verdict" }`;
`normalizeContext(rawContext)` sent both.
The existing model-review tests passed throughout because their scripted transport bypasses provider dispatch.

### Type changes that tsc would have reported

- `SimpleStreamOptions.toolChoice` narrowed to provider-neutral `"auto" | "none"`.
  Provider modules still forward provider-specific selectors verbatim
  (`anthropic-messages.js` `buildParams`,
  `openai-responses.js`,
  `openai-completions.js`,
  `bedrock-converse-stream.js`).
- `ProviderHeaders` became `Record<string, string | null>`;
  `null` suppresses a provider default header of that name.

### Type checking was silently disabled repo-wide

`mise run //package/<path>:lint:types` exited 0 without running `tsc`,
so none of these type changes surfaced after the lockfile update.
See [`task-tsc-shared-chunk-silent-pass.md`](task-tsc-shared-chunk-silent-pass.md).

## Fixes

- `5dbade02f`:
  first targeted fix,
  treating `role: "system"` as hidden in `visible-context.ts`.
- `10220eb17`:
  `visible-context.ts` now calls Pi's exported `sessionEntryToContextMessages`,
  the step Pi's renderer runs.
  Pi's extension loader aliases `@earendil-works/pi-coding-agent` to the running host
  (`dist/core/extensions/loader.js`),
  so the projection always matches the host version.
  Unknown roles reach `omitUnknownRoleMessage(message: never)`,
  which fails `lint:types` when installed declarations add a role
  and logs plus omits the message at runtime.
  Pi's projection also normalizes `null` content from older session files,
  which previously threw a `TypeError`.
- `edd680e89`:
  restores `lint:types`.
- `d1f53ed92`:
  model-review normalizes the reviewer context at the provider boundary,
  types provider-specific `toolChoice` apart from `SimpleStreamOptions`,
  and adds `provider-request.unit.test.ts`,
  which captures real provider-module requests on a local server.
  `BudgetModelAuth.headers` in `package/pi-shared/model-selection/src/types.ts` accepts `null` values.
- `590014391`:
  `package/advisor/core/src/advisor-client.ts` had the same defect through
  `ctx.modelRegistry.getProvider(...).streamSimple`,
  which returns the raw provider and skips the normalization `ModelRegistry.streamSimple` applies.
  A local capture showed an empty Anthropic `system` field without the fix
  and the advisor prompt with it.

`package/pi-shared/model-selection/src/types.ts` moved on 2026-10-20 to
`package/agent-harness-shared/model-selection/src/types.ts` in `b710410e81` (refactor(*):
move model-selection to agent-harness-shared).
`package/advisor/core/src/advisor-client.ts` moved there on 2026-10-20 in `093f32832a`
(refactor(agent-harness-shared-advisor):
move the advisor core files).

## Verification

- `context.unit.test.ts` failed with the original error before the first fix
  and covers system messages,
  compaction system messages,
  an unknown role,
  and `null` content.
- Removing the `system` branch in `visible-context.ts` makes `lint:types` report
  `SystemMessage ... is not assignable to parameter of type 'never'`.
- Removing `normalizeContext` makes both `provider-request.unit.test.ts` cases fail.
- The rebuilt auto-mode dist builds judge context from the failing session file without error.

## Rejected approaches

- Keeping the hand-copied projection and adding one `system` branch:
  fixes today's role only and repeats the failure on the next additive union change.
- Serializing unknown roles into judge context by denylisting known-hidden fields:
  would forward full system prompts and any future hidden payload to the judge.
- Throwing on unknown roles as a fail-closed guard:
  omission only removes judge context and cannot fabricate authorization,
  while throwing blocks every tool call and pushes users to disable the guard.

## Type errors surfaced by restoring `lint:types`

A sequential sweep of every package `lint:types` task on 2026-09-22,
after `edd680e89`,
found further failures outside auto-mode and its shared dependencies.
These are fixed,
and every `package/pi-plugin` and `package/pi-shared` package now passes `lint:types`:

- `e8f76b7d2`:
  `src/mise.verify-extension.ts` fakes in advisor,
  guardrail,
  search-fetch,
  and thinking-default return an unsubscribe callback from `on`,
  accept the complete-provider `registerProvider` overload,
  and implement `registerMarkdownTransformer`.
- `c5d262a7b`:
  `package/pi-plugin/current-time-context/src/pi-test-harness.ts` supplies collection-complete
  `NormalizedBuildSystemPromptOptions`,
  since Pi does not export `normalizeBuildSystemPromptOptions`.
- `856330f26`:
  goal scripted tool calls use Pi AI `JsonObject` arguments,
  and ask-user-question annotates an exported constant for `--isolatedDeclarations`.

The remaining logger type-check failure was resolved under issue #254:
`package/done/app/src/lib/db-migrations.ts` no longer imports or awaits `initPromise`,
which the lazy default logger does not export.

## Pi 1.3.0 `ExtensionAPI` member additions broke the verify fakes

### Symptom

`mise run //package/advisor/pi-plugin:lint:types`,
`mise run //package/pi-plugin/guardrail:lint:types`,
and `mise run //package/pi-plugin/thinking-default:lint:types` each failed
at the fake `ExtensionAPI` object in that package's `src/mise.verify-extension.ts`.
`tsc` reported `TS2740`
(measured at pre-fix `b710410e81`):

```text
src/mise.verify-extension.ts(203,9): error TS2740: Type '{ on(event: string): () => void; [...] }' is missing the following properties from type 'ExtensionAPI': registerToolRenderer, getSettings, registerMcpServer, unregisterMcpServer, and 3 more.
```

The message names four members and counts three more:
`getMcpServers`,
`registerVirtualModel`,
and `unregisterVirtualModel`.
Object literals inside these messages are elided as `[...]`.
The same fakes had drifted once before,
in the Pi 0.87 step recorded in
[Type errors surfaced by restoring `lint:types`](#type-errors-surfaced-by-restoring-linttypes) (`e8f76b7d2`),
and the search-fetch fake already implemented the 1.3.0 member set
when its typed doubles landed (`78bbc27d5f`).

### Root cause

Installed `@earendil-works/pi-coding-agent` `1.3.0` grew `ExtensionAPI` additively,
and the installed declarations decide the member set
(`pi-coding-agent/dist/core/extensions/types.d.ts`,
reachable as `package/advisor/pi-plugin/node_modules/@earendil-works/pi-coding-agent/dist/core/extensions/types.d.ts`):

```ts
// pi-coding-agent/dist/core/extensions/types.d.ts, version 1.3.0, selected declarations
    registerToolRenderer(resolver: ToolRendererResolver): void;
    getSettings(): Settings;
    registerMcpServer(name: string, config: McpServerConfig): void;
    unregisterMcpServer(name: string): void;
    getMcpServers(): RegisteredMcpServer[];
    registerVirtualModel<TState = unknown>(model: ExtensionVirtualModel<TState>): void;
    unregisterVirtualModel(provider: string, id: string): void;
```

These sit at `:1256`,
`:1286`,
`:1388` to `:1392`,
and `:1402` to `:1404` of that interface
(declared at `:1186`).
Each `src/mise.verify-extension.ts` builds a structural fake typed as `ExtensionAPI`
for the package's `verify:extension` probe,
so a fake implementing the old member set no longer satisfies the interface.

### Fix

Commit `c8d9af87d5` adds the seven members to the advisor,
guardrail,
and thinking-default fakes as registration-recording stubs and empty returns,
mirroring `package/search-fetch/pi-plugin/src/mise.verify-extension.ts`.
Tradeoff:
the fakes are hand-maintained mirrors of `ExtensionAPI`,
so every additive release re-drifts them;
structural typing forces all members to exist even when the handler under test never calls them.

### Recurrence check

After any `@earendil-works/pi-coding-agent` bump run `mise run //package/advisor/pi-plugin:lint:types`,
`mise run //package/pi-plugin/guardrail:lint:types`,
`mise run //package/pi-plugin/thinking-default:lint:types`,
and `mise run //package/search-fetch/pi-plugin:lint:types`.
`TS2740` naming `ExtensionAPI` means the fakes need the new members;
mirror the search-fetch fake again.

Upstream filing:
nothing to file;
the class decision in [`deps-update-api-drift.md`](deps-update-api-drift.md) covers this incident.

## Pi 1.5.0 grew `ExecResult.truncated`, and two fakes kept the four-member answer

### Symptom

Two `lint:types` tasks end 1 on `main` at `4b2110551c`,
each at the answer a fake `ExtensionAPI`'s `exec` method gives,
measured on this branch before its fix:

```text
src/mise.verify-extension.ts(202,7): error TS2322: Type 'Promise<{ stdout: string; stderr: string; code: number; killed: false; }>' is not assignable to type 'Promise<ExecResult>'.
  Property 'truncated' is missing in type '{ stdout: string; stderr: string; code: number; killed: false; }' but required in type 'ExecResult'.
```

```text
src/pi-test-harness.ts(125,7): error TS2322: Type 'Promise<{ stdout: string; stderr: string; code: number; killed: false; }>' is not assignable to type 'Promise<ExecResult>'.
  Property 'truncated' is missing in type '{ stdout: string; stderr: string; code: number; killed: false; }' but required in type 'ExecResult'.
```

The type-aware Oxlint task reports the same two sites,
as `typescript(TS2322)` with the same text.
Both packages' `verify:extension` tasks pass on the same tree,
because neither extension reads `truncated` from an exec result,
so the missing member has no runtime effect until one does.

### Root cause

`@earendil-works/pi-coding-agent` 1.5.0 added the member,
in section `## [1.5.0] - 2026-11-02` of the installed package's `CHANGELOG.md`,
at entry `CHANGELOG.md:338`:

```text
- `pi.exec()` accepts a `maxBuffer` option that limits stdout and stderr combined, and its result has a `truncated` field that is true when output exceeded the limit ([#11360](https://github.com/earendil-works/pi/issues/11360))
```

The installed 1.7.0 declares the member as required,
and the copy this workspace links shows it at `dist/core/exec.d.ts:23-32`,
under `package/advisor/pi-plugin/node_modules/@earendil-works/pi-coding-agent`:

```ts
// pi-coding-agent/dist/core/exec.d.ts, version 1.7.0
/**
 * Result of executing a shell command.
 */
export interface ExecResult {
    stdout: string;
    stderr: string;
    /** Exit code, or 128 + signal number when a signal terminated the command (143 for SIGTERM). */
    code: number;
    /** The command was terminated by pi: timeout, abort, or output over `maxBuffer`. */
    killed: boolean;
    /** Output exceeded `maxBuffer`; stdout and stderr are incomplete and `code` is nonzero. */
    truncated: boolean;
}
```

Two rounds added the member to the two fakes that failed that day:
`2ebd69314f` for `package/search-fetch/pi-plugin`,
and `072e8c5009` for `package/pi-plugin/spawn`.
The other copies of the same fake were not swept,
which left `package/pi-plugin/thinking-default/src/mise.verify-extension.ts`,
a copy of guardrail's fake,
and `package/pi-plugin/current-time-context/src/pi-test-harness.ts`.

Why the compiler caught it:
each fake states the return type of its `exec`,
as `): Promise<ExecResult> {`,
so the answer it resolves is checked against the installed interface.
The recurrence check in
[Pi 1.3.0 `ExtensionAPI` member additions broke the verify fakes](#pi-130-extensionapi-member-additions-broke-the-verify-fakes)
above looks for members of `ExtensionAPI` itself,
and does not look inside the types its methods return.

### Fix

This branch's fix adds `truncated: false,` to both answers,
the value an empty probe output reports,
and the value five other fakes in the tree already report.
No cast was added and neither interface was loosened:
removing `registerEntryRenderer` from thinking-default's fake,
which the record's 1.3.0 section shows as the missing-member error,
turns the task red again,
so the two fakes are still checked against the whole installed interface.

### What the fakes are worth as guards

The same fake is built in more files than any one task shows,
as both trees show on the same commit:

```sh
# Repository root
rg --files-with-matches --glob '*.ts' ': ExtensionAPI = \{' package/pi-plugin package/search-fetch/pi-plugin
rg --files-with-matches --glob '*.ts' 'as unknown as ExtensionAPI' package/pi-plugin package/search-fetch/pi-plugin
```

Six files annotate their fake as `ExtensionAPI`,
and own every one of the 33 members the installed interface declares,
so a missing member is a compile error there.
Twenty-two files cast a partial fake with `as unknown as ExtensionAPI`,
and each omits between 9 and 32 of those 33 members:
the fewest behind a cast are current-time-context's harness and spawn's fake,
at 9 each.
Those fakes are invisible to this check,
and each of them needs a `typescript/no-unsafe-type-assertion` disable to compile,
which is where the drift hides.
`doc/troubleshooting/pi-extension-api-entry-renderer-fixture.md` records the same tradeoff for one of them,
and making one harness serve all of them is a design decision with three recorded options in issue 621,
which also carries this measurement's subject.

### Recurrence check

After any `@earendil-works/pi-coding-agent` bump,
run every plugin's type check rather than the four this record used to name:

```sh
# Repository root; one task per plugin package
for package in package/pi-plugin/*/ package/search-fetch/pi-plugin/; do
  ( cd "$package" && mise run lint:types ) || printf 'red: %s\n' "$package"
done
```

`TS2322` naming `ExecResult` means a fake's `exec` answer needs a member,
which the installed interface shows at `dist/core/exec.d.ts`;
`TS2741` naming `ExtensionAPI` means the interface itself grew a member.
Both are answered by reading the installed declaration,
never by casting the fake.

Upstream filing:
nothing to file;
Pi declares and implements the member,
and the consumer fake was the incomplete side.

## Pi 1.3.0 prompt options and the `before_agent_start` event split

### Symptom

Two packages failed for one dependency change
(measured at pre-fix `b710410e81`).

`mise run //package/pi-plugin/current-time-context:lint:types` reported `TS2322`
and `TS1360` in `src/pi-test-harness.ts`:

```text
src/pi-test-harness.ts(213,5): error TS2322: Type '{ cwd: string; selectedTools: never[]; [...] }' is not assignable to type 'NormalizedBuildSystemPromptOptions'.
  Property 'hiddenTools' is missing in type '{ cwd: string; selectedTools: never[]; [...] }' but required in type '{ selectedTools: string[]; hiddenTools: string[]; [...] }'.
src/pi-test-harness.ts(225,5): error TS1360: Type '{ type: "before_agent_start"; prompt: string; [...] }' does not satisfy the expected type 'BeforeAgentStartEvent'.
```

`tsc` reports the `TS2322` at `:213` alone while `hiddenTools` is missing;
supplying that member surfaces `TS2322` on the returned event
and the `TS1360` at the `satisfies BeforeAgentStartEvent` clause (`:225`).
Both codes come from this one drift.

`mise run //package/pi-plugin/terminal-title:lint:types` reported `TS2769`,
`TS2344`,
`TS2322`,
and `TS2352` in `src/index.ts` and `src/index.unit.test.ts`:

```text
src/index.ts(304,5): error TS2769: No overload matches this call.
  The last overload gave the following error.
    Argument of type '"before_agent_start"' is not assignable to parameter of type '"input"'.
src/index.ts(306,51): error TS2344: Type '"prompt"' does not satisfy the constraint '"messageType" | "systemPrompt" | "systemPromptOptions" | "type"'.
src/index.ts(314,13): error TS2322: Type 'unknown' is not assignable to type 'string'.
src/index.unit.test.ts(239,11): error TS2352: Conversion of type '{ type: "before_agent_start"; prompt: string; systemPrompt: string; systemPromptOptions: never; }' to type 'BeforeAgentStartEvent' may be a mistake because neither type sufficiently overlaps with the other. If this was intentional, convert the expression to 'unknown' first.
  Property 'messageType' is missing in type '{ type: "before_agent_start"; prompt: string; systemPrompt: string; systemPromptOptions: never; }' but required in type 'BeforeAgentStartUserEvent'.
```

At runtime the terminal-title handler titled custom-triggered runs `π Received prompt: undefined`,
because it read `event.prompt` from every run.

### Root cause

Installed `@earendil-works/pi-coding-agent` `1.3.0` changed two shapes,
and its installed declarations decide both.
`NormalizedBuildSystemPromptOptions` now requires `hiddenTools: string[]`
(`pi-coding-agent/dist/core/system-prompt.d.ts:39`,
optional on `BuildSystemPromptOptions` at `:16`):

```ts
// pi-coding-agent/dist/core/system-prompt.d.ts, version 1.3.0, selected declarations
    hiddenTools?: string[];
export type NormalizedBuildSystemPromptOptions = BuildSystemPromptOptions & {
    hiddenTools: string[];
```

`BeforeAgentStartEvent` split into user and custom variants behind a `messageType` discriminant
(`pi-coding-agent/dist/core/extensions/types.d.ts:728` to `:742`,
reachable as
`package/pi-plugin/terminal-title/node_modules/@earendil-works/pi-coding-agent/dist/core/extensions/types.d.ts`):

```ts
// pi-coding-agent/dist/core/extensions/types.d.ts, version 1.3.0, selected declarations
export interface BeforeAgentStartUserEvent extends BeforeAgentStartEventBase {
    messageType: "user";
    prompt: string;
    images?: ImageContent[];
}
export interface BeforeAgentStartCustomEvent extends BeforeAgentStartEventBase {
    messageType: "custom";
    message: CustomMessage;
}
export type BeforeAgentStartEvent = BeforeAgentStartUserEvent | BeforeAgentStartCustomEvent;
```

`prompt` now exists on the user variant only,
so the terminal-title handler parameter typed `Pick<BeforeAgentStartEvent, 'prompt'>` stopped type-checking
and `pi-test-harness.ts` could neither supply `hiddenTools`
nor construct an event without `messageType`.

### Fix

Commit `fce8efd40e` supplies `hiddenTools: []` and `messageType: 'user'` in
`package/pi-plugin/current-time-context/src/pi-test-harness.ts`,
the only construction site for both shapes in that package.
Commit `ad7a5a67b4` retypes the terminal-title handler parameter as `Readonly<BeforeAgentStartEvent>`,
narrows with `event.messageType !== 'user'`,
and returns without a title for custom runs,
with a new unit case covering the custom variant.
Tradeoff:
custom-triggered runs no longer get a prompt-based title
(they previously got the `π Received prompt: undefined` title),
while user runs keep their exact titles;
defaulting a placeholder title would fabricate a prompt that does not exist.

### Recurrence check

After any `@earendil-works/pi-coding-agent` bump run `mise run //package/pi-plugin/current-time-context:lint:types`,
`mise run //package/pi-plugin/terminal-title:lint:types`,
and `mise run //package/pi-plugin/terminal-title:test:unit`.
`TS2344`,
`TS2352`,
`TS1360`,
or `TS2322` naming `BeforeAgentStartEvent` or `NormalizedBuildSystemPromptOptions` means the shapes moved again;
read the installed declarations for which members each variant carries
before touching handlers.

Upstream filing:
nothing to file;
the class decision in [`deps-update-api-drift.md`](deps-update-api-drift.md) covers this incident.

## Pi 1.7.0 removed install telemetry and the setting that turned it off

### Symptom

The daily update moved `@earendil-works/pi-coding-agent` from 1.6.0 to 1.7.0.
The package's type check then failed with the error in section `Symptom`,
reproduced on this branch at `b7c3fd3320` for issue 6714:

```text
src/host-fixture-runtime.ts(139,5): error TS2353: Object literal may only specify known properties, and 'enableInstallTelemetry' does not exist in type 'Partial<Settings>'.
```

No other package was reported by the update,
and this round ran no repository-wide sweep,
so the only claim here is that no test failed.
`SettingsSchema` still carries `additionalProperties: true`,
so the same key in a fixture's `settings.json` was ignored rather than reported,
as `dist/core/settings-schema.js:312` of the installed package shows.

### Root cause

1.7.0 removed the reporting and the setting together.
Its own changelog names all four pieces (section `## [1.7.0] - 2026-11-27` of
`package/pi-plugin/openai-fast/node_modules/@earendil-works/pi-coding-agent/CHANGELOG.md`):

```text
- Removed telemetry reporting from pi for new installs and updates (`/api/report-install`), the `enableInstallTelemetry` setting (`SettingsManager.getEnableInstallTelemetry()` / `setEnableInstallTelemetry()`), and `PI_TELEMETRY`
```

Paths cited from here on are inside that installed package.
`enableInstallTelemetry` is gone from the settings schema,
which now runs `collapseChangelog`,
`enableAnalytics`,
`trackingId` and `packages`,
without it (`dist/core/settings-schema.d.ts:117-130`).
The two accessors are replaced by `getNotices()` and `setNotice(key, shown)`,
at `dist/core/settings-manager.d.ts:249-251`.
`dist/core/telemetry.js`,
the file that held the gate,
no longer ships.
The installed code no longer names `report-install`,
`reportInstallTelemetry` or `PI_TELEMETRY`,
which survive only in `CHANGELOG.md`.

What 1.6.0 did,
for the return path if a later release ever brings it back:

- The default was on,
  set as `enableInstallTelemetry: true`,
  at `dist/core/settings-defaults.js:31`,
  read through `getEnableInstallTelemetry()`,
  which reads `dist/core/settings-manager.js:822-824`.
- The only caller in `dist` (outside its bundled copy) was interactive mode,
  whose `getChangelogForDisplay` calls it twice:
  `reportInstallTelemetry` runs at `:1062` for a fresh install,
  and at `:1073` for an update with new changelog entries,
  in `dist/modes/interactive/interactive-mode.js`.
- That method returns early on `PI_OFFLINE`,
  then consults `isInstallTelemetryEnabled`,
  defined at `dist/core/telemetry.js:6-8`,
  which lets `PI_TELEMETRY` override the setting.
- The request is `void fetch('https://pi.dev/api/report-install?version=...')`,
  at `dist/modes/interactive/interactive-mode.js:1142`.

Neither path reaches an `InteractiveMode`,
because both fixtures build a `SettingsManager` and hand it to `createAgentSession`.
The line was load-bearing only for a person running pi interactively,
from a home that carried the setting,
and 1.7.0 leaves nothing to suppress in any mode.

### What the fixtures measured, before and after

Driving `getChangelogForDisplay` directly,
with the recorder in `host-fixture-telemetry.unit.test.ts` logging every outbound attempt:

- 1.6.0,
  setting absent,
  fresh install:
  one `fetch` to `https://pi.dev/api/report-install?version=1.6.0`.
- 1.6.0,
  setting absent,
  update with new entries:
  one such `fetch`.
- 1.6.0,
  `enableInstallTelemetry: false`,
  both arms:
  no request.
- 1.7.0,
  all four arms:
  no request,
  and `typeof getEnableInstallTelemetry` is `undefined`.

`package/pi-plugin/openai-fast/src/startup.unit.test.ts` starts the real CLI,
from a disposable home,
and it ran on 1.7.0 in three arms:

- `enableInstallTelemetry: false` with `--offline`,
  the same without `--offline`,
  and settings without the key and without `--offline`.

Every arm exited 0,
wrote nothing to stderr,
and recorded no outbound attempt.

The probe is a unit case,
at `package/pi-plugin/openai-fast/src/host-fixture-telemetry.unit.test.ts`,
which preloads a recorder into a `pi` child with `--import`.
The recorder logs every `fetch` call and every `net.Socket#connect`,
and refuses any host but loopback,
so an install report that came back fails the case,
rather than going out unrecorded.
Two control cases run under the same preload:
the exact 1.6.0 call shape,
which the recorder catches and refuses,
and a loopback connect,
which it records and leaves to the kernel.

### Fix

Commit `638fe9469a` deletes `enableInstallTelemetry: false`,
from `package/pi-plugin/openai-fast/src/host-fixture-runtime.ts`,
and from the `settings.json` a startup fixture writes.
It also notes there why nothing stands in for it,
and adds `host-fixture-telemetry.unit.test.ts` so the guarantee is measured,
not claimed.

The new case spawns two extra `node` children per run,
and its refusal must be provable,
so it costs more than deleting the line alone.
It would also fail on a future pi that reports something else at startup,
which is the point,
although that failure names the recorder rather than the setting.

### Recurrence check

After any `@earendil-works/pi-coding-agent` bump,
run:

```sh
# Repository root; separate commands preserve task boundaries
mise run //package/pi-plugin/openai-fast:lint:types
mise run //package/pi-plugin/openai-fast:test:unit
rg --fixed-strings enableInstallTelemetry package/
```

A `TS2353` that names `Partial<Settings>` means a setting was removed:
read `dist/core/settings-schema.d.ts` in the installed package for the key,
and `dist/core/settings-manager.d.ts` for the accessor that replaces it,
before deciding what a fixture needs.
A setting that suppressed a network request needs the request itself checked,
not the type,
so the guard case here fails when a fixture's pi reaches out at all.

### A second 1.7.0 drift the same check found

`test:unit` also fails two cases this round did not cause.
They are named here so the next reader does not read them as fallout:

- `shows fast providers only for configured sources: none, models`,
  at `package/pi-plugin/openai-fast/src/startup.unit.test.ts:101`,
  expects `result.stderr` to be empty,
  and receives pi's four-line `No models available` warning instead.
  The settings key is not the cause:
  two arms that differ only in whether that key is present produce byte-identical four-line stderr.
- the two cases whose name is:
  `builds priority native payload before callback stops transport`,
  at `package/pi-plugin/openai-fast/src/priority-stream-native.unit.test.ts:89`,
  expects `result.errorMessage` to carry the error the payload callback threw,
  and gets a deep-match diagnostic instead.

Both wait for their own fix.

### Left as found

Four other packages still pass `PI_TELEMETRY: '0'` to a `pi` child:

- `package/advisor/pi-plugin/src/verify-host.ts:273`,
- `package/pi-plugin/bash-poke/src/busy-agent-delivery.unit.test.ts:408`,
- `package/pi-plugin/model-retirement/src/verify-host.ts:272`,
- `package/pi-plugin/qwen-token-plan-individual/src/verify-host.ts:101`.

1.7.0 reads no such variable,
so each is inert,
and each of those four fixtures also sets `PI_OFFLINE: '1'`,
which 1.6.0's reporter already returned early on.
Removing them is a separate,
unapproved change,
because this incident was fixed forward inside one package.

## Open questions

- Provider-specific `toolChoice` relies on provider modules forwarding a value their
  `SimpleStreamOptions` type no longer declares.
  Switching model-review to per-API `stream()` options would make it typed,
  at the cost of importing non-lazy provider modules.
- `package/deps-update/cli` runs no type check after a dependency bump,
  so a restored `lint:types` still depends on someone running it.
  The 2026-10-20 drift batch this caused is recorded in [`deps-update-api-drift.md`](deps-update-api-drift.md).
