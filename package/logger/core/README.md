# module-logger

Zero-config multi-sink logger with tagged composition.
Works immediately with no setup call:
the first log or flush call builds the default logger and auto-discovers available backends for the current runtime,
and records emitted while async backend verification is still pending replay to those backends as soon as they verify.
Importing the package runs no discovery,
no timers,
and no I/O.

## Usage

```ts
import { tagged, } from '@monochromatic-dev/logger-core';

const l = tagged({ tag: 'http', },);
l.info('server started on port 3000',);
// console output: [info] [2026-03-11T...] [http] server started on port 3000
```

### Composing tags

Pass a parent logger via the `l` parameter to build hierarchical prefixes:

```ts
const l = tagged({ tag: 'http', },);
const rl = tagged({ tag: 'retry', l, },);
rl.warn('attempt 3 failed',);
// [warn] [...] [http] [retry] attempt 3 failed
```

Composed tags render root-first because each wrapper prepends before delegating to its parent logger.

Convention:
use `myFn.name` as the tag so prefixes stay in sync with refactors.

```ts
function handleRequest({ l, }: { l: Logger; },): void {
  const rl = tagged({ tag: handleRequest.name, l, },);
  rl.info('received',);
}
```

### Default logger (no tags)

Import the singleton directly when tags are not needed:

```ts
import { logger, } from '@monochromatic-dev/logger-core';

logger.error('unexpected shutdown',);
```

## Runtime support

The repository file `doc/write-completion.md` documents completion tracking,
file batching,
ownership,
and the regressions motivating those internal parts.

Node 24 or newer (the build calls `Error.isError`),
plus current browsers,
Deno,
Bun,
and QuickJS-ng 0.16.2 for the sinks whose `verify` finds a backend there.
QuickJS-ng provides only `console.log` and no global timers:
its default console sink sends all unsuppressed levels to stdout,
not to stderr.
Call `await logger.flush()` before an explicit `std.exit()` so batched records are emitted before process termination.
For stderr output,
supply a QuickJS-specific sink or keep a host-specific adapter.
### Global-scope-restricted runtimes

Cloudflare Workers (and any runtime that forbids timers,
I/O,
and random values in global scope) can import the root entry and `tagged` freely:
nothing is built at import,
so no sink probe and no timer runs in global scope.
The first log or flush call inside a handler builds the default logger and verifies its sinks there.
A Worker that wants a logger scoped to one request can still build its own with `createLogger`
over `sinks.createConsoleSink()`
and hand `flush()` to `ctx.waitUntil`.

The published package exposes the built artifact only.
The `/ts` source subpath used inside this workspace is stripped at publish time,
because Node refuses `.ts` files under `node_modules`.

The root entry is platform-neutral and is built twice.
The `node` export condition serves a build whose default logger includes the file sink,
with static `node:fs/promises` and `node:path` imports,
and which carries no browser storage code.
Every other resolution (`default`) serves a build whose default logger includes the IndexedDB sink
and which references no Node module.
Neither build contains a dynamic `import()`,
and a unit test reads every chunk of both builds to keep it that way.
The root types are identical on both conditions.
A Node consumer whose bundler resolves the `default` condition gets the neutral build and no file logging.

## Log levels

Six levels,
each mapping to a dedicated method:
`trace`,
`debug`,
`info`,
`warn`,
`error`,
`fatal`.

All methods accept a single `string` argument.
The caller owns serialization;
template literals cover the common case
and keep the logger free of stringify opinions.

```ts
l.info(`status ${code} for ${url}`,);
```

The console sink silences `debug` and `trace` by default in non-browser environments.
Set `MONOCHROMATIC_VERBOSE=true` or pass `--verbose` to enable them.
Set `MONOCHROMATIC_WARN=false` to drop `warn`-level records,
for machine-protocol consumers whose output streams must stay clean on success;
only the exact string `false` suppresses,
and any other value leaves them enabled.
In browsers,
verbose mode is enabled automatically because DevTools already provides its own log-level filtering.

## Sinks

