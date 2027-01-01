/**
 The fixture both push-checks suites share: the stand-in `gh`, the two API answers it gives, one Git command in a
 fixture repository, and the reader of the answers a plan run wrote.

 The `gh` here is a stand-in and no claim about GitHub's behaviour rests on it. What it answers is the API's own form,
 copied from a capture of `gh api` on this repository and reduced to the fields the check chooser reads; what the plan
 computes from those answers is computed by Git in a real repository.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { text as readText, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

//region The stand-in `gh`

/**
 The script text a fixture writes as its own `gh`.

 It answers one `actions/workflows/.../runs` path from `answers/runs.json`, one `actions/runs/<id>/jobs` path from
 `answers/jobs-<id>.json`, and every other path by refusing. Every call it is given is appended to the file
 `STAND_IN_GH_CALLS` names, so an arm can prove what the check chooser asked for and how often. A path that holds the
 text `STAND_IN_GH_REFUSE_MATCHING` names is refused, and so is every path when `STAND_IN_GH_REFUSE` is `always`.

 A run list is narrowed as this repository's own list was seen to be on 2026-12-24: `status` takes a status or a
 conclusion, `created` takes `>=` and a moment, `per_page` cuts the page, and `total_count` counts every run the list
 matched, the ones past the page too. A cancelled run with no jobs file answers no job, as a run replaced while it waited
 does.

 @example
 ```ts
 await writeFile(join(standIn, 'gh'), STAND_IN_GH);
 ```
 */
export const STAND_IN_GH = `#!/usr/bin/env node
import { appendFileSync, existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const args = process.argv.slice(2);
const path = args.at(-1) ?? '';
appendFileSync(process.env.STAND_IN_GH_CALLS, path + '\\n');
const answers = process.env.STAND_IN_GH_ANSWERS;
if (process.env.STAND_IN_GH_REFUSE === 'always') process.exit(1);
const refused = process.env.STAND_IN_GH_REFUSE_MATCHING ?? '';
if (refused !== '' && path.includes(refused)) process.exit(1);
const runs = /actions\\/workflows\\/[^/]+\\/runs/u;
const jobs = /actions\\/runs\\/(?<id>[0-9]+)\\/jobs/u;
const listed = () => JSON.parse(readFileSync(join(answers, 'runs.json'), 'utf8')).workflow_runs;
if (runs.test(path)) {
  const query = new URL(path, 'https://stand-in.invalid/').searchParams;
  const status = query.get('status');
  const created = query.get('created');
  const matched = listed()
    .filter((run) => status === null || run.status === status || run.conclusion === status)
    .filter((run) => created === null || Date.parse(run.created_at) >= Date.parse(created.slice('>='.length)));
  const page = matched.slice(0, Number(query.get('per_page') ?? 30));
  process.stdout.write(JSON.stringify({ total_count: matched.length, workflow_runs: page }));
  process.exit(0);
}
const job = jobs.exec(path);
if (job?.groups !== undefined) {
  const file = join(answers, 'jobs-' + job.groups.id + '.json');
  if (existsSync(file)) {
    process.stdout.write(readFileSync(file, 'utf8'));
    process.exit(0);
  }
  const replaced = listed().some((run) => String(run.id) === job.groups.id && run.conclusion === 'cancelled');
  if (!replaced) process.exit(1);
  process.stdout.write(JSON.stringify({ total_count: 0, jobs: [] }));
  process.exit(0);
}
process.exit(2);
`;

//endregion The stand-in `gh`

//region The two answers the stand-in gives

/**
 One run list answer, copied from `gh api
 repos/Aquaticats/Monochromatic/actions/workflows/advisory-core.yml/runs?per_page=2` at 2026-12-06T13:57Z and reduced to
 the three fields `runsOf` reads. The reduction is this fixture's own text, not a claim about the API's shape.

 @param runs - each run's identifier, head commit and creation moment, newest first, with its status and conclusion
 when they are not a completed success

 @returns the answer as `gh api` writes it

 @example
 ```ts
 runsAnswerOf({ runs: [{ id: 7, headSha: 'a'.repeat(40), createdAt: '2026-12-06T17:07:59Z' }] });
 ```
 */
export function runsAnswerOf({
  runs,
}: {
  readonly runs: readonly {
    readonly id: number;
    readonly headSha: string;
    readonly createdAt: string;
    readonly status?: string;
    readonly conclusion?: string;
  }[];
},): string {
  return JSON.stringify({
    total_count: runs.length,
    workflow_runs: runs.map(function apiRunOf(run) {
      return {
        id: run.id,
        head_sha: run.headSha,
        created_at: run.createdAt,
        head_branch: 'main',
        event: 'push',
        status: run.status ?? 'completed',
        conclusion: run.conclusion ?? 'success',
      };
    },),
  },);
}

/**
 One run's jobs answer, in the shape the capture's `jobs` array holds and reduced to the fields `stepsOf` reads.

 @param jobs - each job's steps, as the workflow would name them

 @param jobConclusion - what every job of the answer concluded

 @returns the answer as `gh api` writes it

 @example
 ```ts
 jobsAnswerOf({ jobs: [[{ name: 'record lint m', conclusion: 'success' }]] });
 ```
 */
export function jobsAnswerOf({
  jobs,
  jobConclusion = 'success',
}: {
  readonly jobs: readonly (readonly {
    readonly name: string;
    readonly conclusion: string
  }[])[];
  readonly jobConclusion?: string;
},): string {
  return JSON.stringify({
    total_count: jobs.length,
    jobs: jobs.map(function apiJobOf(
      steps,
      at,
    ) {
      return {
        id: at + 1,
        name: `job ${String(at,) + 1}`,
        status: 'completed',
        conclusion: jobConclusion,
        steps: steps.map(function apiStepOf(
          step,
          number,
        ) {
          return {
            name: step.name,
            number: number + 1,
            status: 'completed',
            conclusion: step.conclusion,
          };
        },),
      };
    },),
  },);
}

