/**
 Drives the scan program with the commit the push-checks workflow hands it, in a checkout like the runner's.

 The job that scans holds this run's commit and the commit its record last passed at, each fetched alone, and none of the
 history between them. Git answers every ancestry question there with "no", so a scan that asks one reads the whole tree
 at every push. From 2026-12-25 to 2026-12-31 it did, for one to three minutes each time, and passed, so no check was red.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  createScanFixture,
  FIXTURE_RULE,
  type ScanFixture,
  SENTINEL,
} from './forbidden-strings-scan-fixture.ts';

//region Shared history

/**
 The line a scan prints when it found no commit to start from.
 */
const WHOLE_TREE_NOTICE = 'No validated scan baseline; scanning the current tree.';

/**
 A file that holds a finding from the first commit on, so only a scan of the whole tree reports it.
 */
const UNCHANGED_FILE = 'unchanged.txt';

/**
 A file each later commit changes.
 */
const CHANGED_FILE = 'changed.txt';

/**
 Writes three commits: `passed`, one between, and `head`, which adds a finding to the changed file.

 @param fixture - The runner whose repository gets the history

 @param marked - Whether the first commit's workflow carries the marker a starting commit needs

 @example
 ```ts
 await writeHistory({ fixture, marked: true });
 ```
 */
async function writeHistory(
  {
    fixture,
    marked,
  }: {
    readonly fixture: ScanFixture;
    readonly marked: boolean;
  },
): Promise<void> {
  const { repository, } = fixture;
  await repository.writeWorkflowRevision(marked,);
  await repository.put({ path: UNCHANGED_FILE, content: `${SENTINEL}\n`, },);
  await repository.put({ path: CHANGED_FILE, content: 'clean\n', },);
  await repository.commit('passed',);
  await repository.put({ path: CHANGED_FILE, content: 'clean\nstill clean\n', },);
  await repository.commit('between',);
  await repository.put({ path: CHANGED_FILE, content: `clean\n${SENTINEL}\n`, },);
  await repository.commit('head',);
}

//endregion Shared history

await describe({
  name: 'scan scope from the commit the workflow hands over',
  concurrency: 1,
  children: [
    it({
      name: 'reads only the changed files in a checkout that holds the two commits and no history between them',
      fn: async function twoCommitsWithoutHistory() {
        await using fixture = await createScanFixture();
        const { repository, } = fixture;
        await writeHistory({ fixture, marked: true, },);
        await repository.cutHistoryBehind([ 'passed', 'head', ],);
        // The fixture stands for the runner only while Git sees no commit behind this run's own.
        expect(await repository.git([ 'rev-list', '--count', 'HEAD', ],),).toBe('1',);

        const run = await fixture.runScan({
          eventName: 'push',
          headLabel: 'head',
          branch: 'main',
          recordedBaseline: repository.sha('passed',),
        },);

        expect(run.stdout,).not.toContain(WHOLE_TREE_NOTICE,);
        expect(run.stdout,).toContain(`${repository.sha('passed',)}..${repository.sha('head',)}`,);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`${CHANGED_FILE}:2 rule=${FIXTURE_RULE}`,);
        expect(run.stderr,).not.toContain(UNCHANGED_FILE,);
        expect(await fixture.ghCalls(),).toEqual([],);
      },
    },),
    it({
      name: 'reads the whole tree when the workflow says so',
      fn: async function wholeTreeAnswer() {
        await using fixture = await createScanFixture();
        await writeHistory({ fixture, marked: true, },);

        const run = await fixture.runScan({
          eventName: 'push',
          headLabel: 'head',
          branch: 'main',
          recordedBaseline: 'whole-tree',
        },);

        expect(run.stdout,).toContain(WHOLE_TREE_NOTICE,);
        expect(run.stderr,).toContain(UNCHANGED_FILE,);
        expect(await fixture.ghCalls(),).toEqual([],);
      },
    },),
    it({
      name: 'reads the whole tree when the named commit is not in the checkout',
      fn: async function absentCommit() {
        await using fixture = await createScanFixture();
        await writeHistory({ fixture, marked: true, },);

        const run = await fixture.runScan({
          eventName: 'push',
          headLabel: 'head',
          branch: 'main',
          recordedBaseline: 'f'.repeat(fixture.repository
            .sha('head',)
            .length,),
        },);

        expect(run.stdout,).toContain(WHOLE_TREE_NOTICE,);
        expect(run.stderr,).toContain(UNCHANGED_FILE,);
      },
    },),
    it({
      name: 'reads the whole tree when the workflow of the named commit lacks the marker',
      fn: async function unmarkedCommit() {
        await using fixture = await createScanFixture();
        const { repository, } = fixture;
        await writeHistory({ fixture, marked: false, },);
        await repository.cutHistoryBehind([ 'passed', 'head', ],);

        const run = await fixture.runScan({
          eventName: 'push',
          headLabel: 'head',
          branch: 'main',
          recordedBaseline: repository.sha('passed',),
        },);

        expect(run.stdout,).toContain(WHOLE_TREE_NOTICE,);
        expect(run.stderr,).toContain(UNCHANGED_FILE,);
      },
    },),
  ],
},);
