# Reproducing the native check-scope accounting fixtures

Run the command from the repository root.
It reads only repository files and this fixture directory.
It spawns inert `node` children for the leftover and program-exit cases and kills each one.
It writes disposable directories under `$HOME/temp/agent` and removes them.
It exits zero only when every recorded case matches the current TypeScript functions.

```sh
# package/git-policy/cli.container-tests/fixtures/scope-accounting/REPRODUCE.md
node --input-type=module-typescript <<'NODE'
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  mkdir, mkdtemp, open, readFile, rename, rm, writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const root = process.cwd();
const fixtureDir = join(
  root,
  'package/git-policy/cli.container-tests/fixtures/scope-accounting',
);
const importRepo = (path) => import(pathToFileURL(join(root, path)).href);
const readFixture = (path) => readFile(join(fixtureDir, path));
const loadJson = async (path) => JSON.parse(await readFixture(path));
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const accounting = await importRepo('package/git-policy/cli/bin/native-check-scope-accounting.ts');
const wholeReadings = await importRepo('package/git-policy/cli/bin/cgroup-whole-readings.ts');
const bound = await importRepo('package/git-policy/cli/bin/native-check-scope-bound-lines.ts');
const leftover = await importRepo('package/git-policy/cli/bin/native-check-scope-leftover-processes.ts');
const processLabels = await importRepo('package/git-policy/cli/bin/native-gate-container-processes.ts');
const watchModule = await importRepo('package/git-policy/cli/bin/native-check-scope-watch-accounting.ts');
const programExit = await importRepo('package/git-policy/cli/bin/native-check-scope-program-exit.ts');
let checks = 0;

await mkdir(join(homedir(), 'temp/agent'), { recursive: true });
const scratch = await mkdtemp(join(homedir(), 'temp/agent/scope-accounting-reproduce-'));
try {
  const index = await loadJson('index.json');
  for (const item of index.sourceFiles) {
    const bytes = await readFile(join(root, item.path));
    assert.equal(sha256(bytes), item.sha256, `source sha256 ${item.path}`);
    assert.equal(bytes.length, item.bytes, `source bytes ${item.path}`);
    checks += 1;
  }
  for (const item of index.fixtures) {
    const bytes = await readFixture(item.path);
    assert.equal(sha256(bytes), item.sha256, `fixture sha256 ${item.path}`);
    assert.equal(bytes.length, item.bytes, `fixture bytes ${item.path}`);
    checks += 1;
  }

  const wholeFixture = await loadJson('whole-readings.json');
  for (const testCase of wholeFixture.cases.partsOf) {
    assert.deepEqual(
      [...wholeReadings.partsOf({ sample: testCase.input })].sort(),
      testCase.output,
      testCase.name,
    );
    checks += 1;
  }
  const SENTINEL = Symbol('not read');
  const wholeValue = (value) => value === 'symbol' ? SENTINEL : value;
  for (const testCase of wholeFixture.cases.answersEveryPartOf) {
    assert.equal(
      wholeReadings.answersEveryPartOf({
        read: wholeValue(testCase.input.read),
        kept: wholeValue(testCase.input.kept),
      }),
      testCase.output,
      testCase.name,
    );
    checks += 1;
  }
  for (const testCase of wholeFixture.cases.isRemoved) {
    const input = testCase.input;
    const value = input.code === null
      ? new Error('ENODEV')
      : (input.error === false
        ? { code: input.code }
        : Object.assign(new Error('x'), { code: input.code }));
    assert.equal(wholeReadings.isRemoved(value), testCase.output, testCase.name);
    checks += 1;
  }

  const paths = await loadJson('paths.json');
  for (const testCase of paths.cases) {
    assert.equal(accounting.checkScopeCgroupPath(testCase.input), testCase.output, testCase.name);
    checks += 1;
  }

  const entriesOfFigures = (figures, extra = []) => [
    ...Object.entries(figures).map(([path, text]) => ({ path, kind: 'file', text: `${text}\n` })),
    ...extra,
  ];
  async function createTree(cgroupPath, kind, entries, replacements = new Map()) {
    if (kind === 'missing') return;
    const substitute = (text) => {
      let result = text;
      for (const [token, value] of replacements) result = result.replaceAll(token, String(value));
      return result;
    };
    if (kind === 'file') {
      await mkdir(join(cgroupPath, '..'), { recursive: true });
      await writeFile(cgroupPath, 'not a cgroup directory\n');
      return;
    }
    await mkdir(cgroupPath, { recursive: true });
    for (const entry of entries) {
      const fullPath = entry.path === '' ? cgroupPath : join(cgroupPath, entry.path);
      if (entry.kind === 'directory') await mkdir(fullPath, { recursive: true });
      else {
        await mkdir(join(fullPath, '..'), { recursive: true });
        await writeFile(fullPath, substitute(entry.text ?? ''));
      }
    }
  }
  const normalizeRead = (read, cgroupPath) => {
    if (read === accounting.SCOPE_NOT_READ) return { kind: 'not-read' };
    assert.match(read.readAt, /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$/u);
    return { ...read, cgroupPath, readAt: '<read-at>' };
  };
  const sorted = (value) => {
    if (Array.isArray(value)) return value.map(sorted);
    if (value !== null && typeof value === 'object') {
      return Object.fromEntries(Object.keys(value).sort().map((key) => [key, sorted(value[key])]));
    }
    return value;
  };

  const accountingFixture = await loadJson('accounting.json');
  for (const testCase of accountingFixture.cases) {
    const caseDir = await mkdtemp(join(scratch, 'accounting-'));
    const cgroupPath = join(caseDir, 'app.slice', 'scope.scope');
    const input = testCase.input;
    await createTree(cgroupPath, input.cgroupKind, input.entries ?? []);
    const request = { cgroupPath };
    if (input.replaces === 'not-read') request.replaces = accounting.SCOPE_NOT_READ;
    else if (input.replaces !== 'default') request.replaces = input.replaces;
    let actual;
    try {
      const read = await accounting.readScopeAccounting(request);
      actual = { ok: true, read: normalizeRead(read, '<cgroup-path>') };
    }
    catch (error) {
      actual = { ok: false, error: { code: error?.code ?? null, name: error?.name ?? typeof error } };
    }
    assert.deepEqual(sorted(actual), sorted(testCase.outcome), testCase.name);
    checks += 1;
  }

  const boundFixture = await loadJson('bound-lines.json');
  const boundOutcome = (line) => line === bound.NO_SCOPE_BOUND
    ? { kind: 'no-bound' }
    : { kind: 'line', line };
  for (const testCase of boundFixture.cases.countedText) {
    assert.equal(bound.countedText(testCase.input), testCase.output, testCase.name);
    checks += 1;
  }
  for (const testCase of boundFixture.cases.refusedForkLine) {
    assert.deepEqual(
      boundOutcome(bound.refusedForkLine(testCase.input)),
      testCase.outcome,
      testCase.name,
    );
    checks += 1;
  }
  for (const testCase of boundFixture.cases.memoryKillLine) {
    assert.deepEqual(
      boundOutcome(bound.memoryKillLine(testCase.input)),
      testCase.outcome,
      testCase.name,
    );
    checks += 1;
  }
  for (const testCase of boundFixture.cases.throttledLine) {
    assert.deepEqual(
      boundOutcome(bound.throttledLine(testCase.input)),
      testCase.outcome,
      testCase.name,
    );
    checks += 1;
  }
  for (const testCase of boundFixture.cases.boundLinesOf) {
    const input = testCase.input;
    const accountingValue = input.accounting === 'not-read'
      ? accounting.SCOPE_NOT_READ
      : input.accounting;
    assert.deepEqual(
      bound.boundLinesOf({
        task: input.task,
        accounting: accountingValue,
        passed: input.passed,
      }),
      testCase.output,
      testCase.name,
    );
    checks += 1;
  }

  const leftoverFixture = await loadJson('leftover-processes.json');
  for (const testCase of leftoverFixture.pure.programNames) {
    assert.equal(
      leftover.leftoverProgramNamesOf(testCase.input),
      testCase.output,
      testCase.name,
    );
    checks += 1;
  }
  for (const testCase of leftoverFixture.pure.lines) {
    const line = leftover.leftoverProcessesLine(testCase.input);
    const actual = line === leftover.NO_LEFTOVER_PROCESS
      ? { kind: 'no-leftover' }
      : { kind: 'line', line };
    assert.deepEqual(actual, testCase.outcome, testCase.name);
    checks += 1;
  }
  for (const testCase of leftoverFixture.processLabels) {
    const label = processLabels.processLabelOf(testCase.input);
    const actual = typeof label === 'symbol'
      ? { kind: 'no-label' }
      : { kind: 'label', label };
    assert.deepEqual(actual, testCase.outcome, testCase.name);
    checks += 1;
  }
  const HELD_TOKEN = '{{HELD_PID}}';
  function startChild(args) {
    const child = spawn(process.execPath, args, { stdio: 'ignore' });
    assert.notEqual(child.pid, undefined);
    const ended = new Promise((resolve) => child.once('exit', resolve));
    return {
      pid: child.pid,
      async stop() {
        child.kill('SIGKILL');
        await ended;
      },
    };
  }
  for (const testCase of leftoverFixture.readers) {
    const caseDir = await mkdtemp(join(scratch, 'leftover-'));
    const cgroupPath = join(caseDir, 'scope.scope');
    const input = testCase.input;
    const child = input.spawnArgs === null ? null : startChild(input.spawnArgs);
    const replacements = child === null ? new Map() : new Map([[HELD_TOKEN, child.pid]]);
    await createTree(cgroupPath, input.cgroupKind, input.entries ?? [], replacements);
    let actual;
    try {
      const processes = await leftover.leftoverProcessesOf({ cgroupPath });
      actual = {
        ok: true,
        processes: processes.map((process) => ({
          pid: child !== null && process.pid === child.pid ? HELD_TOKEN : process.pid,
          program: process.program,
        })),
      };
    }
    catch (error) {
      actual = { ok: false, error: { code: error?.code ?? null, name: error?.name ?? typeof error } };
    }
    if (child !== null) await child.stop();
    assert.deepEqual(sorted(actual), sorted(testCase.outcome), testCase.name);
    checks += 1;
  }
  for (const testCase of leftoverFixture.waits) {
    const caseDir = await mkdtemp(join(scratch, 'wait-'));
    const cgroupPath = join(caseDir, 'scope.scope');
    const input = testCase.input;
    const childSpec = input.observedProcesses?.[0]?.argv ?? null;
    const child = childSpec === null ? null : startChild(childSpec.slice(1));
    const replacements = child === null ? new Map() : new Map([[HELD_TOKEN, child.pid]]);
    await createTree(cgroupPath, input.cgroupKind, input.entries ?? [], replacements);
    let actual;
    try {
      const processes = await leftover.waitForLeftoversGone({
        cgroupPath,
        deadlineMilliseconds: input.deadlineMilliseconds,
        pollMilliseconds: input.pollMilliseconds,
      });
      actual = {
        ok: true,
        processes: processes.map((process) => ({
          pid: child !== null && process.pid === child.pid ? HELD_TOKEN : process.pid,
          program: process.program,
        })),
      };
    }
    catch (error) {
      actual = { ok: false, error: { code: error?.code ?? null, name: error?.name ?? typeof error } };
    }
    if (child !== null) await child.stop();
    assert.deepEqual(sorted(actual), sorted(testCase.outcome), testCase.name);
    checks += 1;
  }

  const watchFixture = await loadJson('watch-accounting.json');
  async function writeFigures(cgroupPath, entries) {
    const written = `${cgroupPath}.written`;
    await mkdir(written, { recursive: true });
    for (const entry of entries) await writeFile(join(written, entry.path), entry.text);
    await rename(written, cgroupPath);
  }
  async function waitUntil(condition) {
    const deadline = Date.now() + 5000;
    while (!(await condition())) {
      assert.ok(Date.now() < deadline, 'watch condition timed out');
      await sleep(5);
    }
  }
  for (const testCase of watchFixture.cases) {
    const caseDir = await mkdtemp(join(scratch, 'watch-'));
    const cgroupPath = join(caseDir, 'app.slice', 'scope.scope');
    const input = testCase.input;
    if (input.operation !== 'missing-cgroup') {
      await writeFigures(cgroupPath, input.initialEntries);
    }
    const watch = watchModule.watchScopeAccounting({ cgroupPath, intervalMilliseconds: 20 });
    if (input.operation === 'remove-cgroup-after-first-whole-read') {
      await waitUntil(() => watch.lastRead() !== accounting.SCOPE_NOT_READ);
      await rename(cgroupPath, `${cgroupPath}.gone`);
      await rm(`${cgroupPath}.gone`, { recursive: true, force: true });
      await sleep(60);
    }
    else if (input.operation === 'hold-read-at-pids-events-local-then-remove-cgroup') {
      await waitUntil(() => {
        const read = watch.lastRead();
        return read !== accounting.SCOPE_NOT_READ && read.cpuStat.nr_throttled === 68;
      });
      const held = join(cgroupPath, input.heldFile);
      execFileSync('mkfifo', [held]);
      const writer = await Promise.race([
        open(held, 'w'),
        sleep(5000).then(() => { throw new Error('watch never reached held pipe'); }),
      ]);
      await rename(cgroupPath, `${cgroupPath}.gone`);
      await rm(`${cgroupPath}.gone`, { recursive: true, force: true });
      await writer.close();
    }
    else {
      await sleep(50);
    }
    const kept = watch.lastRead();
    await watch.stop();
    assert.deepEqual(
      sorted(normalizeRead(kept, '<cgroup-path>')),
      sorted(testCase.outcome.read),
      testCase.name,
    );
    checks += 1;
  }

  const programFixture = await loadJson('program-exit.json');
  for (const testCase of programFixture.cases) {
    const caseDir = await mkdtemp(join(scratch, 'program-'));
    const input = testCase.input;
    const program = input.program === 'node' ? process.execPath : input.program;
    const workingDirectory = input.workingDirectory === '<working-directory>' ? caseDir : undefined;
    const exited = await programExit.startScopeClient({
      program,
      args: input.args,
      deadlineMilliseconds: input.deadlineMilliseconds,
      ...(input.environment === undefined ? {} : { environment: input.environment }),
      ...(workingDirectory === undefined ? {} : { workingDirectory }),
    });
    const output = await exited.output();
    const actual = {
      status: exited.status,
      timedOut: exited.timedOut,
      problem: exited.problem === undefined
        ? null
        : (input.normalizeProblem ? '<start-error>' : exited.problem),
      stdout: output.stdout,
      stderr: output.stderr,
    };
    if (input.workingDirectory === '<working-directory>') {
      assert.equal(output.stdout, caseDir, testCase.name);
      actual.stdout = '<working-directory>';
    }
    assert.deepEqual(sorted(actual), sorted(testCase.outcome), testCase.name);
    checks += 1;
  }

  console.log(`verified ${checks} checks across ${index.fixtures.length} fixture files`);
}
finally {
  await rm(scratch, { recursive: true, force: true });
}
NODE
```
