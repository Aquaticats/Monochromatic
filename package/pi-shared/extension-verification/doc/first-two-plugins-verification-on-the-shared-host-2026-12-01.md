# One fake Pi host and one verification runner, and the first two plugins' verification calling them

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Unapproved and non-final.
The work is on branch `feat/pi-shared-one-fake-pi-host-and-one-verification-runner-in-a-package-of-their-own-and-the-first-two-plugins-verification-calls-them`,
and the repository's owner declares completion.

## Manifests and the lock changed

Three `package.json` files changed,
and `pnpm-lock.yaml` was regenerated with the repository's own command,
`mise exec -- pnpm install --lockfile-only --offline`,
at 2026-12-01T09:31:00-05:00 (commit `fca6022952`):

- `package/pi-shared/extension-verification/package.json` is new,
  so the lock gained its importer;
- `package/search-fetch/pi-plugin/package.json` gained a `workspace:*` dependency on it;
- `package/pi-plugin/spawn/package.json` gained the same dependency.

The lock's diff holds those three importers and nothing else,
so the session that merges this branch runs no install:
`pnpm install --frozen-lockfile` now finds every importer and every specifier in the lock.
What is not in the lock is what a pre-merge checkout lacks until its own install runs:
the new package's `node_modules`,
and the two plugin folders' link to it.
This round made those links by hand,
as `pnpm` would,
so its own runs could start;
they are ignored files and an install replaces them.

## The fakes this round read

Measured on the branch's base commit,
`5acac42784`,
over `package/pi-plugin` and `package/search-fetch/pi-plugin`:

```sh
git grep -n 'as unknown as ExtensionAPI' origin/main -- package/pi-plugin package/search-fetch/pi-plugin | wc --lines   # 22
git grep -nE 'const (api|fake) *: *ExtensionAPI *=' origin/main -- package/pi-plugin package/search-fetch/pi-plugin | wc --lines  # 6
git ls-tree -r --name-only origin/main | rg -c '^(package/pi-plugin/[^/]+|package/search-fetch/pi-plugin)/src/mise.verify-extension.ts$'  # 15
```

So twelve and twenty-two is what a read of 2026-12-01 counted,
and the same count holds:
28 fakes,
22 cast and 6 typed,
over 15 `verify:extension` tasks.
The interface they fake is the installed `ExtensionAPI`,
read from `@earendil-works/pi-coding-agent` 1.7.0,
`dist/core/extensions/types.d.ts:1236`,
33 members:
`on`,
`registerTool`,
`registerCommand`,
`registerShortcut`,
`registerFlag`,
`getFlag`,
`registerMessageRenderer`,
`registerMarkdownTransformer`,
`registerEntryRenderer`,
`registerToolRenderer`,
`sendMessage`,
`sendUserMessage`,
`appendEntry`,
`setSessionName`,
`getSessionName`,
`setLabel`,
`exec`,
`getActiveTools`,
`getAllTools`,
`getSettings`,
`setActiveTools`,
`getCommands`,
`setModel`,
`getThinkingLevel`,
`setThinkingLevel`,
`registerProvider`,
`unregisterProvider`,
`registerMcpServer`,
`unregisterMcpServer`,
`getMcpServers`,
`registerVirtualModel`,
`unregisterVirtualModel`,
`events`.

### The six typed fakes

Each provides all 33 members and declares the object `const api: ExtensionAPI = { ... }`,
which is why a member Pi adds would fail only in those six.

- `package/pi-plugin/advisor/src/mise.verify-extension.ts:203`.
  Records `event:<event>`,
  `tool:<name>`,
  `command:<name>`,
  `shortcut:<shortcut>`,
  `flag:<name>`,
  `renderer:<customType>`,
  `entry-renderer:<customType>`,
  `tool-renderer:registered`,
  `message:<customType>`,
  `entry:<customType>`,
  `provider:<id>`,
  `unprovider:<name>`,
  `mcp-server:<name>`,
  `unmcp-server:<name>`,
  `virtual-model:registered`,
  `unvirtual-model:<provider>/<id>`,
  and `unevent:<event>` when the answer of `on` is called.
  Keeps a tool snapshot carrying whether each tool's `parameters.properties.question` exists.
  Reads answer `undefined`,
  `[]`,
  `{}` and the level `'off'`.
  Asserts the five expected names are present,
  then that the Advisor tool's question parameter exists.
