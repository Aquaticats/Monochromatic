/**
 Drives `.github/workflows/forbidden-strings.yml`'s scan program the way the workflow does, against disposable Git
 repositories, and pins every case the Rust suite `package/forbidden-strings/cli/tests/ci_scan_scope.rs` carried before
 the steps became this program.

 What a case reads:

 - the program's exit status and its narration on standard output;
 - the real scanner's findings on standard error, under the names of the fixture's own rules;
 - the arguments of every Git command the scan started, recorded by a stand-in `git` that hands the command to the system
   Git, and of every `gh run list` it started, recorded the same way.

 The scanner is the repository's own release binary, not a stand-in, so a finding here is the scanner's real answer to what
 the program handed it; the `gh` stand-in models the run list's documented server-side filters, so a dropped filter leaks a
 near-miss row and a case fails.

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
  type ScanRun,
  SENTINEL,
} from './forbidden-strings-scan-fixture.ts';

//region Shared expectations

/**
 The workflow's own step that notes a run has no validated baseline.
 */
const WHOLE_TREE_NOTICE = 'No validated scan baseline; scanning the current tree.';

/**
 Runs one scan and answers what it left, failing loudly when the fixture or the program could not run at all.

 @param fixture - The runner

 @param request - The event, head, branch and secret the run models

 @returns What the program printed and how it ended

 @example
 ```ts
 const run = await scan({ fixture, eventName: 'push', headLabel: 'C', branch: 'main' });
 ```
 */
async function scan(
  {
    fixture,
    eventName,
    headLabel,
    branch,
    secret,
  }: {
    readonly fixture: ScanFixture;
    readonly eventName: string;
    readonly headLabel: string;
    readonly branch: string;
    readonly secret?: string;
  },
): Promise<ScanRun> {
  return await fixture.runScan({
    eventName,
    headLabel,
    branch,
    ...(secret === undefined ? {} : { secret, }),
  },);
}

/**
 Asserts that one string appears in a run's standard error.

 @param run - The run

 @param text - Text the scanner or the program must have printed

 @example
 ```ts
 expectFinding({ run, text: 'x.txt:2 rule=ci-scope-fixture-sentinel' });
 ```
 */
function expectFinding(
  {
    run,
    text,
  }: {
    readonly run: ScanRun;
    readonly text: string;
  },
): void {
  expect(run.stderr,).toContain(text,);
}

//endregion Shared expectations

//region Push scope

