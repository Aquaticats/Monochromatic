# Node.js 26.14.0 with `NODE_OPTIONS=--permission-audit` creates no V8 inspector, so `NODE_V8_COVERAGE` writes no file

Written 2026-12-06 by a Pi run of the toml-edit fuzz coverage gate,
from the installed Node and its pinned source at tag `v26.14.0`.
This record is unapproved and non-final.
Checked:
the permission-model code path in `src/env.cc`,
the coverage hook in `lib/internal/util.js`,
and both workarounds,
each run once on the Node named in section `Node.js 26.14.0 with NODE_OPTIONS=--permission-audit creates no V8 inspector, so NODE_V8_COVERAGE writes no file`.
Open:
no upstream filing.
The shared helper's grant is pinned by
`package/test-harness/core/src/node-v8-coverage-child-environment.unit.test.ts`,
which also runs a real Node child under audit mode and expects a coverage file.

## Symptom

A coverage run started from a Pi session writes no coverage file,
and the gate that reads the directory fails with its own missing-data error:

```text
coverage driver: seed=12648430 numRuns=600 ok=6930 rejected=1634 docs=606 corrupted=600 validCorpus=91 invalidCorpus=108
Error: No target coverage found under /…/toml-edit-cov-Jb8ONP; did the driver run with NODE_V8_COVERAGE set?
```

The driver did run:
the line in section `Symptom` is its summary.
The directory holds no `coverage-<pid>-<timestamp>-0.json` at all,
and the message points at the wrong party,
because `NODE_V8_COVERAGE` was set correctly.

Three sibling surfaces fail the same way,
which is what separates this from a defect in a coverage driver:

- `node --cpu-prof --cpu-prof-dir=<dir>` writes no `.cpuprofile`.
- `node --heap-prof --heap-prof-dir=<dir>` writes no `.heapprofile`.
- `new (require('node:inspector').Session)().connect()` throws `ERR_INSPECTOR_NOT_AVAILABLE` with `This Environment was initialized without a V8::Inspector`,
  and that throw happens even when the same command also passes `--inspect=127.0.0.1:0`.

`node --prof` does write its `isolate-*.log`,
because V8 writes that file itself and needs no inspector.

The trigger is the session's `NODE_OPTIONS`:
`printenv NODE_OPTIONS` printed `--permission-audit`.
Nothing in this repository sets it;
the Pi driver does.

## Root cause

The chain has four steps,
and each one is in the installed version's own source.

### Step 1: audit mode enables the permission model

`--permission-audit` is not a reporting flag over a disabled model:
it turns the model on in its audit mode.

```text
// lib/internal/process/pre_execution.js:507
  if (process.env.NODE_V8_COVERAGE &&
      !getOptionValue('--experimental-test-coverage')) {
    process.env.NODE_V8_COVERAGE =
      setupCoverageHooks(process.env.NODE_V8_COVERAGE);
```

