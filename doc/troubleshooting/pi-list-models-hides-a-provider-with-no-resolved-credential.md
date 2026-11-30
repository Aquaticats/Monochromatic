# Pi 1.7.0 `--list-models` prints `No models available` for a registered provider whose credential does not resolve

## Symptom

A Pi extension registers a provider from its factory, with a complete model
catalog, and `pi --list-models` answers:

```text
No models available. Use /login to log into a provider via OAuth or API key. See:
  <agent dir>/docs/providers.md
  <agent dir>/docs/models.md
```

and exits 0. The same start's `--model <provider>/<id>` resolves, and the
provider's models appear nowhere in the listing, so the model list reads as
empty even though the provider served a catalog.

Seen on 2026-11-30 in a disposable home with
`@earendil-works/pi-coding-agent` 1.7.0, an extension registering provider
`stand-in` from an asynchronous factory, `--no-extensions --extension
<path>/index.mjs --list-models`, and no credential for that provider.

## Root cause

`--list-models` lists the runtime's **available** models, not its registered
ones, and availability means the provider's authentication resolved.

`dist/cli/list-models.js:24`:

```js
const models = [...(await modelRuntime.getAvailable(undefined, { signal }))];
if (models.length === 0) {
    console.log(formatNoModelsAvailableMessage());
    return;
}
```

`dist/core/model-runtime.js:313-331` answers that call from the availability
snapshot it refreshes:

```js
async getAvailable(providerId, options) {
    ...
    await this.queueAvailabilityRefresh(options?.signal);
    return this.snapshot.available;
}
```

A provider with no resolvable credential contributes no available models, so
the snapshot is empty and the message above is the whole output.

What does *not* depend on availability is model **resolution**:
`dist/core/model-resolver.js:314` builds from every registered model.

```js
const models = [...modelRuntime.getModels()];
```

That is why `--model stand-in/<id>` still resolves while `--list-models` shows
nothing.

Pi's own documentation states the part that matters for an extension:
`docs/custom-provider.md:21` says Pi waits for asynchronous factories before
startup continues, "so providers registered there are available to startup model
selection and `pi --list-models`";
`docs/cli.md:75-76` says `--list-models` "Lists available models".
Neither passage says that a provider without a resolved credential is left out of
that listing, which is what this doc records.

## Verification

Version under test: `@earendil-works/pi-coding-agent` 1.7.0, resolved at
`package/agent-harness-shared/advisor/node_modules/@earendil-works/pi-coding-agent`
of this repository's checkout.

A minimal harness: an extension whose factory registers one model and nothing
else.

```ts
// Fixture extension, written under the run's scratch folder: <fixture>/extension.ts
import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';

export default function register(pi: ExtensionAPI,): void {
  pi.registerProvider('stand-in', {
    baseUrl: 'http://127.0.0.1:9/v1',
    apiKey: '$STAND_IN_KEY',
    api: 'openai-completions',
    models: [{ id: 'fifth-model', name: 'Fifth', reasoning: false, input: ['text'],
      cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
      contextWindow: 4096, maxTokens: 1024, }],
  },);
}
```

Run it in a disposable home, once with the provider's credential name set to a
made-up value and once without it:

```sh
# with a value under the name $STAND_IN_KEY reads
pi --no-extensions --extension <fixture>/extension.ts --list-models
# stand-in  fifth-model  4.1K  1.0K  no  no

# with that name absent
pi --no-extensions --extension <fixture>/extension.ts --list-models
# No models available. Use /login to log into a provider via OAuth or API key. ...
```

The name the provider's `apiKey` interpolation reads decides it:
`$STAND_IN_KEY` for a static provider, and for a native `auth` object whatever
that object's `resolve` returns.

## Verified workarounds

Set the provider's credential name to any non-empty value for the run whose model
list is being read:

```sh
STAND_IN_KEY=stand-in-not-a-secret pi --no-extensions --extension <fixture>/extension.ts --list-models
```

Tradeoffs: the value is a fixture, not a credential, and it must not be a real
token, because it becomes the credential every request of that run would send.
A verification task that reads the model list therefore needs a made-up value
and must say so where it sets it.

## What does not work

- `--no-extensions` alone: the listing still filters by availability.
- Registering the provider from `session_start` instead of the factory: the
  provider then misses startup model resolution as well, which is a worse
  failure than an empty list.
- Treating the empty list as a failure: both runs exit 0, so a task that only
  checks the exit status reads an unlisted catalog as success.

## Upstream filing decision

Nothing to add.

- Constraint 1 (upstream's behavior): the filter is in upstream's code and its
  docs call the listing "available models", so the behavior is deliberate rather
  than a defect of wording; what is missing is a sentence about the credential,
  not a fix.
- Constraint 2 (upstream can fix it): a documentation sentence could be added,
  and no architectural limit blocks it.
- Constraints 3 to 5 were not researched: no duplicate search and no
  contribution-policy read was made for this note, so nothing here is a filing
  recommendation.
- Constraint 6 (a prototyped fix): no patch exists, and a documentation-only
  change needs none.

The upstream tracker was not searched, and no draft exists, so nothing is ready
to post.

## Where this is used

- `package/pi-plugin/neuralwatt`'s offline gate reads the recording's models
  with `--list-models`, so its disposable home sets `NEURALWATT_API_KEY` to a
  made-up value; without one the gate would read `No models available` and prove
  nothing.
