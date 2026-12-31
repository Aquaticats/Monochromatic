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

## How fast an extension loads and answers

`describeHowFastAnExtensionLoadsAndAnswers()` writes one plugin's speed test:
the suite,
a disposable folder,
and the test line naming the calls and the bound.
It calls `expectExtensionWithinTimesOfAnEmptyOne()`,
which runs a Node of its own that loads the built extension,
hands it a Pi that answers every member the plugins call,
and calls one handler a number of times,
and compares that run with a Node that loads an extension registering nothing,
the two taking turns.
The built file is read to find which host modules it imports;
the timed child loads those modules before the extension and reports the processor time that took and the whole run's
processor time on its last line,
both from `process.cpuUsage()`,
which counts every thread the process ever had,
including one that ended.
The parent takes the host module time off the run,
using one counter for both,
so the helper's live-thread `schedstat` reading does not decide this comparison.
The control loads no host module,
only an empty extension,
so every plugin is measured alike:
its own load and answers against an empty extension.
The host module names are read from the installed Pi's `dist/core/extensions/virtual-modules.js`:
they are the ones Pi provides to extensions from its own loaded copies,
inside Pi their import costs nothing of the plugin's time because the host already has them loaded.
A plugin that registers no event handler,
or whose only handler reads a model registry the fake host does not stand up,
passes `calls: 0` and no event,
so only its load is timed.
The timed child gets a throwaway `HOME`,
`TMPDIR` and working folder,
refuses `fetch` so no speed test opens a connection,
and sends a plugin's own standard output to standard error so its lines cannot end the wait.
Each bound is stated beside the ratios measured on unchanged code,
over turns of the subject and the control.

## Starting a real Pi host

Two plugin verifications boot the installed Pi CLI in a throwaway home instead of registering against the fake host:
`model-retirement` and `qwen-token-plan-individual`.
`src/a-disposable-pi-host.ts` holds what those runs share:

- `piCliPath()` resolves the installed Pi CLI bundle.
- `disposableHostEnvironment()` builds the child environment with only the throwaway home,
  offline flags and inherited `PATH`.
- `createDisposableHome()` creates the throwaway root,
  its home and agent directory,
  and writes the files the caller names;
  `removeDisposableHome()` deletes it.
- `readProbeSnapshots()` reads JSON probe records carrying the caller's marker through the caller's record guard.
- `runDisposableHost()` starts the child with its standard input closed and collects both output streams under the host timeout.

Each plugin keeps its own inputs:
its home prefix,
the files it writes,
its probe marker and its snapshot shape.
The module is exported through the package entry and importable by its `/ts/a-disposable-pi-host.ts` subpath.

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
  and the one handler an event carries (`handlerFor()`),
  refused when the event carries none or more than one.
- Every message an extension sends (`sentMessages()`),
  keeping the message Pi was given (its custom type,
  content,
  display flag and details) and the options beside it,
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

Two behaviours of the host decide two of the points issue 621 lists.
A provider registration records the provider's own `id`:
a name answers itself,
a provider object answers its own `id`,
and an argument that carries neither records `provider:complete-provider`.
An event's handler is read only where exactly one is registered:
`agent-settled-notification` required that on 2026-12-01 and threw on a second handler,
`current-time-context`,
`spawn`,
`statusline` and `terminal-title` took the first of however many were registered,
and none of them can state that reading now.
A plugin that wants the last handler registered,
or any other reading,
reads `handlersFor()` and picks its own.

Three of those points stay each caller's own answer:
an unexpected registration,
the process-wide state a verification changes,
and the thinking level a host reports before an extension sets one:

- `thinkingLevel` is what `getThinkingLevel()` answers before an extension sets one.
  The shared default is `'off'`,
  which all eighteen verifications that call this runner state on 2026-12-06
  (`policy.ts` says when a verification may state another value).
  `guardrail`,
  `neuralwatt`,
  `qwen-token-plan-individual` and `thinking-default` answered `'high'` on 2026-12-01
  because their own fakes did,
  and each now states the default with a sentence beside it saying what its extension does with the level:
  none of the four reads it while it registers.
