# What each verification does with a registration it did not name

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

The question was what else would notice a registration the verification does not name.
A search over the nine packages found no such check:

- `statusline/src/index.unit.test.ts:66` to `:68` assert the three names are present with `toContain`,
- `terminal-title/src/index.unit.test.ts:151` asserts one handler for each of six named events,
- `thinking-default/src/index.unit.test.ts:184` and `:185` assert one handler for each of two named events,
- `current-time-context/src/index.unit.test.ts:26` asserts `event:before_agent_start` is present,
  and `spawn/src/index.unit.test.ts:107` to `:109` and `:202` assert its names with `toContain`,
- `advisor`,
  `neuralwatt`,
  `guardrail` and `qwen-token-plan-individual` have no unit test that reads a registration list at all.

A presence assertion and a per-event count both pass a registration nobody named.
This sketch of those two shapes is not one test's source:

```text
expect(registrations).toContain('event:session_start')  // an extra tool: passes
expect(registrations.get('session_start')).toHaveLength(1)  // an extra tool: passes
```

Nothing else in those packages compares the set,
so all nine now state `unexpectedRegistrations: 'refused'`,
and each expectation names every registration its built extension makes.
The answer line of a passing task names them all
(`src/verify-built-extension.ts:468`),
and no two runs of one plugin printed different lists.

## The registrations each expectation now names

- `statusline`:
  `event:session_start`,
  `event:session_shutdown`,
  `event:after_provider_response`
- `advisor`:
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

Every control was a fault planted uncommitted in that plugin's own `src/index.ts`:
a `pi.registerCommand('unexpected-registration-control', …)`,
one registration the extension does not make.
The plugin was rebuilt by the task itself after each plant and after each removal,
and the tree was clean (`git status --short` empty) before the next plant.

- green on `main`,
  with the old four-line or five-line expectation and `'accepted'`:
  the task printed `verified`,
  and the answer line carried `command:unexpected-registration-control`,
  exit 0;
- red after this change:
  exit 1,
  `UnexpectedRegistrationError` naming `command:unexpected-registration-control`,
  for all nine.

`statusline` got a second control of its own,
because its hole was first seen as a repeated event rather than a new name:
a second `pi.on('session_start', …)` handler planted in its extension made the task exit 1 with
`pi-statusline extension repeated event:session_start`,
which is the comparison's `repeated` clause,
unchanged by this round.

## What changed beside the values and the lists

- `statusline` and `terminal-title` grew the names their expectations were missing;
  `advisor` grew the two its own comment had named.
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
- `README.md` says which value every verification states,
  that a plugin which tolerates an unexpected registration records beside the value the check that notices one,
  and its example carries advisor's real list and value instead of the old five names and `'accepted'`.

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