- `package/pi-plugin/guardrail/src/mise.verify-extension.ts:151`.
  The same 33 members and the same names,
  reading the level `'high'` and recording `provider:complete-provider` for any provider object.
  Asserts one expected name,
  `event:tool_call`.
  Installs `HOME` through a disposable that restores it.
- `package/pi-plugin/thinking-default/src/mise.verify-extension.ts:139`.
  The same again,
  with `'high'` and the complete-provider marker.
  Asserts `event:session_start` and `event:model_select`.
- `package/pi-plugin/neuralwatt/src/mise.verify-extension.ts:98`.
  The same,
  with `'high'`,
  a provider identity of the name or the object's `id`,
  and a recorded `thinking-level:set`;
  the factory call is bounded at 15s because it reads a live listing.
  Asserts `provider:neuralwatt`,
  `event:session_start` and `event:session_shutdown`.
- `package/pi-plugin/qwen-token-plan-individual/src/mise.verify-extension.ts:88`.
  The same as `neuralwatt` without the thinking-level record.
  Asserts the provider name and the two session events.
- `package/search-fetch/pi-plugin/src/mise.verify-extension.ts:156` (before this round).
  The same 33 members,
  the level `'off'`,
  `provider:` rendered with `String(providerOrName)`,
  and a snapshot function for the registrations.
  Asserts two tool names are present and,
  unlike every other one of the fifteen,
  that no other registration exists.
  Sets `HOME` and changes the working folder to the throwaway folder,
  and restores neither.

### The twenty-two cast fakes

Each casts a partial object,
so none of them would report a member Pi adds,
and a few record a member whose signature Pi declares differently.

- `package/pi-plugin/advisor/src/extension.unit.test.ts:270`.
  Provides `on`,
  `registerTool`,
  `registerCommand`,
  `registerMessageRenderer`,
  `getActiveTools`,
  `setActiveTools`,
  `sendMessage`,
  `appendEntry`.
  Records tool names with their `execute`,
  command names with their handler,
  renderer types and event handlers per event.
  Asserts the registrations and then drives the recorded handlers.
- `package/pi-plugin/advisor/src/operation-failure-accounting.unit.test.ts:13`.
  Provides `on` (one handler per event) and `appendEntry`.
  Records the handlers and the appended entries.
  Asserts the ledger entry written at `session_shutdown` and the host error flag.
- `package/pi-plugin/agent-settled-notification/src/test-fixtures.ts:118`.
  Provides `on` alone,
  keeping an array per event.
  Asserts exactly one handler for `agent_settled`,
  no other event,
  and then drives the handler through an injected delivery boundary.
- `package/pi-plugin/ask-user-question/src/mise.verify-extension.ts:134`.
  Provides `registerTool` (captured whole) and `on` (the event name).
  Asserts one tool,
  its name,
  `executionMode: 'sequential'`,
  that its schema exposes `question`,
  and that the only event is `session_shutdown`.
- `package/pi-plugin/ask-user-question/src/tool.unit.test.ts:87`.
  Provides `on` and `registerTool` (captured with `execute` and `renderCall`).
  Asserts the tool's execution,
  the folder it is given,
  and the details of its result.
- `package/pi-plugin/bash-poke/src/test-fixtures.ts:195`.
  Provides `on` (a map of arrays),
  `registerMessageRenderer` (a map) and `sendMessage`
  (message and options,
  plus an optional spy the caller injects).
  Asserts what the renderers draw and which messages were sent.
