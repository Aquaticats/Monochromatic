/**
 What `mvm run` does with the arguments it parsed: it hands the words and the
 floors to the backend's one-shot run, prints what the guest command wrote on both
 streams unchanged, and ends the process with the status that run's answer calls
 for.

 The command is the only place that knows both what a caller reads and what a
 process status means, so the decision between the guest command's own status and
 the run's own stands here rather than in the helper that made and destroyed the
 machine. When the command succeeded and the destroy did not confirm the machine
 gone, the status is the run's own: the machine may still stand, and a rented one
 that stands still bills.

 @module
 */

import type { Backend, } from './backend/types.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ExecResult, } from './exec.ts';
import type { MvmArgs, } from './index-parsers.ts';
import { jobOfRun, } from './backend/run-report/job.ts';
import {
  buildRunReportFromUsage,
  emitRunReport,
} from './backend/run-report/run-report.ts';
import {
  memoryKillLineIfAny,
  NO_MEMORY_KILL_LINE,
} from './backend/run-report/memory-kill-line.ts';
import { MACHINE_MAY_STILL_STAND_EXIT_STATUS, } from './machine-may-still-stand.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region The command

/**
 Sends this program's own log lines to standard error for the rest of its life,
 unless the caller already chose where they go.

 A command that hands on another program's output shares its standard output with
 it. A caller that reads that output cannot tell a line of mvm's from one of the
 guest's: on 2026-12-22 a whole gate's follower counted the line about a retried
 connection as a line of the guest's log, read on past the log's last line and
 never saw that the gate had ended.

 @example
 ```ts
 keepLogLinesOffStandardOutput(); // before the first line is logged
 ```
 */
export function keepLogLinesOffStandardOutput(): void {
  /**
   This process's environment, where the logger looks before each line.
   */
  const { env, } = process;
  env.MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
}

/**
 Write each captured stream once and set `process.exitCode` only for a guest command failure.

 @param result - guest command output to forward unchanged for exec and run

 @example
 ```ts
 forwardBackendResult({ stdout: 'done', stderr: '', exitCode: 0 });
 ```
 */
export function forwardBackendResult(result: Readonly<ExecResult>,): void {
  if (result.stdout
    .length
    > 0)
    process.stdout
      .write(result.stdout,);
  if (result.stderr
    .length
    > 0)
    process.stderr
      .write(result.stderr,);
  if (result.exitCode
    !== 0)
    process.exitCode = result.exitCode;
}

/**
 The parsed arguments of one `run`, which the union narrows to that command.
 */
type RunArgs = Extract<MvmArgs, { cmd: 'run'; }>;

/**
 Runs one command in a throwaway machine and ends the process where the answer
 says it must.

 The guest command's two streams are written out unchanged, so a caller reading
 them reads the command's own output and nothing of mvm's. The status is the
 command's own whenever that command failed, because a caller that reads the
 status of the work it asked for is not lied to; otherwise it is
 {@link MACHINE_MAY_STILL_STAND_EXIT_STATUS}, which the sentence already on
 standard error explains.

 @param args - the parsed command: the words after `--`, the floors, and the
 source machine a clone would come from

 @param backend - the backend the command was resolved to, whose one-shot run
 makes the machine, runs the command and destroys the machine

 @example
 ```ts
 await runOneShotInAMachine({ args: { cmd: 'run', words: ['uname', '-a'] }, backend });
 ```
 */
export async function runOneShotInAMachine({
  args,
  backend,
}: {
  readonly args: RunArgs;
  readonly backend: Backend;
},): Promise<void> {
  /**
   The ephemeral machine's answer: the command's output, the line naming the size
   of the machine it ran in, which the backend logged as it made the machine, and
   whether that machine is confirmed gone.
   */
  const outcome = await backend.run({
    ...(args.from !== undefined ? { from: args.from, } : {}),
    ...(args.image !== undefined ? { image: args.image, } : {}),
    ...(args.needs !== undefined ? { needs: args.needs, } : {}),
    ...(args.quietReport === true ? {} : { measure: true, }),
    ...(args.network !== undefined ? { network: args.network, } : {}),
    ...(args.screen !== undefined ? { screen: args.screen, } : {}),
    ...((args.quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds: args.quotaWaitSeconds, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    words: args.words,
  },);
  /**
   Captured stdout and exit code of the guest command, which are the caller's.
   */
  const { result, } = outcome;
  forwardBackendResult(result,);
  /**
   Measured usage the run reported, when it measured.
   */
  const { usage, } = outcome;
  /**
   Memory of the machine that ran, when its create knew it.
   */
  const memoryGiB = outcome.created
    .size
    ?.memoryGiB;
  /**
   Plain line saying the command ran out of memory, when the run was measured.
   */
  const killLine = (usage === undefined)
    ? NO_MEMORY_KILL_LINE
    : memoryKillLineIfAny({
      ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
      memoryKills: usage.memoryKills,
    },);
  if ((typeof killLine) === 'string') {
    process.stderr
      .write(`${killLine}\n`,);
  }
  if ((usage !== undefined) && (outcome.machineCreateMilliseconds !== undefined)) {
    try {
      /**
       Job identity this run's record belongs to.
       */
      const job = await jobOfRun({
        cwd: process.cwd(),
        ...((outcome.created
          .providerName
          === undefined)
          ? {}
          : { temporaryNames: [outcome.created
            .providerName,], }),
        words: args.words,
      },);
      await emitRunReport({
        ...buildRunReportFromUsage({
          created: outcome.created,
          job,
          provider: outcome.created
            .provider
            ?? 'unknown',
          status: result.exitCode,
          usage,
        },),
        quiet: args.quietReport === true,
      },);
    }
    catch (error: unknown) {
      tagged({
        tag: 'runOneShotInAMachine',
        l,
      },)
        .debug(`could not report the run: ${caughtValueText(error,)}`,);
    }
  }
  if ((result.exitCode === 0) && (outcome.machineGone !== true))
    // The command succeeded, but the machine it ran in may still stand, so the run
    // must not read as a success: the sentence naming that machine is already on
    // standard error, and this status is the run's own.
    process.exitCode = MACHINE_MAY_STILL_STAND_EXIT_STATUS;
}

//endregion The command
