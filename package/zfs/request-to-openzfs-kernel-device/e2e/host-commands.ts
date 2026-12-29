// The commands the guest recipe runs on this host, and the names one of their answers lists.
//
// What:  runs one host command with its whole output in its own log, under a bound the caller names or the default
//        one; hands back standard output for the one answer the recipe reads back (a listing of machines); and reads
//        the machine names and states out of that listing.
// Why apart from the steps: the create is the recipe's one host command whose failure needs a removal of its own
//        (`create-the-machine-step.ts`), so the removal and the create read the same two runners and the same listing
//        parse rather than a copy of each.
// Why two bounds: a bound that ships cites what it was sized from (`AGENTS.md` rule `LQM`), and one command's work is
//        not another's: a push or a listing waits on one guest copy or one API read, while a create waits on a
//        provider's build of a whole machine.

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  open,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failedHostCommand,
  NO_EXIT_STATUS,
  waitForChildEnd,
  type ChildEnd,
} from './the-host-commands-runners.ts';
import {
  aSuiteStopHasBegun,
  waitPastTheSuiteStop,
} from './the-suites-stop-gate.ts';
import {
  trackChildProgram,
} from './tracked-child-programs.ts';

//region Constants

/**
 Milliseconds one host command may take when its caller names no bound of its own:
 a push,
 a pull,
 the tarball,
 a listing or a destroy.

 A create does not run under this one:
 it names its own in `create-the-machine-step.ts`,
 sized from the creates this repository recorded.
 */
export const HOST_COMMAND_TIMEOUT_MS = 120_000;

/**
 The mode every log of this recipe is written with, so another account on this host reads none of it.
 */
const LOG_FILE_MODE = 0o600;

//endregion Constants

//region Running one command

/**
 One host command whose whole output goes to its own log.
 */
export type HostCommand = {
  /**
   The run's options, of which the log directory is what this reads.
   */
  readonly options: { readonly logDir: string };
  /**
   The program to start.
   */
  readonly command: string;
  /**
   The words it is started with.
   */
  readonly args: readonly string[];
  /**
   The log its whole output goes to, under the log directory.
   */
  readonly log: string;
  /**
   Milliseconds this command may take, or `undefined` for {@link HOST_COMMAND_TIMEOUT_MS}.
   */
  readonly timeoutMs?: number;
  /**
   The environment the program is started with, or `undefined` for this process's own.

   A check names one, so that the home its subject may write to is the check's own and never the account's
   (`the-home-a-check-writes-under.ts`); the recipe names none, so a real run's `mvm` reads the account's own home.
   */
  readonly environment?: Readonly<Record<string, string>>;
  /**
   The folder the program is started in, or `undefined` for this process's own.
   */
  readonly workingFolder?: string;
  /**
   Whether this command belongs to the suite stop itself, which alone runs once the stop has begun.
   */
  readonly duringStop?: boolean;
};

/**
 Run one host command whose whole output goes to its own log.

 @param options - the run's options, of which the log directory is what this reads

 @param command - the program to start

 @param args - the words it is started with

 @param log - the log its whole output goes to, under the log directory

 @param timeoutMs - milliseconds this command may take, or `undefined` for {@link HOST_COMMAND_TIMEOUT_MS}

 @throws Error naming the command, its status and its log when it failed or ran past its bound

 @example
 ```ts
 host({ options, command: 'mvm', args: ['--backend', 'ovh', 'list',], log: 'mvm-list.log', });
 ```
 */
