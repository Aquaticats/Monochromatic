import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { createServer, type Socket, } from 'node:net';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type {
  CommitShape,
  CommitShapeTrace,
  ShapeChange,
} from './commit-shape-trace-fixture.ts';
import {
  editText,
  joinLines,
  MAX_TEXT_BYTES,
  splitLines,
  synthesizeBinary,
  synthesizeText,
} from './content-fixture.ts';
import { createLedger, } from './ledger-fixture.ts';
import { runInStagingOrder, } from './staging-one-at-a-time-fixture.ts';
import {
  formatResult,
  runPassed,
  summarize,
} from './report-fixture.ts';
import type {
  ScenarioContext,
  ScenarioResult,
} from './scenario-model-fixture.ts';
import type {
  ScenarioRepository,
} from './repository-fixture.ts';
import type { ScenarioService, } from './service-model-fixture.ts';
import { createSeededRandom, } from './seeded-random-fixture.ts';
import {
  type TraceOperation,
  planTraceOperations,
  selectTraceWindow,
  tracePath,
} from './trace-replay-fixture.ts';
import {
  blockerOf,
  createdPaths,
  removedPaths,
  runTraceOperations,
} from './trace-execution-fixture.ts';

//region Fixtures

/**
 Builds a change shape.

 @param fields - differing fields

 @returns change shape

 @example
 ```ts
 change({ kind: 'add', path: 0 });
 ```
 */
function change(fields: Pick<ShapeChange, 'kind' | 'path'> & Readonly<{ from?: number; mode?: ShapeChange['mode']; size?: number; binary?: boolean; }>,): ShapeChange {
  return { mode: 'file', size: 100, binary: false, added: 2, deleted: 1, ...fields, };
}

/**
 Window exercising add, modify, rename, delete, binary, and overlap.
 */
const WINDOW: readonly CommitShape[] = [
  { changes: [change({ kind: 'add', path: 0, },), change({ kind: 'modify', path: 1, binary: true, size: 64, },),], },
  { changes: [change({ kind: 'modify', path: 0, },), change({ kind: 'rename', path: 3, from: 2, },),], },
  { changes: [change({ kind: 'delete', path: 1, },),], },
];

/**
 Trace with ineligible commits around the window.
 */
const TRACE: CommitShapeTrace = {
  schemaVersion: 1,
  source: 'fixture',
  commitCount: 5,
  pathCount: 5,
  commits: [
    { changes: [], },
    ...WINDOW,
    { changes: [change({ kind: 'add', path: 4, mode: 'gitlink', },),], },
  ],
};

/**
 Result fixture for report tests.
 */
const RESULT: ScenarioResult = {
  name: 'concurrent-disjoint-paths',
  group: 'concurrency',
  gitVersion: '2.55.0',
  status: 'fail',
  violations: [{ invariant: 'all-commits-succeed', subject: 'scenario', detail: 'w1 exited 2', },],
  durationMs: 12,
  attempts: [{ label: 'w0', exitCode: 0, killed: false, }, { label: 'w1', exitCode: -1, killed: true, },],
};

//endregion Fixtures

//region Fake Git fixture

/**
 Stand-in Git for trace-execution controls.
 It models native Git's exclusive `index.lock` and records every start and end of an add and a commit.
 The lock refusal lines are copied from the installed Git 2.56.1 binary's `lockfile.c` message,
 as the issue 7161 report captured its second line.

 @returns the fake script source

 @example
 ```ts
 fakeGitSource();
 ```
 */
