/**
 Controls for reading the run steps of a workflow or composite action and finding a plain `apt-get update` in one.

 The cases use workflow and action texts written here, so no case needs a checkout.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND,
  APT_GET_UPDATE_RETRIES,
  aptGetUpdateArgumentsForUbuntuPackageLists,
  isWorkflowAptUpdatePath,
  UBUNTU_PACKAGE_LISTS_FILE,
  workflowAptUpdateViolationsOf,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures

/**
 An ordinary workflow path.
 */
const ORDINARY_WORKFLOW = '.github/workflows/build.yml';

/**
 A yaml-extension workflow path.
 */
const YAML_WORKFLOW = '.github/workflows/other.yaml';

/**
 A composite action path.
 */
const COMPOSITE_ACTION = '.github/actions/pants-setup/action.yml';

/**
 A nested composite action path.
 */
const NESTED_ACTION = '.github/actions/outer/inner/action.yaml';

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
 actionWithRunStep('sudo apt-get update\n');
 ```
 */
function actionWithRunStep(script: string,): string {
  return `name: fixture\nruns:\n  using: composite\n  steps:\n    - run: |\n${script.split('\n',)
    .map(function indented(line: string,): string {
      return `        ${line}`;
    },)
    .join('\n',)}\n`;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: aptGetUpdateArgumentsForUbuntuPackageLists.name,
      children: [
        it({
          name: 'passes the Ubuntu sourcelist, switches the source-parts folder off and keeps other list files',
          fn: async () => {
            const args = aptGetUpdateArgumentsForUbuntuPackageLists();
            expect(args,).toContain(`Dir::Etc::sourcelist=${UBUNTU_PACKAGE_LISTS_FILE}`,);
            expect(args,).toContain('Dir::Etc::sourceparts=-',);
            expect(args,).toContain('APT::Get::List-Cleanup=0',);
            expect(args,).toContain(`Acquire::Retries=${String(APT_GET_UPDATE_RETRIES,)}`,);
            expect(args.at(-1,),).toBe('update',);
          },
        },),
      ],
    },),
    describe({
      name: isWorkflowAptUpdatePath.name,
      children: [
        it({
          name: 'accepts workflows and composite actions and refuses every other path',
          fn: async () => {
            expect(isWorkflowAptUpdatePath({ path: ORDINARY_WORKFLOW, },),).toBe(true,);
            expect(isWorkflowAptUpdatePath({ path: YAML_WORKFLOW, },),).toBe(true,);
            expect(isWorkflowAptUpdatePath({ path: COMPOSITE_ACTION, },),).toBe(true,);
            expect(isWorkflowAptUpdatePath({ path: NESTED_ACTION, },),).toBe(true,);
            expect(isWorkflowAptUpdatePath({ path: '.github/workflows/nested/ci.yml', },),).toBe(false,);
            expect(isWorkflowAptUpdatePath({ path: '.github/actions/action.yml', },),).toBe(false,);
            expect(isWorkflowAptUpdatePath({ path: 'package/workflow.yml', },),).toBe(false,);
            expect(isWorkflowAptUpdatePath({ path: 'playwright.Dockerfile', },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: workflowAptUpdateViolationsOf.name,
      children: [
        it({
          name: 'fails a plain sudo apt-get update in a workflow run step and names the file and line',
          fn: async () => {
            const violations = workflowAptUpdateViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithRunStep('sudo apt-get update\nsudo apt-get install --yes pkg-config\n',),
            },);
            expect(violations,).toStrictEqual([{
              path: ORDINARY_WORKFLOW,
              line: 'sudo apt-get update',
            },],);
          },
        },),
        it({
          name: 'fails a plain apt-get update in a composite action run step',
          fn: async () => {
            const violations = workflowAptUpdateViolationsOf({
              path: COMPOSITE_ACTION,
              text: actionWithRunStep('apt-get update\n',),
            },);
            expect(violations,).toHaveLength(1,);
            expect(violations[0]?.path,).toBe(COMPOSITE_ACTION,);
          },
        },),
        it({
          name: 'accepts a run step that passes both options, calls the step program or mentions apt-get update only in a comment',
          fn: async () => {
            const passing = [
              `sudo apt-get --option Dir::Etc::sourcelist=${UBUNTU_PACKAGE_LISTS_FILE} --option Dir::Etc::sourceparts=- update\n`,
              `sudo apt-get -o Dir::Etc::SourceList=/etc/apt/sources.list.d/ubuntu.sources -o Dir::Etc::SourceParts=- update\n`,
              `${APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND}\nsudo apt-get install --yes pkg-config\n`,
              '# sudo apt-get update\nsudo apt-get install --yes pkg-config\n',
            ];
            for (const script of passing) {
              expect(workflowAptUpdateViolationsOf({
                path: ORDINARY_WORKFLOW,
                text: workflowWithRunStep(script,),
              },),).toStrictEqual([],);
            }
          },
        },),
        it({
          name: 'fails a run step that names only one of the two options',
          fn: async () => {
            const violations = workflowAptUpdateViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: workflowWithRunStep('sudo apt-get --option Dir::Etc::sourceparts=- update\n',),
            },);
            expect(violations,).toHaveLength(1,);
          },
        },),
        it({
          name: 'finds a plain apt-get update in a run script shared through an alias and ignores other run keys',
          fn: async () => {
            const aliased = `name: fixture\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - &plain\n        run: sudo apt-get update\n  check:\n    runs-on: ubuntu-latest\n    steps:\n      - *plain\n`;
            expect(workflowAptUpdateViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: aliased,
            },),).toHaveLength(2,);
            const otherRun = 'name: apt-get update\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - name: apt-get update\n        run: echo hi\n';
            expect(workflowAptUpdateViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: otherRun,
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'fails closed when the workflow or action text cannot be read as YAML or is not a mapping',
          fn: async () => {
            const malformed = workflowAptUpdateViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: 'name: fixture\njobs: [\n',
            },);
            expect(malformed,).toHaveLength(1,);
            expect('unreadable' in (malformed[0] ?? {}),).toBe(true,);
            const sequence = workflowAptUpdateViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: '- one\n- two\n',
            },);
            expect(sequence,).toHaveLength(1,);
            expect('unreadable' in (sequence[0] ?? {}),).toBe(true,);
          },
        },),
        it({
          name: 'ignores a run replaced by other value and a job without steps',
          fn: async () => {
            const other = 'name: fixture\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: 42\n  call:\n    uses: ./.github/workflows/reusable.yml\n';
            expect(workflowAptUpdateViolationsOf({
              path: ORDINARY_WORKFLOW,
              text: other,
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
