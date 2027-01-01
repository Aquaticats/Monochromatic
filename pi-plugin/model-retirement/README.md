# pi-plugin-model-retirement

Pi extension that retires superseded models from the live catalog.

At every session start it reads pi's model registry,
decides which entries a newer sibling in the same family supersedes,
and re-registers the affected providers without those entries.
The model picker then stops offering them and `ModelRegistry.find` stops resolving them.

Design,
measurements,
and every rejected alternative:
[`doc/planning/pi-model-retirement.md`](../../../doc/planning/pi-model-retirement.md).

## Pi dependency trust

PJZ:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## What it does

- Reads chat models through `ModelRegistry.getAll()` and image and classifier models through `getModelsOfType`,
  because `getAll()` reports chat models only.
- Groups entries into families by provider,
  API,
  and name shape,
  then keeps the newest member of each family and retires the rest.
- Filters a provider only when it loses at least one model,
  and picks a mechanism per provider.
- Merges a configuration where pi exposes one,
  carrying every kept model of all three types plus all of its metadata:
  `contextWindow`,
  `maxTokens`,
  `reasoning`,
  `thinkingLevelMap`,
  `promptCache`,
  `compat`,
  `samplingParams`,
  and `inputLimits`.
  Pi merges defined values over the previous registration,
  so that owner's `apiKey`,
  `oauth`,
  and `streamSimple` survive.
- Wraps the composed provider object otherwise,
  replacing only its model listing.
  That needs no endpoint metadata,
  loses no model field,
  keeps per-model `headers`,
  and filters live,
  so a catalog refresh mid-session is filtered on the next read.
- Logs one summary line per session,
  one debug line per retirement,
  and one warning per provider it could not filter.
- Warns when the session started on a model this pass retired,
  naming the successor.

## What it does not do

- It does not touch pi settings.
  Neither `enabledModels` nor `defaultModel` is read or written.
- It does not switch the session's model.
  A session that started on a retired model keeps running on it,
  and the warning is the only signal.
- It does not change `pi --list-models`.
  That command fires no extension event,
  so it lists the unfiltered catalog.
  The shrunk picker is the visible effect.
- It offers no override.
  There is no allowlist,
  no environment variable,
  and no runtime escape hatch.
  Restoring a retired model means editing this package or removing it from your settings.
- It does not remove whole providers.
  `unregisterProvider` is never called.

## Retirement rule

An id is split into tokens on every character that is not a digit,
a lower-case letter,
or a dot.
A token is version evidence only when its digits run to the end,
optionally behind a `v` and optionally behind an alphabetic prefix:

- `5.2`,
  `v4`,
  and `0813` are version tokens.
- `qwen3.8` splits into the word `qwen` and the version `3.8`,
  so `qwen3.7-flash` and `qwen3.8-flash` are one family and the older one retires.
- `70b`,
  `a12b`,
  `2.4t`,
  and `4o` stay single words,
  so parameter sizes and glued names never order two models against each other.

Everything that is not a version token joins the family's name shape,
which is why tiers stay separate:
`glm-5.3-flash` is never retired by `glm-5.3`.

Inside a family,
version vectors are compared component by component.
Three extra rules handle the shapes that plain numeric comparison gets wrong:

1. Components whose raw digit lengths differ by two or more belong to different numbering schemes,
   so the pair is left unordered.
   That keeps `qwen3.5-plus-02-15` alive beside `qwen3.5-plus-20260420`.
2. When one vector continues the other,
   all-date extras mean a pinned snapshot,
   which loses to the rolling alias,
   and all-version extras mean a point release,
   which beats its own base version.
   That retires `deepseek-v4-pro-0813` in favor of `deepseek-v4-pro`,
   and retires `claude-opus-5` in favor of `claude-opus-5-5`.
3. A mix of date and version extras is left unordered.

The snapshot half of rule 2 is wrong for Openference,
and the owner accepts that (2026-12-25):
most providers point the rolling alias at the newest checkpoint,
but Openference does not.
Its `DeepSeek-V4.1-Flash-1214` is newer than its `DeepSeek-V4.1-Flash`,
which it withdraws on 2026-12-28 in favor of the snapshot,
yet the snapshot is the one retired here until then.
`pi --model openference/DeepSeek-V4.1-Flash-1214` still works,
because Pi resolves that name before this plugin runs.
A virtual model cannot route to it,
because Pi looks a route up in the filtered catalog.