export async function host({
  options,
  command,
  args,
  log,
  timeoutMs,
  environment,
  workingFolder,
  duringStop = false,
}: HostCommand,): Promise<void> {
  if ((!duringStop) && aSuiteStopHasBegun())
    await waitPastTheSuiteStop();
  /**
   The log file this command wrote under the run's log folder.
   */
  const logPath = join(
    options.logDir,
    log,
  );
  /**
   The log this command's whole output goes to, closed however this call ends.
   */
  await using output = await open(
    logPath,
    'w',
    LOG_FILE_MODE,
  );
  if ((!duringStop) && aSuiteStopHasBegun())
    await waitPastTheSuiteStop();
  /**
   The bound this command runs under, its caller's or the shipped default.
   */
  const boundMs = timeoutMs ?? HOST_COMMAND_TIMEOUT_MS;
  /**
   The child process this command starts.
   */
  const child = spawn(
    command,
    args,
    {
      stdio: [
        'ignore',
        output.fd,
        output.fd,
      ],
      ...((environment === undefined) ? {} : { env: environment, }),
      ...((workingFolder === undefined) ? {} : { cwd: workingFolder, }),
    },
  );
  trackChildProgram(child,);
  /**
   What the child ended with.
   */
  const ended = await waitForChildEnd({
    child,
    boundMs,
  },);
  if ((!duringStop) && aSuiteStopHasBegun())
    await waitPastTheSuiteStop();
  if ((ended.failure !== '') || ended.timedOut
    || (ended.status !== 0)) {
    /**
     The command and status sentence the refusal leads with.
     */
    const headline = (ended.failure !== '')
      ? ended.failure
      : ended.timedOut
        ? `spawn ${command} ETIMEDOUT`
        : `${command} ${args.join(' ',)} exited ${String(ended.status,)}`;
    throw await failedHostCommand({
      headline,
      logPath,
      log,
    },);
  }
}

/**
 One host command whose standard output the recipe reads back.
 */
export type HostCapture = {
  /**
   The run's options, of which the log directory is what this reads.
   */
  readonly options: { readonly logDir: string };
  /**
   The program to start.
   */
  readonly command: string;
  /**
   The words it is started with.
   */
  readonly args: readonly string[];
  /**
   The log its whole output goes to, under the log directory.
   */
  readonly log: string;
  /**
   Milliseconds this command may take, or `undefined` for {@link HOST_COMMAND_TIMEOUT_MS}.
   */
  readonly timeoutMs?: number;
  /**
   The environment the program is started with, or `undefined` for this process's own ({@link HostCommand}).
   */
  readonly environment?: Readonly<Record<string, string>>;
};

/**
 Run one host command and return its standard output, its output kept in its own log.

 Throws what {@link host} throws, so a listing that failed is never read as no machine.

 @param options - the run's options, of which the log directory is what this reads

 @param command - the program to start

 @param args - the words it is started with

 @param log - the log its whole output goes to, under the log directory

 @param timeoutMs - milliseconds this command may take, or `undefined` for {@link HOST_COMMAND_TIMEOUT_MS}

 @returns the command's standard output

 @throws Error naming the command, its status and its log when it failed or ran past its bound

 @example
 ```ts
 const listing = hostCapture({ options, command: 'mvm', args: ['list',], log: 'list.log', });
 ```
 */