function fakeGitSource(): string {
  return `#!/usr/bin/env node
'use strict';
(async function main() {
const { appendFileSync, mkdirSync, readdirSync, rmSync, writeFileSync } = require('node:fs');
const { connect } = require('node:net');
const { join } = require('node:path');
const args = process.argv.slice(2);
const log = process.env.FAKE_GIT_LOG;
const state = process.env.FAKE_GIT_STATE;
const note = (event) => { appendFileSync(log, event + '\\n'); };
mkdirSync(state, { recursive: true });
const pause = (ms) => new Promise((resolve) => { setTimeout(resolve, ms); });
const waitFor = async (condition, timeoutMs) => {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (condition()) return true;
    await pause(5);
  }
  return condition();
};
if (args[0] === 'rev-parse') {
  process.stdout.write('f'.repeat(40) + '\\n');
  process.exit(0);
}
if (args[0] === 'add') {
  const target = args[args.length - 1];
  writeFileSync(join(state, 'add-' + process.pid), target);
  note('add-start:' + target);
  const adds = Number(process.env.FAKE_GIT_ADD_BARRIER || '1');
  if (adds > 1) {
    await waitFor(
      () => readdirSync(state).filter((name) => name.startsWith('add-')).length >= adds,
      Number(process.env.FAKE_GIT_BARRIER_MS || '500'),
    );
  }
  if (process.env.FAKE_GIT_FAIL_ADD === target) {
    note('add-fail:' + target);
    process.stderr.write("fatal: Unable to create '/repo/.git/index.lock': File exists.\\n");
    process.exit(128);
  }
  const lock = join(state, 'index.lock');
  try {
    writeFileSync(lock, String(process.pid), { flag: 'wx' });
  } catch {
    note('add-locked:' + target);
    process.stderr.write(
      "fatal: Unable to create '/repo/.git/index.lock': File exists.\\n"
      + 'Lock may be held by process ' + String(process.pid)
      + '; if no git process is running, the lock file may be stale (PIDs can be reused)\\n',
    );
    process.exit(128);
  }
  for (let tick = 0; tick < 10; tick += 1) await pause(10);
  rmSync(lock, { force: true });
  note('add-end:' + target);
  process.exit(0);
}
if (args[0] === 'commit') {
  const token = process.env.E2E_TOKEN || 'unknown';
  note('commit-start:' + token);
  const socketPath = process.env.FAKE_GIT_SOCKET;
  const socket = socketPath ? connect(socketPath) : undefined;
  socket && socket.on('error', () => {});
  writeFileSync(join(state, 'commit-' + process.pid), token);
  const commits = Number(process.env.FAKE_GIT_COMMIT_BARRIER || '1');
  if (commits > 1) {
    await waitFor(
      () => readdirSync(state).filter((name) => name.startsWith('commit-')).length >= commits,
      Number(process.env.FAKE_GIT_BARRIER_MS || '500'),
    );
  }
  note('commit-end:' + token);
  socket && socket.destroy();
  process.exit(0);
}
process.stderr.write('fake git: unknown ' + args.join(' ') + '\\n');
process.exit(1);
})().catch((error) => { process.stderr.write(String(error) + '\\n'); process.exit(1); });
`;
}

/**
 Repository whose Git invocations are the fake script, with the state of one control.
 */
type FakeGitFixture = Readonly<{
  repository: ScenarioRepository;
  log: string;
  [Symbol.asyncDispose]: () => Promise<void>;
}>;

/**
 Creates a disposable repository layout whose Git is the fake script and whose commit socket keeps
 waitForConnection's descriptor check satisfied.

 @param root - disposable root

 @param env - extra fake-Git environment

 @returns the repository and the log path

 @example
 ```ts
 const fixture = await fakeGitFixture({ root: root.path });
 ```
 */
async function fakeGitFixture({
  root,
  env = {},
}: Readonly<{
  root: string;
  env?: Readonly<Record<string, string>>;
}>,): Promise<FakeGitFixture> {
  /**
   Directory holding the fake `git`.
   */
  const bin = join(root, 'b',);
  /**
   Worktree of the fake repository.
   */
  const worktree = join(root, 'r',);
  /**
   State folder of the fake Git.
   */
  const state = join(root, 's',);
  /**
   Event log of the fake Git.
   */
  const log = join(root, 'e.log',);
  /**
   Socket path the fake commit connects to.
   */
  const socketPath = join(root, 'c.sock',);
  await Promise.all([
    mkdir(bin, { recursive: true, },),
    mkdir(worktree, { recursive: true, },),
    mkdir(state, { recursive: true, },),
    writeFile(log, '',),
  ],);
  // After its folder: written beside the `mkdir`, this file sometimes came first and failed.
  await writeFile(join(bin, 'package.json',), '{"type":"commonjs"}\n',);
  const program = join(bin, 'git',);
  await writeFile(program, fakeGitSource(),);
  await chmod(program, 0o755,);
  /**
   Open client sockets accepted by the fixture's server.
   */
  const sockets: Socket[] = [];
  const server = createServer(function accept(socket,) {
    sockets.push(socket,);
  },);
  await new Promise<void>(function listening(resolve,) {
    server.listen(socketPath, resolve,);
  },);
  /**
   Environment shared by fake Git runs.
   */
  const baseEnv: NodeJS.ProcessEnv = {
    HOME: join(root, 'h',),
    PATH: `${bin}:/usr/bin:/bin`,
    FAKE_GIT_LOG: log,
    FAKE_GIT_STATE: state,
    FAKE_GIT_SOCKET: socketPath,
    ...env,
  };
  /**
   Unused service stub, because trace execution starts only fixture processes.
   */
  const service: ScenarioService = {
    runtime: root,
    bind: async function bind(): Promise<void> {},
    pid() {
      return 0;
    },
    hasExited() {
      return true;
    },
    log() {
      return '';
    },
    stall() {},
    resume() {},
    kill: async function kill(): Promise<void> {},
    restart: async function restart(): Promise<void> {},
    restartAfterExit: async function restartAfterExit(): Promise<void> {},
    ensureRunning: async function ensureRunning(): Promise<void> {},
  };
  const repository: ScenarioRepository = {
    root,
    worktree,
    commonDir: join(worktree, '.git',),
    gitDir: join(worktree, '.git',),
    remote: join(root, 'remote.git',),
    branch: 'main',
    realGit: program,
    markerDir: join(root, 'm',),
    logDir: join(root, 'l',),
    editorProgram: '',
    scriptedEditorProgram: '',
    service,
    wrapperEnv: baseEnv,
    realEnv: baseEnv,
    options: {
      worktree: 'main',
      hooks: 'none',
      hookEvents: [],
      signing: false,
      seedFiles: [],
    },
  };
  return {
    repository,
    log,
    async [Symbol.asyncDispose](): Promise<void> {
      sockets.forEach(function destroy(socket,) {
        socket.destroy();
      },);
      await new Promise<void>(function closing(resolve,) {
        server.close(function closed() {
          resolve();
        },);
      },);
    },
  };
}

