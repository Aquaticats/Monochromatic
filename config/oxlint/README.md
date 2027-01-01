# @monochromatic-dev/config-oxlint

Shared oxlint configuration for Monochromatic repositories,
exported as a typed `OxlintConfig` object and consumed by the root `oxlint.config.ts`.

## Usage

The root `oxlint.config.ts` imports and re-exports the shared config:

```typescript
// oxlint.config.ts (monorepo root)
import base from '@monochromatic-dev/config-oxlint/ts';
import { defineConfig, } from 'oxlint';

export default defineConfig({ ...base, },);
```

Uses spread instead of `extends` because `extends` does not inherit every top-level field:
measured on oxlint 1.98.0,
it inherits `categories`,
`options`,
`plugins`,
and `overrides`,
but not `env` or `ignorePatterns`.
Spreading keeps every field under this repository's control.

The package default export resolves to the prebuilt,
self-contained `dist/final/node/index.mjs`,
which bundles the config and references five co-located plugin sidecars (`plugin-*.mjs`) by relative `file://` URL.
It is publishing output for consumers outside this repository.
A repository root lints through the `/ts` source subpath instead,
and `/ts/*` names individual files.
It needs no build before linting,
and a lint run keeps reading live plugin source.
Rule ST3 and `doc/decision/workspace-ts-source-imports.md` own that choice.

## Structure

```text
src/
  config-base.ts    -- config shape minus jsPlugins, shared by both entries
  index.ts          -- dev entry (./ts): spreads base, resolves plugins to /ts source
  index.node.ts     -- built entry (.): spreads base, points jsPlugins at sidecars
  plugin-tsdoc.ts                 -- sidecar entry, bundles tsdoc plugin /ts source
  plugin-no-restricted-syntax.ts          -- sidecar entry, bundles syntax plugin source
  plugin-prefer-readonly-parameter-type.ts -- sidecar entry, bundles semantic readonly plugin source
  plugin-stylistic.ts                     -- sidecar entry, bundles stylistic plugin source
  plugin-test-import.ts                   -- sidecar entry, bundles test-import plugin source
  overrides.ts      -- file-pattern overrides (.d.ts, .test.ts, .config.*, etc.)
  rules/
    tsdoc.ts        -- tsdoc jsPlugin rule severity configuration
    correctness.ts  -- correctness, typescript, jest suppression, perf rules
    restriction.ts  -- restriction rules and no-disable enforcement
    style.ts        -- style and pedantic rules
```

## jsPlugin resolution

The built entry (`index.node.ts` -> `dist/final/node/index.mjs`) points `jsPlugins`
at co-located sidecar `.mjs` files via relative `file://` URLs,
so no plugin resolution happens at lint time (the optimization in issue #238).

The development entry (`index.ts`,
the `./ts` export) instead resolves each plugin's
`/ts` source subpath with `import.meta.resolve()` at config evaluation time,
because oxlint's Rust resolver doesn't understand pnpm workspace package names (Node.
js handles workspace resolution).
This lets development linting track live plugin source without a rebuild.

## Warning severity

`options.denyWarnings` is `true`,
so a `warn` severity changes how a finding is presented;
it does not make the finding non-blocking.
Warnings and errors both fail a lint run.
Rule comments and migration pages must not describe `warn` as non-blocking.

## Type-aware options

The shared config enables `options.typeAware` and `options.typeCheck`.
The repository's Oxlint wrapper (`package/monorepo-task/core-exec/src/oxlint-wrapper.ts`)
sets `OXLINT_TSGOLINT_PATH` to `tsrs-lint` from the root `tsrs` dependency,
so type-aware rules and type checks run on `tsrs-lint`.
Consumers inherit both options through the root config import,
so Pants targets do not need equivalent CLI flags.

## Related packages

- @monochromatic-dev/oxlint-plugin-tsdoc:
   jsPlugin providing TSDoc validation rules
- @monochromatic-dev/oxlint-plugin-no-restricted-syntax:
   jsPlugin for banned syntax patterns
- @monochromatic-dev/oxlint-plugin-prefer-readonly-parameter-type:
   jsPlugin for semantic readonly types and mutation contracts
- @monochromatic-dev/oxlint-plugin-stylistic:
   jsPlugin for TSDoc asterisk-prefix,
   one-item-per-line,
   semicolon,
   and expression-structure formatting
- @monochromatic-dev/oxlint-plugin-test-import:
   jsPlugin requiring test files to import their package's built artifact instead of its source
- @monochromatic-dev/oxlint-plugin-shared:
   shipped runtime helpers imported by plugin rules
- @monochromatic-dev/oxlint-plugin-test-support:
   private fixture-test helpers for plugin unit tests

The first five packages are JS plugins (`jsPlugins`),
not config packages.
They implement rule logic;
this package configures rule severity and options.
Those five plugin packages are declared as dependencies of this package:
the development entry resolves their `/ts` source via `import.meta.resolve()`,
and the build bundles that source into the sidecars.
The shared package is a runtime dependency of plugin packages;
the test-support package is dev-only.

## Owner answers of 2026-11-10

- Asked what to do about the `main()` wrappers issue 1382 names,
  the owner answered at 2026-11-10T09:48:06-05:00:
  "Sweep and add a rule (Recommended)".
  So the wrapper is removed from the files
  that still end with `await main();`,
  and `no-main-wrapper` joins the repository's own `no-restricted-syntax` lint plugin.
