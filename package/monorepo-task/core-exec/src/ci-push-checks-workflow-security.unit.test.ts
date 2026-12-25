/**
 Controls for the security check of the workflows: when it starts zizmor, over what, and that a finding ends the step red.

 zizmor itself is a stand-in here, so these cases need no program beside Node. That the real one fails on a planted
 finding was seen by hand on 2026-12-24 (`doc/handover/ci-defects-and-the-work-that-fixes-them.md`).

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checkWorkflowSecurity,
  type GitRunner,
  WHOLE_TREE_START,
  WORKFLOW_SECURITY_ARGUMENTS,
  WORKFLOW_SECURITY_FOLDER,
  WORKFLOW_SECURITY_PROGRAM,
  type WorkflowSecurityRunner,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 A commit a range starts at.
 */
const SINCE_COMMIT = 'a'.repeat(40,);

/**
 The checkout the stand-ins receive.
 */
const FAKE_CHECKOUT = '/checkout';

/**
 The status zizmor ends with when its worst finding is a high one.
 */
const HIGH_FINDING_STATUS = 14;

/**
 A `git` that lists the given files as changed.

 @param files - the paths it lists

 @returns the stand-in
 */
function gitListing(files: readonly string[],): GitRunner {
  return async function list() {
    return {
      status: 0,
      stdout: files.map(function terminated(path: string,): string {
        return `${path}\0`;
      },)
        .join('',),
    };
  };
}

/**
 A zizmor that remembers how it was started and ends with one status.

 @param status - the status it ends with

 @returns the stand-in and the starts it saw
 */
function securityEndingWith(status: number,): {
  readonly run: WorkflowSecurityRunner;
  readonly starts: { readonly file: string; readonly args: readonly string[]; readonly cwd: string; }[];
} {
  const starts: { readonly file: string; readonly args: readonly string[]; readonly cwd: string; }[] = [];
  return {
    starts,
    run: async function start(request,) {
      starts.push(request,);
      return { status, };
    },
  };
}

await describe({
  name: checkWorkflowSecurity.name,
  children: [
    it({
      name: 'reads the whole folder when a range changed one workflow or one action',
      fn: async function readsWholeFolder() {
        for (const path of ['.github/workflows/ci.yml', '.github/actions/setup/action.yml',]) {
          const security = securityEndingWith(0,);
          // oxlint-disable-next-line eslint/no-await-in-loop -- each case is read on its own, so a failure names its path
          const status = await checkWorkflowSecurity({
            since: SINCE_COMMIT,
            cwd: FAKE_CHECKOUT,
            runGit: gitListing(['README.md', path,],),
            runSecurity: security.run,
          },);
          expect(status,).toBe(0,);
          expect(security.starts,).toEqual([{
            file: WORKFLOW_SECURITY_PROGRAM,
            args: WORKFLOW_SECURITY_ARGUMENTS,
            cwd: FAKE_CHECKOUT,
          },],);
        }
        expect(WORKFLOW_SECURITY_ARGUMENTS.at(-1,),).toBe(WORKFLOW_SECURITY_FOLDER,);
      },
    },),
    it({
      name: 'starts nothing for a range that changed no workflow',
      fn: async function startsNothing() {
        const security = securityEndingWith(HIGH_FINDING_STATUS,);
        const status = await checkWorkflowSecurity({
          since: SINCE_COMMIT,
          cwd: FAKE_CHECKOUT,
          runGit: gitListing(['README.md', 'package/a/b/src/index.ts',],),
          runSecurity: security.run,
        },);
        expect(status,).toBe(0,);
        expect(security.starts,).toEqual([],);
      },
    },),
    it({
      name: 'reads the folder on a whole-tree run without asking Git what changed',
      fn: async function readsOnWholeTree() {
        const security = securityEndingWith(0,);
        const status = await checkWorkflowSecurity({
          since: WHOLE_TREE_START,
          cwd: FAKE_CHECKOUT,
          runGit: async function never() {
            throw new Error('a whole-tree run asks Git for no range',);
          },
          runSecurity: security.run,
        },);
        expect(status,).toBe(0,);
        expect(security.starts
          .length,).toBe(1,);
      },
    },),
    it({
      name: 'ends with zizmor\'s own status when it found something',
      fn: async function endsRed() {
        const status = await checkWorkflowSecurity({
          since: WHOLE_TREE_START,
          cwd: FAKE_CHECKOUT,
          runSecurity: securityEndingWith(HIGH_FINDING_STATUS,).run,
        },);
        expect(status,).toBe(HIGH_FINDING_STATUS,);
      },
    },),
  ],
},);
