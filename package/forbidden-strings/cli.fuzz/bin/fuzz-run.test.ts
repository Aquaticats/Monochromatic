// Checks that a fuzz run works on its own copy and never changes the sidecar's tracked corpus.
// What: a stand-in cargo writes and removes corpus files in every corpus dir it is given.
// Why: libFuzzer changes corpus files, so a run whose corpus is inside the checkout changes files Pants lists.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { delimiter, join, resolve, sep } from 'node:path';
import { test } from 'node:test';

const PACKAGE_ROOT = resolve(import.meta.dirname, '..');
const FIXTURE_TARGET = 'fuzz_cache_envelope';
const GITKEEP = '.gitkeep';
const RUNNER = resolve(import.meta.dirname, 'fuzz-run.ts');

type Entry = readonly [string, string];

function snapshot(root: string): readonly Entry[] {
  const entries: Entry[] = [];
  function walk(directory: string, prefix: string): void {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const path = join(directory, entry.name);
      const relative = prefix === '' ? entry.name : `${prefix}/${entry.name}`;
      if (entry.isDirectory()) {
        entries.push([`d ${relative}`, '']);
        walk(path, relative);
      }
      else entries.push([`f ${relative}`, readFileSync(path).toString('base64')]);
    }
  }
  walk(root, '');
  return entries.sort((left, right) => left[0].localeCompare(right[0]));
}

function fakeCargoSource(): string {
  return `#!${process.execPath}
const { appendFileSync, existsSync, mkdirSync, readdirSync, rmSync, statSync, writeFileSync } = require('node:fs');
const { join } = require('node:path');
const args = process.argv.slice(2);
if (args[0] === 'fuzz' && args[1] === 'list') {
  process.stdout.write('${FIXTURE_TARGET}\\n');
  process.exit(0);
}
if (args[0] === 'fuzz' && args[1] === 'run') {
  // cargo-fuzz creates ./artifacts/<target>/ in the fuzz directory before it starts libFuzzer.
  const fuzzDirectoryAt = args.indexOf('--fuzz-dir');
  const target = fuzzDirectoryAt === -1 ? '' : (args[fuzzDirectoryAt + 2] ?? '');
  if (target !== '') mkdirSync(join(process.cwd(), 'artifacts', target), { recursive: true });
}
const separator = args.indexOf('--');
const targetAt = args.indexOf('--target');
const inputs = separator === -1 || targetAt === -1 ? [] : args.slice(targetAt + 2, separator);
const record = { args, inputs: [], before: {} };
for (const input of inputs) {
  record.inputs.push(input);
  if (existsSync(input) && statSync(input).isDirectory()) {
    record.before[input] = readdirSync(input);
    writeFileSync(join(input, 'fake-discovery'), 'discovery');
    if (existsSync(join(input, 'seed-existing'))) rmSync(join(input, 'seed-existing'));
  }
}
appendFileSync(process.env.FAKE_CARGO_LOG, JSON.stringify(record) + '\\n');
`;
}

function makeFixture(): {
  readonly root: string;
  readonly workspace: string;
  readonly home: string;
  readonly programs: string;
  readonly log: string;
  readonly before: readonly Entry[];
  readonly dispose: () => void;
} {
  const scratch = join(import.meta.dirname, '..', 'target', 'test-scratch');
  mkdirSync(scratch, { recursive: true });
  const root = mkdtempSync(join(scratch, 'fuzz-run-'));
  const workspace = join(root, 'workspace');
  const home = join(root, 'home');
  const programs = join(root, 'programs');
  const log = join(root, 'cargo.jsonl');
  mkdirSync(join(workspace, 'seed', FIXTURE_TARGET), { recursive: true });
  mkdirSync(home, { recursive: true });
  mkdirSync(programs, { recursive: true });
  writeFileSync(join(programs, 'package.json'), '{"type":"commonjs"}\n');
  writeFileSync(join(workspace, 'seed', FIXTURE_TARGET, 'seed-existing'), 'seed-bytes');
  // The checkout holds the committed artifact directory when the package tracks one.
  const committedArtifactDirectory = join(PACKAGE_ROOT, 'artifacts', FIXTURE_TARGET);
  if (existsSync(join(committedArtifactDirectory, GITKEEP))) {
    mkdirSync(join(workspace, 'artifacts', FIXTURE_TARGET), { recursive: true });
    copyFileSync(
      join(committedArtifactDirectory, GITKEEP),
      join(workspace, 'artifacts', FIXTURE_TARGET, GITKEEP),
    );
  }
  const cargo = join(programs, 'cargo');
  writeFileSync(cargo, fakeCargoSource());
  chmodSync(cargo, 0o755);
  writeFileSync(log, '');
  const before = snapshot(workspace);
  return {
    root,
    workspace,
    home,
    programs,
    log,
    before,
    dispose: () => {
      rmSync(root, { recursive: true, force: true });
    },
  };
}

