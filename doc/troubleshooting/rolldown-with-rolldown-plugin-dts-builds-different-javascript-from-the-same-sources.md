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

### Checked again on 2026-12-25

- The plugin 0.31.3 and `rolldown` 1.6.0 are the newest releases;
  the reproduction keeps the unused module with the delay and drops it without,
  and drops it in both cases with the change of "Prototype".
- The project's own tests were run in a `node:24` container with and without the change.
  Some of them time out there on their own limit,
  another set each time.
  `with tsconfig declaration=false` failed in some of these runs,
  with the change and without it;
  run by themselves,
  those tests passed in every one of the alternating rounds of both.
- The project's rules that day:
  the form `bug_report.yml` of `sxzz/.github`,
  a minimal reproduction is required,
  and a pull request has to name the AI and leave the box about human review to a human.
- The searches of that day found no report of this.
- [The reproduction](https://github.com/Aquaticat/rolldown-plugin-dts-side-effects-depend-on-load-order-reproduction) fails in two runs at the step "Expected" and nowhere else.
- A DeepSeek model,
  another vendor than the writer's,
  looked for rules the text breaks;
  what it found was weighed and worked in.

The boxes under "Validations" speak for the poster:
the owner has read the linked guide and code of conduct,
or reads them before the text is posted.

Posting puts the owner's account in front of strangers,
and a maintainer can hold a report they find careless against it;
whether to post is the owner's decision.

### Text to post

~~~md
Title: Source files loaded by the dts resolver ignore `"sideEffects": false`

### Reproduction link or steps

https://github.com/Aquaticat/rolldown-plugin-dts-side-effects-depend-on-load-order-reproduction

`package.json` says `"sideEffects": false`. `src/index.ts` imports `./noisy.ts`, uses nothing of it but a type, and `noisy.ts` calls `console.log`.

With rolldown-plugin-dts 0.31.3 and rolldown 1.6.0, `npx rolldown -c` drops `noisy.ts` from `index.js`, as it should. `SLOW=1 npx rolldown -c` keeps it: the config then delays the JavaScript import of `./noisy.ts`, so the load by the dts resolver comes first.

### Describe the bug

The same sources give different JavaScript, depending on which load comes first. Without any delay in the config, one of our packages came out in two versions.

The dts resolver [loads the source file](https://github.com/sxzz/rolldown-plugin-dts/blob/fb6ab23412/src/resolver.ts#L128-L135) with `packageJsonPath` but without `moduleSideEffects`, so Rolldown treats the module as having side effects.

Passing `moduleSideEffects: rolldownResolution.moduleSideEffects` to that `load` as well fixes the reproduction. It is the same call as in #394.

### Validations

- [x] Follow our [Code of Conduct](https://github.com/sxzz/.github/blob/main/CODE_OF_CONDUCT.md)
- [x] Read the [Contributing Guide](https://github.com/sxzz/contribute).
- [x] Check that there isn't already an issue that reports the same bug to avoid creating a duplicate.
- [x] Check that this is a concrete bug. For Q&A, please open a GitHub Discussion instead.
- [x] The provided reproduction is a [minimal reproducible](https://stackoverflow.com/help/minimal-reproducible-example) of the bug.

### Contributions

- [ ] I am willing to submit a PR to fix this issue
- [ ] I am willing to submit a PR with failing tests (actually just go ahead and do it, thanks!)

### Compensating engineering work will speed up resolution and support the project

- [ ] I'm willing to offer $16 for financial support

Written by an agent (Claude Code, claude-opus-5-6).
~~~

[load]: https://github.com/sxzz/rolldown-plugin-dts/blob/fb6ab23412c975ef47490760d906f8f6ed26a28d/src/resolver.ts#L128-L135
