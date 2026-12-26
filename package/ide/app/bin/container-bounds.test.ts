/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the container bound that every task and inspection script of the IDE passes to podman.
// What: the default is the share of a given host, rounded down with floors; an override replaces one value, a
// malformed override throws an error naming the variable and the accepted form, and the thread count and job count
// follow the CPU limit.
// Why: a wrong bound either starves a build (an out-of-memory kill) or lets test threads outnumber the CPU quota.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import {
  ciRunnerBound,
  ciRunnerMemoryReserveGiB,
  ContainerBoundError,
  containerBounds,
  cpuPeriod,
  currentHost,
  dedicatedHostShare,
  defaultOpenFiles,
  diskWeightArguments,
  hostBound,
  hostShare,
  lowestDiskWeight,
  minimumMemoryGiB,
  minimumPids,
  pidsFor,
  pidsPerCpu,
  variableNames,
} from './container-bounds.ts';

const gibibyte = 2 ** 30;
const hostOf = ({ cpus, memoryGiB }: { cpus: number; memoryGiB: number }) => ({ cpus, memoryBytes: memoryGiB * gibibyte });
// The host of the owner's decision: 28 CPUs and 61.83 GiB (66,394,247,168 bytes), a "64 GB" machine.
const ownerHost = { cpus: 28, memoryBytes: 66_394_247_168 };
// The package root, beside the module and this test, so the documented files are found from any working directory.
const packageDirectory = join(import.meta.dirname, '..');
// Every IDE_CONTAINER_* name one document lists, without repeats and sorted, so the documents and the module compare
// as sets. A rename in one document alone leaves the old name there and the new one here.
const documentedVariableNames = (file: string): string[] => {
  const text = readFileSync(join(packageDirectory, file), 'utf8');
  return [...new Set(text.match(/IDE_CONTAINER_[A-Z0-9_]+/ug))].toSorted();
};
// The bound the module computes from a host: the named share rounded down, with the named floors.
const sharedBound = (host: { cpus: number; memoryBytes: number }) => ({
  cpus: Math.max(1, Math.floor(host.cpus * hostShare)),
  memoryGiB: Math.max(minimumMemoryGiB, Math.floor((host.memoryBytes * hostShare) / gibibyte)),
});
// A control-group root the check cannot recognise, so it keeps the weight whatever machine runs these tests: a hosted
// runner offers no disk weight, and the options would be left out there.
const controlGroupRoot = join(packageDirectory, 'no-control-groups-here');
// The two disk-weight options a started container gets: `io.bfq.weight` for the BFQ scheduler, `io.weight` for the rest.
const weightLimits = [
  `--blkio-weight=${String(lowestDiskWeight)}`,
  `--cgroup-conf=io.weight=${String(lowestDiskWeight)}`,
];
// The `podman run` limits for a memory size, CPU count, and process limit, in the order the tasks pass them.
const runLimits = (memory: string, cpus: string, pids: string): string[] => [
  `--memory=${memory}`,
  `--cpus=${cpus}`,
  `--pids-limit=${pids}`,
  '--ulimit',
  `nofile=${String(defaultOpenFiles)}:${String(defaultOpenFiles)}`,
  ...weightLimits,
];
// The `podman build` limits for a memory size and a CPU count, in the order the tasks pass them.
const buildLimits = (memory: string, cpus: number): string[] => [
  `--memory=${memory}`,
  `--cpu-period=${String(cpuPeriod)}`,
  `--cpu-quota=${String(Math.floor(cpus * cpuPeriod))}`,
];
// The `--env` pairs that size cargo and the test runner to a whole CPU count, in the order the tasks pass them.
const followingEnvironment = (cpus: number): string[] => ['--env', `CARGO_BUILD_JOBS=${String(cpus)}`, '--env', `NEXTEST_TEST_THREADS=${String(cpus)}`];

void test('the default is the host share of a 28 CPU, 64 GB host', () => {
  assert.deepEqual(hostBound(ownerHost), sharedBound(ownerHost));
});

void test('a one CPU, 2 GB host keeps one CPU and the memory floor', () => {
  assert.deepEqual(hostBound({ cpus: 1, memoryBytes: 2e9 }), { cpus: 1, memoryGiB: minimumMemoryGiB });
  assert.deepEqual(hostBound(hostOf({ cpus: 1, memoryGiB: minimumMemoryGiB })), { cpus: 1, memoryGiB: minimumMemoryGiB });
});

void test('a CI runner that runs nothing else gets the whole host, four CPUs and its memory', () => {
  const host = hostOf({ cpus: 4, memoryGiB: 16 });
  const bounds = containerBounds({ environment: { GITHUB_ACTIONS: 'true' }, host, controlGroupRoot });
  assert.equal(dedicatedHostShare, 1);
  assert.equal(bounds.cpus, '4');
  assert.equal(bounds.memory, '16g');
  assert.equal(bounds.jobs, '4');
  assert.equal(bounds.testThreads, '4');
  assert.deepEqual(bounds.imageBuildArguments, buildLimits('16g', 4));
  assert.equal(containerBounds({ environment: { CI: 'true' }, host, controlGroupRoot }).cpus, '4');
  assert.equal(containerBounds({ environment: {}, host, controlGroupRoot }).cpus, '3');
});

