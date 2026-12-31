/**
 The loop of the heavy Linux jobs and the last job's comparison, run as the workflow runs them and joined by each job's
 own `outputs:` block.

 The join is where `.github/workflows/push-checks.yml` run 47671949236 (2026-12-06) lost every one of the ten fast-subset
 tasks: the job's `outputs:` block published `steps.<id>.outcome` for ten step ids no step of the job carried, so the last
 job read each task's own step as "unreported" while the loop itself had run and the record steps had passed. Three files
 meet in that seam, and no one of them could see it: the loop program (`ci-push-checks-heavy-linux.ts`) writes its
 answers, the workflow's `outputs:` block renames them, and the comparison program (`ci-push-checks-status.ts`) reads
 them. So this suite runs the two programs and resolves the job's outputs the way the runner does, and a name one of them
 writes and another reads is checked here rather than by the next push.

 Both programs run as the workflow runs them: the checked-in source, on the runner's own Node, with no dependency
 installed. The one stand-in is the Pants launcher the loop calls, because the loop's own work is Pants's.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, type SpawnSyncReturns, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  allJobs,
  CHECK_CATALOGUE,
  fastSubsetTasksOf,
  HEAVY_LINUX_JOBS,
  jobVariableOf,
  pantsTargetAddressOf,
  type PushCheck,
  type SubsetTask,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The two programs, the workflow, and the tasks this suite joins

/**
 The repository root, which a test file does not run from: a test file runs from its package folder.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The workflow whose heavy Linux jobs and last job meet here.
 */
const WORKFLOW_PATH = join(
  REPOSITORY_ROOT,
  '.github',
  'workflows',
  'push-checks.yml',
);

/**
 The loop program, run as the workflow starts it.
 */
const LOOP_PROGRAM = join(import.meta.dirname, 'ci-push-checks-heavy-linux.ts',);

/**
 The comparison program, run as the workflow starts it.
 */
const STATUS_PROGRAM = join(import.meta.dirname, 'ci-push-checks-status.ts',);

/**
 The tasks the loop runs, read out of the catalogue once because every case compares against them.
 */
const TASKS: readonly SubsetTask[] = fastSubsetTasksOf();

/**
 The heavy Linux jobs that carry fast-subset tasks and run the loop.
 */
const LOOP_JOBS: readonly string[] = HEAVY_LINUX_JOBS.filter(function isLoopJob(job: string,): boolean {
  return fastSubsetTasksOf({ job, },).length > 0;
},);

/**
 The step outcome the fixture pretends for a single-step heavy check it does not run: a push whose plan deselects a check
 starts no step, and the runner reports the step it skipped as `skipped`.
 */
const NOT_RUN_OUTCOME = 'skipped';

/**
 The word a task's own outcome carries when it passed, which the record steps and the comparison both test for.
 */
const SUCCEEDED = 'success';

/**
 The word a task's own outcome carries when it failed.
 */
const FAILED = 'failure';

/**
 The lead of the expression that republishes one of the loop's own answers.
 */
const LOOP_ANSWER_LEAD = '${{ steps.tasks.outputs.';

/**
 The lead of the expression that republishes a step's own outcome.
 */
const STEP_LEAD = '${{ steps.';

/**
 The tail of an expression that names a step's outcome.
 */
const STEP_OUTCOME_TAIL = '.outcome }}';

/**
 The tail of every expression whose value is one of the loop's own answers.
 */
const EXPRESSION_TAIL = ' }}';

/**
 The workflow's lines, which two readers below walk.
 */
const WORKFLOW_LINES: readonly string[] = (await readFile(
  WORKFLOW_PATH,
  'utf8',
)).split('\n',);

/**
 The job the catalogue gives one task of the loop.

 @param id - the task's check id

 @returns the job's id

 @throws {@link Error} When the catalogue names no such check

 @example
 ```ts
 jobOfTask({ id: 'unit-logger-core' }); // 'heavy-linux'
 ```
 */
function jobOfTask({ id, }: { readonly id: string; },): string {
  /**
   The check of that id.
   */
  const check = CHECK_CATALOGUE.find(function isCheck(candidate: PushCheck,): boolean {
    return candidate.id === id;
  },);
  if (check === undefined) throw new Error(`the catalogue names no check ${id}`,);
  return check.job;
}

//endregion The two programs, the workflow, and the tasks this suite joins

//region Reading the heavy Linux jobs out of the workflow

