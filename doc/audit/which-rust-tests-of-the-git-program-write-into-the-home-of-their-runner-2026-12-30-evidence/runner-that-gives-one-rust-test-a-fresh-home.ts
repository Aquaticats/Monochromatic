#!/usr/bin/env node
/// <reference types="node" />

/**
 Runs one Rust test process for the home-writes measurement.
 Why:
  cargo nextest gives every test a process of its own and honours the target runner,
  so one runner invocation can give one test a fresh home and a fresh runtime folder,
  scan both after it ends,
  and answer whether the test passed with that empty home.
 What:
  It passes a test-listing invocation straight through,
  runs the test with HOME under /h and XDG_RUNTIME_DIR under /r,
  writes one JSON line to the results file,
  runs a failed test once more with the machine's ordinary home,
  and leaves both fresh folders in place so no script has to remove a path by variable.
 */

import { spawn } from 'node:child_process';
import {
  appendFileSync,
  chmodSync,
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
} from 'node:fs';
import { hostname, networkInterfaces } from 'node:os';
import { basename, dirname } from 'node:path';

const HOME_ROOT: string = process.env.RUST_HOME_AUDIT_HOME_ROOT ?? '/h';
const RUNTIME_ROOT: string = process.env.RUST_HOME_AUDIT_RUNTIME_ROOT ?? '/r';
const RESULTS_PATH: string =
  process.env.RUST_HOME_AUDIT_RESULTS ?? '/root/measure/results.jsonl';
const ORDINARY_HOME: string = process.env.RUST_HOME_AUDIT_ORDINARY_HOME ?? '/home/ubuntu';
const OUTPUT_LIMIT_BYTES = 131_072;
const MAX_ENTRIES = 40;
const ERROR_TEXT_LIMIT = 600;
const RUNNER_VARIABLE = 'CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER';
const AUDIT_PREFIX = 'RUST_HOME_AUDIT_';
const REMOVED_FOR_EMPTY_HOME: readonly string[] = [
  'XDG_CACHE_HOME',
  'XDG_CONFIG_HOME',
  'XDG_DATA_HOME',
  'XDG_STATE_HOME',
  'DBUS_SESSION_BUS_ADDRESS',
  RUNNER_VARIABLE,
];

/** One entry found in a folder an emptied test left behind. */
type LeftoverEntry = {
  readonly kind: string;
  readonly path: string;
  readonly size: number;
};

/** What scanning one folder found. */
type Leftovers = {
  readonly bytes: number;
  readonly count: number;
  readonly entries: readonly LeftoverEntry[];
};

/** One finished test process. */
type ChildAnswer = {
  readonly code: number | null;
  readonly signal: string;
  readonly stderr: string;
  readonly stdout: string;
};

const activePids: Set<number> = new Set<number>();

/**
 Whether a runner invocation is nextest listing tests rather than running one.
 */
function isListingInvocation(args: readonly string[]): boolean {
  if (args.includes('--list')) return true;
  const name: string | undefined = process.env.NEXTEST_TEST_NAME;
  return name === undefined || name === '';
}

/**
 One string with every machine name, address, home path and runtime path replaced.
 */
function sanitize(
  text: string,
  extraPairs: readonly (readonly [string, string])[],
): string {
  const pairs: Array<readonly [string, string]> = [...extraPairs];
  const host: string = hostname();
  if (host !== '') {
    pairs.push([host, 'HOST']);
    const short: string = host.split('.')[0] ?? '';
    if (short !== '' && short !== host) pairs.push([short, 'HOST']);
  }
  for (const entries of Object.values(networkInterfaces())) {
    if (entries === undefined) continue;
    for (const entry of entries) {
      if (!entry.internal && entry.address !== '') pairs.push([entry.address, 'ADDRESS']);
    }
  }
  const ordered = [...pairs].sort((left, right) => right[0].length - left[0].length);
  let result: string = text;
  for (const [from, to] of ordered) {
    if (from !== '') result = result.replaceAll(from, to);
  }
  return result;
}

/**
 The first useful failure lines of one test run.
 */
function firstErrorText(text: string): string {
  const lines: string[] = text
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '');
  const at: number = lines.findIndex((line) =>
    /panicked at|assertion .* failed|No such file|ENOENT|NotFound|Error:|error:|\[error\]/i.test(
      line,
    ),
  );
  const start: number = at === -1 ? Math.max(0, lines.length - 3) : at;
  const picked: string = lines.slice(start, start + 5).join(' | ');
  return picked.slice(0, ERROR_TEXT_LIMIT);
}

/**
 Scans one folder after the test process ended, counting leaves and keeping
 at most MAX_ENTRIES paths.
 */