An entry with no version token at all is never retired,
which protects rolling aliases
and routing targets such as `openai/gpt-4o`,
`auto`,
and `syn:large:text`.

One provider is left entirely out of the rule:
`vercel-token-pass` serves a fixed featured subscription catalog,
where its dated DeepSeek V4.1 Flash snapshots (`1017` and `1214`) are
separately selectable models beside the rolling alias
(<https://vercel.com/docs/ai-gateway/token-pass/models-and-routing>,
last updated 2026-12-17),
so no id of that provider is retired.

Anything the rule cannot order,
it leaves alone.
Abstention is deliberate:
with no runtime override,
a wrong retirement is only fixable by rebuilding,
while a missed one costs a single row in the picker.

Every count below is a reading of one catalog,
and a catalog bump moves it.
`pants --no-pantsd export-codegen //package/pi-plugin/model-retirement:read.installed-catalog` prints today's reading:
the catalog's stamp,
its chat model and retirement counts,
the providers those retirements sit in,
and the abstention tally.
Read that way on 2026-12-06 from the catalog stamped `2026-12-03T12:16:54.054Z`:
1666 chat models,
571 retirements in 31 providers,
no retirement whose keeper is not strictly newer,
and abstentions of 14 keeper ambiguities,
16 unordered pairs and 6 versionless protected ids.
That reading counts chat models only,
which is what the pass decides over;
the counts this README first stated counted every documented model,
image and classifier included,
against earlier catalogs:
1712 entries and 585 retirements in the catalog of `2026-11-02T10:43:28.346Z`,
and 1604 entries and 551 retirements before that.

## How each provider is filtered

Pi offers two ways to change a provider's models,
and the planner picks per provider.

Where `getRegisteredProviderConfig` returns a configuration,
the pass registers a configuration:
pi merges defined values over the previous registration,
so the owner's `apiKey`,
`oauth`,
and `streamSimple` survive,
and the filtered list carries every kept model of all three types because `getAll()` reports chat models only.

Everywhere else the pass wraps the composed provider from `getProvider` and registers the wrapper,
which spreads the original object and replaces only `getModels` and `getAllModels`.
That covers providers another extension registered as native objects,
whose configuration pi will not return,
and builtins whose models carry no `baseUrl`,
which a configuration registration cannot re-declare because pi throws.

A provider is skipped only when pi exposes neither a configuration it can re-declare nor a composed provider
for it.
Measured in the real host on 2026-10-02,
when the catalog held retirements in 39 providers:
no provider is skipped,
and all 39 were filtered.

Per-model `headers` survive the wrapper path,
which passes model objects through by reference.
The configuration path loses them,
because pi's `extensionModelFromDefinition` sets `headers` to `undefined` for all three model types;
in the bundled catalog only `github-copilot` (34 models) and `nvidia` (19) carry per-model headers,
and neither is in the live set on this machine.

## Logging

Every record is tagged `pi-model-retirement`,
then re-tagged with the handler name.

- `info`:
  one summary line per pass,
  for example
  `retired 515 models across 33 providers; declined keeperAmbiguity=14 unorderedPair=15 versionlessProtected=6`.
- `debug`:
  one line per retirement,
  for example `retired hyper/glm-5.2 in favor of glm-5.3`.
- `warn`:
  one line per skipped or refused provider,
  and one line when the session is running on a retired model.

There is no audit task.
The session log and the unit suite's invariant assertions over the installed catalog are
the two surfaces for the retirement table,
and `read:installed-catalog` prints what the catalog yields under the rule right now.

## Installation

Installed into global pi settings on 2026-10-02:
the `packages` array went from 17 entries to 18,
the new entry was appended last,
no existing entry was removed,
and no other setting changed.

One pass in the real host after installation:
chat models 1677 to 1080,
597 retirements across all 39 providers with retirements,
no provider skipped,
image 57 and classifier 15 unchanged,
`azure-openai-responses` filtered through the wrapper path,
`radius` keeping its `streamSimple` handler,
`synthetic` keeping its credentials,
and no `extension_error` record from pi.