/**
 How many spaces start a line.
 */
function indentOf(line: string,): number {
  return line.length - line.trimStart()
    .length;
}

/**
 The lines of the block a key opens, ending at the first structure line indented no deeper than the key.

 A comment is never a line of the structure: YAML strips it before the runner reads the file, so the reader skips one
 where it looks for where a block ends.

 @param options - the lines to read, and where the key stands among them

 @returns the key's own block, without the key line

 @example
 ```ts
 blockBelow({ lines: ['outputs:', '  a: b'], at: 0 });
 ```
 */
function blockBelow({
  lines,
  at,
}: {
  readonly lines: readonly string[];
  readonly at: number;
},): readonly string[] {
  /**
   Every line after the key.
   */
  const below = lines.slice(
    at + 1,
  );
  /**
   Where the block ends: the first line that is not blank and not deeper than the key.
   */
  const end = below.findIndex(function isOutside(line: string,): boolean {
    return (line.trim() !== '') && (!line.trim()
      .startsWith('#',)) && (indentOf(line,) <= indentOf(lines[at] ?? '',));
  },);
  return end === (-1) ? below : below.slice(
    0,
    end,
  );
}

/**
 Whether a character may stand in a name the workflow writes: a letter, a digit, an underscore or a hyphen.

 @param character - the character to read

 @returns whether a key or a step id may hold it

 @example
 ```ts
 isNameCharacter('a'); // true
 ```
 */
function isNameCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_') || (character === '-');
}

/**
 Whether a whole word names what the workflow writes, which is a key of a block or a step id.

 @param word - the word to read

 @returns whether every character of it may stand in a name

 @example
 ```ts
 isName('build-logger-core'); // true
 ```
 */
function isName(word: string,): boolean {
  if (word === '') return false;
  for (let at = 0; at < word.length; at += 1) {
    if (!isNameCharacter(word.charAt(at,),)) return false;
  }
  return true;
}

/**
 The name an expression of the workflow holds between its lead and its tail, or an empty string when the expression is
 another shape.

 @param options - the expression, and the text it opens and closes with

 @returns the name, or an empty string

 @example
 ```ts
 nameAfterLead({ text: '${{ steps.tasks.outputs.unit-logger-core-outcome }}', lead: LOOP_ANSWER_LEAD, tail: EXPRESSION_TAIL });
 ```
 */
function nameAfterLead({
  text,
  lead,
  tail,
}: {
  readonly text: string;
  readonly lead: string;
  readonly tail: string;
},): string {
  if ((!text.startsWith(lead,)) || (!text.endsWith(tail,))) return '';
  /**
   The name between the lead and the tail.
   */
  const name = text.slice(
    lead.length,
    text.length - tail.length,
  );
  return isName(name,) ? name : '';
}

/**
 One field of a YAML block: the name before its first colon, and the value after it.
 */
type Field = {
  /**
   The key the field opens with.
   */
  readonly name: string;
  /**
   What the field holds, without the spaces around it.
   */
  readonly value: string;
};

/**
 Every field one block holds at one indentation, in the order the block writes them.

 A field answers only at its own indentation, so a line of a deeper block or of a shallower one is left out, and so is a
 comment and a line that opens no key.

 @param options - the block's lines, and the indentation its fields stand at

 @returns each field at that indentation, and no entry for a line that holds none

 @example
 ```ts
 fieldsAt({ lines: ['      event: ${{ steps.plan.outputs.event }}'], indent: 6 });
 ```
 */
function fieldsAt({
  lines,
  indent,
}: {
  readonly lines: readonly string[];
  readonly indent: number;
},): readonly Field[] {
  /**
   The spaces a field of this block opens with.
   */
  const lead = ' '.repeat(indent,);
  /**
   Every field read so far.
   */
  const fields: Field[] = [];
  for (const line of lines) {
    if (!line.startsWith(lead,)) continue;
    /**
     The line without those spaces.
     */
    const rest = line.slice(lead.length,);
    if ((rest.trim() === '') || rest.startsWith(' ',)) continue;
    /**
     Where the field's name ends.
     */
    const colonAt = rest.indexOf(':',);
    if (colonAt <= 0) continue;
    /**
     The field's name.
     */
    const name = rest.slice(
      0,
      colonAt,
    );
    if (!isName(name,)) continue;
    fields.push({
      name,
      value: rest.slice(colonAt + 1,)
        .trim(),
    },);
  }
  return fields;
}

