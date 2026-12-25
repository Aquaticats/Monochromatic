# rolldown-plugin-dts 0.31.3 loads sources without their side effects, so unchanged sources build other code

Status:
**Written by Claude**,
unapproved and non-final.
Observed,
traced and mended on 2026-12-25.
The mend is in `package/config/rolldown`;
nothing is changed upstream.

## Symptom

Building one package again and again from unchanged sources did not always give the same files,
with no error.

- `package/claude-code-plugin/session-transcript`
  emitted one of two chunk names,
  `check-session-transcript-against-request-log-uzHXwCRO.mjs` or `...-BnDd8CFH.mjs`,
  and moved `read-session-transcript.ts` between `index.mjs` and that shared chunk.
- `package/dsh-plugin/qwen-token-plan-individual`
  emitted one of two `index.mjs`:
  the longer one kept a `PI_PLUGIN_DIRECTORY` statement that the shorter one dropped.

A chunk that is there after one build and gone after the next matters where something holds its name,
such as a Pants `files` list
([Pants reads a listed file after the build step beside it deleted it](pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md)),
and a committed or published bundle that differs for no reason costs a red check or a release.

## Root cause

The declaration plugin loads some source files before their JavaScript import is resolved,
and gives Rolldown no word of their side effects.

1. For an import inside a declaration,
   the plugin's resolver resolves it,
   then loads the source file so its declaration gets made
   ([`src/resolver.ts`, lines 128 to 135][load]):

   ```ts
   await this.load(
     rolldownResolution?.id === dtsResolution
       ? {
           id: dtsResolution,
           packageJsonPath: rolldownResolution.packageJsonPath,
         }
       : { id: dtsResolution },
   )
   ```

   `rolldownResolution` knows `moduleSideEffects: false` for a file of a `"sideEffects": false` package.
   It is not passed.
2. Rolldown creates a module from what its first load knows.
   With no `moduleSideEffects`,
   the module counts as having side effects;
   `packageJsonPath` alone does not change that.
3. Whether this load or the ordinary import comes first differs from build to build.
   So the flag differs,
   and with it what tree shaking keeps and which chunk a module lands in.

Read off builds of `session-transcript`,
by asking `this.getModuleInfo` for each module of the package:
in the builds of one shape 15 modules carried `moduleSideEffects: true` that carried `false` in the other.
The usual output was built from wrong flags too:
in 67 of 80 builds three modules were flagged,
in the rest up to 18.
No order among the `resolveId`,
`load`,
`transform` and `moduleParsed` hooks told the two shapes apart,
since the load in question is a call of a plugin and no hook.

A reading of 2026-12-25 that `packageJsonPath` was not the cause,
because a copy patched to pass it where the plugin passes none still varied,
was too narrow:
that branch is never taken by this package,
and the missing property is `moduleSideEffects`.

## Verification

Versions:
`rolldown` 1.5.1 and `rolldown-plugin-dts` 0.31.3,
Node 26.15.1,
Linux x86-64.

### Without chance

Five files.
The plugin `late` holds back the JavaScript import's own resolution,
so the declaration plugin's load comes first in every build.

```json
{ "name": "repro", "type": "module", "sideEffects": false }
```

```ts
// src/noisy.ts
export type Shape = { readonly side: number; };
console.log('this module is side-effect free by package.json and nothing of it is used');
```

```ts
// src/index.ts
import './noisy.ts';
export type { Shape, } from './noisy.ts';
export const answer: number = 42;
```

```js
// rolldown.config.mjs
import { dts } from 'rolldown-plugin-dts';
const late = { name: 'resolve-the-javascript-import-late', resolveId: { order: 'pre', async handler(source, importer) {
  if (process.env.LATE === '1' && source === './noisy.ts' && importer?.endsWith('index.ts'))
    await new Promise((done) => setTimeout(done, 500));
  return null;
} } };
export default { input: ['./src/index.ts'], platform: 'neutral', plugins: [late, dts({ generator: 'oxc' })], output: { dir: 'out' } };
```

```sh
# install rolldown, rolldown-plugin-dts and typescript first
for late in 0 1; do
  LATE=$late npx rolldown --config rolldown.config.mjs
  grep --count 'side-effect free' out/index.js
done
```

It prints `0` then `1`:
the same sources give other JavaScript by the order of two loads.

### By chance

On the workstation this was found on
(16 cores,
load average 60 to 150),
`session-transcript` built one of its two shapes in 7 of 60,
11 of 80,
15 of 60 and 57 of 200 builds.
A rented 8-core machine never varied:
200 builds each as committed,
240 with 24 at once,
and builds with random delays in every hook all gave one output.
A count of outputs on such a machine says nothing about this defect.

## Verified workarounds

