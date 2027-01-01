# Reproducing the base image command fixtures

Run the command from the repository root at the captured source revision `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
It reads the repository's TypeScript sources,
lock,
Containerfiles and this fixture directory,
writes disposable fixtures and the inert `podman` stand-in under `${HOME}/temp/agent`,
and removes that folder when it finishes.
It exits zero only when every recorded case matches the TypeScript.

No networked image pull,
image build or container run is performed,
and no real service,
user state or desktop is touched.

```sh
# package/git-policy/cli.container-tests/fixtures/base-image-command/REPRODUCE.md
node --input-type=module-typescript <<'NODE'
// Replayer for the base image command fixtures.
// Runs the real TypeScript modules and CLI entry points with inert stand-ins.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { spawnSync } from 'node:child_process';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const repo = process.cwd();
const fixtureDir = join(
  repo,
  'package/git-policy/cli.container-tests/fixtures/base-image-command',
);
const readFixtureJson = (name: string) => JSON.parse(readFileSync(join(fixtureDir, name), 'utf8'));
const sha256 = (bytes: Buffer) => createHash('sha256').update(bytes).digest('hex');

let checks = 0;
const index = readFixtureJson('index.json');
for (const item of index.fixtures) {
  const bytes = readFileSync(join(fixtureDir, item.path));
  assert.equal(sha256(bytes), item.sha256, `sha256 ${item.path}`);
  assert.equal(bytes.length, item.bytes, `bytes ${item.path}`);
  checks += 1;
}

mkdirSync(join(homedir(), 'temp', 'agent'), { recursive: true });
const workRoot = mkdtempSync(join(homedir(), 'temp', 'agent', 'base-image-command-reproduce-'));
const cleanup = () => rmSync(workRoot, { recursive: true, force: true });

const standinBin = join(workRoot, 'standin-bin');
mkdirSync(standinBin, { recursive: true });
const podmanStandIn = `#!/usr/bin/env node
const { appendFileSync, existsSync, readFileSync, writeFileSync } = require('node:fs');
const args = process.argv.slice(2);
const config = JSON.parse(readFileSync(process.env.BASE_IMAGE_STANDIN_CONFIG, 'utf8'));
appendFileSync(process.env.BASE_IMAGE_STANDIN_LOG, JSON.stringify(args) + '\\n');
const statePath = process.env.BASE_IMAGE_STANDIN_LOG + '.state.json';
const state = existsSync(statePath) ? JSON.parse(readFileSync(statePath, 'utf8')) : {};
const stateKey = args[0] === 'image' && args[1] === 'inspect' ? ('inspect:' + args[2]) : args[0];
let answer;
if (args[0] === 'pull') {
  answer = config.pull;
} else if (args[0] === 'image' && args[1] === 'inspect') {
  const inspect = config.inspect ?? {};
  answer = inspect[args[2]];
  const allowed = ['docker.io/cachyos/cachyos-v4:latest', 'docker.io/cachyos/cachyos-v3:latest', 'docker.io/cachyos/cachyos:latest'];
  if (answer === undefined && inspect['<cachyos-image>'] !== undefined && allowed.includes(args[2])) {
    answer = inspect['<cachyos-image>'];
  }
  if (answer === undefined) {
    answer = inspect.default;
  }
} else if (args[0] === 'build') {
  answer = config.build;
} else if (args[0] === 'run') {
  const run = config.run ?? {};
  for (const [key, value] of Object.entries(run)) {
    if (key !== 'default' && args.includes(key)) {
      answer = value;
      break;
    }
  }
  if (answer === undefined) {
    answer = run.default;
  }
} else {
  answer = config.default;
}
if (Array.isArray(answer)) {
  const index = state[stateKey] ?? 0;
  const chosen = answer[Math.min(index, answer.length - 1)];
  state[stateKey] = index + 1;
  writeFileSync(statePath, JSON.stringify(state));
  answer = chosen;
}
answer = answer ?? { stdout: '', stderr: '', status: 0 };
if (answer.holds) {
  setTimeout(() => {}, 600000);
} else {
  if (answer.stdout !== '') {
    process.stdout.write(answer.stdout + '\\n');
  }
  if (answer.stderr !== '') {
    process.stderr.write(answer.stderr + '\\n');
  }
  process.exit(answer.status ?? 0);
}
`;
writeFileSync(join(standinBin, 'podman'), podmanStandIn);
chmodSync(join(standinBin, 'podman'), 0o755);