The default logger writes to **all** available sinks simultaneously.
Availability is verified when the logger instance is created,
with default-instance creation deferred until its first log or flush call.
Every sink is verified concurrently,
each under its own time limit when host timers exist (`verifyTimeoutMs`,
default `DEFAULT_VERIFY_TIMEOUT_MS`,
5000 ms).
The limit bounds how long startup waits,
not whether a sink keeps its records:
a probe that has not answered when the limit elapses keeps running,
its sink stays unavailable until it answers,
and a positive answer still attaches the sink and replays what was held for it.
So one hung backend probe cannot starve the others,
and a backend that a busy host merely delayed loses nothing.
Records emitted while a sink is still being verified are held and replayed to that sink when it becomes available.
That startup buffer holds at most `STARTUP_BUFFER_CAP` records (10000,
exported);
past the cap the oldest buffered record is dropped,
and once every sink has answered one `warn` record naming the dropped count is written to every available sink.

- **console**:
   formats as `[level] [ISO timestamp] message`;
  maps levels to corresponding `console.*` methods,
  falls back to `console.log` for a missing level method,
  and writes `debug` to `process.stderr` when `process.stderr.write` is available
- **file**:
  Node.js only.
  `createFileSink({ directory })` selects an explicit destination;
  otherwise `MONOCHROMATIC_LOG_DIRECTORY` selects it for default loggers too.
  An empty or unset destination walks up from `process.cwd()` to the nearest ancestor `node_modules/`,
  then appends JSONL records to `<that project>/node_modules/.monochromatic/{YYYY-MM-DD}/{timestamp}.{uuid}.log.jsonl`
  via `node:fs/promises`.
  One file per process under a UTC day directory,
  created on the first record:
  verification probes writability with a `{timestamp}.{uuid}.probe.tmp` round-trip it always removes,
  so a process that writes no records leaves no files.
  Appends run in invocation order within each sink;
  a large record finishes every filesystem write before the next record starts.
  Each returned write completion includes that wait,
  so `logger.flush()` also covers queued records.
  `MONOCHROMATIC_LOG_FILE=off` disables the file sink entirely,
  even with an explicit destination.
  Verification also sweeps the destination down to a retention window of 14 days,
  512 MiB,
  and 50,000 files
  (`MONOCHROMATIC_LOG_MAX_AGE_DAYS`,
  `MONOCHROMATIC_LOG_MAX_BYTES`,
  and `MONOCHROMATIC_LOG_MAX_FILES` override;
  invalid or negative values fall back to the defaults),
  deleting only logger-owned names and at most one walk per five minutes per destination directory.
  Without an explicit or environment destination,
  a missing project or failed project-file probe falls back to persistent user state.
  One notice identifies the verified fallback directory and its reason.
  An explicit destination failure reports the error and disables that file sink without redirecting it.
  See the [file destination contract](doc/file-destinations.md) for layout,
  retention ownership,
  platform locations,
  and verification.
- **IndexedDB**:
   browser only;
   buffers records through the same shared policy and flush triggers as the
  sessionStorage sink and stores each newline-joined JSONL batch as one
  string value per transaction in the `monochromatic.log` database
  (`batch` store,
   auto-incremented keys,
   so concurrent tabs serialize without any key scheme);
   records are readable the moment their transaction settles,
   DevTools Application tab included,
   and survive tab close and browser restart;
   retention trims oldest-first past 2048 stored batches;
   `logger.flush()` settles every issued batch transaction
- **OPFS** (exported but not a default):
   browser only;
   buffers records and appends them to the Origin Private File System as newline-joined JSONL batches,
   one queued stream write per batch,
   under the same flush triggers as the sessionStorage sink;
   keeps a `FileSystemWritableFileStream` open for the session,
   and `logger.flush()` settles every issued batch write;
   staged stream content only becomes the file on a close a crash never performs,
   which is why the IndexedDB sink holds the default persistent-browser slot instead (see `DECISIONS.md`)
