/**
 Starts `forbidden-strings-test-container` with a stand-in Podman whose base image pull or inspect fails, on a disposable
 copy of the repository: no dependency is vendored, no image built and no container started. A person reads how the
 command ended and the evidence it left, so both are read here.

 @module
 */

import assert from 'node:assert/strict';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { test, } from 'node:test';

import { recordedIn, } from './repository-copy-for-started-command-tests.ts';
import {
  BASE_ID_DIGITS,
  CONTEXTS,
  evidenceOf,
  exitOf,
  manifestOf,
  RESOLVED_BASE,
  type Start,
  verify,
} from './started-test-container-stand-ins.ts';

void test('a failed resolver fails setup and starts no podman call', async () => {
  const { copy, record, ended, } = await verify({
    options: [],
    status: 0,
    base: { resolverStatus: 1, },
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 1,);
  assert.ok(
    ended.stderr.includes('ScannerVerificationError: The CachyOS image resolver failed (1): resolver failed stand-in'),
    ended.stderr,
  );
  assert.deepEqual(await recordedIn(record,), [['node', 'resolve-base', '--build-argument',],],);
},);

void test('a resolver answer that is not the CACHYOS_IMAGE argument fails setup', async () => {
  const { copy, record, ended, } = await verify({
    options: [],
    status: 0,
    base: { resolverText: 'something-else', },
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 1,);
  assert.ok(
    ended.stderr.includes('ScannerVerificationError: The CachyOS image resolver printed "something-else", not a CACHYOS_IMAGE= argument.'),
    ended.stderr,
  );
  assert.deepEqual(await recordedIn(record,), [['node', 'resolve-base', '--build-argument',],],);
},);

void test('a pull that succeeds and an inspect that prints no ID fails setup with both answers named', async () => {
  const { copy, record, ended, } = await verify({
    options: [],
    status: 0,
    base: { inspectId: '', },
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 1,);
  assert.ok(
    ended.stderr.includes(`ScannerVerificationError: podman image inspect printed no ID for ${RESOLVED_BASE} after a successful pull (status 0): `),
    ended.stderr,
  );
  assert.deepEqual(
    (await recordedIn(record,) as readonly Start[]).map(function programAndVerb(start,): string {
      return start.slice(0, 2,)
        .join(' ',);
    },),
    ['node resolve-base', 'podman pull', 'podman image',],
  );
},);

void test('an image without a Git version line fails the build check', async () => {
  const { copy, record, ended, } = await verify({
    options: [],
    status: 0,
    base: { gitVersion: '', },
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 1,);
  assert.ok(
    ended.stderr.includes('ScannerVerificationError: No Git version line in scanner fixture: '),
    ended.stderr,
  );
  assert.ok(
    (await recordedIn(record,) as readonly Start[]).some(function isVersionProbe(start,): boolean {
      return (start[0] === 'podman') && (start[1] === 'git-version');
    },),
  );
},);

void test('a failed base pull continues on the copy this host holds and says so', async () => {
  const { copy, ended, } = await verify({
    options: [],
    status: 0,
    base: { pullStatus: 1, },
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 0, ended.stderr,);
  assert.ok(
    ended.stderr.includes(`Pulling ${RESOLVED_BASE} failed (1); continuing with the copy this host holds, which may not be the registry's latest. pull failed stand-in`),
    ended.stderr,
  );
  const evidence = await evidenceOf(copy.root,);
  const manifest = await manifestOf(evidence,);
  assert.equal(manifest.base, RESOLVED_BASE,);
  assert.equal(manifest.baseImageId, BASE_ID_DIGITS,);
  assert.deepEqual(await exitOf(evidence,), {
    status: 0,
    signal: null,
  },);
},);

void test('a base image that cannot be pulled and is not held fails setup before vendoring or building', async () => {
  const { copy, record, ended, } = await verify({
    options: [],
    status: 0,
    base: {
      pullStatus: 1,
      inspectStatus: 1,
      inspectId: '',
    },
  },);
  await using _cleanup = copy;
  assert.equal(ended.status, 1,);
  assert.ok(
    ended.stderr.includes(`ScannerVerificationError: Pulling ${RESOLVED_BASE} failed (1) and this host holds no copy of it: pull failed stand-in`),
    ended.stderr,
  );
  const evidence = await evidenceOf(copy.root,);
  assert.ok(
    (await readFile(join(evidence, 'setup-failure.txt',), 'utf8',)).includes(`Pulling ${RESOLVED_BASE} failed (1) and this host holds no copy of it`),
  );
  assert.deepEqual(
    (await recordedIn(record,) as readonly Start[]).map(function programAndVerb(start,): string {
      return start.slice(0, 2,)
        .join(' ',);
    },),
    ['node resolve-base', 'podman pull', 'podman image',],
  );
  assert.deepEqual(await readdir(join(copy.root, CONTEXTS,),), [],);
},);
