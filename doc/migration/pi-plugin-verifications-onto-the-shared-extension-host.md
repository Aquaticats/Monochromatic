# Two plugin verifications on the shared fake Pi host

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
Written on 2026-12-06 by the round that moved them;
the repository's owner declares completion.

## What moved

`package/pi-plugin/advisor/src/mise.verify-extension.ts` and
`package/pi-plugin/model-retirement/src/mise.verify-extension.ts` no longer fake Pi's extension interface.
Each imports `verifyBuiltExtension` from `@monochromatic-dev/pi-shared-extension-verification/ts`,
which calls the built factory against one host typed whole against the installed `@earendil-works/pi-coding-agent`,
and compares the registrations it recorded against the plugin's own expected list.
A member Pi adds to the interface is now a compile error inside that package,
where before a partial fake either hid the addition or needed a type assertion to compile.

The decision that chose one shared host is recorded in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Three answers of 2026-12-01T07:48:33-05:00".
That section leaves open the four defects issue 621 lists and the two its triage comment names,
so this move decides none of them;
each plugin states its own answer as a value,
and the values are named here.

## What each plugin keeps

`advisor` keeps the one assertion only it makes:
the built tool's parameter schema exposes the focused `question` parameter.
The runner hands it `host.tools()`,
whose `parameters` stays `unknown`,
so the plugin narrows the schema with its own guard and reads the parameter map.
It states `recordsProviderAs: 'name-or-provider-id'` (its old fake read a provider object's `id`),
`thinkingLevel: 'off'` (its old fake answered `off`),
`unexpectedRegistrations: 'accepted'` (its old fake compared only the names it expected),
and `processState: 'unchanged'` (its old fake set no `HOME`).

`model-retirement` keeps what only it asserted:
after the host records the factory's registrations,
its hook reads the one `session_start` handler with the `exactly-one` lookup
(the old fake kept one handler and the check beside it refused a second event registration),
drives it through the two fixture registries its own `fixtureContext` builds,
one exposing a composed provider and one an incumbent configuration,
and reads each path's provider registration out of `host.calls('registerProvider')`.
It states `unexpectedRegistrations: 'refused'`,
because its old fake refused every event name but `session_start`
and every provider registration before a session started.
It states `recordsProviderAs: 'name-or-provider-id'` and `thinkingLevel: 'off'` as values;
no assertion of that file reads the registration name,
and the extension never calls `getThinkingLevel()` while it registers.

## How the move was checked

Each package's `verify:extension` ran green before any edit.
The control is a fault planted in the extension's own source,
uncommitted,
run against the old verification and then against the moved one,
with the fault removed after each run.

- `advisor`:
  the tool's schema registered without its `question` parameter.
  Both verifications failed with `registered Advisor tool is missing question parameter`.
- `model-retirement`:
  the rule kept the model it must retire and retired the model it must keep,
  by writing the keeper id and the member id the other way round.
  Both verifications failed with `wrapped provider still lists retired glm-5.2`.

Neither control is a new test:
nothing committed is red on `main`,
because `advisor`'s red was a type error mended on 2026-12-04
and `model-retirement`'s cast compiles by construction.
What the whole-interface check finds in a cast fake,
and found in `spawn`'s when it moved,
is recorded in
`package/pi-shared/extension-verification/doc/first-two-plugins-verification-on-the-shared-host-2026-12-01.md`.

## Where the dependency sits

Both plugins' built artifact imports none of the verification package,
so both manifests declare `@monochromatic-dev/pi-shared-extension-verification` under `devDependencies`,
which is what `doc/decision/npm-publishing.md` says about workspace dependencies the dist bundles.
`pnpm-lock.yaml` was regenerated with `mise exec -- pnpm install --lockfile-only`
and its diff holds only the two importers' moved entry.
`spawn`,
whose verification moved on 2026-12-01,
still declares it under `dependencies`;
this round changed neither its manifest nor any other plugin's.

## What is open

- The remaining plugin verifications still carry their own fakes.
- The two defects issue 621's triage comment names,
  the strict handler lookup and the contract
  for process-wide state,
  stay as each plugin's stated value.
