/**
 Controls for the apt-get update check of the workflow rules: the `::error::` lines it prints and the lint check running
 it on changed and whole-tree workflow and action files.

 The cases use workflow and action texts written here and a stand-in Git, linter and file reader, so no case needs a
 checkout.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND,
  lintChangedFiles,
  UBUNTU_PACKAGE_LISTS_FILE,
  WORKFLOW_APT_GET_UPDATE_RECORD,
  workflowAptUpdateLinesOf,
  workflowAptUpdateViolationLineOf,
  workflowAptUpdateViolationLinesOf,
  workflowAptUpdateViolationsOf,
  type GitAnswer,
  type GitRunner,
  type LintAnswer,
  type LintRunner,
  type WorkflowTextReader,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures

/**
 The status a check ends with when it found nothing.
 */
const OK_STATUS = 0;

/**
 The status a check ends with when it found a violation.
 */
const FAILED_STATUS = 1;

/**
 An ordinary workflow path.
 */
const ORDINARY_WORKFLOW = '.github/workflows/build.yml';

/**
 A composite action path.
 */
const COMPOSITE_ACTION = '.github/actions/pants-setup/action.yml';

/**
 The commit name a range fixture compares against.
 */
const SINCE_COMMIT = 'a'.repeat(40,);

/**
 The checkout path the stand-ins receive.
 */
const FAKE_CHECKOUT = '/checkout';

/**
 A workflow text whose one run step holds the given script.

 @param script - the run step's script

 @returns the workflow text

 @example
 ```ts
 workflowWithRunStep('sudo apt-get update\n');
 ```
 */
function workflowWithRunStep(script: string,): string {
  return `name: fixture\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: |\n${script.split('\n',)
    .map(function indented(line: string,): string {
      return `          ${line}`;
    },)
    .join('\n',)}\n`;
}

/**
 A composite action text whose one run step holds the given script.

 @param script - the run step's script

 @returns the action text

 @example
 ```ts
 actionWithRunStep('apt-get update\n');
 ```
 */
function actionWithRunStep(script: string,): string {
  return `name: fixture\nruns:\n  using: composite\n  steps:\n    - run: |\n${script.split('\n',)
    .map(function indented(line: string,): string {
      return `        ${line}`;
    },)
    .join('\n',)}\n`;
}

/**
 A stand-in Git answering the one listing a range asks for.

 @param listing - the NUL-terminated listing

 @returns a runner that answers it

 @example
 ```ts
 const run = gitThatLists('.github/workflows/build.yml\\0');
 ```
 */
function gitThatLists(listing: string,): GitRunner {
  return async function answer(): Promise<GitAnswer> {
    return {
      status: OK_STATUS,
      stdout: listing,
    };
  };
}

/**
 A stand-in linter that answers a clean run.

 @param state - the counter its caller reads

 @returns a runner that answers clean

 @example
 ```ts
 const linter = cleanLinter({ requests: 0 });
 ```
 */
