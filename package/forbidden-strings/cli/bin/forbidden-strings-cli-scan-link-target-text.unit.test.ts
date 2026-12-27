/**
 Pins what the scan hands the scanner for every link and gitlink: the entry's own name, and, for a link, the target text
 Git stores for it, taken from the link's own blob and never from the path the link points at.

 Issue 6633 is the name half: once the file scan stopped opening a link to a folder, nothing inspected that link's own
 name. Issue 6640 is the target-text half: a link to a file keeps its read-through and gains the same stored-target-text
 scan, and a whole-tree run gains the index's links and gitlinks.

 Measured on the real scanner: `--name-path <link path> <materialised target text>` name-scans the link's own path and
 content-scans the stored target text in one invocation, and each finding carries the pair's `input=` index.

 @module
 */

import {
  COMMA_RULE,
  createScanFixture,
  FIXTURE_RULE,
  NAME_RULE,
  NAME_SENTINEL,
  type ScanFixture,
  SENTINEL,
  SPACE_RULE,
} from './forbidden-strings-scan-fixture.ts';

const { describe, expect, it, } = await import(
  '../../../test-harness/core/src/index.ts',
);

/**
 The opening of the link step's narration, up to the count it prints, so a case does not depend on pair order.
 */
const LINK_SCAN_LINE = 'link and gitlink entries: each one by its own name';

/**
 The sentence the file scan prints to say what inspects the entries it left out.
 */
const WHICH_ENTRIES_SCAN_NEXT = 'The next step scans their own names and, for each link, its stored target text.';

