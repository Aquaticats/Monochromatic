# @monochromatic-dev/test-harness-core

Ready to publish.

Jest-style test harness built on chai and sinon.
Designed to replace `bun:test` as the monorepo's test primitive with a runtime-neutral,
self-contained alternative.

## Package responsibilities

This package remains the runner and convenient entry point.
Its existing exports forward to responsibility-focused packages:

- [module-test-expect](../core-expect/README.md):
  matchers,
  scoped assertion tracking,
  and type assertions.
- [module-test-sandbox](../core-sandbox/README.md):
  disposable Sinon sandboxes,
  guarded mocking,
  and restoration ownership.
- [module-test-diagnostic](../core-diagnostic/README.md):
  failure formatting,
  assertion-source inspection,
  and harness-frame filtering.

Existing test imports do not need to change.
The runner retains execution,
async-context attribution,
timeouts,
and verdict reporting.
It injects its existing runtime adapter into the sandbox implementation.
The extracted packages do not import the runner in production.

## Fixture Git environment

`@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts` is the Node-only subpath module every
package's tests import to run Git in a throwaway repository without this account's commit service.
It gives a fixture's child the standing Git search path,
no `DBUS_SESSION_BUS_ADDRESS` or `XDG_RUNTIME_DIR` of this account (set to absent so a
spawner that merges `process.env` cannot restore them),
and no user Git configuration.
It is not re-exported from `index.ts`,
for the same browser-neutral reason as `scratch-root.ts`.
`package/git-policy/cli/bin/fixture-git-environment-for-tests.ts` re-exports this module,
so both paths answer one definition.

## Text contrast in a browser test

`@monochromatic-dev/test-harness-core/ts/text-contrast-fixture-for-browser-tests.ts`
is for Playwright tests that ask whether a person can read a page.
`textContrastAgainstItsBackground` is handed to `locator.evaluate`;
it answers the WCAG 2 contrast ratio of the element's text
and whether what is behind it is the darker side,
following slots and shadow roots and mixing translucent backgrounds.
It reads background colours only,
and refuses an element with nothing opaque behind it.

`@monochromatic-dev/test-harness-core/ts/started-server-address-fixture-for-tests.ts` is for tests that start a server:
`addressPrintedAfter` reads its output up to the line that names the address,
keeps reading afterwards,
fails with everything printed when the server ends first,
and names the line it read when what follows the words is no address.

## A web page's first answer against an empty page

`@monochromatic-dev/test-harness-core/ts/time-against-control-of-a-built-page.ts`
is the Node-only helper every web page's speed test uses in a Playwright `*.browser.test.ts` run by the browser job.
`expectBuiltPageWithinTimesOfAnEmptyOne` launches one headless Chromium with `browserType.launchServer`,
loads the page from its built `file://` URL or from the package's own loopback `http://` server until it has drawn,
calls `answerFirstUse` to fill the first input and wait until the right answer is shown,
and times the turn in Chromium's `Performance.getMetrics` `TaskDuration`,
the page main thread's processor time the browser reports.
It takes turns with an empty HTML page in the same browser,
compares them through `expectWithinTimesOfControl`,
and fails when the page takes more than `mostTimes` times the empty page.
For a built page the empty page is a local `file://` page in a temporary folder;
for a served page it is served by a loopback HTTP server the helper starts on a free port and closes when the scope ends,
so the control pays for the same way of loading.
A page that reads a fixed remote address names it in `servedFolders`,
a list of `urlPrefix`,
`folder` and `contentType` entries,
so its requests under those prefixes are answered from disk with no request on the network.
A served request whose path would leave its folder is answered with a forbidden status and one whose file is missing
with a not-found status.
A file page may request its built folder and a served page its own loopback origin,
beside the inline `data:` and `blob:` URLs a self-contained page carries:
everything else is blocked and fails the test with its URL.
A served page's URL must name a loopback host,
and the helper's own empty page server listens only on loopback.

A test file that uses it needs no browser fixture and skips the other browser projects itself,
because `Performance.getMetrics` comes from Chromium's CDP.
Its own test passes `chromium` from `@playwright/test`,
the built page's file URL or served page's loopback URL,
and `answerFirstUse`,
which waits for the page's own right answer and asserts it.
The module path contains `time-against-control`,
the shared helper module part the package test kinds check recognizes as a speed test.
A page's test sets `mostTimes` to one and a half times the highest ratio of five measurements of unchanged code,
with the spread and the machine recorded beside the constant.

`@monochromatic-dev/test-harness-core/ts/done-search-page-speed-support.ts`
is the one fixture the two Done packages' search page speed tests read.
It starts the package's own server on a free loopback port with a throwaway home and a disposable SQLite database,
seeds made-up tasks through the create endpoint,
and types the first search query until the made-up task's card is shown,
then reports the answer it saw.
It lives here because both Done packages resolve this package's `/ts/*` source subpath,
while neither package's TypeScript project includes the other package's folder.

## An empty home for every unit test file

Each `*.unit.test.ts` file gets an empty home and its own XDG folders,
temporary folder and scratch root before the file's later imports load.
The fresh folder sits under the real home's `temp/agent`,
and is removed when the file ends,
including when it fails;
a killed file leaves only that folder.
`DBUS_SESSION_BUS_ADDRESS` is removed and `XDG_RUNTIME_DIR` is a fresh folder.
`CARGO_HOME` and `RUSTUP_HOME` keep naming the folders of the real home,
also when they were not set before:
they hold the machine's Rust tools and nothing of the person.
Any other program that loads the harness keeps the environment it was given.

The test file must import the harness before any other runtime import,
because Node evaluates a file's static imports in source order,
and the harness entry sets the environment as it loads.
It works for a file started by the unit test program,
and for one started by hand with `node`.