export async function hostCapture({
  options,
  command,
  args,
  log,
  timeoutMs,
  environment,
}: HostCapture,): Promise<string> {
  if (aSuiteStopHasBegun())
    await waitPastTheSuiteStop();
  /**
   The bound this command runs under, its caller's or the shipped default.
   */
  const boundMs = timeoutMs ?? HOST_COMMAND_TIMEOUT_MS;
  /**
   The child process this command starts, its output streams read as they arrive.
   */
  const child = spawn(
    command,
    args,
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      ...((environment === undefined) ? {} : { env: environment, }),
    },
  );
  trackChildProgram(child,);
  /**
   The stream the command writes its standard output to.
   */
  const stdoutStream = child.stdout;
  /**
   The stream the command writes its standard error to.
   */
  const stderrStream = child.stderr;
  if ((stdoutStream === null) || (stderrStream === null))
    throw new Error('a captured host command was started without its two output streams',);
  /**
   The captured standard output so far.
   */
  const stdout = { text: '', };
  /**
   The captured standard error so far.
   */
  const stderr = { text: '', };
  stdoutStream.setEncoding('utf8',);
  stderrStream.setEncoding('utf8',);
  stdoutStream.on(
    'data',
    function stdoutChunk(chunk: string,): void {
      stdout.text += chunk;
    },
  );
  stderrStream.on(
    'data',
    function stderrChunk(chunk: string,): void {
      stderr.text += chunk;
    },
  );
  /**
   The bound state, held in one object so the function root carries no `let`.
   */
  const bound = {
    passed: false,
    signal: new AbortController(),
  };
  /**
   The timer that holds this command's bound.
   */
  const timer = setTimeout(
    function killPastBound(): void {
      bound.passed = true;
      child.kill();
      bound.signal
        .abort();
    },
    boundMs,
  );
  /**
   The timer that holds this command's bound, cleared when the command ends first.
   */
  using armed = {
    [Symbol.dispose](): void {
      clearTimeout(timer,);
    },
  };
  /**
   Wait for the captured child's exit and both streams, or for the bound to pass.

   @returns the status, timeout mark and failure message of the ended child

   @example
   ```ts
   await captureEnd();
   ```
   */
  async function captureEnd(): Promise<ChildEnd> {
    try {
      /**
       The child's exit with its streams ended, or the bound passing.
       */
      const closed = await Promise.race([
        (async function streamsEnded(): Promise<readonly unknown[]> {
          /**
           The two stream-end events, listened for before the child can exit and end them too soon.
           */
          const bothStreamsEnded = Promise.all([
            once(
              stdoutStream,
              'end',
            ),
            once(
              stderrStream,
              'end',
            ),
          ],);
          /**
           What the child's own exit event carried.
           */
          const exit: readonly unknown[] = await once(
            child,
            'exit',
          );
          await bothStreamsEnded;
          return exit;
        })(),
        (async function boundPassed(): Promise<readonly unknown[]> {
          await once(
            bound.signal
              .signal,
            'abort',
          );
          throw new Error('the command bound passed',);
        })(),
      ],);
      if (bound.passed) {
        return {
          status: NO_EXIT_STATUS,
          timedOut: true,
          failure: '',
        };
      }
      return {
        status: ((typeof closed[0]) === 'number') ? closed[0] : NO_EXIT_STATUS,
        timedOut: false,
        failure: '',
      };
    }
    catch (error: unknown) {
      if (bound.passed) {
        return {
          status: NO_EXIT_STATUS,
          timedOut: true,
          failure: '',
        };
      }
      if (Error.isError(error,)) {
        return {
          status: NO_EXIT_STATUS,
          timedOut: false,
          failure: error.message,
        };
      }
      return {
        status: NO_EXIT_STATUS,
        timedOut: false,
        failure: String(error,),
      };
    }
  }
  /**
   What the command ended with.
   */
  const ended = await captureEnd();
  if (bound.passed) {
    stdoutStream.destroy();
    stderrStream.destroy();
  }
  if (aSuiteStopHasBegun())
    await waitPastTheSuiteStop();
  /**
   The log file this command wrote under the run's log folder.
   */
  const logPath = join(
    options.logDir,
    log,
  );
  await writeFile(
    logPath,
    `${stdout.text}${stderr.text}`,
    { mode: LOG_FILE_MODE, },
  );
  if ((ended.failure !== '') || ended.timedOut
    || (ended.status !== 0)) {
    /**
     The command and status sentence the refusal leads with.
     */
    const headline = (ended.failure !== '')
      ? ended.failure
      : ended.timedOut
        ? `spawn ${command} ETIMEDOUT`
        : `${command} ${args.join(' ',)} exited ${String(ended.status,)}`;
    throw await failedHostCommand({
      headline,
      logPath,
      log,
    },);
  }
  return stdout.text;
}

//endregion Running one command

//region The names a listing gives

/**
 One machine `mvm list` reported, with the state it reported.
 */
export type ListedMachine = {
  /**
   The name the run gave the machine, without the prefix `mvm` keeps for its own instances.
   */
  readonly name: string;
  /**
   The state word the backend reported, such as `active`, `building` or `running`.
   */
  readonly state: string;
};

/**
 Read the machines one `mvm list` printed.

 `mvm list` pads each name to a fixed column and follows it with the state,
 so the first whitespace-separated token is the whole name and the second is the whole state
 (`package/mvm/cli/src/cli.ts`,
 the row it prints).
 A listing of no machines prints `no VMs found` on standard error,
 which is not read here,
 so an empty return is a project that holds no machine rather than a list that failed.

 @param listing - what `mvm list` wrote to standard output

 @returns each machine the listing names, in the order it printed them

 @example
 ```ts
 machinesListedIn('gb-r1                    active  (2 vCPUs, 8 GiB)\n');
 ```
 */
export function machinesListedIn(listing: string,): readonly ListedMachine[] {
  /**
   Every machine the listing named, in the order it printed them.
   */
  const machines: ListedMachine[] = [];
  for (const line of listing.split('\n',)) {
    /**
     The name the line begins with and the state that follows it, both empty for a line with neither.
     */
    const [name = '', state = '',] = line.trim()
      .split(' ',)
      .filter(function hasText(word: string,): boolean {
        return word.length > 0;
      },);
    if (name.length > 0) {
      machines.push({
        name,
        state,
      },);
    }
  }
  return machines;
}

//endregion The names a listing gives
