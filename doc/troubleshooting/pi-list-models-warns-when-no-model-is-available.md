# pi-coding-agent 1.6.0 reports Pi's no-models guidance as a startup warning on stderr, so an empty-stderr assertion fails for a home with no configured source

## Symptom

A test that spawns the Pi CLI with `--list-models` in a disposable home,
where no provider has a credential,
and asserts that standard error is empty,
fails with:

```text
AssertionError: expected 'Warning: No models available. Use /lo…' to equal ''
  line 1: actual Warning: No models available. Use /login to log into a provider via OAuth or API key. See:
  line 2: actual   <pi package>/docs/providers.md
  line 3: actual   <pi package>/docs/models.md
```

The same run's standard output carries the same guidance without the `Warning: ` prefix,
and the command exits 0 with no model row.

Read in `package/pi-plugin/openai-fast` on 2026-12-06:
`src/startup.unit.test.ts` case `shows fast providers only for configured sources: none, models`.

## Root cause

Four pieces of installed Pi 1.8.0 answer this,
and the warning arrived in 1.6.0,
one release before the 1.7.0 move that issue 6719 blamed.

`dist/core/sdk.js:114-116` turns "no initial model" into the login guidance:

```js
        if (!model) {
            modelFallbackMessage = formatNoModelsAvailableMessage();
        }
```

The session still exposes a truthy `model`,
because the agent state defaults it (`@earendil-works/pi-agent-core` 1.8.0 `dist/agent.js:40`):

```js
        model: initialState?.model ?? DEFAULT_MODEL,
```

That is why the branch below fires even though nothing is available.
`dist/main.js:775-776` pushes the message as a warning diagnostic:

```js
        if (created.modelFallbackMessage && created.session.model) {
            diagnostics.push({ type: "warning", message: created.modelFallbackMessage });
        }
```

`dist/main.js:811` writes startup diagnostics inside the `--list-models` branch,
before listing,
and `dist/modes/diagnostics-stderr.js:4-9` prefixes `Warning: ` and writes to standard error.

The message text comes from `dist/core/auth-guidance.js:11-13`,
and its two documentation paths come from `getDocsPath()` at `dist/config.js:384-386`,
which joins `docs` under `getPackageDir()`.
That function returns `PI_PACKAGE_DIR` when it is set (`dist/config.js:334-339`),
which is the package root a test already hands the child.

The listing prints the same guidance on standard output when no model is available,
at `dist/cli/list-models.js:24-27`,
and the branch exits 0 at `dist/main.js:813-815`.

Version history of the warning,
from the installed packages:

- 1.5.2 has no such push:
  `startupDiagnostics` is `deduplicateDiagnostics([...startupSettingsDiagnostics, ...runtime.diagnostics])` at `dist/main.js:766`,
  and `modelFallbackMessage` reaches only interactive mode at `:836`.
- 1.6.0 pushes it at `dist/main.js:762-763` and reports it through `takeUnreportedDiagnostics` at `:786`.

A fixture whose source catalog has no resolved credential printed nothing on standard error under 1.5.2,
and prints this warning from 1.6.0 on.

## Verification

Version under test:
`@earendil-works/pi-coding-agent` 1.8.0 as `pnpm-lock.yaml` links it,
read from `package/pi-plugin/openai-fast/node_modules/@earendil-works/pi-coding-agent`.

The harness is the package's own startup case:
a disposable `HOME`,
`PI_CODING_AGENT_DIR`,
a `models.json` naming both provider namespaces with no credential,
an empty `auth.json`,
and:

```sh
node <pi package>/dist/cli.js --offline --no-approve --no-extensions \
  --extension <package>/dist/final/node/index.mjs --no-skills --no-themes \
  --no-prompt-templates --no-context-files --list-models
```

Measured 2026-12-06T18:33Z:
status 0,
standard output the guidance alone,
and standard error exactly `Warning: ` followed by the same guidance and a trailing newline.

Catalog that works quietly:
the same command with a credential for either source (`apiKey` in `models.json`,
an `OPENAI_API_KEY`,
a stored key,
or a credential command) prints the model rows and nothing on standard error.

Catalog that warns:
no credential for either namespace,
which is the state the `none` scenario in the startup case describes.

A stack trace taken in that run named the push site:
`Array.push` at `dist/main.js:776`,
inside `createRuntime`,
called from `dist/main.js:785` through `dist/core/agent-session-runtime.js:348`.

## Verified workarounds

Assert the exact line Pi prints in that state,
and keep asserting emptiness for every state that has a configured source:

```ts
const noModelsGuidance = [
  'No models available. Use /login to log into a provider via OAuth or API key. See:',
  `  ${join(packageRoot, 'docs', 'providers.md')}`,
  `  ${join(packageRoot, 'docs', 'models.md')}`,
].join('\n');
const expectedStderr = (nativeConfigured || legacyConfigured) ? '' : `Warning: ${noModelsGuidance}\n`;
expect(result.stderr).toBe(expectedStderr);
```

Tradeoffs:
the assertion is exact,
so a release that rewords the guidance or adds a second diagnostic in that state fails the case until the fixture text is taken from the new build,
and the two paths depend on the `PI_PACKAGE_DIR` the fixture passes.

The alternative,
giving the `none` scenario a credential so no warning appears,
was rejected:
the case's name says no source is configured,
and a credential there would test a different state.

## What does not work

- Filtering the warning out of standard error before asserting:
  the case then cannot see any other diagnostic Pi adds in that state.
- Reading the guidance from the child's own output as the expectation:
  that turns the assertion into "standard error is not empty",
  which passes for a crash message too.
- Asserting only `result.stdout` and dropping the standard-error check:
  settings and extension diagnostics reach standard error,
  and dropping the check would hide a broken fixture.

## Upstream filing decision

Nothing to file.
The warning is deliberate:
the comment at `dist/main.js:771-773` says every mode reports the message at startup and after each replacement,
and that interactive mode shows the login guidance in place of a model.
This repository reads that behavior and asserts it,
no upstream issue or comment was drafted,
and the six-constraint check is not reached.