function scanFolder(root: string): Leftovers {
  let count = 0;
  let bytes = 0;
  const entries: LeftoverEntry[] = [];
  function visit(directory: string, prefix: string): void {
    let children;
    try {
      children = readdirSync(directory, { withFileTypes: true });
    } catch {
      if (prefix !== '') {
        count += 1;
        if (entries.length < MAX_ENTRIES) {
          entries.push({ kind: 'unreadable', path: prefix, size: 0 });
        }
      }
      return;
    }
    children.sort((left, right) => left.name.localeCompare(right.name));
    if (children.length === 0) {
      if (prefix !== '') {
        count += 1;
        if (entries.length < MAX_ENTRIES) entries.push({ kind: 'dir', path: prefix, size: 0 });
      }
      return;
    }
    for (const child of children) {
      const relativePath: string = prefix === '' ? child.name : `${prefix}/${child.name}`;
      const absolutePath: string = `${directory}/${child.name}`;
      if (child.isDirectory()) {
        visit(absolutePath, relativePath);
        continue;
      }
      count += 1;
      let kind = 'other';
      let size = 0;
      if (child.isSymbolicLink()) {
        kind = 'symlink';
      } else if (child.isFile()) {
        kind = 'file';
        try {
          size = lstatSync(absolutePath).size;
        } catch {
          size = 0;
        }
      }
      bytes += size;
      if (entries.length < MAX_ENTRIES) entries.push({ kind, path: relativePath, size });
    }
  }
  visit(root, '');
  return { bytes, count, entries };
}

/**
 Ends every process in the process group whose leader has this number.
 */
function killGroup(pid: number | undefined): void {
  if (pid === undefined) return;
  try {
    process.kill(-pid, 'SIGKILL');
  } catch {
    // The group has ended already, which is the ordinary case.
  }
}

/**
 Keeps the tail of a child's output under OUTPUT_LIMIT_BYTES.
 */
function keepTail(kept: Buffer, chunk: Buffer): Buffer {
  if (kept.length + chunk.length <= OUTPUT_LIMIT_BYTES) return Buffer.concat([kept, chunk]);
  return Buffer.concat([kept, chunk]).subarray(-OUTPUT_LIMIT_BYTES);
}

/**
 The child environment with the variables of an empty home removed.
 */
function environmentWithEmptyHome(
  home: string,
  runtime: string,
): NodeJS.ProcessEnv {
  const environment: NodeJS.ProcessEnv = { ...process.env };
  for (const name of REMOVED_FOR_EMPTY_HOME) delete environment[name];
  for (const name of Object.keys(environment)) {
    if (name.startsWith(AUDIT_PREFIX)) delete environment[name];
  }
  environment.HOME = home;
  environment.XDG_RUNTIME_DIR = runtime;
  return environment;
}

/**
 The child environment of the ordinary rerun.
 */
function environmentWithOrdinaryHome(): NodeJS.ProcessEnv {
  const environment: NodeJS.ProcessEnv = { ...process.env };
  delete environment[RUNNER_VARIABLE];
  for (const name of Object.keys(environment)) {
    if (name.startsWith(AUDIT_PREFIX)) delete environment[name];
  }
  environment.HOME = ORDINARY_HOME;
  return environment;
}

/**
 Runs one test binary to its end, killing any process it left in its group.
 */
function runChild(
  binary: string,
  args: readonly string[],
  environment: NodeJS.ProcessEnv,
): Promise<ChildAnswer> {
  return new Promise<ChildAnswer>((resolveAnswer) => {
    let settled = false;
    let stdout: Buffer = Buffer.alloc(0);
    let stderr: Buffer = Buffer.alloc(0);
    let exitCode: number | null = null;
    let exitSignal: NodeJS.Signals | null = null;
    let closeTimer: NodeJS.Timeout | undefined;
    let child;
    function finish(answer: ChildAnswer): void {
      if (settled) return;
      settled = true;
      if (closeTimer !== undefined) clearTimeout(closeTimer);
      if (pid !== undefined) activePids.delete(pid);
      resolveAnswer(answer);
    }
    try {
      child = spawn(binary, [...args], {
        cwd: process.cwd(),
        detached: true,
        env: environment,
        stdio: ['ignore', 'pipe', 'pipe'],
      });
    } catch (error: unknown) {
      resolveAnswer({ code: 127, signal: '', stderr: String(error), stdout: '' });
      return;
    }
    const pid: number | undefined = child.pid;
    if (pid !== undefined) activePids.add(pid);
    child.stdout.on('data', (chunk: Buffer) => {
      stdout = keepTail(stdout, chunk);
    });
    child.stderr.on('data', (chunk: Buffer) => {
      stderr = keepTail(stderr, chunk);
    });
    child.on('error', (error: Error) => {
      finish({ code: 127, signal: '', stderr: String(error), stdout: stdout.toString('utf8') });
    });
    child.on('exit', (code: number | null, signal: NodeJS.Signals | null) => {
      exitCode = code;
      exitSignal = signal;
      killGroup(pid);
      closeTimer = setTimeout(() => {
        child.stdout.destroy();
        child.stderr.destroy();
        finish({
          code: exitCode,
          signal: exitSignal ?? '',
          stderr: stderr.toString('utf8'),
          stdout: stdout.toString('utf8'),
        });
      }, 2000);
    });
    child.on('close', (code: number | null, signal: NodeJS.Signals | null) => {
      killGroup(pid);
      finish({
        code: code ?? exitCode,
        signal: signal ?? exitSignal ?? '',
        stderr: stderr.toString('utf8'),
        stdout: stdout.toString('utf8'),
      });
    });
  });
}

