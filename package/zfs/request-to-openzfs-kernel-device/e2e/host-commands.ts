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
  spawnSync,
} from 'node:child_process';
import {
  closeSync,
  openSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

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

/**
 How many trailing non-empty lines a failed host command repeats in its refusal.
 */
const FAILED_COMMAND_TAIL_LINES = 10;

/**
 The last non-empty trimmed lines of one command's log.

 @param logPath - the log file the command wrote

 @returns the tail, or no lines when the log cannot be read
 */
/**
 Read one log file's whole text, treating a missing file as no text.

 @param logPath - the log file the command wrote

 @returns the log's text, or an empty string when no such file exists

 @throws Error for any read failure other than a missing file

 @example
 ```ts
 const written = readTheLog({ logPath: '/logs/mvm-list.log' });
 ```
 */
function readTheLog({ logPath, }: { readonly logPath: string },): string {
  try {
    return readFileSync(
      logPath,
      'utf8',
    );
  }
  catch (caught) {
    if ((Error.isError(caught,)) && ('code' in caught)
      && (caught.code === 'ENOENT'))
      return '';
    throw caught;
  }
}

/**
 The last non-empty trimmed lines of one command's log.

 @param logPath - the log file the command wrote

 @returns the tail, or no lines when the log cannot be read

 @example
 ```ts
 const tail = lastLinesOfLog({ logPath: '/logs/mvm-list.log' });
 ```
 */
function lastLinesOfLog({ logPath, }: { readonly logPath: string },): readonly string[] {
  /**
   The log's whole text, empty when the file is not there.
   */
  const written = readTheLog({ logPath, },);
  return written.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },)
    .slice(-FAILED_COMMAND_TAIL_LINES,);
}

/**
 The refusal sentence for one failed host command, with the log tail it wrote.

 @param headline - the command and status sentence

 @param logPath - the log file the command wrote

 @param log - the log file's name in the run's log folder

 @returns the headline, its last lines and the log name
 */
function failedHostCommand({
  headline,
  logPath,
  log,
}: {
  readonly headline: string;
  readonly logPath: string;
  readonly log: string;
},): Error {
  /**
   The last non-empty lines the failed command wrote.
   */
  const tail = lastLinesOfLog({ logPath, },);
  /**
   The log tail sentence the refusal adds, empty when the log holds no text.
   */
  const detail = (tail.length === 0)
    ? ''
    : `, and the last lines it wrote are:\n${tail.join('\n',)}`;
  return new Error(`${headline}${detail}; see ${log}`,);
}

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
};

/**
 One log file held open, which closes itself when the block that holds it ends.
 */
type OpenLog = {
  /**
   The descriptor the command writes to.
   */
  readonly descriptor: number;
  /**
   Closes that descriptor, whatever ended the block that held it.
   */
  readonly [Symbol.dispose]: () => void;
};

/**
 Open one log file.

 @param where - the file to open

 @returns the open log, which closes itself at the end of its block

 @example
 ```ts
 using output = openedLog({ where: join(logDir, 'mvm-create.log') });
 ```
 */
function openedLog({ where, }: { readonly where: string },): OpenLog {
  /**
   The descriptor this log is written to, closed by the record this function returns.
   */
  const descriptor = openSync(
    where,
    'w',
    LOG_FILE_MODE,
  );
  return {
    descriptor,
    [Symbol.dispose]: function closeTheDescriptor(): void {
      closeSync(descriptor,);
    },
  };
}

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
export function host({
  options,
  command,
  args,
  log,
  timeoutMs,
  environment,
  workingFolder,
}: HostCommand,): void {
  /**
   The log this command's whole output goes to, closed however this call ends.
   */
  using output = openedLog({
    where: join(
      options.logDir,
      log,
    ),
  },);
  /**
   What the command answered, kept only so its status and its own error can be read.
   */
  const result = spawnSync(
    command,
    args,
    {
      stdio: [
        'ignore',
        output.descriptor,
        output.descriptor,
      ],
      timeout: timeoutMs ?? HOST_COMMAND_TIMEOUT_MS,
      ...((environment === undefined) ? {} : { env: environment, }),
      ...((workingFolder === undefined) ? {} : { cwd: workingFolder, }),
    },
  );
  if ((result.error) || (result.status !== 0)) {
    /**
     The log file this command wrote under the run's log folder.
     */
    const logPath = join(
      options.logDir,
      log,
    );
    /**
     The command and status sentence the refusal leads with.
     */
    const headline = result.error
      ?.message
      ?? `${command} ${args.join(' ',)} exited ${result.status}`;
    throw failedHostCommand({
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
export function hostCapture({
  options,
  command,
  args,
  log,
  timeoutMs,
  environment,
}: HostCapture,): string {
  /**
   What the command answered, its standard output handed back to the caller.
   */
  const result = spawnSync(
    command,
    args,
    {
      encoding: 'utf8',
      timeout: timeoutMs ?? HOST_COMMAND_TIMEOUT_MS,
      ...((environment === undefined) ? {} : { env: environment, }),
    },
  );
  /**
   The log file this command wrote under the run's log folder.
   */
  const logPath = join(
    options.logDir,
    log,
  );
  writeFileSync(
    logPath,
    `${result.stdout}${result.stderr}`,
    { mode: LOG_FILE_MODE, },
  );
  if ((result.error) || (result.status !== 0)) {
    /**
     The command and status sentence the refusal leads with.
     */
    const headline = result.error
      ?.message
      ?? `${command} ${args.join(' ',)} exited ${result.status}`;
    throw failedHostCommand({
      headline,
      logPath,
      log,
    },);
  }
  return result.stdout;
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
