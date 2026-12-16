# Issue 621's third, sixth and seventh criteria, and what each verification now states

Unapproved and non-final.
The repository's owner declares completion.
The work is on branch
`fix/pi-shared-subagent-driver-issue-621s-lines-on-plugins-outside-the-runner-thinking-levels-and-two-surfaces-hold`,
which was made from `main` at `e79018cac0`.
Every measurement below was taken on this branch,
on this machine,
and the logs are named where a claim rests on one.

Issue 621 stays open:
this round answers three of its criteria and writes no closing line.
Its eighth,
a re-run of `slopo:analyze`,
belongs to another round,
which ran it on `main` at `e79018cac0` and found four clusters whose units are two plugins' fake-host members,
so no closing line follows from any round yet
([that round's report](the-slopo-report-of-2026-12-06-still-pairs-two-plugins-fake-hosts.md)).

## What the three criteria asked, and what stood before this round

The merge owner of `d927eee698` judged the criteria line by line on 2026-12-06
and found its first,
second,
fourth and fifth met.
These three were not.

- The third:
  "every plugin's verification rejects unexpected registrations,
  or the decision to allow them is recorded per plugin with a reason".
  It held for the fifteen verifications that call this runner.
  It did not hold for the four plugins outside it:
  `rate-limit-fallback`'s verification starts real sessions and compared no registrations,
  and `auto-mode`,
  `bash-poke` and `refresh-before-load` have no `verify:extension` task
  and recorded nothing.
- The sixth:
  "`getThinkingLevel` has one documented default across the harnesses,
  or the difference is a parameter with a stated reason".
  `host.thinkingLevel` was a required parameter,
  `'off'` in eleven verifications and `'high'` in four
  (`guardrail`,
  `neuralwatt`,
  `qwen-token-plan-individual`,
  `thinking-default`),
  and the only reason on record was what each plugin's own fake answered on 2026-12-01.
- The seventh:
  the shared harness has "tests covering each opt-in surface".
  Cases existed by name for the renderers,
  the MCP servers,
  the virtual models
  and the settings.
  None was named for the injected `sendMessage` spy or for tool-parameter inspection,
  although the host offered both and `advisor`'s verification reads the second.

## The third criterion: the four plugins outside the runner

Each was read first:
what it registers,
and how its verification runs today.

- `bash-poke` builds an extension (`package.json` names `./dist/final/node/index.mjs` under `pi.extensions`)
  whose factory registers one message renderer and two event handlers
  (`src/register.ts:289`,
  `:291`,
  `:303`),
  and it had no `verify:extension` task at all.
  Its unit case `registers the renderer and both event handlers with default settings` compared a fake of its own,
  in `src/index.unit.test.ts:110`.
  Moved:
  `package/pi-plugin/bash-poke/src/mise.verify-extension.ts` calls the shared runner,
  the package's `mise.toml` gained the task,
  and its `package.json` gained the package.
- `rate-limit-fallback` builds an extension whose factory registers the keyless pool provider,
  the writer and the reviewer virtual models,
  and one `session_start` handler
  (`src/index.ts:441`,
  `src/index.ts:444` and `src/virtual-models.ts:242`,
  `src/index.ts:446`),
  and its verification drives two real verifiers
  (`src/verify-pi-session.ts`,
  `src/verify-hybrid-sessions.ts`) instead of comparing names.
  Moved:
  the registration comparison now runs first in the same task,
  before either real verifier,
  because it costs milliseconds and needs no model.
  Its expected list names `provider:rate-limit-fallback`,
  `virtual-model:registered` twice and `event:session_start`.
- `auto-mode` builds a placeholder:
  `src/index.ts` exports nothing,
  and `package.json` names no `pi.extensions`,
  so there is no factory whose registrations a verification could compare.
  Recorded,
  in its own README under "Why no extension is verified".
- `refresh-before-load` is loaded from TypeScript source
  (`package.json` names `./src/index.ts` under `pi.extensions`) and declares no `build` task on purpose,
  so it writes no built file this runner could import.
  Recorded,
  in its own README beside its "Tests" section,
  with the unit case that refuses a registration nobody reviewed:
  `registers the reload command and the two handlers, and starts no refresh of its own`,
  which compares `['session_start', 'agent_settled']` and the one command name exactly
  (`src/index.unit.test.ts:715` and `:716`).

### The walk loses its one exemption

`pluginVerificationsThatFakePiByHand` exempted `rate-limit-fallback`'s file,
because that file imported nothing from this package.
Now that its task compares registrations first,
the exemption has no instance,
and a kept exemption would mask a file that dropped the import again.
So `VERIFICATIONS_THAT_FAKE_NOTHING` is gone,
the rule is one rule,
and the walk's own case for a file that runs real processes and calls this package nowhere
is the case the exemption used to admit.

### The control, per plugin

Both controls are faults planted uncommitted in the plugin's own source,
and the tree was clean before the next one was planted.

- `bash-poke`:
  a `pi.registerCommand('unexpected-registration-control', ...)` planted in `src/register.ts`
  beside the renderer registration.
  `mise run //package/pi-plugin/bash-poke:verify:extension` exits 1
  with `bash-poke extension unexpected command:unexpected-registration-control`
  (`red-bash-poke-verify-extension-with-a-planted-unexpected-registration-2026-12-06.log`).
  The clean run before it printed
  `bash-poke extension verified: renderer:bash-poke, event:session_start, event:user_bash`
  and exited 0.
- `rate-limit-fallback`:
  a `registerCommand` call planted after `registerVirtualModels` in its factory,
  cast because the factory's own host type names no command.
  The task exits 1 after the build in 13.28 s and never reaches a session,
  with `UnexpectedRegistrationError: rate-limit-fallback extension unexpected command:unexpected-registration-control`
  (`red-rate-limit-fallback-verify-extension-with-a-planted-unexpected-registration-2026-12-06.log`).
  The clean run printed
  `rate-limit-fallback extension verified: provider:rate-limit-fallback, virtual-model:registered, virtual-model:registered, event:session_start`
  and then fifteen `PASS` lines,
  and exited 0.

## The sixth criterion: one thinking level, and the reason it is the default

The question was what each of the four extensions does with the level before Pi's session sets one.
Read from the built files the verifications import,
with `grep -o getThinkingLevel` over `package/pi-plugin/<plugin>/dist/final/node/*.mjs`:

- `guardrail`:
  0 hits.
  Its factory registers one `tool_call` handler and reads no level.
- `neuralwatt`:
  0 hits.
  Its factory reads a provider listing and registers the provider and two handlers.
- `qwen-token-plan-individual`:
  0 hits.
  Same shape,
  no listing read.
- `thinking-default`:
  4 hits,
  all inside the two handlers its verification registers and never drives.
  `getCurrentThinkingLevel()` calls `pi.getThinkingLevel()`,
  and `applyThinkingDefault` calls it,
  and only the `session_start` and `model_select` handlers call that (`src/index.ts:91`,
  `:125`,
  `:141`).
  The policy those handlers run is covered by `src/apply-thinking-default.unit.test.ts`,
  which states the levels it exercises.

So no value of the parameter changes what any of the four verifications proves,
and all four now state the shared default `'off'`,
each with a sentence beside the value saying what its extension does with the level.
`policy.ts` documents `'off'` as the shared default and says when a verification may state another value;
the README's answer is that all seventeen verifications that call this runner state `'off'`.

What that changes for a plugin that does read the level before a session selects one:
nothing today,
because no plugin of this repository does.
The parameter stays required,
so a new verification states its answer rather than inheriting one.

## The seventh criterion: a case per opt-in surface

The host offers five things a plugin opts into,
and each now has a case named for it in `src/fake-extension-host.unit.test.ts`
whose failure names the surface:

- the injected `sendMessage` spy:
  `records a sent message, keeps its options and calls the sendMessage spy the caller passed` (`:495`).
  The case existed and held the surface;
  its name said "the spy" without naming `sendMessage`,
  which is what the merge owner looked for.
- tool-parameter inspection:
  `keeps the parameter schema of a registered tool, so a plugin can read one parameter out of it` (`:386`).
  New.
  `createFakeExtensionHost` keeps the definition Pi was given,
  so a plugin narrows `parameters` and reads one name out of it,
  which is what `advisor`'s `assertAdvisorQuestionParameter` does;
  no case read that member,
  so a host that dropped it left the surface unheld.
- the settings a plugin reads:
  `answers the settings the caller stated, and empty settings when it stated none` (`:631`).
- the MCP servers:
  `answers the MCP servers the caller stated, and none when it stated none` (`:647`).
- the virtual models:
  `records an unregistered provider, both MCP server calls and both virtual model calls` (`:577`),
  with the registration names the six other cases cover.

Both surfaces were shown red by a planted removal,
never committed,
and the tree was clean after each:

- the tool definition:
  `tools()` returned `{ name }` alone.
  `mise run //package/pi-shared/extension-verification:test:unit` exits 1 with two `[FAIL]` lines,
  the new one among them:
  `[keeps the parameter schema of a registered tool, so a plugin can read one parameter out of it] [FAIL] (9.9ms)`
  (`red-planted-removal-of-the-tool-parameter-surface-2026-12-06.log`).
- the spy call:
  `stated.onMessageSent?.(sent)` became a read of the field.
  The same task exits 1 with
  `[records a sent message, keeps its options and calls the sendMessage spy the caller passed] [FAIL] (4.5ms)`,
  an assertion at `:524` (`red-planted-removal-of-the-sendMessage-spy-call-2026-12-06.log`).

## What was run, and what it answered

Every command ran in its own `systemd-run --user --scope` inside `agent-work.slice`,
with `MemoryMax`,
`CPUQuota`,
`TasksMax` and `IOWeight`.
Each was run once on the merged tree,
after the last merge of `origin/main` (`f0da161034`).

`package/pi-shared/extension-verification`:
`test:unit` exit 0 with nine `[PASS]` suite lines and no `[FAIL]` line;
`lint:types` exit 0;
`lint` exit 0.

Each plugin this round touched,
`build`,
`verify:extension`,
`lint:types` and `lint`,
each exit 0:

- `package/pi-plugin/guardrail`:
  `pi guardrail extension verified: event:tool_call`,
  `Found 0 warnings and 0 errors.`
- `package/pi-plugin/neuralwatt`:
  `PASS NeuralWatt extension (route neuralwatt) verified: provider:neuralwatt, event:session_start, event:session_shutdown`,
  `Found 0 warnings and 0 errors.`
- `package/pi-plugin/qwen-token-plan-individual`:
  `PASS Qwen Token Plan Individual extension (route qwen-token-plan-individual) verified: provider:qwen-token-plan-individual, event:session_start, event:session_shutdown`,
  `Found 0 warnings and 0 errors.`
- `package/pi-plugin/thinking-default`:
  `thinking-default extension verified: event:session_start, event:model_select`,
  `Found 0 warnings and 0 errors.`
- `package/pi-plugin/bash-poke`:
  `bash-poke extension verified: renderer:bash-poke, event:session_start, event:user_bash`,
  `Found 0 warnings and 0 errors.`
- `package/pi-plugin/rate-limit-fallback`:
  the registration line,
  then fifteen `PASS` lines,
  `Found 0 warnings and 0 errors.`

`pnpm-lock.yaml` was regenerated with `mise exec -- pnpm install --lockfile-only` in this worktree,
and its diff is the two importers' new dependency and nothing else.
`pnpm install` and `mise run toolchain:install` were not run.

## What this round did not do, and what stays open

- It ran no Pi session of its own and no release and no workflow.
  `rate-limit-fallback`'s task starts real `pi` processes,
  and those ran.
- Nobody builds the merged tree:
  every check ran on this branch,
  before and after the merge of `origin/main`.
- The thinking level stays a required parameter of `FakeExtensionHostOptions`.
  Nothing measured a plugin whose extension needs another value,
  so the sentence each verification states is its own,
  and a future one that reads the level before a session selects one states the value it needs with its reason.
- `auto-mode` and `refresh-before-load` still declare no `verify:extension` task,
  and each recorded why in its own README.
  `refresh-before-load`'s reason is a design choice of that package (no built copy can go stale),
  so a change of that choice is that package's round,
  not this one.
- Issue 621 is not closed,
  and no commit carries a closing line.
