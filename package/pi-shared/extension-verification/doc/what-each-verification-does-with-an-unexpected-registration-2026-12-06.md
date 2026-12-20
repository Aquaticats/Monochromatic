# What each verification does with a registration it did not name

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
The work is on branch `fix/pi-shared-subagent-driver-each-verification-refuses-an-unexpected-registration-or-says-why-it-allows-it`,
and the repository's owner declares completion.
Issue 621's eighth criterion,
"every plugin's verification rejects unexpected registrations,
or the decision to allow them is recorded per plugin with a reason",
is the one this round answers;
the issue stays open for the criteria still unmet.

## The hole, and how it was measured

Nine of the fourteen verifications that called the shared runner on 2026-12-06 stated
`unexpectedRegistrations: 'accepted'`,
each under a comment deferring the choice to this criterion.
The runner collects a registration its expectation does not name only where the caller states `'refused'`
(`src/verify-built-extension.ts:418`,
list built at `:417`),
while `'accepted'` still refuses a name the expectation states once and the extension registers twice
(`:435`,
where the count is taken at `:441`).
So a built extension could register a tool,
a command or an event nobody reviewed and its package's verification printed verified.

A real run met that state:
`831a49ead4` planted a second `session_start` handler in `statusline`'s extension,
and the task passed because the four-line expectation named only `event:after_provider_response`.
The hole was wider than the one plugin:

- `statusline` stated one registration of the three the extension makes,
- `terminal-title` two of six,
- `advisor` five of seven,
  and its own comment named the two it left out (`event:tool_result` and `event:session_shutdown`).

## The question each of the nine was asked, and the answer

The question was what else would notice a registration the verification does not name,
and it was answered by measurement rather than by reading:
a `pi.on('turn_end', …)` was planted uncommitted in each of the nine extensions,
`turn_end` being an event no expectation of the nine names,
each plugin was rebuilt,
and its own `test:unit` was run.
Eight packages stayed green under the plant.
`advisor` went red:

```text
[advisor] [registers tool, command, renderer, and lifecycle hooks] [FAIL] (15ms)
  AssertionError: expected [ 'turn_end', 'tool_result', …(3) ] to deeply equal [ … ]
```

That case is `package/pi-plugin/advisor/src/extension.unit.test.ts:304`,
whose four assertions at `:309` to `:317` compare the recorded tools,
commands,
renderers and events with `toEqual`,
so a registration nobody reviewed fails it.
Nothing else in the eight packages compares a registration set,
which the green runs above and these assertions show:

- `statusline/src/index.unit.test.ts:66` to `:68` assert the three names are present with `toContain`,
- `terminal-title/src/index.unit.test.ts:151` asserts one handler for each of six named events,
- `thinking-default/src/index.unit.test.ts:184` and `:185` assert one handler for each of two named events,
- `current-time-context/src/index.unit.test.ts:26` asserts `event:before_agent_start` is present,
  and `spawn/src/index.unit.test.ts:107` to `:109` and `:202` assert its names with `toContain`,
- `guardrail/src/index.unit.test.ts:181` to `:191` asserts one `tool_call` handler,
- `neuralwatt/src/registration.unit.test.ts` and `qwen-token-plan-individual/src/registration.unit.test.ts`
  capture only the two lifecycle events and the providers their own factories register,
  so an event of another name reaches neither.

A presence assertion and a per-event count both pass a registration nobody named.
This sketch of those two shapes is not one test's source:

```text
expect(registrations).toContain('event:session_start')  // an extra tool: passes
expect(registrations.get('session_start')).toHaveLength(1)  // an extra tool: passes
```

So eight of the nine now state `unexpectedRegistrations: 'refused'`,
and each of the eight names every registration its built extension makes.
`advisor` keeps `'accepted'`,
its expectation names all seven registrations the extension makes so a lost one fails,
and the reason it allows a registration its list does not name sits beside the value
in `package/pi-plugin/advisor/src/mise.verify-extension.ts`,
naming the case above by file,
test name and line.
The answer line of a passing task names every registration the built extension made
(`src/verify-built-extension.ts:468`),
and no two runs of one plugin printed different lists.