/**
 One heavy Linux job's own lines, without its key.

 @param job - the job's id

 @throws {@link Error} When the workflow declares no such job, which would make every case below vacuous

 @returns the job's lines

 @example
 ```ts
 jobLinesOf({ job: 'heavy-linux' });
 ```
 */
function jobLinesOf({ job, }: { readonly job: string; },): readonly string[] {
  /**
   Where the job's own key stands.
   */
  const keyAt = WORKFLOW_LINES.indexOf(`  ${job}:`,);
  if (keyAt === (-1)) throw new Error(`${WORKFLOW_PATH} declares no job named ${job}`,);
  return blockBelow({
    lines: WORKFLOW_LINES,
    at: keyAt,
  },);
}

/**
 One entry of a job's `outputs:` block: the name the job publishes, and the expression it reads.

 @param job - the job's id

 @returns each entry, in the order the block declares them

 @throws {@link Error} When the job declares no `outputs:` block

 @example
 ```ts
 jobOutputs({ job: 'heavy-linux' });
 ```
 */
function jobOutputs({ job, }: { readonly job: string; },): ReadonlyMap<string, string> {
  /**
   The job's own lines.
   */
  const jobLines = jobLinesOf({ job, },);
  /**
   Where the outputs key stands among them.
   */
  const keyAt = jobLines.findIndex(function isOutputs(line: string,): boolean {
    return line.trim() === 'outputs:';
  },);
  if (keyAt === (-1)) throw new Error(`the ${job} job declares no outputs`,);
  /**
   Each entry's name and the expression it reads.
   */
  const entries = new Map<string, string>();
  for (const field of fieldsAt({
    lines: blockBelow({
      lines: jobLines,
      at: keyAt,
    },),
    indent: 6,
  },)) {
    entries.set(field.name, field.value,);
  }
  return entries;
}

/**
 The ids of the steps the job declares, which is what `steps.<id>` can name.

 @returns the ids

 @example
 ```ts
 stepIdsOf({ jobLines: jobLinesOf({ job: 'heavy-linux' }) });
 ```
 */
function stepIdsOf({ jobLines, }: { readonly jobLines: readonly string[]; },): ReadonlySet<string> {
  /**
   Each step's own `id:`, one depth below the step's dash.
   */
  const ids = new Set<string>();
  for (const field of fieldsAt({
    lines: jobLines,
    indent: 8,
  },)) {
    if (field.name === 'id') ids.add(field.value,);
  }
  return ids;
}

/**
 The guard of one check's record step in its job, which is the condition the record is written under.

 @param options - the job's lines and the check whose record step is read

 @returns the step's `if:` text, or an empty string when the job carries no such record step

 @example
 ```ts
 recordGuardOf({ jobLines, check });
 ```
 */
function recordGuardOf({
  jobLines,
  check,
}: {
  readonly jobLines: readonly string[];
  readonly check: PushCheck;
},): string {
  /**
   Where the step that records this check begins.
   */
  const openAt = jobLines.findIndex(function isTheRecord(line: string,): boolean {
    return line.startsWith(`      - name: record ${check.id} `,);
  },);
  if (openAt === (-1)) return '';
  /**
   Every line after the step's own opening line.
   */
  const rest = jobLines.slice(
    openAt + 1,
  );
  /**
   Where the next step begins, or nothing when this is the job's last step.
   */
  const nextAt = rest.findIndex(function isNextStep(line: string,): boolean {
    return line.startsWith('      - ',);
  },);
  /**
   The step's own lines.
   */
  const stepLines = nextAt === (-1) ? rest : rest.slice(
    0,
    nextAt,
  );
  for (const field of fieldsAt({
    lines: stepLines,
    indent: 8,
  },)) {
    if (field.name === 'if') return field.value;
  }
  return '';
}

//endregion Reading the heavy Linux jobs out of the workflow

//region A fixture that runs the loop and the comparison

/**
 The stand-in for the repository's `pants`, and a stand-in only: it records the target it was given and ends with the
 status the fixture asks for, so what the cases read is the loop program's own answers and not Pants's.
 */
const STAND_IN_TASK_RUN = `#!/usr/bin/env node
import { appendFileSync } from 'node:fs';

const task = process.argv.at(-1) ?? '';
appendFileSync(process.env.STAND_IN_TASK_RUN_CALLS, task + '\\n');
process.exit(task === process.env.STAND_IN_TASK_RUN_FAILING ? 1 : 0);
`;