void test('a CI runner bound gives every processor and leaves room for Podman and the runner', () => {
  assert.deepEqual(
    ciRunnerBound(hostOf({ cpus: 4, memoryGiB: 16 })),
    { cpus: 4, memoryGiB: 16 - ciRunnerMemoryReserveGiB },
  );
  assert.deepEqual(
    ciRunnerBound(hostOf({ cpus: 16, memoryGiB: 32 })),
    { cpus: 16, memoryGiB: 32 - ciRunnerMemoryReserveGiB },
  );
  assert.equal(ciRunnerBound(hostOf({ cpus: 1, memoryGiB: minimumMemoryGiB })).memoryGiB, minimumMemoryGiB);
});

void test('the share is rounded down, never up', () => {
  for (const cpus of [3, 5]) assert.equal(hostBound(hostOf({ cpus, memoryGiB: 8 })).cpus, Math.max(1, Math.floor(cpus * hostShare)));
  for (const memoryGiB of [5, 6]) {
    assert.equal(hostBound(hostOf({ cpus: 8, memoryGiB })).memoryGiB, Math.max(minimumMemoryGiB, Math.floor(memoryGiB * hostShare)));
  }
});

void test('the process limit is the larger of its floor and its per-CPU count', () => {
  for (const cpus of [1, 2, 3, 21]) assert.equal(pidsFor(cpus), Math.max(minimumPids, cpus * pidsPerCpu));
});

void test('with nothing set, every value is computed from the host', () => {
  const bound = sharedBound(ownerHost);
  const cpus = String(bound.cpus);
  const memory = `${String(bound.memoryGiB)}g`;
  const bounds = containerBounds({ environment: {}, host: ownerHost, controlGroupRoot });
  assert.deepEqual(bounds.limitArguments, runLimits(memory, cpus, String(pidsFor(bound.cpus))));
  assert.deepEqual(bounds.environmentArguments, followingEnvironment(bound.cpus));
  assert.deepEqual(bounds.imageBuildArguments, buildLimits(memory, bound.cpus));
});

void test('a small host yields the conservative bound the repository used before', () => {
  const host = hostOf({ cpus: 2, memoryGiB: 2 });
  const bound = sharedBound(host);
  const cpus = String(bound.cpus);
  const bounds = containerBounds({ environment: {}, host, controlGroupRoot });
  assert.deepEqual(bounds.limitArguments, runLimits(`${String(bound.memoryGiB)}g`, cpus, String(pidsFor(bound.cpus))));
  assert.deepEqual(bounds.environmentArguments, followingEnvironment(bound.cpus));
});

void test('setting the CPU count and memory reproduces the earlier fixed bound', () => {
  const cpus = 2;
  const memory = '2g';
  const bounds = containerBounds({
    environment: { IDE_CONTAINER_CPUS: String(cpus), IDE_CONTAINER_MEMORY: memory },
    host: ownerHost,
    controlGroupRoot,
  });
  assert.deepEqual(bounds.limitArguments, runLimits(memory, String(cpus), String(pidsFor(cpus))));
  assert.deepEqual(bounds.environmentArguments, followingEnvironment(cpus));
  assert.deepEqual(bounds.imageBuildArguments, buildLimits(memory, cpus));
});

void test('every started container gets the lowest disk weight in both forms, whatever the overrides', () => {
  assert.deepEqual(diskWeightArguments({ environment: {}, controlGroupRoot }), weightLimits);
  for (const environment of [{}, { IDE_CONTAINER_CPUS: '1', IDE_CONTAINER_MEMORY: '512m', IDE_CONTAINER_PIDS: '900' }]) {
    const { limitArguments, imageBuildArguments } = containerBounds({ environment, host: ownerHost, controlGroupRoot });
    for (const argument of weightLimits) {
      assert.ok(limitArguments.includes(argument), `${argument} is missing from the run limits`);
      // `podman build` has neither option, so the image build must not carry them.
      assert.ok(!imageBuildArguments.includes(argument), `${argument} must not reach podman build`);
    }
  }
});

void test('the image build uses the same CPU count and memory as the run', () => {
  const cpus = 6;
  const memory = '12g';
  const bounds = containerBounds({
    environment: { IDE_CONTAINER_CPUS: String(cpus), IDE_CONTAINER_MEMORY: memory },
    host: ownerHost,
  });
  assert.ok(bounds.limitArguments.includes(`--memory=${memory}`));
  assert.ok(bounds.limitArguments.includes(`--cpus=${String(cpus)}`));
  assert.ok(bounds.imageBuildArguments.includes(`--memory=${memory}`));
  assert.ok(bounds.imageBuildArguments.includes(`--cpu-quota=${String(cpus * cpuPeriod)}`));
});

