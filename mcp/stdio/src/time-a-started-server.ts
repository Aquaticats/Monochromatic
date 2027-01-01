/**
 What a built server takes of the processor from its start to the answer that lists its tools,
 against a server that does nothing, for the speed tests of the packages that serve over this one.

 A client starts its servers when a session starts, and the session waits for their tools.
 A server's start is many times longer than the start of one that does nothing,
 so a busy computer stretches the two unevenly on the clock:
 on 2026-12-24, at a load of 116 to 137 on 30 threads, ten runs of one unchanged server read from 19 to 67 times.
 Processor time read from 23 to 35 times in the same hour, so processor time is what is compared.
 It holds no time the server spends waiting, on a timer, a network or a program it started.

 Node-only and for tests, so the package entry does not export it;
 import it by its own subpath, `@monochromatic-dev/mcp-stdio/ts/time-a-started-server.ts`.

 @module
 */

import {
  expectWithinTimesOfControl,
  type TimeAgainstControl,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type TimedProgramRun,
  timeAProgramRun,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run.ts';
import { protocolVersionRequest, } from './test-request.ts';

/**
 What a client writes when it starts a server: who are you, and what tools are there.
 */
export const TOOL_LIST_REQUEST_LINES: string = [
  protocolVersionRequest({
    id: 1,
    method: 'server/discover',
  },),
  protocolVersionRequest({
    id: 2,
    method: 'tools/list',
  },),
]
  .map(function asLine(request,): string {
    return `${JSON.stringify(request,)}\n`;
  },)
  .join('',);

/**
 Lines the two requests are answered with.
 */
const ANSWER_LINES = 2;

/**
 A server that answers every line it is sent with an empty result, run from the command line
 so that nothing is compiled for it: the floor any server written for Node pays.
 */
const DOING_NOTHING_SERVER = [
  'let held = \'\';',
  'process.stdin.setEncoding(\'utf8\');',
  'process.stdin.on(\'data\', (chunk) => {',
  '  held += chunk;',
  String.raw`  for (let end = held.indexOf('\n'); end !== -1; end = held.indexOf('\n')) {`,
  '    held = held.slice(end + 1);',
  String.raw`    process.stdout.write('{"result":{}}\n');`,
  '  }',
  '});',
]
  .join('\n',);

/**
 Thrown where the processor time of a started server cannot be read, which is any system without
 `/proc/<pid>/task/<tid>/schedstat`.
 */
export class NoProcessorTimeError extends Error {
  /**
   Builds the error naming the server.

   @param serverPath - server that was started
   */
  constructor(serverPath: string,) {
    super(`no processor time can be read for ${serverPath} on this system, so its start cannot be compared`,);
    this.name = 'NoProcessorTimeError';
  }
}

/**
 Thrown when a server answered a request with an error, or with no result,
 since a server that refuses at once would look fast.
 */
export class ServerDidNotAnswerWithResultsError extends Error {
  /**
   Builds the error naming the server and what it wrote.

   @param serverPath - server that was started

   @param outputText - what it wrote to standard output
   */
  constructor(
    {
      serverPath,
      outputText,
    }: {
      readonly serverPath: string;
      readonly outputText: string;
    },
  ) {
    super(`${serverPath} did not answer both requests with a result: ${JSON.stringify(outputText,)}`,);
    this.name = 'ServerDidNotAnswerWithResultsError';
  }
}

/**
 The processor time of a run that answered every request with a result.

 @param serverPath - server that was started, for the message

 @param run - finished run

 @returns milliseconds of processor time at the last answer

 @throws {@link ServerDidNotAnswerWithResultsError} when an answer is no result

 @throws {@link NoProcessorTimeError} where processor time cannot be read

 @example
 ```ts
 processorMillisecondsOfAnswering({ serverPath, run, });
 ```
 */
function processorMillisecondsOfAnswering(
  {
    serverPath,
    run,
  }: {
    readonly serverPath: string;
    readonly run: TimedProgramRun;
  },
): number {
  /**
   Answers, one per line.
   */
  const answers = run.outputText
    .split('\n',)
    .filter(function isNonEmpty(line,): boolean {
      return line !== '';
    },);
  /**
   Whether each holds a result.
   */
  const allResults = (answers.length === ANSWER_LINES)
    && answers.every(function holdsAResult(line,): boolean {
      /**
       Parsed answer.
       */
      const answer: unknown = JSON.parse(line,);
      return ((typeof answer) === 'object') && (answer !== null)
        && Object.hasOwn(
          answer,
          'result',
        );
    },);
  if (!allResults) {
    throw new ServerDidNotAnswerWithResultsError({
      serverPath,
      outputText: run.outputText,
    },);
  }
  if (run.processorMs === undefined)
    throw new NoProcessorTimeError(serverPath,);
  return run.processorMs;
}

/**
 Starts a built server as a client does, asks it who it is and what tools it has, and fails when the processor time
 it used to both answers is more than the bound's multiple of what a server that does nothing used.

 @param serverPath - built entry, run by this Node

 @param env - whole environment of both servers

 @param cwd - folder both work in

 @param mostTimes - most the server may take, as a multiple of the control;
 cite beside the value the ratios measured on unchanged code, and when

 @param rounds - counted starts of each before the first verdict

 @returns what was measured, when the bound holds

 @throws TimeAgainstControlError when the server stays over the bound

 @throws {@link ServerDidNotAnswerWithResultsError} when a request is refused

 @example
 ```ts
 await expectToolListWithinTimesOfAnEmptyServer({ serverPath, env, cwd, mostTimes: 12, });
 ```
 */
export async function expectToolListWithinTimesOfAnEmptyServer(
  {
    serverPath,
    env,
    cwd,
    mostTimes,
    rounds,
  }: {
    readonly serverPath: string;
    readonly env: Readonly<NodeJS.ProcessEnv>;
    readonly cwd: string;
    readonly mostTimes: number;
    readonly rounds?: number;
  },
): Promise<TimeAgainstControl> {
  return await expectWithinTimesOfControl({
    what: 'the processor time of the server from its start to its tool list',
    mostTimes,
    ...(rounds === undefined ? {} : { rounds, }),
    subject: async function startTheServer(): Promise<number> {
      return processorMillisecondsOfAnswering({
        serverPath,
        run: await timeAProgramRun({
          command: process.execPath,
          args: [serverPath,],
          input: TOOL_LIST_REQUEST_LINES,
          answerLines: ANSWER_LINES,
          env,
          cwd,
        },),
      },);
    },
    control: async function startNothing(): Promise<number> {
      return processorMillisecondsOfAnswering({
        serverPath: 'the server that does nothing',
        run: await timeAProgramRun({
          command: process.execPath,
          args: [
            '--eval',
            DOING_NOTHING_SERVER,
          ],
          input: TOOL_LIST_REQUEST_LINES,
          answerLines: ANSWER_LINES,
          env,
          cwd,
        },),
      },);
    },
  },);
}