- **sessionStorage**:
   available wherever `globalThis.sessionStorage` exists (browsers,
   Node,
   Deno);
   buffers records and stores them as newline-joined JSONL batches under
  run-scoped keys (`monochromatic.log.{stamp}.{nonce}.{index}`),
  so two sink instances in one tab never overwrite each other's batches;
   one uniform write path on every runtime flushes a batch when it reaches 32 KiB,
   when a record's severity is `warn` or worse,
   after 250 ms of quiet where global timers exist,
  on `pagehide`/document-hidden where those events exist,
   and on `logger.flush()`;
   adopts entries left by earlier runs in the same tab,
   including legacy flat `monochromatic.log.{n}` keys from earlier releases,
   and evicts them oldest-first before its own entries;
   caps its combined footprint at half the runtime's default sessionStorage quota
  (a measured per-runtime heuristic:
   5 MiB on Node and the browser engines,
  10 MiB on Deno),
   evicting its oldest batches first and reclaiming further space reactively
  if the real store still overflows
- **localStorage**:
   available wherever `globalThis.localStorage` round-trips (browsers,
   Deno,
   Node launched with `--localstorage-file`;
   flagless Node skips the probe silently);
   buffers through the same shared policy and flush triggers as the sessionStorage sink,
   but stores each batch under a run-scoped key
  (`monochromatic.log.{stamp}.{nonce}.{index}`) because localStorage is shared across tabs and survives restarts;
   adopts entries left by earlier runs and evicts oldest-first,
   capping the combined footprint at half the runtime's default localStorage
  quota (5 MiB on Node and the browser engines,
   just under 10 MiB on Deno);
   the one web storage sink whose records remain inspectable after tab close
  or a full browser restart
- **stderr**:
   writes every unsuppressed record to `process.stderr` in the console sink's
   `[level] [ISO timestamp] message` shape,
   with the same verbose and `MONOCHROMATIC_WARN`
   rules and control-character neutralization;
   `createStderrSink()` lets a CLI that prints its result on stdout keep its
   reasoning off stdout without hand-rolling a `Logger`
- **noop**:
   discards all records;
   a stand-in that disables logging without removing log calls

Each sink is a factory.
The cross-platform ones,
`createConsoleSink()`,
`createSessionStorageSink()`,
`createLocalStorageSink()`,
`createStderrSink()`,
and `createNoopSink()`,
are exported under the `sinks` namespace of the root entry.
`createFileSink()` is exported from `@monochromatic-dev/logger-core/node`,
and `createIndexedDbSink()` and `createOpfsSink()` from `@monochromatic-dev/logger-core/browser`,
so importing a platform-only sink is the consumer's own assertion of the platform.
A sink instance keeps its own buffers,
streams,
and counters,
so independent loggers never share state.
The buffered sinks subscribe to `pagehide` and `visibilitychange` only while records are waiting,
and the next drain releases both hooks:
a lifecycle event can only save records that are still buffered,
so building a sink registers no listener and a drained buffer holds no reference to itself.

Async sinks are fire-and-forget:
the log call awaits no asynchronous backend work.
The buffered sinks still flush synchronously on the caller's stack
when a record is `warn` or worse or a batch reaches its byte cap,
so those records reach the backend before the log call returns.
Call `logger.flush()` before assertions or process shutdown to wait for startup verification,
pending sink writes,
and sink-owned flush hooks.
A sink is dropped only when its `verify` reports the backend unavailable (resolves `false` or rejects).
A rejecting `flush` hook is reported as one internal error and leaves the sink available,
and the next `flush()` retries it.
Individual `write` failures are the sink's own concern and do not disable the backend,
so one transient I/O hiccup never silently kills a sink for the rest of the run.

## Tool scratch parent

`@monochromatic-dev/logger-core/scratch-parent` exports `scratchParent({ name })`,
the directory one tool keeps its scratch files under.
Inside a project it is `<nearest ancestor node_modules>/.monochromatic/<name>`;
outside any project it is `<user cache>/monochromatic-dev/<name>`,
where the user cache is an absolute `XDG_CACHE_HOME`,
else `.cache` in the home directory.
The directory is created on demand and its absolute path is returned,
and no path ever lies under the system temporary directory.
It shares the ancestor lookup with the file sink
(`src/sink/file-project.ts`),
and lives in this package rather than in the test harness because the tools
that call it ship,
and shipped code cannot depend on the test harness.
Like the file sink it is Node-only,
not re-exported from the platform-neutral root entry.

## Console output safety

