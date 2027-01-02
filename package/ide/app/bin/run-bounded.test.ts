/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the bounded podman argv every IDE task hands to podman.
// What: one argv builds from the container bound, the read-only clippy and rustfmt configs, the work directory, and the
// image; the network and gpu switches change exactly their own arguments; a cargo run keeps the bounded argv.
// Why: the argv used to be copied into every task body, so a missing clippy or rustfmt mount or a limit change had to be
// found in thirty-six places, and a missed copy showed up only when a task ran.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { boundedArguments, createRunBounded, type BoundedContainerLimits } from './run-bounded.ts';
import type { ExecFileSyncOptions } from 'node:child_process';

const containerLimits: BoundedContainerLimits = {
  limitArguments: ['--cpus=2', '--memory=4g'],
  environmentArguments: ['CARGO_BUILD_JOBS=2', 'RUST_TEST_THREADS=2'],
};
const rootClippyConfig = '/fixture/clippy.toml';
const rootRustfmtConfig = '/fixture/rustfmt.toml';
const workDirectory = '/fixture/package/ide/app';
const image = 'localhost/monochromatic/ide';
const fixture = { image, containerLimits, rootClippyConfig, rootRustfmtConfig, workDirectory };

void test('the argv carries the mounts, the read-only repository configs, and the bound', () => {
  const args = boundedArguments(fixture);
  assert.ok(args.includes(`${workDirectory}:/work`));
  assert.ok(args.includes('ide-cargo:/cargo'));
  assert.ok(args.includes(`${rootClippyConfig}:/clippy-conf/clippy.toml:ro`));
  assert.ok(args.includes('CLIPPY_CONF_DIR=/clippy-conf'));
  assert.ok(args.includes(`${rootRustfmtConfig}:/rustfmt.toml:ro`));
  assert.ok(!args.includes(`${workDirectory}/rustfmt.toml`));
  assert.equal(args[args.indexOf('--workdir') + 1], '/work');
  assert.ok(args.includes('SLINT_EMIT_DEBUG_INFO=1'));
  assert.ok(args.includes('HELIX_RUNTIME=/work/target/debug/runtime'));
  for (const argument of containerLimits.limitArguments) assert.ok(args.includes(argument));
  for (const argument of containerLimits.environmentArguments) assert.ok(args.includes(argument));
  assert.equal(args.at(-1), image);
});

void test('each work directory has a build folder of its own, and the same one every time', () => {
  /** The build folder one work directory's argv names. */
  const buildFolderOf = (directory: string): string => {
    const found = boundedArguments({ ...fixture, workDirectory: directory })
      .filter((argument) => argument.startsWith('CARGO_BUILD_BUILD_DIR='));
    assert.equal(found.length, 1);
    return String(found[0]);
  };
  const main = buildFolderOf('/checkout/package/ide/app');
  const worktree = buildFolderOf('/checkout/.claude/worktrees/other/package/ide/app');
  assert.notEqual(main, worktree, 'two worktrees would use what the other one built');
  assert.equal(buildFolderOf('/checkout/package/ide/app'), main);
  // The folder stays in the volume, outside the checkout.
  assert.ok(main.startsWith('CARGO_BUILD_BUILD_DIR=/cargo/build/'));
});

void test('a sealed run keeps the network cut, and network or gpu change only their own arguments', () => {
  const sealed = boundedArguments(fixture);
  const networked = boundedArguments({ ...fixture, network: true });
  const gpu = boundedArguments({ ...fixture, gpu: true });
  assert.ok(sealed.includes('--network=none'));
  assert.ok(!networked.includes('--network=none'));
  assert.ok(!sealed.includes('/dev/dri'));
  assert.ok(gpu.includes('/dev/dri'));
  assert.ok(gpu.includes('VK_DRIVER_FILES=/usr/share/vulkan/icd.d/radeon_icd.json'));
  // A gpu run is still sealed: the device arguments do not open the network.
  assert.ok(gpu.includes('--network=none'));
  assert.ok(!boundedArguments({ ...fixture, network: true, gpu: true })?.includes('--network=none'));
});

void test('a bounded run returns the captured output its executor gives', () => {
  const { runCargo } = createRunBounded({
    ...fixture,
    execute: () => 'captured output',
  });
  assert.equal(
    runCargo({ args: ['metadata', '--format-version', '1'], encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }),
    'captured output',
  );
});

void test('a cargo run is the bounded podman command with cargo in front', () => {
  const calls: {
    command: string;
    args: readonly string[];
    options: ExecFileSyncOptions;
  }[] = [];
  const { runCargo } = createRunBounded({
    ...fixture,
    execute: ({ command, args, options }) => {
      calls.push({ command, args, options });
    },
  });
  runCargo({ args: ['build'], network: true });
  assert.equal(calls.length, 1);
  assert.equal(calls[0]?.command, 'podman');
  assert.deepEqual(calls[0]?.args.slice(-2), ['cargo', 'build']);
  assert.ok(!calls[0]?.args.includes('--network=none'));
  assert.deepEqual(calls[0]?.options, { stdio: 'inherit' });
});

// The task declaration beside the module and this test, so the hand-written podman limits are caught there.
const taskFiles = ['BUILD'];

void test('no task declaration writes a container bound by hand', () => {
  for (const file of taskFiles) {
    const text = readFileSync(join(import.meta.dirname, '..', file), 'utf8');
    for (const literal of ['--pids-limit=', '--memory=', '--cpus=', '--ulimit']) {
      assert.ok(!text.includes(literal), `${file} writes ${literal} by hand; the bound comes from bin/container-bounds.ts`);
    }
  }
});

void test('the listview algorithm task runs its controls through the shared bounded runner', () => {
  for (const file of taskFiles) {
    const text = readFileSync(join(import.meta.dirname, '..', file), 'utf8');
    assert.ok(text.includes("createRunBounded"), `${file} names no shared bounded runner`);
    assert.ok(!text.includes('--pids-limit=128'), `${file} keeps the hand-written 128 process cap`);
  }
});

void test('the task declaration gets the bounded runner from bin/run-bounded.ts', () => {
  for (const file of taskFiles) {
    const text = readFileSync(join(import.meta.dirname, '..', file), 'utf8');
    assert.ok(text.includes('createRunBounded'), `${file} does not import createRunBounded`);
    assert.ok(!text.includes('const runBounded ='), `${file} re-declares runBounded`);
    assert.ok(!text.includes('const runCargo ='), `${file} re-declares runCargo`);
  }
});
/* oxlint-enable test-import/require-eventual-artifact */
