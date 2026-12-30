#!/usr/bin/env node
/// <reference types="node" />

/**
 Runs a named list of unit test files with a fresh short home and a fresh short
 runtime folder, scans each home for leftovers, then runs every file that failed
 once more with the machine's ordinary home.
 */

import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { appendFileSync, existsSync } from 'node:fs';
import { lstat, mkdir, readdir, readFile, writeFile } from 'node:fs/promises';
import { availableParallelism, homedir, hostname, networkInterfaces } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const DEFAULT_LIMIT_MILLISECONDS = 600_000;
const OUTPUT_TAIL_CHARACTERS = 65_536;
const SCRATCH_RELATIVE = '.cache/monochromatic-dev/test-scratch';
const REMOVED_FOR_EMPTY_HOME = [
  'XDG_CACHE_HOME',
  'XDG_CONFIG_HOME',
  'XDG_DATA_HOME',
  'XDG_STATE_HOME',
  'DBUS_SESSION_BUS_ADDRESS',
  'MONOCHROMATIC_TEST_SCRATCH',
  'XDG_RUNTIME_DIR',
];

const runState = {
  stopping: false,
  activePids: new Set(),
};

function parseListArgument(value) {
  return { value };
}

function optionsOf(argumentsList) {
  let root = process.cwd();
  let base = join(homedir(), 'temp', 'agent', 'home-writes-short');
  let output = '';
  let lines = '';
  let list = '';
  let buildTargetsList = '';
  let shortHomeRoot = '/h';
  let shortRuntimeRoot = '/r';
  let build = false;
  let installWorkspace = false;
  const workersOverride = [];
  let limitMilliseconds = DEFAULT_LIMIT_MILLISECONDS;
  for (let index = 0; index < argumentsList.length; index += 1) {
    const argument = argumentsList[index];
    const next = argumentsList[index + 1];
    if (argument === '--root') {
      if (next === undefined) throw new Error('--root needs a folder');
      root = resolve(next);
      index += 1;
    } else if (argument === '--base') {
      if (next === undefined) throw new Error('--base needs a folder');
      base = resolve(next);
      index += 1;
    } else if (argument === '--output') {
      if (next === undefined) throw new Error('--output needs a file name');
      output = resolve(next);
      index += 1;
    } else if (argument === '--lines') {
      if (next === undefined) throw new Error('--lines needs a file name');
      lines = resolve(next);
      index += 1;
    } else if (argument === '--list') {
      if (next === undefined) throw new Error('--list needs a file name');
      list = resolve(next);
      index += 1;
    } else if (argument === '--build-targets-list') {
      if (next === undefined) throw new Error('--build-targets-list needs a file name');
      buildTargetsList = resolve(next);
      index += 1;
    } else if (argument === '--short-home-root') {
      if (next === undefined) throw new Error('--short-home-root needs a folder');
      shortHomeRoot = resolve(next);
      index += 1;
    } else if (argument === '--short-runtime-root') {
      if (next === undefined) throw new Error('--short-runtime-root needs a folder');
      shortRuntimeRoot = resolve(next);
      index += 1;
    } else if (argument === '--workers') {
      if (next === undefined) throw new Error('--workers needs a count');
      workersOverride.push(Number(next));
      index += 1;
    } else if (argument === '--limit-milliseconds') {
      if (next === undefined) throw new Error('--limit-milliseconds needs a count');
      limitMilliseconds = Number(next);
      index += 1;
    } else if (argument === '--build') {
      build = true;
    } else if (argument === '--install-workspace') {
      installWorkspace = true;
    } else {
      throw new Error(`unknown argument: ${argument}`);
    }
  }
  if (list === '') throw new Error('--list is required');
  return {
    base,
    build,
    buildTargetsList,
    installWorkspace,
    limitMilliseconds,
    lines: lines === '' ? join(base, 'result-lines.jsonl') : lines,
    list,
    output: output === '' ? join(base, 'results.json') : output,
    root,
    shortHomeRoot,
    shortRuntimeRoot,
    workers: workersOverride[0] ?? Math.min(availableParallelism(), 8),
  };
}