Log text can carry attacker-influenced content,
and a terminal treats control characters as commands (clear screen,
set title,
move the cursor,
write the clipboard).
The console sink renders every C0 control except newline and tab,
`DEL`,
and every C1 control as a `\uXXXX` escape before the text reaches `console.*` or `process.stderr`,
so the attempted sequence stays visible but inert.
Newlines and tabs pass through because multi-line messages are core.
The JSONL sinks need no such step:
`JSON.stringify` already escapes control characters.

## Log record format

Every sink receives a `LogRecord`:

```ts
type LogRecord = {
  level: Level; // 'trace' | 'debug' | 'info' | 'warn' | 'error' | 'fatal'
  message: string;
  timestamp: number; // Date.now()
};
```

File,
IndexedDB,
OPFS,
sessionStorage,
and localStorage sinks write records as one JSON object per line (JSONL).

## Error handling

- The default logger is built by the first log or flush call,
   never at import;
   there is no readiness promise to await,
   because `flush()` awaits verification and startup replay internally
- `logger.flush()` awaits startup verification,
   pending sink writes,
   and sink-owned flush hooks,
   all under one deadline when the host provides `setTimeout` and `clearTimeout` (`flushDeadlineMs`,
   default `DEFAULT_FLUSH_DEADLINE_MS`,
   5000 ms).
   When the deadline elapses the logger reports one console breadcrumb,
   drops the in-flight writes from its view (sinks expose no cancellation,
   so the work continues in the background),
   and resolves,
   so a wedged backend cannot hang a shutdown in hosts with timers.
   Without both timer primitives,
   the logger awaits operations directly;
   a custom sink that never settles can prevent verification or flush from finishing
- Throws at log time once initialization has completed with no available backend.
   The console sink verifies wherever `queueMicrotask` and usable `console.log` or all required level methods exist,
   so this is reachable only through `createLogger` with sinks that all fail verification
- A sink is dropped when its `verify` reports unavailable,
   rejects,
   or throws;
   a rejecting `flush` hook is reported and leaves the sink available;
   remaining sinks continue
- A verify that runs past `verifyTimeoutMs` in hosts with timers drops nothing:
   startup stops waiting for that probe,
   records stay held for it,
   and its answer decides the sink whenever it arrives.
   The note naming that wait says so,
   names the sink,
   and names the `verifyTimeoutMs` option that changes it;
   it is a condition note,
   never an internal error,
   because a slow probe is not a logger failure
- Individual `write` failures are handled per sink and do not disable the backend
- Records logged while any sink still has no verdict are held under `STARTUP_BUFFER_CAP`;
   on overflow the oldest is dropped and the count is reported as one `warn` record once every sink has a verdict,
   never silently

## Callback failure observation

Use `observeLoggerCallbacks(l)` when a caller-supplied logger must not replace an operation's outcome
with a telemetry exception.
Wrap it before adding operation tags:

```ts
// consumer.ts: caller supplies l: Logger.
import { observeLoggerCallbacks, tagged, } from '@monochromatic-dev/logger-core';

const observed = observeLoggerCallbacks(l);
const step = tagged({ tag: 'persist-result', l: observed.logger, });
step.info('output retained');
const abnormalCallbacks = observed.snapshot();
```

The facade performs each requested callback lookup and invocation lazily,
using the original receiver and message.
A failed callback does not prevent later requested messages.
It catches synchronous method/getter exceptions and rejection from an explicitly awaited `flush()`.
It never inspects or retains a thrown value,
adds a sink,
retries a message,
starts a timer or requests a flush on its own.

`snapshot()` returns a new frozen array of observed callback names,
deduplicated in this fixed order:
`debug`,
`error`,
`fatal`,
`flush`,
`info`,
`trace`,
`warn`.
Previously returned snapshots do not change.
The facade and observation object are also frozen.
Take the terminal snapshot after the operation's last requested log or flush callback.

These names report callback failures,
not whether a sink delivered or stored a message.
The operation still owns cancellation and its primary result or error.
The facade cannot contain blocking callbacks,
process exit or filesystem mutation.
Void level callbacks must remain synchronous;
unobserved rejected promises returned by those methods are outside the contract.

## Custom loggers

