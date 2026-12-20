# Four Pi plugin verifications after the shared host, and the fakes they retired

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
The work is on branch `refactor/pi-shared-subagent-driver-the-four-pi-plugin-verifications-that-captured-a-handler-call-the-shared-host`,
and the repository's owner declares completion.

Written from the run's own logs,
which stand in `~/temp/agent/pi-shared-subagent-driver-the-four-pi-plugin-verifications-that-captured-a-handler-call-the-shared-host-scratch/keep/` and expire a day after their last change.
Every measurement below was taken on this branch,
on this machine.

## What moved

The `verify:extension` tasks of `agent-settled-notification`,
`current-time-context`,
`statusline` and `terminal-title` now call `verifyBuiltExtension` from `@monochromatic-dev/pi-shared-extension-verification/ts`,
and no file of the four fakes Pi's extension interface any more.
Each plugin's own assertions,
fixtures and context stand beside that call,
in its own `afterRegistration`.

The fakes this round retired,
with the line each one cast,
measured on `origin/main` at `7849f64ebc` (the base this work rests on):

- `package/pi-plugin/agent-settled-notification/src/test-fixtures.ts:118`,
  `} as unknown as ExtensionAPI;`,
  the fake `createFakePiHarness` builds;
- `package/pi-plugin/current-time-context/src/pi-test-harness.ts:162`,
  `} as unknown as ExtensionAPI;`,
  the fake `fakePiApi` builds;
- `package/pi-plugin/statusline/src/pi-test-harness.ts:146`,
  `} as unknown as ExtensionAPI;`,
  the fake `fakePiApi` builds;
- `package/pi-plugin/terminal-title/src/mise.verify-extension.ts:125`,
  `} as unknown as ExtensionAPI;`,
  the fake `createFakePiApi` in the verification file itself,
  whose `getHandler` at line 181 read the first handler of any number.

The three whose fake sits beside a unit test keep that file and its exports:
`agent-settled-notification`'s `test-fixtures.ts`,
`statusline`'s and `current-time-context`'s `pi-test-harness.ts`.
`terminal-title`'s fake lived in the verification file,
so it went with the move.

## What each verification states, and what decided it

The values are each plugin's own answer,
read off the code on `origin/main`,
never off a default.
`policy.ts` names every value with the plugins that behaved that way.

### The handler lookup

Moved on 2026-12-06:
the host reads a handler only where exactly one is registered,
`lookup` is gone,
and a plugin that wants one of several reads `handlersFor()`.
The statements below name the lookups as they stood on the day of this round.