- `package/pi-plugin/current-time-context/src/pi-test-harness.ts:162`.
  Provides 24 members:
  `on`,
  `registerTool`,
  `registerCommand`,
  `registerShortcut`,
  `registerFlag`,
  `getFlag`,
  `registerMessageRenderer`,
  `sendMessage`,
  `sendUserMessage`,
  `appendEntry`,
  `setSessionName`,
  `getSessionName`,
  `setLabel`,
  `exec`,
  `getActiveTools`,
  `getAllTools`,
  `setActiveTools`,
  `getCommands`,
  `setModel`,
  `getThinkingLevel`,
  `setThinkingLevel`,
  `registerProvider`,
  `unregisterProvider`,
  `events`.
  Records the registration names and captures the `before_agent_start` handlers.
  Asserts the event,
  then drives the handler and checks the hidden message's shape.
- `package/pi-plugin/goal/src/mise.verify-extension.ts:137`.
  Provides `on` (arrays per event),
  `registerCommand`,
  `registerTool` and `registerEntryRenderer`.
  Asserts exactly one command,
  no tool,
  exactly two entry renderers,
  and the exact event inventory with its handler counts.
- `package/pi-plugin/goal/src/completion.unit.test.ts:301`.
  Provides `on` (arrays per event) and `registerTool` (a count).
  Asserts no tool is registered and drives the settlement handlers.
- `package/pi-plugin/goal/src/lifecycle.unit.test.ts:105`.
  Provides `on` (one handler per event),
  `registerCommand` (its handler),
  `appendEntry` and `sendMessage`.
  Asserts the appended entry,
  the messages sent,
  and that no `agent_settled` handler exists.
- `package/pi-plugin/goal/src/terminal-renderer.unit.test.ts:42`.
  Provides `registerEntryRenderer` alone,
  keeping a map.
  Asserts what the renderer draws from a diagnostic.
- `package/pi-plugin/guardrail/src/index.unit.test.ts:96`.
  Provides `on` alone,
  keeping handlers per event.
  Asserts one `tool_call` handler and the decision it returns.
- `package/pi-plugin/model-retirement/src/mise.verify-extension.ts:322`.
  Provides `on` (event names and one handler) and `registerProvider`:
  a name with its config,
  or the whole provider object.
  Asserts the registrations and drives the `session_start` handler against a fixture registry.
- `package/pi-plugin/model-retirement/src/register-model-retirement.unit.test.ts:417`.
  Provides the same two members and records configs and wrapped providers.
  Asserts what the fixture registry reads before and after the call.
- `package/pi-plugin/neuralwatt/src/registration.unit.test.ts:101`.
  Provides `registerProvider` (the raw object) and `on` (per-event arrays,
  answering an unsubscribe
  that records itself).
  Asserts the provider's id and models,
  the two handlers,
  and the unsubscribe.
- `package/pi-plugin/qwen-token-plan-individual/src/registration.unit.test.ts:104`.
  The same as `neuralwatt`'s,
  for its own provider.
- `package/pi-plugin/spawn/src/pi-test-harness.ts:344`.
  Provides 24 members with `sendMessage` recording message and options,
  and wraps each captured handler for `session_start`,
  `session_shutdown` and `agent_end`.
  Asserts three registrations,
  then drives two handlers with fixture events and contexts.
- `package/pi-plugin/statusline/src/pi-test-harness.ts:146`.
  Provides `on` alone,
  capturing `after_provider_response`,
  `session_start` and `session_shutdown` handlers separately.
  Asserts the registration,
  then drives the handler with frozen `Date.now` and checks the footer.
- `package/pi-plugin/terminal-title/src/mise.verify-extension.ts:125`.
  Provides `on` alone,
  a map of handler arrays,
  and reads the first handler of any number.
  Asserts the titles written through the context.
- `package/pi-plugin/terminal-title/src/index.unit.test.ts:58`.
  The same shape as its verification's fake;
  asserts the titles for each event.