The default `logger` is `createLogger` applied to the default sink set,
and it stays zero-config.
`createLogger` is also exported for building a logger over an explicit sink list,
for example to write to a fixed subset of backends or to inject a fake in tests.

```ts
import { createLogger, sinks, } from '@monochromatic-dev/logger-core';

const { logger, initPromise, } = createLogger({ sinks: [sinks.createNoopSink()], },);
logger.info('goes nowhere');
await initPromise; // optional; flush() awaits it internally
```

Raise the flush deadline for a slow but working backend,
such as a network filesystem:

```ts
import { createLogger, } from '@monochromatic-dev/logger-core';
import { createFileSink, } from '@monochromatic-dev/logger-core/node';

const { logger, } = createLogger({
  sinks: [createFileSink(),],
  flushDeadlineMs: 30_000,
  verifyTimeoutMs: 30_000,
},);
```

A custom sink is any object satisfying the `Sink` interface,
a single self-describing adapter carrying `verify`,
`write`,
and an optional `flush`:

```ts
import type { LogRecord, Sink, } from '@monochromatic-dev/logger-core';

function createArraySink(): { records: LogRecord[]; sink: Sink; } {
  const records: LogRecord[] = [];
  const sink: Sink = {
    verify: () => Promise.resolve(true),
    write: (record) => {
      records.push(record);
      return Promise.resolve();
    },
  };
  return { records, sink, };
}
```

`verify`,
`write`,
and `flush` are all async (returning `Promise`) so the logger awaits them uniformly.

## Design decisions

See the repository file `DECISIONS.md` for rationale on:

- No sub-logger hierarchy;
   per-component filtering is a log viewer problem
- String-only messages;
   callers own serialization;
   no auto-stringify
- Sinks are self-describing factories;
   the logger owns availability
- Write failures and flush-hook rejections do not disable a sink;
   only verify failure does
- localStorage and IndexedDB sink designs and measurements
- Console output neutralizes control characters
- `flush()` has a deadline
- Sinks verify concurrently under a time limit
- The startup buffer is bounded and overflow is reported
- Platform-specific sinks live behind `./node` and `./browser`
- Zero-config at import,
   no configure step (the logtape migration observations)

## Browser tests

After `mise run //package/logger/core:build`,
the storage-sink browser tests run in the Playwright container:

```sh
mise run //package/logger/core:build
mise run test:browser -- \
  package/logger/core/src/sink/indexed-db.browser.test.ts \
  package/logger/core/src/sink/local-storage.browser.test.ts \
  package/logger/core/src/sink/opfs.browser.test.ts \
  package/logger/core/src/sink/session-storage.browser.test.ts
```

The root `mise run test:browser` runs every active package's browser tests.

## Source files

- `src/index.ts`:
   the package root entry exports
- `src/types.ts`:
   `Logger`,
   `LogRecord`,
   `Sink`,
   `SinkFlush`,
   `Verify`,
   `Level` type definitions
- `src/create-logger.ts`:
   `createLogger({ sinks })` orchestration (verify,
   startup replay,
   flush)
- `src/pending-writes.ts`:
   pending sink-write completion tracking,
   snapshot drainage,
   and rejection observation
- `src/error-format.ts`:
   logger internal breadcrumb formatting to the host console
- `src/with-host-timeout.ts`:
   host-timer deadline waits for sink operations
- `src/sink-probe-watch.ts`:
   concurrent sink verification and late-verdict handling
- `src/sink-verification-reports.ts`:
   plain-words verification diagnostics naming the sink and its records
- `src/logger.ts`:
   default singleton built by applying `createLogger` to the default sinks
- `src/node.ts`:
   the `./node` subpath entry,
   `createFileSink()`
- `src/browser.ts`:
   the `./browser` subpath entry,
   `createIndexedDbSink()` and `createOpfsSink()`
- `src/default-sinks.node.ts` and `src/default-sinks.neutral.ts`:
   the two default sink lists,
   selected at build time through the `#default-sinks` entry of `package.json` `imports`
- `src/artifact-platform-split.unit.test.ts`:
   guard that reads every chunk of both builds and rejects dynamic imports and cross-platform leaks
- `src/tagged.ts`:
   `tagged()` wrapper for composable prefixes
