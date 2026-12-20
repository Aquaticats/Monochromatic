/**
 Runs one install step's command, bounded, and prints the summary lines it wrote.

 `runGateCommandOrThrow` names a command by its program and first argument, which for a task runner is the word `run`; a
 coordinator reading an install's refusal needs the task itself, so the step's own name is put in front of it.
 */
import { NativeGateError, } from './native-gate-error.ts';
import { printLine, } from './native-gate-main.ts';
import { promptlessGitSettings, } from './native-gate-paths.ts';
import { runGateCommandOrThrow, } from './native-gate-run.ts';
import {
  type InstallStep,
  stepNameOf,
  summaryLinesOf,
} from './native-install-steps.ts';

/**
 Runs one install step's command, bounded, and refuses with the whole step named and what it said.

 @param step - the step to run

 @param deadlineMilliseconds - how long it may run

 @returns what the step printed and how it ended

 @throws NativeGateError naming the whole step, when it could not run, ran past its deadline, or failed

 @example
 ```ts
 await runStepCommand({ step, deadlineMilliseconds: 1_800_000 });
 ```
 */
async function runStepCommand({
  step,
  deadlineMilliseconds,
}: {
  readonly step: InstallStep;
  readonly deadlineMilliseconds: number;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string
}> {
  try {
    return await runGateCommandOrThrow({
      program: step.program,
      args: step.args,
      deadlineMilliseconds,
      environment: {
        ...process.env,
        ...promptlessGitSettings,
      },
      workingDirectory: step.repository,
    });
  }
  catch (error) {
    if (!(error instanceof NativeGateError))
      throw error;
    throw new NativeGateError(
      `the step ${stepNameOf({ step, })} did not succeed: ${error.message}`,
      { cause: error, }
    );
  }
}

/**
 Runs one install step, bounded, and prints the summary lines it wrote.

 @param step - the step to run

 @param deadlineMilliseconds - how long it may run

 @returns everything the step printed, on both streams

 @throws NativeGateError naming the step, when it could not run, ran past its deadline, or failed

 @example
 ```ts
 await runStep({ step, deadlineMilliseconds: 1_800_000 });
 ```
 */
export async function runStep({
  step,
  deadlineMilliseconds,
}: {
  readonly step: InstallStep;
  readonly deadlineMilliseconds: number;
}): Promise<string> {
  /**
   What the step printed, which a failed step carries in its refusal.
   */
  const answered = await runStepCommand({
    step,
    deadlineMilliseconds,
  });
  printLine(`== ${stepNameOf({ step, })}: exit ${String(answered.status)}`);
  for (const line of summaryLinesOf({
    output: `${answered.stdout}\n${answered.stderr}`,
    markers: step.markers,
  }))
    printLine(line);
  return `${answered.stdout}\n${answered.stderr}`;
}