The documentation says the same in prose,
and that audit mode is a mode of the model rather than a bypass of it:
[`doc/api/permissions.md`, "Audit Mode"](https://github.com/nodejs/node/blob/193c052e408b17c35a6c867858c16bcdfe89f5da/doc/api/permissions.md#L154-L168).
The link was opened in `agent-browser` on 2026-12-06,
and the quoted lines are on the page it rendered.

### Step 2: the model clears the environment's "create an inspector" flag

```text
// src/env.cc:1111
  if (options_->permission || options_->permission_audit) {
    permission()->EnablePermissions();
…
    // The process shouldn't be able to neither
    // spawn/worker nor use addons or enable inspector
    // unless explicitly allowed by the user
…
    if (!options_->allow_inspector) {
      flags_ = flags_ | EnvironmentFlags::kNoCreateInspector;
      permission()->Apply(this, args, permission::PermissionScope::kInspector);
    }
```

Source:
[`src/env.cc:1111-1131`](https://github.com/nodejs/node/blob/193c052e408b17c35a6c867858c16bcdfe89f5da/src/env.cc#L1111-L1131).
The `kNoCreateInspector` write sits on line 1129,
and `if (!options_->allow_inspector) {` on line 1128;
both lines were read back from the permalink's rendered code view,
where they carry the ids `LC1128` and `LC1129`.

Audit mode takes this branch too,
because the condition tests `options_->permission_audit`.

### Step 3: the environment is built without an inspector

```text
// src/api/environment.cc:538
  if (env->should_create_inspector()) {
    if (inspector_parent_handle) {
      env->InitializeInspector(std::move(
          static_cast<InspectorParentHandleImpl*>(inspector_parent_handle.get())
              ->impl));
    } else {
      env->InitializeInspector({});
    }
  }
```

Source:
[`src/api/environment.cc:538-546`](https://github.com/nodejs/node/blob/193c052e408b17c35a6c867858c16bcdfe89f5da/src/api/environment.cc#L538-L546),
whose quoted line carries the id `LC538` in the rendered page.
`should_create_inspector()` reports the flag bit that step 2 set,
so `InitializeInspector` is never called and the environment has no inspector agent.
`--allow-inspector` is the flag that keeps step 2 from setting the bit.

### Step 4: coverage is armed anyway, and the write goes nowhere

```text
// lib/internal/util.js:786
function setupCoverageHooks(dir) {
  const cwd = require('internal/process/execution').tryGetCwd();
  const { resolve } = require('path');
  const coverageDirectory = resolve(cwd, dir);
  const { sourceMapCacheToObject } =
    require('internal/source_map/source_map_cache');

  if (process.features.inspector) {
    internalBinding('profiler').setCoverageDirectory(coverageDirectory);
    internalBinding('profiler').setSourceMapCacheGetter(sourceMapCacheToObject);
  } else {
    process.emitWarning('The inspector is disabled, ' +
                        'coverage could not be collected',
                        'Warning');
    return '';
  }
  return coverageDirectory;
}
```

Source:
[`lib/internal/util.js:786-803`](https://github.com/nodejs/node/blob/193c052e408b17c35a6c867858c16bcdfe89f5da/lib/internal/util.js#L786-L803);
`internalBinding('profiler').setCoverageDirectory` sits on line 794
and the warning text on line 798,
both read back from the rendered page as `LC794` and `LC798`.

`process.features.inspector` is a compile-time feature report and stays `true`,
so the branch that would warn is not taken,
the coverage directory is registered on a profiler binding whose agent does not exist,
and nothing is written and nothing is said.
That silence is why the failure reads as a driver bug.

The same reading of `process.permission` is a trap of its own:
`process.permission.has('fs.read', '/etc/hostname')` returns `false` under `--permission-audit`,
while the read itself succeeds,
because audit mode only publishes the would-be denial on the diagnostics channel.
A first pass on this symptom blamed a sandbox denial that was not there.

## Verification

Version under test:
Node.js `26.14.0`,
the version in this repository's `toolchain.lock.json`,
installed at `~/.local/share/monochromatic-dev/toolchain/node/26.14.0/node-v26.14.0-linux-x64/bin/node`
(`node --version` printed `v26.14.0`);
the source quoted in section `Verification` is tag `v26.14.0`,
which `gh api repos/nodejs/node/git/ref/tags/v26.14.0` peels to commit `193c052e408b17c35a6c867858c16bcdfe89f5da`.
The system package `/usr/bin/node` (`v26.13.1`) behaves identically,
so this is not one build.

Note 2026-12-15T18:56:48-05:00:
`toolchain.lock.json` is now `chromapm.lock.json` (renamed on 2026-12-14 in `f6f0e0ef8b`),
which records Node.js 26.15.0 now.

Harness,
run from a folder outside this repository,
with `NODE_OPTIONS` removed for the clean arm:

```sh
# Fails: the audit flag alone leaves no inspector and writes nothing.
env -u NODE_OPTIONS NODE_V8_COVERAGE="$dir" node --permission-audit -e 'console.log("ran")'

# Works: no permission flag, so the inspector is created.
env -u NODE_OPTIONS NODE_V8_COVERAGE="$dir" node -e 'console.log("ran")'
```

### Patterns that work cleanly

- `env -u NODE_OPTIONS NODE_V8_COVERAGE="$dir" node -e 'console.log(1)'`
  writes `coverage-<pid>-<timestamp>-0.json` into `$dir`,
  and the directory is created when it does not exist.
- `env -u NODE_OPTIONS NODE_V8_COVERAGE="$dir" node --permission-audit --allow-inspector -e 'console.log(1)'`
  writes the same file,
  with one `[PERM0004] SecurityWarning: The flag --allow-inspector must be used with extreme caution` line on stderr.
- `node --prof -e '…'` writes `isolate-0x…-v8.log` when no permission flag is given.

### Patterns that fail

- `NODE_OPTIONS=--permission-audit` alone:
  no coverage file,
  no `.cpuprofile`,
  no `.heapprofile`,
  and `inspector.Session.connect()` throws `ERR_INSPECTOR_NOT_AVAILABLE`.
- The same with an explicit `--inspect=127.0.0.1:0` added:
  the inspector never starts,
  so the throw is unchanged.
- `process.features.inspector` reads `true` in both arms,
  so it cannot be used to tell the two states apart.

The repository's own gate,
run once per arm from the worktree,
with the toml-edit driver as the subject:

```sh
# Fails with the symptom: the coverage directory stays empty.
mise run //package/toml-edit/core.fuzz:fuzz:coverage

# Passes, and prints the per-file table.
env -u NODE_OPTIONS mise run //package/toml-edit/core.fuzz:fuzz:coverage
```

## Verified workarounds

### Unset `NODE_OPTIONS` for the command

```sh
env -u NODE_OPTIONS mise run //package/toml-edit/core.fuzz:fuzz:coverage
```

Tradeoff:
it drops every flag the session put in `NODE_OPTIONS`,
not just `--permission-audit`,
so a session that added anything else loses that too for this command.
It also removes the audit,
which is the flag's whole purpose.
It reaches only the processes this command starts,
which is what a one-off coverage run needs.
Verified:
the toml-edit coverage gate printed its table and exited 0 this way on 2026-12-06,
while the same command without it exited 1 with the symptom.

### Grant the inspector explicitly

```sh
NODE_OPTIONS='--permission-audit --allow-inspector' node --version
```

Tradeoff:
it keeps audit mode and restores the inspector,
and it prints one `[PERM0004]` security warning per Node process,
which lands on the stderr of every process in the run and can disturb a test that asserts on empty stderr.
The flag's own warning says it "could invalidate the permission model",
which is true of the inspector scope alone.
Verified:
`NODE_V8_COVERAGE` wrote its file and `inspector.Session.connect()` worked under this arm on 2026-12-06.

A session that needs the audit and not the inspector needs no workaround:
the audit itself works,
and only the inspector-reading tools fail.

## What does not work

- `node --experimental-v8-coverage`:
  `bad option: --experimental-v8-coverage`.
  Coverage is not behind a flag of that name,
  so no flag brings it back;
  only an inspector does.
- Reaching for `--inspect` as a second chance:
  the inspector agent is skipped while the environment is built,
  so no later flag creates it.
- Reading `process.permission.has()` as evidence of enforcement:
  under `--permission-audit` it reports the scopes that would be denied and denies nothing,
  which reads as an AppArmor-style refusal that is not happening.
- Blaming AppArmor,
  OpenSnitch,
  or the coverage driver:
  a plain write into the same directory from the same shell succeeds,
  and `node -e` writes when the flag is absent.
- `--test-coverage-*`:
  the test runner's own coverage shares the inspector,
  so it reports an empty table rather than an error,
  which looks like "no files were covered" and is the same cause.

## Upstream filing decision

Nothing is filed,
and the six-constraint check below records why.

1. Is it upstream's fault?
   Partly by design,
   partly undocumented.
   The inspector restriction is documented
   (`doc/api/permissions.md`,
   "Inspector protocol" under "Permission Model constraints"),
   and the silent coverage write is the undocumented part:
   `setupCoverageHooks` tests the compile-time feature flag,
   not the environment's inspector.
   This is wording and diagnosability,
   not a refusal to work.
2. Can upstream fix it?
   Yes,
   cheaply:
   the hook could test whether the environment has an inspector and warn as it already does for a build without one.
3. Are they supporting this use case?
   `--allow-inspector` exists,
   and the docs name combining it with audit mode,
   so running coverage and profiling tools under the model is a supported shape.
4. Would the repository welcome the contribution?
   Not examined.
   No `CONTRIBUTING.md` or template was read for this record,
   and no trust-list or AI-filing policy was searched.
   This constraint is unresolved,
   so the default applies and nothing is filed.
5. Will they likely fix it?
   Not examined beyond the documentation above.
6. Has a minimal fix been prototyped?
   No.
   The patch would sit in `setupCoverageHooks`,
   which this project does not own,
   and no prototype was written or verified.

The cost of the defect is one confusing message per coverage run in a session
that sets the flag,
and the workarounds in section `Upstream filing decision` clear it.

## Tasks that carry the mend (2026-12-18T02:51:56-05:00)

Checked on Node.js 26.15.1:
`task-run //package/toml-edit/core.fuzz:fuzz:coverage` with the session's
`NODE_OPTIONS=--permission-audit` printed the driver summary,
then failed with `No target coverage found under ...; did the driver run with
NODE_V8_COVERAGE set?` and exited 1.
After the mend,
the same command wrote its coverage files,
printed the per-file table,
and exited 0.

Every task that sets `NODE_V8_COVERAGE` now hands its child the environment from
`nodeV8CoverageChildEnvironment` in
`@monochromatic-dev/test-harness-core/ts/node-v8-coverage-child-environment.ts`.
The helper appends `--allow-inspector` to the child's own `NODE_OPTIONS` only
when `--permission` or `--permission-audit` is present and the grant is missing,
keeps the audit and every other session flag,
and leaves the parent environment unchanged.
Its tradeoff is one `[PERM0004]` security warning per Node process on that
child's stderr.
Granting the inspector was chosen over clearing `NODE_OPTIONS` because the
owner's standing words are "we should figure out how to work with it, not
disable it"
(`doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md`).

Tasks now carrying the mend:

- `package/toml-edit/core.fuzz` (`fuzz:coverage` in `mise.toml` and `task.ts`)
- `package/logger/core.fuzz` (`fuzz:coverage` in `mise.toml` and `task.ts`)
- `package/jsonc-edit/core-ts.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/css/core-edit.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/upstream-fork/conf.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/upstream-fork/deepmerge-ts.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/upstream-fork/make-asynchronous.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/upstream-fork/matcher.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/upstream-fork/p-limit.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/upstream-fork/p-map.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/upstream-fork/p-memoize.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/upstream-fork/pify.fuzz` (`fuzz:coverage` in `mise.toml`)
- `package/upstream-fork/quick-lru.fuzz` (`fuzz:coverage` in `mise.toml`)