function cleanLinter(state: { requests: number; },): LintRunner {
  return async function lint(): Promise<LintAnswer> {
    state.requests += 1;
    return {
      status: OK_STATUS,
      stdout: '',
    };
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: workflowAptUpdateViolationLineOf.name,
      children: [
        it({
          name: 'names the file, the line, the step program, both options and the record',
          fn: async () => {
            const violations = workflowAptUpdateViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithRunStep('sudo apt-get update\n',),
            },);
            const line = workflowAptUpdateViolationLineOf({ violation: violations[0] ?? {
              path: '',
              line: '',
            }, },);
            expect(line,).toContain(ORDINARY_WORKFLOW,);
            expect(line,).toContain('sudo apt-get update',);
            expect(line,).toContain(APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND,);
            expect(line,).toContain(UBUNTU_PACKAGE_LISTS_FILE,);
            expect(line,).toContain('Dir::Etc::sourceparts=-',);
            expect(line,).toContain(WORKFLOW_APT_GET_UPDATE_RECORD,);
            expect(workflowAptUpdateViolationLinesOf({ violations: [], },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'names an unreadable file and what to write instead',
          fn: async () => {
            const violations = workflowAptUpdateViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: 'jobs: [\n',
            },);
            const line = workflowAptUpdateViolationLineOf({ violation: violations[0] ?? {
              path: '',
              unreadable: '',
            }, },);
            expect(line,).toContain(ORDINARY_WORKFLOW,);
            expect(line,).toContain('could not be read',);
            expect(line,).toContain(APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND,);
          },
        },),
      ],
    },),
    describe({
      name: workflowAptUpdateLinesOf.name,
      children: [
        it({
          name: 'prints one line per violation and one line for a file that cannot be read',
          fn: async () => {
            const readWorkflow: WorkflowTextReader = async function read(request,) {
              if (request.path === ORDINARY_WORKFLOW)
                return workflowWithRunStep('sudo apt-get update\n',);
              throw new Error('read refused',);
            };
            const lines = await workflowAptUpdateLinesOf({
              paths: [ORDINARY_WORKFLOW, COMPOSITE_ACTION,],
              cwd: FAKE_CHECKOUT,
              readWorkflow,
            },);
            expect(lines,).toHaveLength(2,);
            expect(lines[0],).toContain(ORDINARY_WORKFLOW,);
            expect(lines[1],).toContain(COMPOSITE_ACTION,);
            expect(lines[1],).toContain('could not be read',);
          },
        },),
      ],
    },),
    describe({
      name: 'the lint check runs the apt-get update check on changed and whole-tree workflow and action files',
      children: [
        it({
          name: 'fails a range that changes a workflow or action with a plain apt-get update and passes one with the step program',
          fn: async () => {
            const linter = cleanLinter({ requests: 0, },);
            const workflowStatus = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: FAKE_CHECKOUT,
              runGit: gitThatLists(`${ORDINARY_WORKFLOW}\0`,),
              runLinter: linter,
              readWorkflow: async function read(): Promise<string> {
                return workflowWithRunStep('sudo apt-get update\n',);
              },
            },);
            expect(workflowStatus,).toBe(FAILED_STATUS,);
            const actionStatus = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: FAKE_CHECKOUT,
              runGit: gitThatLists(`${COMPOSITE_ACTION}\0`,),
              runLinter: cleanLinter({ requests: 0, },),
              readWorkflow: async function read(): Promise<string> {
                return actionWithRunStep('apt-get update\n',);
              },
            },);
            expect(actionStatus,).toBe(FAILED_STATUS,);
            const cleanStatus = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: FAKE_CHECKOUT,
              runGit: gitThatLists(`${ORDINARY_WORKFLOW}\0`,),
              runLinter: cleanLinter({ requests: 0, },),
              readWorkflow: async function read(): Promise<string> {
                return workflowWithRunStep(`${APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND}\n`,);
              },
            },);
            expect(cleanStatus,).toBe(OK_STATUS,);
          },
        },),
        it({
          name: 'does not read any file for a range that changes no workflow or action',
          fn: async () => {
            /**
             Whether the workflow reader was called.
             */
            let read = false;
            const status = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: FAKE_CHECKOUT,
              runGit: gitThatLists('doc/a.md\0',),
              runLinter: cleanLinter({ requests: 0, },),
              readWorkflow: async function readWorkflow(): Promise<string> {
                read = true;
                return '';
              },
            },);
            expect(status,).toBe(OK_STATUS,);
            expect(read,).toBe(false,);
          },
        },),
        it({
          name: 'checks tracked and untracked action files in the whole tree with the same three Git questions as before',
          fn: async () => {
            /**
             The number of Git questions asked.
             */
            let calls = 0;
            const status = await lintChangedFiles({
              since: 'whole-tree',
              cwd: FAKE_CHECKOUT,
              runGit: async function answer(): Promise<GitAnswer> {
                calls += 1;
                return {
                  status: OK_STATUS,
                  stdout: calls === 1 ? `${COMPOSITE_ACTION}\0` : '',
                };
              },
              runLinter: cleanLinter({ requests: 0, },),
              readWorkflow: async function read(): Promise<string> {
                return actionWithRunStep('sudo apt-get update\n',);
              },
            },);
            expect(status,).toBe(FAILED_STATUS,);
            expect(calls,).toBe(3,);
          },
        },),
      ],
    },),
  ],
},);