async function closeOf(child) {
  const closed = await once(child, 'close');
  const [code, signal] = closed;
  return {
    code: typeof code === 'number' ? code : -1,
    signal: typeof signal === 'string' ? signal : '',
  };
}

async function runProgram({ program, argumentsList, cwd }) {
  const child = spawn(program, [...argumentsList], {
    cwd,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  const stdoutChunks = [];
  const stderrChunks = [];
  child.stdout.on('data', function keep(chunk) { stdoutChunks.push(chunk); });
  child.stderr.on('data', function keep(chunk) { stderrChunks.push(chunk); });
  const { code } = await closeOf(child);
  return {
    status: code === -1 ? 1 : code,
    stderr: Buffer.concat(stderrChunks).toString('utf8'),
    stdout: Buffer.concat(stdoutChunks).toString('utf8'),
  };
}

function sanitizerFor() {
  const pairs = [];
  if (homedir() !== '') pairs.push({ text: homedir(), replacement: 'HOME' });
  const machineHostname = hostname();
  if (machineHostname !== '') pairs.push({ text: machineHostname, replacement: 'HOST' });
  const shortHostname = machineHostname.split('.')[0] ?? '';
  if (shortHostname !== '' && shortHostname !== machineHostname) {
    pairs.push({ text: shortHostname, replacement: 'HOST' });
  }
  for (const entries of Object.values(networkInterfaces())) {
    if (entries === undefined) continue;
    for (const entry of entries) {
      if (!entry.internal && entry.address !== '') {
        pairs.push({ text: entry.address, replacement: 'ADDRESS' });
      }
    }
  }
  const ordered = pairs.sort(function longerFirst(left, right) { return right.text.length - left.text.length; });
  return function sanitize(text) {
    let result = text;
    for (const pair of ordered) result = result.replaceAll(pair.text, pair.replacement);
    return result;
  };
}

function nearestPackageRoot({ file, fallback }) {
  let current = dirname(resolve(file));
  while (current !== dirname(current)) {
    if (existsSync(join(current, 'BUILD'))) return current;
    current = dirname(current);
  }
  return fallback;
}

async function packageFoldersByName(root) {
  const packages = new Map();
  const categories = await readdir(join(root, 'package'), { withFileTypes: true });
  for (const category of categories) {
    if (!category.isDirectory()) continue;
    const entries = await readdir(join(root, 'package', category.name), { withFileTypes: true });
    for (const entry of entries) {
      if (!entry.isDirectory()) continue;
      const folder = `package/${category.name}/${entry.name}`;
      const manifestPath = join(root, folder, 'package.json');
      if (!existsSync(manifestPath)) continue;
      const manifest = JSON.parse(await readFile(manifestPath, 'utf8'));
      if (manifest.name !== undefined) packages.set(manifest.name, folder);
    }
  }
  return packages;
}

const IMPORT_SPECIFIER_PATTERN = /(?:from\s+|import\s*\(\s*|require\s*\(\s*|URL\s*\(\s*|dirname,\s*)['"]([^'"\n]+)['"]/gu;
const RELATIVE_DIST_SPECIFIER_PATTERN = /['"]((?:\.\.?\/)+[^'"\n]*dist\/[^'"\n]*)['"]/gu;

function addPackageOfDistPath({ resolvedPath, root, packagesNeeded }) {
  const pathFromRoot = resolve(resolvedPath).slice(root.length + 1).split('\\').join('/');
  if (pathFromRoot.startsWith('..')) return;
  const segments = pathFromRoot.split('/');
  if (segments[0] === 'package' && segments.length >= 4 && segments[3] === 'dist') {
    packagesNeeded.add(segments.slice(0, 3).join('/'));
  }
}

async function buildTargetsFor({ options, selected }) {
  const packageFolders = await packageFoldersByName(options.root);
  const packageNames = [...packageFolders.keys()].sort(function longerFirst(left, right) { return right.length - left.length; });
  const needed = new Set();
  for (const entry of selected) {
    const text = await readFile(join(options.root, entry.file), 'utf8');
    for (const match of text.matchAll(IMPORT_SPECIFIER_PATTERN)) {
      const specifier = match[1];
      if (specifier === undefined) continue;
      if (specifier.startsWith('@monochromatic-dev/')) {
        const packageName = packageNames.find(function matchesPackage(name) {
          return specifier === name || specifier.startsWith(`${name}/`);
        });
        if (packageName === undefined) continue;
        const subpath = specifier.slice(packageName.length);
        if (subpath === '/ts' || subpath.startsWith('/ts/')) continue;
        const folder = packageFolders.get(packageName);
        if (folder !== undefined) needed.add(folder);
        continue;
      }
      if (specifier.startsWith('.')) {
        addPackageOfDistPath({
          packagesNeeded: needed,
          resolvedPath: resolve(options.root, dirname(entry.file), specifier),
          root: options.root,
        });
      }
    }
    for (const match of text.matchAll(RELATIVE_DIST_SPECIFIER_PATTERN)) {
      const specifier = match[1];
      if (specifier !== undefined) {
        addPackageOfDistPath({
          packagesNeeded: needed,
          resolvedPath: resolve(options.root, dirname(entry.file), specifier),
          root: options.root,
        });
      }
    }
  }
  const targets = [];
  for (const folder of [...needed].sort()) {
    const buildPath = join(options.root, folder, 'BUILD');
    if (!existsSync(buildPath)) continue;
    const buildText = await readFile(buildPath, 'utf8');
    if (/^\s*name="build\.js",$/mu.test(buildText)) targets.push(`//${folder}:build.js`);
    else if (/^\s*name="build",$/mu.test(buildText)) targets.push(`//${folder}:build`);
  }
  return targets;
}

async function buildPackagesFor({ options, selected }) {
  const targets = options.buildTargetsList !== ''
    ? JSON.parse(await readFile(options.buildTargetsList, 'utf8'))
    : await buildTargetsFor({ options, selected });
  if (targets.length === 0) return targets;
  console.log(`build: pants targets=${String(targets.length)}`);
  const child = spawn('pants', ['--no-pantsd', 'export-codegen', ...targets], {
    cwd: options.root,
    stdio: 'inherit',
  });
  const { code } = await closeOf(child);
  if (code !== 0) throw new Error(`pants build failed with status ${String(code)}`);
  return targets;
}

async function installWorkspaceDependencies(root) {
  console.log('install: pnpm install --frozen-lockfile');
  const child = spawn('pnpm', [
    'install',
    '--frozen-lockfile',
    '--os=linux',
    `--cpu=${process.arch === 'arm64' ? 'arm64' : 'x64'}`,
    '--libc=glibc',
  ], {
    cwd: root,
    stdio: 'inherit',
  });
  const { code } = await closeOf(child);
  if (code !== 0) throw new Error(`pnpm install failed with status ${String(code)}`);
}

async function leftoverEntriesOf({ root, prefix = '' }) {
  let names;
  try {
    names = await readdir(root, { withFileTypes: true });
  } catch (error) {
    if (error.code === 'ENOENT') return [];
    throw error;
  }
  const entries = [];
  for (const entry of [...names].sort(function byName(left, right) { return left.name.localeCompare(right.name); })) {
    const relativePath = prefix === '' ? entry.name : `${prefix}/${entry.name}`;
    const absolute = join(root, entry.name);
    if (entry.isDirectory()) {
      const children = await leftoverEntriesOf({ prefix: relativePath, root: absolute });
      if (children.length === 0) entries.push({ kind: 'dir', path: relativePath, size: 0 });
      else entries.push(...children);
    } else if (entry.isSymbolicLink()) {
      entries.push({ kind: 'symlink', path: relativePath, size: 0 });
    } else {
      const metadata = await lstat(absolute);
      entries.push({ kind: entry.isFile() ? 'file' : 'other', path: relativePath, size: metadata.size });
    }
  }
  return entries;
}

function totalBytesOf(entries) {
  return entries.reduce(function addSize(sum, entry) { return sum + entry.size; }, 0);
}

async function homeLeftoversOf(home) {
  const all = await leftoverEntriesOf({ root: home });
  const scratchPrefix = `${SCRATCH_RELATIVE}/`;
  const scratchEntries = all
    .filter(function underScratch(entry) {
      return entry.path === SCRATCH_RELATIVE || entry.path.startsWith(scratchPrefix);
    })
    .map(function withHomePrefix(entry) { return { ...entry, path: `HOME/${entry.path}` }; });
  const outsideEntries = all
    .filter(function outsideScratch(entry) {
      return entry.path !== SCRATCH_RELATIVE && !entry.path.startsWith(scratchPrefix);
    })
    .map(function withHomePrefix(entry) { return { ...entry, path: `HOME/${entry.path}` }; });
  return {
    outsideEntries,
    outsideEntryCount: outsideEntries.length,
    outsideTotalBytes: totalBytesOf(outsideEntries),
    scratchEntries,
    scratchEntryCount: scratchEntries.length,
    scratchTotalBytes: totalBytesOf(scratchEntries),
  };
}

function killGroup(pid) {
  if (pid === undefined) return;
  try {
    process.kill(-pid, 'SIGKILL');
  } catch (error) {
    if (error.code !== 'ESRCH') console.error(`could not kill test process group ${String(pid)}: ${String(error)}`);
  }
}

function firstErrorLineOf(output) {
  const lines = output.split('\n').map(function trimLine(line) { return line.trim(); }).filter(function notEmpty(line) { return line !== ''; });
  const routine = /^\[(?:info|warn|debug|trace|PASS)\]/u;
  const directError = lines.find(function directLine(line) {
    return !routine.test(line) && /^(?:[A-Za-z]*Error\b|Error:|ERR_[A-Z0-9_]+|\[error\]|\[FAIL\])/iu.test(line);
  });
  if (directError !== undefined) return directError;
  const anyError = lines.find(function errorLine(line) {
    return !routine.test(line) && /\b(?:error|ERR_[A-Z0-9_]+|failed|FAIL)\b/iu.test(line);
  });
  if (anyError !== undefined) return anyError;
  const firstContent = lines.find(function contentLine(line) { return !routine.test(line); });
  return firstContent ?? lines.at(-1) ?? '';
}

async function runTestProcess({ file, root, env, limitMilliseconds }) {
  const absolute = resolve(root, file);
  const cwd = nearestPackageRoot({ fallback: root, file: absolute });
  const preload = pathToFileURL(join(root, 'package/test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts')).href;
  const startedAt = performance.now();
  const child = spawn(process.execPath, [`--import=${preload}`, absolute], {
    cwd,
    detached: true,
    env,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  if (child.pid !== undefined) {
    runState.activePids.add(child.pid);
    if (runState.stopping) killGroup(child.pid);
  }
  let output = '';
  function append(chunk) {
    output += chunk.toString('utf8');
    if (output.length > OUTPUT_TAIL_CHARACTERS) output = output.slice(-OUTPUT_TAIL_CHARACTERS);
  }
  child.stdout.on('data', append);
  child.stderr.on('data', append);
  let timedOut = false;
  const timer = setTimeout(function atLimit() {
    timedOut = true;
    killGroup(child.pid);
  }, limitMilliseconds);
  const { code, signal } = await closeOf(child);
  clearTimeout(timer);
  killGroup(child.pid);
  if (child.pid !== undefined) runState.activePids.delete(child.pid);
  return {
    durationMilliseconds: Math.round(performance.now() - startedAt),
    exitCode: code,
    outputTail: output,
    signal,
    timedOut,
  };
}

function environmentWithout({ environment, removed }) {
  const copy = { ...environment };
  for (const name of removed) Reflect.deleteProperty(copy, name);
  return copy;
}

function appendResultLine({ linesPath, line }) {
  appendFileSync(linesPath, `${JSON.stringify(line)}\n`, 'utf8');
}

function stopOnSignal() {
  if (runState.stopping) return;
  runState.stopping = true;
  for (const pid of runState.activePids) killGroup(pid);
}

async function runShortPass({ options, entries, sanitize, linesPath }) {
  const results = new Map();
  let next = 0;
  let completed = 0;
  async function worker() {
    while (!runState.stopping && next < entries.length) {
      const index = next;
      next += 1;
      const entry = entries[index];
      if (entry === undefined) continue;
      const home = join(options.shortHomeRoot, entry.id);
      const runtime = join(options.shortRuntimeRoot, entry.id);
      const logFolder = join(options.base, 'logs', 'short', entry.id);
      await mkdir(home, { mode: 0o700 });
      await mkdir(runtime, { mode: 0o700 });
      await mkdir(logFolder, { mode: 0o700, recursive: true });
      const env = environmentWithout({ environment: process.env, removed: REMOVED_FOR_EMPTY_HOME });
      env.HOME = home;
      env.XDG_RUNTIME_DIR = runtime;
      env.MONOCHROMATIC_LOG_DIRECTORY = logFolder;
      const run = await runTestProcess({
        env,
        file: entry.file,
        limitMilliseconds: options.limitMilliseconds,
        root: options.root,
      });
      const passed = run.exitCode === 0 && !run.timedOut;
      const outputTail = passed ? '' : sanitize(run.outputTail);
      const leftovers = await homeLeftoversOf(home);
      const runtimeEntries = (await leftoverEntriesOf({ root: runtime }))
        .map(function prefix(entry) { return { ...entry, path: `XDG_RUNTIME_DIR/${entry.path}` }; });
      const result = {
        control: entry.control === true,
        durationMilliseconds: run.durationMilliseconds,
        exitCode: run.exitCode,
        file: entry.file,
        id: entry.id,
        leftovers,
        outputTail,
        passed,
        runtimeEntries,
        signal: run.signal,
        timedOut: run.timedOut,
      };
      results.set(index, result);
      completed += 1;
      appendResultLine({
        linesPath,
        line: {
          pass: 1,
          file: entry.file,
          id: entry.id,
          control: entry.control === true,
          passed,
          exitCode: run.exitCode,
          signal: run.signal,
          timedOut: run.timedOut,
          durationMilliseconds: run.durationMilliseconds,
          wroteHome: leftovers.outsideEntries,
          wroteHomeCount: leftovers.outsideEntryCount,
          wroteHomeTotalBytes: leftovers.outsideTotalBytes,
          scratchEntryCount: leftovers.scratchEntryCount,
          scratchTotalBytes: leftovers.scratchTotalBytes,
          scratchEntries: leftovers.scratchEntries,
          runtimeEntries,
          firstErrorLine: passed ? '' : sanitize(firstErrorLineOf(run.outputTail)),
        },
      });
      const writesHome = leftovers.outsideEntryCount > 0 || leftovers.scratchEntryCount > 0;
      const runtimeWrites = runtimeEntries.length > 0;
      console.log(
        `short ${String(completed)}/${String(entries.length)} ${passed ? 'PASS' : 'FAIL'} `
          + `${writesHome ? `WRITES(out=${String(leftovers.outsideEntryCount)},scratch=${String(leftovers.scratchEntryCount)})` : 'nowrite'} `
          + `${runtimeWrites ? `RUNTIME(${String(runtimeEntries.length)})` : ''} ${entry.file}`,
      );
    }
  }
  await Promise.all(Array.from({ length: options.workers }, worker));
  const ordered = [];
  for (const [index, result] of results) ordered.push({ index, result });
  ordered.sort(function byIndex(left, right) { return left.index - right.index; });
  return ordered.map(function resultOf(entry) { return entry.result; });
}

async function runOrdinaryPass({ options, failures, sanitize, linesPath }) {
  const results = new Map();
  let next = 0;
  let completed = 0;
  async function worker() {
    while (!runState.stopping && next < failures.length) {
      const index = next;
      next += 1;
      const failure = failures[index];
      if (failure === undefined) continue;
      const logFolder = join(options.base, 'logs', 'ordinary', failure.id);
      await mkdir(logFolder, { mode: 0o700, recursive: true });
      const env = { ...process.env };
      env.MONOCHROMATIC_LOG_DIRECTORY = logFolder;
      const run = await runTestProcess({
        env,
        file: failure.file,
        limitMilliseconds: options.limitMilliseconds,
        root: options.root,
      });
      const passed = run.exitCode === 0 && !run.timedOut;
      const outputTail = passed ? '' : sanitize(run.outputTail);
      const result = {
        durationMilliseconds: run.durationMilliseconds,
        exitCode: run.exitCode,
        file: failure.file,
        id: failure.id,
        outputTail,
        passed,
        signal: run.signal,
        timedOut: run.timedOut,
      };
      results.set(index, result);
      completed += 1;
      appendResultLine({
        linesPath,
        line: {
          pass: 2,
          file: failure.file,
          id: failure.id,
          passed,
          exitCode: run.exitCode,
          signal: run.signal,
          timedOut: run.timedOut,
          durationMilliseconds: run.durationMilliseconds,
          firstErrorLine: passed ? '' : sanitize(firstErrorLineOf(run.outputTail)),
        },
      });
      console.log(`ordinary ${String(completed)}/${String(failures.length)} ${passed ? 'PASS' : 'FAIL'} ${failure.file}`);
    }
  }
  await Promise.all(Array.from({ length: options.workers }, worker));
  const ordered = [];
  for (const [index, result] of results) ordered.push({ index, result });
  ordered.sort(function byIndex(left, right) { return left.index - right.index; });
  return ordered.map(function resultOf(entry) { return entry.result; });
}

async function main() {
  const options = optionsOf(process.argv.slice(2));
  const sanitize = sanitizerFor();
  const commit = await runProgram({
    argumentsList: ['rev-parse', 'HEAD'],
    cwd: options.root,
    program: 'git',
  });
  if (commit.status !== 0) throw new Error(`git rev-parse failed: ${commit.stderr}`);
  const entries = JSON.parse(await readFile(options.list, 'utf8'));
  if (options.installWorkspace) await installWorkspaceDependencies(options.root);
  const buildTargets = options.build ? await buildPackagesFor({ options, selected: entries }) : [];
  await mkdir(options.base, { mode: 0o700, recursive: true });
  await mkdir(options.shortHomeRoot, { mode: 0o755, recursive: true });
  await mkdir(options.shortRuntimeRoot, { mode: 0o755, recursive: true });
  await mkdir(dirname(options.output), { mode: 0o700, recursive: true });
  await mkdir(dirname(options.lines), { mode: 0o700, recursive: true });
  await writeFile(options.lines, '', 'utf8');
  process.on('SIGINT', stopOnSignal);
  process.on('SIGTERM', stopOnSignal);
  process.on('SIGHUP', stopOnSignal);
  const startedAt = new Date().toISOString();
  console.log(`measure: commit=${commit.stdout.trim()} files=${String(entries.length)} workers=${String(options.workers)} base=${options.base} shortHomeRoot=${options.shortHomeRoot} shortRuntimeRoot=${options.shortRuntimeRoot}`);
  const firstPass = await runShortPass({ entries, linesPath: options.lines, options, sanitize });
  const failures = firstPass.filter(function failed(entry) { return !entry.passed; });
  const secondPass = !runState.stopping
    ? await runOrdinaryPass({ failures, linesPath: options.lines, options, sanitize })
    : [];
  const result = {
    buildTargets,
    commit: commit.stdout.trim(),
    endedAt: new Date().toISOString(),
    firstPass,
    limitMilliseconds: options.limitMilliseconds,
    nodeVersion: process.version,
    platform: `${process.platform}-${process.arch}`,
    root: sanitize(options.root),
    secondPass,
    selection: entries,
    shortHomeRoot: options.shortHomeRoot,
    shortRuntimeRoot: options.shortRuntimeRoot,
    startedAt,
    stoppedEarly: runState.stopping,
    workers: options.workers,
  };
  await writeFile(options.output, JSON.stringify(result, null, 2), 'utf8');
  const shortPassed = firstPass.filter(function passed(entry) { return entry.passed; }).length;
  const ordinaryPassed = secondPass.filter(function passed(entry) { return entry.passed; }).length;
  console.log(`summary files=${String(firstPass.length)} shortPassed=${String(shortPassed)} shortFailed=${String(failures.length)} ordinaryPassed=${String(ordinaryPassed)} ordinaryFailed=${String(secondPass.length - ordinaryPassed)} stoppedEarly=${String(runState.stopping)}`);
  if (runState.stopping) process.exitCode = 1;
}

await main();