`git` is the real Git in every such file,
also where this repository's Git wrapper stands first on `PATH`:
the wrapper would start a commit service with the empty home,
which outlives the test and installs every tool again
([issue 7386](https://github.com/Aquaticats/Monochromatic/issues/7386)).
A test about the wrapper sets `process.env.PATH = realSearchPath()` and works only in repositories of its own.

The harness export `realHomePath(relativePath)` returns a path in the real home,
so a test that needs something real there names it in its file with that one call;
the folder itself is not copied or changed.
`realRuntimeDirectory()` does the same for the real `XDG_RUNTIME_DIR`,
for a test that has to reach the person's service manager.

## Scratch root and temporary directories

`@monochromatic-dev/test-harness-core/scratch-root` is the Node-only subpath
module that owns where fixtures live and how temporary directories are created and removed.
`scratchRoot()` returns the canonical root under the user cache directory,
moved by `MONOCHROMATIC_TEST_SCRATCH`,
never the system temporary directory.
`usingTempDirectory({ prefix, parent?, canonicalize? })` creates a private
directory under that root and removes it recursively with `force` when the `await using` scope ends;
`usingTempDirectorySync()` is its synchronous variant for callers whose store API is synchronous.

Removal failures propagate to the caller;
nothing in the helper swallows a failed `rm` or emits a bare shutdown error.
Pass `canonicalize: true` when the path is compared with real paths or comes
from a symlinked parent such as macOS `/var` to `/private/var`;
directories created under `scratchRoot()` already have a canonical parent.
The built artifact is published as `./scratch-root`.

This module deliberately does not call `@monochromatic-dev/scratch-parent`,
the shipped tool helper:
a test fixture root must stay outside every checkout,
honours `MONOCHROMATIC_TEST_SCRATCH`,
and canonicalises the path,
while the shipped helper may place a tool's scratch under the nearest project `node_modules/.monochromatic`.
The shipped helper cannot depend on the test harness,
and this published harness cannot depend on the private scratch-parent package.

## Files Git lists

`listFilesWithGit` of `@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts`
(built as `./list-files-with-git`) answers which files a repository holds,
so that a test does not walk folders to find them:
a walk below `package/` lists every source folder there,
every build output it is not told to leave out,
and every installed dependency when it is told nothing.

```ts
// consumer.unit.test.ts
import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';

const buildFiles = await listFilesWithGit({
  repositoryRoot: '/repo',
  filesAskedFor: 'tracked',
  pathspecs: [':(glob)package/**/BUILD',],
},);
```

Each call says which files it asks for,
since that changes what a test sees:

- `'tracked'`:
  what Git holds.
  A file written and not yet added is not there.
  Git reads its index and lists no folder.
- `'tracked-and-new'`:
  also new files that no ignore rule covers,
  for what must count before it is added,
  such as a test file that has to run.
  Git lists every folder it does not ignore under the fixed beginning of the pathspecs,
  which below `package/` is thousands of folders.

Neither holds an ignored file,
a file deleted from the working folder,
or one a sparse checkout left out.
Where every file sought is at one depth,
such as `package/*/*/package.json`,
a glob of that depth lists fewer folders than asking Git for new files.

## Process state overrides

`@monochromatic-dev/test-harness-core/process-state` is the Node-only subpath
module for process-global state that must be put back when a scope ends.
Every helper snapshots the state it replaces,
restores it when the scope exits through a value or an error,
and restores absence when the state was not set before.

- `withEnvironmentVariable(change)` and `withEnvironmentVariables({ changes })`
  set a value or delete the variable when `value` is omitted,
  restoring the previous value or absence in reverse order.
- `withProcessArguments({ append })` appends arguments and restores the whole argument vector from before the scope,
  so another writer's changes do not leave the appended arguments behind.
- `withWorkingDirectory({ path })` enters a directory and returns to the previous working directory on disposal.
- `replacePropertyValue({ target, name, value })` replaces one property value
  and restores its previous own descriptor,
  or removes it again when no own property existed.
- `disposableWithEffect({ effect, dispose })` returns a disposable whose
  `disposalEffect` states whether disposal `releases` a shared membership or `cancels` work,
  so callers can read the contract instead of guessing it.

The built artifact is published as `./process-state`.

## Fuzz run count

`@monochromatic-dev/test-harness-core/ts/fuzz-run-count.ts` is the Node-only
subpath module every fuzz sidecar reads its per-property run budget through.
`fuzzRunCount({ variable, defaultRuns })` returns `defaultRuns` when the environment variable is missing,
empty,
or whitespace-only,
returns a plain positive integer override verbatim,
and throws `FuzzRunCountError` naming the variable when the value is malformed
or asks for zero runs,
so a campaign that would run no property cannot pass silently.
The built artifact is published as `./fuzz-run-count`.

## Disk work of a run

A fast drive hides disk work,
so a test counts it and never judges it by a time.
`@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts` holds `expectDiskWorkOfRunWithin`,
which runs a command under [`strace`](https://man7.org/linux/man-pages/man1/strace.1.html),
counts opens,
failed opens,
looks at a file,
reads and the bytes read,
folder listings,
mappings,
writes,
waits for the drive and changes on the files under the folders the test names,
counts the programs the command started,
and fails when any of it is more than the job needs.
`countDiskWork` of `ts/count-disk-work-of-a-run.ts` gives the counts alone,
for a comparison with a control run.
`readingEachFileOnce` is the bound of a job that reads each file it needs once,
whole,
taken from the files on the drive after the run.
`allowedToStartAScript` is what starting a script by its first line takes of the script on the system at hand,
from a control that does nothing:
the `env` of Ubuntu 26.04 opens a script before the program it names does.
A test that cannot import this package,
as the test of a Rust crate cannot,
runs `src/count-disk-work-for-a-test-in-another-language.ts` with Node from its source,
which counts and judges by the same code.
A program that stands in front of another also starts that one and looks at more than its inputs:
`--starts <file name>` allows one program of that name to be started,
and requires it,
and `--allow <json>` allows more of a named kind of work for a path or for a folder and all below it.

The bound comes from the input the test gave the program
(a file read once costs one open and no more bytes than it holds),
never from a number typed in.
What a program in front of another does beyond that,
its test states one thing at a time,
each with its reason.

It needs Linux and `strace`,
and fails when it cannot count:
when `strace` is missing or refused,
when the program's own start is not in the trace,
and when the program makes an `io_uring` ring that the kernel reads by itself.

What it cannot see:
the reads of a file mapped into memory
(the mapping is counted),
which includes the program's own file and its libraries;
work the program asks another,
already running program to do;
and work sent through an `io_uring` ring the program enters itself.
It sets `UV_USE_IO_URING=0`,
so Node's file work shows as ordinary calls.
The built artifacts are published as `./expect-disk-work-of-a-run` and `./count-disk-work-of-a-run`.

## Node V8 coverage child environment

`@monochromatic-dev/test-harness-core/ts/node-v8-coverage-child-environment.ts`
builds the environment a Node child needs to write V8 coverage files
when its `NODE_OPTIONS` carries `--permission-audit` or `--permission`
(the [troubleshooting note](../../../doc/troubleshooting/node-permission-audit-leaves-node-without-an-inspector-so-v8-coverage-writes-nothing.md#nodejs-26140-with-node_options--permission-audit-creates-no-v8-inspector-so-node_v8_coverage-writes-no-file)
explains why Node writes none).
`nodeV8CoverageChildEnvironment({ coverageDirectory, environment })` sets
`NODE_V8_COVERAGE` on a new environment object and appends `--allow-inspector`
to the child's `NODE_OPTIONS` only when a permission flag is present and the grant is missing.
It keeps the audit and every other session flag,
and leaves the parent environment untouched;
the tradeoff is one `[PERM0004]` security warning on that child's stderr.
The built artifact is published as `./node-v8-coverage-child-environment`.

## Why not an existing framework

Vitest was evaluated and rejected;
it requires substantial configuration
and pulls in Vite's transform pipeline,
adding a black-box build step between test source and execution.

This package is plain TypeScript with zero magic.
Every failure is traceable through plain `Error` cause chains
and tagged structured logs (console + `.jsonl` file output).
No test transforms,
no custom module resolution,
no framework-specific globals.

`bun:test` couples every test file to a single runtime.
This package provides the same ergonomic API (`describe`,
`it`,
`expect`) backed by chai for assertions and sinon for mocking,
so tests run on any JavaScript runtime that supports ESM,
including browsers.

### Concurrent by default

Suites run children concurrently via `Promise.allSettled`.
This is the correct default for well-isolated tests:
sequential execution masks shared-state bugs by making pass/fail order-dependent.
Concurrent execution surfaces these immediately.
`Promise.allSettled` is the most portable concurrency primitive available;
it works identically across Node,
Bun,
Deno,
and browsers without framework-specific worker pools or process forking.

Concurrency is capped at 16 children at a time by default to avoid overwhelming shared resources (file handles,
network connections,
database pools).
The limit is configurable per suite via the `concurrency` option.

## API

### `describe({ name, children, concurrency?, skip?, repeats?, timeout?, l? })`

Runs all children concurrently via `Promise.allSettled` by default,
capped at `concurrency` (default 16) simultaneous children.
Returns `{ name }` on success.
Throws `Error(name, { cause })` on failure,
with `AggregateError` as cause when multiple children fail.
Empty name makes the suite invisible in the error chain
and downgrades success logs from `info` to `debug`
so they stay out of default output.
Use empty-name describe as the top-level wrapper;
the filename already reveals what is being tested.
Under Node the file still says how many tests ran:
[the line a test file ends with](#the-line-a-test-file-ends-with).

Children are lazy {@link TestDescriptor} values from nested `describe` or `it` calls;
they do not run until the parent suite dispatches them.
Sequential,
bounded,
and unbounded modes all work without wrapping children in thunks.

- **`concurrency`** (`number`,
   default `16` at the root):
   maximum number of children running at the same time.
  The implementation adapts to the value:
  - `1`:
     sequential execution via `for...of` loop,
     no `p-limit` overhead
  - `2`..`Number.MAX_SAFE_INTEGER - 1`:
     bounded concurrency via [`p-limit`](https://www.npmjs.com/package/p-limit)
  - `Infinity` or `Number.MAX_SAFE_INTEGER`:
     unbounded concurrency via raw `Promise.allSettled`,
     no `p-limit` overhead

  A value that is neither sequential nor unbounded and is not a whole number
  is rejected with a `TypeError` naming the suite,
  the value,
  and the accepted forms,
  instead of reaching `p-limit` as an unattributed error.

  **Inherited by child describes.
  ** A nested `describe` without its own `concurrency` inherits the parent's effective value,
   so setting `concurrency: 1` once at the top sequences all descendants.
  Supported Node method stubs and spies are context-owned and do not require serialization.
  Other shared state,
  including fake timers and environment variables,
  still needs an outer sequential suite containing every affected reader and writer.
  Serializing sibling suites separately does not serialize the siblings against each other.
  See [Stubs and spies](#stubs-and-spies) for the exact ownership boundary.
- **`skip`** (`boolean | string`,
   default `false`):
   skips the entire suite without running any children;
  a string is logged as the reason
- **`repeats`** (default `0`):
   number of additional runs of the entire suite;
  `repeats: 2` runs the suite 3 times total

On success,
the suite emits one `info` line listing every passed child's name plus the suite's wall-clock duration:
`[PASS] childA, childB, ... (<duration>)`.
A skipped child is never on that line.
The suite lists its skipped children on an `info` line of their own,
`[SKIP] skipped: childC, ...`.
A suite whose every child was skipped prints no `[PASS]` line,
only `[SKIP] all skipped: childA, ... (<duration>)`,
and its parent lists it as skipped in turn.
Skipping fails nothing:
a file in which every test was skipped exits 0,
and [its last line](#the-line-a-test-file-ends-with) says that no test ran and how many were skipped.
The full `[outer] [inner]` tag chain precedes the verdict tag,
so the parent-children mapping is visible at default verbosity.
Per-test `[PASS]` lines are at `debug` (hidden by default;
surface with `MONOCHROMATIC_VERBOSE=true`).
On failure the suite emits a `[FAIL] (<duration>)` line at `error`.
Empty-name suites downgrade the success line to `debug`.
See the [Output format](#output-format) section for the full contract.

**Only one top-level `await describe` per file.
**
When a file has multiple logical suites,
wrap them in a single `await describe({ name: '', children: [...] })` where
the inner describes are un-awaited promises in the children array:

````ts
await describe({
  name: '',
  children: [
    describe({
      name: 'suite A',
      children: [/* ... */],
    },),
    describe({
      name: 'suite B',
      children: [/* ... */],
    },),
  ],
},);
````

Multiple top-level `await describe(...)` calls break test completeness:
`describe` throws on child failure,
so the first failing suite kills the process and **all subsequent suites are skipped**.
The wrapper pattern runs children through `Promise.allSettled`,
guaranteeing every suite executes regardless of earlier failures.

Derive `name` from the tested export.
When the test file exercises a single named export,
derive the suite name from the export itself rather than hardcoding a string literal:

- Functions:
  use `.name`:
  `name: myFunction.name` (stays in sync with renames)
- Objects:
  use `.constructor.name`:
  `name: myObj.constructor.name` (reflects the class or constructor that created it)

This keeps suite names automatically consistent with refactors.
Fall back to a string literal only when no single export is the test subject
(e.g. integration tests,
multi-export modules).

### `it({ name, fn, timeout?, skip?, repeats?, fails?, l? })`

Executes a single test case.
`fn` receives a `TestContext` containing:

- `expect`:
  scoped expect with assertion counting (`expect.assertions(n)`,
  `expect.hasAssertions()`)
- `sinon`:
  attempt-owned Sinon sandbox for stubs,
  spies,
  and fake timers.
  Each body attempt,
  including each repeat,
  receives a fresh sandbox and context object.
  Completion or timeout closes its mutation factories before restoration.
  The sandbox is created with default config.
  Custom `SinonSandboxConfig` is not supported on `TestContext`;
  configure fake timers through `sinon.useFakeTimers(...)`.

The global `expect` still works for tests that do not destructure the context.
Returns `{ name }` on success.
Throws `Error(name, { cause })` on failure or timeout.

- **`skip`** (`boolean | string`,
  default `false`):
  skips execution entirely,
  logs a `[SKIP]` tag,
  and returns immediately;
  a string is logged as the reason
- **`repeats`** (default `0`):
  number of additional runs after the first execution;
  `repeats: 2` runs the test 3 times total,
  with labels like `[run 1/3]`
- **`fails`** (`boolean | string`,
  default `false`):
  inverts pass/fail logic;
  a throwing test is treated as PASS,
  a passing test as FAIL;
  a string is logged as the reason alongside pass/fail output.
  Assertion counting is not verified for `fails` tests.

### `expect(actual)`

Jest-style matchers backed by chai:

- Equality:
  `toBe` (strict `===`),
  `toEqual` (deep),
  `toStrictEqual` (deep,
  alias for `toEqual`:
  same Chai deep equality)
- Truthiness:
  `toBeTruthy`,
  `toBeFalsy`,
  `toBeNull`,
  `toBeUndefined`,
  `toBeDefined`,
  `toBeNaN`
- Numeric:
  `toBeGreaterThan`,
  `toBeGreaterThanOrEqual`,
  `toBeLessThan`,
  `toBeLessThanOrEqual`,
  `toBeCloseTo`
- Strings:
  `toMatch` (regex or string)
- Collections:
  `toContain` (reference equality),
  `toContainEqual` (deep equality),
  `toHaveLength`,
  `toHaveProperty`,
  `toMatchObject`
- Errors:
  `toThrow` (bare,
  message,
  regex,
  or class)
- Types:
  `toBeInstanceOf`,
  `toBeTypeOf` (Chai type-detect check,
  not native `typeof`;
  `'object'` rejects arrays and `null`,
  while Chai accepts `'array'` and `'null'` at runtime even though the TypeScript parameter union omits them)
- Predicates:
  `toSatisfy` (custom predicate function)
- All-equal collections:
  `toAllBe` (every array element strictly equals the first,
  mirrors `toBe`),
  `toAllEqual` (deep,
  mirrors `toEqual`),
  `toSatisfyAll` (predicate holds for every element)
- Negation:
  `expect(x).not.toBe(y)`
- Async errors:
  await first,
  then assert on the caught error (see "Async error assertions")
- **Promise rejection** (legacy):
  `await expect(promise).rejects.toBeInstanceOf(Error)`
- **Promise resolution** (legacy):
  `await expect(promise).resolves.toBe(42)`

The all-equal matchers take an array actual and anchor on its first element,
so they assert mutual equality across the whole array (`expect([a, b, c]).toAllBe()`
replaces a transitive `toBe` chain).
`toAllBe` and `toAllEqual` throw on a non-array actual or fewer than two values,
since comparing zero or one value is a test-author mistake;
`toSatisfyAll` passes vacuously on an empty array,
mirroring `Array.prototype.every`.

Sinon-chai matchers for stubs and spies:

- `toHaveBeenCalled`,
  `toHaveBeenCalledTimes`,
  `toHaveBeenCalledWith`
- `toHaveBeenCalledExactlyOnceWith`,
  `toHaveBeenLastCalledWith`,
  `toHaveBeenNthCalledWith`
- `toHaveReturned`,
  `toHaveReturnedTimes`,
  `toHaveReturnedWith`
- `toHaveLastReturnedWith`,
  `toHaveNthReturnedWith`

`toHaveBeenCalledWith` requires the whole argument list to match exactly,
matching Jest and Vitest rather than sinon's loose `calledWith`,
which accepts calls with extra trailing arguments.
`toHaveBeenCalledExactlyOnceWith` adds the single-call count check on top of the same exact argument comparison.

Asymmetric matchers for use inside `toHaveBeenCalledWith`:

- `expect.stringContaining`,
  `expect.stringMatching`,
  `expect.objectContaining`,
  `expect.arrayContaining`
- `expect.anything`,
  `expect.any`

### `caught(act)`

Runs a call that must refuse and hands back what it threw,
so more than one thing can be asserted about the same refusal.

```ts
const refusal = caught(function readsAFutureVersion() {
  readArtifactSchemaVersion({ artifact, path, },);
},);

expect(refusal,).toBeInstanceOf(ArtifactParseError,);
expect((refusal as Error).message,).toContain('this reader knows',);
```

`toThrow` takes ONE expectation,
a message,
a pattern,
or a class,
so a test wanting both the class and the wording cannot ask for them in a single call.
Asking twice on one bound matcher does not work either:
chai rebinds the assertion subject to the error it caught,
so the second call asserts against that error rather than the function
and reports `expected SomeError... to be a function`.

This matters because an assertion naming only a message passes just as happily when the wrong error type is thrown.

`caught` refuses a call that returns,
naming it,
rather than handing back `undefined` for a later matcher to complain about in terms that never mention throwing.

Synchronous only,
deliberately.
A rejected promise needs no equivalent:
`expect(promise).rejects` awaits afresh on every matcher call,
so asserting a class and then a message against the same promise already works.

### `expectTypeOf`

Re-exported from the [`expect-type`](https://www.npmjs.com/package/expect-type) package.
Compile-time type-level assertions with zero runtime cost.

```ts
import { expectTypeOf, } from '@monochromatic-dev/test-harness-core';

expectTypeOf<string>().toEqualTypeOf<string>();
expectTypeOf({ a: 1, },).toHaveProperty('a',);
expectTypeOf<() => void>().toBeFunction();
```

### `testWithItsNeeds({ lack, howToGoOn, fn })`

The `skip` and `fn` of a test that needs something of its run,
such as a token or a running service,
to be spread into `it`:

```ts
it({
  name: 'asks the manager',
  ...testWithItsNeeds({ ...await probeTheManager(), howToGoOn, fn: async () => {}, },),
},);
```

A probe answers a `NeedProbe`:
an empty object when the need is there,
and otherwise a `lack` holding what is missing (`reason`)
and the environment variable through which a run states that it knows (`variable`).
Each package names its own variables.

- With nothing missing,
  the test runs,
  whatever the run states.
- With something missing,
  the test fails with `NeedAbsentError`,
  which names what is missing and ends with what `howToGoOn(variable)` says.
- It is skipped instead only when the variable is set to anything but the empty text.

## Output format

Test output goes through `@monochromatic-dev/logger-core`.
Every verdict record carries the full suite hierarchy followed by a dedicated `[PASS]`,
`[FAIL]`,
or `[SKIP]` tag.
The harness keeps default output compact by surfacing one suite-level info line
per parent and demoting per-test pass records to `debug`.

### Per-line shape

```text
[level] [iso-timestamp] [outer] [inner] [child] [verdict] message
```

The leftmost hierarchy tag is the outermost `describe`.
The rightmost hierarchy tag is the current `it` or innermost `describe`.
The verdict tag follows that hierarchy.
Each suite wraps its parent's logger with its own name,
`it` wraps that logger with the test name,
and the outcome wrapper appends the verdict tag.
Empty-name suites contribute no hierarchy segment.
Non-verdict records,
such as suite start traces,
have no verdict tag.

### What each level emits

- `info`:
  per-suite `[outer] [inner] [PASS] childA, childB, ... (<duration>)`,
  listing every passed child plus suite wall-clock duration,
  and `[outer] [inner] [SKIP] skipped: ...` or `[SKIP] all skipped: ...` naming the skipped ones.
  Mixed-result suites still emit a `[PASS]` names list without duration,
  so passing siblings stay visible alongside error-level `[FAIL]` rollup.
  `[SKIP]` records from tests and suites are also `info`.
  Visible by default.
- `error`:
  `[chain...] [FAIL] (<duration>)` for each failing test,
  plus rollup for each suite with failing children.
  Always visible.
- `debug`:
  per-test `[chain...] [PASS] (<duration>)` for each passing test,
  per-suite `[chain...] start (concurrency: N)` traces,
  and verdict for empty-name suites.
  Hidden by default;
  enable with `MONOCHROMATIC_VERBOSE=true` or `--verbose`.

The duration renders adaptively:
below 10ms shows one decimal place (`0.3ms`,
`9.9ms`),
10ms to 999ms shows whole milliseconds (`51ms`,
`999ms`),
and 1000ms or more shows seconds with one decimal (`1.2s`,
`15.3s`).
The harness measures with `performance.now()`,
so the sub-ms detail reflects the underlying clock,
not a synthetic estimate.

### The line a test file ends with

Under Node,
every test file that passes ends with one line on standard error:

```text
[PASS] repository-document-claims.unit.test.ts: 10 tests
```

The line is written whether or not the file's suites have names,
and it is the only line of a passing file whose suites have none.
It is written straight to standard error as the process ends,
not as a logger record,
so no log file holds it.

What the line counts:

- Tests:
  the `it` calls that ran and did what they were expected to,
  a `fails: true` test that threw among them.
  A test counts once however often it,
  or a suite around it,
  repeats.
  An `it` or `describe` that a test body runs itself is what that test is about,
  and is not counted.
- Skipped tests:
  `, 1 skipped`.
  A file where everything is skipped passes,
  with `0 tests, 1 skipped`.
- Skipped suites:
  `, 1 suite skipped`.
  The tests of a skipped suite are never looked at,
  so they cannot be counted one by one.
- Failures the file caught:
  `, 1 failure the file caught`,
  when a test failed and the file caught the error of its suite and still ends with status 0.

A file that fails prints its failure and no such line.

These files end with status 1 and an `[error] [<file>] [FAIL]` line that says why:

- No test ran or was skipped,
  for instance because every suite's `children` is empty.
- The process ended while a test or suite was still running:
  `process.exit` inside a test,
  or a promise that never settles while nothing else keeps the process alive.
  The line names what was running.
- No `describe` or `it` ran at all:
  a suite that is built and never awaited,
  or a file that calls none.
  Only a program that starts the file can see this one,
  with the preload named here.

#### A program that starts a test file

A program that decides by the exit status whether a test file passed starts it as:

```bash
node --import=@monochromatic-dev/test-harness-core/ts/refuse-a-test-file-that-ran-no-test.ts src/x.unit.test.ts
```

The program behind each `test.unit` task does,
as do the watch tasks,
the tasks that start one named test file,
the fuzz tasks and the node cells of the test matrix.
A file run by hand,
without the preload,
that starts no test ends with status 0 and is only recognisable by its missing line.

The preload keeps itself out of the arguments of processes the file forks,
and a worker thread loads it to no effect.
A test file that cannot import this package,
because its job installs nothing,
sets the number of tests it ran on `globalThis` under
`Symbol.for('number of tests a script ran with no shared harness, read as it exits')`.

#### Processes and worker threads of a test

Only the main thread of the process that runs the file writes the line.
The harness marks that process in the `MONOCHROMATIC_TEST_FILE_PROCESS` variable,
which a child inherits,
so a test file that a test starts prints no line and is not refused for running no test.
A test of the line itself removes the variable from the environment of the child,
or starts it with the preload,
which removes it.

Browser tests do not get the line.

### Worked example

For a file laid out as:

```ts
await describe({
  name: '',
  children: [
    describe({
      name: 'math',
      children: [
        it({ name: 'adds', fn: async () => expect(1 + 1,).toBe(2,), },),
        it({ name: 'subtracts', fn: async () => expect(2 - 1,).toBe(1,), },),
      ],
    },),
  ],
},);
````

a successful run prints (default verbosity):

```text
[info] [...] [math] [PASS] adds, subtracts (1.4ms)
[PASS] math.unit.test.ts: 2 tests
```

The empty-name root suite's enumeration goes to `debug`,
so it stays silent,
and the file's last line says how many tests ran.
With `MONOCHROMATIC_VERBOSE=true`,
per-test detail surfaces too:

```text
[debug] [...] [math] start (concurrency: 16)
[debug] [...] [math] [adds] [PASS] (0.5ms)
[debug] [...] [math] [subtracts] [PASS] (0.6ms)
[info]  [...] [math] [PASS] adds, subtracts (1.4ms)
[debug] [...] [PASS] math (1.5ms)
```

A failure in `subtracts` emits (default verbosity):

```text
[error] [...] [math] [subtracts] [FAIL] (0.7ms) Error: ... at fn (math.unit.test.ts:9:19) at runItAttempt (...)
Caused by: Error: ... at otherFn (...) at ...
[info]  [...] [math] [PASS] adds
[error] [...] [math] [FAIL] (1.4ms) Error: subtracts at runIt (...) at ...
Caused by: Error: ... at fn (math.unit.test.ts:9:19) at ...
```

The failing test's `[FAIL]` record emits during execution from inside `runIt`,
so it appears first.
After all children settle,
parent suite emits passing-siblings `[PASS]` record,
then suite-level `[FAIL]` rollup with wall-clock duration.
`Error.cause` carries the original failure for stack-trace navigation;
the `name` of each thrown `Error` matches the corresponding tag segment.

### Filtering verdict records

Process exit code remains authoritative for overall run success.
Verdict tags select individual log records for inspection.
A raw count measures records,
not unique test or suite outcomes:
a mixed suite emits passing-child summary `[PASS]` record and suite `[FAIL]` record,
while verbose output also contains each child's own verdict.

For captured console output,
select exact bracketed tag rather than bare outcome word:

```bash
rg --fixed-strings '[FAIL]' path/to/test-output.log
```

Replace `[FAIL]` with `[PASS]` or `[SKIP]` for those records.
Complete passing-test console output requires `MONOCHROMATIC_VERBOSE=true` or
`--verbose` because per-test passes remain debug-level.

Persistent logger sinks store each record as JSONL with verdict chain in `message`.
Select failures with:

```bash
jq --compact-output 'select((.message? // "") | contains("[FAIL]"))' path/to/run.log.jsonl
```

The fallback ignores logger marker records that have no `message` field.
The same selector works for `[PASS]` and `[SKIP]`.
Debug records reach JSONL even when default console sink hides them.
Names or diagnostics containing bare `PASS`,
`FAIL`,
`PASSAGE`,
or `FAILURE` do not match bracketed verdict selector.
A hierarchy name or unrelated message containing literal `[FAIL]` does match;
tags assume callers reserve bracketed outcome tokens for runner verdicts.

### Inline error diagnostics

Every `[FAIL]` summary record is fused with the caught error's first formatted
line (header plus stack frames concatenated inline) in one error-level logger call,
so the whole thing fits on a single tagged line and `grep` matches by message,
class,
or frame.
Subsequent `.cause` chain entries (each marked
`Caused by:`) and `AggregateError.errors` entries (marked `[N/M]`) follow on the next lines,
untagged because readers already know which suite or test the error belongs to from the summary's tag.
Each suite that re-throws walks the chain again with its own wrapping,
so a deeply nested failure appears at every enclosing level.

The log stream alone is sufficient for diagnosis.
This holds whether the rejection escapes uncaught (where Bun's runtime printer would also fire) or is
caught programmatically (where the runtime printer never fires).
Non-Error throws (`throw 'oops'`,
`throw 42`,
`throw null`) render as a single `Threw non-Error value: ...` continuation line.

### Top-level `try`/`catch` is supported

```ts
try {
  await describe({ name: 'suite', children: [/* ... */], },);
}
catch (e) {
  // Custom reporter, CI integration, post-failure cleanup, etc.
  // `e` is the wrapped `Error(name, { cause })` from the outermost suite.
}
```

The throw contract is preserved end-to-end.
Leaf failures throw `Error(testName, { cause: original })`;
parent suites wrap their children's errors in `Error(suiteName, { cause })` for a single failure or
`Error(suiteName, { cause: AggregateError(errors,) })` for multiple;
the top-level `await` rejects with the outermost wrapping.
The `.cause` chain is walkable programmatically,
which is also why the inline log is consistent end to end.

A consequence:
at process entry where no `try`/`catch` wraps the top-level `await`,
Bun's runtime printer dumps the cause chain again at the bottom,
after the harness output.
This duplicates content already inline-logged.
The harness deliberately does not suppress Bun's printer because the alternatives
each violate either the Promise contract or library isolation:

- Swallow at descriptor `then`:
   lies to awaiters (resolves with `undefined` on failure),
   silently discards user `onrejected` handlers,
   breaks `Promise.all` failure visibility,
   hides nested-await failures inside test fns.
- Process-wide `unhandledRejection` handler installed on import:
   invisible global side effect that affects any non-test code in the same process.

Users who find the tail dump noisy can wrap their top-level `await` in `try`/`catch`;
the wrapped error is fully diagnostic and the runtime printer no longer activates.

### Detached promise rejections in Node

Awaiting `it(...)` or `describe(...)` automatically activates one shared rejection observer
for the Node global realm.
Importing the library or constructing a lazy descriptor installs no listener.
Observing rejections needs no launcher flag or preload step.
Observation remains active until process exit so a rejection after a completed root is still reported.

An escaped rejection produces a separate record such as:

```text
[settings] [saves] [async work] [FAIL] unhandled promise rejection; test file failed
```

The awaited test or suite result is unchanged,
including any earlier PASS record.
PASS describes the awaited body only;
the async failure makes the file exit nonzero while unrelated siblings continue.
`fails: true` applies to the body's returned rejection,
not to escaped work.
No available execution context produces `[module-test] [unattributed async work] [FAIL]`;
the harness does not guess among concurrent tests.
Attribution follows the rejecting async context,
which need not be where the promise was originally created.

The detailed warning explains the usual causes and remedies:

- Await operations and async assertions.
- Stop and await background work during cleanup.
- Cancel timed-out work and wait for its termination.
- Fix dependency-owned leaks at their owning boundary.
- Put deliberate unhandled-rejection fault injection in a disposable child process,
  then assert its output and exit status.

This normally signals test-harness misuse;
timeouts and dependency-owned background work can also expose inaccessible cleanup promises.
Silencing the observer does not fix either case.

The verified Node modes are `throw` (default),
`none`,
`warn`,
and `warn-with-error-code`.
Explicit `strict` mode still terminates before the rejection event:
the harness does not take over uncaught exceptions.
Existing listeners remain installed and can still throw or override the final status themselves.
Reporter failures use a non-recursive emergency diagnostic;
unfinished reporting does not keep the process alive indefinitely.

See [the source trace and lifecycle verification](../../../doc/troubleshooting/module-test-unhandled-rejection.md).

## Usage

### Basic suite with matchers

```ts
// math.unit.test.ts
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

await describe({
  name: '',
  children: [
    it({
      name: 'adds two numbers',
      fn: async () => {
        expect(1 + 2,).toBe(3,);
      },
    },),
    it({
      name: 'deep-equals objects',
      fn: async () => {
        expect({ a: 1, b: [2, 3,], },).toEqual({ a: 1, b: [2, 3,], },);
      },
    },),
    it({
      name: 'checks types and truthiness',
      fn: async () => {
        expect(null,).toBeNull();
        expect(undefined,).toBeUndefined();
        expect(1,).toBeDefined();
        expect(1,).toBeTruthy();
        expect(0,).toBeFalsy();
        expect(Number.NaN,).toBeNaN();
        expect(new TypeError('x',),).toBeInstanceOf(Error,);
      },
    },),
    it({
      name: 'numeric comparisons',
      fn: async () => {
        expect(5,).toBeGreaterThan(3,);
        expect(5,).toBeGreaterThanOrEqual(5,);
        expect(3,).toBeLessThan(5,);
        expect(5,).toBeLessThanOrEqual(5,);
        expect(0.1 + 0.2,).toBeCloseTo(0.3,);
      },
    },),
    it({
      name: 'strings and collections',
      fn: async () => {
        expect('hello world',).toMatch(/world/,);
        expect('hello world',).toContain('world',);
        expect([1, 2, 3,],).toContain(2,);
        expect([1, 2, 3,],).toHaveLength(3,);
        expect({ a: 1, },).toHaveProperty('a', 1,);
        expect({ a: 1, b: 2, c: 3, },).toMatchObject({ a: 1, b: 2, },);
      },
    },),
  ],
  timeout: 5000,
},);
```

### Negation with `not`

```ts
expect(1,).not.toBe(2,);
expect([1, 2, 3,],).not.toContain(4,);
expect(1,).not.toBeUndefined();
```

### Error assertions with `toThrow`

```ts
it({
  name: 'catches errors',
  fn: async () => {
    expect(() => {
      throw new Error('boom',);
    },)
      .toThrow();
    expect(() => {
      throw new Error('boom',);
    },)
      .toThrow('boom',);
    expect(() => {
      throw new Error('boom',);
    },)
      .toThrow(/boo/,);
    expect(() => {
      throw new TypeError('x',);
    },)
      .toThrow(TypeError,);
  },
},);
```

### Async error assertions

Await the async operation first,
then assert on the result or caught error.
Avoid `.rejects` and `.resolves`:
they add an indirection layer
that obscures stack traces and makes assertion failures harder to diagnose.

```ts
// Preferred: await first, assert on the error
it({
  name: 'rejects on invalid input',
  fn: async () => {
    let caught: unknown;
    try {
      await parseConfig('/nonexistent',);
    }
    catch (error) {
      caught = error;
    }
    expect(caught,).toBeInstanceOf(ConfigError,);
    expect((caught as Error).message,).toContain('not found',);
  },
},);

// Preferred: await first, assert on the resolved value
it({
  name: 'resolves to the parsed config',
  fn: async () => {
    const result = await parseConfig('/valid/path',);
    expect(result,).toHaveProperty('version', 2,);
  },
},);
```

**Why not `.rejects`/`.resolves`?
**

- The rejected value is already unwrapped,
   but `.rejects.toThrow()` passes it to chai's `.throw()` which expects a **function** to call,
   a semantic mismatch.
  The harness patches around this,
   but the indirection remains fragile.
- `.resolves.toBe(x)` is strictly equivalent to `const v = await p; expect(v).toBe(x)` with worse stack traces.
- Awaiting first gives direct access to the value for multiple assertions without re-awaiting the same promise.

The `.rejects` and `.resolves` APIs exist for compatibility
but should not be used in new test code.

### Duration and hang assertions

There is no dedicated `toTakeLongerThan` / `toResolveWithin` matcher
and no `expect.poll` / `vi.waitFor` equivalent;
both Vitest features are intentionally omitted
(see [expect matchers](#expect-matchers) and [Mocking and spies (vi object)](#mocking-and-spies-vi-object)).
Both patterns compose from existing primitives.

**Assert that something takes more than N ms** by measuring with `performance.now()`
and asserting the elapsed delta with `toBeGreaterThan`:

```ts
it({
  name: 'is slow',
  fn: async ({ expect, },) => {
    const start = performance.now();
    await someOperation();
    expect(performance.now() - start,).toBeGreaterThan(100,);
  },
},);
```

**Assert that something hangs**,
in two forms.

Loose form:
combine the `timeout` and `fails` options.
`runItAttempt` wraps `fn` in `withTimeout` from `@monochromatic-dev/async-time-core`,
which throws when the timer expires;
`fails: true` inverts pass/fail logic so the timeout-throw counts as PASS:

```ts
it({
  name: 'never resolves',
  timeout: 100,
  fails: 'expected to hang',
  fn: async () => {
    await new Promise(() => {},);
  },
},);
```

The loose form swallows **any** throw as PASS,
including throws unrelated to hanging.
If the fn throws synchronously for a different reason,
the test still passes
and the real bug is hidden.

Strict form:
call `withTimeout` directly inside the fn,
catch the rejection,
and assert on the error class and message.
This rejects unrelated throws as real failures
and only treats the labeled timeout error as success:

```ts
import { TimeoutError, withTimeout, } from '@monochromatic-dev/async-time-core';

it({
  name: 'hangs',
  fn: async ({ expect, },) => {
    let caught: unknown = undefined;
    try {
      await withTimeout({
        promise: possiblyHangingOp(),
        ms: 100,
        label: 'possiblyHangingOp',
      },);
    }
    catch (error) {
      caught = error;
    }
    expect(caught,).toBeInstanceOf(TimeoutError,);
    expect((caught as TimeoutError).label,).toBe('possiblyHangingOp',);
    expect((caught as TimeoutError).message,).toContain('Timed out after 100ms',);
  },
},);
```

Caveats common to both forms:

- The assertion is "did not finish within N ms",
   not "hangs forever";
  the halting problem prevents the framework from distinguishing the two.
  Pick a `timeout` that is comfortably longer than any legitimate completion path the code under test might take.
- A genuinely infinite synchronous loop (`while (true) {}`) blocks the event loop,
  so the `withTimeout` timer never fires and the test hangs the whole process.
  This pattern only catches **async** hangs:
  unresolved promises,
   awaits on never-settling I/O,
   deadlocked locks.
  For sync infinite loops,
   isolate the call in a worker or subprocess
  and apply the timeout there.

### Skipping tests

```ts
it({
  name: 'not ready yet',
  skip: 'waiting for upstream fix #123',
  fn: async () => {
    // never runs; logs "[SKIP] waiting for upstream fix #123"
  },
},);
```

### Repeating tests for flakiness detection

```ts
it({
  name: 'stable under repetition',
  repeats: 4,
  fn: async () => {
    // runs 5 times total (1 + 4 repeats), labeled [run 1/5] through [run 5/5]
    // stops on first failure
    expect(Math.random(),).toBeLessThan(1,);
  },
},);
```

### Expected failures with `fails`

```ts
it({
  name: 'known broken behavior',
  fails: 'parser bug #456',
  fn: async () => {
    // logs "[PASS] threw as expected (parser bug #456)"
    throw new Error('expected to break',);
  },
},);
```

### Nested suites

```ts
await describe({
  name: 'outer',
  children: [
    describe({
      name: 'inner',
      children: [
        it({ name: 'deep test', fn: async () => expect(true,).toBeTruthy(), },),
      ],
    },),
  ],
},);
```

### Concurrency control

The `concurrency` option controls how many children run at the same time.
Children are lazy descriptors and do not start until the parent dispatches them,
so the limit takes effect uniformly regardless of how the children were constructed.

**Sequential** (`concurrency: 1`):
runs children one at a time via `for...of`:

```ts
await describe({
  name: 'database migration -- migrations depend on previous state',
  concurrency: 1,
  children: [
    it({
      name: 'creates table',
      fn: async () => {
        await db.exec('CREATE TABLE users (id INTEGER PRIMARY KEY)',);
        expect(await db.tableExists('users',),).toBe(true,);
      },
    },),
    it({
      name: 'inserts row',
      fn: async () => {
        await db.exec('INSERT INTO users (id) VALUES (1)',);
        expect(await db.count('users',),).toBe(1,);
      },
    },),
  ],
},);
```

**Bounded** (`concurrency: 3`):
caps simultaneous children via `p-limit`:

```ts
await describe({
  name: 'rate-limited API calls',
  concurrency: 3,
  children: Array.from({ length: 10, }, (_, index,) =>
    it({
      name: `request ${index}`,
      fn: async () => {
        const res = await fetch(`/api/item/${index}`,);
        expect(res.status,).toBe(200,);
      },
    },),),
},);
```

**Unbounded** (`concurrency: Infinity`):
raw `Promise.allSettled`,
no `p-limit` overhead:

```ts
await describe({
  name: 'unbounded parallelism',
  concurrency: Infinity,
  children: tests,
},);
```

### Parameterized tests

Use `.map()` over test data to generate `it` calls.

```ts
const cases = [
  { input: 0, expected: 1, },
  { input: 1, expected: 1, },
  { input: 5, expected: 120, },
  { input: 10, expected: 3628800, },
];

await describe({
  name: '',
  children: cases.map(({ input, expected, },) =>
    it({
      name: `factorial(${input}) = ${expected}`,
      fn: async () => {
        expect(factorial(input,),).toBe(expected,);
      },
    },)
  ),
},);
```

### Todo tests

Use `skip: true` with a descriptive name to mark planned tests.

```ts
it({
  name: 'TODO: handle edge case with empty input',
  skip: true,
  fn: async () => {},
},);
```

### Custom predicates with `toSatisfy`

```ts
expect(42,).toSatisfy(n => typeof n === 'number' && n > 0);
expect('hello',).not.toSatisfy(s => typeof s === 'number');
```

### Deep equality in arrays with `toContainEqual`

```ts
const users = [{ id: 1, name: 'Alice', }, { id: 2, name: 'Bob', },];
expect(users,).toContainEqual({ id: 1, name: 'Alice', },);
```

### Fake timers

Sinon's fake timer API is available through the context's `sinon` sandbox.

```ts
it({
  name: 'debounce fires after delay',
  fn: async ({ sinon, expect, },) => {
    const clock = sinon.useFakeTimers();
    const callback = sinon.spy();

    debounce(callback, 100,)();
    expect(callback,).not.toHaveBeenCalled();

    clock.tick(100,);
    expect(callback,).toHaveBeenCalledTimes(1,);
  },
},);
```

### Assertion counting with scoped `expect`

Each `it` passes a `TestContext` with a scoped `expect` to `fn`.
Use `expect.assertions(n)` or `expect.hasAssertions()` to verify the right number of assertions ran;
prevents silently passing async tests.
Assertion counts are not verified for `fails`-marked tests,
whose expected-outcome branch settles the test without reaching the check.

```ts
it({
  name: 'catches all async branches',
  fn: async ({ expect, },) => {
    expect.assertions(2,);

    const result = await fetchData();
    expect(result.status,).toBe(200,);
    expect(result.body,).toBeDefined();
  },
},);

it({
  name: 'at least one assertion runs',
  fn: async ({ expect, },) => {
    expect.hasAssertions();

    if (featureEnabled)
      expect(getFeature(),).toBeTruthy();
  },
},);
```

The global `expect` (imported directly) works for tests that do not need assertion counting.
The scoped `expect` supports all the same matchers and asymmetric matchers.

### Type-level assertions

```ts
import { expectTypeOf, } from '@monochromatic-dev/test-harness-core';

expectTypeOf<string>().toEqualTypeOf<string>();
expectTypeOf<string>().not.toEqualTypeOf<number>();
expectTypeOf({ a: 1, b: 'hello', },).toHaveProperty('a',);
expectTypeOf<() => string>().returns.toBeString();
```

### Setup and teardown

There are no built-in lifecycle hooks.
Define plain functions and call them explicitly.
This keeps control flow visible;
no implicit lifecycle runs behind the scenes.

For **per-test** setup/teardown,
call functions at the start and end of each `fn`:

```ts
async function beforeEach() {
  await db.clear();
  await db.seed({ users: [{ id: 1, name: 'Alice', },], },);
}

async function afterEach() {
  await db.disconnect();
}

await describe({
  name: 'user service',
  children: [
    it({
      name: 'finds user by id',
      fn: async () => {
        await beforeEach();
        const user = await findUser(1,);
        expect(user,).toHaveProperty('name', 'Alice',);
        await afterEach();
      },
    },),
    it({
      name: 'returns undefined for missing user',
      fn: async () => {
        await beforeEach();
        const user = await findUser(999,);
        expect(user,).toBeUndefined();
        await afterEach();
      },
    },),
  ],
},);
```

For **suite-level** setup/teardown,
use top-level statements before and after `describe`:

```ts
const server = await startTestServer();

await describe({
  name: 'api',
  children: [
    it({
      name: 'returns 200',
      fn: async () => {
        const res = await fetch(server.url,);
        expect(res.status,).toBe(200,);
      },
    },),
  ],
},);

await server.close();
```

### Stubs and spies

The `sinon` sandbox from `TestContext` auto-restores after each body attempt.

In Node,
`ctx.sinon.stub(object, key)` and `ctx.sinon.spy(object, key)` isolate replacements of own,
configurable,
writable function-valued data properties.
This includes ordinary `console` methods and methods owned by a class prototype.
Concurrent tests keep separate fake identities,
behaviors,
and call histories without changing their test syntax or suite structure.
String and symbol keys are supported;
primitive numeric keys use their JavaScript string spelling.

The property value follows the context reading it:

- An active owner reads its own replacement.
- An unstubbed test,
  nested unstubbed test,
  suite,
  contextless callback,
  or completed attempt reads the original.
- Capturing a fake keeps that fake's identity when another context later invokes it.
- Promise and timer continuations retain Node's async context.
  Plain `EventEmitter` callbacks read the emitting context,
  not necessarily the registration context.

Returned fakes keep Sinon behavior methods such as `withArgs`,
`onCall`,
`callsFake`,
and promise responses.
Deferred `.get` and `.value` configuration stays private to the owner;
getters receive the actual property receiver.
Converting an owned data method into a setter with `.set` is rejected before mutation.
Existing accessor properties can use ordinary Sinon getter/setter stubbing.

The target temporarily has an accessor descriptor.
Assignment is rejected while it is leased.
The final owner restores the exact original descriptor.
External deletion or redefinition is preserved and reported during cleanup,
not silently overwritten.
Do not mix direct Sinon replacements with context-owned replacements on that property.

Other overloads and mutation families retain ordinary Sinon shared-target semantics,
with checks preventing them from overwriting an active contextual property:

- Detached fakes,
  whole-object operations,
  `createStubInstance`,
  mocks,
  `replace`,
  and existing accessor/nonconfigurable/inherited/proxy targets are not context-isolated.
- Fake timers remain shared host replacements,
  not per-test clocks.
- Browsers retain ordinary Sinon method replacement semantics.
  The neutral artifact is verified in Chromium,
  Firefox,
  and WebKit.
- Node source and built entry points share ownership within one global realm.
  Contextual behavior on other Node-compatible runtimes is not verified.

Completed attempts cannot invoke retained sandbox factories or deferred target-changing fake methods.
Call-sequence behavior objects returned by `onCall` and its aliases share their root fake's authority.
Injected factories are guarded before application setters receive them,
including when a later injection assignment fails.
Failed whole-object stubbing or spying rolls back only newly introduced replacements;
independent earlier fakes remain installed.
If rollback also fails,
both construction and cleanup errors are retained.

Restoring a replacement or mock controller retires that generation;
create a new fake or controller for new mutations.
Saved fake history and ordinary behavior configuration remain usable.
These guards do not cancel application work or sandbox arbitrary JavaScript:
await or stop background work before finishing a test.

For shared ordinary replacements and other process-wide mutations,
use test-local resources or serialize every affected reader and writer under a common ancestor.
Separate sequential sibling suites still overlap under a concurrent parent.
Supported Node method stubs can instead run concurrently:

```ts
await describe({
  name: 'service with HTTP stubs',
  children: [
    it({
      name: 'handles success',
      fn: async ({ sinon, },) => {
        sinon.stub(HttpClient.prototype, 'fetch',).resolves({ ok: true, },);
        // ...
      },
    },),
    it({
      name: 'handles failure',
      fn: async ({ sinon, },) => {
        sinon.stub(HttpClient.prototype, 'fetch',).rejects(
          new Error('network',),
        );
        // ...
      },
    },),
  ],
},);
```

Stubbing **local** objects (created within the test) is safe at any concurrency;
each test has its own object,
so stubs never overlap.

```ts
await describe({
  name: 'mocking',
  children: [
    it({
      name: 'stubs a method',
      fn: async ({ sinon, },) => {
        const obj = { greet: (_name: string,): string => 'hi', };
        const stub = sinon.stub(obj, 'greet',).returns('hello',);

        obj.greet('world',);

        expect(stub,).toHaveBeenCalled();
        expect(stub,).toHaveBeenCalledTimes(1,);
        expect(stub,).toHaveBeenCalledWith('world',);
        expect(stub,).toHaveReturnedWith('hello',);
      },
    },),
    it({
      name: 'spy without changing behavior',
      fn: async ({ sinon, },) => {
        const obj = { getValue: (): number => 42, };
        const spy = sinon.spy(obj, 'getValue',);

        obj.getValue();

        expect(spy,).toHaveBeenCalled();
        expect(spy,).toHaveReturnedWith(42,);
      },
    },),
  ],
},);
```

### Asymmetric matchers

Used inside `toHaveBeenCalledWith` to match arguments partially.

```ts
it({
  name: 'partial argument matching',
  fn: async ({ sinon, },) => {
    const spy = sinon.spy();
    spy('hello world', { id: 1, name: 'test', }, [1, 2, 3,],);

    expect(spy,).toHaveBeenCalledWith(
      expect.stringContaining('hello',),
      expect.objectContaining({ id: 1, },),
      expect.arrayContaining([1, 3,],),
    );
    expect(spy,).toHaveBeenCalledWith(
      expect.stringMatching(/^hello/,),
      expect.anything(),
      expect.any(Array,),
    );
  },
},);
```

## Vitest parity

Systematic comparison against the [Vitest API](https://vitest.dev/api/) surface.
Items are grouped by category with a status:
**supported** (direct equivalent),
**equivalent** (same functionality via different API),
or **omitted** (intentional gap with rationale).

### Test suite API

**Supported:
**

- `describe(name, fn)`:
   `describe({ name, children })`
- `describe.skip`:
   `describe({ skip: true })` or `describe({ skip: 'reason' })`
- `describe.concurrent`:
   default behavior;
   suites run children concurrently via `Promise.allSettled`
- `describe.sequential`:
   `describe({ concurrency: 1 })`
- `test` / `it`:
   `it({ name, fn })`
- `test.skip`:
   `it({ skip: true })` or `it({ skip: 'reason' })`
- `test.fails`:
   `it({ fails: true })` or `it({ fails: 'reason' })`
- `test.todo`:
   `it({ name: 'TODO: ...', skip: true, fn: async () => {} })`
- `describe.todo`:
   same pattern with `describe({ skip: true })`

**Equivalent:
**

- `test.skipIf(condition)`:
   `it({ skip: condition || false })`
- `test.runIf(condition)`:
   `it({ skip: !condition || false })`
- `describe.skipIf` / `describe.runIf`:
   same pattern with the `skip` option
- `test.each(cases)` / `test.for(cases)`:
   `cases.map(c => it({ name: ..., fn: ... }))` passed as `children`
- `describe.each` / `describe.for`:
   same `.map()` pattern with `describe`
- `test.concurrent`:
   default behavior;
   all `it` descriptors dispatch through the parent's concurrency limit
- Vitest `maxConcurrency` config;
   `describe({ concurrency: n })` per suite;
   see "Concurrency model comparison" below
- `describe.timeout`:
   `describe({ timeout: ms })`
- `test.timeout`:
   `it({ timeout: ms })`
- `test.repeats`:
   `it({ repeats: n })` (Vitest has `retry` which retries on failure;
  our `repeats` always re-runs regardless of outcome)

**Omitted:
**

- `test.only` / `describe.only`:
  everything is eager execution;
   there is no central runner to filter through.
  Pipe test output to `rg` to focus on a specific test name.
- `describe.shuffle`:
  randomizing test order is a workaround for shared-state bugs.
  Concurrent-by-default execution already surfaces those immediately;
  if tests pass concurrently,
   order is irrelevant.
- `test.extend` / fixtures:
  adds a fixtures system with automatic setup/teardown.
  Plain functions called explicitly in each test serve the same purpose without hiding control flow.
- `test.scoped` / `test.override`:
   fixture-related;
   same reasoning as `test.extend`
- `bench`:
   benchmarking is a separate concern;
   use dedicated benchmarking tools

### Lifecycle hooks

**Equivalent:
**

- `beforeEach` / `afterEach`:
   define plain functions;
   call at start/end of each `fn`.
  See the "Setup and teardown" usage section.
- `beforeAll` / `afterAll`:
   top-level statements before and after `describe`.
- `aroundEach` / `aroundAll`:
   compose before/after functions manually

**Omitted:
**

- `onTestFinished` / `onTestFailed`:
  use try/catch or `await using` within the test body for cleanup-on-failure patterns.
  No implicit hook system means no hidden execution order.

### expect matchers

**Supported** (direct 1:1 equivalents):

- Equality:
   `toBe`,
   `toEqual`,
   `toStrictEqual` (alias for `toEqual`)
- Truthiness:
   `toBeTruthy`,
   `toBeFalsy`,
   `toBeNull`,
   `toBeDefined`,
   `toBeUndefined`,
   `toBeNaN`
- Numeric:
   `toBeGreaterThan`,
   `toBeGreaterThanOrEqual`,
   `toBeLessThan`,
   `toBeLessThanOrEqual`,
   `toBeCloseTo`
- Type:
   `toBeInstanceOf`,
   `toBeTypeOf` (Chai type detection,
   not native `typeof`)
- String/pattern:
   `toMatch`
- Collections:
   `toContain`,
   `toContainEqual`,
   `toHaveLength`,
   `toHaveProperty`,
   `toMatchObject`
- Error:
   `toThrow` (bare,
   message string,
   regex,
   error class)
- Predicate:
   `toSatisfy`
- Negation:
   `not` modifier
- Promise:
   `resolves`,
   `rejects` modifiers (legacy;
   prefer awaiting first;
   see README)

**Omitted:
**

- `toBeNullable`:
  `expect(x).toSatisfy(v => v === null || v === undefined)` covers this.
  Not common enough to warrant a dedicated matcher.
- `toBeOneOf`:
  `expect([a, b, c]).toContain(actual)` or `toSatisfy` with `includes` achieves the same check.
- **Snapshot matchers** (`toMatchSnapshot`,
   `toMatchInlineSnapshot`,
   `toMatchFileSnapshot`,
  `toThrowErrorMatchingSnapshot`,
   `toThrowErrorMatchingInlineSnapshot`):
  snapshot tests encode serialization format as a correctness criterion,
  causing spurious failures on whitespace,
   key ordering,
   or formatter changes.
  They discourage writing targeted assertions
  and make diffs harder to review than explicit expected values.

### Spy and mock matchers

**Supported** (sinon-chai equivalents):

- `toHaveBeenCalled`
- `toHaveBeenCalledTimes`
- `toHaveBeenCalledWith`
- `toHaveBeenCalledExactlyOnceWith`
- `toHaveBeenLastCalledWith`
- `toHaveBeenNthCalledWith`
- `toHaveReturned`
- `toHaveReturnedTimes`
- `toHaveReturnedWith`
- `toHaveLastReturnedWith`
- `toHaveNthReturnedWith`

**Omitted:
**

- `toHaveBeenCalledBefore` / `toHaveBeenCalledAfter`:
  sinon tracks `callCount` and call ordering natively;
  compare `spy.calledBefore(otherSpy)` directly in a `toSatisfy` if needed.
- **`toHaveResolved*`** (`toHaveResolved`,
   `toHaveResolvedTimes`,
   `toHaveResolvedWith`,
  `toHaveLastResolvedWith`,
   `toHaveNthResolvedWith`):
  async spy result tracking requires Vitest's internal mock wrapper.
  Use `await` + standard matchers on the return value instead.

### Asymmetric matchers

**Supported:
**

- `expect.anything()`
- `expect.any(Constructor)`
- `expect.arrayContaining(arr)`
- `expect.objectContaining(obj)`
- `expect.stringContaining(str)`
- `expect.stringMatching(pattern)`

**Omitted:
**

- `expect.closeTo`:
  our asymmetric matchers are sinon matchers,
   so `closeTo` would only work inside `toHaveBeenCalledWith` but not inside `toEqual`;
  an inconsistency that would confuse users expecting Vitest behavior.
  Use `toBeCloseTo` directly for float comparisons.
- **`expect.not.*`** (negated asymmetric matchers):
  `expect.not.stringContaining(...)`,
   `expect.not.objectContaining(...)`,
   etc.
  Too niche to justify the added API surface.
- `expect.schemaMatching`:
  Standard Schema v1 validation is a separate concern;
   validate before asserting.
- **`expect.toBeOneOf`** (asymmetric):
  same rationale as the regular `toBeOneOf` matcher.

### Assertion control

**Supported:
**

- `expect.assertions(n)`:
   via scoped `expect` from `TestContext`
- `expect.hasAssertions()`:
   via scoped `expect` from `TestContext`

**Omitted:
**

- `expect.unreachable(message?)`:
  `throw new Error(message)` is equivalent and more explicit.
- `expect.soft`:
  soft assertions collect all failures instead of short-circuiting.
  Since suites already run children concurrently and report all failures
  via `AggregateError`,
   the benefit is narrow;
  it only matters within a single `it` with many assertions.
- `expect.poll`:
  retry-based assertions belong in application code (`waitFor` patterns),
  not in the assertion library.
  For duration and hang assertions specifically,
  see [Duration and hang assertions](#duration-and-hang-assertions).
- `expect.extend`:
  custom matchers add framework-specific API surface.
  Use `toSatisfy` with a predicate function instead.
- `expect.addSnapshotSerializer`:
   snapshot testing is omitted entirely
- `expect.addEqualityTesters`:
   chai's deep equality is sufficient;
  custom equality logic belongs in the comparison function,
   not the test framework

### Mocking and spies (vi object)

Sinon replaces Vitest's `vi` object.
The `TestContext.sinon` sandbox auto-restores after each test.

**Equivalent:
**

- `vi.fn(impl?)`:
   `sinon.stub()` or `sinon.spy(impl)`
- `vi.spyOn(obj, method)`:
   `sinon.spy(obj, 'method')` or `sinon.stub(obj, 'method')`
- `vi.useFakeTimers()`:
   `sinon.useFakeTimers()`
- `vi.advanceTimersByTime(ms)`:
   `clock.tick(ms)` (where `clock = sinon.useFakeTimers()`)
- `vi.clearAllMocks()`:
   `sinon.reset()`
- `vi.restoreAllMocks()`:
   `sinon.restore()` (automatic via `await using`)
- `vi.isFakeTimers()`:
   check `clock` reference existence
- `vi.setSystemTime(date)`:
   `sinon.useFakeTimers(date)` or `clock.setSystemTime(date)`
- `vi.getRealSystemTime()`:
   `Date.now()` before `useFakeTimers`,
   or `clock.now`
- `vi.runAllTimers()`:
   `clock.runAll()`
- `vi.runAllTimersAsync()`:
   `await clock.runAllAsync()`
- `vi.advanceTimersToNextTimer()`:
   `clock.next()`
- `vi.advanceTimersToNextTimerAsync()`:
   `await clock.nextAsync()`
- `vi.runOnlyPendingTimers()`:
   `clock.runToLast()`
- `vi.getTimerCount()`:
   `clock.countTimers()`
- `vi.clearAllTimers()`:
   `clock.reset()`
- `MockInstance.mockReturnValue(v)`:
   `stub.returns(v)`
- `MockInstance.mockReturnValueOnce(v)`:
   `stub.onFirstCall().returns(v)` (or `onSecondCall`,
   etc.)
- `MockInstance.mockImplementation(fn)`:
   `stub.callsFake(fn)`
- `MockInstance.mockResolvedValue(v)`:
   `stub.resolves(v)`
- `MockInstance.mockRejectedValue(v)`:
   `stub.rejects(v)`
- `MockInstance.mockClear()`:
   `spy.resetHistory()`
- `MockInstance.mockReset()`:
   `stub.reset()`
- `MockInstance.mockRestore()`:
   `stub.restore()` (automatic via sandbox)
- `MockInstance.mock.calls`:
   `spy.args`
- `MockInstance.mock.results`:
   `spy.returnValues` and `spy.exceptions`
- `MockInstance.mock.lastCall`:
   `spy.lastCall.args`
- `MockInstance.mock.contexts`:
   `spy.thisValues`
- `MockInstance.mock.instances`:
   not directly available;
   use `spy.thisValues` with `new`

**Omitted:
**

- **`vi.mock` / `vi.doMock` / `vi.unmock`** (module mocking):
  requires intercepting ESM imports via a build transform or custom loader,
  which contradicts the no-magic,
   no-custom-module-resolution design.
  Restructure code to accept dependencies as parameters instead.
- `vi.importActual` / `vi.importMock`:
   module mocking infrastructure
- `vi.hoisted`:
   module mocking infrastructure
- `vi.mocked`:
   TypeScript narrowing helper for `vi.fn`;
   sinon types are already correct
- `vi.mockObject`:
   deep object mocking;
   create stubs explicitly for the methods needed
- `vi.stubEnv` / `vi.unstubAllEnvs`:
   set `process.env` directly;
   restore in afterEach
- `vi.stubGlobal` / `vi.unstubAllGlobals`:
   assign to `globalThis` directly;
   restore in afterEach
- `vi.resetModules`:
   module mocking infrastructure
- `vi.dynamicImportSettled`:
   module mocking infrastructure
- `vi.waitFor` / `vi.waitUntil`:
   retry/polling utilities belong in application code,
  not the test framework
- `vi.setConfig` / `vi.resetConfig`:
   no per-file configuration to change
- `vi.defineHelper`:
   error stack trace rewriting;
   our plain `Error` cause chains already provide clear traceability

### Type testing

**Supported:
**

- `expectTypeOf`:
   re-exported from the [expect-type](https://www.npmjs.com/package/expect-type) package.
  All `expectTypeOf` matchers from Vitest are available since Vitest uses the same library.

**Omitted:
**

- `assertType`:
   requires Vitest's `--typecheck` mode.
  `expectTypeOf` covers the same use cases without a special runner mode.

### Chai assert API

Vitest re-exports the full Chai `assert` API (100+ methods).
This package does not re-export `assert`;
the Jest-style `expect` API is the single assertion interface.
Chai is a direct dependency,
so users who want `assert` can import it directly:

```ts
import { assert, } from 'chai';
```

## Concurrency model comparison

Both this harness and Vitest run concurrent tests as in-process promises within a single thread.
Neither spawns additional workers for test-level concurrency.
The differences are in scope,
defaults,
and error handling.

**Scope of the concurrency limit.
** Vitest uses a single global semaphore per worker (`maxConcurrency`,
default 5).
All concurrent suites in a file share that one limiter;
3 concurrent suites each with 5 tests still only run 5 tests at a time total.
This harness uses a **per-suite** limiter via `p-limit`,
and the effective limit is inherited by nested describes that don't set their own.
The root defaults to 16;
setting `concurrency: 1` once at the top sequences all descendants.

**Default mode.
** Vitest runs tests **sequentially** within a file unless `test.concurrent` or `describe.concurrent` is used.
This harness runs children **concurrently** by default;
sequential execution is the opt-in (`concurrency: 1`).

**Dispatch primitive.
** Vitest dispatches concurrent groups via `Promise.all`.
Individual tests catch their own errors internally,
so `Promise.all` effectively behaves like `Promise.allSettled` in practice.
This harness uses `Promise.allSettled` directly,
making the "run all,
collect all" intent explicit.

**File-level parallelism.
** Vitest distributes test **files** across OS-level workers
(processes via `forks` or threads via `threads`),
capped at `maxWorkers` (default:
CPU count).
This harness has no file-level parallelism;
everything runs in a single process.
The test runner (`pants --no-pantsd export-codegen //package/<path>:test.unit`) can parallelize files externally if needed.

**Concurrency control surface.
** Vitest has separate APIs:
`describe.concurrent` / `test.concurrent` (opt-in per suite/test),
`describe.sequential` / `test.sequential` (opt-out overrides),
and a global `maxConcurrency` config (default 5,
cannot be set per suite).
This harness has a single `concurrency` number per `describe`,
covering sequential (`1`),
bounded (`2`..`n`),
and unbounded (`Infinity`) in one option.

## Self-test

```bash
pants --no-pantsd export-codegen //package/test-harness/core:buildAndTest
```

The test files under `src/*.unit.test.ts` use the package's own primitives to validate itself.
`buildAndTest` builds the harness,
then runs the shared `test:unit` task,
which executes each
`*.unit.test.ts` file in its own `node` process (`pants --no-pantsd export-codegen //package/test-harness/core:test.unit` once
the dist is built).
Per-file process isolation keeps each suite's event loop independent;
a single shared process let one suite's timers starve another's,
making a wall-clock concurrency assertion flaky under load.

Browser acceptance builds a consumer of the neutral artifact and runs it in disposable Playwright contexts:

```bash
# Every *.browser.test.ts file of this package, in Chromium, Firefox, and WebKit,
# in a container limited to 2 GiB RAM and 2 CPUs.
pants --no-pantsd run //package/test-harness/core:test.browser
```

The Node and neutral artifacts share one declared build dependency graph.
The browser consumer bundles only after its neutral artifact has finished building.

## Property-based testing (internal)

The diagnostic package's `src/format-error.property.unit.test.ts` fuzzes its formatter with
[fast-check](https://www.npmjs.com/package/fast-check).
Run it with `pants --no-pantsd export-codegen //package/test-harness/core-diagnostic:buildAndTest`.
`fast-check` is a development dependency of that package,
not a runtime dependency of the harness.

Conventions for adding property tests here:

- No wrapper.
   Call `await assert(property(arbitrary, predicate), { numRuns })` directly inside an `it` `fn`.
   A thrown counterexample propagates out of `fn` and the harness records it as a normal FAIL,
   so no integration layer is needed;
   this matches the harness's no-magic design.
- Write predicates as named functions (the workspace callback style),
   single-argument where possible (bundle multiple generated values into one `record` arbitrary).
- Inside a predicate,
   use the imported global `expect`,
   never the scoped `expect.assertions(n)` from `TestContext`.
   A property runs its body `numRuns` times,
   so assertion counting would multiply and misfire.
- Bind `numRuns` to a named constant and set an explicit `timeout` on the `it`;
   a property runs its body many times,
   so the default single-assertion budget is too tight.
- Leave the seed random.
   On failure fast-check prints the `seed`,
   the shrunk `Counterexample`,
   and a `path`,
   which together reproduce the exact case;
   pin nothing.
- Assert invariants that can actually fail.
   A vacuous shape check (`Array.isArray(...)`) passes
  whether or not the property exercises anything;
   prefer falsifiable invariants (exact line counts,
  marker presence,
   fragment absence).
   The cycle-marker property was verified to fail and shrink to
  the minimal counterexample when the source marker was changed.

## Dependencies

- chai:
   assertion engine
- chai-as-promised:
   registered as a chai plugin for users who prefer chai's `.eventually` syntax
   over the built-in `rejects`/`resolves` API
- expect-type:
   compile-time type assertions,
   re-exported as `expectTypeOf`
- sinon:
   stubs,
   spies,
   sandboxes (exposed via `TestContext.sinon`)
- sinon-chai:
   chai plugin for sinon matchers
- @monochromatic-dev/logger-core:
   tagged logger
- @monochromatic-dev/async-time-core:
   `withTimeout` for test and suite deadlines
- @monochromatic-dev/numeric-format-core:
   `formatDuration` for reported durations
- p-limit:
   bounded concurrency for `describe`

`fast-check` belongs to `module-test-diagnostic`'s development dependencies.
The runner retains declarations for Chai,
Sinon,
and their plugins because its built artifacts inline the extracted workspace source
while preserving those third-party runtime imports as externals.