## The registrations each expectation now names

- `statusline`:
  `event:session_start`,
  `event:session_shutdown`,
  `event:after_provider_response`
- `advisor`,
  which keeps `'accepted'`,
  so its list is what the task requires and not what refuses an extra:
  `event:tool_result`,
  `event:session_shutdown`,
  `tool:advisor`,
  `command:advisor`,
  `renderer:pi-advisor.review`,
  `event:session_start`,
  `event:before_agent_start`
- `current-time-context`:
  `event:before_agent_start`
- `terminal-title`:
  `event:tool_execution_start`,
  `event:tool_execution_end`,
  `event:session_start`,
  `event:session_shutdown`,
  `event:agent_end`,
  `event:before_agent_start`
- `neuralwatt`:
  `provider:neuralwatt`,
  `event:session_start`,
  `event:session_shutdown`
- `thinking-default`:
  `event:session_start`,
  `event:model_select`
- `guardrail`:
  `event:tool_call`
- `spawn`:
  `event:session_start`,
  `event:session_shutdown`,
  `event:agent_end`
- `qwen-token-plan-individual`:
  `provider:qwen-token-plan-individual`,
  `event:session_start`,
  `event:session_shutdown`


The order in each list is the order the built extension registered them,
which is what the answer line printed.

## The control, per plugin

Every control was a fault planted uncommitted in that plugin's own `src/index.ts`,
one registration the extension does not make,
and the tree was clean (`git status --short` empty) before the next plant.

For the eight that refuse,
the plant was a `pi.registerCommand('unexpected-registration-control', …)`
and the control ran that plugin's `verify:extension`:

- on `main`,
  with the old four-line or five-line expectation and `'accepted'`:
  the task printed `verified`,
  its answer line carried `command:unexpected-registration-control`,
  and it exited 0;
- after this change:
  exit 1,
  `UnexpectedRegistrationError` naming `command:unexpected-registration-control`.

`advisor` keeps `'accepted'`,
so its control is the artifact its reason names,
and the plant was a `pi.on('turn_end', …)` instead.
`advisor:test:unit` is red under that plant,
exit 1,
with `[registers tool, command, renderer, and lifecycle hooks] [FAIL]`,
and it is green as the tree stands,
6 PASS lines and no FAIL line.

`statusline` got a second control of its own,
because its hole was first seen as a repeated event rather than a new name:
a second `pi.on('session_start', …)` handler planted in its extension made the task exit 1 with
`pi-statusline extension repeated event:session_start`,
which is the comparison's `repeated` clause,
unchanged by this round.

## What changed beside the values and the lists

- `statusline` and `terminal-title` grew the names their expectations were missing;
  `advisor` grew the two its own comment had named,
  which is what makes a lost registration fail that task even though an extra one is allowed.
- `neuralwatt` and `qwen-token-plan-individual` said three points stay their own answers
  (one of them being which registrations a verification refuses);
  two do now,
  because the expectation names every registration the extension makes.
- `cost-dismissal`,
  new on `main` with `f33d6b695f`,
  stated `recordsProviderAs`,
  a field the host no longer reads since `65b209ad7e` made a provider render under its own `id`,
  and its comment said the host requires two fields.
  The field is gone and the sentence now says one.
- `README.md` says which value each verification states,
  names `advisor` as the one verification that tolerates an unexpected registration,
  names the case that refuses one,
  and its example carries advisor's real list and value.

No plugin's extension changed what it registers:
issue 621's "Out of scope" keeps the lists per plugin,
and this round only made each list say what its extension already did.

## What this round did not do

- It ran no Pi session,
  so no extension was loaded by Pi itself;
  each answer rests on the built file the plugin's own build wrote,
  imported by the runner.
- It changed no comparison in the runner,
  no `processState`,
  no thinking level,
  and no handler lookup.
- `doc/decision/` is untouched.