void test('jobs and test threads follow the CPU limit as whole CPUs, at least one', () => {
  const half = containerBounds({ environment: { IDE_CONTAINER_CPUS: '1.5' }, host: ownerHost });
  assert.equal(half.cpus, '1.5');
  assert.equal(half.jobs, '1');
  assert.equal(half.testThreads, '1');
  assert.ok(half.imageBuildArguments.includes(`--cpu-quota=${String(1.5 * cpuPeriod)}`));
  const fraction = containerBounds({ environment: { IDE_CONTAINER_CPUS: '0.5' }, host: ownerHost });
  assert.equal(fraction.jobs, '1');
  assert.equal(fraction.testThreads, '1');
});

void test('jobs, test threads, processes, and open files can each be overridden', () => {
  const bounds = containerBounds({
    environment: {
      IDE_CONTAINER_CPUS: '4',
      IDE_CONTAINER_JOBS: '3',
      IDE_CONTAINER_TEST_THREADS: '2',
      IDE_CONTAINER_PIDS: '900',
      IDE_CONTAINER_NOFILE: '8192',
    },
    host: ownerHost,
  });
  assert.equal(bounds.jobs, '3');
  assert.equal(bounds.testThreads, '2');
  assert.ok(bounds.limitArguments.includes('--pids-limit=900'));
  assert.ok(bounds.limitArguments.includes('nofile=8192:8192'));
});

void test('an empty variable counts as unset', () => {
  const bound = sharedBound(ownerHost);
  const bounds = containerBounds({ environment: { IDE_CONTAINER_CPUS: '', IDE_CONTAINER_MEMORY: '' }, host: ownerHost });
  assert.equal(bounds.cpus, String(bound.cpus));
  assert.equal(bounds.memory, `${String(bound.memoryGiB)}g`);
});

const malformed: [string, string][] = [
  ['IDE_CONTAINER_CPUS', 'many'],
  ['IDE_CONTAINER_CPUS', '0'],
  ['IDE_CONTAINER_CPUS', '0.0'],
  ['IDE_CONTAINER_CPUS', '-2'],
  ['IDE_CONTAINER_CPUS', '2 '],
  ['IDE_CONTAINER_CPUS', '1e3'],
  ['IDE_CONTAINER_CPUS', '1.234'],
  ['IDE_CONTAINER_MEMORY', '2'],
  ['IDE_CONTAINER_MEMORY', 'lots'],
  ['IDE_CONTAINER_MEMORY', '2gb'],
  ['IDE_CONTAINER_MEMORY', '0g'],
  ['IDE_CONTAINER_MEMORY', '-1g'],
  ['IDE_CONTAINER_MEMORY', '2g --privileged'],
  ['IDE_CONTAINER_PIDS', '0'],
  ['IDE_CONTAINER_PIDS', '-1'],
  ['IDE_CONTAINER_PIDS', '5.5'],
  ['IDE_CONTAINER_NOFILE', '4096:4096'],
  ['IDE_CONTAINER_JOBS', 'all'],
  ['IDE_CONTAINER_TEST_THREADS', 'num-cpus'],
];

for (const [name, value] of malformed) {
  void test(`${name}="${value}" is refused with the variable named`, () => {
    assert.throws(
      () => containerBounds({ environment: { [name]: value }, host: ownerHost }),
            // oxlint-disable-next-line promise/prefer-await-to-callbacks -- assert.throws takes a synchronous predicate.
      error => (error instanceof ContainerBoundError) && error.message.includes(name) && error.message.includes(`"${value}"`) && error.message.includes('Use '),
    );
  });
}

void test('the error for memory states the accepted form', () => {
  assert.throws(
    () => containerBounds({ environment: { IDE_CONTAINER_MEMORY: 'big' }, host: ownerHost }),
    /IDE_CONTAINER_MEMORY is "big".*a whole number with the unit k, m, or g, such as 512m or 8g/u,
  );
});

void test('the variables are the ones the README names, and BUILD names only accepted ones', () => {
  const accepted: string[] = Object.values(variableNames).toSorted();
  assert.deepEqual(documentedVariableNames('README.md'), accepted, 'README.md names different IDE_CONTAINER_* variables than bin/container-bounds.ts');
  for (const name of documentedVariableNames('BUILD')) {
    assert.ok(accepted.includes(name), `BUILD names IDE_CONTAINER variable ${name} that bin/container-bounds.ts does not accept`);
  }
});

void test('this host yields a bound with whole, positive numbers', () => {
  const host = currentHost();
  assert.ok(Number.isInteger(host.cpus) && (host.cpus >= 1));
  assert.ok(host.memoryBytes > 0);
  const bound = hostBound(host);
  assert.ok((bound.cpus >= 1) && (bound.cpus <= host.cpus));
  assert.ok(bound.memoryGiB >= minimumMemoryGiB);
});
/* oxlint-enable test-import/require-eventual-artifact */
/* oxlint-enable no-restricted-syntax/no-regex */
