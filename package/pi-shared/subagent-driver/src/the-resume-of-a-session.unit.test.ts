/**
 The step that resumes one run's session: the note and its record are written, and the shared start sequence is called with one
 typed request that keeps the run's placement, changes its prompt and session, drops its run number and carries the next wake count.

 Every fixture is a folder of the test's own, and the shared start sequence is a seam, so no unit, worktree or Pi is started.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  WOKEN_ABOUT_FILE_NAME,
  type OwnWorkProcess,
  type WorktreeStartRequest,
  type WorktreeWakeStart,
  resumeTheSession,
} from '../dist/final/node/index.mjs';

/**
 A folder a test throws away.

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-resume-of-a-session-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one finished run whose summary names a session file.

 @param runsFolder - the folder the run lives in

 @param runName - the run folder's name

 @param sessionFile - the session file the summary names

 @example
 ```ts
 await writeFinishedRun({ runsFolder: '/runs', runName: 'a-1', sessionFile: '/sessions/a.jsonl' });
 ```
 */
async function writeFinishedRun({
  runsFolder,
  runName,
  sessionFile,
}: {
  readonly runsFolder: string;
  readonly runName: string;
  readonly sessionFile: string;
},): Promise<void> {
  /**
   The run's own folder.
   */
  const runFolder = join(
    runsFolder,
    runName,
  );
  await mkdir(runFolder, { recursive: true, },);
  await writeFile(
    join(runFolder, 'summary.json',),
    JSON.stringify({ endStats: { sessionFile, }, sessionStats: { sessionFile, }, },),
  );
  await writeFile(sessionFile, '',);
}

/**
 The typed wake a test hands the resume.

 @param start - the shared start sequence the resume calls

 @returns the typed wake

 @example
 ```ts
 const wake = aWake({ start });
 ```
 */
function aWake({
  start,
}: {
  readonly start: WorktreeWakeStart['start'];
},): WorktreeWakeStart {
  return {
    options: {
      name: 'a-round',
      branch: 'feat/a-round',
      base: 'main',
      cpuPercent: 400,
      memory: '6G',
      taskCount: 2_048,
      turnCap: 500,
      idleSeconds: 0,
      runsFolder: '/runs',
      checkoutFolder: '/repo',
      waitForTheGitWrapper: false,
    },
    placement: {
      provider: 'rate-limit-fallback',
      model: 'writer',
      wallSeconds: 7_200,
      noEnforceTaskTimeLimit: true,
      lines: ['pool: the placement line the first start printed',],
    },
    start,
  };
}

/**
 One process the run left working, which the note names and the record keeps.

 @returns the process

 @example
 ```ts
 const process = aWorkingProcess();
 ```
 */
function aWorkingProcess(): OwnWorkProcess {
  return {
    pid: 4_321,
    command: 'cargo',
    commandHead: 'cargo build',
    ageSeconds: 120,
    unitName: 'pi-a-round.service',
    startedSecondsAfterBoot: 1_000,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: resumeTheSession.name,
      children: [
        it({
          name: 'writes the note and its record and calls the shared start sequence with one typed request that keeps the placement and drops the run number',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The run folder the finished run wrote.
             */
            const runFolder = join(
              folder.path,
              'a-round-1',
            );
            /**
             The session file the summary names.
             */
            const sessionFile = join(
              folder.path,
              'a-session.jsonl',
            );
            await writeFinishedRun({
              runsFolder: folder.path,
              runName: 'a-round-1',
              sessionFile,
            },);
            /**
             What the shared start sequence was called with.
             */
            const requests: WorktreeStartRequest[] = [];
            /**
             What the resume answered.
             */
            const answer = await resumeTheSession({
              wake: aWake({
                start: async function start(request,) {
                  requests.push(request,);
                  return { status: 0, };
                },
              },),
              runFolder,
              runsFolder: folder.path,
              wakesSoFar: 1,
              stillWorking: [aWorkingProcess(),],
              waitedSeconds: 300,
              runStartedSecondsAfterBoot: 1_000,
            },);
            expect(answer,).toEqual({
              resumed: true,
              status: 0,
            },);
            expect(await readFile(join(runFolder, 'wake-prompt.md',), 'utf8',),).toContain('after 300 s',);
            expect(await readFile(join(runFolder, WOKEN_ABOUT_FILE_NAME,), 'utf8',),).toContain('4321 1000');
            expect(requests,).toHaveLength(1,);
            /**
             The one typed request the wake passed.
             */
            const [request,] = requests;
            expect(request,).toEqual({
              options: {
                name: 'a-round',
                branch: 'feat/a-round',
                base: 'main',
                cpuPercent: 400,
                memory: '6G',
                taskCount: 2_048,
                turnCap: 500,
                idleSeconds: 0,
                runsFolder: '/runs',
                checkoutFolder: '/repo',
                waitForTheGitWrapper: false,
                promptFile: join(runFolder, 'wake-prompt.md',),
              },
              session: sessionFile,
              placement: {
                provider: 'rate-limit-fallback',
                model: 'writer',
                wallSeconds: 7_200,
                noEnforceTaskTimeLimit: true,
                lines: [],
              },
              wakesSoFar: 2,
            },);
            expect('runNumber' in (request?.options ?? {}),).toBe(false,);
          },
        },),
        it({
          name: 'answers that the session could not be resumed when the summary names none, and starts nothing',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A finished run whose summary names no session file.
             */
            const runFolder = join(
              folder.path,
              'a-round-1',
            );
            await mkdir(runFolder, { recursive: true, },);
            await writeFile(join(runFolder, 'summary.json',), JSON.stringify({ endReason: 'idle', },),);
            /**
             Whether the shared start sequence was called.
             */
            let started = false;
            const answer = await resumeTheSession({
              wake: aWake({
                start: async function start() {
                  started = true;
                  return { status: 0, };
                },
              },),
              runFolder,
              runsFolder: folder.path,
              wakesSoFar: 0,
              stillWorking: [],
              waitedSeconds: 12,
              runStartedSecondsAfterBoot: 1_000,
            },);
            expect(answer.resumed,).toBe(false,);
            expect(answer.problem,).toContain('a-round-1',);
            expect(started,).toBe(false,);
          },
        },),
        it({
          name: 'reports the status a start that throws ended with instead of taking the launcher down with it',
          fn: async (ctx) => {
            await using folder = await makeFolder();
            /**
             The run folder whose summary names a session file.
             */
            const runFolder = join(
              folder.path,
              'a-round-1',
            );
            await writeFinishedRun({
              runsFolder: folder.path,
              runName: 'a-round-1',
              sessionFile: join(folder.path, 'a-session.jsonl',),
            },);
            ctx.sinon.stub(console, 'error',);
            /**
             What the resume answered when the shared start threw.
             */
            const answer = await resumeTheSession({
              wake: aWake({
                start: async function start() {
                  throw new Error('the worktree was refused',);
                },
              },),
              runFolder,
              runsFolder: folder.path,
              wakesSoFar: 0,
              stillWorking: [],
              waitedSeconds: 12,
              runStartedSecondsAfterBoot: 1_000,
            },);
            expect(answer,).toEqual({
              resumed: true,
              status: 1,
            },);
          },
        },),
      ],
    },),
  ],
},);
