/**
 Checks that a failure in one task of a fast subset of `.github/workflows/advisory-core.yml` still starts the tasks the
 step writes after it.

 That workflow's `Build fast subset` and `Unit fast subset` steps wrote one `task-run` line per task, and the runner runs
 a Linux step that names no shell as `bash -e {0}`, which stops at the first line whose status is non-zero. On
 2026-11-29 run 46257259129 failed at its fourth unit task, and its log holds `task-run [started]` four times: the two
 tasks after it never started, so the run said nothing about them.

 Each step's own `run:` text is taken out of the workflow and run in `bash -e` with a stand-in `task-run` on `PATH`, so
 what is checked is the script the runner would run and not a copy of it. One arm runs with no failure, and the others
 make one task at a time fail; every arm reads back every call the script made. A step that stopped at its first failure
 records fewer calls, and one that said nothing about the failure has no error annotation and no step-summary line
 naming it.

 The expected task list is read from the same script, which is the one thing this control cannot check on its own: a
 step whose script names no task at all is refused here instead of passing every tree.
 */
import { spawnSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Reading the step out of the workflow

/**
 The workflow whose fast-subset steps this control holds.
 */
const workflowPath = '.github/workflows/advisory-core.yml';

/**
 The steps whose tasks must all start, whatever the tasks before them did.
 */
const fastSubsetSteps: readonly string[] = [
  'Build fast subset',
  'Unit fast subset',
];

/**
 The repository root, which a test file does not run from: a test file runs from its package folder.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The workflow's text, read once because the arms this control runs are built from it before any test starts.
 */
const workflow = readFileSync(
  join(
    repositoryRoot,
    workflowPath,
  ),
  'utf8',
);

/**
 The options GitHub runs a Linux step that names no shell with: `bash -e {0}`, from the `defaults.run.shell` table of
 `https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax`.
 */
const stepShellOptions: readonly string[] = [
  '-e',
];

/**
 One step's `run:` body, with the workflow's own indentation removed.

 @param options - the workflow's text and the step's `name:`

 @returns the script the runner would write to a file and run

 @throws Error when the workflow holds no step of that name, or no body in it, because a control that found nothing
 would pass every tree

 @example
 ```ts
 stepScriptOf({ workflow, stepName: 'Build fast subset' });
 ```
 */
export function stepScriptOf({
  workflow: text,
  stepName,
}: {
  readonly workflow: string;
  readonly stepName: string;
},): string {
  /**
   The workflow's lines, which is what a `run: |` body is written in.
   */
  const lines = text.split('\n',);
  /**
   Where the step's own `name:` line sits.
   */
  const stepAt = lines.findIndex(function namesStep(line,) {
    return line.trim() === `- name: ${stepName}`;
  },);
  if (stepAt === (-1)) throw new Error(`${workflowPath} holds no step named \`${stepName}\``);
  /**
   Where that step's body starts, once its `run: |` is found.
   */
  let bodyAt = -1;
  for (const [at, line,] of lines.entries()) {
    if ((at > stepAt) && (line.trim() === 'run: |')) {
      bodyAt = at;
      break;
    }
  }
  if (bodyAt === (-1)) throw new Error(`the step ${stepName} of ${workflowPath} writes no \`run: |\` body`);
  /**
   The body's lines as the file indents them.
   */
  const collected: string[] = [];
  for (const line of lines.slice(bodyAt + 1,)) {
    /**
     How deep this line is indented, which says whether it still belongs to the body.
     */
    const depth = line.length - line.trimStart().length;
    if (line.trim() !== '' && depth <= 6) break;
    collected.push(line,);
  }
  while (collected.length > 0 && ((collected.at(-1) ?? '').trim() === '')) collected.pop();
  if (collected.length === 0) throw new Error(`the step ${stepName} of ${workflowPath} holds an empty body`);
  /**
   The indentation every body line shares, which the shell never sees.
   */
  const shared = Math.min(
    ...collected
      .filter(function hasText(line,) {
        return line.trim() !== '';
      },)
      .map(function depthOf(line,) {
        return line.length - line.trimStart().length;
      },),
  );
  return `${collected.map(function dedent(line,) {
    return line.slice(shared,);
  },).join('\n',)}\n`;
}

/**
 Every task a step's script names, in the order it names them.

 @param script - the step's `run:` body

 @returns one entry per distinct `//package/<path>:<task>` word

 @throws Error when the script names none, because such a step would pass every tree

 @example
 ```ts
 taskNamesOf('for task in //package/logger/core:build do\n');
 ```
 */
export function taskNamesOf(script: string,): readonly string[] {
  return [...new Set(
    [...script.matchAll(/\/\/package\/[A-Za-z0-9/-]+:[A-Za-z0-9:-]+/gu),]
      .map(function nameOf(match,) {
        return match[0];
      },),
  ),];
}

/**
 The tasks one step's script names.

 @param options - the workflow's text and the step to read

 @returns the tasks that step starts, in the order it starts them

 @throws Error when the step names no task

 @example
 ```ts
 stepTasksOf({ workflow, stepName: 'Unit fast subset' });
 ```
 */
export function stepTasksOf({
  workflow: text,
  stepName,
}: {
  readonly workflow: string;
  readonly stepName: string;
},): readonly string[] {
  /**
   The tasks that step's body names.
   */
  const tasks = taskNamesOf(stepScriptOf({
    workflow: text,
    stepName,
  },),);
  if (tasks.length === 0) throw new Error(`the step ${stepName} of ${workflowPath} names no task`);
  return tasks;
}

//endregion

//region A fixture with a stand-in task-run

/**
 A stand-in for `task-run`, and a stand-in only: it records the task it was given, prints the lifecycle lines in the form
 the real CLI writes them (`reportTask` in `package/monorepo-task/cli/src/run.ts` writes `task-run [<state>] "<task>"`),
 and exits 1 for the one task named in `STAND_IN_FAIL`. No claim about what a real task does rests on it.
 */
const standInTaskRun = `#!/usr/bin/env bash
printf '%s\\n' "$1" >> "$STAND_IN_RECORD"
printf 'task-run [started] "%s"\\n' "$1" >&2
if [ "$1" = "$STAND_IN_FAIL" ]; then
  printf 'task-run [failed] "%s"\\n' "$1" >&2
  exit 1
fi
printf 'task-run [completed] "%s"\\n' "$1" >&2
`;

/**
 A fixture folder and the folder its stand-in `task-run` sits in.
 */
type Fixture = AsyncDisposable & {
  /**
   The fixture's own folder.
   */
  readonly folder: string;
  /**
   The folder holding the stand-in `task-run`, which goes first on `PATH`.
   */
  readonly standInFolder: string;
};

/**
 Creates a fixture folder with a stand-in `task-run` in it.

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using fixture = await createFixture();
 ```
 */
async function createFixture(): Promise<Fixture> {
  /**
   The fixture's own folder, under the harness scratch root and never the system temporary directory.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    'advisory-core-fast-subsets-',
  ),);
  await chmod(
    folder,
    0o700,
  );
  /**
   Where the stand-in `task-run` sits.
   */
  const standInFolder = join(
    folder,
    'stand-in',
  );
  await mkdir(
    standInFolder,
    { mode: 0o700, },
  );
  /**
   The stand-in's own path.
   */
  const standInPath = join(
    standInFolder,
    'task-run',
  );
  await writeFile(
    standInPath,
    standInTaskRun,
  );
  await chmod(
    standInPath,
    0o755,
  );
  return {
    folder,
    standInFolder,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        { recursive: true, force: true, },
      );
    },
  };
}

