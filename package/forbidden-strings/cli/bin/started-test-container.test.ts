/**
 Starts `forbidden-strings-test-container` as its Pants tasks do, with stand-ins for Node, Cargo, Podman, Git and rustc,
 on a disposable copy of the repository: no dependency is vendored, no image built and no container started. A person
 reads its exit status and the evidence folder it leaves, so both are read here.

 @module
 */

import assert from 'node:assert/strict';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { test, } from 'node:test';

import { recordedIn, SCANNER, } from './repository-copy-for-started-command-tests.ts';
import {
  type Build,
  BASE_ID_DIGITS,
  CONTEXTS,
  DEBUG_TESTS,
  evidenceOf,
  exitOf,
  GIT_VERSION,
  HEAD,
  IMAGE,
  manifestOf,
  RESOLVED_BASE,
  type Start,
  TESTS_FAILED,
  verify,
} from './started-test-container-stand-ins.ts';

void test('the debug tests run in the built image and leave their evidence, and the build context goes', async () => {
  const { copy, record, ended, } = await verify({
    options: [],
    status: 0,
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 0, ended.stderr,);
  const evidence = await evidenceOf(copy.root,);
  assert.ok(ended.stdout.includes(`Scanner test evidence: ${evidence}\n`,), ended.stdout,);
  const manifest = await manifestOf(evidence,);
  assert.deepEqual(manifest.command, DEBUG_TESTS,);
  assert.equal(manifest.base, RESOLVED_BASE,);
  assert.equal(manifest.baseImageId, BASE_ID_DIGITS,);
  assert.equal(manifest.image, IMAGE,);
  assert.equal(manifest.head, HEAD,);
  assert.equal(manifest.version, GIT_VERSION,);
  assert.ok(manifest.sources.some(function isScannerSource(source,): boolean {
    return source.path === `${SCANNER}/src/lib.rs`;
  },),);
  assert.deepEqual(await exitOf(evidence,), {
    status: 0,
    signal: null,
  },);
  assert.equal(await readFile(join(evidence, 'stdout.log',), 'utf8',), 'the container ran\n',);
  const asked = await recordedIn(record,) as readonly Start[];
  assert.deepEqual(
    asked.map(function programAndVerb(start,): string {
      return start.slice(0, 2,)
        .join(' ',);
    },),
    [
      'node resolve-base',
      'podman pull',
      'podman image',
      'cargo vendor',
      'podman build',
      'podman git-version',
      'git -C',
      'podman run',
    ],
  );
  const build = asked[4]?.[2] as Build;
  assert.equal(build.network, false,);
  assert.equal(build.pullNever, true,);
  assert.equal(build.baseArgument, true,);
  assert.ok(build.containerfile.includes(`ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest\nFROM \${CACHYOS_IMAGE}\n`,), build.containerfile,);
  assert.ok(build.containerfile.includes('"pacman", "--disable-sandbox"',), build.containerfile,);
  assert.ok(build.containerfile.includes('"base-devel", "git", "rust", "util-linux"',), build.containerfile,);
  assert.ok(build.containerfile.includes('ENV PATH=/usr/local/cargo/bin:',), build.containerfile,);
  assert.ok(build.containerfile.includes(`CMD ${JSON.stringify(DEBUG_TESTS,)}\n`,), build.containerfile,);
  assert.ok(build.mapping.includes('directory = "/work/vendor"',), build.mapping,);
  assert.equal(asked[7]?.[2], IMAGE,);
  assert.deepEqual(await readdir(join(copy.root, CONTEXTS,),), [],);
},);

void test('a failing release run fails, keeps its status in the evidence and still removes the build context', async () => {
  const { copy, record, ended, } = await verify({
    options: ['--release',],
    status: TESTS_FAILED,
  },);
  await using _cleanup = copy;
  const evidence = await evidenceOf(copy.root,);
  assert.equal(ended.status, 1,);
  assert.ok(
    ended.stderr.includes(`ScannerVerificationError: Verification exited ${String(TESTS_FAILED,)}; inspect ${evidence}.`,),
    ended.stderr,
  );
  assert.deepEqual(await exitOf(evidence,), {
    status: TESTS_FAILED,
    signal: null,
  },);
  const manifest = await manifestOf(evidence,);
  assert.deepEqual(manifest.command, ['cargo', 'test', '--release', ...DEBUG_TESTS.slice(2,),],);
  assert.equal((await recordedIn(record,)).at(-1,)?.toString(), ['podman', 'run', IMAGE,].toString(),);
  assert.deepEqual(await readdir(join(copy.root, CONTEXTS,),), [],);
},);

void test('the Clippy run carries the host toolchain into the image', async () => {
  const { copy, record, ended, } = await verify({
    options: ['--clippy',],
    status: 0,
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 0, ended.stderr,);
  const evidence = await evidenceOf(copy.root,);
  assert.ok(ended.stdout.includes(`Scanner clippy evidence: ${evidence}\n`,), ended.stdout,);
  const manifest = await manifestOf(evidence,);
  assert.deepEqual(manifest.command.slice(0, 2,), ['cargo', 'clippy',],);
  assert.equal(manifest.tools.rustc, 'rustc stand-in',);
  const asked = await recordedIn(record,) as readonly Start[];
  const build = asked.find(function isBuild([program, verb,],): boolean {
    return (program === 'podman') && (verb === 'build');
  },)?.[2] as Build;
  assert.ok(build.containerfile.includes('COPY toolchain /toolchain\n',), build.containerfile,);
},);

void test('an unknown or second option is refused before anything is started or written', async () => {
  await Promise.all([['--debug',], ['--clippy', '--release',],].map(async function refused(options,) {
    const { copy, record, ended, } = await verify({
      options,
      status: 0,
    },);
    await using _cleanup = copy;
    assert.equal(ended.status, 1,);
    assert.ok(
      ended.stderr.includes('ScannerVerificationError: Only --clippy or --release is accepted.',),
      ended.stderr,
    );
    assert.deepEqual(await recordedIn(record,), [],);
    await assert.rejects(readdir(join(copy.root, SCANNER, 'target',),), { code: 'ENOENT', },);
  },),);
},);