- `agent-settled-notification` states `exactly-one` at `src/mise.verify-extension.ts:221` (the factory's registration) and at line 253 (the registration carrying the injected delivery boundary).
  Its old file threw `built default extension did not register exactly one agent_settled handler` at line 183 when the event carried more than one,
  which is that lookup.
- `current-time-context` states `first` at `src/mise.verify-extension.ts:98`.
  Its old `getBeforeAgentStartHandler` destructured the first element of the captured array and threw only when there was none,
  which is `first`.
- `statusline` states `first` at `src/mise.verify-extension.ts:174`.
  Its old `getAfterProviderResponseHandler` did the same,
  which is `first`.
- `terminal-title` states `first` at `src/mise.verify-extension.ts:205` and line 212.
  Its own `getHandler` at old line 181 read `const [handler,] = handlers;` at line 193,
  which is `first`.

### An unlisted registration

- `agent-settled-notification` states `unexpectedRegistrations: 'refused'` at line 317.
  Its old file registered the default factory against a fake,
  refused any event other than `agent_settled` (old lines 175 to 181) and required exactly one handler for it (old line 183),
  so a registration it did not list failed there.
- `current-time-context` states `accepted` at line 159:
  its old file asked `harness.registrations.includes(EXPECTED_REGISTRATION)`,
  so an extra registration passed.
- `statusline` states `accepted` at line 226:
  its old file asked the same question of its own list.
- `terminal-title` states `accepted` at line 265:
  its old file asked whether each of the two tool events was present,
  and never for the absence of anything else.
  That also means the four other events the extension registers (`session_start`,
  `session_shutdown`,
  `agent_end`,
  `before_agent_start`) are not required by its verification,
  though its own unit test asserts all six at `src/index.unit.test.ts:135` to 150.
  Widening that list would change what the verification proves,
  which this round did not decide.

### The process-wide state

All four state `processState: 'unchanged'` (lines 319,
161,
229,
267):
none sets `HOME`,
and none moves the working folder.
`statusline` still freezes `Date.now` at `NOW_MS` inside its own `using` disposal,
which is its own state and is restored by its own handle.

### The two points the extension reads nowhere

Moved on 2026-12-06:
the host records a provider object under its own `id` for every caller,
so `recordsProviderAs` is gone and the four verifications state `thinkingLevel` alone.
The section below records what they stated on the day of this round.

All four state `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'` in one `HOST_OPTIONS` constant (lines 75 and 76,
68 and 69,
80 and 81,
77 and 78),
which the runner receives and which the second host `agent-settled-notification` builds receives too.
Neither is read by any of the four extensions:

```sh
# Repository root, on this branch
rg -n 'getThinkingLevel|registerProvider' \
  package/pi-plugin/agent-settled-notification/src \
  package/pi-plugin/current-time-context/src \
  package/pi-plugin/statusline/src \
  package/pi-plugin/terminal-title/src
```

answers only `package/pi-plugin/current-time-context/src/pi-test-harness.ts:149` and lines 155 and 158:
the harness of a unit test answers a level and records provider names,
and no extension file names either member.
The values chosen:
`'off'`,
which is what `current-time-context`'s own fake answered and what the fakes of `advisor` and `spawn` answered;
`'name-or-provider-id'`,
the rendering that records a provider's own id,
which is what `advisor`,
`neuralwatt` and `qwen-token-plan-individual` record.
The installed interface names both members at `package/pi-plugin/agent-settled-notification/node_modules/@earendil-works/pi-coding-agent/dist/core/extensions/types.d.ts:1358` (`getThinkingLevel(): ThinkingLevel`) and line 1416 (`registerProvider(provider: Provider): void`),
and `ThinkingLevel` is `"off" | "minimal" | "low" | "medium" | "high" | "xhigh" | "max"` at `.../@earendil-works/pi-agent-core/dist/types.d.ts:300`.
The way not taken is `'high'`,
which four other fakes answered:
since no extension of the four reads the level,
either value costs nothing here,
and the only consequence is that a later change making one of them read it states its own value.

## What the whole-interface check found in each cast fake

The installed interface declares 34 members,
`events` among them,
counted from the declaration above (the union `ExtensionMemberName` excludes `events`,
which is where the count of 33 in an earlier record comes from).

- The three one-member fakes (`agent-settled-notification`,
  `statusline`,
  `terminal-title`) provided `on` alone,
  so 33 members were absent from what their verifications could see:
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
  `appendUsage`,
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
- The same three typed `on` as `(event: string, handler) => void`,
  where Pi declares one overload per event and answers the way back out of the registration:
  for `agent_settled` the declaration reads `on(event: "agent_settled", handler: ExtensionHandler<AgentSettledEvent>): () => void`,
  at line 1261.
  A verification that never called the answer saw nothing wrong,
  and the cast made it compile.
- `current-time-context` provided 24 of the 34 and lacked the same 10:
  `registerMarkdownTransformer`,
  `registerEntryRenderer`,
  `registerToolRenderer`,
  `appendUsage`,
  `getSettings`,
  `registerMcpServer`,
  `unregisterMcpServer`,
  `getMcpServers`,
  `registerVirtualModel`,
  `unregisterVirtualModel`.
  Its `on` answered `void` where Pi answers `() => void`;
  its `setThinkingLevel(level: string)` took a wider type than Pi's `ThinkingLevel`;
  its `sendUserMessage(content: unknown)` and `setModel(model: unknown)` took an untyped argument;
  its `exec(command, args)` dropped Pi's `options?: ExecOptions`;
  its `registerTool(tool: { name })` took a name alone where Pi takes a `ToolDefinition`;
  its `appendEntry(customType)` dropped Pi's `data`;
  and its `registerProvider(name: string)` knew only the name form,
  where Pi also takes a `Provider`.

Every one of those gaps was in what a verification could see,
not in what a plugin does:
each of the four extensions calls `on` alone,
which its own source shows,
and no plugin's shipped file changed in this round.
The mend is the move itself:
the fake is gone,
and the host the verification now registers against is typed whole against the installed Pi,
in this package.

The check that compiles it ran green on this branch:
`mise run //package/pi-shared/extension-verification:lint:types` (exit 0) and `...:test:unit` (exit 0,
five suites,
62 `[PASS]` lines,
no `[FAIL]`).

## The control, and why it is not a new test

These four casts compile by construction,
so no control in this tree reproduces their red:
a check of the whole interface cannot fail on a tree whose four fakes are cast partial objects.
What this round planted instead is one fault per plugin,
in the extension's own source,
chosen to break the assertion that plugin alone makes.
Each fault was planted uncommitted,
the red was kept,
and the fault was removed before any commit.

The two reds name the same thing in every case.

### A second `agent_settled` handler

Fault:
a second `pi.on('agent_settled', ...)` inside `registerAgentSettledNotification`.

- Before the move,
  exit 1:
  `Error: built default extension did not register exactly one agent_settled handler` (`keep/red-before-move-agent-settled-notification-second-handler-2026-12-06T09:37:25-05:00.log`).
- After the move,
  exit 1:
  `HandlerLookupError: event "agent_settled" carries 2 handler(s), and this verification reads it as "exactly-one"` (`keep/red-after-move-agent-settled-notification-second-handler-2026-12-06T09:45:02-05:00.log`).

### A footer value other than the one asserted

Fault:
the provider response handler prefixed every status text with the word `planted`.

- Before the move,
  exit 1:
  `Error: unexpected pi-statusline status: planted anthropic tokens <error>60% left →120%</error> (40s)` (`keep/red-before-move-statusline-planted-footer-2026-12-06T09:38:10-05:00.log`).
- After the move,
  exit 1:
  the same line and the same footer text (`keep/red-after-move-statusline-planted-footer-2026-12-06T09:54:29-05:00.log`).

### A title built from the wrong argument

Fault:
the start handler cached `{ command: event.toolName }` instead of `event.args`,
so the completion title was built from the tool name.

- Before the move,
  exit 1:
  `Error: expected completion title π Ran ls -l, got π Ran bash` (`keep/red-before-move-terminal-title-wrong-argument-2026-12-06T09:38:36-05:00.log`).
- After the move,
  exit 1:
  the same line (`keep/red-after-move-terminal-title-wrong-argument-2026-12-06T09:55:06-05:00.log`).

### A returned message of another custom type

Fault:
`CURRENT_TIME_CONTEXT_TYPE` changed to `'current-time-context-planted'`.

- Before the move,
  exit 1:
  `Error: unexpected custom type: current-time-context-planted` (`keep/red-before-move-current-time-context-other-custom-type-2026-12-06T09:39:02-05:00.log`).
- After the move,
  exit 1:
  the same line (`keep/red-after-move-current-time-context-other-custom-type-2026-12-06T09:55:21-05:00.log`).

## The readers this round did not delete

No unit test changed and no harness export went.
What remains,
measured with `rg -n` over each package's `src`:

- `getOnlyHandler`,
  declared at `agent-settled-notification/src/test-fixtures.ts:143`,
  is read by `settled-notification-registration.unit.test.ts:29` and called at line 115.
- `createFakePiHarness`,
  declared at `test-fixtures.ts:90`,
  is read by the same test at lines 27,
  102 and 136.
- `getAfterProviderResponseHandler`,
  declared at `statusline/src/pi-test-harness.ts:171`,
  is read by `statusline/src/index.unit.test.ts:12` and called at lines 80,
  100,
  126 and 146.
- `fakePiApi` stays in both harness files and is read by `statusline/src/index.unit.test.ts:64`,
  76,
  96,
  122 and 142,
  and by `current-time-context/src/index.unit.test.ts:21` and 30.
- `current-time-context`'s harness is untouched as a file,
  and its unit test still reads `getBeforeAgentStartHandler`,
  `createBeforeAgentStartEvent` and `createExtensionContext`.
- `terminal-title`'s unit test keeps its own mock,
  `createMockApi` at `src/index.unit.test.ts:35` and its own `getHandler` at line 100;
  the verification file's fake and `getHandler` are gone because they lived there.
  - `agent-settled-notification/src/mise.verify-pi-runtime.ts` still reads `createAgentSettledEvent` and `createExtensionContext` from the same fixtures file.

The only verification files that still name a harness are `current-time-context`'s and `statusline`'s,
and each names it for fixtures and context,
never for a fake Pi API:
`fakePiApi` is imported by no verification file of the four.

## What each file keeps beside the runner call

- `agent-settled-notification`:
  the bundle-text refusal (`assertsNothingLodgedInBundle`),
  which runs before the runner imports the file,
  and the injected delivery boundary,
  which builds a second host from this package and drives exactly one settlement through it.
  The factory's own registration is read with `exactly-one` for its count,
  because the factory delivers through the real service and must not be driven by a verification.
- `current-time-context`:
  the `before_agent_start` event and context fixtures,
  and the message checks (`customType`,
  string content,
  `isTimeContextContent`,
  `display: false`).
- `statusline`:
  `Date.now` frozen at `NOW_MS`,
  the Anthropic headers that instant produces,
  the status key,
  and the footer expectation.
- `terminal-title`:
  the title-capturing context,
  the two tool lifecycle events,
  and the completion title expectation.

## The answer lines, before and after

- `agent-settled-notification`,
  before:
  `agent-settled-notification extension verified: one notify-send request naming the agent folder after agent_settled`;
  after:
  `agent-settled-notification extension verified: event:agent_settled; one notify-send request naming the agent folder`.
- `current-time-context`,
  before:
  `current-time-context extension verified: event:before_agent_start, hidden <time>HH:MM</time>`;
  after:
  `current-time-context extension verified: event:before_agent_start; hidden <time>HH:MM</time> message`.
- `statusline`,
  before:
  `pi-statusline extension verified: event:after_provider_response, anthropic tokens 60% left →120% (40s)`;
  after:
  `pi-statusline extension verified: event:session_start, event:session_shutdown, event:after_provider_response; anthropic tokens <error>60% left →120%</error> (40s)`.
- `terminal-title`,
  before:
  `terminal-title extension verified: completed bash title π Ran ls -l`;
  after:
  `terminal-title extension verified: event:tool_execution_start, event:tool_execution_end, event:session_start, event:session_shutdown, event:agent_end, event:before_agent_start; completed bash title π Ran ls -l`.

Each file prints the runner's line,
which names every registration the built factory made,
and then the assertion that file alone makes,
so the answer still says what the package proved beyond registration.

## The dependency, and why it moved

`doc/decision/npm-publishing.md`,
section "Published surface is the built artifact",
says "Workspace dependencies that the dist bundles move to `devDependencies`".
No built bundle of the four imports the verification package:

```sh
# Repository root, on this branch
rg -n 'pi-shared-extension-verification' \
  package/pi-plugin/agent-settled-notification/dist/final/node/index.mjs \
  package/pi-plugin/current-time-context/dist/final/node/index.mjs \
  package/pi-plugin/statusline/dist/final/node/index.mjs \
  package/pi-plugin/terminal-title/dist/final/node/index.mjs
```

answers nothing (exit 1).
So each of the four manifests moves `@monochromatic-dev/pi-shared-extension-verification` from `dependencies` to `devDependencies`,
and the lock was regenerated with `mise exec -- pnpm install --lockfile-only --offline` (exit 0,
`keep/lockfile-regeneration-2026-12-06T09:49:52-05:00.log`).
Its diff holds the four importers and nothing else,
each with the entry removed from `dependencies` and added to `devDependencies`:

  - `package/pi-plugin/agent-settled-notification`;
  - `package/pi-plugin/current-time-context`;
  - `package/pi-plugin/statusline`;
  - `package/pi-plugin/terminal-title`.

`package/pi-plugin/spawn` and `package/search-fetch/pi-plugin` declare the same package under `dependencies` and are not this round's files,
so they were left as `main` has them.

## What was run

Every task through `mise run`,
each in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.
Suite and test names were read from the output under `MONOCHROMATIC_VERBOSE=true`.

### Before the first edit, and after it

- `mise run //package/pi-plugin/agent-settled-notification:verify:extension`,
  exit 0 before (`keep/before-verify-extension-agent-settled-notification-2026-12-06T09:35:33-05:00.log`) and exit 0 after (`keep/final-verify-extension-agent-settled-notification-2026-12-06T09:50:33-05:00.log`).
- `mise run //package/pi-plugin/current-time-context:verify:extension`,
  exit 0 before (`keep/before-verify-extension-current-time-context-2026-12-06T09:35:56-05:00.log`) and exit 0 after (`keep/after-verify-extension-current-time-context-2026-12-06T09:46:12-05:00.log`).
- `mise run //package/pi-plugin/statusline:verify:extension`,
  exit 0 before (`keep/before-verify-extension-statusline-2026-12-06T09:36:15-05:00.log`) and exit 0 after (`keep/final-verify-extension-statusline-2026-12-06T09:53:46-05:00.log`).
- `mise run //package/pi-plugin/terminal-title:verify:extension`,
  exit 0 before (`keep/before-verify-extension-terminal-title-2026-12-06T09:36:32-05:00.log`) and exit 0 after (`keep/after-verify-extension-terminal-title-2026-12-06T09:47:54-05:00.log`).
- `mise run //package/pi-plugin/agent-settled-notification:verify:pi-runtime`,
  exit 0,
  `agent-settled-notification Pi-loader verification passed` (`keep/final-verify-pi-runtime-agent-settled-notification-2026-12-06T09:52:32-05:00.log`).

### Every check after the edits

- `agent-settled-notification`:
  `lint:types` exit 0 (`keep/final-lint:types-agent-settled-notification-2026-12-06T09:50:53-05:00.log`),
  `lint:oxlint` exit 1 with no finding in this round's file (`keep/final-lint:oxlint-agent-settled-notification-2026-12-06T09:50:58-05:00.log`),
  `test:unit` exit 0 with ten suites and 53 `[PASS]` lines and no `[FAIL]`
  (`keep/final-test:unit-agent-settled-notification-2026-12-06T09:51:26-05:00.log`).
  The ten suites,
  read from that output,
  are `agentSettledNotification`,
  `deliverSettledNotification`,
  `lodgedImportsIn`,
  `notificationArguments`,
  `notificationBody`,
  `notificationFailureReason`,
  `notificationInvocation`,
  `registerAgentSettledNotification`,
  `runNotificationProcess` and `suppression placement`.
- `current-time-context`:
  `lint:types` exit 0,
  `lint:oxlint` exit 1 with no finding in this round's file (`keep/after-lint-oxlint-current-time-context-2026-12-06T09:46:32-05:00.log`),
  `test:unit` exit 0 with `currentTimeContext` and `formatTimeContext`,
  9 `[PASS]` lines,
  no `[FAIL]` (`keep/final-test:unit-current-time-context-2026-12-06T09:54:04-05:00.log`).
- `statusline`:
  `lint:types` exit 0,
  `lint:oxlint` exit 1 with no finding in this round's file (`keep/after-lint-oxlint-statusline-2026-12-06T09:48:18-05:00.log`),
  `test:unit` exit 0 with `statusline`,
  `usage warning formatting` and `region markers`,
  80 `[PASS]` lines,
  no `[FAIL]` (`keep/final-test:unit-statusline-2026-12-06T09:54:10-05:00.log`).
- `terminal-title`:
  `lint:types` exit 0,
  `lint:oxlint` exit 1 with no finding in this round's file (`keep/after-lint-oxlint-terminal-title-2026-12-06T09:48:35-05:00.log`),
  `test:unit` exit 0 with `terminalTitle`,
  `titleForEvent` and `titleForTool`,
  19 `[PASS]` lines,
  no `[FAIL]` (`keep/final-test:unit-terminal-title-2026-12-06T09:54:16-05:00.log`).
- `package/pi-shared/extension-verification`:
  `lint:types` exit 0,
  `test:unit` exit 0,
  five suites (`createFakeExtensionHost`,
  `verifyBuiltExtension`,
  `providerIdentity`,
  `isExtensionModule`,
  `missingRequiredExports`),
  62 `[PASS]` lines,
  no `[FAIL]` (`keep/whole-interface-test:unit-2026-12-06T09:53:13-05:00.log`),
  with `lint:types` exit 0 (`keep/whole-interface-lint:types-2026-12-06T09:53:06-05:00.log`).
- The repository's linter over every file this round changed,
  from the worktree root,
  `~/Monochromatic/.cache/toolchain-bin/monochromatic-lint <the nine paths>`,
  exit 0 with no finding (`keep/repository-linter-changed-files-2026-12-06T09:53:39-05:00.log`).

### The failing runs this round found, kept whole

The `lint:oxlint` runs above are red on this branch for findings in files this round did not touch,
and each run's own log is kept under `final-lint:oxlint-<package>-<timestamp>.log`:

- `agent-settled-notification`:
  `Found 1 warning and 1 error.`,
  the warning at `src/bundle-imports.ts:91` and the error at `src/test-fixtures.ts:234` (`no-meaningless-void-operator`),
  both in files whose content equals `origin/main`'s (`git diff origin/main -- <the file>` is empty).
- `current-time-context`:
  `Found 2 warnings and 13 errors.`,
  every one in `src/format-time-context.ts`,
  `src/format-time-context.unit.test.ts`,
  `src/index.unit.test.ts` or `src/pi-test-harness.ts`.
- `statusline`:
  `Found 0 warnings and 7 errors.`,
  six of them in `src/index.unit.test.ts` and `src/usage-warning.unit.test.ts`,
  and one in this round's own file at `src/mise.verify-extension.ts:217` (`void frozenDateNow;`).
  Removing that statement,
  which type-checking does not need,
  left `Found 0 warnings and 6 errors.` with no finding in this round's file (`keep/probe-lint:oxlint-statusline-no-void-2026-12-06T09:49:14-05:00.log`).
- `terminal-title`:
  `Found 0 warnings and 2 errors.`,
  at `src/index.ts:306` and `src/title-builder.unit.test.ts:14`.

A probe of an untouched package,
`mise run //package/pi-plugin/advisor:lint:oxlint`,
is red for the same classes of finding (`keep/probe-lint-oxlint-untouched-advisor-2026-12-06T09:43:07-05:00.log`),
so these are the state of the branch's base,
not of this round.

### The re-run after each merge of `origin/main`

Three merges of `origin/main` stand on this branch:
`7849f64ebc` before the first edit,
`2d862482e0` after the last code commit,
and `e3b3c791ea` before this record's last commit.
Every check below was run again on the merged tree,
and each log's name carries the time it wrote:

- the four `verify:extension` tasks,
  exit 0,
  printing the same four answer lines
  (`keep/final4-verify:extension-<package>-2026-12-06T10:17:55-05:00.log` to `...T10:19:10-05:00.log`,
  and the same lines in `keep/final3-...` after the second merge);
- the four `lint:types` tasks,
  exit 0;
- the four `test:unit` tasks,
  exit 0,
  and 53,
  9,
  80 and 19 `[PASS]` lines between them with no `[FAIL]` line;
- the four `lint:oxlint` tasks,
  exit 1 for the same findings and none in this round's files
  (`keep/final3-lint:oxlint-<package>-2026-12-06T10:13:19-05:00.log` to `...T10:13:55-05:00.log`);
- `package/pi-shared/extension-verification`'s `lint:types` and `test:unit`,
  both exit 0.

## What the repository linter says about the two Markdown files

- The new record renders and lints clean:
  `monochromatic-lint <the record>` exits 0 with no finding
  (`keep/linter-doc-final7-2026-12-06T10:15:38-05:00.log`),
  after three `--fix` passes reflowed it onto semantic boundaries,
  each pass's own log standing as `keep/linter-fix-doc-<timestamp>.log`.
  The pass changed no word:
  the whole text,
  read as a word sequence,
  is identical before and after.
- `package/pi-shared/extension-verification/README.md` exits 1 with findings on lines another round wrote,
  and none on a line this round added:
  the file's remaining findings are on its own prose,
  which `main` carries the same way,
  and a `--fix` of a copy leaves this round's two added blocks byte-identical to what was written
  (`keep/probe-readme-fix2-2026-12-06T10:10:39-05:00.log`).
  The way not taken is one `--fix` over the whole README,
  which would reflow the paragraphs of the round that built the package.

## The lines each file gained and lost

From `git show --numstat 9ff2fb5558`:

- `package/pi-plugin/agent-settled-notification/package.json`:
  2 added,
  2 removed.
- `package/pi-plugin/agent-settled-notification/src/mise.verify-extension.ts`:
  160 added,
  82 removed.
- `package/pi-plugin/current-time-context/package.json`:
  2 added,
  2 removed.
- `package/pi-plugin/current-time-context/src/mise.verify-extension.ts`:
  89 added,
  75 removed.
- `package/pi-plugin/statusline/package.json`:
  2 added,
  2 removed.
- `package/pi-plugin/statusline/src/mise.verify-extension.ts`:
  110 added,
  87 removed.
- `package/pi-plugin/terminal-title/package.json`:
  2 added,
  2 removed.
- `package/pi-plugin/terminal-title/src/mise.verify-extension.ts`:
  120 added,
  177 removed.
- `pnpm-lock.yaml`:
  12 added,
  12 removed.

## What this round did not verify, and why

- No test that is red on `main` was added,
  because these four casts compile by construction:
  a control of the whole interface cannot fail on a tree whose four fakes cast partial objects.
  The controls are the planted faults above.
- `current-time-context`'s and `statusline`'s harness files were not moved onto the shared host:
  their own unit tests read them,
  and no record decides that a unit test's harness moves.
- The four packages' unit suites were run on this machine only,
  with this account's `HOME`.
  A machine with another scratch root was not tried.
- Nothing loads the moved verifications through a real Pi session but `agent-settled-notification`'s own `verify:pi-runtime`,
  which passed.
  - `package/pi-plugin/rate-limit-fallback` and every other plugin's verification was not touched or run.
- `pnpm install` was not run:
  the lock was regenerated with `--lockfile-only --offline`,
  and the plugin folders' link to the shared package was the one the worktree's `node_modules` already carried.
  - No release and no workflow was dispatched.

## Choices this brief did not decide

- The three `accepted` answers stay what those fakes did,
  so a registration nobody listed still passes there.
  The way not taken,
  `refused`,
  would widen each verification's assertion surface (for `terminal-title`,
  four registrations its unit test asserts and its verification does not),
  and it costs a round that decides the change for those three plugins.