/**
 What one run of a step's script recorded.

 The status is what the step's outcome follows from: "The runner will report the status of the step as fail/succeed
 based on this exit code" (`workflow-syntax`, "Custom shell"). The summary and the record are the two files the runner
 gives the step, the second standing in for what the real `task-run` would print.
 */
type RunOfStep = {
  /**
   The script's exit status.
   */
  readonly status: number | null;
  /**
   Every task the script started, in the order it started them.
   */
  readonly calls: readonly string[];
  /**
   What the step wrote to its summary file.
   */
  readonly summary: string;
  /**
   What the step printed.
   */
  readonly log: string;
};

/**
 Runs one step's script with a stand-in `task-run` that fails for one task.

 @param options - the fixture, the script, and the task to fail (empty for none)

 @returns the status, the calls, the summary and the log

 @example
 ```ts
 await runStepOf({ fixture, script, failingTask: '' });
 ```
 */
async function runStepOf({
  fixture,
  script,
  failingTask,
}: {
  readonly fixture: Fixture;
  readonly script: string;
  readonly failingTask: string;
},): Promise<RunOfStep> {
  /**
   A folder of this case's own, holding the script and the two files the runner would give the step.
   */
  const folder = await mkdtemp(join(
    fixture.folder,
    'case-',
  ),);
  const scriptPath = join(
    folder,
    'step.sh',
  );
  const recordPath = join(
    folder,
    'calls.txt',
  );
  const summaryPath = join(
    folder,
    'summary.md',
  );
  await writeFile(
    scriptPath,
    script,
  );
  await writeFile(recordPath, '',);
  await writeFile(summaryPath, '',);
  /**
   What `bash` made of the script, with every word it printed.
   */
  const done = spawnSync(
    '/usr/bin/env',
    [
      'bash',
      ...stepShellOptions,
      scriptPath,
    ],
    {
      env: {
        PATH: `${fixture.standInFolder}:/usr/bin:/bin`,
        GITHUB_STEP_SUMMARY: summaryPath,
        STAND_IN_RECORD: recordPath,
        STAND_IN_FAIL: failingTask,
      },
      encoding: 'utf8',
    },
  );
  return {
    status: done.status,
    calls: (await readFile(
      recordPath,
      'utf8',
    )).split('\n',)
      .filter(function hasText(line,) {
        return line !== '';
      },),
    summary: await readFile(
      summaryPath,
      'utf8',
    ),
    log: `${done.stdout}${done.stderr}`,
  };
}

