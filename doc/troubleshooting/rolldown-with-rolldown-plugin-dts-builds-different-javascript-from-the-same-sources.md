# rolldown-plugin-dts 0.31.3 on Rolldown 1.5.1: unchanged sources build other JavaScript and another chunk name

Status:
**Written by Claude**,
unapproved and non-final.
Observed and measured on 2026-12-25.
The root cause is not determined.
Nothing in the repository is changed for it.

## Symptom

Building one package again and again from unchanged sources does not always give the same files.

- `package/claude-code-plugin/session-transcript`
  emits `dist/final/node/check-session-transcript-against-request-log-uzHXwCRO.mjs` in most builds
  and `check-session-transcript-against-request-log-BnDd8CFH.mjs` in the others.
  The two hold the same code with a class at another place in the file.
- `package/dsh-plugin/qwen-token-plan-individual`
  emits one of two `index.mjs` of different length:
  the longer one keeps a `PI_PLUGIN_DIRECTORY` statement that the shorter one drops.

There is no error.
It shows as a chunk file that is there after one build and gone after the next.
That matters where something holds the old name,
such as a Pants `files` list
([Pants reads a listed file after the build step beside it deleted it](pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md)).

## Root cause

Not determined.

What the runs under "Verification" show:

- Building in place and building into a staging folder give the same two variants at about the same rate,
  so the renaming of `package/config/rolldown` is not the cause.
- Without `rolldown-plugin-dts`,
  30 of 30 builds gave one set of names.
- With one thread in each of Rolldown's two thread pools,
  30 of 30 builds and another 25 of 25 gave one set of names.

So the output depends on the order in which work finishes,
and the declaration plugin takes part.
Upstream [Rolldown issue 10909](https://github.com/rolldown/rolldown/issues/10909)
describes one way that happens:
Rolldown numbers modules in the order their loads finish,
and a plugin that loses a module's package metadata lets the first load decide.
Whether that is what happens here is not established.

One candidate was tested and excluded:
see "What does not work".

## Verification

Versions:
`rolldown` 1.5.1 and `rolldown-plugin-dts` 0.31.3,
from this repository's install,
Node 26.15.1,
Linux x86-64.
`rolldown` 1.6.0 was released on 2026-12-23 and was not tried:
it is not installed on the machine this ran on.

In the package folder of the first symptom,
run this until two names have appeared:

```sh
# package/claude-code-plugin/session-transcript
for run in $(seq 30); do
  node ../../../node_modules/rolldown/bin/cli.mjs --configLoader native --config rolldown.node.config.ts >/dev/null 2>&1
  ls dist/final/node/check-session-transcript-against-request-log-*.mjs
done | sort | uniq --count
```

Counted runs,
each a build of that package:

- Gave two sets of names:
  the committed configuration (28 of one and 2 of the other in 30 builds),
  the configuration without the shared `bundle-import-resolution` plugin (27 and 3 in 30),
  and the configuration as it is,
  alternated with a patched declaration plugin (69 and 11 in 80).
- Gave one set of names:
  without `rolldown-plugin-dts` (30 builds),
  and with `ROLLDOWN_WORKER_THREADS=1 ROLLDOWN_MAX_BLOCKING_THREADS=1` (30 builds,
  then 25 more).

Of 43 builds of this repository whose output folder holds a hashed chunk name,
each repeated 10 times,
this package was the only one whose names varied.
A variant that shows in one build of ten is missed by ten builds about one time in three,
so others may vary too.

## Verified workarounds

- Build with `ROLLDOWN_WORKER_THREADS=1` and `ROLLDOWN_MAX_BLOCKING_THREADS=1`.
  In 25 rounds alternated with the default,
  the pinned build of this package took a median 0.92 of the default's time,
  with single rounds from 0.37 to 1.63,
  on a machine under load.
  Tradeoffs:
  only this one small package was timed,
  a large build loses its parallel parsing,
  and no run shows that one thread removes every variation,
  only that none appeared.
  It is not applied anywhere.

## What does not work

- Passing `packageJsonPath` where the declaration plugin loads a source module.
  [`src/resolver.ts`, lines 128 to 135](https://github.com/sxzz/rolldown-plugin-dts/blob/774ef17a4ad3d504e148f6e107ee34f93a8eca99/src/resolver.ts#L128-L135)
  loads a source file with its `id` alone when Rolldown's own resolution named another file:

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

  A copy of the installed plugin was patched to resolve the source file first and pass its `packageJsonPath`.
  It varied as often as the installed one (8 of 80 against 11 of 80),
  and a trace showed that this package never takes the second branch.
- Removing the shared `bundle-import-resolution` plugin,
  which calls `this.resolve` on the side:
  the names still varied.

## Upstream filing decision

Do not file.

`.out-of-scope/` holds no entry for Rolldown or for the declaration plugin.

Searched on 2026-12-25,
in `rolldown/rolldown` and `sxzz/rolldown-plugin-dts`,
for `deterministic`,
`nondeterministic`,
`module order between builds`,
`hash changes between builds`,
`chunk hash` and `this.load order output differs`:

- [Rolldown issue 10909](https://github.com/rolldown/rolldown/issues/10909),
  closed:
  the same kind of symptom,
  traced to another plugin.
- [rolldown-plugin-dts issue 296](https://github.com/sxzz/rolldown-plugin-dts/issues/296),
  closed:
  the order of members inside declarations,
  from the TypeScript compiler.
  Here JavaScript differs and declarations come from Oxc.
- [rolldown-plugin-dts issue 419](https://github.com/sxzz/rolldown-plugin-dts/issues/419),
  open:
  an entry loses its `.d.ts` by resolution order.
  Another effect.

Open pull requests 405 and 427 of the plugin touch resolving and claim nothing about this.
No report of this symptom was found.

The six constraints:

1. Is it upstream's fault:
   likely,
   not shown.
   Whether the plugin or Rolldown is at fault is unknown.
2. Can upstream fix it:
   unknown without a cause.
3. Is the use supported:
   yes,
   declarations for a library build are the plugin's purpose.
4. Would the project welcome our filing:
   not checked.
5. Will they likely fix it:
   unknown.
6. Prototype:
   none that works.

Filing puts the poster's account in front of strangers,
and a report without a cause or a small reproduction is the kind a maintainer may judge low-effort.
No recommendation is made,
and filing is the poster's decision.
The readiness check was not run,
since the draft is not fileable.

~~~text
# draft, do not file as-is: no root cause and no reproduction outside this repository
Title: The same sources give two different chunks with rolldown-plugin-dts enabled

rolldown 1.5.1, rolldown-plugin-dts 0.31.3 (generator oxc), two entries, package.json with "sideEffects": false.
Repeated builds of unchanged sources emit one of two chunk files: the same modules in another order, so another [hash].
It happens in about one build of ten. It did not happen in 30 builds without the plugin, nor with
ROLLDOWN_WORKER_THREADS=1 and ROLLDOWN_MAX_BLOCKING_THREADS=1.
~~~
