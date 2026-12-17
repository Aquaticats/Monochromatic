# null-record-core

Ready to publish.

One owner for keyed records whose keys come from outside the code.

`nullRecord` returns an empty object with no prototype,
so a key such as `__proto__`,
`constructor`,
or `toString` stays an ordinary own property instead of reaching `Object.prototype`.
Issue 670 named this pattern after copies of `Object.create(null)` in
`@monochromatic-dev/upstream-fork-conf` and `@monochromatic-dev/dependency-catalog-core-pnpm`.

## Usage

```ts
import { nullRecord, } from '@monochromatic-dev/null-record-core';

const record = nullRecord<string, string>();
record['__proto__'] = 'value';
Object.getPrototypeOf(record); // null
Object.hasOwn(record, '__proto__'); // true
```

The two type parameters name the key and value types the caller works with:

```ts
const counts = nullRecord<'a' | 'b', number>();
counts.a = 1;
```

The returned type is `Record<TKey, TValue>` rather than an optional mapped type,
because `no-restricted-syntax/no-optional-escape` bans hand-rolled `Partial` shapes;
callers check absence with `Object.hasOwn`.

Prototype methods are absent by design,
so `record.hasOwnProperty` throws.
Use `Object.hasOwn(record, key)` at call sites that need the membership check.

## Sources this package owns

The production sites that build a keyed record from outside names import
`nullRecord`:

- `package/upstream-fork/conf`:
   the store,
   its copies,
   schema defaults and migration merges.
- `package/dependency-catalog/core-pnpm`:
   the default and named catalog maps copied from workspace YAML.
- `package/upstream-fork/p-map`:
   the keyed result object.
- `package/mcp/stdio`:
   the strict tool-argument entries object whose `in` check must not see inherited names.
- `package/env-local-json/core`:
   decrypted store values and selected fill-in values keyed by environment variable name.
- `package/pi-plugin/statusline` and `package/open-code-review-issue/cli`:
   lowercase response header maps keyed by names a peer sent.
- `package/config/tofu`:
   hostname-keyed seed,
   cache,
   accumulation and result maps.

## Records left apart

Some places look like this pattern but answer a different question.

- `package/kv-store/core`'s decycled value copy preserves the original value's
  own properties and prototype;
  it uses an own-property definition for `__proto__` rather than turning a
  data value into a prototype-less map.
- `package/jsonc-edit/core-ts`,
  `package/figma/kiwi`,
  `package/toml-edit/core` and `package/repository-move/cli` decode or collect data values that keep
  `JSON.parse`-like plain objects for their consumers,
  guarding own `__proto__` properties where their write path needs it.
- `package/upstream-fork/conf.fuzz/upstream-conf` is a vendored upstream
  snapshot pinned for the differential oracle,
  so its copy stays verbatim.
- Test fixtures in `package/type-guard/core`,
  `package/upstream-fork/p-memoize` and `package/pi-plugin/openai-fast` construct null-prototype or exotic
  objects deliberately to exercise other code,
  and stay literal so they do not depend on the helper.

The config store and the package catalog both use `nullRecord` for their
container,
while their key policies stay apart:
the conf fork refuses `__proto__`,
`constructor` and `prototype` in non-dot
mode to match upstream `conf`,
and the catalog accepts every valid npm package name while rejecting invalid
ones.

## Lint rule decision

No repository lint rule is added for `nullRecord`.

Whether a key comes from outside is data flow across functions,
not a syntax shape an Oxlint rule can see.
A rule over object literals or assignments would flag ordinary data objects
and still miss records whose keys arrive through a helper,
a parameter or a map.
The helper's TSDoc and tests state the reason and the `__proto__` behavior,
and the production sites above import it directly.
If a future check can name the outside key source without guessing,
it can require `nullRecord` at that boundary.

Source imports use the package's `/ts` subpath,
per `doc/decision/workspace-ts-source-imports.md`.
