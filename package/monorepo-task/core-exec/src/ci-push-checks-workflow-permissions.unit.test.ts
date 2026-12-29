/**
 Controls for the workflow-permission check: only `.github/workflows/npm-release.yml` may ask for write access to pull
 requests.

 The parser and judge cases use workflow texts written here, and the step cases use stand-in Git, linter and file readers,
 so no case needs a checkout. The lint-check cases prove the check runs inside the check that already reads changed
 workflow files.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  ALLOWED_PULL_REQUEST_WRITE_WORKFLOW,
  checkWorkflowPermissions,
  isWorkflowPermissionsPath,
  lintChangedFiles,
  type GitAnswer,
  type GitRunner,
  type LintAnswer,
  type LintRunner,
  WORKFLOW_PERMISSIONS_DECISION,
  workflowPermissionViolationLineOf,
  workflowPermissionViolationLinesOf,
  workflowPermissionViolationsOf,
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
 A yaml-extension workflow path.
 */
const YAML_WORKFLOW = '.github/workflows/other.yaml';

/**
 The job id the fixture workflows declare first.
 */
const BUILD_JOB = 'build';

/**
 The second job id a multi-job fixture declares.
 */
const CHECK_JOB = 'check';

/**
 The job name a violation uses when the workflow itself cannot be parsed into jobs.
 */
const UNREADABLE_WORKFLOW_JOB = '(workflow)';

/**
 A commit name the range fixtures compare against.
 */
const SINCE_COMMIT = 'a'.repeat(40,);

/**
 The checkout path the stand-ins receive.
 */
const FAKE_CHECKOUT = '/checkout';

/**
 A workflow text whose job declares permissions as given and whose workflow has no top-level permissions.

 @param permissionsLine - the job's `permissions` line, indented under the job

 @returns the workflow text

 @example
 ```ts
 workflowWithJobPermissions('    permissions:\n      pull-requests: write\n');
 ```
 */
function workflowWithJobPermissions(permissionsLine: string,): string {
  return `name: fixture\non: push\njobs:\n  ${BUILD_JOB}:\n${permissionsLine}    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n`;
}

/**
 A workflow text whose top-level permissions are given and whose job declares none.

 @param permissionsLine - the workflow's top-level permissions line or block

 @returns the workflow text

 @example
 ```ts
 workflowWithTopLevelPermissions('permissions:\n  pull-requests: write\n');
 ```
 */