function runRunner(
  fixture: ReturnType<typeof makeFixture>,
  buildArgs: readonly string[],
  extraEnv: Readonly<Record<string, string>> = {},
) {
  const env: Record<string, string> = {};
  for (const [key, value] of Object.entries({ ...process.env, ...extraEnv })) {
    if (value !== undefined) env[key] = value;
  }
  delete env.usage_target;
  delete env.usage_args_json;
  env.HOME = fixture.home;
  env.PATH = `${fixture.programs}${delimiter}${process.env.PATH ?? ''}`;
  env.FAKE_CARGO_LOG = fixture.log;
  Object.assign(env, extraEnv);
  return spawnSync(process.execPath, [RUNNER, ...buildArgs], {
    cwd: fixture.workspace,
    env,
    encoding: 'utf8',
  });
}

function recordsOf(fixture: ReturnType<typeof makeFixture>): readonly {
  readonly args: readonly string[];
  readonly inputs: readonly string[];
  readonly before: Readonly<Record<string, readonly string[]>>;
}[] {
  return readFileSync(fixture.log, 'utf8')
    .split('\n')
    .filter((line) => line !== '')
    .map((line) => JSON.parse(line) as {
      readonly args: readonly string[];
      readonly inputs: readonly string[];
      readonly before: Readonly<Record<string, readonly string[]>>;
    });
}

function assertOwnCopy(fixture: ReturnType<typeof makeFixture>): void {
  assert.deepEqual(snapshot(fixture.workspace), fixture.before);
  const records = recordsOf(fixture);
  assert.equal(records.length, 1);
  const record = records[0];
  assert.ok(record !== undefined);
  assert.equal(record.inputs.length, 1);
  const [input] = record.inputs;
  assert.ok(input !== undefined);
  const absolute = resolve(fixture.workspace, input);
  assert.ok(!absolute.startsWith(`${resolve(fixture.workspace)}${sep}`));
  assert.ok(absolute.startsWith(`${resolve(fixture.home)}${sep}`));
  assert.deepEqual(record.before[input], ['seed-existing']);
  assert.equal(existsSync(absolute), false);
  assert.ok(!existsSync(join(fixture.workspace, 'corpus')));
}

void test('smoke writes its fuzzer output into its own work copy and leaves the package tree unchanged', () => {
  const fixture = makeFixture();
  try {
    const result = runRunner(fixture, ['smoke']);
    assert.equal(result.status, 0, result.stderr);
    assertOwnCopy(fixture);
  }
  finally {
    fixture.dispose();
  }
});

void test('run writes its fuzzer output into its own work copy and leaves the package tree unchanged', () => {
  const fixture = makeFixture();
  try {
    const result = runRunner(
      fixture,
      ['run'],
      { usage_target: FIXTURE_TARGET, usage_args_json: '["-max_total_time=1"]' },
    );
    assert.equal(result.status, 0, result.stderr);
    assertOwnCopy(fixture);
  }
  finally {
    fixture.dispose();
  }
});

void test('run replays a named input without creating a corpus directory', () => {
  const fixture = makeFixture();
  try {
    mkdirSync(join(fixture.workspace, 'artifacts', FIXTURE_TARGET), { recursive: true });
    const replay = join(fixture.workspace, 'artifacts', FIXTURE_TARGET, 'crash-sample');
    writeFileSync(replay, 'replay-bytes');
    const before = snapshot(fixture.workspace);
    const result = runRunner(
      fixture,
      ['run'],
      { usage_target: FIXTURE_TARGET, usage_args_json: `["artifacts/${FIXTURE_TARGET}/crash-sample"]` },
    );
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(snapshot(fixture.workspace), before);
    const record = recordsOf(fixture)[0];
    assert.deepEqual(record?.inputs, [`artifacts/${FIXTURE_TARGET}/crash-sample`]);
  }
  finally {
    fixture.dispose();
  }
});

void test('every fuzz target has its cargo-fuzz artifact directory committed', () => {
  const targets = readdirSync(join(PACKAGE_ROOT, 'fuzz_targets'))
    .filter((name) => name.endsWith('.rs'))
    .map((name) => name.slice(0, -'.rs'.length));
  assert.ok(targets.length > 0);
  const missing = targets.filter((target) => !existsSync(join(PACKAGE_ROOT, 'artifacts', target, GITKEEP)));
  assert.deepEqual(
    missing,
    [],
    `each target needs artifacts/<target>/${GITKEEP} so cargo-fuzz creates no new directory in the checkout`,
  );
});
