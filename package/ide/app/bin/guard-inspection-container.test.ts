/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the podman arguments every guard inspection shares.
// What: the hardware and CPU render choices, the cargo feature only the CPU choice adds, and the path-dependency
// mounts of a crate named by path.
// Why: a guard inspection builds a disposable copy of the package, so the copy needs both the crates its manifest
// names by path and a driver the machine has; a machine without `/dev/dri` must not pass the missing device.
import assert from 'node:assert/strict';
import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync
} from 'node:fs';
import { homedir } from 'node:os';
import {
  join,
  resolve
} from 'node:path';
import { test } from 'node:test';
import type { BoundedContainerLimits } from './run-bounded.ts';
import {
  guardFeatureArguments,
  guardPodmanArguments,
  guardRenderArguments,
  guardRenderModeLine,
  guardRenderModeOf
} from './guard-inspection-container.ts';

const containerLimits: BoundedContainerLimits = {
  limitArguments: ['--cpus=2', '--memory=4g'],
  environmentArguments: ['CARGO_BUILD_JOBS=2', 'RUST_TEST_THREADS=2'],
};
const packageFolder = resolve(import.meta.dirname, '..',);
const source = '/fixture/artifact/package';
const cache = '/fixture/guard-cache';
const cargoHome = 'ide-cargo';

// A fixture repository whose crate names one dependency by a relative path, removed with the test.
const repositoryWithPathDependency = (): string => {
  const root = join(homedir(), 'temp', 'agent',);
  mkdirSync(root, { recursive: true },);
  const repository = mkdtempSync(join(root, 'ide-guard-container-',),);
  mkdirSync(join(repository, 'package', 'app', 'src',), { recursive: true },);
  mkdirSync(join(repository, 'libs', 'dep', 'src',), { recursive: true },);
  writeFileSync(
    join(repository, 'package', 'app', 'Cargo.toml',),
    '[package]\nname = "app"\nversion = "0.1.0"\n\n[dependencies]\ndep = { path = "../../libs/dep" }\n',
  );
  writeFileSync(join(repository, 'package', 'app', 'src', 'lib.rs',), '',);
  writeFileSync(
    join(repository, 'libs', 'dep', 'Cargo.toml',),
    '[package]\nname = "dep"\nversion = "0.1.0"\n',
  );
  writeFileSync(join(repository, 'libs', 'dep', 'src', 'lib.rs',), '',);
  return repository;
};

void test(
  'a machine with a graphics card keeps the hardware device and builds no CPU feature',
  () => {
    const mode = guardRenderModeOf({ hasGraphicsCard: true, needsGraphics: true },);
    assert.equal(mode, 'hardware',);
    const args = guardPodmanArguments({
      source,
      cache,
      cargoHome,
      packageFolder,
      containerLimits,
      renderMode: mode,
      command: ['cargo', 'nextest', 'run', '--bin', 'monochromatic-ide',],
    },);
    assert.ok(args.includes('--device',),);
    assert.equal(args[args.indexOf('--device',) + 1], '/dev/dri',);
    assert.ok(args.includes('VK_DRIVER_FILES=/usr/share/vulkan/icd.d/radeon_icd.json',),);
    assert.ok(!args.some(
      function namesCpuDriver(argument: string) {
        return argument.includes('lvp_icd',);
      },
    ),);
    assert.deepEqual(guardFeatureArguments(mode,), [],);
    assert.deepEqual(
      guardRenderArguments(mode,),
      ['--device', '/dev/dri', '--env', 'VK_DRIVER_FILES=/usr/share/vulkan/icd.d/radeon_icd.json',],
    );
    assert.ok(guardRenderModeLine(mode,).includes('hardware',),);
  }
);

