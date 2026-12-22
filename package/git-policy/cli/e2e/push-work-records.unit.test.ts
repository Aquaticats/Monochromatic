/**
 Work files from a service that includes the branch in each push record name.
 The same commit can land on more than one branch.
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { settledPushRecords, } from './observation-attempt-fixture-the-attempt-parts.ts';
import {
  claimsAtKill,
  claimsRunExpectation,
} from './scenario-claim-recovery-fixture.ts';
import { waitForPushRecord, } from './work-record-fixture.ts';

//region Recorded input

/**
 The complete file name and branch read from the seed 1 baseline hook run on 2026-12-21.
 `WorkItem::id` appends the digest of the full branch reference after the object name.
 */
const PUSH = 'push-4a421bca2e84385637e743c7a7717c8302bd0d06-f921bd05e68b0374';

/**
 The landed object is independent of its push destination.
 */
const COMMIT = PUSH.split('-',)[1] ?? '';

/**
 Branch from that record's `refs/heads/main`.
 */
const BRANCH = 'main';

/**
 Write one record in a disposable service directory.

 @param gitDir - isolates the service from real work
 @param state - chooses which stage the observation should see
 @param name - identifies the claimed or settled job
 @param tries - evidence of recovery after a service restart
 */
async function record({
  gitDir,
  state,
  name,
  tries,
}: Readonly<{
  gitDir: string;
  state: string;
  name: string;
  tries: number;
}>,): Promise<void> {
  const directory = join(gitDir, 'monochromatic-git-policy-cli', 'work', state,);
  await mkdir(directory, { recursive: true, },);
  await writeFile(join(directory, name,), JSON.stringify({ tries, },),);
}

//endregion Recorded input

await describe({
  name: 'branch-specific push work in the concurrent suite',
  children: [
    it({
      name: 'counts one completed push on its branch and exposes duplicates across terminal states',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'push-count-',),);
        const repository = { gitDir: root.path, branch: BRANCH, };
        expect((await settledPushRecords(repository,)).size,).toBe(0,);
        const running = { isSettled: () => true, };
        expect(await waitForPushRecord({ repository, running, },),).toBe('settled',);
        await record({ ...repository, state: 'done', name: PUSH, tries: 0, },);
        expect(await waitForPushRecord({ repository, running, },),).toBe('record',);
        expect([...(await settledPushRecords(repository,)),],).toEqual([[COMMIT, 1,],],);
        expect(await waitForPushRecord({ repository, until: 'claimed', },),).toBe('settled',);
        const foreign = { ...repository, branch: 'another/branch', };
        expect((await settledPushRecords(foreign,)).size,).toBe(0,);
        await record({ ...repository, state: 'failed', name: PUSH, tries: 1, },);
        expect((await settledPushRecords(repository,)).get(COMMIT,),).toBe(2,);
      },
    },),
    it({
      name: 'recognizes a claimed push on the current branch and keeps its identity after recovery',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'push-claim-',),);
        const repository = { gitDir: root.path, branch: BRANCH, };
        const commit = COMMIT;
        const holder = createHash('sha256',).update('test service',).digest('hex',);
        await record({ ...repository, state: 'claimed', name: `${PUSH}~${holder}`, tries: 0, },);
        expect(await waitForPushRecord({ repository, until: 'claimed', },),).toBe('record',);
        const held = await claimsAtKill({ repository, commit, },);
        expect(held.expectation.holds,).toBe(true,);
        const other = await claimsAtKill({ repository: { ...repository, branch: 'other', }, commit, },);
        expect(other.expectation.holds,).toBe(false,);
        await using restarted = await mkdtempDisposable(join(scratchRoot(), 'push-recovery-',),);
        const successor = { gitDir: restarted.path, branch: BRANCH, };
        const input = { repository: successor, commit, claimed: held.claimed, };
        await record({ ...successor, state: 'done', name: `maintenance-${commit}`, tries: 0, },);
        expect((await claimsRunExpectation(input,)).holds,).toBe(false,);
        await record({ ...successor, state: 'done', name: PUSH, tries: 0, },);
        expect((await claimsRunExpectation(input,)).holds,).toBe(false,);
        await record({ ...successor, state: 'done', name: PUSH, tries: 1, },);
        expect((await claimsRunExpectation(input,)).holds,).toBe(true,);
      },
    },),
  ],
},);