- `package/pi-plugin/thinking-default/src/index.unit.test.ts:98`.
  Provides `on` (one handler per event),
  `getThinkingLevel` and `setThinkingLevel` (recording).
  Asserts the two registrations and the levels set.
- `package/search-fetch/pi-plugin/src/extension.unit.test.ts:114`.
  Provides `registerTool` alone,
  keeping the names.
  Asserts the two tool names and that a third is absent.

### What is not a fake, and why the count is 28 and not more

- `package/pi-plugin/advisor/src/verify-host-fixture.ts` and
  `package/pi-plugin/bash-poke/src/busy-agent-host-fixture.ts` are extensions loaded into a real Pi host,
  registering scripted providers behind a guard variable.
- `package/pi-plugin/openai-fast/src/host-fixture-session.ts` drives real SDK sessions and reads
  the real `ExtensionAPI` the session hands it.
- `package/pi-plugin/rate-limit-fallback/src/mise.verify-extension.ts` starts two real `pi`
  processes in a disposable `HOME` and fakes nothing.

## The package and its name

`package/pi-shared/extension-verification`,
published as `@monochromatic-dev/pi-shared-extension-verification`.

The name follows the repository's rules:
one folder segment per word and each singular,
and the package name is `@monochromatic-dev/` plus the path under `package/` with `/` turned to `-`.
It sits in `package/pi-shared`,
the home the owner chose on 2026-12-01,
beside `model-review` and `subagent-driver`.
It says what the contents do:
it verifies built Pi extensions,
holding the fake host the verification runs against and the runner that runs it.

The way not taken is a name for the host alone,
`package/pi-shared/fake-pi-host`.
It reads well for the mechanism but not for the work,
and it hides the runner that every plugin's `verify:extension` task now imports;
the cost of the chosen name is that a reader who wants only the host finds it under a word about the verification.

## What the host offers, and what a plugin opts into

`createFakeExtensionHost(options)` returns `{ api, calls, registrations, handlersFor, handlerFor,
sentMessages, tools }`,
and `api` is an `ExtensionAPI` declared whole.

- Every member is implemented,
  so a member Pi adds,
  removes or retypes is a compile error in this package alone.
  Two siblings build the members,
  one for what registers something and one for what answers a read or changes state,
  and `fake-extension-host.ts` joins them into the interface's type;
  the join is the single place a new member must be answered.
- Every call is recorded with its member,
  its arguments and,
  for a registration,
  the name the fakes of 2026-12-01 compared.
  The names are exactly theirs,
  including `unevent:<event>` for the answer `on` gives back.
- Every handler is kept per event,
  in registration order,
  none dropped,
  so a duplicate is visible.
- `handlerFor({ event, lookup })` answers one handler by the lookup the plugin states,
  and the two lookups of 2026-12-01 are both available:
  `exactly-one` and `first`.
  An event with no handler,
  or a duplicate under `exactly-one`,
  throws `HandlerLookupError` naming the event,
  the count and the lookup.
  Moved on 2026-12-06:
  `handlerFor({ event })` answers the one handler an event carries,
  and an event that carries none or more than one throws `HandlerLookupError`,
  naming the event and the count.
  `lookup` is gone.
  A plugin that wants to pick one out of several reads `handlersFor()`.
  The sentences above name the two lookups as they stood on 2026-12-01.
- `sentMessages` and `tools` keep every message and every tool definition in order.

A plugin opts into three fields of `FakeExtensionHostOptions` beyond the two it must state:
`onMessageSent` (the spy `bash-poke` and `spawn` carry today),
`settings` (what `getSettings()` answers) and `mcpServers` (what `getMcpServers()` answers).

## The points this round decided nothing about

Issue 621 lists four defects in how the fakes verified,
and its triage comment of 2026-10-20 names two more decisions:
the strict lookup of a handler by type and scope,
and the contract for restoring process-wide state.
The owner's answer of 2026-12-01 says a round that builds the host decides neither the four nor the two,
and this round decided none of them:
each is a value a plugin states,
and `policy.ts` names the values with the plugins that behave that way.

