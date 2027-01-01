# Pi's fallback window and output cap: read at build, never typed

This record is unapproved and not final;
the owner declares completion.
It says what this package does about one limit Pi owns,
what was run to check it,
and what is still open.

## What the owner decided

Rule `OLR` of `AGENTS.md` reads:

> A limit someone else owns
> (a model's context window,
> a provider's quota,
> a tool's maximum)
> is read from its owner at build or run time
> or learned from its refusal;
> never typed as a number.

The planning page
`doc/planning/every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner.md`
listed five declarations of Pi's default pair,
this package's among them,
and asked how they should be made.
The owner chose one of its options on 2026-11-30 at about 07:50
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four answers of 2026-11-30 at about 07:50 on typed limits"),
and that section quotes the option he picked:

> a build step asks the installed Pi,
> through its public `ModelRuntime`,
> what window and cap it gives a model that declares neither,
> and writes a file the package imports;
> the file is not checked in.

The same answer covers the Neuralwatt plugin and the Qwen listing package.
Other rounds own those two;
this record covers `package/pi-plugin/rate-limit-fallback` alone.

## Where the installed Pi answers

The pair is a default Pi applies while it composes a provider from a models file.
At `@earendil-works/pi-coding-agent` 1.7.0,
`dist/core/provider-composer.js` has two lines that read the pair.
Line 110 reads `contextWindow: definition.contextWindow ?? 128000`,
and then `maxTokens: definition.maxTokens ?? 16384`.
That file is Pi's own source and not its public surface,
so the build asks through the one interface the release exports,
which is `ModelRuntime`.
It is exported from the package's root entry,
declared in `dist/index.d.ts`,
and re-exported there from `dist/core/model-runtime.ts`.
Its `create()` takes a `modelsPath`,
and its `getModel()` answers for one provider id and model id.

A probe on 2026-11-30T08:42:28-05:00 walked every subpath of both installed packages' exports maps,
and imported each one,
because a subpath that resolves does not prove a name is a value
(rule `TPF`):

```text
@earendil-works/pi-coding-agent 1.7.0: "." binds 157 names; "./rpc-entry" binds none
@earendil-works/pi-ai 1.7.0: "." 87, "./models" 11, "./session-resources" 2, "./compat" 147,
  "./providers/*" 12 (probed as "./providers/all"), "./api/*" 3, "./utils/*" 5 (probed as
  "./utils/estimate"), "./oauth" none; "./bedrock-provider" imports @aws-sdk/client-bedrock-runtime
  at load, which this checkout does not install, so it was not imported
```

A second probe at 2026-11-30T08:47:59-05:00 asked that root entry for the pair.
It composed one models file that declares two models:

```text
root export binds ModelRuntime: function
ModelRuntime.create: function
model declaring neither limit: contextWindow=128000 maxTokens=16384
model declaring 128001 and 16385: contextWindow=128001 maxTokens=16385
pi-coding-agent version: 1.7.0
```

The last two lines are that probe's own positive control.
The window-less declaration comes back with Pi's fallback,
and a declaration stating a pair comes back with that pair.
So the read is shown able to report a difference,
rather than returning one pair whatever it is asked.

## What the build does

`mise run //package/pi-plugin/rate-limit-fallback:generate:pi-fallback-limits`
runs `src/generate-pi-fallback-limits.ts`.
That task is the `depends` of this package's `build` and `lint:oxlint`,
and through `build` of `test:unit` and `verify:extension`.
The type check runs no generating step:
a caller that needs the module runs `mise run //package/pi-plugin/rate-limit-fallback:buildAndLint:types`,
which builds and then type checks.
The step:

1. loads `@earendil-works/pi-coding-agent` at run time,
   and checks that its root entry still exports `ModelRuntime` with a static `create()`;
2. writes a models file of its own under the package's ignored `.cache` folder,
   and declares two models in it,
   one stating neither limit and one stating a pair of its own;
3. composes a `ModelRuntime` over that file,
   with no stored credential and no catalog network;
4. holds the composed answer to the control,
   then to "a positive whole number on both halves";
5. writes the pair into `src/pi-fallback-limits.generated.ts` through a partial file of its own,
   named after its process and a random part and created exclusively,
   then renamed over the module,
   with the text `src/render-pi-fallback-limits-module.ts` renders.

Two runs of the step at once are ordinary,
not rare:
the package's `lint` starts a type check and a linter,
and the linter runs the step through its `depends`,
so two `lint` runs at once,
or one beside a `build`,
are two runs of it.
Until 2026-12-04 both runs wrote one file named `<target>.partial`,
and the second rename answered `ENOENT: no such file or directory, rename`,
so a `lint` run failed at its first step for no fault of the code it lints.
Each run's partial has a name of its own,
so one run's rename never takes another's file away,
and both runs end without an error whichever renames last.
The text is the same for the same release,
so which rename lands last decides nothing about what the module holds.
A partial a killed run left behind is read by nobody,
and no run removes it:
the next run names its own partial and writes beside it,
so the leftover stays in `src/` until someone removes it.
It is ignored by Git,
because this package's `.gitignore` ignores the module and every partial beside it.
A run whose own rename fails removes its own partial before it throws.

Nothing in the generated file is typed by a person.
Its two numbers are the values the step read,
and two runs against the same release write the same bytes,
because no timestamp or path reaches it.
The file is ignored by this package's `.gitignore`,
so a checkout never carries it.
`build` and the linter run the step first;
the tests run it through `build`,
and the type check does not.
So `lint:types` alone with no generated module fails to resolve the import,
and so does a `lint` there,
whose linter writes the module for the run after it.
`src/model-pools.ts` imports the pair for the limits the pool advertises before a session binds,
and the built bundle carries the numbers it read at build time.

The step refuses with one line when the installed package cannot answer,
and writes nothing.
It refuses when the package cannot be loaded,
when its root entry exports no `ModelRuntime` or one with no static `create()`,
when the runtime it composed has no `getModel()`,
and when the control's own declared pair did not come back,
so that the probe cannot report a difference.
It also refuses when Pi composed no usable window and cap for the window-less probe,
which is what a release that stopped applying its fallback would show,
or one that moved the models file it reads.

Each line ends by naming the task to run,
and no line leaves a number behind.
One run took a copy of the step to a folder where the package is not installed.
At 2026-11-30T09:35:23-05:00 its printed line read:

```text
[error] [2026-11-30T14:35:23.420Z] [generate-pi-fallback-limits] rate-limit-fallback: cannot ask the installed Pi what window it gives a model that declares none: @earendil-works/pi-coding-agent could not be loaded (Error [ERR_MODULE_NOT_FOUND]: Cannot find package '@earendil-works/pi-coding-agent' imported from <the copy's own path>/generate-pi-fallback-limits.ts). Run mise run //package/pi-plugin/rate-limit-fallback:generate:pi-fallback-limits from a checkout whose workspace dependencies are installed.
```

That line stands as the copy printed it,
with the copy's own path shortened here to `<the copy's own path>`,
because that path is a scratch folder that expires.
The same copy with the package linked beside it wrote the file.
It printed one success line.
So a reader of the build in a checkout where Pi was never installed meets that first line,
never a missing-import trace and never a typed fallback.

## The control that used to compare a typed pair

`src/verify-provisional-limits.ts` composed a window-less model through the installed release,
and compared the result with the pair `src/model-pools.ts` held as a literal.
The literal is gone,
so the comparison changed meaning instead of going away.
The control now holds the built package's pair to what the installed Pi answers.
That is a different claim,
and still worth running:
the build step's own read cannot catch a bundle that was built against an older release,
and this control can.
It also keeps the definition of Pi's answer in one place,
composing its own probe with a declaring control beside the window-less model.
Its failure text names which half is wrong,
and a hand-typed number that reached the built bundle fails it.
Built from an edited module holding 131072 while the installed Pi answers 128000,
`src/verify-pi-session.ts` failed with
`AssertionError [ERR_ASSERTION]: the built package carries a window the installed Pi does not answer`,
`actual: 131072, expected: 128000`,
at 2026-11-30T09:37:17-05:00.

## The controls on the generated file

All of them live in `src/generated-limits.unit.test.ts`,
except the two runs of the write,
which live in `src/write-generated-module-twice-at-once.unit.test.ts`,
and each was shown red and then green.

The first holds the file to what the step writes:
the step run to a folder of its own writes the same bytes twice.
It was red when the module on disk held a hand-typed 131072 while the bundle carried 128000,
and green after the step wrote it again.

The second holds the built entry to the pair the file states.
It was red from the stale bundle of the same edit.
Its failure was a mismatch:
`expected ... to have nested property 'PI_FALLBACK_CONTEXT_WINDOW' of 128000, but got 131072`.
The case was green after the build.

The third holds both virtual models to it before a session binds,
which is the same comparison over `virtualModelDefinitions()`.

The fourth is the checkout without the file.
With the module removed,
the `build:js:node` task alone failed.
Its own line read:
`[UNRESOLVED_IMPORT] Could not resolve './pi-fallback-limits.generated.ts'`.
The package's `build` task runs the step first,
and it wrote the file and finished.

The last six are the refusals above,
each driven through a stand-in package the suite writes.
The suite makes its fixture folders and stand-in modules under the test harness scratch root
(`@monochromatic-dev/test-harness-core/ts/scratch-root.ts`),
which exists in every checkout and in a Pants sandbox,
so no case depends on a package `.cache` folder that a fresh sandbox does not carry.
They are the package that cannot be loaded,
the root entry with no `ModelRuntime`,
one whose class states no static `create()`,
the runtime with no `getModel()`,
the runtime that composes no usable pair,
and the one that answers a single pair for every declaration.
Each case asserts one line on standard error,
the task's name in it,
and no file at the output path.

The two runs of the write are held at the seam between the partial file and the rename,
so the two meet on every run of the case rather than in a race.
With the write as `main` had it on 2026-12-04 the case was red:
one run ended with `ENOENT: no such file or directory, rename`,
because both runs wrote one partial and the first rename moved it away.
With each run's partial named after its own process and a random part it is green:
both runs end without an error,
the target holds one of the two whole modules and never half of either,
and a run that cannot publish removes the partial it wrote and touches no other.
The leftover case plants a partial named as another run would name it,
and holds the run to leaving it where it is:
nothing reads it,
so the file a killed run owned stays until a person removes it.

One refusal in the step is untested:
the one that names a manifest stating no version.
Reaching it needs a stand-in that composes models the way Pi does,
because that read happens only after a pair was read,
and the branch words a diagnostic rather than deciding what is written.

## What this round did not measure

A virtual model that declares no window and no output cap at all is unmeasured here.
Pi's own `dist/core/virtual-models.js` `createVirtualModel` fills a window of zero,
and an output cap of zero,
when a definition declares neither,
and Pi's `docs/virtual-models.md` states that unset limits are unknown.
So a missing declaration is a path Pi allows.
Whether Pi compacts sensibly for this pool with zeroes there has not been measured,
and the fourth gate read of 2026-11-30 that put the question to the owner says so as well.
This round changed nothing for it.
The entry keeps declaring the pair,
because that is what the owner's answer covers.

Two smaller things were not run.
The `./bedrock-provider` subpath of the installed `pi-ai` was not imported.
Loading it pulls in `@aws-sdk/client-bedrock-runtime`,
which this checkout does not install.
And no request was made to any provider.
The step composes catalogs and never dials one:
its base URL is `http://127.0.0.1:0/v1`,
its runtime is created with `allowModelNetwork: false`,
and `src/verify-pi-session.ts` replaces `fetch` with a refusal before any arm runs.