void test(
  'a machine without a graphics card passes Mesa CPU Vulkan and the test feature, never /dev/dri',
  () => {
    const mode = guardRenderModeOf({ hasGraphicsCard: false, needsGraphics: true },);
    assert.equal(mode, 'cpu-vulkan-for-tests',);
    const featureArguments = guardFeatureArguments(mode,);
    assert.deepEqual(featureArguments, ['--features', 'cpu-vulkan-for-tests',],);
    const args = guardPodmanArguments({
      source,
      cache,
      cargoHome,
      packageFolder,
      containerLimits,
      renderMode: mode,
      command: ['cargo', 'nextest', 'run', ...featureArguments, '--bin', 'monochromatic-ide',],
    },);
    assert.ok(!args.includes('--device',),);
    assert.ok(!args.includes('/dev/dri',),);
    assert.ok(args.includes('VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json',),);
    assert.ok(args.slice(args.indexOf('localhost/monochromatic/ide',)).includes('cpu-vulkan-for-tests',),);
    assert.ok(guardRenderModeLine(mode,).includes('cpu-vulkan-for-tests',),);
  }
);

void test(
  'the environment forces the CPU Vulkan adapter over a graphics card',
  () => {
    const previous = process.env.MONOCHROMATIC_GUARD_RENDER_MODE;
    process.env.MONOCHROMATIC_GUARD_RENDER_MODE = 'cpu-vulkan-for-tests';
    {
      using _finallyCleanup = {
        [Symbol.dispose](): void {
          if (previous === undefined) delete process.env.MONOCHROMATIC_GUARD_RENDER_MODE;
          else process.env.MONOCHROMATIC_GUARD_RENDER_MODE = previous;
        }
      };
      const mode = guardRenderModeOf({ hasGraphicsCard: true, needsGraphics: true },);
      assert.equal(mode, 'cpu-vulkan-for-tests',);
    }
  }
);

void test(
  'a guard inspection with no window test passes no render driver or feature',
  () => {
    const mode = guardRenderModeOf({ hasGraphicsCard: true, needsGraphics: false },);
    assert.equal(mode, 'none',);
    assert.deepEqual(guardRenderArguments(mode,), [],);
    assert.deepEqual(guardFeatureArguments(mode,), [],);
    const args = guardPodmanArguments({
      source,
      cache,
      cargoHome,
      packageFolder,
      containerLimits,
      renderMode: mode,
      command: ['cargo', 'test',],
    },);
    assert.ok(!args.includes('--device',),);
    assert.ok(!args.some(
      function namesDriver(argument: string) {
        return argument.startsWith('VK_DRIVER_FILES=',);
      },
    ),);
    assert.ok(!args.includes('SLINT_EMIT_DEBUG_INFO=1',),);
  }
);

void test(
  'the container mounts a crate its manifest names by path at the place the copy reads',
  () => {
    const repository = repositoryWithPathDependency();
    {
      using _finallyCleanup = {
        [Symbol.dispose](): void {
          rmSync(repository, { recursive: true, force: true },);
        }
      };
      const args = guardPodmanArguments({
        source,
        cache,
        cargoHome,
        packageFolder: join(repository, 'package', 'app',),
        repositoryRoot: repository,
        containerLimits,
        renderMode: 'none',
        command: ['cargo', 'test',],
      },);
      assert.ok(args.includes(`${source}:/work`,),);
      assert.ok(args.includes(`${cache}:/work/target`,),);
      assert.ok(args.includes(`${cargoHome}:/cargo`,),);
      assert.ok(args.includes(`${join(repository, 'libs', 'dep',)}:/libs/dep:ro`,),);
    }
  }
);

void test(
  'the container mounts both crates the source navigator names by path',
  () => {
    const args = guardPodmanArguments({
      source,
      cache,
      cargoHome,
      packageFolder,
      containerLimits,
      renderMode: 'none',
      command: ['cargo', 'test',],
    },);
    assert.ok(args.includes(
      `${join(packageFolder, '..', '..', 'nested-wayland-session', 'starting-a-program-in-a-test-rust',)}:/nested-wayland-session/starting-a-program-in-a-test-rust:ro`,
    ),);
    assert.ok(args.includes(
      `${join(packageFolder, '..', '..', 'speed-comparison-in-turns', 'core-rust',)}:/speed-comparison-in-turns/core-rust:ro`,
    ),);
  }
);
/* oxlint-enable test-import/require-eventual-artifact */
