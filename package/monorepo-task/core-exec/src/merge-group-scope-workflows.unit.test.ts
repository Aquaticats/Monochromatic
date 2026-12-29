/**
 Checks that a workflow that triggers on a merge queue either lists no paths on its pull-request trigger or gates its
 merge-queue run on a diff of the same paths.

 A `merge_group` trigger cannot be path-filtered (a GitHub limitation), so a workflow that lists paths on
 `pull_request` would otherwise install, build and test on every merge-queue entry, including the ones that touch none
 of its packages. Two remedies are accepted: the Scope step the repository used until 2026-12-06, which compares the
 queued diff and sets `run=false` with every heavy step reading `steps.scope.outputs.run`; or, what the nine per-push
 workflows that carried a Scope step became that day, a workflow that filters no path at all and decides inside its own
 plan. The files are read as text, because a workflow is checked exactly as the runner reads it, and the check names the
 file and the missing step rather than a parsed structure.

 One pin is about today rather than about the property: no workflow calls the scope program
 `package/toml-edit/core.fuzz/src/ci-scope.ts` any more, which is what `doc/decision/toml-edit-ci-scope.md`'s amendment of
 2026-12-06 says. A workflow that starts calling it again has to say so there.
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
import { fileURLToPath } from 'node:url';

//region Reading a workflow's triggers

/**
 How many spaces start a line.
 */
function indentOf(line: string,): number {
  return line.length - line.trimStart()
    .length;
}

/**
 The lines below a key, ending at the first non-blank line indented less than the key's own children.

 @param options - lines of the file or block, index of the key's line, and whether the key line itself holds the block

 @returns the block's lines, without the key line

 @example
 ```ts
 children({ lines: ['on:', '  push:'], keyAt: 0 });
 ```
 */
function children({ lines, keyAt, }: {
  readonly lines: readonly string[];
  readonly keyAt: number;
},): readonly string[] {
  const below = lines.slice(keyAt + 1,);
  const end = below.findIndex(function isOutside(line,) {
    return (line.trim() !== '') && (indentOf(line,) <= indentOf(lines[keyAt] ?? '',));
  },);
  return end === (-1) ? below : below.slice(0, end,);
}

/**
 The `on:` section of a workflow, which holds one block per trigger event.

 @param lines - lines of the workflow file

 @returns the section's lines, empty for a file without an `on:` key
 */
function onSection(lines: readonly string[],): readonly string[] {
  const keyAt = lines.indexOf('on:',);
  return keyAt === (-1) ? [] : children({ lines, keyAt, },);
}

/**
 The block of one trigger event inside the `on:` section.

 @param section - lines of the `on:` section

 @param event - trigger name, such as `pull_request`

 @returns the event's lines, empty when the workflow has no such trigger
 */
function triggerBlock({ section, event, }: {
  readonly section: readonly string[];
  readonly event: string;
},): readonly string[] {
  const keyAt = section.findIndex(function isEvent(line,) {
    return line.trim() === `${event}:`;
  },);
  return keyAt === (-1) ? [] : children({ lines: section, keyAt, },);
}

/**
 Whether a trigger block lists the paths it runs for, either way of spelling the key.

 @param block - lines of one trigger's block

 @returns true when the workflow runs only for the listed paths
 */
function listsPaths(block: readonly string[],): boolean {
  return block.some(function isPathsKey(line,) {
    const trimmed = line.trim();
    return trimmed.startsWith('paths:') || trimmed.startsWith('paths-ignore:');
  },);
}

/**
 The `run` output the Scope step publishes, as a step condition reads it.
 */
const scopeGate = 'steps.scope.outputs.run';

/**
 The scope program the deleted workflows ran, which no workflow calls today.
 */
const SCOPE_PROGRAM = 'package/toml-edit/core.fuzz/src/ci-scope.ts';

/**
 One workflow file: its repository-relative path and its lines.
 */