- `unexpectedRegistrations` is what a verification does with a registration it did not expect:
  `refused` in seventeen of the eighteen verifications that call this runner,
  each of which names every registration its built extension makes,
  so a name nobody reviewed and a second handler on a listed event are both refused.
  `advisor` states `'accepted'`,
  and the reason it allows one sits beside that value,
  in its own verification file,
  naming the case in `package/advisor/pi-plugin/src/extension.unit.test.ts`
  that compares the recorded tools,
  commands,
  renderers and events exactly,
  at lines 309 to 317.
  A plugin that tolerates an unexpected registration records its own such check,
  in its own file,
  beside the value.
- `processState` is what a verification does with the process-wide state it runs under:
  `unchanged`,
  which twelve of the fourteen verifications that faked the host did,
  or `home-restored`,
  which temporarily clears `PI_CODING_AGENT_DIR` and uses a throwaway `HOME`.
  It restores both variables after the check.

`policy.ts` names each value with the plugins that behave that way,
so a round that moves one of them reads its answer off that file.

## How a plugin's verification calls it

```ts
// package/advisor/pi-plugin/src/verify-extension.ts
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
    'event:tool_result',
    'event:session_shutdown',
  ],
  // `advisor` allows a registration its list does not name, and the case in
  // `src/extension.unit.test.ts` beside this file is what refuses one.
  unexpectedRegistrations: 'accepted',
  processState: 'home-restored',
  host: { thinkingLevel: 'off' },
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

Each opt-in surface has a case named for it in `src/fake-extension-host.unit.test.ts`,
so a surface removed from the host is a `FAIL` line naming its case:
the injected `sendMessage` spy
(`records a sent message, keeps its options and calls the sendMessage spy the caller passed`),
tool-parameter inspection
(`keeps the parameter schema of a registered tool, so a plugin can read one parameter out of it`),
the settings a plugin reads while it registers,
the MCP servers it reads,
the virtual models it registers,
the renderers it registers,
a provider object's own `id`,
and an event's one handler.
The message record has a case of its own,
`keeps the content, the display flag and the details of a sent message, so a plugin test can assert what it delivered`:
a plugin's unit test asserts what its extension sent,
and the record kept only the custom type until 2026-12-06.

## Tests

```sh
pants --no-pantsd export-codegen //package/pi-shared/extension-verification:test.unit
```

## What a round that moves another plugin must know

- The subject names the extension in the answer and in every failure,
  and it also names the throwaway folder.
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
- Seventeen of the eighteen verifications that call this runner today state `'refused'`
  and name every registration their built extension makes,
  so a registration nobody named and a repeated one are both refused.
  `advisor` states `'accepted'`,
  because its own `extension.unit.test.ts` compares the recorded tools,
  commands,
  renderers and events exactly;
  the reason sits beside the value in that plugin's verification file.
  A plugin that comes to tolerate an unexpected one states `'accepted'`,
  and beside the value it records the check that notices such a registration,
  naming that check's file,
  test name and line.
- A plugin whose verification sets no `HOME` states `processState: 'unchanged'`;
  a plugin that reads the active Pi profile during registration states `'home-restored'`.
  The latter includes `ask-user-question`,
  `bash-poke`,
  `guardrail`,
  `openai-fast`,
  `rate-limit-fallback` and `search-fetch`.
  Neither setting leaves a changed home or agent directory.
- A plugin registers a provider object,
  a name or neither,
  and the host records the object's own `id`,
  the name itself,
  or `complete-provider`;
  no caller states a rendering.
- A plugin that reads a handler names its event at the call site,
  and the event must carry exactly one handler;
  a plugin that wants to pick among several reads `handlersFor()`.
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

The report of the round that answered issue 621's eighth criterion,
which was one `pants --no-pantsd export-codegen //:slopo.analyze` on `main` at `e79018cac0`,
with the run's three steps and their times,
every cluster of the new report that holds a unit from a plugin's verification files,
or from this package,
and the four clusters whose units are two plugins' fake-host members:
[the report of 2026-12-06 still pairs two plugins' fake hosts](doc/the-slopo-report-of-2026-12-06-still-pairs-two-plugins-fake-hosts.md).

The report of the round that moved those four fixtures onto this package,
with the slopo re-run that shows no cluster pairing two plugins' fake-host members:
[the four plugins' unit tests move onto the shared host](doc/the-four-plugins-unit-tests-move-onto-the-shared-host-2026-12-06.md).

## What is open

- Two of the four defects issue 621 lists stay as each plugin's own answer,
  which is what `policy.ts` keeps.
  The two the host decides are how a provider registration records,
  and that an event must carry exactly one handler for a verification to read it.
- Every plugin verification the check walks calls this package,
  and the check that holds that state refuses a hand-written fake:
  `pluginVerificationsThatFakePiByHand` walks every `verify-extension.ts`
  under `package/pi-plugin` and `package/search-fetch/pi-plugin`.
  One verification starts real processes:
  `rate-limit-fallback`'s runs a real session through Pi's SDK
  and real `pi` command-line processes in a disposable `HOME`,
  and reads what they printed.
  It calls this package all the same,
  because the comparison of the names its factory registers now runs first in its task,
  so no walked file is exempt from importing this package.
- Two plugin folders declare no `verify:extension` task
  (`auto-mode` and `refresh-before-load`),
  and each records the decision in its own README:
  `auto-mode` has no extension for Pi to load
  (`package.json` names no `pi.extensions` and its entry exports nothing),
  and `refresh-before-load` is loaded from TypeScript source and builds no file,
  so neither has a built extension this runner could import;
  the unit case `registers the reload command and the two handlers, and starts no refresh of its own`
  compares the second one's two event names and its command name exactly.
  One task ran no file the check walks until 2026-12-06:
  `openai-fast`'s ran `host.unit.test.ts` against Pi's real SDK,
  and its verification calls this package now too,
  stating the companion count Pi's own catalog gives and
  `unexpectedRegistrations: 'refused'` for a registration its list does not name
  (`package/pi-plugin/openai-fast/src/verify-extension.ts`).
  `cost-dismissal`'s named `src/mise.verify-extension.ts` from `094f868e2b`
  (2026-10-29) until 2026-12-06,
  a file no round had written,
  so that task failed with `MODULE_NOT_FOUND` on every run;
  its verification calls this package now,
  and the check walks it like every other one.
- Issue 621's eighth criterion holds on this branch:
  the four clusters the report of 2026-12-06 paired
  (`e9bc3353c26f`,
  `25408171fbca`,
  `55452bb92cf6` and `374751ad7603`) are gone from the re-run of 2026-12-06T19:58:24,
  and no cluster of that report has two plugins' fake-host members as its units.
  Every other criterion of the issue holds on the tree this round merged too,
  each answered by a read or a task run the page named below lists,
  so the round's last commit writes the issue's closing line.
  The four plugin unit tests read this package's host now:
  `agent-settled-notification`'s `test-fixtures.ts`,
  `current-time-context`'s `test-support.ts`,
  `spawn`'s `test-fixtures.ts` and `statusline`'s `test-fixtures.ts`
  keep only the events and contexts their own cases need.
  Two hand-written fakes are outside this round's question and stay:
  `bash-poke`'s `test-fixtures.ts`,
  which sits in no cluster of either report,
  and fourteen files whose names end `.test.ts` under `package/pi-plugin` and `package/search-fetch`,
  which the report does not index at all.
  The check that holds the verifications walks neither:
  `pluginVerificationsThatFakePiByHand` reads `verify-extension.ts` alone,
  so nothing refuses a new hand-written fake in a fixture file yet.
  The page named here states the re-run's numbers and answers what that report left open:
  [the four plugins' unit tests move onto the shared host](doc/the-four-plugins-unit-tests-move-onto-the-shared-host-2026-12-06.md).
- A scripted `exec` is not offered,
  because no verification of 2026-12-01 needed one.