//endregion The two answers the stand-in gives

//region The workflow's own fetch step

/**
 The workflow whose own fetch step the fixtures run.
 */
const WORKFLOW_PATH = join(
  fileURLToPath(new URL(
    '../../../../',
    import.meta.url,
  ),),
  '.github',
  'workflows',
  'push-checks.yml',
);

/**
 The step whose command brings the history the plan measures its ranges against.
 */
const FETCH_STEP_NAME = 'Fetch the history the ranges are measured against';

/**
 The arguments of the step that fetches the history, taken from the workflow file itself.

 The step is one `run:` line of one command with no quote in it, which is what the repository's shell rules ask of a
 workflow step; a line that stops being one command fails here instead of quietly running something else.

 @returns the arguments after `git`

 @throws {@link Error} when the workflow no longer holds that step as one unquoted command

 @example
 ```ts
 await workflowFetchArguments(); // ['fetch', '--no-tags', '--prune', 'origin', '+refs/heads/main:refs/remotes/origin/main']
 ```
 */
export async function workflowFetchArguments(): Promise<readonly string[]> {
  /**
   Every line of the workflow file.
   */
  const lines = (await readFile(
    WORKFLOW_PATH,
    'utf8',
  ))
    .split('\n',);
  /**
   Where the fetch step's own name stands.
   */
  const nameAt = lines.findIndex(function namesFetchStep(line: string,): boolean {
    return line.trim() === `- name: ${FETCH_STEP_NAME}`;
  },);
  if (nameAt === (-1)) throw new Error(`push-checks.yml no longer holds the step named "${FETCH_STEP_NAME}"`,);
  /**
   The step's own command, which is the first `run:` line below its name.
   */
  const runAt = lines.findIndex(function runsFetchStep(
    line: string,
    at: number,
  ): boolean {
    return (at > nameAt)
      && line
        .trim()
        .startsWith('run:',);
  },);
  if (runAt === (-1)) throw new Error(`the step "${FETCH_STEP_NAME}" runs no command`,);
  /**
   The command, as the step writes it.
   */
  const command = lines[runAt]
    ?.trim()
    .slice('run:'.length,)
    .trim()
    ?? '';
  if ((command.includes('"',)) || (command.includes('\'',))) {
    throw new Error(`the step "${FETCH_STEP_NAME}" is quoted, so this fixture cannot run it as one command: ${command}`,);
  }
  /**
   The command's own words, which are its program and its arguments.
   */
  const words = command.split(' ',)
    .filter(function hasText(word: string,): boolean {
      return word !== '';
    },);
  if ((words[0] !== 'git') || (words.length < 2)) {
    throw new Error(`the step "${FETCH_STEP_NAME}" is not one Git command: ${command}`,);
  }
  return words.slice(1,);
}

//endregion The workflow's own fetch step

//region One Git command, and the answers a run wrote

/**
 One Git command in a fixture repository, run with that fixture's own environment and its own Git configuration.

 The fixture's `HOME` and `XDG_RUNTIME_DIR` are its own folder under the harness scratch root, and `DBUS_SESSION_BUS_ADDRESS`
 is left out of the environment, so no Git command here reaches the account's session bus or its real home.

 @param folder - the fixture's own folder, which holds the `HOME` and the runtime folder this command is given

 @param checkout - the folder the command runs in

 @param args - the arguments after the program's name

 @param environment - any variables this one command needs on top of the fixture's own

 @returns what Git wrote and what it answered

 @example
 ```ts
 await gitIn({ folder, checkout, args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function gitIn({
  folder,
  checkout,
  args,
  environment = {},
}: {
  readonly folder: string;
  readonly checkout: string;
  readonly args: readonly string[];
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string
}> {
  /**
   The child, which is given no shell so no argument can become syntax.
   */
  const child = spawn(
    standingGitProgram,
    [...args,],
    {
      cwd: checkout,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      windowsHide: true,
      env: {
        ...fixtureGitEnvironment({
          runtimeDirectory: join(
            folder,
            'runtime',
          ),
        }),
        HOME: join(
          folder,
          'home',
        ),
        GIT_CONFIG_GLOBAL: join(
          folder,
          'missing-global-config',
        ),
        GIT_AUTHOR_NAME: 'Push-checks fixture',
        GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
        GIT_COMMITTER_NAME: 'Push-checks fixture',
        GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
        ...environment,
      },
    },
  );
  /**
   Both streams and the close event, collected as they arrive.
   */
  const [stdout, stderr, closed,] = await Promise.all([
    readText(child.stdout,),
    readText(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  /**
   The close event's own arguments, which no reader of them narrows for us.
   */
  const outcome: readonly unknown[] = closed;
  return {
    status: (typeof outcome[0]) === 'number' ? outcome[0] : 1,
    stdout,
    stderr,
  };
}

/**
 The value one output line holds.

 @param output - the whole output file a run appended to

 @param name - the line's own name

 @returns the value after the first `=`, or an empty string when no line names it

 @example
 ```ts
 answerOf({ output, name: 'check-lint-runs' }); // 'true'
 ```
 */
export function answerOf({
  output,
  name,
}: {
  readonly output: string;
  readonly name: string;
},): string {
  for (const line of output.split('\n',)) {
    if (line.startsWith(`${name}=`,)) return line.slice(name.length + 1,);
  }
  return '';
}

//endregion One Git command, and the answers a run wrote
