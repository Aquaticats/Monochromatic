# Every plugin's verification calls the shared host, and the check that holds it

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
The work is on branch
`test/pi-shared-subagent-driver-a-test-holds-every-pi-plugin-verification-to-the-shared-host-and-the-package-records-the-finished-move`,
and the repository's owner declares completion.
Written on 2026-12-06 by the round that added the check;
every measurement below was taken on this branch,
on this machine.

## What this round changed

Two things,
and neither is a plugin file.

The package gained `pluginVerificationsThatFakePiByHand({ root })`,
which walks both folders that hold Pi plugins,
reads every `mise.verify-extension.ts` it finds,
and refuses a file that holds `as unknown as ExtensionAPI`,
or `: ExtensionAPI = {`,
or imports nothing from `@monochromatic-dev/pi-shared-extension-verification`.
Its unit test walks this checkout from the test file's own `import.meta.url`,
so the check reads the tree it stands in and never the working folder,
and a failure names each refused file by path and what is wrong with it.

The README's "What is open" no longer says the other plugins move in later rounds:
every plugin's verification calls this package,
and the one exception is named with its reason.

## The twelve verifications the earlier rounds moved

Each row is read from the file on this branch,
by `.agents/skills/testing-practices/SKILL.md`,
in the same shape as [the four plugin verifications after the shared host][four-plugin-page].
The fake each row names is the one that round's own record says its verification carried,
at the line that record gives on the branch it read:
a typed fake restated the whole interface,
and a cast fake was a partial object asserted into it.

The four values every row states are the four points `policy.ts` leaves to a plugin:
`unexpectedRegistrations`,
`processState`,
`recordsProviderAs`,
and `thinkingLevel`.
Moved on 2026-12-06:
the host records a provider object under its own `id` for every caller,
so `recordsProviderAs` is gone and three points are left to a plugin;
the rows above name what those rounds wrote.

### Moved by the round of `95038e33cc`

That round's record is `doc/migration/pi-plugin-verifications-onto-the-shared-extension-host.md`.

- `package/pi-plugin/advisor/src/mise.verify-extension.ts`.
  The fake it replaced:
  a typed fake,
  `const api: ExtensionAPI = { ... }` over all 33 members,
  at old line 203 of the same file.
  Host values it states,
  at lines 185 to 196:
  `expectedRegistrations` of `tool:advisor`,
  `command:advisor`,
  `renderer:pi-advisor.review`,
  `event:session_start` and `event:before_agent_start`;
  `unexpectedRegistrations: 'accepted'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'`.
  Its `afterRegistration` (line 198) keeps the one assertion only it makes,
  that the registered tool's schema exposes `question`.
- `package/pi-plugin/model-retirement/src/mise.verify-extension.ts`.
  The fake it replaced:
  a cast fake,
  `} as unknown as ExtensionAPI;`,
  providing `on` and `registerProvider`,
  at old line 322 of the same file.
  Host values it states,
  at lines 579 to 592:
  `expectedRegistrations` of `event:session_start` alone;
  `unexpectedRegistrations: 'refused'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'`.
  Its `afterRegistration` (line 594) drives the one handler it reads with the
  `exactly-one` lookup (line 397) through the two fixture registries its file builds,
  and reads each path's provider registration out of `calls('registerProvider')`.

### Moved by the round of `e2078e70f3`, whose record is its merge message

- `package/pi-plugin/neuralwatt/src/mise.verify-extension.ts`.
  The fake it replaced:
  a typed fake over all 33 members at old line 98 of the same file.
  Host values it states,
  at lines 155 to 162:
  `expectedRegistrations` of `provider:neuralwatt`,
  `event:session_start` and `event:session_shutdown`;
  `unexpectedRegistrations: 'accepted'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'high'`.
  It also keeps the bound its old file built:
  the runner's promise is raced against `FACTORY_BOUND_MS`,
  which is 15 seconds (line 64),
  because the factory reads a live listing.