/**
 Builds a scenario context around a repository for trace-execution controls.

 @param repository - fake repository

 @param random - seeded source

 @returns scenario context
 */
function contextOf(repository: ScenarioRepository, random: ReturnType<typeof createSeededRandom>,): ScenarioContext {
  return {
    repository,
    ledger: createLedger(),
    random,
    trace: {
      schemaVersion: 1,
      source: 'fixture',
      commitCount: 0,
      pathCount: 0,
      commits: [],
    },
    gitVersion: '2.56.1',
  };
}

/**
 Builds a trace operation that writes one text file and optionally stages it.

 @param label - operation label

 @param path - repository path

 @param adds - paths the operation stages before its commit

 @returns operation
 */
function operationOf(label: string, path: string, adds: readonly string[],): TraceOperation {
  return {
    label,
    changes: [{
      path,
      shape: {
        kind: 'add',
        path: 0,
        mode: 'file',
        size: 40,
        binary: false,
        added: 2,
        deleted: 0,
      },
    },],
    adds,
    selected: [path,],
  };
}

/**
 Reads event log lines written by the fake Git.

 @param log - event log path

 @returns event lines
 */
async function eventsOf(log: string,): Promise<readonly string[]> {
  return (await readFile(log, 'utf8',))
    .trim()
    .split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },);
}

//endregion Fake Git fixture