//endregion

//region The arms one step is run with

/**
 One arm of a step's control: the task the stand-in refuses, or none at all.
 */
type Arm = {
  /**
   What the arm is called in the test name, said after `it`: `when <name>`.
   */
  readonly name: string;
  /**
   The task the stand-in refuses, or an empty string for the arm that refuses nothing.
   */
  readonly failingTask: string;
};

/**
 The task at one position of a step's list, as the failing task of an arm.

 @param options - the step's tasks, the position, and the arm's name

 @returns the arm failing that task

 @throws Error when the step names no task at that position, which would make the arm refuse nothing

 @example
 ```ts
 failingArmAt({ tasks: ['a'], at: 0, name: 'its first task' });
 ```
 */
function failingArmAt({
  tasks,
  at,
  name,
}: {
  readonly tasks: readonly string[];
  readonly at: number;
  readonly name: string;
},): Arm {
  /**
   The task the arm refuses.
   */
  const failingTask = tasks.at(at,);
  if (failingTask === undefined) throw new Error(`the step names no task at position ${String(at,)}`);
  return {
    name,
    failingTask,
  };
}

/**
 The arms one step's control runs, built from the tasks that step names.

 @param tasks - the tasks the step starts, in order

 @returns its first, middle and last task as failing arms, then the arm that fails nothing

 @example
 ```ts
 armsOf(['a', 'b', 'c']);
 ```
 */
export function armsOf(tasks: readonly string[],): readonly Arm[] {
  return [
    failingArmAt({
      tasks,
      at: 0,
      name: 'its first task fails',
    },),
    failingArmAt({
      tasks,
      at: Math.floor(tasks.length / 2),
      name: 'a middle task fails',
    },),
    failingArmAt({
      tasks,
      at: tasks.length - 1,
      name: 'its last task fails',
    },),
    {
      name: 'no task fails',
      failingTask: '',
    },
  ];
}