- `package/pi-plugin/qwen-token-plan-individual/src/mise.verify-extension.ts`.
  The fake it replaced:
  a typed fake over all 33 members at old line 88 of the same file.
  Host values it states,
  at lines 83 to 90:
  `expectedRegistrations` of `provider:qwen-token-plan-individual`,
  `event:session_start` and `event:session_shutdown`;
  `unexpectedRegistrations: 'accepted'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'high'`.

### Moved by the round of `fb6cb983a4`, whose record is its merge message

- `package/pi-plugin/guardrail/src/mise.verify-extension.ts`.
  The fake it replaced:
  a typed fake over all 33 members at old line 151 of the same file.
  Host values it states,
  at lines 53 to 63:
  `expectedRegistrations` of `event:tool_call` alone;
  `unexpectedRegistrations: 'accepted'`;
  `processState: 'home-restored'`,
  the one value of the three that keeps a throwaway `HOME`;
  `recordsProviderAs: 'name-or-complete-provider-marker'` and `thinkingLevel: 'high'`.
- `package/pi-plugin/thinking-default/src/mise.verify-extension.ts`.
  The fake it replaced:
  a typed fake over all 33 members at old line 139 of the same file.
  Host values it states,
  at lines 54 to 63:
  `expectedRegistrations` of `event:session_start` and `event:model_select`;
  `unexpectedRegistrations: 'accepted'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-complete-provider-marker'` and `thinkingLevel: 'high'`.

### Moved by the round of `6f9a1c8c4f`, whose record is the four-plugin page named above

- `package/pi-plugin/agent-settled-notification/src/mise.verify-extension.ts`.
  The fake it replaced:
  a cast fake,
  built by `createFakePiHarness` at `src/test-fixtures.ts:118`,
  providing `on` alone.
  Host values it states,
  at lines 75 to 76 and 315 to 321:
  `expectedRegistrations` of `event:agent_settled` alone;
  `unexpectedRegistrations: 'refused'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'`;
  `requires` of `registerAgentSettledNotification`;
  the `exactly-one` lookup at lines 221 and 253.
  Its `afterRegistration` (line 322) drives the injected delivery boundary.
- `package/pi-plugin/current-time-context/src/mise.verify-extension.ts`.
  The fake it replaced:
  a cast fake,
  `fakePiApi` at `src/pi-test-harness.ts:162`,
  providing 24 members.
  Host values it states,
  at lines 68 to 69 and 157 to 161:
  `expectedRegistrations` of `event:before_agent_start` alone;
  `unexpectedRegistrations: 'accepted'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'`;
  the `first` lookup at line 98.
  Its `afterRegistration` (line 163) asserts the hidden message's shape.
- `package/pi-plugin/statusline/src/mise.verify-extension.ts`.
  The fake it replaced:
  a cast fake,
  `fakePiApi` at `src/pi-test-harness.ts:146`,
  providing `on` alone.
  Host values it states,
  at lines 80 to 81 and 224 to 229:
  `expectedRegistrations` of `event:after_provider_response` alone;
  `unexpectedRegistrations: 'accepted'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'`;
  the `first` lookup at line 174.
  Its `afterRegistration` (line 231) freezes `Date.now` and asserts the footer.
- `package/pi-plugin/terminal-title/src/mise.verify-extension.ts`.
  The fake it replaced:
  a cast fake in the verification file itself,
  `createFakePiApi` at old line 125,
  providing `on` alone,
  whose `getHandler` read the first handler of any number.
  Host values it states,
  at lines 77 to 78 and 263 to 267:
  `expectedRegistrations` of `event:tool_execution_start` and `event:tool_execution_end`;
  `unexpectedRegistrations: 'accepted'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'`;
  the `first` lookup at lines 205 and 212.
  Its `afterRegistration` (line 269) asserts the completion title.

### Moved by the round of `831a49ead4`, whose record is its merge message

