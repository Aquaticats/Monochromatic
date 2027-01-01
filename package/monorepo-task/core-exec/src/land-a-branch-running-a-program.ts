/**
 Runs one program to its end, capturing standard output and standard error apart, and reads standard output lines as
 they come when a caller asks.

 @module
 */

import { spawn, } from "node:child_process";
import { once, } from "node:events";
import { createInterface, } from "node:readline";
import { text, } from "node:stream/consumers";

import {
  endEverythingOf,
  HAS_GROUPS,
} from "./end-a-process-and-everything-below-it.ts";

/**
 Exit status of a program the shell cannot find, as `bash` reports it.
 */
const NOT_FOUND_STATUS = 127;

/**
 Signals that end both the program and whoever started the landing, so the starter sees the same signal.
 */
const ENDED_BY_SIGNALS: readonly NodeJS.Signals[] = [
  'SIGINT',
  'SIGTERM',
  'SIGHUP',
];

/**
 What one program wrote and ended with.
 */
type ProgramAnswer = {
  readonly exitStatus: number;
  readonly stdout: string;
  readonly stderr: string
};

/**
 Runs one program to its end, capturing both output streams and handing each standard output line to a callback as it
 comes. When the callback answers true or throws, the program and its whole process group are ended.

 @param program - program name or path

 @param args - arguments after the program's name

 @param cwd - folder the program runs in

 @param environment - the environment the program gets

 @param onLine - receives each standard output line and returns whether to end the program

 @returns the exit status and both output streams

 @example
 ```ts
 await runReadingLines({ program: 'node', args: ['stand-in.ts'], cwd: '/r', environment: process.env, onLine: async () => false });
 ```
 */
export async function runReadingLines({
  program,
  args,
  cwd,
  environment,
  onLine,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly onLine: (line: string) => Promise<boolean>
},): Promise<ProgramAnswer> {
  /**
   The started program, leading its own process group so its children end with it.
   */
  const child = spawn(
    program,
    [...args,],
    {
      cwd,
      env: environment,
      detached: HAS_GROUPS,
      stdio: [
        "ignore",
        "pipe",
        "pipe",
      ],
    },
  );
  /**
   A signal listener installed while the program runs.
   */
  type SignalListener = {
    readonly signal: NodeJS.Signals;
    readonly listener: () => void
  };
  /**
   Removes every listener in the list from this process.

   @param listeners - the signal listeners to remove
   */
  function removeSignalListeners(listeners: readonly SignalListener[],): void {
    for (const {
      signal,
      listener,
    } of listeners) {
      process.off(
        signal,
        listener,
      );
    }
  }
  /**
   Ends the program and then this process by the same signal.

   @param signal - the signal this process got
   */
  async function endBySignalAndSelf(signal: NodeJS.Signals,): Promise<void> {
    if (child.pid !== undefined) await endEverythingOf(child.pid,);
    process.kill(
      process.pid,
      signal,
    );
  }
  /**
   The signal listeners installed while the program runs.
   */
  const signalListeners: SignalListener[] = ENDED_BY_SIGNALS.map(
    function listenerOf(signal: NodeJS.Signals,): SignalListener {
      return {
        signal,
        listener: function endBySignal(): void {
          removeSignalListeners(signalListeners,);
          void endBySignalAndSelf(signal,);
        },
      };
    },
  );
  for (const entry of signalListeners) {
    process.on(
      entry.signal,
      entry.listener,
    );
  }
  {
    /**
     What the program wrote to standard output.
     */
    let stdout = "";
    /**
     What the program wrote to standard error.
     */
    let stderr = "";
    /**
     Whether the callback failed.
     */
    let hasFailure = false;
    /**
     What the callback failed with, as text.
     */
    let failure = "";
    child.stdout
      .setEncoding("utf8",)
      .on(
      "data",
      function collect(chunk: string,) {
        stdout += chunk;
      },
      );
    child.stderr
      .setEncoding("utf8",)
      .on(
      "data",
      function collectError(chunk: string,) {
        stderr += chunk;
      },
      );
    /**
     Standard output a line at a time.
     */
    const reader = createInterface({
      input: child.stdout,
      crlfDelay: Number.POSITIVE_INFINITY,
    },);
    /**
     Reads standard output lines and hands them to the callback.
     */
    const processing = (async function readLines(): Promise<void> {
      try {
        for await (const line of reader) {
          if (await onLine(line,)) {
            reader.close();
            if (child.pid !== undefined) await endEverythingOf(child.pid,);
            return;
          }
        }
      }
      catch (error) {
        hasFailure = true;
        failure = String(error,);
        reader.close();
        if (child.pid !== undefined) await endEverythingOf(child.pid,);
      }
    })();
    /**
     Whether the program closed, settled against the callback's work.
     */
    const closedResult = await Promise.allSettled([
      once(
        child,
        "close",
      ),
      processing,
    ],);
    removeSignalListeners(signalListeners,);
    /**
     The close's outcome, when it settled at all.
     */
    const closedOutcome = closedResult.at(0,);
    if ((closedOutcome !== undefined) && (closedOutcome.status === "rejected")) {
      return {
        exitStatus: NOT_FOUND_STATUS,
        stdout: "",
        stderr: `could not start ${program}: ${String(closedOutcome.reason,)}`,
      };
    }
    if (hasFailure) throw new Error(failure,);
    return {
      exitStatus: child.exitCode ?? NOT_FOUND_STATUS,
      stdout,
      stderr,
    };
  }
}

/**
 Runs one program to its end, capturing both output streams.

 @param program - program name or path

 @param args - arguments after the program's name

 @param cwd - folder the program runs in

 @param environment - the environment the program gets

 @param shell - whether a shell runs the program name as a command line

 @param input - text for the program's standard input, when one is given

 @returns the exit status and both output streams

 @example
 ```ts
 await run({ program: 'git', args: ['status'], cwd: '/r', environment: process.env });
 ```
 */
export async function run({
  program,
  args,
  cwd,
  environment,
  shell = false,
  input,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly shell?: boolean;
  readonly input?: string
},): Promise<ProgramAnswer> {
  /**
   The started process.
   */
  const child = spawn(
    program,
    [...args,],
    {
      cwd,
      env: environment,
      shell,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   The input stream, or nothing when the caller gave no input.
   */
  const inputStream = child.stdin;
  if (inputStream !== null) {
    inputStream.on(
      'error',
      function ignoresClosedInput() {
        // A child that exits before reading its input closes the pipe; its status below says how it ended.
      },
    );
    inputStream.end(input,);
  }
  try {
    /**
     Both output streams and the exit.
     */
    const [stdout, stderr,] = await Promise.all([
      text(child.stdout,),
      text(child.stderr,),
      once(
        child,
        'close',
      ),
    ],);
    return {
      exitStatus: child.exitCode ?? NOT_FOUND_STATUS,
      stdout,
      stderr,
    };
  }
  catch (error) {
    return {
      exitStatus: NOT_FOUND_STATUS,
      stdout: '',
      stderr: `could not start ${program}: ${String(error,)}`,
    };
  }
}