function workflowWithTopLevelPermissions(permissionsLine: string,): string {
  return `name: fixture\non: push\n${permissionsLine}jobs:\n  ${BUILD_JOB}:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n`;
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

 @returns a runner that records the requests it was asked and answers clean

 @example
 ```ts
 const linted = cleanLinter();
 ```
 */
function cleanLinter(): {
  readonly run: LintRunner;
  readonly requests: number
} {
  /**
   The number of linter starts so far.
   */
  const state = { requests: 0, };
  return {
    get requests(): number {
      return state.requests;
    },
    run: async function lint(): Promise<LintAnswer> {
      state.requests += 1;
      return {
        status: OK_STATUS,
        stdout: '',
      };
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: isWorkflowPermissionsPath.name,
      children: [
        it({
          name: 'accepts the two extensions directly under the workflows folder and refuses every other path',
          fn: async () => {
            expect(isWorkflowPermissionsPath({ path: ORDINARY_WORKFLOW, },),).toBe(true,);
            expect(isWorkflowPermissionsPath({ path: YAML_WORKFLOW, },),).toBe(true,);
            expect(isWorkflowPermissionsPath({ path: '.github/workflows/nested/ci.yml', },),).toBe(false,);
            expect(isWorkflowPermissionsPath({ path: '.github/actions/ci/action.yml', },),).toBe(false,);
            expect(isWorkflowPermissionsPath({ path: 'package/workflow.yml', },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: workflowPermissionViolationsOf.name,
      children: [
        it({
          name: 'lets the version workflow ask for pull-requests write and write-all at its top level and in a job',
          fn: async () => {
            const topLevel = workflowPermissionViolationsOf({
              path: ALLOWED_PULL_REQUEST_WRITE_WORKFLOW,
              text: workflowWithTopLevelPermissions('permissions:\n  pull-requests: write\n',),
            },);
            const jobLevel = workflowPermissionViolationsOf({
              path: ALLOWED_PULL_REQUEST_WRITE_WORKFLOW,
              text: workflowWithJobPermissions('    permissions:\n      pull-requests: write\n',),
            },);
            expect(topLevel,).toStrictEqual([],);
            expect(jobLevel,).toStrictEqual([],);
          },
        },),
        it({
          name: 'fails a workflow whose top level asks for pull-requests write, naming its file, job and decision',
          fn: async () => {
            /**
             The violations of the ordinary workflow.
             */
            const violations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithTopLevelPermissions('permissions:\n  pull-requests: write\n',),
            },);
            expect(violations,).toHaveLength(1,);
            expect(violations[0]?.path,).toBe(ORDINARY_WORKFLOW,);
            expect(violations[0]?.job,).toBe(BUILD_JOB,);
            expect(violations[0]?.reasons.join(' ',),).toContain('pull-requests: write',);
            /**
             The line the check prints.
             */
            const line = workflowPermissionViolationLineOf({ violation: violations[0] ?? {
              path: '',
              job: '',
              reasons: [],
            }, },);
            expect(line,).toContain(ORDINARY_WORKFLOW,);
            expect(line,).toContain(BUILD_JOB,);
            expect(line,).toContain(WORKFLOW_PERMISSIONS_DECISION,);
            expect(line,).toContain('pull-requests: write',);
          },
        },),
        it({
          name: 'fails a workflow whose job asks for pull-requests write',
          fn: async () => {
            const violations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithJobPermissions('    permissions:\n      pull-requests: write\n',),
            },);
            expect(violations,).toHaveLength(1,);
            expect(violations[0]?.job,).toBe(BUILD_JOB,);
          },
        },),
        it({
          name: 'fails a workflow whose top level or job uses permissions: write-all',
          fn: async () => {
            const topLevel = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithTopLevelPermissions('permissions: write-all\n',),
            },);
            const jobLevel = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithJobPermissions('    permissions: write-all\n',),
            },);
            expect(topLevel,).toHaveLength(1,);
            expect(topLevel[0]?.reasons.join(' ',),).toContain('write-all',);
            expect(jobLevel,).toHaveLength(1,);
            expect(jobLevel[0]?.reasons.join(' ',),).toContain('write-all',);
          },
        },),
        it({
          name: 'passes a workflow whose top level grants no write scope or whose job overrides it read-only',
          fn: async () => {
            expect(workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithTopLevelPermissions('permissions: {}\n',),
            },),).toStrictEqual([],);
            expect(workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithTopLevelPermissions('permissions: read-all\n',),
            },),).toStrictEqual([],);
            expect(workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithTopLevelPermissions('permissions:\n  contents: read\n',),
            },),).toStrictEqual([],);
            expect(workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithJobPermissions('    permissions:\n      contents: read\n',),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'fails a workflow and job that declare no permissions, because the repository default grants write access',
          fn: async () => {
            const violations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithJobPermissions('',),
            },);
            expect(violations,).toHaveLength(1,);
            expect(violations[0]?.job,).toBe(BUILD_JOB,);
            expect(violations[0]?.reasons.join(' ',),).toContain('repository default',);
          },
        },),
        it({
          name: 'fails a workflow whose top level asks for the permission even when a job narrows its own block',
          fn: async () => {
            const text = `name: fixture\non: push\npermissions:\n  pull-requests: write\njobs:\n  ${BUILD_JOB}:\n    permissions:\n      contents: read\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n`;
            const violations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text,
            },);
            expect(violations,).toHaveLength(1,);
            expect(violations[0]?.job,).toBe(BUILD_JOB,);
          },
        },),
        it({
          name: 'reads comments, quoted values and a flow mapping',
          fn: async () => {
            const comment = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithJobPermissions('    permissions: # the job needs it\n      pull-requests: \'write\' # yes\n',),
            },);
            expect(comment,).toHaveLength(1,);
            const flow = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithTopLevelPermissions('permissions: { pull-requests: write }\n',),
            },);
            expect(flow,).toHaveLength(1,);
          },
        },),
        it({
          name: 'fails closed when a permissions value cannot be read',
          fn: async () => {
            const violations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithTopLevelPermissions('permissions: write\n',),
            },);
            expect(violations,).toHaveLength(1,);
            expect(violations[0]?.reasons.join(' ',),).toContain('could not be read',);
          },
        },),
        it({
          name: 'fails closed when a permissions mapping names an access it cannot read',
          fn: async () => {
            const violations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithTopLevelPermissions('permissions:\n  pull-requests: admin\n',),
            },);
            expect(violations,).toHaveLength(1,);
            expect(violations[0]?.reasons.join(' ',),).toContain('could not be read',);
          },
        },),
        it({
          name: 'finds pull-requests write reached through an alias, including from an anchor in another job',
          fn: async () => {
            const aliasedMapping = `name: fixture\non: push\njobs:\n  ${BUILD_JOB}:\n    permissions: &shared-permissions\n      contents: read\n      pull-requests: write\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n  ${CHECK_JOB}:\n    permissions: *shared-permissions\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n`;
            const mappingViolations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: aliasedMapping,
            },);
            expect(mappingViolations.map(function jobOf(violation,): string {
              return violation.job;
            },),).toStrictEqual([BUILD_JOB, CHECK_JOB,],);
            expect(mappingViolations.every(function namesPermission(violation,): boolean {
              return violation.reasons.join(' ',)
                .includes('pull-requests: write',);
            },),).toBe(true,);
            const aliasedWriteAll = `name: fixture\non: push\njobs:\n  ${BUILD_JOB}:\n    permissions: &shared-all write-all\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n  ${CHECK_JOB}:\n    permissions: *shared-all\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n`;
            const writeAllViolations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: aliasedWriteAll,
            },);
            expect(writeAllViolations.map(function jobOf(violation,): string {
              return violation.job;
            },),).toStrictEqual([BUILD_JOB, CHECK_JOB,],);
          },
        },),
        it({
          name: 'passes when a read-only permissions anchor is aliased in another job',
          fn: async () => {
            const text = `name: fixture\non: push\njobs:\n  ${BUILD_JOB}:\n    permissions: &read-only\n      contents: read\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n  ${CHECK_JOB}:\n    permissions: *read-only\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n`;
            expect(workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text,
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'fails closed on a YAML merge key, which GitHub Actions does not support',
          fn: async () => {
            const text = `name: fixture\non: push\njobs:\n  ${BUILD_JOB}:\n    permissions: &shared\n      contents: read\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n  ${CHECK_JOB}:\n    permissions:\n      <<: *shared\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n`;
            const violations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text,
            },);
            expect(violations,).toHaveLength(1,);
            expect(violations[0]?.job,).toBe(CHECK_JOB,);
            expect(violations[0]?.reasons.join(' ',),).toContain('merge key',);
            const line = workflowPermissionViolationLineOf({ violation: violations[0] ?? {
              path: '',
              job: '',
              reasons: [],
            }, },);
            expect(line,).toContain(ORDINARY_WORKFLOW,);
            expect(line,).toContain(CHECK_JOB,);
            expect(line,).toContain(WORKFLOW_PERMISSIONS_DECISION,);
          },
        },),
        it({
          name: 'fails closed when an alias names no anchor or the workflow YAML cannot be parsed',
          fn: async () => {
            const unanchored = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithJobPermissions('    permissions: *missing\n',),
            },);
            expect(unanchored,).toHaveLength(1,);
            expect(unanchored[0]?.job,).toBe(UNREADABLE_WORKFLOW_JOB,);
            expect(unanchored[0]?.reasons.join(' ',),).toContain('could not be read',);
            const malformed = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: 'name: fixture\non: push\njobs:\n  build:\n    permissions: [\n',
            },);
            expect(malformed,).toHaveLength(1,);
            expect(malformed[0]?.job,).toBe(UNREADABLE_WORKFLOW_JOB,);
            const line = workflowPermissionViolationLineOf({ violation: malformed[0] ?? {
              path: '',
              job: '',
              reasons: [],
            }, },);
            expect(line,).toContain(ORDINARY_WORKFLOW,);
            expect(line,).toContain(UNREADABLE_WORKFLOW_JOB,);
            expect(line,).toContain(WORKFLOW_PERMISSIONS_DECISION,);
          },
        },),
        it({
          name: 'reports only the job that asks when another job of the same workflow declares read-only permissions',
          fn: async () => {
            const text = `name: fixture\non: push\njobs:\n  ${BUILD_JOB}:\n    permissions:\n      pull-requests: write\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n  ${CHECK_JOB}:\n    permissions: {}\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo hi\n`;
            const violations = workflowPermissionViolationsOf({
              path: ORDINARY_WORKFLOW,
              text,
            },);
            expect(violations,).toHaveLength(1,);
            expect(violations[0]?.job,).toBe(BUILD_JOB,);
          },
        },),
        it({
          name: 'prints one line per violation and no line for a clean workflow',
          fn: async () => {
            const lines = workflowPermissionViolationLinesOf({
              violations: [{
                path: ORDINARY_WORKFLOW,
                job: BUILD_JOB,
                reasons: ['the workflow top-level permissions grant pull-requests: write',],
              },],
            },);
            expect(lines,).toHaveLength(1,);
            expect(lines[0],).toContain(ORDINARY_WORKFLOW,);
            expect(lines[0],).toContain(BUILD_JOB,);
            expect(lines[0],).toContain(WORKFLOW_PERMISSIONS_DECISION,);
            expect(workflowPermissionViolationLinesOf({ violations: [], },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: checkWorkflowPermissions.name,
      children: [
        it({
          name: 'prints one line per offending workflow and answers 1, and answers 0 when every workflow passes',
          fn: async () => {
            /**
             The error lines the step printed.
             */
            const errors: string[] = [];
            /**
             The progress lines the step printed.
             */
            const printed: string[] = [];
            /**
             The workflow paths the lister answers.
             */
            const paths = [ORDINARY_WORKFLOW, ALLOWED_PULL_REQUEST_WRITE_WORKFLOW,];
            const status = await checkWorkflowPermissions({
              cwd: FAKE_CHECKOUT,
              listWorkflows: async function list(): Promise<readonly string[]> {
                return paths;
              },
              readWorkflow: async function read(request,): Promise<string> {
                return request.path === ALLOWED_PULL_REQUEST_WRITE_WORKFLOW
                  ? workflowWithJobPermissions('    permissions:\n      pull-requests: write\n',)
                  : workflowWithTopLevelPermissions('permissions:\n  pull-requests: write\n',);
              },
              print: function printedLine(line: string,): void {
                printed.push(line,);
              },
              printError: function errorLine(line: string,): void {
                errors.push(line,);
              },
            },);
            expect(status,).toBe(FAILED_STATUS,);
            expect(errors,).toHaveLength(1,);
            expect(errors[0],).toContain(ORDINARY_WORKFLOW,);
            expect(errors[0],).toContain(BUILD_JOB,);
            expect(errors[0],).toContain(WORKFLOW_PERMISSIONS_DECISION,);
            expect(printed.join(' ',),).toContain('Checked',);
            expect(printed.join(' ',),).toContain(String(paths.length,),);
            const clean = await checkWorkflowPermissions({
              cwd: FAKE_CHECKOUT,
              listWorkflows: async function list(): Promise<readonly string[]> {
                return [ALLOWED_PULL_REQUEST_WRITE_WORKFLOW,];
              },
              readWorkflow: async function read(): Promise<string> {
                return workflowWithJobPermissions('    permissions:\n      pull-requests: write\n',);
              },
              print: function printedLine(): void {},
              printError: function errorLine(): void {},
            },);
            expect(clean,).toBe(OK_STATUS,);
          },
        },),
      ],
    },),
    describe({
      name: 'the lint check runs the permission check on changed and whole-tree workflow files',
      children: [
        it({
          name: 'fails a range that changes an offending workflow, and passes one that changes only the allowed workflow',
          fn: async () => {
            const linter = cleanLinter();
            const offending = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: FAKE_CHECKOUT,
              runGit: gitThatLists(`${ORDINARY_WORKFLOW}\0`,),
              runLinter: linter.run,
              readWorkflow: async function read(): Promise<string> {
                return workflowWithTopLevelPermissions('permissions:\n  pull-requests: write\n',);
              },
            },);
            expect(offending,).toBe(FAILED_STATUS,);
            expect(linter.requests,).toBe(1,);
            const allowed = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: FAKE_CHECKOUT,
              runGit: gitThatLists(`${ALLOWED_PULL_REQUEST_WRITE_WORKFLOW}\0`,),
              runLinter: linter.run,
              readWorkflow: async function read(): Promise<string> {
                return workflowWithTopLevelPermissions('permissions:\n  pull-requests: write\n',);
              },
            },);
            expect(allowed,).toBe(OK_STATUS,);
          },
        },),
        it({
          name: 'does not read a workflow for a range that changes no workflow file',
          fn: async () => {
            /**
             Whether the workflow reader was called.
             */
            let read = false;
            const status = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: FAKE_CHECKOUT,
              runGit: gitThatLists('doc/a.md\0',),
              runLinter: cleanLinter().run,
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
          name: 'checks every tracked and untracked workflow in the whole tree with the same three Git questions as before',
          fn: async () => {
            /**
             The number of Git questions asked.
             */
            let calls = 0;
            /**
             The status the whole-tree check answers.
             */
            const status = await lintChangedFiles({
              since: 'whole-tree',
              cwd: FAKE_CHECKOUT,
              runGit: async function answer(): Promise<GitAnswer> {
                calls += 1;
                return {
                  status: OK_STATUS,
                  stdout: calls === 1 ? `${ORDINARY_WORKFLOW}\0` : '',
                };
              },
              runLinter: cleanLinter().run,
              readWorkflow: async function read(): Promise<string> {
                return workflowWithJobPermissions('    permissions:\n      pull-requests: write\n',);
              },
            },);
            expect(status,).toBe(FAILED_STATUS,);
            expect(calls,).toBe(3,);
          },
        },),
        it({
          name: 'fails rather than passing when a workflow file cannot be read',
          fn: async () => {
            const status = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: FAKE_CHECKOUT,
              runGit: gitThatLists(`${ORDINARY_WORKFLOW}\0`,),
              runLinter: cleanLinter().run,
              readWorkflow: async function read(): Promise<string> {
                throw new Error('read refused',);
              },
            },);
            expect(status,).toBe(FAILED_STATUS,);
          },
        },),
      ],
    },),
    describe({
      name: 'the repository workflows',
      children: [
        it({
          name: 'start the version workflow on main pushes that change a changeset, a manifest or a changelog, without pack or publish jobs',
          fn: async () => {
            /**
             The version workflow's text.
             */
            const release = await readFile(
              new URL('../../../../.github/workflows/npm-release.yml', import.meta.url,),
              'utf8',
            );
            expect(release,).toContain(
              "on:\n  push:\n    branches: ['main']\n    paths:\n      - '.changeset/**'\n      - '**/package.json'\n      - '**/CHANGELOG.md'\n      - '.github/workflows/npm-release.yml'\n      - '!package/game/**'\n  workflow_dispatch:",
            );
            expect(release,).not.toContain('\n  pack:\n',);
            expect(release,).not.toContain('\n  publish:\n',);
            expect(release,).not.toContain('id-token: write',);
            expect(release,).toContain('pull-requests: write',);
          },
        },),
        it({
          name: 'leave only the version workflow asking for pull-request write access',
          fn: async () => {
            /**
             The repository root, which a test does not run from.
             */
            const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);
            /**
             Every workflow path in this checkout.
             */
            const paths = (await Array.fromAsync(glob('.github/workflows/*.{yml,yaml}', { cwd: repositoryRoot, },),)).toSorted();
            expect(paths.length,).toBeGreaterThan(0,);
            /**
             Every violation the repository's workflows hold.
             */
            const violations = (await Promise.all(paths.map(async function violationsOf(path,): Promise<readonly string[]> {
              /**
               The workflow's text.
               */
              const text = await readFile(
                new URL(`../../../../${path}`, import.meta.url,),
                'utf8',
              );
              return workflowPermissionViolationLinesOf({
                violations: workflowPermissionViolationsOf({
                  path,
                  text,
                },),
              },);
            },),)).flat();
            expect(violations,).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