/**
 One fixture: its own folder, its own `home` and runtime directories and the stand-in task runner.
 */
type Fixture = AsyncDisposable & {
  /**
   The fixture's own folder.
   */
  readonly folder: string;
  /**
   Where every task the stand-in runner was given is recorded.
   */
  readonly taskCalls: string;
};

/**
 Creates one fixture, with its own `HOME` and `XDG_RUNTIME_DIR` so nothing it runs reads or writes the real ones.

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
  const folder = await mkdtemp(join(scratchRoot(), 'ci-push-checks-loop-status-',),);
  await chmod(folder, 0o700,);
  /**
   The folder the stand-in task runner lives in, which goes first on `PATH`.
   */
  const standIn = join(folder, 'stand-in',);
  await mkdir(standIn, { mode: 0o700, },);
  await writeFile(join(standIn, 'pants',), STAND_IN_TASK_RUN,);
  await chmod(join(standIn, 'pants',), 0o755,);
  await mkdir(join(folder, 'home',),);
  await mkdir(join(folder, 'runtime',),);
  /**
   Where every task the stand-in runner was given is recorded.
   */
  const taskCalls = join(folder, 'task-calls',);
  await writeFile(taskCalls, '',);
  return {
    folder,
    taskCalls,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The environment every program of a fixture runs with: the stand-in runner first on `PATH`, the fixture's own `HOME` and
 runtime directory, and the loop's answers going to its own file.

 @param options - the fixture

 @returns the environment

 @example
 ```ts
 environmentOf({ fixture });
 ```
 */
function environmentOf({ fixture, }: { readonly fixture: Fixture; },): Readonly<Record<string, string>> {
  return {
    PATH: `${join(fixture.folder, 'stand-in',)}:${process.env.PATH ?? '/usr/bin:/bin'}`,
    HOME: join(fixture.folder, 'home',),
    XDG_RUNTIME_DIR: join(fixture.folder, 'runtime',),
    STAND_IN_TASK_RUN_CALLS: fixture.taskCalls,
  };
}

/**
 One run of the loop program in one job, as the workflow starts it, with a fresh output file as each step has.

 @param options - the fixture, the job, the tasks the check chooser selected, and the one task whose run fails

 @returns its status, its own output, and the answers it appended

 @example
 ```ts
 await runLoop({ fixture, job: 'heavy-linux', selected, failingTask: '' });
 ```
 */
async function runLoop({
  fixture,
  job,
  selected,
  failingTask,
}: {
  readonly fixture: Fixture;
  readonly job: string;
  readonly selected: readonly string[];
  readonly failingTask: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly output: ReadonlyMap<string, string>;
}> {
  /**
   The file this job's loop appends its answers to, which starts empty.
   */
  const loopOutput = join(fixture.folder, `loop-output-${job}`,);
  await writeFile(loopOutput, '',);
  /**
   What the step answered.
   */
  const done: SpawnSyncReturns<string> = spawnSync(
    process.execPath,
    [LOOP_PROGRAM,],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
      env: {
        ...environmentOf({ fixture, },),
        CHECKS_RUN: selected.join(' ',),
        GITHUB_JOB: job,
        GITHUB_OUTPUT: loopOutput,
        STAND_IN_TASK_RUN_FAILING: failingTask,
      },
    },
  );
  return {
    status: done.status ?? 1,
    stdout: done.stdout,
    output: answersOf({ text: await readFile(loopOutput, 'utf8',), },),
  };
}

/**
 The `name=value` answers one step appended, each name once as the runner reads them.

 @param options - the whole file the step appended to

 @returns each name's value

 @example
 ```ts
 answersOf({ text: 'unit-logger-core-outcome=success\n' });
 ```
 */
function answersOf({ text, }: { readonly text: string; },): ReadonlyMap<string, string> {
  /**
   Each answer, in the order the step wrote them.
   */
  const answers = new Map<string, string>();
  for (const line of text.split('\n',)) {
    /**
     Where the name ends.
     */
    const equalsAt = line.indexOf('=',);
    if (equalsAt <= 0) continue;
    answers.set(
      line.slice(
        0,
        equalsAt,
      ),
      line.slice(equalsAt + 1,),
    );
  }
  return answers;
}

/**
 The job's `outputs` block, resolved the way the runner resolves it against one run of the loop.

 A `steps.tasks.outputs.<name>` entry takes the value the loop appended under that name, and an entry naming a step's own
 outcome takes that outcome. A name no step of the job carries resolves to nothing, which is the state that made every
 task read as "unreported" on the 2026-12-06 run, so it is collected instead of silently dropped.

 @param options - one run's answers, and the job

 @returns the job's outputs, and every entry that reads a name the job does not give

 @example
 ```ts
 resolvedOutputsOf({ answers, job: 'heavy-linux' });
 ```
 */
function resolvedOutputsOf({
  answers,
  job,
}: {
  readonly answers: ReadonlyMap<string, string>;
  readonly job: string;
},): {
  readonly outputs: Readonly<Record<string, string>>;
  readonly unresolved: readonly string[];
} {
  /**
   The ids of the steps the job declares.
   */
  const stepIds = stepIdsOf({ jobLines: jobLinesOf({ job, },), },);
  /**
   The job's outputs, as the runner hands them to the next job.
   */
  const outputs: Record<string, string> = {};
  /**
   Every entry whose expression names something the job does not give.
   */
  const unresolved: string[] = [];
  for (const [name, expression,] of jobOutputs({ job, },)) {
    /**
     The loop's own answer the entry republishes.
     */
    const fromLoop = nameAfterLead({
      text: expression,
      lead: LOOP_ANSWER_LEAD,
      tail: EXPRESSION_TAIL,
    },);
    if (fromLoop !== '') {
      outputs[name] = answers.get(fromLoop,) ?? '';
      continue;
    }
    /**
     The step whose own outcome the entry republishes.
     */
    const id = nameAfterLead({
      text: expression,
      lead: STEP_LEAD,
      tail: STEP_OUTCOME_TAIL,
    },);
    if (id === '') {
      unresolved.push(`${name} reads an expression this fixture does not resolve: ${expression}`,);
      continue;
    }
    if (!stepIds.has(id,)) {
      unresolved.push(`${name} reads steps.${id}.outcome, and no step of ${job} carries that id`,);
      continue;
    }
    outputs[name] = NOT_RUN_OUTCOME;
  }
  return {
    outputs,
    unresolved,
  };
}

/**
 The loop of every heavy Linux job, each run as its job runs it, with each job's outputs resolved.

 @param options - the fixture, the tasks the check chooser selected, and the one task whose run fails

 @returns each job's run and outputs, by job id, and every output entry that reads a name its job does not give

 @example
 ```ts
 await runLoops({ fixture, selected, failingTask: '' });
 ```
 */
async function runLoops({
  fixture,
  selected,
  failingTask,
}: {
  readonly fixture: Fixture;
  readonly selected: readonly string[];
  readonly failingTask: string;
},): Promise<{
  readonly statusByJob: ReadonlyMap<string, number>;
  readonly stdoutByJob: ReadonlyMap<string, string>;
  readonly answers: ReadonlyMap<string, string>;
  readonly outputsByJob: ReadonlyMap<string, Readonly<Record<string, string>>>;
  readonly unresolved: readonly string[];
}> {
  /**
   Every job's run, the jobs side by side as the runner runs them.
   */
  const runs = await Promise.all(HEAVY_LINUX_JOBS.map(async function runJob(job: string,) {
    if (!LOOP_JOBS.includes(job,)) {
      return {
        job,
        loop: undefined,
        resolved: resolvedOutputsOf({
          answers: new Map<string, string>(),
          job,
        },),
      };
    }
    /**
     This job's loop.
     */
    const loop = await runLoop({
      fixture,
      job,
      selected,
      failingTask,
    },);
    return {
      job,
      loop,
      resolved: resolvedOutputsOf({
        answers: loop.output,
        job,
      },),
    };
  },),);
  return {
    statusByJob: new Map(runs.flatMap(function statusOf(run,) {
      return run.loop === undefined ? [] : [[run.job, run.loop.status,] as const,];
    },),),
    stdoutByJob: new Map(runs.flatMap(function stdoutOf(run,) {
      return run.loop === undefined ? [] : [[run.job, run.loop.stdout,] as const,];
    },),),
    answers: new Map(runs.flatMap(function answersOfJob(run,) {
      return run.loop === undefined ? [] : [...run.loop.output,];
    },),),
    outputsByJob: new Map(runs.map(function outputsOf(run,) {
      return [run.job, run.resolved.outputs,] as const;
    },),),
    unresolved: runs.flatMap(function unresolvedOf(run,) {
      return run.resolved.unresolved;
    },),
  };
}

/**
 One run of the comparison program, given what the check chooser answered and what the jobs gave.

 @param options - the fixture, the plan's answers, each heavy Linux job's outputs, and the conclusions of the plan and
   quick jobs and of the heavy Linux jobs, `success` for a job none is given for

 @returns the program's status, its standard output and its standard error

 @example
 ```ts
 await runStatus({ fixture, plan, outputsByJob, quickResult: 'success' });
 ```
 */
async function runStatus({
  fixture,
  plan,
  outputsByJob,
  quickResult,
  planResult = 'success',
  quickOutputs = {},
  resultByJob = new Map(),
  extraEnvironment = {},
}: {
  readonly fixture: Fixture;
  readonly plan: Readonly<Record<string, string>>;
  readonly outputsByJob: ReadonlyMap<string, Readonly<Record<string, string>>>;
  readonly quickResult: string;
  readonly planResult?: string;
  readonly quickOutputs?: Readonly<Record<string, string>>;
  readonly resultByJob?: ReadonlyMap<string, string>;
  readonly extraEnvironment?: Readonly<Record<string, string>>;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   Every other job's answer, which is a job this fixture does not run and the runner therefore reports as skipped.
   */
  const otherJobs: Record<string, string> = {};
  for (const job of allJobs()) {
    if (HEAVY_LINUX_JOBS.includes(job,)) continue;
    otherJobs[jobVariableOf({ job, suffix: '_RESULT', },)] = NOT_RUN_OUTCOME;
    otherJobs[jobVariableOf({ job, suffix: '_OUTPUTS', },)] = '{}';
  }
  /**
   What the heavy Linux jobs gave.
   */
  const heavyJobs: Record<string, string> = {};
  for (const job of HEAVY_LINUX_JOBS) {
    heavyJobs[jobVariableOf({ job, suffix: '_RESULT', },)] = resultByJob.get(job,) ?? 'success';
    heavyJobs[jobVariableOf({ job, suffix: '_OUTPUTS', },)] = JSON.stringify(outputsByJob.get(job,) ?? {},);
  }
  /**
   What the step answered.
   */
  const done: SpawnSyncReturns<string> = spawnSync(
    process.execPath,
    [STATUS_PROGRAM,],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
      env: {
        ...environmentOf({ fixture, },),
        PLAN: JSON.stringify(plan,),
        CHOOSE_CHECKS_RESULT: planResult,
        QUICK_RESULT: quickResult,
        QUICK_OUTPUTS: JSON.stringify(quickOutputs,),
        ...heavyJobs,
        ...otherJobs,
        ...extraEnvironment,
      },
    },
  );
  return {
    status: done.status ?? 1,
    stdout: done.stdout,
    stderr: done.stderr,
  };
}

/**
 The check chooser's own answers for a run that selected every task of the loop, which is what this fixture's loops
 select.

 @param options - the task ids the check chooser selected

 @returns the answers the plan step appends

 @example
 ```ts
 planOf({ selected: TASK_IDS });
 ```
 */
function planOf({ selected, }: { readonly selected: readonly string[]; },): Readonly<Record<string, string>> {
  /**
   The plan's answers, one group per selected check.
   */
  const plan: Record<string, string> = {
    'checks-run': selected.join(' ',),
  };
  for (const id of selected) {
    plan[`check-${id}-runs`] = 'true';
    plan[`check-${id}-record`] = 'on-success';
    plan[`check-${id}-fail`] = 'false';
    plan[`check-${id}-reason`] = 'a selected fast-subset task, which this fixture selects';
  }
  return plan;
}

//endregion A fixture that runs the loop and the comparison

await describe({
  name: 'the loop of the heavy Linux jobs and the last job meet on each job\'s own outputs',
  children: [
    //region The seam itself
    it({
      name: 'publishes each task under the name the loop writes and the comparison reads, and names no step the job does not carry',
      fn: async () => {
        await using fixture = await createFixture();
        /**
         The task ids the loop selected, which is every task of the fast subsets.
         */
        const selected = TASKS.map(function idOf(task: SubsetTask,): string {
          return task.id;
        },);
        expect(selected.length,).toBeGreaterThan(1,);
        /**
         Each job's loop, with every task passing.
         */
        const loops = await runLoops({
          fixture,
          selected,
          failingTask: '',
        },);
        for (const job of LOOP_JOBS) {
          expect(loops.statusByJob.get(job,),).toBe(0,);
          /**
           How many tasks the catalogue gives the job.
           */
          const inJob = fastSubsetTasksOf({ job, },).length;
          // The control: a loop that ran nothing would leave every assertion below true for the wrong reason.
          expect(inJob,).toBeGreaterThan(0,);
          expect(loops.stdoutByJob.get(job,),).toContain(`${job}: ${String(inJob,)} of ${String(inJob,)} fast-subset tasks selected`,);
        }
        expect(loops.unresolved,).toEqual([],);
        for (const task of TASKS) {
          /**
           The job the catalogue gives the task, whose outputs the last job reads it from.
           */
          const job = jobOfTask({ id: task.id, },);
          expect(loops.outputsByJob.get(job,)
            ?.[`${task.id}-outcome`],).toBe(SUCCEEDED,);
        }
      },
    },),
    it({
      name: 'guards every task\'s record by the same outcome the loop writes, so the record and the status judge one value',
      fn: async () => {
        /**
         Every task whose record step does not read the outcome the loop writes.
         */
        const unread: string[] = [];
        for (const check of CHECK_CATALOGUE) {
          if (!TASKS.some(function isLooped(task: SubsetTask,): boolean {
            return task.id === check.id;
          },)) continue;
          /**
           The condition the check's record step runs under, in the job the catalogue gives the check.
           */
          const guard = recordGuardOf({
            jobLines: jobLinesOf({ job: check.job, },),
            check,
          },);
          if (!guard.includes(`steps.tasks.outputs.${check.id}-outcome == '${SUCCEEDED}'`,)) {
            unread.push(`${check.id}: ${guard === '' ? 'no record step' : guard}`,);
          }
        }
        expect(unread,).toEqual([],);
      },
    },),
    //endregion The seam itself
    //region What the comparison makes of the loop's answers
    it({
      name: 'reads every task of a green loop as passed, and the commit as green',
      fn: async () => {
        await using fixture = await createFixture();
        /**
         The task ids the loop selected.
         */
        const selected = TASKS.map(function idOf(task: SubsetTask,): string {
          return task.id;
        },);
        /**
         Each job's loop, with every task passing.
         */
        const loops = await runLoops({
          fixture,
          selected,
          failingTask: '',
        },);
        /**
         The last job's own answer.
         */
        const status = await runStatus({
          fixture,
          plan: planOf({ selected, },),
          outputsByJob: loops.outputsByJob,
          quickResult: 'success',
        },);
        expect(status.status,).toBe(0,);
        for (const id of selected) {
          expect(status.stdout,).toContain(`passed     ${id}:`,);
        }
        /**
         The checks this fixture's plan did not select, which the comparison reports as not needed.
         */
        const notSelected = CHECK_CATALOGUE.length - selected.length;
        expect(status.stdout,).toContain(`${String(selected.length,)} check(s) planned, ${String(notSelected,)} not needed at this commit`,);
        expect(status.stdout,).toContain('Every planned check passed',);
      },
    },),
    it({
      name: 'reads one failed task as failed, names it, and calls the commit red while its siblings still pass',
      fn: async () => {
        await using fixture = await createFixture();
        /**
         The task ids the loop selected.
         */
        const selected = TASKS.map(function idOf(task: SubsetTask,): string {
          return task.id;
        },);
        /**
         The one task whose run fails, and the check it belongs to.
         */
        const [failedTask,] = TASKS;
        if (failedTask === undefined) throw new Error('the catalogue names no fast-subset task',);
        const failed = failedTask.id;
        /**
         The job that runs it.
         */
        const failedJob = jobOfTask({ id: failed, },);
        /**
         Each job's loop, with that task failing and every other one passing.
         */
        const loops = await runLoops({
          fixture,
          selected,
          failingTask: pantsTargetAddressOf({ task: failedTask.task, },),
        },);
        for (const job of LOOP_JOBS) {
          expect(loops.statusByJob.get(job,),).toBe(job === failedJob ? 1 : 0,);
        }
        expect(loops.answers.get(`${failed}-outcome`,),).toBe(FAILED,);
        /**
         The tasks the loop recorded as passed, which is every selected task but the failed one.
         */
        const passed = selected.filter(function isOther(id: string,): boolean {
          return id !== failed;
        },);
        for (const id of passed) {
          expect(loops.answers.get(`${id}-outcome`,),).toBe(SUCCEEDED,);
        }
        /**
         The last job's own answer.
         */
        const status = await runStatus({
          fixture,
          plan: planOf({ selected, },),
          outputsByJob: loops.outputsByJob,
          quickResult: 'success',
          // The job's last step turns it red for the one failed task, which must not turn its siblings failed.
          resultByJob: new Map([[failedJob, FAILED,],],),
        },);
        expect(status.status,).toBe(1,);
        // The log starts with what did not pass and the job to read it in.
        expect(status.stdout.startsWith(`1 check(s) did not pass: ${failed} (job ${failedJob})\n  ${failed}, in the job "${failedJob}": `,),).toBe(true,);
        expect(status.stdout,).toContain(`failed     ${failed}:`,);
        expect(status.stdout,).toContain(`Its own step ended "${FAILED}"`,);
        for (const id of passed) {
          expect(status.stdout,).toContain(`passed     ${id}:`,);
        }
        expect(status.stderr,).toContain(`::error title=Checks that did not pass::${failed} (job ${failedJob}). This commit's status is red.`,);
      },
    },),
    it({
      name: 'names the quick job\'s own failure, which no check\'s outcome carries, and calls the commit red on it alone',
      fn: async () => {
        await using fixture = await createFixture();
        /**
         The task ids the loop selected.
         */
        const selected = TASKS.map(function idOf(task: SubsetTask,): string {
          return task.id;
        },);
        /**
         Each job's loop, with every task passing.
         */
        const loops = await runLoops({
          fixture,
          selected,
          failingTask: '',
        },);
        /**
         The last job's own answer, with the quick job red and every check green.
         */
        const status = await runStatus({
          fixture,
          plan: planOf({ selected, },),
          outputsByJob: loops.outputsByJob,
          quickResult: FAILED,
        },);
        expect(status.status,).toBe(1,);
        expect(status.stderr,).toContain(`::error::quick ended "${FAILED}"`,);
        expect(status.stderr,).toContain('No check is called failed, yet a job did not pass',);
        expect(status.stdout,).not.toContain('did not pass:',);
        for (const id of selected) {
          expect(status.stdout,).toContain(`passed     ${id}:`,);
        }
      },
    },),
    it({
      name: 'names the check chooser job\'s own failure, which no check\'s outcome carries, and calls the commit red on it alone',
      fn: async () => {
        await using fixture = await createFixture();
        /**
         The task ids the loop selected.
         */
        const selected = TASKS.map(function idOf(task: SubsetTask,): string {
          return task.id;
        },);
        /**
         Each job's loop, with every task passing.
         */
        const loops = await runLoops({
          fixture,
          selected,
          failingTask: '',
        },);
        /**
         The last job's own answer, with the check chooser's job red and every check green.
         */
        const status = await runStatus({
          fixture,
          plan: planOf({ selected, },),
          outputsByJob: loops.outputsByJob,
          quickResult: 'success',
          planResult: FAILED,
        },);
        expect(status.status,).toBe(1,);
        expect(status.stderr,).toContain(`::error::choose-checks ended "${FAILED}"`,);
        expect(status.stderr,).toContain('No check is called failed, yet a job did not pass',);
        expect(status.stdout,).not.toContain('did not pass:',);
        for (const id of selected) {
          expect(status.stdout,).toContain(`passed     ${id}:`,);
        }
      },
    },),
    it({
      name: 'calls the commit red when a job that starts the registry publish failed, though no check did',
      fn: async () => {
        await using fixture = await createFixture();
        const selected = TASKS.map(function idOf(task: SubsetTask,): string {
          return task.id;
        },);
        const loops = await runLoops({
          fixture,
          selected,
          failingTask: '',
        },);
        const status = await runStatus({
          fixture,
          plan: planOf({ selected, },),
          outputsByJob: loops.outputsByJob,
          quickResult: 'success',
          extraEnvironment: {
            START_PUBLISH_AFTER_PACKAGE_TESTS_RESULT: FAILED,
            START_PUBLISH_AFTER_THE_OTHER_PACKAGE_CHECKS_RESULT: 'skipped',
          },
        },);
        expect(status.status,).toBe(1,);
        expect(status.stderr,).toContain(`::error::start-publish-after-package-tests ended "${FAILED}"`,);
        expect(status.stderr,).not
          .toContain('start-publish-after-the-other-package-checks',);
      },
    },),
    //endregion What the comparison makes of the loop's answers
  ],
},);