- `package/pi-plugin/goal/src/mise.verify-extension.ts`.
  The fake it replaced:
  a cast fake,
  `} as unknown as ExtensionAPI;`,
  providing `on`,
  `registerCommand`,
  `registerTool` and `registerEntryRenderer`,
  at old line 137 of the same file.
  Host values it states,
  at lines 150 to 165:
  `expectedRegistrations` of `command:goal`,
  `entry-renderer:goal:completion`,
  `entry-renderer:goal:review-unavailable`,
  and one `event:<name>` for each of the nine counted events;
  `unexpectedRegistrations: 'refused'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'`;
  `requires` of `parseGoalCommand`,
  `registerGoalSettlementReview` and `registerGoalLifecycle`.
  Its `afterRegistration` (line 165) counts each event's handlers.
- `package/pi-plugin/ask-user-question/src/mise.verify-extension.ts`.
  The fake it replaced:
  a cast fake,
  `} as unknown as ExtensionAPI;`,
  providing `registerTool` and `on`,
  at old line 134 of the same file.
  Host values it states,
  at lines 170 to 182:
  `expectedRegistrations` of `tool:ask_user_question` and `event:session_shutdown`;
  `unexpectedRegistrations: 'refused'`;
  `processState: 'unchanged'`;
  `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'`.
  Its `afterRegistration` (line 184) asserts the tool's inventory,
  its `executionMode: 'sequential'` and the handler count of its one event.

The twelve and the two moved before them make fourteen.
`package/search-fetch/pi-plugin/src/mise.verify-extension.ts`,
the fifteenth file the check walks,
moved on 2026-12-01.
`package/pi-plugin/rate-limit-fallback/src/mise.verify-extension.ts` is the one the check
admits without an import from this package,
because it starts two verifier processes in a disposable `HOME`
and fakes no interface:
one drives a real session through Pi's SDK,
and the other starts real `pi` command-line processes with the package in a `packages` list.

## What the check refuses, and how it is tested

`pluginVerificationFiles({ root })` answers every verification path,
sorted,
and `pluginVerificationsThatFakePiByHand({ root })` answers one entry per refused file,
each with the file's path and one sentence per finding.
Three rules,
and each finding is the file's own text:

- `as unknown as ExtensionAPI` is refused,
  which is how twenty-two of the fakes counted on 2026-12-01 compiled;
- `: ExtensionAPI = {` is refused,
  which is how the other six restated the interface;
- a file that imports nothing from this package is refused,
  unless it is the one exception above.

The unit test pins the rule against a fixture tree under the test scratch root:
a file that casts,
a file that declares its own fake,
a file that calls this package,
the exception's own path,
and a file named `verify-extension.ts` that the walk leaves alone.
It then walks this checkout and refuses nothing,
and it asserts that the walk found a verification in each of the two plugin folders
and that every path it found has the shape a plugin verification has.
The refusal was shown to bite on a scratch tree that held `goal`'s verification
as it stood before `831a49ead4` moved it.
That run exited 1,
and the only file it refused was `package/pi-plugin/goal/src/mise.verify-extension.ts`,
with two reasons:
the file holds a hand-written fake,
casting a partial object with `as unknown as ExtensionAPI`,
and it imports nothing from `@monochromatic-dev/pi-shared-extension-verification`.

## The two copied readers, and why nothing changed

Two functions that read one handler out of a recorded fake are still read by the unit test
that sits beside each moved verification,
and this round touched neither.
Measured with `rg --line-number 'getOnlyHandler|getAfterProviderResponseHandler'`.
In `package/pi-plugin/agent-settled-notification`:

- `src/test-fixtures.ts:143` declares `getOnlyHandler`,
  read by the same file at line 140
  and exported at line 314,
  and imported by `src/settled-notification-registration.unit.test.ts:29`
  and called at line 115.

In `package/pi-plugin/statusline`:

- `src/pi-test-harness.ts:171` declares `getAfterProviderResponseHandler`,
  read by the same file at line 168 and exported at line 318,
  and imported by `src/index.unit.test.ts:12` and called at lines 80,
  100,
  126 and 146.

No verification file of either package names either function.
The host's `handlerFor({ event, lookup })` answers both lookups,
and a unit test's harness is not a verification,
so no record decides that the unit tests move onto the shared host.

