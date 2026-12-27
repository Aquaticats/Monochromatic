/**
 Pins which changed entries reach the scanner's positional list and which are set aside for the link step, for both scope
 arms: the delta a push or pull request scans, on histories holding a tracked link to a folder, a link to a file, a broken
 link and a submodule gitlink.

 Issue 6632 is the acceptance case: every push since 2026-11-20 was red only because the step handed tracked links to
 folders to the scanner, which answered `Is a directory (os error 21)` and counted it as a finding.

 @module
 */

import {
  createScanFixture,
  FIXTURE_RULE,
  type ScanFixture,
  SENTINEL,
} from './forbidden-strings-scan-fixture.ts';

const { describe, expect, it, } = await import(
  '../../../test-harness/core/src/index.ts',
);

/**
 Plants the one run row a push case needs: the commit whose tree the delta is measured from.

 @param fixture - The runner

 @param label - The label of the commit that becomes the validated baseline

 @example
 ```ts
 await plantBaseline({ fixture, label: 'A' });
 ```
 */
async function plantBaseline(
  {
    fixture,
    label,
  }: {
    readonly fixture: ScanFixture;
    readonly label: string;
  },
): Promise<void> {
  await fixture.writeRuns([
    {
      conclusion: 'success',
      event: 'push',
      headBranch: 'main',
      workflow: 'push-checks.yml',
      headSha: await fixture.repository.sha(label,),
    },
  ],);
}

/**
 Runs one push scan whose delta the case built.

 @param fixture - The runner

 @param headLabel - The commit the push is for

 @returns What the program printed and how it ended

 @example
 ```ts
 const run = await pushScan({ fixture, headLabel: 'B' });
 ```
 */
async function pushScan(
  {
    fixture,
    headLabel,
  }: {
    readonly fixture: ScanFixture;
    readonly headLabel: string;
  },
) {
  return await fixture.runScan({
    eventName: 'push',
    headLabel,
    branch: 'main',
  },);
}

/**
 Runs one pull-request scan whose branch the case built.

 @param fixture - The runner

 @param headLabel - The commit the pull request is for

 @returns What the program printed and how it ended

 @example
 ```ts
 const run = await pullRequestScan({ fixture, headLabel: 'P' });
 ```
 */
async function pullRequestScan(
  {
    fixture,
    headLabel,
  }: {
    readonly fixture: ScanFixture;
    readonly headLabel: string;
  },
) {
  return await fixture.runScan({
    eventName: 'pull_request',
    headLabel,
    branch: 'feature',
  },);
}