- Ask the resolver about each module's own file and state `false` when it says so
  (`package/config/rolldown/src/side-effects-as-the-package-says.ts`,
  in the shared node and neutral configurations).
  `session-transcript` gave one output in 100 of 100 builds with no module flagged,
  and no committed `bundle/node` file changed.
  Its test forces the early load
  (`src/side-effects-stay-as-the-package-says.unit.test.ts`).
  Tradeoffs:
  one question to the resolver for each module
  (on `package/mvm/cli`,
  1,167 modules,
  the median build took 1105 ms with it and 1138 ms without,
  ratio per round 1.03 with a range of 0.79 to 1.48),
  and it can only restate `false`:
  a module flagged without side effects that has some would stay so,
  which this defect does not produce.
- Build with `ROLLDOWN_WORKER_THREADS=1` and `ROLLDOWN_MAX_BLOCKING_THREADS=1`.
  55 of 55 builds gave one output.
  Tradeoffs:
  it hides the order and leaves the wrong flags,
  and a large build loses its parallel parsing.
  Not applied.

## What does not work

- Passing `packageJsonPath` without `moduleSideEffects`:
  the plugin already does,
  and the module is still flagged.
- Removing the shared `bundle-import-resolution` plugin,
  which calls `this.resolve` on the side:
  the output still varied (27 and 3 in 30 builds).

## Upstream filing decision

Not filed.
Filing is the decision of whoever files.

`.out-of-scope/` holds no entry for Rolldown or for the declaration plugin.

The six constraints:

1. Upstream's fault:
   yes,
   the plugin holds the resolution's `moduleSideEffects` and does not pass it on.
2. Upstream can fix it:
   yes,
   one property.
3. The use is supported:
   declarations of a library build are the plugin's purpose.
4. A contribution is welcome:
   the pull request template asks only that AI use be marked and reviewed,
   and no ban was found in `sxzz/.github` or `sxzz/contribute`.
5. They are likely to fix it:
   [issue 394](https://github.com/sxzz/rolldown-plugin-dts/issues/394) reported the same call losing `"type": "module"`,
   and [pull request 401](https://github.com/sxzz/rolldown-plugin-dts/pull/401) fixed it within a week.
6. Prototype:
   the diff under "Prototype" on the published build of 0.31.3.
   With it the reproduction prints `0` twice,
   and `session-transcript` gave one output in 80 of 80 builds against 69 and 11 without.

Searched on 2026-12-25 in `sxzz/rolldown-plugin-dts` and `rolldown/rolldown`,
issues and pull requests,
for `sideEffects`,
`moduleSideEffects`,
`this.load`,
`side effects tree shaking`,
`deterministic`,
`nondeterministic` and `hash changes between builds`:
no report of this.
[Rolldown issue 10909](https://github.com/rolldown/rolldown/issues/10909) is the same class of defect in another plugin.
No trust or blocklist file was found at the top of the repository.

### Prototype

```diff
 // src/resolver.ts
           await this.load(
             rolldownResolution?.id === dtsResolution
               ? {
                   id: dtsResolution,
                   packageJsonPath: rolldownResolution.packageJsonPath,
+                  moduleSideEffects: rolldownResolution.moduleSideEffects,
                 }
               : { id: dtsResolution },
           )
```

It was applied to the published build;
upstream's own tests were not run.

### Readiness

- Latest releases:
  the plugin 0.31.3 is the latest.
  With `rolldown` 1.6.0,
  the latest,
  the reproduction printed `0` then `1` on a rented machine on 2026-12-25.
- Reproduction by others:
  the steps above run from a clean folder.
  A public repository with a workflow that shows the failure was not made.
- Upstream's own tests with the diff:
  not run.

So no recommendation to file is made yet.
Filing puts the poster's account in front of strangers,
and a report judged low-effort can be held against it.

~~~text
# draft, not ready: no public reproduction repository and upstream's tests not run with the diff
Title: Source files loaded by the dts resolver ignore "sideEffects": false

### Reproduction link or steps

[the five files and the command of "Without chance"]

### Describe the bug

The dts resolver loads source files with this.load({ id, packageJsonPath }). Rolldown creates the module from that
load, without moduleSideEffects, so a module of a "sideEffects": false package counts as having side effects whenever
this load comes before the JavaScript import is resolved. The order differs between builds, so the same sources give
other JavaScript: a statement kept or dropped, a module in another chunk, another chunk hash.

Passing moduleSideEffects: rolldownResolution.moduleSideEffects beside packageJsonPath fixes the reproduction.
Same call as #394 / #401, the sibling property.
~~~

[load]: https://github.com/sxzz/rolldown-plugin-dts/blob/fb6ab23412c975ef47490760d906f8f6ed26a28d/src/resolver.ts#L128-L135