/**
 The non-empty lines of a step's summary file.

 @param summary - what the step appended to its summary file

 @returns each line's text, trimmed
 */
function summaryLinesOf(summary: string,): readonly string[] {
  return summary.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function hasText(line,) {
      return line !== '';
    },);
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: stepScriptOf.name,
      children: [
        it({
          name: 'reads a step\'s body out of the workflow, and refuses a workflow that holds no such step',
          fn: async () => {
            for (const stepName of fastSubsetSteps) {
              /**
               The body of that step, as the runner would write it to a file.
               */
              const script = stepScriptOf({
                workflow,
                stepName,
              },);
              expect(script,).toContain('task-run',);
              expect(script,).not.toContain('      - name:',);
            }
            /**
             What a workflow holding no step of that name answers, which is a refusal rather than an empty body.
             */
            let caught: unknown;
            try {
              stepScriptOf({
                workflow: '      - name: another step\n',
                stepName: 'Build fast subset',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('holds no step named',);
          },
        },),
      ],
    },),

    describe({
      name: taskNamesOf.name,
      children: [
        it({
          name: 'reads every task a body names in order, and refuses a body that names none',
          fn: async () => {
            expect(taskNamesOf('for task in //package/a/b:build //package/c/d:test\n',),).toStrictEqual([
              '//package/a/b:build',
              '//package/c/d:test',
            ],);
            /**
             What reading a step that names no task answers.
             */
            let caught: unknown;
            try {
              stepTasksOf({
                workflow: '      - name: Build fast subset\n        run: |\n          echo nothing\n',
                stepName: 'Build fast subset',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('names no task',);
          },
        },),
      ],
    },),

    ...fastSubsetSteps.map(function controlOf(stepName,) {
      /**
       The tasks the step names, which every arm of its control expects to see started.
       */
      const tasks = stepTasksOf({
        workflow,
        stepName,
      },);
      /**
       The script the runner would run for that step.
       */
      const script = stepScriptOf({
        workflow,
        stepName,
      },);
      return describe({
        name: `the ${stepName} step`,
        children: armsOf(tasks,).map(function armTest(arm,) {
          return it({
            name: `starts all ${String(tasks.length,)} tasks when ${arm.name}, and names each failure`,
            fn: async () => {
              await using fixture = await createFixture();
              /**
               What the step did in this arm.
               */
              const run = await runStepOf({
                fixture,
                script,
                failingTask: arm.failingTask,
              },);
              expect(run.calls,).toStrictEqual(tasks,);
              /**
               How many times the step's log says a task started, which is the count a hosted run's log is read for.
               */
              expect(run.log.split('task-run [started] ',).length - 1,).toBe(tasks.length,);
              /**
               The summary lines this step wrote, one per task.
               */
              const lines = summaryLinesOf(run.summary,);
              expect(lines.length,).toBe(tasks.length,);
              for (const task of tasks) {
                /**
                 The summary lines that name this task.
                 */
                const naming = lines.filter(function names(line,) {
                  return line.includes(task,);
                },);
                expect(naming.length,).toBe(1,);
                expect(naming[0],).toContain(task === arm.failingTask ? 'failed' : 'passed',);
              }
              if (arm.failingTask === '') {
                expect(run.status,).toBe(0,);
                expect(run.log,).not.toContain('::error::',);
                return;
              }
              expect(run.status,).toBe(1,);
              expect(run.log,).toContain(`::error::${arm.failingTask}`,);
            },
          },);
        },),
      },);
    },),

    describe({
      name: 'the steps Enforce advisory result reads',
      children: [
        it({
          name: 'keeps the two ids the enforcement step reads an outcome from',
          fn: async () => {
            expect(workflow,).toContain('steps.build.outcome',);
            expect(workflow,).toContain('steps.unit.outcome',);
          },
        },),
      ],
    },),
  ],
},);