/**
 Passes a test-listing invocation straight through to nextest.
 */
function runPassthrough(binary: string, args: readonly string[]): Promise<void> {
  return new Promise<void>((resolveRun) => {
    const child = spawn(binary, [...args], { env: process.env, stdio: 'inherit' });
    child.on('error', () => {
      process.exitCode = 127;
      resolveRun();
    });
    child.on('close', (code: number | null, signal: NodeJS.Signals | null) => {
      process.exitCode = code ?? (signal === null ? 0 : 1);
      resolveRun();
    });
  });
}

/**
 Runs one test with a fresh home, scans it, and reruns a failure with the
 ordinary home.
 */
async function measureOne(binary: string, args: readonly string[]): Promise<void> {
  const testName: string = process.env.NEXTEST_TEST_NAME ?? '';
  const binaryId: string = process.env.NEXTEST_BINARY_ID ?? basename(binary);
  mkdirSync(HOME_ROOT, { mode: 0o755, recursive: true });
  mkdirSync(RUNTIME_ROOT, { mode: 0o755, recursive: true });
  mkdirSync(dirname(RESULTS_PATH), { mode: 0o755, recursive: true });
  const home: string = mkdtempSync(`${HOME_ROOT}/`);
  chmodSync(home, 0o700);
  const runtime: string = mkdtempSync(`${RUNTIME_ROOT}/`);
  chmodSync(runtime, 0o700);
  const empty: ChildAnswer = await runChild(
    binary,
    args,
    environmentWithEmptyHome(home, runtime),
  );
  const homeLeftovers: Leftovers = scanFolder(home);
  const runtimeLeftovers: Leftovers = scanFolder(runtime);
  const passed: boolean = empty.code === 0 && empty.signal === '';
  const pairs: Array<readonly [string, string]> = [
    [home, 'HOME'],
    [runtime, 'XDG_RUNTIME_DIR'],
    [ORDINARY_HOME, 'HOME'],
  ];
  const emptyOutput: string = sanitize(`${empty.stdout}\n${empty.stderr}`, pairs);
  const emptyFirstError: string = passed ? '' : firstErrorText(emptyOutput);
  let ordinaryPassed: boolean | null = null;
  let ordinaryCode: number | null = null;
  let ordinarySignal = '';
  let ordinaryFirstError = '';
  if (!passed) {
    const ordinary: ChildAnswer = await runChild(
      binary,
      args,
      environmentWithOrdinaryHome(),
    );
    ordinaryCode = ordinary.code;
    ordinarySignal = ordinary.signal;
    ordinaryPassed = ordinary.code === 0 && ordinary.signal === '';
    if (!ordinaryPassed) {
      ordinaryFirstError = firstErrorText(
        sanitize(`${ordinary.stdout}\n${ordinary.stderr}`, pairs),
      );
    }
  }
  const record = {
    binaryId,
    emptyCode: empty.code,
    emptyFirstError,
    emptyPassed: passed,
    emptySignal: empty.signal,
    home: homeLeftovers,
    ordinaryCode,
    ordinaryFirstError,
    ordinaryPassed,
    ordinarySignal,
    runtime: runtimeLeftovers,
    testName,
  };
  appendFileSync(RESULTS_PATH, `${JSON.stringify(record)}\n`, 'utf8');
  if (!passed) {
    if (empty.stdout !== '') process.stdout.write(`${empty.stdout}\n`);
    if (empty.stderr !== '') process.stderr.write(`${empty.stderr}\n`);
    process.exitCode = 1;
  } else {
    process.exitCode = 0;
  }
}

process.on('SIGTERM', () => {
  for (const pid of activePids) killGroup(pid);
  process.exitCode = 1;
  process.exit(1);
});
process.on('SIGINT', () => {
  for (const pid of activePids) killGroup(pid);
  process.exitCode = 1;
  process.exit(1);
});

const binary: string | undefined = process.argv[2];
if (binary === undefined || !existsSync(binary)) {
  process.stderr.write('runner: a test binary is required\n');
  process.exitCode = 2;
} else {
  const rest: string[] = process.argv.slice(3);
  if (isListingInvocation(rest)) await runPassthrough(binary, rest);
  else await measureOne(binary, rest);
}