Build the package,
then install it by its repository path:

```bash
pants --no-pantsd export-codegen //package/pi-plugin/model-retirement:build
pi install ~/Monochromatic/package/pi-plugin/model-retirement
```

Global settings only.
Do not add it to a project `.pi/settings.json`,
and do not pass `--local`.

Pi records a local path relative to your home directory,
so the stored entry reads a relative path to `~/Monochromatic/package/pi-plugin/model-retirement`.
That is normal and resolves correctly;
`openai-fast` is stored the same way.
Removal accepts the absolute path even though the stored entry is relative:

```bash
pi remove ~/Monochromatic/package/pi-plugin/model-retirement
```

Install it last in the `packages` array.
By `session_start` every provider package has already registered,
so ordering only matters against an extension that registers providers from a later event handler.

If you script the install,
snapshot `~/.pi/agent/settings.json` before and after and fail on any change outside the `packages` array,
the way `package/pi-plugin/openai-fast/BUILD` guards its `install.global` target.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/pi-plugin/model-retirement:<task>`.

`verify:extension` boots the built artifact against the shared fake Pi host from
[`package/pi-shared/extension-verification`](../../pi-shared/extension-verification/README.md),
which is typed whole against the installed `@earendil-works/pi-coding-agent`,
and asserts the registration contract:
only the `session_start` handler,
and nothing else registered,
at factory time.
It then drives that handler through two fixture registries,
one exposing a composed provider and one an incumbent configuration,
and asserts what each registered path kept:
the wrapper path keeps the kept model and the original id and stream member,
and the configuration path keeps the kept,
image and classifier models
while dropping the retired one.
A refusal of an unlisted registration,
or a kept retired model,
fails the task.

`read:installed-catalog` prints the reading the installed catalog yields under the rule:
its stamp,
the chat model and retirement counts,
the providers those retirements sit in,
and the abstention tally.
It asserts nothing,
so it cannot go red on a catalog bump;
it is how a reader finds the figures the checks ran against.

## Verification

`verify:host` runs pi in RPC mode inside a throwaway home whose only content is a
`models.json` carrying one context-window override,
with no credentials and no other extension loaded.
A probe extension loads before the built one,
and reports the registry at `session_start`,
before filtering,
and at `resources_discover`,
after it:
every chat model's provider,
API,
id,
context window and thinking level count,
the image and classifier counts,
and which providers pi returns a configuration for.
It names no model of its own.

The run reads the catalog pi has installed,
decides the retirements with this package's rule,
and from that decides what to look at,
so a catalog that moves changes the ids under test and not whether the run holds.
Fourteen assertions:
the catalog is readable before filtering,
filtering shrank it,
every id the rule retires was listed before and is gone after,
every keeper is still listed,
the `models.json` override reports 750000 before filtering and survives re-registration
against the window the catalog declares for that model,
thinking levels survive,
image and classifier counts do not move,
and the provider whose models carry no `baseUrl` was present before,
lost its retired id through the wrapper,
and kept its own family winner.
That last claim also fails when the catalog holds no endpoint-less provider,
naming what it looked for,
so no green can come from an absent provider.
The run's last line names the catalog stamp and counts it checked.

The same probe,
run against the real agent directory,
is what reported the incumbent configuration key counts before and after filtering.

`retirement-rule-over-installed-catalog.unit.test.ts` asserts what this package claims
about its own rule over the catalog pi has installed:
a retirement's keeper orders strictly newer,
neither side of a retirement carries an empty version vector,
and both sides are one family of one provider,
one API and one name shape.
It pins no table,
so a catalog that moves without breaking that contract keeps it green;
a red run means the catalog moved in a way the rule no longer keeps its promise about.

## Limits

- Pi's extension API carries no stability guarantee,
  and its changelog records 59 breaking changes.
  The unit suite's invariant assertions and both verification tasks exist to catch that early.
- The wrapper path filters live,
  so a catalog refresh mid-session is filtered on the next read.
  The configuration path filters a snapshot,
  so a refresh can reintroduce retired models there until the next session start.
  Pi exposes no model-changed event either way.
- Filtering happens after pi chooses the startup model,
  so a session can begin on a retired model.
  Today's configured default survives the rule;
  the exposure begins when a default drifts onto a retired id.
