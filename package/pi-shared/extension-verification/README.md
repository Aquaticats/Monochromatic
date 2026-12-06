# @monochromatic-dev/pi-shared-extension-verification

One fake Pi extension host and one verification runner for this repository's Pi plugins.

Unapproved and non-final:
the package is on a branch,
and the repository's owner declares completion.

## What it is

Every Pi plugin's `verify:extension` task used to fake Pi's `ExtensionAPI` by hand.
A read of 2026-12-01 counted 28 such fakes over `package/pi-plugin` and `package/search-fetch/pi-plugin`:
six declared the fake with the interface's type,
and twenty-two cast a partial object with `as unknown as ExtensionAPI`.
The six typed fakes could not capture a handler at all,
because a broad `on` signature does not satisfy Pi's per-event overloads,
and the twenty-two would compile with a member Pi does not declare,
or without a member Pi does.

This package holds the one fake host those fakes become,
and the runner each verification calls.
`createFakeExtensionHost()` returns an `ExtensionAPI` declared whole against the installed Pi,
and `verifyBuiltExtension()` imports a built extension,
calls its factory against that host,
and compares what it registered.

## What the host offers

- The whole interface,
  typed from the installed `@earendil-works/pi-coding-agent`,
  so a member Pi adds is a compile error in this package and in no plugin.
- Every call an extension makes,
  recorded in arrival order with its arguments (`calls()`),
  and the registration names a verification compares (`registrations()`).
- Every handler per event,
  in registration order,
  none dropped (`handlersFor()`),
  and one handler read by a lookup the plugin states (`handlerFor()`).
- Every message an extension sends (`sentMessages()`),
  and every tool it registers (`tools()`).
- One event bus,
  built by Pi's own `createEventBus()`.

The registration names are the ones the fakes of 2026-12-01 compared:

- `event:<event>`,
  and `unevent:<event>` for the way back out of a registration
- `tool:<name>`,
  `command:<name>`,
  `shortcut:<shortcut>`,
  `flag:<name>`
- `renderer:<customType>`,
  `entry-renderer:<customType>`,
  `tool-renderer:registered`
- `message:<customType>`,
  `entry:<customType>`
- `provider:<identity>`,
  `unprovider:<name>`
- `mcp-server:<name>`,
  `unmcp-server:<name>`
- `virtual-model:registered`,
  `unvirtual-model:<provider>/<id>`

A markdown transformer adds no registration name,
because none of those fakes gave it one,
and a read or a state change records no name either.
Pi 1.8.0 added `appendUsage(record)` as such a state change:
the host records the call and the record it was given and adds no name to the list above.

## What a plugin opts into

A registration is recorded whether or not the plugin reads it back.
What only some plugins need is a field of `FakeExtensionHostOptions`:

- `onMessageSent`,
  the injected `sendMessage` spy `bash-poke` and `spawn` carry today;
- `settings`,
  what `getSettings()` answers while an extension registers;
- `mcpServers`,
  what `getMcpServers()` answers.

## What this package decides, and what a plugin does

Five points of the interface were faked differently,
and issue 621 lists four of them as defects.
This package decides none of them:

- `recordsProviderAs` is how `registerProvider()` renders.
  `name-or-provider-id` is what `advisor`,
  `neuralwatt` and `qwen-token-plan-individual` record,
  `name-or-complete-provider-marker` is what `guardrail` and `thinking-default` record,
  and `name-or-string-form` is what `search-fetch` records.
- `thinkingLevel` is what `getThinkingLevel()` answers before an extension sets one:
  `'high'` in four fakes of 2026-12-01 and `'off'` in four.
- `unexpectedRegistrations` is what a verification does with a registration it did not expect:
  `refused` (`search-fetch`) or `accepted`,
  which is what every other verification of that date did.
- `processState` is what a verification does with the process-wide state it runs under:
  `unchanged`,
  which twelve of the fourteen verifications that faked the host did,
  `home-restored` (`guardrail`),
  or `home-and-directory-left-changed` (`search-fetch`).
- the handler lookup is `exactly-one` (`agent-settled-notification`)
  or `first`,
  which `current-time-context`,
  `spawn`,
  `statusline` and `terminal-title` did.

`policy.ts` names each value with the plugins that behave that way,
so a round that moves one of them reads its answer off that file.

## How a plugin's verification calls it

