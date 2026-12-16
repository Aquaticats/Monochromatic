/**
 The parts of the stand-in for Pi that keep its standard output open and ignore the ending's own stages: a tool that inherits
 Pi's output and outlives it, so the channel's close event never comes, and a Pi that ignores SIGTERM and its input closing, so
 the ending has to wait out its stages before SIGKILL ends the process.

 @module
 */

import { spawn, } from 'node:child_process';
import { appendFile, } from 'node:fs/promises';
import process, { stdout, } from 'node:process';

/**
 Seconds the tool lives, so a failed test cannot leave it running.
 */
const TOOL_SECONDS = '30';

/**
 The scenario in which Pi takes its prompts as any other does, keeps its standard output open through a tool it started, ignores
 its input closing and SIGTERM, and ends only by the SIGKILL the ending sends.

 The tool was started before the ending, so nothing Pi's own leaving does closes the channel's output.
 */
export const IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO = 'ignores-ending-with-output-held';

/**
 Starts a tool that holds this process's standard output open after this process has gone, and logs its process number.

 The tool inherits standard output only: Pi's standard error closes when Pi exits, so a test that is about the channel learning
 of Pi's exit through the operating system's status does not also wait for a held standard error.

 @param log - file the stand-in logs the tool's process number to

 @example
 ```ts
 await holdOutputOpenThroughAChild({ log: '/tmp/a/commands.log' },);
 ```
 */
async function holdOutputOpenThroughAChild({ log, }: { readonly log: string },): Promise<void> {
  /**
   The tool, which inherits this process's standard output and so keeps it open after this process ends.
   */
  const tool = spawn(
    'sleep',
    [TOOL_SECONDS,],
    {
      stdio: [
        'ignore',
        'inherit',
        'ignore',
      ],
      detached: true,
    },
  );
  tool.unref();
  await appendFile(
    log,
    `tool ${String(tool.pid,)}\nmarker work ${String(tool.pid,)}\n`,
  );
}

/**
 Arms the signals a stand-in Pi ignores before it starts reading commands: SIGTERM for the scenarios that ignore it, and the held
 standard output of {@link IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO}.

 @param scenario - what the stand-in was asked to play

 @param log - file the stand-in logs any tool's process number to

 @example
 ```ts
 await armAnEndingThatIgnoresSignals({ scenario: 'ignores-ending-with-output-held', log: '/tmp/a/commands.log' },);
 ```
 */
export async function armAnEndingThatIgnoresSignals({
  scenario,
  log,
}: {
  readonly scenario: string;
  readonly log: string;
},): Promise<void> {
  if (scenario === IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO) {
    await holdOutputOpenThroughAChild({ log, },);
  }
  if ((scenario === 'ignores-sigterm') || (scenario === IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO)) {
    process.on(
      'SIGTERM',
      function ignoreSigterm() {
        // A Pi busy in its own teardown can ignore the signal; its standard output write keeps the listener armed.
        stdout.write('',);
      },
    );
  }
}