- The unexpected registration (one of the four).
  `search-fetch` refused one;
  every other verification of that date named only what it expected,
  so an extra registration passed.
  `unexpectedRegistrations` is `'refused'` or `'accepted'`,
  and `search-fetch` states `refused`
  while `spawn` states `accepted`.
- The leak of the throwaway `HOME` and the working folder (one of the four),
  and the restore contract the triage comment names.
  `guardrail` set `HOME` and put it back;
  `search-fetch` set it,
  changed the working folder and restored neither;
  twelve of the fourteen verifications that faked the host set no `HOME` at all.
  `processState` is `'unchanged'`,
  `'home-restored'` or `'home-and-directory-left-changed'`,
  and the runner installs the throwaway folder only for the two
  that name one.
  `search-fetch` keeps its leak,
  `spawn` keeps setting only its own `PI_CODING_AGENT_DIR` through its own disposable,
  and no plugin's answer is imposed on another.
  Moved on 2026-12-06:
  `search-fetch` states `'home-restored'`,
  the value `'home-and-directory-left-changed'` is gone,
  and `installProcessState` installs a throwaway `HOME` and puts back the one it found.
  The sentences above name the values as they stood on 2026-12-01.
- The extra assertion hook one package had and no other (one of the four).
  Every plugin's own assertions now sit in its `afterRegistration`,
  so `advisor`'s tool-parameter check has a place that is not a new fake,
  and no other plugin gains it.
