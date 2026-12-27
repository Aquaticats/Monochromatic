/**
 Pins the whole-tree arm: when no validated baseline exists the file scan runs the scanner's `--all` walk, which leaves
 every link and every gitlink out, and the index's links and gitlinks still reach the scanner, each by its own name and,
 for a link, by its stored target text.

 Issue 6640's second half is this arm: it runs on the first scan and after a baseline is lost, which is exactly when a link
 added earlier and never delta-scanned is the only place a forbidden string could hide.

 @module
 */

import {
  COMMA_RULE,
  createScanFixture,
  FIXTURE_RULE,
  NAME_RULE,
  NAME_SENTINEL,
  SENTINEL,
  SPACE_RULE,
} from './forbidden-strings-scan-fixture.ts';

const { describe, expect, it, } = await import(
  '../../../test-harness/core/src/index.ts',
);

/**
 The opening of the link step's narration, so a case shows the whole-tree arm reached the step that inspects links.
 */
const LINK_SCAN_LINE = 'link and gitlink entries: each one by its own name';

/**
 The part of the whole-tree arm's own line that names what it handed over.
 */
const WHOLE_TREE_LINE = 'Whole-tree scan:';

await describe({
  name: 'whole-tree scan',
  concurrency: 1,
  children: [
    it({
      name: 'reports a link whose own name is forbidden',
      fn: async function wholeTreeLinkName() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.link({ path: `consumer/uses/${NAME_SENTINEL}-folder`, target: '../../base', },);
        await fixture.repository.commit('B',);
        // No listed run is a validated baseline, so this run scans the whole tree.
        await fixture.writeRuns([],);

        const run = await fixture.runScan({ eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/uses/[REDACTED]:name:3 rule=${NAME_RULE} input=0`,);
        expect(run.stdout,).toContain(WHOLE_TREE_LINE,);
        expect(run.stdout,).toContain('tracked links 1, submodule gitlinks 0',);
      },
    },),
    it({
      name: 'reports a link whose stored target text is forbidden',
      fn: async function wholeTreeLinkTargetText() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        // The link dangles on purpose: its stored text is the only bytes holding the forbidden string, so a step that read
        // the path it points at would find nothing and report a read error instead.
        await fixture.repository.link({ path: 'consumer/uses/clean-name', target: `../../${SENTINEL}`, },);
        await fixture.repository.commit('B',);
        await fixture.writeRuns([],);

        const run = await fixture.runScan({ eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/uses/clean-name:1 rule=${FIXTURE_RULE} input=0`,);
        expect(run.stderr,).not.toContain('read error',);
      },
    },),
    it({
      name: 'reports a gitlink whose own name is forbidden',
      fn: async function wholeTreeGitlinkName() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.gitlink({ path: `vendor/${NAME_SENTINEL}-sub`, targetLabel: 'A', },);
        await fixture.repository.commitIndex('B',);
        await fixture.writeRuns([],);

        const run = await fixture.runScan({ eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`vendor/[REDACTED]:name:2 rule=${NAME_RULE} input=0`,);
        expect(run.stdout,).toContain('tracked links 0, submodule gitlinks 1',);
      },
    },),
    it({
      name: 'says which links and gitlinks it hands over',
      fn: async function wholeTreeCounts() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.link({ path: 'consumer/uses/base', target: '../../base', },);
        await fixture.repository.link({ path: 'consumer/uses/lib', target: '../../base/lib.txt', },);
        // `git add --all` cannot stage a submodule entry whose folder is absent, so the links are staged by name first and
        // the gitlink is recorded in the index before the commit takes the index as it stands.
        await fixture.repository.git([ 'add', '--', 'consumer/uses/base', 'consumer/uses/lib', ],);
        await fixture.repository.gitlink({ path: 'vendor/sub', targetLabel: 'A', },);
        await fixture.repository.commitIndex('B',);
        await fixture.writeRuns([],);

        const run = await fixture.runScan({ eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(run.status,).toBe(0,);
        expect(run.stderr,).not.toContain('rule=',);
        expect(run.stderr,).not.toContain('read error',);
        expect(run.stdout,).toContain(WHOLE_TREE_LINE,);
        expect(run.stdout,).toContain('tracked links 2, submodule gitlinks 1',);
        expect(run.stdout,).toContain(LINK_SCAN_LINE,);
      },
    },),
    it({
      name: 'hands over names holding a space, a comma and a line break, each in one piece',
      fn: async function wholeTreeSpecialByteNames() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.link({ path: 'consumer/uses/zzq name-link', target: '../../base', },);
        await fixture.repository.link({ path: 'consumer/uses/zzq,name-link', target: '../../base', },);
        // The index listing is NUL-separated and the names are re-emitted into another NUL-separated list before the
        // scanner sees them, so a split at any of those bytes would stop a rule from matching instead of failing loudly.
        await fixture.repository.link({ path: 'consumer/uses/zzqline\nbreak-link', target: '../../base', },);
        await fixture.repository.commit('B',);
        await fixture.writeRuns([],);

        const run = await fixture.runScan({ eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`rule=${SPACE_RULE}`,);
        expect(run.stderr,).toContain(`rule=${COMMA_RULE}`,);
        expect(run.stderr,).toContain('[REDACTED]: unsupported pathname line break',);
      },
    },),
    it({
      name: 'still reports a regular file, which is what the walk inspects',
      fn: async function wholeTreeRegularFile() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'consumer/main.txt', content: `clean\n${SENTINEL}\n`, },);
        await fixture.repository.commit('A',);
        await fixture.writeRuns([],);

        const run = await fixture.runScan({ eventName: 'push', headLabel: 'A', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/main.txt:2 rule=${FIXTURE_RULE}`,);
      },
    },),
    it({
      name: 'reports a link name, a link target text and a gitlink name from one run, each under its own index',
      fn: async function wholeTreeAllThree() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'base/lib.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        // `clean-name` sorts before `<NAME_SENTINEL>-folder`, so the index lists the dangling link first and the
        // name-bearing one second; the gitlink's own path sorts after both.
        await fixture.repository.link({ path: 'consumer/uses/clean-name', target: `../../${SENTINEL}`, },);
        await fixture.repository.link({ path: `consumer/uses/${NAME_SENTINEL}-folder`, target: '../../base', },);
        await fixture.repository.git([ 'add', '--', 'consumer/uses/clean-name', ],);
        await fixture.repository.git([ 'add', '--', `consumer/uses/${NAME_SENTINEL}-folder`, ],);
        await fixture.repository.gitlink({ path: `vendor/${NAME_SENTINEL}-sub`, targetLabel: 'A', },);
        await fixture.repository.commitIndex('B',);
        await fixture.writeRuns([],);

        const run = await fixture.runScan({ eventName: 'push', headLabel: 'B', branch: 'main', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`consumer/uses/clean-name:1 rule=${FIXTURE_RULE} input=0`,);
        expect(run.stderr,).toContain(`consumer/uses/[REDACTED]:name:3 rule=${NAME_RULE} input=1`,);
        expect(run.stderr,).toContain(`vendor/[REDACTED]:name:2 rule=${NAME_RULE} input=2`,);
        expect(run.stdout,).toContain('tracked links 2, submodule gitlinks 1',);
      },
    },),
  ],
},);