Moved on 2026-12-06:
`handlerFor({ event })` answers the one handler an event carries,
`lookup` is gone,
and a plugin that wants one of several reads `handlersFor()`.
The sentence above names the two lookups as they stood on the day of this round.

## What was run, and what each run named

Every task ran through `mise run`,
each in its own `systemd-run --user --scope --slice=agent-work.slice`,
with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.

- `mise run //package/pi-shared/extension-verification:test:unit`,
  with `MONOCHROMATIC_VERBOSE=true`,
  exit 0,
  naming nine suites and 67 tests,
  no `FAIL` line:
  `isExtensionModule` with 5,
  `missingRequiredExports` with 3,
  `createFakeExtensionHost` with 26,
  `providerIdentity` with 9,
  `verifyBuiltExtension` with 16,
  `fakingSignsInVerificationSource` with 2,
  `pluginVerificationFiles` with 1,
  `pluginVerificationsThatFakePiByHand` with 3,
  and `the plugin verifications of this checkout` with 2.
  The last four suites are this round's.
- `mise run //package/pi-shared/extension-verification:lint:types`,
  exit 0,
  and the same task with one planted type error in `src`,
  exit 1,
  which is the control that the type check reads this package's files.
- `mise run //package/pi-shared/extension-verification:lint:oxlint`,
  exit 0,
  `Found 0 warnings and 0 errors.`
- The repository's linter,
  `monochromatic-lint`,
  on the three changed TypeScript files,
  exit 0 with no finding.
  It lints Rust,
  Markdown and MDX and no TypeScript,
  which a planted Markdown pipe table confirmed (exit 1,
  `markdown/no-pipe-tables`),
  so this run is silent about every TypeScript file by design.

The two harness packages were not run:
no source this round changed is read by `agent-settled-notification` or `statusline`.
The check reads their verification files as text,
and the walk over this checkout is one of the tests above.

## What this round did not verify

- No Pi session was started:
  nothing here loads an extension.
- No plugin's `verify:extension` task was run by this round,
  because this round changed no plugin file;
  the twelve moved files were run by the rounds that moved them,
  and `831a49ead4` ran all fourteen callers green on the merged tree.
- The check refuses a file by its text,
  so it proves that no verification file fakes the interface or calls nothing here;
  it proves nothing about what a moved verification asserts.
- A second handler on an event a plugin's expectation states once still passes when that
  plugin states `unexpectedRegistrations: 'accepted'`,
  which `831a49ead4` measured for `statusline`'s second `session_start` handler.
  That is a question about what an expectation states,
  which no textual check can answer,
  and it stays with issue 621's open points.

Moved on 2026-12-06:
the round that answered that point made eight of the nine tolerant verifications state
`unexpectedRegistrations: 'refused'` and name every registration their built extensions make,
and the ninth states `'accepted'` with the case that refuses one named beside the value.
That round's record is `doc/what-each-verification-does-with-an-unexpected-registration-2026-12-06.md`.

## Choices this brief did not decide

- The check lives in the package's `src` and is exported from its entry,
  not in the test file alone.
  A test-only helper would have covered the same state
  and cost the package no public surface;
  exporting it lets a later reader call the check outside the suite,
  and the cost is one more exported function to keep documented and tested.
- The function takes the root as a value and the test passes its own checkout's root,
  which is what makes a fixture tree testable.
  A check that read the root from `import.meta.url` in `src`,
  instead of taking it as a value,
  would pin the package to one checkout layout,
  and leave the fixture cases unable to exercise the walk.
- The exception is a package constant,
  listed in the module and named by the test,
  rather than a field the test passes in.
  The cost is that a second exception is a source change,
  which is what an exception to a repository-wide rule should be.
- The two fake signs are searched as text,
  in a whole-file read.
  A parser would report a fake in a comment as no fake;
  the text search refuses a mention as well,
  and the moved files hold none.

## Nothing is left running

No process,
unit,
container or guest of this round is left:
every command ran in a `systemd-run --user --scope` that ended with it,
no unit was started as a service,
and no machine was rented.

[four-plugin-page]: the-four-plugin-verifications-after-the-shared-host-2026-12-06.md