await describe({
  name: 'push scan scope',
  concurrency: 1,
  children: [
    it({
      name: 'covers a change a cancelled earlier push run never validated, from the last validated commit',
      fn: async function coversCancelledRange() {
        await using fixture = await createScanFixture();
        fixture.repository.writeWorkflowRevision(true,);
        fixture.repository.put({ path: 'x.txt', content: 'clean before the canceled push\n', },);
        fixture.repository.put({ path: 'y.txt', content: 'clean before the canceled push\n', },);
        fixture.repository.commit('A',);
        fixture.repository.put({ path: 'x.txt', content: `clean\n${SENTINEL}\n`, },);
        fixture.repository.commit('B',);
        fixture.repository.put({ path: 'y.txt', content: 'clean\nchanged by the surviving push\n', },);
        fixture.repository.commit('C',);
        // Three near-miss rows sit at head B beside the one real baseline at head A: a cancelled run never proved its
        // head, another workflow's run proves nothing about this scan, and a pull-request run proved only its own diff.
        fixture.writeRuns([
          { conclusion: 'cancelled', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('B',), },
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'other-gate.yml', headSha: fixture.repository.sha('B',), },
          { conclusion: 'success', event: 'pull_request', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('B',), },
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('A',), },
        ],);

        const run = await scan({ fixture, eventName: 'push', headLabel: 'C', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expectFinding({ run, text: `x.txt:2 rule=${FIXTURE_RULE}`, },);
        expect(run.stdout,).toContain('x.txt',);
        expect(run.stdout,).toContain('y.txt',);
        expect(run.stdout,).toContain(`${fixture.repository.sha('A',)}..${fixture.repository.sha('C',)}`,);
      },
    },),
    it({
      name: 'advances the baseline to the newest validated head, scanning only the delta',
      fn: async function advancesBaseline() {
        await using fixture = await createScanFixture();
        fixture.repository.writeWorkflowRevision(true,);
        fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        fixture.repository.put({ path: 'y.txt', content: 'clean\n', },);
        fixture.repository.put({ path: 'z.txt', content: 'clean\n', },);
        fixture.repository.commit('A',);
        fixture.repository.put({ path: 'y.txt', content: 'clean\nchanged by the push to B\n', },);
        fixture.repository.commit('B',);
        fixture.repository.put({ path: 'z.txt', content: 'clean\nchanged by the push to C\n', },);
        fixture.repository.commit('C',);
        fixture.writeRuns([
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('B',), },
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('A',), },
        ],);

        const first = await scan({ fixture, eventName: 'push', headLabel: 'C', branch: 'main', },);

        expect(first.status,).toBe(0,);
        expect(first.stdout,).toContain('z.txt',);
        expect(first.stdout,).not.toContain('x.txt',);
        expect(first.stdout,).not.toContain('y.txt',);

        fixture.repository.put({ path: 'x.txt', content: 'clean\nchanged by the push to D\n', },);
        fixture.repository.commit('D',);
        fixture.writeRuns([
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('C',), },
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('B',), },
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('A',), },
        ],);

        const second = await scan({ fixture, eventName: 'push', headLabel: 'D', branch: 'main', },);

        expect(second.status,).toBe(0,);
        expect(second.stdout,).toContain('x.txt',);
        expect(second.stdout,).not.toContain('y.txt',);
        expect(second.stdout,).not.toContain('z.txt',);
      },
    },),
    it({
      name: 'scans the whole tree when the only listed run predates the scope marker',
      fn: async function preMarkerRevision() {
        await using fixture = await createScanFixture();
        fixture.repository.writeWorkflowRevision(false,);
        fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        fixture.repository.put({ path: 'y.txt', content: 'clean\n', },);
        fixture.repository.commit('A',);
        fixture.repository.put({ path: 'x.txt', content: `clean\n${SENTINEL}\n`, },);
        fixture.repository.put({ path: 'y.txt', content: 'clean\nchanged by the surviving push\n', },);
        fixture.repository.commit('B',);
        fixture.writeRuns([
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('A',), },
        ],);

        const run = await scan({ fixture, eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expectFinding({ run, text: `x.txt:2 rule=${FIXTURE_RULE}`, },);
        expect(run.stdout,).toContain(WHOLE_TREE_NOTICE,);
        expect(run.stdout,).not.toContain('changed file(s)',);
      },
    },),
    it({
      name: 'scans the whole tree when the run list holds no run at all',
      fn: async function noRunHistory() {
        await using fixture = await createScanFixture();
        fixture.repository.writeWorkflowRevision(true,);
        fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        fixture.repository.put({ path: 'y.txt', content: 'clean\n', },);
        fixture.repository.commit('A',);
        fixture.repository.put({ path: 'x.txt', content: `clean\n${SENTINEL}\n`, },);
        fixture.repository.put({ path: 'y.txt', content: 'clean\nchanged by the surviving push\n', },);
        fixture.repository.commit('B',);
        fixture.writeRuns([],);

        const run = await scan({ fixture, eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain(WHOLE_TREE_NOTICE,);
        expect(run.stdout,).not.toContain('changed file(s)',);
      },
    },),
    it({
      name: 'scans the whole tree when the listed head is not in the checked-out history',
      fn: async function nonAncestorHead() {
        await using fixture = await createScanFixture();
        fixture.repository.writeWorkflowRevision(true,);
        fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        fixture.repository.commit('A',);
        fixture.repository.put({ path: 'x.txt', content: `clean\n${SENTINEL}\n`, },);
        fixture.repository.commit('B',);
        fixture.repository.git([ 'switch', '--create', 'side', fixture.repository.sha('A',), ],);
        fixture.repository.put({ path: 'y.txt', content: 'clean\nchanged on the side history\n', },);
        fixture.repository.commit('S',);
        fixture.repository.git([ 'switch', 'main', ],);
        fixture.writeRuns([
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('S',), },
        ],);

        const run = await scan({ fixture, eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain(WHOLE_TREE_NOTICE,);
        expect(run.stdout,).not.toContain('changed file(s)',);
      },
    },),
    it({
      name: 'scans the whole tree when the run list cannot be read, and says so',
      fn: async function unreadableRunList() {
        await using fixture = await createScanFixture();
        fixture.repository.writeWorkflowRevision(true,);
        fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        fixture.repository.commit('A',);
        fixture.repository.put({ path: 'x.txt', content: `clean\n${SENTINEL}\n`, },);
        fixture.repository.commit('B',);
        fixture.writeRuns([
          { conclusion: 'success', event: 'push', headBranch: 'main', workflow: 'forbidden-strings.yml', headSha: fixture.repository.sha('A',), },
        ],);

        const run = await fixture.runScan({ eventName: 'push', headLabel: 'B', branch: 'main', runListFails: true, },);

        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('::notice::Workflow-run listing failed; scanning the current tree instead.',);
        expect(run.stdout,).toContain(WHOLE_TREE_NOTICE,);
        expectFinding({ run, text: `x.txt:2 rule=${FIXTURE_RULE}`, },);
      },
    },),
    it({
      name: 'asks the run list for this workflow, this branch, push runs and successes alone',
      fn: async function asksEveryFilter() {
        await using fixture = await createScanFixture();
        fixture.repository.writeWorkflowRevision(true,);
        fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        fixture.repository.commit('A',);
        fixture.repository.put({ path: 'x.txt', content: 'clean\na change\n', },);
        fixture.repository.commit('B',);
        fixture.writeRuns([]);

        await scan({ fixture, eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(fixture.ghCalls(),).toEqual([
          [
            'run',
            'list',
            '--repo',
            'fixture/fixture',
            '--workflow',
            'forbidden-strings.yml',
            '--branch',
            'main',
            '--event',
            'push',
            '--status',
            'success',
            '--limit',
            '50',
            '--json',
            'headSha',
            '--jq',
            '.[].headSha',
          ],
        ],);
      },
    },),
  ],
},);

//endregion Push scope

//region Pull request scope

await describe({
  name: 'pull request scan scope',
  concurrency: 1,
  children: [
    it({
      name: 'keeps the cumulative merge-base scope, whatever main did after the fork',
      fn: async function mergeBaseScope() {
        await using fixture = await createScanFixture();
        fixture.repository.writeWorkflowRevision(true,);
        fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        fixture.repository.put({ path: 'z.txt', content: 'clean\n', },);
        fixture.repository.commit('A',);
        fixture.repository.git([ 'switch', '--create', 'feature', fixture.repository.sha('A',), ],);
        fixture.repository.put({ path: 'x.txt', content: 'clean\nchanged by the pull request\n', },);
        fixture.repository.commit('P',);
        fixture.repository.git([ 'switch', 'main', ],);
        fixture.repository.put({ path: 'z.txt', content: 'clean\nchanged on main after the fork\n', },);
        fixture.repository.commit('M',);
        fixture.repository.git([ 'update-ref', 'refs/remotes/origin/main', fixture.repository.sha('M',), ],);
        fixture.repository.git([ 'switch', 'feature', ],);
        fixture.writeRuns([],);

        const run = await scan({ fixture, eventName: 'pull_request', headLabel: 'P', branch: 'feature', },);

        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('x.txt',);
        expect(run.stdout,).not.toContain('z.txt',);
        expect(run.stdout,).toContain('origin/main...HEAD',);
        // A pull request never asks the run list, because its own range already survives a cancellation.
        expect(fixture.ghCalls(),).toEqual([],);
      },
    },),
  ],
},);

//endregion Pull request scope