- The strict handler lookup,
  by type and by scope (one of the four,
  and the first of the triage comment's decisions).
  `agent-settled-notification` required exactly one handler for its event and threw on a second;
  `current-time-context`,
  `spawn`,
  `statusline` and `terminal-title` took the first of any number;
  `goal` counted every array.
  The host keeps every handler and the plugin picks `exactly-one` or `first`,
  so neither strictness nor scope is decided;
  the type is the plugin's own,
  named at the call,
  because only the plugin knows which event it registered against.
- How a provider registration is recorded (a divergence the issue lists).
  `guardrail` and `thinking-default` record `complete-provider` for any object;
  `advisor`,
  `neuralwatt` and `qwen-token-plan-individual` record the object's `id`;
  `search-fetch` records `String(providerOrName)`;
  `model-retirement` keeps the whole object and its config.
  `recordsProviderAs` takes the first three,
  and a plugin that keeps the object reads `calls('registerProvider')`.
  `search-fetch` states `name-or-string-form` and `spawn` states `name-or-provider-id`,
  each its own fake's rendering,
  though neither registers a provider at load.
- The thinking level a host reports before an extension sets one is not one of the six,
  but the fakes disagreed:
  `guardrail`,
  `neuralwatt`,
  `qwen-token-plan-individual` and `thinking-default` answered `'high'`,
  and `advisor`,
  `current-time-context`,
  `search-fetch` and `spawn` answered `'off'`.
  `thinkingLevel` is required,
  and both plugins this round moved state `'off'`.

## The two plugins this round moved, and why those

One whose fake was typed,
`package/search-fetch/pi-plugin`,
and one whose fake was cast,
`package/pi-plugin/spawn`.

The choice was measured two ways,
because "the most of the host" has two readings,
and they point differently.
Both counts are from the files,
read whole.

What each verification would use of the host's facilities,
counted one per facility a moved file would call or state:
registration recording,
handler capture,
the handler lookup,
a tool definition read,
a provider registration recorded,
the process-wide answer,
the unexpected filter,
the `requires` list and the `afterRegistration` hook.
The module guard and the answer line every verification uses are left out of every count.

- `agent-settled-notification` and `model-retirement` reach 6.
- `current-time-context`,
  `goal`,
  `spawn`,
  `statusline` and `terminal-title` reach 5.
- `advisor` and `ask-user-question` reach 4.
- `guardrail`,
  `neuralwatt`,
  `qwen-token-plan-individual` and `thinking-default` reach 2 to 3.

So no typed-and-cast pair reaches more than 7,
and four pairs reach 7:
`search-fetch` or `advisor` with `agent-settled-notification` or `model-retirement`.
The pair this round moved,
`search-fetch` with `spawn`,
reaches 6.

How many of the interface's 33 members each cast fake provides,
which is how much of the host's recording surface a move would exercise:

- `spawn` and `current-time-context` provide 24.
- `goal` provides 4;
  `bash-poke` 3;
  `model-retirement` 3;
  `ask-user-question` 2.
- `agent-settled-notification`,
  `statusline` and `terminal-title` provide 1.

Why `search-fetch` and `spawn` anyway:

- `search-fetch` is the only one of the 28 fakes that compared a flat registration list and refused
  a name it did not expect,
  and one of the two that changed the working folder.
  Moving it is what turns the strict filter and the leak into values a plugin states,
  and it is the only way to keep both of issue 621's defect points visible in a moved verification this round.
- `spawn` is one of the two cast fakes that provide 24 members,
  so it exercises the most of the host's recording surface any cast fake can,
  and its verification drives two lifecycle handlers with fixture events and contexts.
- Between them they use registration recording for two kinds,
  the strict filter,
  two of the three process-wide answers,
  handler capture,
  the handler lookup and the `afterRegistration` hook.

The way not taken is the one that scores higher by facility count:
`search-fetch` with `model-retirement`,
which reaches 7 instead of 6 and would exercise a provider registration recorded by identity.
It was not taken because `model-retirement`'s cast fake provides 3 of the 33 members,
so the move would prove less about the recording the host exists for,
and its verification is the one that reads a whole provider config back;
the cost of leaving it is that the provider recording stays unexercised by any moved verification this round,
which is a point issue 621 lists and which a later round can take with `neuralwatt`,
`qwen-token-plan-individual` or `model-retirement`.

## What the whole-interface check found

The typed one,
`search-fetch`,
provided all 33 members,
so the check found nothing in its fake.
What it did find is that its provider rendering,
`String(providerOrName)`,
records `[object Object]` for a provider object;
the plugin registers no provider at load,
so the verification never compared that name,
and the point stays that plugin's answer.

The cast one,
`spawn`,
was hiding three things that the whole interface reports:

- its `on` answered nothing,
  where Pi answers the way back out of the registration.
  The fake's signature was the wrong one and the cast made it compile.
  Nothing the plugin ships calls the answer,
  so no shipped behaviour changes;
  the verification's fake was the only thing wrong,
  and it is gone.
- its `registerProvider` knew only the name form,
  so a provider object would have been recorded as `provider:[object Object]`;
  the plugin registers no provider,
  so nothing was hidden from an assertion either.
- nine members were absent:
  `registerMarkdownTransformer`,
  `registerEntryRenderer`,
  `registerToolRenderer`,
  `getSettings`,
  `registerMcpServer`,
  `unregisterMcpServer`,
  `getMcpServers`,
  `registerVirtualModel` and `unregisterVirtualModel`.
  The plugin calls none of them,
  so the gap was in what the verification could see,
  not in what the plugin does.

No gap was mended by changing what the plugin ships:
both plugins' source is untouched,
and the only shipped files this round changed are the two `mise.verify-extension.ts` files and the two
`package.json` files that declare the new dependency.

## What a later round must know

- The subject names the extension in the answer line and in every failure,
  and the runner also uses it to name the throwaway folder.
- `expectedRegistrations` is compared without order,
  which is what every fake but `search-fetch` did.
  A plugin that wants an exact list states `unexpectedRegistrations: 'refused'`;
  leaving it `accepted` is a choice,
  not a default.
- A plugin whose verification sets no `HOME` states `processState: 'unchanged'`.
  `guardrail` states `'home-restored'` and `search-fetch` states `'home-and-directory-left-changed'`.
  Moved on 2026-12-06:
  `search-fetch` states `'home-restored'`,
  the value `'home-and-directory-left-changed'` is gone,
  and no value leaves `HOME` changed.
- A plugin that registers a provider states `recordsProviderAs` to match its own fake:
  `name-or-provider-id` for `advisor`,
  `neuralwatt` and `qwen-token-plan-individual`,
  `name-or-complete-provider-marker` for `guardrail` and `thinking-default`,
  and `name-or-string-form` for `search-fetch`.
  A plugin that keeps the whole registration reads `calls('registerProvider')`.
  Moved on 2026-12-06:
  `recordsProviderAs` is gone,
  and the host records a provider object by the `id` it declares.
  The values above name the fakes as they stood on 2026-12-01.
- A plugin whose fake answered `getThinkingLevel()` with `'high'` states `thinkingLevel: 'high'`.
- A plugin that reads a handler states its lookup at the call site:
  `exactly-one` for `agent-settled-notification`,
  `first` for `current-time-context`,
  `spawn`,
  `statusline` and `terminal-title`.
  `goal` counts arrays and reads `handlersFor`.
- A plugin that asserts something about a registered tool narrows `parameters` with its own guard;
  the host records the definition Pi was given and reads only its name.
- A plugin's `afterRegistration` is where its own assertions go.
  It is async,
  and a rejection fails the verification.
- `statusline` freezes `Date.now` and `agent-settled-notification` injects a delivery boundary;
  both stay in the plugin's file,
  beside the runner call.
- A plugin that also verifies artifacts beside the built module (`spawn` verifies its CLI) keeps
  those checks in its own file and calls the runner for the extension half.
- The `requires` option names exports a plugin's package promises beside its factory
  (`agent-settled-notification` and `goal` do this today).

## What was run, and what each run named

Every task through `mise run`,
each in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.

- `mise run //package/search-fetch/pi-plugin:verify:extension`,
  before the change,
  exit 0,
  printing `Pi Search Fetch extension verified: tool:web_search, tool:web_fetch`.
- `mise run //package/pi-plugin/spawn:verify:extension`,
  before the change,
  exit 0,
  printing `spawn-pi verified: extension registrations, Node CLI artifact, source CLI help, and inert built CLI help`.
- `mise run //package/search-fetch/pi-plugin:verify:extension`,
  after the change,
  exit 0,
  printing `Pi Search Fetch extension verified: tool:web_search, tool:web_fetch`.
- `mise run //package/pi-plugin/spawn:verify:extension`,
  after the change,
  exit 0,
  printing
  `spawn-pi verified: spawn-pi extension verified: event:session_start, event:session_shutdown, event:agent_end; Node CLI artifact; source CLI help; inert built CLI help`.
- `mise run //package/pi-shared/extension-verification:test:unit`,
  exit 0,
  naming five suites and 56 tests:
  `createFakeExtensionHost` with 25,
  `verifyBuiltExtension` with 14,
  `providerIdentity` with 9,
  `isExtensionModule` with 5 and `missingRequiredExports` with 3.
  The suite names and each test's name were read from the output with `MONOCHROMATIC_VERBOSE=true`.
- `mise run //package/pi-shared/extension-verification:lint:types`,
  exit 0.
- `mise run //package/pi-shared/extension-verification:lint:oxlint`,
  exit 0,
  printing `Found 0 warnings and 0 errors.`
- `mise run //package/search-fetch/pi-plugin:lint:types`,
  exit 0.
- `mise run //package/pi-plugin/spawn:lint:types`,
  exit 0.
- `mise run //package/pi-shared/extension-verification:format:oxlint`,
  the repository's own fixer,
  run over this package only.

The failing run kept as evidence is the package's own test suite before the fix of 2026-12-01T14:30:01-05:00:
`sets HOME to a throwaway folder and puts back the one it found` failed
with `expected '~' to not equal '~'`,
because the runner returned its promise from inside a `using` scope,
which ends when the async function returns.

## What this round did not verify, and why

- The other twelve verifications were not moved and were not run:
  they are later rounds' files,
  in sets that share no file.
- The new package's build was not exercised through Pi:
  nothing loads it in a real session,
  because its only consumers are verification tasks.
- The package is not covered at 100 percent by a coverage run:
  this round read the suites' names and saw them pass,
  and it did not measure line coverage.
- The two moved verifications were run on this machine only,
  where `HOME`,
  `PI_CODING_AGENT_DIR` and the scratch root are this account's;
  a machine with a different scratch root was not tried.
- The lock was regenerated but no install ran,
  so a frozen install was not exercised here;
  the lock's diff was read and holds the three importers.

## Choices this brief did not decide

- The package name,
  `extension-verification` rather than `fake-pi-host`:
  the way not taken names the mechanism and hides the runner,
  and costs a reader two files instead of one.
- The host requires `recordsProviderAs` and `thinkingLevel` instead of defaulting them.
  A default would have decided a point for the plugins that never state one;
  the cost is that a later plugin writes two fields it does not use.
- The runner takes `unexpectedRegistrations` and `processState` as required values,
  and installs a throwaway `HOME` only for the two values that name one.
  The alternative was the issue's proposed default of always installing one through a disposable,
  which would have changed `search-fetch`
  and `spawn` without a decision;
  the cost is that a plugin's verification can run with the user's own `HOME` when it states `unchanged`,
  which is what twelve of the fourteen did before.
- The registration names are string keys built in this package,
  and the two moved plugins write them as literals in their expected lists,
  as every fake did.
  Exporting key builders and using them in both places would remove the literals;
  it costs a round that touches every verification file.
- `installProcessState` is exported beside the runner,
  because a plugin's own further checks may need the folder the verification called `HOME`.
- A plugin's handler lookup names its type at the call site through a type parameter,
  with a documented lint suppression on that one type alias.
  The alternative was a cast helper per plugin;
  it costs one suppression in this package instead of nine.

## What was not run, and why

- `pnpm install` was not run,
  per the brief and the worktree rule;
  the lock was regenerated with `--lockfile-only --offline`,
  which writes the lock and no `node_modules`.
- `mise run toolchain:install` was not run.
- No container,
  no guest and no machine was started,
  and no ZFS,
  mount or service manager command was run.
- No release and no workflow was dispatched.
- `slopo:analyze` was not re-run:
  it reports the fake-host clusters,
  and this round moved two of the fourteen verifications,
  so a cluster report would still name the twelve that remain.

## Nothing is left running

No process,
unit,
container or guest of this round is left:
every command ran in a `systemd-run --user --scope` that ended when the command did,
no unit was started as a service,
and no machine was rented.

## The commits

- `3360aece4a` the package:
  the host,
  its evaluation siblings,
  the runner,
  the package tests,
  the README,
  the tasks and the manifests.
- `2070d3c3b1` `search-fetch`'s verification calls it.
- `f417347b07` `spawn`'s verification calls it.
- `fca6022952` the third process-wide answer,
  the disposal fix,
  and the regenerated lock.
- `9b1a67054c` this record,
  the README pointer,
  and the count of verifications that set no `HOME`.
- `8c5fbe030f` the first merge of `origin/main` at `00b0573b04`.
- `6c4071dbbc` the second merge of `origin/main` at `2b4d61d0c1`,
  after which every check was run again.

The work rests on `origin/main` at `2b4d61d0c1`,
whose commit time is 2026-12-01T09:44:39-05:00.

## The report this was written from

The same text,
with the run logs beside it,
is at
`~/temp/agent/pi-shared-one-fake-pi-host-and-one-verification-runner-in-a-package-of-their-own-and-the-first-two-plugins-verification-calls-them-scratch/keep/report.md`,
which expires a day after its last change;
this file is the record that stays.
