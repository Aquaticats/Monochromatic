# Reproducing the gate container resource reading fixtures

Run the command from the repository root.
It reads only repository files and this fixture directory.
It spawns inert `node` children for the process naming cases and one CLI deadline case,
and kills each one.
It writes disposable directories under `$HOME/temp/agent` and removes them.
It exits zero only when every recorded case matches the current TypeScript functions
and every recorded source and fixture digest matches `index.json`.

```sh
# package/git-policy/cli.container-tests/fixtures/gate-resource-readings/REPRODUCE.md
node --input-type=module-typescript --no-warnings <<'NODE'
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  mkdir,
  mkdtemp,
  readFile,
  rename,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';
import { pathToFileURL } from 'node:url';

const repo = process.cwd();
const fixtureDir = join(repo, 'package/git-policy/cli.container-tests/fixtures/gate-resource-readings');
const importRepo = (path: string) => import(pathToFileURL(join(repo, path)).href);
const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const readFixture = (path: string) => readFile(join(fixtureDir, path));
const loadJson = async (path: string) => JSON.parse(await readFile(path, 'utf8'));
const sha256 = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex');

const cgroupMemory = await importRepo('package/git-policy/cli/bin/native-gate-container-cgroup-memory.ts');
const memory = await importRepo('package/git-policy/cli/bin/native-gate-container-memory.ts');
const evidence = await importRepo('package/git-policy/cli/bin/native-gate-evidence-directory.ts');
const peaksModule = await importRepo('package/git-policy/cli/bin/native-gate-container-peaks.ts');
const peakReading = await importRepo('package/git-policy/cli/bin/native-gate-container-peaks-the-peak-reading.ts');
const processesModule = await importRepo('package/git-policy/cli/bin/native-gate-container-processes.ts');
const tsCliPath = join(repo, 'package/git-policy/cli/bin/native-gate-container-peaks.ts');

const fixtureIntervalMilliseconds = 20;
const heldToken = '{{HELD_PID}}';
let checks = 0;

function sorted(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(sorted);
  if (value !== null && typeof value === 'object') {
    return Object.fromEntries(
      Object.keys(value as Record<string, unknown>).sort().map((key) => [
        key,
        sorted((value as Record<string, unknown>)[key]),
      ]),
    );
  }
  return value;
}

function same(actual: unknown, expected: unknown, name: string): void {
  assert.deepStrictEqual(sorted(actual), sorted(expected), name);
  checks += 1;
}

function normalizePath(text: string, caseDir: string): string {
  return text.replaceAll(caseDir, '<case-dir>');
}

function normalizeRead(read: unknown, caseDir: string): unknown {
  if (read === cgroupMemory.CGROUP_NOT_THERE) return { kind: 'cgroup-not-there' };
  if (read === cgroupMemory.READING_NOT_WHOLE) return { kind: 'reading-not-whole' };
  assert.ok(read !== null && typeof read === 'object');
  const sample = read as Record<string, unknown>;
  assert.match(String(sample.readAt), /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$/u);
  return {
    kind: 'sample',
    sample: {
      ...sample,
      cgroupPath: normalizePath(String(sample.cgroupPath), caseDir),
      readAt: '<read-at>',
    },
  };
}

async function writeTreeEntries(caseDir: string, entries: readonly Record<string, unknown>[]): Promise<void> {
  for (const entry of entries) {
    const full = join(caseDir, String(entry.path));
    if (entry.kind === 'directory') {
      await mkdir(full, { recursive: true });
      continue;
    }
    await mkdir(dirname(full), { recursive: true });
    const text = String(entry.text ?? '').replaceAll('{{CASE_DIR}}', caseDir);
    await writeFile(full, text);
  }
}

async function startInertChild() {
  const child = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 60000)'], { stdio: 'ignore' });
  assert.notEqual(child.pid, undefined);
  const ended = new Promise<void>((resolve) => child.once('exit', () => resolve()));
  return {
    pid: child.pid as number,
    async stop() {
      child.kill('SIGKILL');
      await ended;
    },
  };
}

function scopePathOf(root: string, id: string): string {
  return join(root, 'user.slice', 'user-1000.slice', 'user@1000.service', 'user.slice', `libpod-${id}.scope`);
}

async function writeScopeFile(scope: string, name: string, text: string): Promise<void> {
  const path = join(scope, name);
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, text);
}

async function boundedScope(root: string, scopeRelative: string): Promise<string> {
  const path = join(root, scopeRelative);
  await writeScopeFile(path, 'memory.current', '629145600\n');
  await writeScopeFile(path, 'memory.peak', '1589641216\n');
  await writeScopeFile(path, 'memory.max', '3221225472\n');
  await writeScopeFile(path, 'memory.swap.current', '11534336\n');
  await writeScopeFile(path, 'memory.swap.max', '0\n');
  await writeScopeFile(path, 'pids.current', '23\n');
  await writeScopeFile(path, 'pids.peak', '133\n');
  await writeScopeFile(path, 'memory.stat', 'anon 71093452\nfile 481349632\nshmem 860160\nkernel 25894912\n');
  await writeScopeFile(path, 'memory.events', 'low 0\nhigh 0\nmax 0\noom 0\noom_kill 0\noom_group_kill 0\n');
  return path;
}

async function writeRunningScope(path: string, peakBytes: number, pid: number | null): Promise<void> {
  await writeScopeFile(path, 'memory.current', '629145600\n');
  await writeScopeFile(path, 'memory.peak', `${String(peakBytes)}\n`);
  await writeScopeFile(path, 'memory.max', '2147483648\n');
  await writeScopeFile(path, 'memory.stat', 'anon 71093452\nfile 481349632\nshmem 860160\n');
  await writeScopeFile(path, 'memory.events', 'max 0\noom 0\noom_kill 0\n');
  await writeScopeFile(path, 'pids.current', '23\n');
  await writeScopeFile(path, 'pids.peak', '133\n');
  if (pid !== null) await writeScopeFile(path, 'cgroup.procs', `${String(pid)}\n`);
}

async function fixtureRun(tree: string): Promise<{ logPath: string }> {
  const evidencePath = join(tree, 'evidence', 'native-HZPg8O');
  await mkdir(evidencePath, { recursive: true });
  const containerId = '3f2a9c1e'.repeat(8);
  const clippyId = '7b1d4e2f'.repeat(8);
  await writeFile(join(evidencePath, 'suite.cid'), `${containerId}\n`);
  await writeFile(join(evidencePath, 'clippy.cid'), `${clippyId}\n`);
  const logPath = join(tree, 'gate.log');
  await writeFile(logPath, `Native wrapper verification evidence: ${evidencePath}\n`);
  return { logPath };
}

function normalizeProcessList(processes: unknown, childPid: number | null): unknown {
  if (!Array.isArray(processes)) return [];
  return processes.map((item) => {
    const record = item as Record<string, unknown>;
    assert.ok(Number(record.rssBytes) > 0, 'process rss positive');
    return {
      pid: childPid !== null && record.pid === childPid ? heldToken : record.pid,
      rssBytes: '<POSITIVE_RSS>',
      label: record.label,
    };
  });
}

function encodeKilledLine(role: string, sample: unknown): unknown {
  const line = memory.containerMemoryKilledLine({ role, sample });
  return line === memory.NO_MEMORY_KILL ? { kind: 'no-kill' } : { kind: 'line', line };
}

function initialPeakState() {
  return {
    logRead: 0,
    evidence: evidence.NO_EVIDENCE_DIRECTORY,
    carried: '',
    ids: new Map(),
    lastSamples: new Map(),
    ended: new Set(),
    processesReadAt: new Map(),
    samples: 0,
  };
}

async function readPeakLines(outPath: string, caseDir: string): Promise<unknown[]> {
  let text: string;
  try {
    text = await readFile(outPath, 'utf8');
  } catch {
    return [];
  }
  if (text === '') return [];
  return text.trim().split('\n').map((line) => {
    const sample = JSON.parse(line) as Record<string, unknown>;
    const normalized: Record<string, unknown> = {
      role: sample.role,
      end: sample.end,
      cgroupPath: normalizePath(String(sample.cgroupPath), caseDir),
      readAt: '<read-at>',
      stat: sample.stat,
      events: sample.events,
      processes: Array.isArray(sample.processes) ? sample.processes : [],
    };
    const ordered = ['cgroupPath', 'readAt', 'stat', 'events'];
    const rebuilt: Record<string, unknown> = {};
    for (const key of ['role', 'end', ...ordered]) rebuilt[key] = normalized[key];
    for (const key of ['currentBytes', 'peakBytes', 'maxBytes', 'swapCurrentBytes', 'swapMaxBytes', 'pidsCurrent', 'pidsPeak']) {
      if (sample[key] !== undefined) rebuilt[key] = sample[key];
    }
    rebuilt.processes = normalized.processes;
    return rebuilt;
  });
}

let localScratch = '';
async function runCase(testCase: Record<string, unknown>): Promise<void> {
  const id = String(testCase.id);
  const operation = String(testCase.operation);
  const input = testCase.input as Record<string, unknown>;
  const expected = testCase.expected;

  if (operation === 'containerCgroupPathOf') {
    same(cgroupMemory.containerCgroupPathOf(input), expected, id);
    return;
  }
  if (operation === 'fieldsOf') {
    same(cgroupMemory.fieldsOf(String(input.line)), expected, id);
    return;
  }
  if (operation === 'containerMemoryKilled') {
    same(memory.containerMemoryKilled({ events: input.events }), expected, id);
    return;
  }
  if (operation === 'containerMemoryKilledLine') {
    const sample = input.sampleKind === 'sample'
      ? input.sample
      : (input.sampleKind === 'cgroup-not-there'
        ? cgroupMemory.CGROUP_NOT_THERE
        : cgroupMemory.READING_NOT_WHOLE);
    same(encodeKilledLine(String(input.role), sample), expected, id);
    return;
  }
  if (operation === 'processLabelOf') {
    const label = processesModule.processLabelOf({ argv: input.argv });
    same(
      typeof label === 'symbol' ? { kind: 'no-label' } : { kind: 'label', label },
      expected,
      id,
    );
    return;
  }
  if (operation === 'evidenceDirectoryOf') {
    const found = evidence.evidenceDirectoryOf({ logText: input.logText });
    same(
      found === evidence.NO_EVIDENCE_DIRECTORY ? { kind: 'none' } : { kind: 'path', path: found },
      expected,
      id,
    );
    return;
  }

  const caseDir = await mkdtemp(join(localScratch, 'case-'));
  try {
    if (operation === 'readContainerMemory') {
      await writeTreeEntries(caseDir, (input.entries ?? []) as Record<string, unknown>[]);
      const cgroupPath = join(caseDir, String(input.cgroupPath));
      const request: Record<string, unknown> = { cgroupPath };
      if (input.replaces === 'cgroup-not-there') request.replaces = cgroupMemory.CGROUP_NOT_THERE;
      else if (input.replaces !== undefined && input.replaces !== 'default') request.replaces = input.replaces;
      let actual: unknown;
      try {
        actual = { ok: true, read: normalizeRead(await cgroupMemory.readContainerMemory(request), caseDir) };
      } catch (error) {
        actual = {
          ok: false,
          error: {
            code: (error as { code?: string }).code ?? null,
            name: (error as { name?: string }).name ?? typeof error,
          },
        };
      }
      same(actual, expected, id);
      return;
    }
    if (operation === 'containerProcesses') {
      const child = input.heldProcess === true ? await startInertChild() : null;
      const entries = ((input.entries ?? []) as Record<string, unknown>[]).map((entry) => {
        const copy = { ...entry };
        if (typeof copy.text === 'string') {
          copy.text = child === null ? copy.text : copy.text.replaceAll(heldToken, String(child.pid));
        }
        return copy;
      });
      await writeTreeEntries(caseDir, entries);
      let actual: unknown;
      try {
        const processes = await processesModule.containerProcesses({
          cgroupPath: join(caseDir, String(input.cgroupPath)),
          count: Number(input.count),
        });
        actual = {
          ok: true,
          processes: processes.map((item: Record<string, unknown>) => {
            assert.ok(Number(item.rssBytes) > 0, 'rss positive');
            return {
              pid: child !== null && item.pid === child.pid ? heldToken : item.pid,
              rssBytes: '<POSITIVE_RSS>',
              label: item.label,
            };
          }),
        };
      } catch (error) {
        actual = {
          ok: false,
          error: {
            code: (error as { code?: string }).code ?? null,
            name: (error as { name?: string }).name ?? typeof error,
          },
        };
      }
      if (child !== null) await child.stop();
      same(actual, expected, id);
      return;
    }
    if (operation === 'appendedLogText') {
      await writeTreeEntries(caseDir, (input.entries ?? []) as Record<string, unknown>[]);
      let actual: unknown;
      try {
        const appended = await evidence.appendedLogText({
          logPath: join(caseDir, 'gate.log'),
          fromByte: Number(input.fromByte),
        });
        actual = { ok: true, text: appended.text, fromByte: appended.fromByte };
      } catch (error) {
        actual = {
          ok: false,
          error: {
            code: (error as { code?: string }).code ?? null,
            name: (error as { name?: string }).name ?? typeof error,
          },
        };
      }
      same(actual, expected, id);
      return;
    }
    if (operation === 'readContainerId') {
      await writeTreeEntries(caseDir, (input.entries ?? []) as Record<string, unknown>[]);
      const evidenceArg = input.evidencePath === null
        ? evidence.NO_EVIDENCE_DIRECTORY
        : join(caseDir, String(input.evidencePath));
      let actual: unknown;
      try {
        const read = await evidence.readContainerId({ evidence: evidenceArg, role: String(input.role) });
        actual = read === evidence.NO_CONTAINER_ID
          ? { ok: true, kind: 'none' }
          : { ok: true, kind: 'id', id: read };
      } catch (error) {
        actual = {
          ok: false,
          error: {
            code: (error as { code?: string }).code ?? null,
            name: (error as { name?: string }).name ?? typeof error,
          },
        };
      }
      same(actual, expected, id);
      return;
    }
    if (operation === 'pollOnceSequence') {
      await writeTreeEntries(caseDir, (input.entries ?? []) as Record<string, unknown>[]);
      const state = initialPeakState();
      const polls: unknown[] = [];
      for (const step of (input.steps ?? []) as Record<string, unknown>[]) {
        const kind = String(step.kind);
        if (kind === 'writeFile' || kind === 'appendFile') {
          const path = join(caseDir, String(step.path));
          const text = String(step.text).replaceAll('{{CASE_DIR}}', caseDir);
          await mkdir(dirname(path), { recursive: true });
          if (kind === 'appendFile') {
            const existing = await readFile(path, 'utf8').catch(() => '');
            await writeFile(path, existing + text);
          } else await writeFile(path, text);
          continue;
        }
        if (kind === 'removeFile') {
          await rm(join(caseDir, String(step.path)));
          continue;
        }
        if (kind === 'renamePath') {
          await rename(join(caseDir, String(step.from)), join(caseDir, String(step.to)));
          continue;
        }
        const recording = {
          logPath: join(caseDir, String(step.logPath ?? 'gate.log')),
          outPath: join(caseDir, String(step.outPath ?? 'peaks.jsonl')),
          root: join(caseDir, String(step.root ?? 'cgroup')),
          userId: Number(step.userId ?? 1_000),
          intervalMilliseconds: Number(step.intervalMilliseconds ?? 0),
          processIntervalMilliseconds: Number(step.processIntervalMilliseconds ?? 9_007_199_254_740_991),
          deadlineMilliseconds: Number(step.deadlineMilliseconds ?? 1000),
        };
        const roles = step.roles ?? evidence.gatePeakRoles;
        await peakReading.pollOnce({ state, recording, roles });
        polls.push({
          state: {
            logRead: (await readFile(recording.logPath, 'utf8').catch(() => '')).includes(caseDir) ? state.logRead - Buffer.byteLength(caseDir) : state.logRead,
            evidence: state.evidence === evidence.NO_EVIDENCE_DIRECTORY
              ? null
              : normalizePath(String(state.evidence), caseDir),
            carried: normalizePath(state.carried, caseDir),
            ids: Object.fromEntries([...state.ids.entries()]),
            lastSamples: Object.fromEntries(
              [...state.lastSamples.entries()].map(([role, sample]) => [role, normalizeRead(sample, caseDir)]),
            ),
            ended: [...state.ended],
            samples: state.samples,
            processesReadAtRoles: [...state.processesReadAt.keys()],
          },
          outLines: await readPeakLines(recording.outPath, caseDir),
        });
      }
      same({ polls }, expected, id);
      return;
    }
    if (operation === 'watchContainerMemory') {
      const scenario = String(input.scenario);
      const root = join(caseDir, String(input.root));
      const containerId = String(input.containerId);
      const userId = Number(input.userId);
      const interval = Number(input.intervalMilliseconds);
      const scopeRelative = join('user.slice', `user-${String(userId)}.slice`, `user@${String(userId)}.service`, 'user.slice', `libpod-${containerId}.scope`);
      const scope = join(root, scopeRelative);
      let actual: unknown;
      if (scenario === 'full-then-kill') {
        await boundedScope(root, scopeRelative);
        const watch = memory.watchContainerMemory({ containerId, root, userId, intervalMilliseconds: interval });
        const deadline = Date.now() + 5000;
        while (watch.lastRead() === cgroupMemory.CGROUP_NOT_THERE) {
          assert.ok(Date.now() < deadline, 'watch initial read');
          await sleep(5);
        }
        await writeScopeFile(scope, 'memory.events', 'low 0\nhigh 0\nmax 1024\noom 1\noom_kill 1\noom_group_kill 0\n');
        while (true) {
          const read = watch.lastRead();
          if (read !== cgroupMemory.CGROUP_NOT_THERE && read !== cgroupMemory.READING_NOT_WHOLE && memory.containerMemoryKilled({ events: read.events })) break;
          assert.ok(Date.now() < deadline, 'watch kill read');
          await sleep(5);
        }
        await watch.stop();
        actual = { lastRead: normalizeRead(watch.lastRead(), caseDir) };
      } else if (scenario === 'absent') {
        const watch = memory.watchContainerMemory({ containerId, root, userId, intervalMilliseconds: interval });
        await sleep(60);
        await watch.stop();
        actual = { lastRead: normalizeRead(watch.lastRead(), caseDir) };
      } else {
        await boundedScope(root, scopeRelative);
        await writeScopeFile(scope, 'memory.events', 'low 0\nhigh 0\nmax 1\noom 1\noom_kill 1\noom_group_kill 0\n');
        const watch = memory.watchContainerMemory({ containerId, root, userId, intervalMilliseconds: interval });
        const deadline = Date.now() + 5000;
        while (true) {
          const read = watch.lastRead();
          if (read !== cgroupMemory.CGROUP_NOT_THERE && read !== cgroupMemory.READING_NOT_WHOLE && memory.containerMemoryKilled({ events: read.events })) break;
          assert.ok(Date.now() < deadline, 'watch kill before loss');
          await sleep(5);
        }
        await rm(join(scope, 'memory.events'));
        await sleep(interval * 4);
        await watch.stop();
        const lastRead = watch.lastRead();
        actual = { lastRead: normalizeRead(lastRead, caseDir), killedLine: encodeKilledLine('suite', lastRead) };
      }
      same(actual, expected, id);
      return;
    }
    if (operation === 'recordPeaksScenario') {
      const scenario = String(input.scenario);
      const containerId = '3f2a9c1e'.repeat(8);
      const clippyId = '7b1d4e2f'.repeat(8);
      if (scenario === 'both-roles-clippy-scope-goes') {
        const tree = join(caseDir, 'tree');
        await mkdir(tree, { recursive: true });
        const { logPath } = await fixtureRun(tree);
        const root = join(tree, 'cgroup');
        const suiteScope = scopePathOf(root, containerId);
        const clippyScope = scopePathOf(root, clippyId);
        const child = await startInertChild();
        await writeRunningScope(suiteScope, 1_589_641_216, child.pid);
        await writeRunningScope(clippyScope, 5_535_055_872, child.pid);
        const outPath = join(tree, 'peaks.jsonl');
        const recording = peaksModule.recordGateContainerPeaks({
          logPath,
          outPath,
          root,
          userId: 1_000,
          intervalMilliseconds: fixtureIntervalMilliseconds,
          processIntervalMilliseconds: fixtureIntervalMilliseconds,
          deadlineMilliseconds: fixtureIntervalMilliseconds * 200,
        });
        const deadline = Date.now() + 10_000;
        while (true) {
          const text = await readFile(outPath, 'utf8').catch(() => '');
          if (text.includes('"role":"suite"') && text.includes('"role":"clippy"')) break;
          assert.ok(Date.now() < deadline, 'both roles sampled');
          await sleep(5);
        }
        await rename(clippyScope, join(tree, 'clippy-scope-gone'));
        const outcome = await recording;
        await child.stop();
        const lines = (await readFile(outPath, 'utf8')).trim().split('\n').map((line) => JSON.parse(line) as Record<string, unknown>);
        const suiteLines = lines.filter((line) => line.role === 'suite');
        const clippyLines = lines.filter((line) => line.role === 'clippy');
        same({
          outcome: {
            samples: outcome.samples > 1 ? 'greater-than-one' : 'not-greater-than-one',
            rolesRead: outcome.rolesRead,
            rolesStillRunning: outcome.rolesStillRunning,
          },
          firstSuite: {
            role: suiteLines[0]?.role,
            end: suiteLines[0]?.end,
            peakBytes: suiteLines[0]?.peakBytes,
            statShmem: (suiteLines[0]?.stat as Record<string, unknown> | undefined)?.shmem,
            events: suiteLines[0]?.events,
            cgroupPath: normalizePath(String(suiteLines[0]?.cgroupPath), caseDir),
            readAt: '<read-at>',
            processes: normalizeProcessList(suiteLines[0]?.processes, child.pid),
          },
          anySuiteWithProcesses: suiteLines.some((line) => Array.isArray(line.processes) && line.processes.length > 0),
          clippyLastEnd: clippyLines.at(-1)?.end,
          endLineCount: lines.filter((line) => line.end === true).length,
        }, expected, id);
        return;
      }
      if (scenario === 'deadline-both-never-appear') {
        const tree = join(caseDir, 'tree');
        await mkdir(tree, { recursive: true });
        const { logPath } = await fixtureRun(tree);
        const outcome = await peaksModule.recordGateContainerPeaks({
          logPath,
          outPath: join(tree, 'peaks.jsonl'),
          root: join(tree, 'cgroup'),
          userId: 1_000,
          intervalMilliseconds: fixtureIntervalMilliseconds,
          processIntervalMilliseconds: fixtureIntervalMilliseconds,
          deadlineMilliseconds: fixtureIntervalMilliseconds * 5,
        });
        same(outcome, expected, id);
        return;
      }
      const removeScope = scenario === 'lost-events-and-scope-gone';
      const tree = join(caseDir, 'tree');
      await mkdir(tree, { recursive: true });
      const { logPath } = await fixtureRun(tree);
      const root = join(tree, 'cgroup');
      const suiteScope = scopePathOf(root, containerId);
      await writeRunningScope(suiteScope, 1_589_641_216, null);
      await writeScopeFile(suiteScope, 'memory.events', 'max 1\noom 1\noom_kill 1\n');
      const outPath = join(tree, 'peaks.jsonl');
      const recording = peaksModule.recordGateContainerPeaks({
        logPath,
        outPath,
        root,
        userId: 1_000,
        roles: ['suite'],
        intervalMilliseconds: fixtureIntervalMilliseconds,
        processIntervalMilliseconds: 9_007_199_254_740_991,
        deadlineMilliseconds: fixtureIntervalMilliseconds * (removeScope ? 200 : 100),
      });
      const deadline = Date.now() + 10_000;
      while (true) {
        const text = await readFile(outPath, 'utf8').catch(() => '');
        if (text.includes('"oom_kill":1')) break;
        assert.ok(Date.now() < deadline, 'whole sample line written');
        await sleep(5);
      }
      await rm(join(suiteScope, 'memory.events'));
      await sleep(fixtureIntervalMilliseconds * 4);
      if (removeScope) await rename(suiteScope, join(tree, 'suite-scope-gone'));
      const outcome = await recording;
      const lines = (await readFile(outPath, 'utf8')).trim().split('\n').map((line) => JSON.parse(line) as Record<string, unknown>);
      same({
        outcome,
        samplesPositive: lines.length > 0,
        everyLineKilledOnce: lines.every((line) => (line.events as Record<string, unknown> | undefined)?.oom_kill === 1),
        endLines: lines.filter((line) => line.end === true).map((line) => line.role),
        lastEnd: lines.at(-1)?.end,
      }, expected, id);
      return;
    }
    if (operation === 'peaksCli' || operation === 'peaksCliRejection') {
      const tree = join(caseDir, 'tree');
      await mkdir(tree, { recursive: true });
      const { logPath } = await fixtureRun(tree);
      const outPath = join(tree, 'peaks.jsonl');
      const args = operation === 'peaksCli'
        ? ['--log', logPath, '--out', outPath, '--interval-ms', String(input.intervalMilliseconds ?? 1), '--deadline-seconds', String(input.deadlineSeconds ?? 0)]
        : ['--log', logPath];
      const result = await new Promise<{ status: number | null; stdout: string; stderr: string }>((resolve) => {
        const child = spawn(process.execPath, [tsCliPath, ...args], { stdio: ['ignore', 'pipe', 'pipe'] });
        let stdout = '';
        let stderr = '';
        child.stdout.on('data', (chunk) => { stdout += String(chunk); });
        child.stderr.on('data', (chunk) => { stderr += String(chunk); });
        child.on('exit', (code) => resolve({ status: code, stdout, stderr }));
      });
      if (operation === 'peaksCli') {
        const outExists = await stat(outPath).then(() => true, () => false);
        same({
          status: result.status,
          stdout: normalizePath(result.stdout, caseDir),
          stderr: normalizePath(result.stderr, caseDir),
          outExists,
        }, expected, id);
      } else {
        const usage = 'usage: native-gate-container-peaks --log <gate log> --out <jsonl> [--interval-ms <count>] [--process-interval-ms <count>] [--deadline-seconds <count>]';
        same({
          status: result.status,
          stdout: result.stdout,
          stderrContainsUsage: result.stderr.includes(usage),
        }, expected, id);
      }
      return;
    }
    throw new Error(`unknown operation ${operation}`);
  } finally {
    await rm(caseDir, { recursive: true, force: true });
  }
}

await mkdir(join(homedir(), 'temp/agent'), { recursive: true });
localScratch = await mkdtemp(join(homedir(), 'temp/agent/gate-resource-reproduce-'));
try {
  const index = await loadJson(join(fixtureDir, 'index.json'));
  for (const item of index.sourceFiles) {
    const bytes = await readFile(join(repo, item.path));
    assert.equal(sha256(bytes), item.sha256, `source sha256 ${item.path}`);
    assert.equal(bytes.length, item.bytes, `source bytes ${item.path}`);
    checks += 1;
  }
  for (const item of index.sourceTestFiles) {
    const bytes = await readFile(join(repo, item.path));
    assert.equal(sha256(bytes), item.sha256, `source test sha256 ${item.path}`);
    assert.equal(bytes.length, item.bytes, `source test bytes ${item.path}`);
    checks += 1;
  }
  for (const item of index.fixtures) {
    const bytes = await readFixture(item.path);
    assert.equal(sha256(bytes), item.sha256, `fixture sha256 ${item.path}`);
    assert.equal(bytes.length, item.bytes, `fixture bytes ${item.path}`);
    checks += 1;
  }
  const corpus = await loadJson(join(fixtureDir, 'cases.json'));
  for (const testCase of corpus.cases) {
    await runCase(testCase);
  }
  console.log(`verified ${checks} checks across ${corpus.cases.length} cases`);
} finally {
  await rm(localScratch, { recursive: true, force: true });
}
NODE
```
