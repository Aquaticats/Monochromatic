/**
 How lint tasks whose targets all run one repository tool are chosen for the job that holds that tool.

 A task is chosen by what its own bodies run, never by a list of task names. A package's lint task is chosen for the
 package tests job when every body runs one of the tools that package's runner needs. A crate's task is chosen for the
 Rust lint job when every body runs the SLINT viewer.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import type { BuildTarget, } from './ci-push-checks-build-targets.ts';
import { givenByBlock, } from './package-test-kinds-tasks.ts';
import {
  bodiesOf,
  isLintOrInspectTaskName,
} from './ci-push-checks-test-tasks.ts';

//region Constants

/**
 The repository tool that checks Slint files.
 */
export const SLINT_VIEWER_TOOL = 'slint-viewer';

/**
 The first word of the names of lint tasks.
 */
const LINT_FAMILY = 'lint';

//endregion Constants

//region Reading what a body runs

/**
 The words one body runs, read from its argument vector and inline scripts.

 @param body - the target that does the work

 @returns its word groups and scripts

 @example
 ```ts
 wordsOfBody({ body });
 ```
 */
function wordsOfBody(body: BuildTarget,): {
  readonly groups: readonly (readonly string[])[];
  readonly scripts: readonly string[];
} {
  return givenByBlock({ block: body.text, },);
}

/**
 The last segment of one path word.

 @param word - a word of a command

 @returns its last segment

 @example
 ```ts
 programNameOf('/usr/bin/tofu'); // 'tofu'
 ```
 */
function programNameOf(word: string,): string {
  return word.slice(Math.max(
    0,
    word.lastIndexOf('/',) + 1,
  ),);
}

/**
 Whether one body runs a program directly or in an inline script.

 @param body - the target that does the work

 @param program - the program's name

 @returns whether it runs it

 @example
 ```ts
 bodyRunsProgram({ body, program: 'slint-viewer' });
 ```
 */
function bodyRunsProgram({
  body,
  program,
}: {
  readonly body: BuildTarget;
  readonly program: string;
},): boolean {
  if (body.runnable === `//:${program}`) return true;
  /**
   What the body is given.
   */
  const given = wordsOfBody(body,);
  return given.groups
    .some(function groupRuns(group: readonly string[],): boolean {
      return (group.length > 0)
        && (programNameOf(group[0] ?? '',) === program);
    },)
    || given.scripts
      .some(function scriptRuns(script: string,): boolean {
        return script.includes(`'${program}'`,)
          || script.includes(`"${program}"`,);
      },);
}

/**
 Whether one task's own work runs a program in every body.

 @param targets - the targets of a `BUILD` file

 @param name - the target name

 @param program - the program's name

 @returns whether every body runs it

 @example
 ```ts
 taskRunsProgram({ targets, name: 'lint.slint', program: 'slint-viewer' });
 ```
 */
function taskRunsProgram({
  targets,
  name,
  program,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
  readonly program: string;
},): boolean {
  /**
   What does the task's own work.
   */
  const bodies = bodiesOf({
    targets,
    name,
  },);
  return (bodies.length > 0)
    && bodies.every(function runs(body: BuildTarget,): boolean {
      return bodyRunsProgram({
        body,
        program,
      },);
    },);
}

//endregion Reading what a body runs

//region Choosing lint tasks for jobs with their tools

/**
 The names of the lint tasks one `BUILD` file declares whose every body runs one program.

 @param targets - the targets of the file

 @param program - the program's name

 @returns each lint task name, ordered

 @example
 ```ts
 lintTaskNamesRunningProgram({ targets, program: 'slint-viewer' });
 ```
 */
export function lintTaskNamesRunningProgram({
  targets,
  program,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly program: string;
},): readonly string[] {
  return [...targets.keys(),]
    .filter(function isLintName(name: string,): boolean {
      return isLintOrInspectTaskName(name,)
        && ((name.split('.',)[0] ?? '') === LINT_FAMILY);
    },)
    .filter(function runsProgram(name: string,): boolean {
      return taskRunsProgram({
        targets,
        name,
        program,
      },);
    },)
    .toSorted();
}

/**
 The names of the lint tasks one `BUILD` file declares whose every body runs one of the given repository tools.

 @param targets - the targets of the file

 @param tools - the repository tool names

 @returns each lint task name, ordered

 @example
 ```ts
 lintTaskNamesRunningTools({ targets, tools: ['tofu'] }); // ['lint.tofu']
 ```
 */
export function lintTaskNamesRunningTools({
  targets,
  tools,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly tools: readonly string[];
},): readonly string[] {
  return [...targets.keys(),]
    .filter(function isLintName(name: string,): boolean {
      return isLintOrInspectTaskName(name,)
        && ((name.split('.',)[0] ?? '') === LINT_FAMILY);
    },)
    .filter(function runsOneTool(name: string,): boolean {
      return tools.some(function runsTool(tool: string,): boolean {
        return taskRunsProgram({
          targets,
          name,
          program: tool,
        },);
      },);
    },)
    .toSorted();
}

//endregion Choosing lint tasks for jobs with their tools