/**
 Plants the one run row a push case needs.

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
  name: 'link and gitlink entries',
  concurrency: 1,
  children: [
    it({
      name: 'fails when a left-out folder link carries a forbidden string in its own name',
      fn: async function leftOutLinkName() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean before the push\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean before the push\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the push\n', },);
        // The stored text `../../base` holds no forbidden string and points at a folder, so only the name is left to
        // inspect once the file scan sets the link aside.
        await fixture.repository.link({ path: `consumer/uses/${NAME_SENTINEL}-folder-link`, target: '../../base', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/uses/[REDACTED]:name:3 rule=${NAME_RULE} input=0`,);
        expect(run.stdout,).toContain(WHICH_ENTRIES_SCAN_NEXT,);
        expect(run.stdout,).toContain(LINK_SCAN_LINE,);
      },
    },),
    it({
      name: 'fails when a kept link to a file stores a forbidden string in its target text',
      fn: async function linkToFileTargetText() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        // The target folder carries the forbidden string in its own name, so the link's stored text holds it while the
        // content behind the link, the link's own name and every other changed entry stay clean of it.
        await fixture.repository.put({ path: `base/${SENTINEL}/lib.txt`, content: 'clean behind the link\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean before the push\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the push\n', },);
        await fixture.repository.link({ path: 'consumer/uses/lib', target: `../../base/${SENTINEL}/lib.txt`, },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/uses/lib:1 rule=${FIXTURE_RULE} input=0`,);
        expect(run.stdout,).toContain('Scanning 2 changed file(s)',);
      },
    },),
    it({
      name: 'prints both findings when a link reads through to a match and stores it too',
      fn: async function contentAndTargetTextBothMatch() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: `base/${SENTINEL}/lib.txt`, content: `clean line\n${SENTINEL}\n`, },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean before the push\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the push\n', },);
        await fixture.repository.link({ path: 'consumer/uses/lib', target: `../../base/${SENTINEL}/lib.txt`, },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        // The read-through names line two of the content behind the link, and carries no pair index.
        expect(run.stderr,).toContain(`consumer/uses/lib:2 rule=${FIXTURE_RULE}`,);
        // The stored target text names line one of the bytes Git holds, with the pair's own index.
        expect(run.stderr,).toContain(`consumer/uses/lib:1 rule=${FIXTURE_RULE} input=0`,);
        // The link step still runs, because the workflow's two later steps carry `if: ${{ !cancelled() }}`.
        expect(run.stdout,).toContain(LINK_SCAN_LINE,);
      },
    },),
    it({
      name: 'stays green on a clean link to a file and keeps reading through it',
      fn: async function cleanLinkToFile() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean line\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean before the push\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the push\n', },);
        await fixture.repository.link({ path: 'consumer/uses/lib', target: '../../base/lib.txt', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(0,);
        expect(run.stderr,).not.toContain('rule=',);
        expect(run.stderr,).not.toContain('read error',);
        expect(run.stdout,).toContain('Scanning 2 changed file(s)',);
        expect(run.stdout,).toContain('consumer/uses/lib',);
        expect(run.stdout,).toContain(LINK_SCAN_LINE,);
      },
    },),
    it({
      name: 'fails when a left-out folder link stores a forbidden string in its target text',
      fn: async function folderLinkTargetText() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean before the push\n', },);
        // The target folder carries the forbidden string in its own name, so the link's stored text holds it while the
        // link's own name and the folder's file stay clean of it.
        await fixture.repository.put({ path: `base/${SENTINEL}/lib.txt`, content: 'clean inside the target folder\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean before the push\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the push\n', },);
        await fixture.repository.link({ path: 'consumer/uses/clean-target', target: `../../base/${SENTINEL}`, },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/uses/clean-target:1 rule=${FIXTURE_RULE} input=0`,);
        expect(run.stdout,).toContain('folder links 1, submodule gitlinks 0',);
      },
    },),
    it({
      name: 'fails when a submodule gitlink carries a forbidden string in its own name',
      fn: async function gitlinkName() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        // No folder is checked out at the gitlink's path, so only the tree mode says what the entry is.
        await fixture.repository.gitlink({ path: `vendor/${NAME_SENTINEL}-sub`, targetLabel: 'A', },);
        await fixture.repository.commitIndex('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`vendor/[REDACTED]:name:2 rule=${NAME_RULE} input=0`,);
        expect(run.stdout,).toContain('submodule gitlinks 1',);
      },
    },),
    it({
      name: 'hands over link names holding a space, a comma and a line break, each in one piece',
      fn: async function specialByteNames() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean before the push\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the push\n', },);
        await fixture.repository.link({ path: 'consumer/uses/zzq name-link', target: '../../base', },);
        await fixture.repository.link({ path: 'consumer/uses/zzq,name-link', target: '../../base', },);
        // A name holding a line break cannot be matched by a single-line rule, so the scanner answers
        // `<redacted>: unsupported pathname line break` and counts it toward exit 1; the case pins that the name arrives
        // in one piece rather than split at the break.
        await fixture.repository.link({ path: 'consumer/uses/zzqline\nbreak-link', target: '../../base', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`rule=${SPACE_RULE}`,);
        expect(run.stderr,).toContain(`rule=${COMMA_RULE}`,);
        expect(run.stderr,).toContain('[REDACTED]: unsupported pathname line break',);
        expect(run.stderr,).not.toContain('read error',);
      },
    },),
    it({
      name: 'stays green on a clean folder link whose target folder holds a forbidden string',
      fn: async function targetFolderNeverFollowed() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: `clean line\n${SENTINEL}\n`, },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean before the push\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the push\n', },);
        await fixture.repository.link({ path: 'consumer/uses/base', target: '../../base', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(0,);
        expect(run.stderr,).not.toContain('rule=',);
        expect(run.stderr,).not.toContain('read error',);
        expect(run.stdout,).toContain(LINK_SCAN_LINE,);
      },
    },),
    it({
      name: 'reports a folder link whose target text is forbidden in a pull request scan too',
      fn: async function pullRequestFolderLinkTargetText() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.put({ path: `base/${SENTINEL}/lib.txt`, content: 'clean inside the target folder\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.git([ 'switch', '--create', 'feature', await fixture.repository.sha('A',), ],);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the pull request\n', },);
        await fixture.repository.link({ path: 'consumer/uses/clean-target', target: `../../base/${SENTINEL}`, },);
        await fixture.repository.commit('P',);
        await fixture.repository.git([ 'switch', 'main', ],);
        await fixture.repository.put({ path: 'other.txt', content: 'clean\nchanged on main after the fork\n', },);
        await fixture.repository.commit('M',);
        await fixture.repository.git([ 'update-ref', 'refs/remotes/origin/main', await fixture.repository.sha('M',), ],);
        await fixture.repository.git([ 'switch', 'feature', ],);
        await fixture.writeRuns([],);

        const run = await pullRequestScan({ fixture, headLabel: 'P', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/uses/clean-target:1 rule=${FIXTURE_RULE} input=0`,);
        expect(run.stdout,).toContain('origin/main...HEAD',);
        expect(run.stdout,).toContain(WHICH_ENTRIES_SCAN_NEXT,);
      },
    },),
    it({
      name: 'reports a kept link to a file whose target text is forbidden in a pull request scan too',
      fn: async function pullRequestLinkToFileTargetText() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: `base/${SENTINEL}/lib.txt`, content: 'clean behind the link\n', },);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.git([ 'switch', '--create', 'feature', await fixture.repository.sha('A',), ],);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\nchanged by the pull request\n', },);
        await fixture.repository.link({ path: 'consumer/uses/lib', target: `../../base/${SENTINEL}/lib.txt`, },);
        await fixture.repository.commit('P',);
        await fixture.repository.git([ 'switch', 'main', ],);
        await fixture.repository.put({ path: 'other.txt', content: 'clean\nchanged on main after the fork\n', },);
        await fixture.repository.commit('M',);
        await fixture.repository.git([ 'update-ref', 'refs/remotes/origin/main', await fixture.repository.sha('M',), ],);
        await fixture.repository.git([ 'switch', 'feature', ],);
        await fixture.writeRuns([],);

        const run = await pullRequestScan({ fixture, headLabel: 'P', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/uses/lib:1 rule=${FIXTURE_RULE} input=0`,);
        expect(run.stdout,).toContain('origin/main...HEAD',);
      },
    },),
    it({
      name: 'scans a changed file whose name begins with a dash',
      fn: async function dashNamedFile() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'consumer/main.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: '-dashfile.txt', content: `clean\n${SENTINEL}\n`, },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`-dashfile.txt:2 rule=${FIXTURE_RULE}`,);
      },
    },),
  ],
},);