- `thinkingLevel: 'off'` and `recordsProviderAs: 'name-or-provider-id'`,
  as above;
  the alternatives change nothing while no extension of the four reads either member.
- Each answer line names the runner's registrations and then the file's own assertion,
  in the shape `spawn`'s `main` composes;
  the alternative,
  printing only the runner's line,
  would drop what the package proved beside it.
- `agent-settled-notification` builds a second host from the shared package for the registration carrying its injected delivery boundary,
  instead of adding a second handler to the runner's host,
  which would make the `exactly-one` lookup read two handlers.

## What rests on what

Every claim about a task's behaviour rests on the run whose log is named above,
on this machine.
Every claim about the installed interface rests on the declaration under `package/pi-plugin/agent-settled-notification/node_modules/@earendil-works/pi-coding-agent`,
read whole at lines 1236 to 1465 of `dist/core/extensions/types.d.ts`,
and on `pi-agent-core`'s `ThinkingLevel` at line 300 of its `dist/types.d.ts`.
Every claim about what a fake cast rests on `rg -n 'as unknown as ExtensionAPI'` over the four packages on `origin/main` at `7849f64ebc`.

## The commits

- `9ff2fb5558` the four verifications,
  the four manifests and the lock.
- `9db2f79678` this record and the README's pointer to it.
- `70160be67e` the first merge of `origin/main` at `7a499155fa`.
- `3a45afcd3e` the second merge of `origin/main` at `2d862482e0`,
  after which every check was run again.
- `7b0decfa2f` the ten suite names the settled-notification run printed.
- `8a44dbcd97` the third merge of `origin/main` at `e3b3c791ea`,
  after which every check was run once more.

The work rests on `origin/main` at `7849f64ebc` when it began
(2026-12-06T09:33:05-05:00),
at `2d862482e0` for its second round of checks (2026-12-06T10:06:53-05:00),
and at `e3b3c791ea` for its last (2026-12-06T10:16:35-05:00).

## Nothing is left running

Every command ran in a `systemd-run --user --scope` that ended with it;
no unit was started as a service,
no container and no guest was started,
and no machine was rented.