await describe({
  name: 'changed entries',
  concurrency: 1,
  children: [
    it({
      name: 'leaves a tracked link to a folder out and ends green, saying what it left out',
      fn: async function folderLinkEndsGreen() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean before the push\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean before the push\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the push\n', },);
        // The shape `AGENTS.md` gives every `uses/` folder entry: a link whose stored text is relative to `uses/`.
        await fixture.repository.link({ path: 'consumer/uses/base', target: '../../base', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(0,);
        expect(run.stderr,).not.toContain('read error',);
        expect(run.stdout,).toContain('Left out 1 of 2 changed entries the scanner cannot open as a file',);
        expect(run.stdout,).toContain('folder links 1, submodule gitlinks 0',);
        expect(run.stdout,).toContain('A link to a file, a broken link and an unreadable file stay in the scan',);
        expect(run.stdout,).toContain('consumer/main.txt',);
        expect(run.stdout,).not.toContain('consumer/uses/base',);
      },
    },),
    it({
      name: 'still reports a forbidden string in a regular file beside a folder link',
      fn: async function folderLinkBesideViolation() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean before the push\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean before the push\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'consumer/main.txt', content: `clean\n${SENTINEL}\n`, },);
        await fixture.repository.link({ path: 'consumer/uses/base', target: '../../base', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/main.txt:2 rule=${FIXTURE_RULE}`,);
        expect(run.stdout,).toContain('Left out 1 of 2 changed entries the scanner cannot open as a file',);
      },
    },),
    it({
      name: 'keeps a link to a file in the scan and reports the content it reads through the link',
      fn: async function linkToFileReadThrough() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: `clean line\n${SENTINEL}\n`, },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.link({ path: 'consumer/uses/lib', target: '../../base/lib.txt', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/uses/lib:2 rule=${FIXTURE_RULE}`,);
        expect(run.stdout,).not.toContain('Left out',);
        expect(run.stdout,).toContain('Scanning 1 changed file(s)',);
      },
    },),
    it({
      name: 'keeps a broken link in the scan, so the scanner reports that it could not read it',
      fn: async function brokenLinkReadError() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        // `../../nowhere` names no tracked or untracked path, so the link is broken on disk exactly as a checked-out one is.
        await fixture.repository.link({ path: 'consumer/uses/gone', target: '../../nowhere', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('consumer/uses/gone: read error: No such file or directory',);
        expect(run.stdout,).not.toContain('Left out',);
      },
    },),
    it({
      name: 'ends green when the delta holds folder links alone, and hands both to the link step',
      fn: async function folderLinksOnly() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.put({ path: 'other/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.link({ path: 'consumer/uses/base', target: '../../base', },);
        await fixture.repository.link({ path: 'consumer/uses/other', target: '../../other', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('Left out 2 of 2 changed entries the scanner cannot open as a file',);
        expect(run.stdout,).toContain('folder links 2, submodule gitlinks 0',);
        expect(run.stdout,).toContain('Every changed entry in',);
        expect(run.stdout,).toContain('the next step scans their names and link target texts',);
        expect(run.stdout,).not.toContain('changed file(s)',);
        expect(run.stdout,).toContain('Scanning 2 link and gitlink entries: each one by its own name',);
        expect(run.stderr,).not.toContain('rule=',);
        expect(run.stderr,).not.toContain('read error',);
      },
    },),
    it({
      name: 'ends green when the delta holds one submodule gitlink, and counts it as one',
      fn: async function gitlinkOnly() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        // The gitlink records commit A at a path no folder is checked out at, so only the tree mode names it.
        await fixture.repository.gitlink({ path: 'vendor/sub', targetLabel: 'A', },);
        await fixture.repository.commitIndex('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('Left out 1 of 1 changed entries the scanner cannot open as a file',);
        expect(run.stdout,).toContain('folder links 0, submodule gitlinks 1',);
        expect(run.stdout,).toContain('Scanning 1 link and gitlink entries: each one by its own name',);
      },
    },),
    it({
      name: 'leaves a folder link out of a pull request scan too',
      fn: async function pullRequestFolderLink() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.git([ 'switch', '--create', 'feature', await fixture.repository.sha('A',), ],);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the pull request\n', },);
        await fixture.repository.link({ path: 'consumer/uses/base', target: '../../base', },);
        await fixture.repository.commit('P',);
        await fixture.repository.git([ 'switch', 'main', ],);
        await fixture.repository.put({ path: 'other.txt', content: 'clean\nchanged on main after the fork\n', },);
        await fixture.repository.commit('M',);
        await fixture.repository.git([ 'update-ref', 'refs/remotes/origin/main', await fixture.repository.sha('M',), ],);
        await fixture.repository.git([ 'switch', 'feature', ],);
        await fixture.writeRuns([],);

        const run = await pullRequestScan({ fixture, headLabel: 'P', },);

        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('Left out 1 of 2 changed entries the scanner cannot open as a file',);
        expect(run.stdout,).toContain('origin/main...HEAD',);
        expect(run.stdout,).toContain('consumer/main.txt',);
        expect(run.stdout,).not.toContain('consumer/uses/base',);
      },
    },),
    it({
      name: 'still reports a forbidden string in a pulled-request file beside a folder link',
      fn: async function pullRequestFolderLinkViolation() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.git([ 'switch', '--create', 'feature', await fixture.repository.sha('A',), ],);
        await fixture.repository.put({ path: 'consumer/main.txt', content: `clean\n${SENTINEL}\n`, },);
        await fixture.repository.link({ path: 'consumer/uses/base', target: '../../base', },);
        await fixture.repository.commit('P',);
        await fixture.repository.git([ 'switch', 'main', ],);
        await fixture.repository.put({ path: 'other.txt', content: 'clean\nchanged on main after the fork\n', },);
        await fixture.repository.commit('M',);
        await fixture.repository.git([ 'update-ref', 'refs/remotes/origin/main', await fixture.repository.sha('M',), ],);
        await fixture.repository.git([ 'switch', 'feature', ],);
        await fixture.writeRuns([],);

        const run = await pullRequestScan({ fixture, headLabel: 'P', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/main.txt:2 rule=${FIXTURE_RULE}`,);
        expect(run.stdout,).toContain('Left out 1 of 2 changed entries the scanner cannot open as a file',);
      },
    },),
  ],
},);