function normalizeText(text: string, roots: readonly (readonly [string, string])[]): string {
  let result = text;
  for (const [token, value] of roots) {
    if (value) {
      result = result.split(value).join(token);
    }
  }
  result = result.replace(/(?:[^\s"']*\/)?monochromatic-git-policy-cli-base-[A-Za-z0-9]+/gu, '<build-context>');
  result = result.replace(/(?:[^\s"']*\/)?git-image-[A-Za-z0-9]+/gu, '<evidence>');
  result = result.replace(/target\/verification\/<evidence>/gu, '<evidence>');
  const resolved = [
    ['docker.io/cachyos/cachyos-v4:latest', '<cachyos-image>'],
    ['docker.io/cachyos/cachyos-v3:latest', '<cachyos-image>'],
    ['docker.io/cachyos/cachyos:latest', '<cachyos-image>'],
    ['the loader reports x86-64-v4 (supported, searched)', '<resolver-reason>'],
    ['the loader reports x86-64-v3 (supported, searched) and not x86-64-v4', '<resolver-reason>'],
    ['the loader lists x86-64 levels but reports neither v4 nor v3 as supported and searched', '<resolver-reason>'],
    ['the loader printed no x86-64 level lines', '<resolver-reason>'],
  ];
  for (const [value, token] of resolved) {
    result = result.split(value).join(token);
  }
  return result;
}

function normalizeCall(args: readonly string[], roots: readonly (readonly [string, string])[]): string[] {
  return args.map((argument) => normalizeText(argument, roots));
}

function stripLoggerLines(text: string): string {
  return text.split('\n')
    .filter((line) => !/^\[(?:info|warn|error|debug)\] \[/u.test(line) && !/^logger notice: /u.test(line))
    .join('\n');
}

function extractError(stderr: string): { name: string; message: string } {
  const marker = stderr.indexOf('NativeVerificationError: ');
  if (marker >= 0) {
    const start = marker + 'NativeVerificationError: '.length;
    const stack = stderr.indexOf('\n    at ', start);
    let message = stack >= 0 ? stderr.slice(start, stack) : stderr.slice(start);
    message = message.replace(/\n?$/u, '');
    return { name: 'NativeVerificationError', message };
  }
  const lines = stderr.split('\n').filter((line) => line.trim() !== '');
  return { name: 'Error', message: lines[0] ?? '' };
}

function hasHolds(value: unknown): boolean {
  if (!value || typeof value !== 'object') return false;
  if (Array.isArray(value)) return value.some(hasHolds);
  if ((value as Record<string, unknown>).holds === true) return true;
  return Object.values(value as Record<string, unknown>).some(hasHolds);
}

function prepareCase(config: unknown) {
  const caseRoot = mkdtempSync(join(workRoot, 'case-'));
  const cwd = join(caseRoot, 'cwd');
  mkdirSync(cwd, { recursive: true });
  const home = join(caseRoot, 'home');
  mkdirSync(home, { recursive: true });
  const runtime = join(caseRoot, 'runtime');
  mkdirSync(runtime, { recursive: true });
  const configPath = join(caseRoot, 'standin-config.json');
  const logPath = join(caseRoot, 'calls.jsonl');
  writeFileSync(configPath, `${JSON.stringify(config, null, 2)}\n`);
  const roots = [
    ['<repo>', repo],
    ['<case-root>', caseRoot],
    ['<cwd>', cwd],
  ] as const;
  const childEnv: NodeJS.ProcessEnv = {
    ...process.env,
    PATH: `${standinBin}:${process.env.PATH ?? ''}`,
    HOME: home,
    XDG_RUNTIME_DIR: runtime,
    BASE_IMAGE_STANDIN_CONFIG: configPath,
    BASE_IMAGE_STANDIN_LOG: logPath,
    CONTAINER_LIMIT_DISK_WEIGHT: 'off',
  };
  delete childEnv.DBUS_SESSION_BUS_ADDRESS;
  return { caseRoot, cwd, configPath, logPath, roots, childEnv };
}

function recordedCalls(logPath: string, roots: readonly (readonly [string, string])[]): string[][] {
  const text = existsSync(logPath) ? readFileSync(logPath, 'utf8') : '';
  return text.split('\n')
    .filter((line) => line !== '')
    .map((line) => normalizeCall(JSON.parse(line) as string[], roots));
}

function replayCliCase(caseRecord: Record<string, unknown>, script: string) {
  const setup = prepareCase(caseRecord.config);
  const args = caseRecord.args as string[];
  const result = spawnSync('/usr/bin/node', [join(repo, script), ...args], {
    cwd: setup.cwd,
    env: setup.childEnv,
    encoding: 'utf8',
    timeout: 30000,
  });
  if (result.error) throw result.error;
  const rawStderr = result.stderr ?? '';
  const stackLine = rawStderr.search(/^file:\/\/.*:\d+$/mu);
  const inheritedStderr = stackLine >= 0 ? rawStderr.slice(0, stackLine) : rawStderr;
  const actual: Record<string, unknown> = {
    status: result.status,
    stdout: stripLoggerLines(normalizeText(result.stdout ?? '', setup.roots)),
    stderr: stripLoggerLines(normalizeText(inheritedStderr, setup.roots)),
    calls: recordedCalls(setup.logPath, setup.roots),
  };
  if (stackLine >= 0) {
    actual.error = extractError(normalizeText(rawStderr, setup.roots));
  }
  const evidenceRoot = join(setup.cwd, 'target', 'verification');
  if (existsSync(evidenceRoot)) {
    const dirs = readdirSync(evidenceRoot);
    if (dirs.length > 0) {
      const first = dirs.sort()[0];
      const resultPath = join(evidenceRoot, first, 'result.json');
      if (existsSync(resultPath)) {
        actual.evidenceResultJson = normalizeText(readFileSync(resultPath, 'utf8'), setup.roots);
      }
    }
  }
  const expected: Record<string, unknown> = {};
  for (const key of ['status', 'stdout', 'stderr', 'error', 'calls', 'evidenceResultJson']) {
    if (key in caseRecord) expected[key] = caseRecord[key];
  }
  assert.deepEqual(actual, expected, `${caseRecord.name} CLI`);
  checks += 1;
}

function replayLibraryCase(caseRecord: Record<string, unknown>, script: string) {
  const setup = prepareCase(caseRecord.config);
  const resultPath = join(setup.caseRoot, 'result.json');
  const childEnv = {
    ...setup.childEnv,
    PROBE_MODULE: join(repo, script),
    PROBE_CALL: JSON.stringify({ fn: caseRecord.fn, args: caseRecord.args }),
    PROBE_RESULT: resultPath,
  };
  const timerScale = hasHolds(caseRecord.config) ? 100 : undefined;
  const runner = `
    import { writeFileSync } from 'node:fs';
    import { pathToFileURL } from 'node:url';
    if (${timerScale !== undefined ? 'true' : 'false'}) {
      const realSetTimeout = globalThis.setTimeout;
      globalThis.setTimeout = (fn, ms, ...rest) => realSetTimeout(fn, Math.min(ms, ${timerScale ?? 0}), ...rest);
    }
    const module = await import(pathToFileURL(process.env.PROBE_MODULE).href);
    const call = JSON.parse(process.env.PROBE_CALL);
    const fn = module[call.fn];
    try {
      const value = await fn(...call.args);
      writeFileSync(process.env.PROBE_RESULT, JSON.stringify({ ok: true, value }, null, 2) + '\\n');
    } catch (error) {
      writeFileSync(process.env.PROBE_RESULT, JSON.stringify({ ok: false, error: { name: error?.name ?? typeof error, message: error?.message ?? String(error) } }, null, 2) + '\\n');
    }
  `;
  const result = spawnSync('/usr/bin/node', ['--input-type=module-typescript', '-e', runner], {
    cwd: setup.cwd,
    env: childEnv,
    encoding: 'utf8',
    timeout: 30000,
  });
  if (result.error) throw result.error;
  const rawResult = existsSync(resultPath) ? readFileSync(resultPath, 'utf8') : '{"missing":true}\n';
  const actual = {
    exitStatus: result.status,
    stdout: stripLoggerLines(normalizeText(result.stdout ?? '', setup.roots)),
    stderr: stripLoggerLines(normalizeText(result.stderr ?? '', setup.roots)),
    result: JSON.parse(normalizeText(rawResult, setup.roots)),
    calls: recordedCalls(setup.logPath, setup.roots),
  };
  const expected = {
    exitStatus: caseRecord.exitStatus,
    stdout: caseRecord.stdout,
    stderr: caseRecord.stderr,
    result: caseRecord.result,
    calls: caseRecord.calls,
  };
  assert.deepEqual(actual, expected, `${caseRecord.name} library`);
  checks += 1;
}

try {
  const buildCases = readFixtureJson('cases/build-test-image.json');
  for (const caseRecord of buildCases.cases) {
    replayCliCase(caseRecord, 'package/git-policy/cli/bin/build-git-test-image.ts');
  }
  const downloadCases = readFixtureJson('cases/download-control.json');
  for (const caseRecord of downloadCases.cases) {
    replayCliCase(caseRecord, 'package/git-policy/cli/bin/native-test-base-download-control.ts');
  }
  const baseCases = readFixtureJson('cases/base-image.json');
  for (const caseRecord of baseCases.cases) {
    const script = caseRecord.fn === 'ensureTestBase' || caseRecord.fn === 'ensureEndToEndBase'
      ? 'package/git-policy/cli/bin/native-test-base.ts'
      : 'package/git-policy/cli/bin/native-test-base-the-base-image.ts';
    replayLibraryCase(caseRecord, script);
  }
  const fuzzCases = readFixtureJson('cases/fuzz-base-image.json');
  for (const caseRecord of fuzzCases.cases) {
    replayLibraryCase(caseRecord, 'package/git-policy/cli/bin/native-fuzz-base-image.ts');
  }
  console.log(`base-image-command fixtures match: ${checks} checks across ${index.fixtures.length} fixture files`);
}
finally {
  cleanup();
}
NODE
```