await describe({
  name: '',
  children: [
    describe({
      name: selectTraceWindow.name,
      children: [
        it({
          name: 'skips empty, oversized, and gitlink commits',
          fn: async () => {
            expect(selectTraceWindow({ trace: TRACE, random: createSeededRandom(1,), length: 3, maxChanges: 2, },),).toEqual(WINDOW,);
            expect(selectTraceWindow({ trace: TRACE, random: createSeededRandom(1,), length: 3, maxChanges: 1, },),)
              .toEqual([WINDOW[2],],);
          },
        },),
      ],
    },),
    describe({
      name: runInStagingOrder.name,
      children: [
        it({
          name: 'releases the next staging turn when a staging command throws',
          fn: async () => {
            const queue = { tail: Promise.resolve(), };
            const order: string[] = [];
            const failed = runInStagingOrder({
              queue,
              command: async function first(): Promise<void> {
                order.push('first',);
                throw new Error('planted staging failure',);
              },
            },);
            const second = runInStagingOrder({
              queue,
              command: async function next(): Promise<void> {
                order.push('second',);
              },
            },);
            let caught: unknown;
            try {
              await failed;
            }
            catch (error: unknown) {
              caught = error;
            }
            await second;
            expect(Error.isError(caught,),).toBe(true,);
            expect(order,).toEqual(['first', 'second',],);
          },
        },),
      ],
    },),
    describe({
      name: runTraceOperations.name,
      children: [
        it({
          name: 'serializes staging runs so two adds never overlap each other\'s index lock',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'te-a-',),);
            await using created = await fakeGitFixture({
              root: root.path,
              env: {
                FAKE_GIT_ADD_BARRIER: '2',
                FAKE_GIT_COMMIT_BARRIER: '2',
                FAKE_GIT_BARRIER_MS: '500',
              },
            },);
            const context = contextOf(created.repository, createSeededRandom(1,),);
            const attempts = await runTraceOperations({
              context,
              operations: [
                operationOf('t0', 'trace/p0', ['trace/p0',],),
                operationOf('t1', 'trace/p1', ['trace/p1',],),
              ],
              concurrency: 2,
            },);
            expect(attempts.map(function exitCode(attempt,) {
              return attempt.outcome
                .exitCode;
            },),).toEqual([0, 0,],);
            const { auxiliaries, } = context.ledger.snapshot();
            const exits = Object.fromEntries(auxiliaries.map(function addOutcome(auxiliary,) {
              return [auxiliary.label, auxiliary.outcome.exitCode,];
            },),);
            expect(exits,).toEqual({
              't0 add': 0,
              't1 add': 0,
            },);
            const events = await eventsOf(created.log,);
            expect(events.some(function locked(line,) {
              return line.startsWith('add-locked:',);
            },),).toBe(false,);
            expect(events.findLastIndex(function commitStart(line,) {
              return line.startsWith('commit-start:',);
            },),).toBeLessThan(events.findIndex(function commitEnd(line,) {
              return line.startsWith('commit-end:',);
            },),);
            expect(events.findIndex(function commitStart(line,) {
              return line.startsWith('commit-start:',);
            },),).toBeLessThan(events.findLastIndex(function addEnd(line,) {
              return line.startsWith('add-end:',);
            },),);
            let active = 0;
            let peak = 0;
            events.forEach(function track(line,) {
              if (line.startsWith('add-start:',)) {
                active += 1;
                peak = Math.max(peak, active,);
              }
              if (line.startsWith('add-end:',))
                active -= 1;
            },);
            expect(peak,).toBe(1,);
          },
        },),
        it({
          name: 'keeps operations without staging concurrent',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'te-c-',),);
            await using created = await fakeGitFixture({
              root: root.path,
              env: {
                FAKE_GIT_COMMIT_BARRIER: '2',
                FAKE_GIT_BARRIER_MS: '500',
              },
            },);
            const context = contextOf(created.repository, createSeededRandom(2,),);
            const attempts = await runTraceOperations({
              context,
              operations: [
                operationOf('t0', 'trace/p0', [],),
                operationOf('t1', 'trace/p1', [],),
              ],
              concurrency: 2,
            },);
            expect(attempts.map(function exitCode(attempt,) {
              return attempt.outcome
                .exitCode;
            },),).toEqual([0, 0,],);
            const events = await eventsOf(created.log,);
            const starts = events.filter(function commitStart(line,) {
              return line.startsWith('commit-start:',);
            },);
            const ends = events.filter(function commitEnd(line,) {
              return line.startsWith('commit-end:',);
            },);
            expect(starts,).toHaveLength(2,);
            expect(ends,).toHaveLength(2,);
            expect(events.findLastIndex(function start(line,) {
              return line.startsWith('commit-start:',);
            },),).toBeLessThan(events.findIndex(function end(line,) {
              return line.startsWith('commit-end:',);
            },),);
          },
        },),
        it({
          name: 'records a failed add without retrying it and still runs the next add',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'te-f-',),);
            await using created = await fakeGitFixture({
              root: root.path,
              env: {
                FAKE_GIT_FAIL_ADD: 'trace/p0',
              },
            },);
            const context = contextOf(created.repository, createSeededRandom(3,),);
            await runTraceOperations({
              context,
              operations: [
                operationOf('t0', 'trace/p0', ['trace/p0',],),
                operationOf('t1', 'trace/p1', ['trace/p1',],),
              ],
              concurrency: 2,
            },);
            const { auxiliaries, } = context.ledger.snapshot();
            const exits = Object.fromEntries(auxiliaries.map(function addOutcome(auxiliary,) {
              return [auxiliary.label, auxiliary.outcome.exitCode,];
            },),);
            expect(exits,).toEqual({
              't0 add': 128,
              't1 add': 0,
            },);
            const events = await eventsOf(created.log,);
            expect(events.filter(function firstAdd(line,) {
              return line === 'add-start:trace/p0';
            },),).toHaveLength(1,);
          },
        },),
      ],
    },),
    describe({
      name: planTraceOperations.name,
      children: [
        it({
          name: 'seeds only paths that must pre-exist and stages added and renamed paths',
          fn: async () => {
            const { operations, seeds, } = planTraceOperations(WINDOW,);
            expect(seeds,).toEqual([
              { path: tracePath(1,), binary: true, size: 64, },
              { path: tracePath(2,), binary: false, size: 100, },
            ],);
            expect(operations.map(function summary(operation,) {
              return [operation.label, operation.adds, operation.selected,];
            },),).toEqual([
              ['t0', ['trace/p0',], ['trace/p0', 'trace/p1',],],
              ['t1', ['trace/p3',], ['trace/p0', 'trace/p2', 'trace/p3',],],
              ['t2', [], ['trace/p1',],],
            ],);
          },
        },),
        it({
          name: 'a removal of a path an in-flight operation creates waits for that operation to land, every other overlap for its capture',
          fn: async () => {
            const { operations, } = planTraceOperations([
              ...WINDOW,
              { changes: [change({ kind: 'delete', path: 0, },), change({ kind: 'delete', path: 3, },),], },
            ],);
            const [add, rename, , remove,] = operations;
            if ((add === undefined) || (rename === undefined) || (remove === undefined))
              throw new Error('planTraceOperations dropped an operation',);
            expect([...createdPaths(add,),],).toEqual(['trace/p0',],);
            expect([...removedPaths(rename,),],).toEqual(['trace/p2',],);
            expect([...removedPaths(remove,),],).toEqual(['trace/p0', 'trace/p3',],);
            const captured = Promise.resolve();
            const finished = Promise.resolve();
            expect(blockerOf({ claim: { captured, finished, adds: true, }, removes: true, },),).toBe(finished,);
            expect(blockerOf({ claim: { captured, finished, adds: true, }, removes: false, },),).toBe(captured,);
            expect(blockerOf({ claim: { captured, finished, adds: false, }, removes: true, },),).toBe(captured,);
          },
        },),
      ],
    },),
    describe({
      name: 'content synthesis',
      children: [
        it({
          name: 'produces canonical text that final-newline normalization leaves unchanged',
          fn: async () => {
            const text = synthesizeText({ random: createSeededRandom(1,), size: 500, },);
            expect(text.toString('utf8',).endsWith('\n',),).toBe(true,);
            expect(text.toString('utf8',).endsWith('\n\n',),).toBe(false,);
            expect(text.includes('\r',),).toBe(false,);
            expect(synthesizeText({ random: createSeededRandom(1,), size: 10 * MAX_TEXT_BYTES, },).length,)
              .toBeLessThan(2 * MAX_TEXT_BYTES,);
          },
        },),
        it({
          name: 'edits text into different canonical text and round-trips lines',
          fn: async () => {
            const current = joinLines(['a', 'b', 'c',],);
            const edited = editText({ random: createSeededRandom(2,), current, added: 0, deleted: 3, },);
            expect(edited.equals(current,),).toBe(false,);
            expect(splitLines(edited,).length,).toBeGreaterThanOrEqual(1,);
            expect(splitLines(current,),).toEqual(['a', 'b', 'c',],);
            expect(joinLines([],).toString('utf8',),).toBe('empty\n',);
          },
        },),
        it({
          name: 'produces binary bytes that start with NUL',
          fn: async () => {
            const bytes = synthesizeBinary({ random: createSeededRandom(3,), size: 0, },);
            expect(bytes[0],).toBe(0,);
            expect(bytes.length,).toBe(2,);
          },
        },),
      ],
    },),
    describe({
      name: 'report',
      children: [
        it({
          name: 'formats results with exits and violations and summarizes by group',
          fn: async () => {
            expect(formatResult(RESULT,),).toEqual([
              'FAIL  git 2.55.0 concurrent-disjoint-paths (12 ms) exits: w0=0 w1=killed',
              '      all-commits-succeed [scenario]: w1 exited 2',
            ],);
            expect(summarize([RESULT, { ...RESULT, status: 'pass', }, { ...RESULT, group: 'baseline', status: 'skip', },],),).toEqual([
              'summary: 3 scenario runs',
              '  baseline skip: 1',
              '  concurrency fail: 1',
              '  concurrency pass: 1',
            ],);
            expect(runPassed([{ ...RESULT, status: 'pass', }, { ...RESULT, status: 'skip', },],),).toBe(true,);
            expect(runPassed([RESULT,],),).toBe(false,);
          },
        },),
        it({
          name: 'prints the last line of standard error of an attempt that failed without being killed',
          fn: async () => {
            expect(formatResult({
              ...RESULT,
              status: 'pass',
              violations: [],
              attempts: [{ label: 'w0', exitCode: 0, killed: false, }, { label: 'w1', exitCode: 1, killed: false, note: 'nothing to commit', },],
            },),).toEqual([
              'PASS  git 2.55.0 concurrent-disjoint-paths (12 ms) exits: w0=0 w1=1',
              '      w1: nothing to commit',
            ],);
          },
        },),
      ],
    },),
  ],
},);