type Workflow = {
  readonly path: string;
  readonly lines: readonly string[];
};

/**
 The repository root, which the task runner does not leave as the working directory: a test file runs from its package
 folder, so a glob without this would match nothing and the control below would be the only thing that noticed.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Repository-relative paths of every workflow file, in sorted order so a message does not depend on directory order.
 */
const workflowPaths = (await Array.fromAsync(glob('.github/workflows/*.yml', { cwd: repositoryRoot, },),)).toSorted();

/**
 Every workflow of the repository.
 */
const workflows: readonly Workflow[] = await Promise.all(
  workflowPaths.map(async function read(path,): Promise<Workflow> {
    return {
      path,
      lines: (await readFile(new URL(`../../../../${path}`, import.meta.url,), 'utf8',)).split('\n',),
    };
  },),
);

//endregion

//region The workflows the check covers

/**
 Every workflow that triggers on a merge queue.
 */
const mergeGroupWorkflows = workflows.filter(function hasMergeGroup(workflow,) {
  return triggerBlock({ section: onSection(workflow.lines,), event: 'merge_group', },).length > 0;
},);

/**
 The merge-queue workflows whose pull-request run is path-filtered, so a queue entry that touches none of the paths
 would still pay the whole run without a Scope step.
 */
const pathFilteredMergeGroupWorkflows = mergeGroupWorkflows.filter(function isPathFiltered(workflow,) {
  return listsPaths(triggerBlock({ section: onSection(workflow.lines,), event: 'pull_request', },),);
},);

/**
 Whether one workflow gates its steps on the Scope program's own answer.

 @param workflow - the workflow to read

 @returns whether it declares the scope step and a step that reads its answer

 @example
 ```ts
 gatesOnScopeStep({ path: 'x.yml', lines: ['      id: scope'] }); // false, until a step reads the answer
 ```
 */
function gatesOnScopeStep(workflow: Workflow,): boolean {
  /**
   The workflow's own text, which both markers are searched in.
   */
  const text = workflow.lines.join('\n',);
  return text.includes('id: scope',) && text.includes(scopeGate,);
}

/**
 Whether one workflow calls the scope program at all.

 @param workflow - the workflow to read

 @returns whether its text names the program

 @example
 ```ts
 callsScopeProgram({ path: 'x.yml', lines: [] }); // false
 ```
 */
function callsScopeProgram(workflow: Workflow,): boolean {
  return workflow.lines.join('\n',)
    .includes(SCOPE_PROGRAM,);
}

//endregion

await describe({
  name: 'merge-queue workflows',
  children: [
    it({
      name: 'are found in this repository, so the checks below cannot pass on an empty selection',
      fn: async function hasWorkflows() {
        expect(mergeGroupWorkflows.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'either filter no path or gate a path-filtered run on a diff of the same paths',
      fn: async function gatesEveryQueueRun() {
        const ungated = pathFilteredMergeGroupWorkflows.filter(function hasNoGate(workflow,) {
          return !gatesOnScopeStep(workflow,);
        },)
          .map(function name(workflow,) {
            return `${workflow.path}: lists paths on pull_request and gates no step on ${scopeGate}`;
          },);
        expect(ungated,).toEqual([],);
        /**
         How many workflows need a Scope step today: the ones a queue entry can skip work in.
         */
        const needingAStep = pathFilteredMergeGroupWorkflows.map(function pathOf(workflow,) {
          return workflow.path;
        },);
        expect(needingAStep,).toEqual(['.github/workflows/push-checks.yml',],);
      },
    },),
    it({
      name: 'call the scope program in no workflow, which is what the scope decision says today',
      fn: async function nothingCallsTheScopeProgram() {
        const callers = workflows.filter(callsScopeProgram,)
          .map(function pathOf(workflow,) {
            return workflow.path;
          },);
        expect(callers,).toEqual([],);
      },
    },),
  ],
},);