- `src/observe-callbacks.ts`:
   callback exception containment with detached,
   names-only observation snapshots
- `src/observe-callbacks.unit.test.ts`:
   built-artifact forwarding,
   lazy lookup,
   foreign throw and flush rejection controls
- `src/sink/index.ts`:
   cross-platform sink factory namespace
- `src/sink/stderr.ts`:
   `createStderrSink()`,
   formatted stderr output for CLIs that keep stdout clean
- `src/sink/console.ts`:
   `createConsoleSink()`,
   verbose-mode gating and microtask batching
- `src/sink/console-control-chars.ts`:
   control-character neutralization for console-bound text
- `src/sink/file.ts`:
   `createFileSink()`,
   Node.
  js file sink (JSONL via `appendFile`)
- `src/sink/file-append.ts`:
   serial batch append queue for one file sink
- `src/sink/file-destination.ts`:
   project-first destination resolution and explicit destination fallback
- `src/sink/file-open.ts`:
   destination probe and on-demand log file creation
- `src/sink/file-project.ts`:
   nearest ancestor `node_modules` lookup
- `src/scratch-parent.ts`:
   `scratchParent({ name })`,
   one tool's scratch parent under the project `node_modules/.monochromatic`
   or the user cache directory
- `src/scratch-parent.unit.test.ts`:
   project placement,
   a linked `node_modules`,
   and user cache placement for every `XDG_CACHE_HOME` form
- `src/sink/file-state.ts`:
   per-user fallback log path resolution
- `src/sink/file-retention-clean.ts`:
   retention candidate collection,
   measurement,
   selection,
   and deletion
- `src/sink/file-retention-name.ts`:
   logger-owned day and log file name classification
- `src/sink/file-retention-policy.ts`:
   retention bounds and environment overrides
- `src/sink/file-retention-sweep.ts`:
   throttled age-window sweep over one destination
- `src/sink/buffered-sink.ts`:
   shared buffered-sink helper (record serialization and admission,
   shared completed write,
   pending-write set lifecycle,
   flush) used by the IndexedDB,
   OPFS,
   sessionStorage,
   and localStorage sinks
- `src/sink/indexed-db.ts`:
   `createIndexedDbSink()`,
   default persistent-browser sink (one transaction per batch,
   retention trim)
- `src/sink/indexed-db-util.ts`:
   promise bridges for the event-based IndexedDB API
- `src/sink/opfs.ts`:
   `createOpfsSink()`,
   opt-in browser OPFS sink with persistent writable stream (batched writes)
- `src/sink/record-buffer.ts`:
   buffering stage shared by the OPFS,
   IndexedDB,
   sessionStorage,
   and localStorage sinks
   (byte cap,
   severity flush,
   quiet-period deadline,
   page lifecycle)
- `src/sink/session-storage.ts`:
   `createSessionStorageSink()`,
   cross-runtime web storage sink (buffering,
   flush triggers)
- `src/sink/session-storage-store.ts`:
   persistence engine behind it (run identity,
   prior-run adoption,
   footprint accounting,
   quota eviction through the shared eviction walk)
- `src/sink/local-storage.ts`:
   `createLocalStorageSink()`,
   cross-runtime persistent web storage sink (same buffering,
   run-scoped keys)
- `src/sink/local-storage-store.ts`:
   persistence engine behind it (run identity,
   prior-run adoption,
   cross-run oldest-first eviction through the shared eviction walk)
- `src/sink/local-storage-key.ts`:
   shared web storage run-scoped key building,
   strict parsing,
   and eviction ordering
- `src/sink/local-storage-quota.ts` and `src/sink/session-storage-quota.ts`:
   fill-probed per-runtime quota tables
- `src/sink/web-storage-probe-key.ts`:
   unique per-probe web storage key building
- `src/sink/web-storage-runtime.ts` and `src/sink/web-storage-quota-error.ts`:
   host-runtime detection and quota-overflow recognition shared by both web storage engines
- `src/sink/web-storage-eviction.ts`:
   oldest-first eviction walk shared by both web storage engines,
   parameterised by the storage object and each engine's own-key builder
- `src/sink/noop.ts`:
   `createNoopSink()`,
   discards all records