```ts
// package/pi-plugin/advisor/src/mise.verify-extension.ts
import { verifyBuiltExtension } from '@monochromatic-dev/pi-shared-extension-verification/ts';

const { message } = await verifyBuiltExtension({
  subject: 'Advisor extension',
  builtExtensionUrl: new URL('../dist/final/node/index.mjs', import.meta.url).href,
  expectedRegistrations: [
    'tool:advisor',
    'command:advisor',
    'renderer:pi-advisor.review',
    'event:session_start',
    'event:before_agent_start',
  ],
  unexpectedRegistrations: 'accepted',
  processState: 'home-restored',
  host: { recordsProviderAs: 'name-or-provider-id', thinkingLevel: 'off' },
  afterRegistration: async function assertsTheQuestionParameter({ host }) {
    // the plugin's own assertions beside its fake, now here
  },
});
console.log(message);
```

`afterRegistration` is where a plugin drives a handler it captured,
reads a tool's parameter schema,
or checks an artifact beside the built module.
A rejection there fails the verification.

The package's own tests cover every exported function,
every member of the host,
and the runner's refusals.

## Tests

```sh
mise run //package/pi-shared/extension-verification:test:unit
```

## What a round that moves another plugin must know

- The subject names the extension in the answer and in every failure,
  and it also names the
  throwaway folder.
- `expectedRegistrations` is compared without order,
  as every fake but `search-fetch` did,
  and as counts:
  a name stated once and registered twice fails with `repeated <name>`,
  which is the registration a comparison over the names would miss.
  A plugin that means to register a name twice states that name twice,
  and a plugin that wants an exact list states `unexpectedRegistrations: 'refused'`.
- A plugin that refuses an unexpected registration states `unexpectedRegistrations: 'refused'`;
  leaving it `'accepted'` is a choice,
  not a default.
  `'accepted'` still refuses a name the expectation states once and the extension registers twice,
  because the expectation states the count.
- A plugin whose verification sets no `HOME` states `processState: 'unchanged'`;
  `search-fetch` states `'home-and-directory-left-changed'` and `guardrail` states
  `'home-restored'`.
- A plugin whose fake recorded a provider object's id states
  `recordsProviderAs: 'name-or-provider-id'`;
  `guardrail` and `thinking-default` state `'name-or-complete-provider-marker'`
  and `search-fetch` states `'name-or-string-form'`.
- A plugin that reads a handler states the lookup its own fake used at every call site,
  because the host keeps both answers.
- A plugin that asserts something about a registered tool narrows `parameters` from its own guard:
  the host records the definition Pi was given and reads only its name.

## What this round decided and did not

The report of the round that built this package and moved the first two plugins:
[the first two plugins' verification on the shared host](doc/first-two-plugins-verification-on-the-shared-host-2026-12-01.md).

The report of the round that moved the next four,
whose fakes each sat beside a unit test that keeps reading the same harness:
[four plugin verifications after the shared host](doc/the-four-plugin-verifications-after-the-shared-host-2026-12-06.md).

The report of the round that added the check holding the move finished,
with a row for each of the twelve verifications the earlier rounds moved:
[every plugin's verification calls the shared host](doc/every-plugin-verification-calls-the-shared-host-2026-12-06.md).

## What is open

- The four defects issue 621 lists stay as each plugin's own answer,
  which is what `policy.ts` keeps.
- Every plugin verification the check walks calls this package,
  and the check that holds that state refuses a hand-written fake:
  `pluginVerificationsThatFakePiByHand` walks every `mise.verify-extension.ts`
  under `package/pi-plugin` and `package/search-fetch/pi-plugin`.
  One verification is admitted without an import from this package:
  `rate-limit-fallback`'s,
  whose verification starts a real session through Pi's SDK,
  and real `pi` command-line processes in a disposable `HOME`,
  and reads what they printed.
- Three plugin folders declare no `verify:extension` task
  (`auto-mode`,
  `bash-poke` and `refresh-before-load`),
  and one task runs no file the check walks:
  `openai-fast`'s runs `host.unit.test.ts` against Pi's real SDK.
  `cost-dismissal`'s named `src/mise.verify-extension.ts` from `094f868e2b`
  (2026-10-29) until 2026-12-06,
  a file no round had written,
  so that task failed with `MODULE_NOT_FOUND` on every run;
  its verification calls this package now,
  and the check walks it like every other one.
- A scripted `exec` is not offered,
  because no verification of 2026-12-01 needed one.
