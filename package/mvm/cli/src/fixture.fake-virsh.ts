/**
 Stand-in for `virsh` used by this package's tests.

 Run as `node fixture.fake-virsh.ts --connect <uri> <subcommand> ...`.
 It simulates the parts of libvirt and the QEMU guest agent that mvm talks to,
 keeping its state in the directory named by `MVM_FAKE_VIRSH_DIR`:

 - `scenario.json`: what the test wants to happen (see {@link Scenario}).
 - `state.json`: the simulated guest agent's process table and counters.
 - `calls.jsonl`: one JSON array of arguments per invocation.

 The guest agent's process table follows the real agent: a finished process
 stays in the table until its status is read, entries are found by process ID
 alone, oldest first, and reading a finished entry removes it.
 A launched Linux command really runs on the host through its shell, so the
 test observes real shell behavior; `powershell.exe` is emulated for
 statements that are single-quoted string literals.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  appendFile,
  mkdir,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { constants, } from 'node:os';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import {
  guestFileCommand,
  isFileCommand,
} from './fixture.fake-guest-files.ts';
import { SESSION_DAEMON_UNIT_MARKER, } from './fixture.fake-systemd-run.ts';
import { withTheGuestsOwnStartFile, } from './fixture.a-guest-does-not-see-the-start-file-of-this-computer.ts';
import { pauseStandIn, } from './fixture.stand-in-pause.ts';
import { changeJsonStateFile, } from './fixture.json-state-file.ts';

//region Shapes

/**
 One process the simulated agent remembers.
 */
type ProcessEntry = {
  readonly pid: number;
  /**
   Exit status; absent when a signal ended the process, as the real agent reports it.
   */
  readonly exitcode?: number;
  /**
   Number of the signal that ended the process, when one did.
   */
  readonly signal?: number;
  readonly stdout: string;
  readonly stderr: string;
  /**
   Status reads that still answer "not exited" before the result is released.
   */
  readonly runningPolls: number;
};

/**
 What a test asks the fake to do; every key is optional.

 - `staleEntries`: results left behind by earlier commands whose status was never read.
 - `pids`: process IDs handed to successive launches; counts up from 1000 when exhausted.
 - `runningPolls`: status reads answered "not exited" before a launched command's result is released.
 - `statusFailures`: standard-error texts for status reads that fail, consumed one per read before any succeeds.
 - `execExitCode`: a number making every launched command report that status instead of the one the
   program exited with, keeping the program's output; a scripted status, not a capture of any program's.
 - `execExitCodes`: a list of numbers, one per launched command in launch order, each making that
   command report its number instead of the status the program exited with; `execExitCode` answers for
   a launch the list does not reach. A scripted status, not a capture of any program's.
 - `launchFailure`: standard-error text making every launch fail.
 - `loseLaunchedEntry`: when true a launch reports a process ID but the agent keeps no entry for it.
 - `writtenBytes`: list of totals, one per `domstats --block` call, that the machine's one disk has
   been written; the last one answers every later call; none when unset.
 - `domstate`: an object whose `failure` text makes the state query fail. The state a
   query answers is the one the machine's `domains` entry gives, so a case says the
   state once, in the list that holds the machine.
 - `domains`: list of `{ name, state }` printed by `list --all`, answered by `domstate`,
   and the domains `destroy` and `undefine` accept; a domain `define` was given is
   accepted too, and `running` is the state of an entry that names none.
   Any other name fails the way libvirt answers for a domain it does not hold.
 - `stopFailure`: standard-error text making `destroy` of a defined domain fail
   instead of stopping it, as a domain libvirt could not end does.
 - `stopFailures`: map from domain name to standard-error text that makes
   `destroy` of that domain fail while another domain still follows
   `stopFailure`.
 - `undefineFailure`: standard-error text making `undefine` of a defined domain fail.
   Unset, an `undefine` removes the definition and reports success.
 - `undefineDropsDefinition`: when true, an `undefine` that fails with
   `undefineFailure` still removes the definition, as libvirt does when it drops the
   definition and then cannot delete a volume the definition named;
   a later `list` then does not carry the name.
   The failure texts are the test's own words: this host runs no `virsh` outside
   `mvm`, so no real answer for a domain libvirt will not remove could be recorded.
 - `listFailure`: standard-error text making a listing asked with `--name` fail, which
   is a libvirt that answers the listing mvm reads with a refusal. The listing the
   session-daemon question asks without `--name` still answers, so the refusal is
   read as the listing's own failure rather than as a daemon that is gone.
 - `sessionDaemon`: what answers a connection. `'running'`, the default, answers
   every command. `'absent'` fails while `LIBVIRT_AUTOSTART` is `0` and no
   stand-in `systemd-run` has claimed the unit, and answers once one has.
   `'on-demand'` fails only while `LIBVIRT_AUTOSTART` is `0`, standing for libvirt
   forking a daemon into the caller when mvm lets it. `'never'` fails every
   command, even after a unit start.
 - `daemonStopsAfterDomainCall`: when true the daemon is gone again after it
   answers a command that names a domain, as one that exited at its idle
   timeout would be.
 - `virtiofsd`: when true libvirt can serve a virtiofs share; otherwise `start` and `domxml-to-native` fail for a domain that has one.
 - `probeFailure`: standard-error text making `domxml-to-native` fail for another reason.

 A domain whose guest was told to `guest-shutdown` answers `shut off` until it is
 started again, as a guest that powered itself off does. Three keys make that
 guest slow or hanging:

 - `shutdownRequestsLost`: number of `guest-shutdown` requests, counted from the
   first, that are answered and never reach the guest.
 - `shutdownHangsUntilStart`: the guest ignores every request until `start` has
   been called this many times.
 - `statesBeforeOff`: state queries, after the request the guest took, that still
   answer the declared state.

 The guest agent's file commands and their scenario keys are in `fixture.fake-guest-files.ts`.
 */
type Scenario = Readonly<Record<string, unknown>>;

/**
 Simulator state persisted between invocations.
 */
type State = {
  readonly processes: readonly ProcessEntry[];
  readonly launches: number;
  readonly statusReads: number;
  /**
   `domstats` calls answered so far.
   */
  readonly statsReads: number;
  /**
   Domains this stand-in's `undefine` removed the definition of.
   */
  readonly removedDefinitions: readonly string[];
};

/**
 Result of running one launched command.
 */
type Outcome = {
  readonly exitcode?: number;
  readonly signal?: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 What one guest agent status read came to.
 */
type GuestStatusAnswer =
  | {
    readonly kind: 'failed';
    readonly message: string
  }
    | { readonly kind: 'running'; }
    | {
      readonly entry: ProcessEntry;
      readonly kind: 'exited'
    };

//endregion Shapes

//region Reading untyped JSON

/**
 Checks that a parsed JSON value is a number or absent.

 @param value - Parsed JSON value

 @returns Whether `value` is a number or `undefined`
 */
function isOptionalNumber(value: unknown,): boolean {
  return (value === undefined) || ((typeof value) === 'number');
}

/**
 Checks that a parsed JSON value has the shape of a process table entry.

 @param value - Parsed JSON value

 @returns Whether `value` is a {@link ProcessEntry}
 */
function isProcessEntry(value: unknown,): value is ProcessEntry {
  return isRecord(value,)
    && ((typeof value.pid) === 'number')
    && ((typeof value.stdout) === 'string')
    && ((typeof value.stderr) === 'string')
    && ((typeof value.runningPolls) === 'number')
    && isOptionalNumber(value.exitcode,)
    && isOptionalNumber(value.signal,);
}

/**
 Reads a list of process table entries from a parsed JSON value.

 @param value - Parsed JSON value

 @returns Entries of `value` that have the entry shape; empty when `value` is not a list
 */
function processEntries(value: unknown,): readonly ProcessEntry[] {
  return Array.isArray(value,) ? value.filter(isProcessEntry,) : [];
}

/**
 Reads a list of domain names from a parsed JSON value.

 @param value - Parsed JSON value

 @returns The strings in `value`; empty when `value` is not a list of strings
 */
function nameEntries(value: unknown,): readonly string[] {
  return Array.isArray(value,)
    ? value.filter(function isName(entry: unknown,): entry is string {
      return (typeof entry) === 'string';
    },)
    : [];
}

/**
 Reads a number from a parsed JSON value.

 @param fallback - Number used when `value` is not a number

 @param value - Parsed JSON value

 @returns `value` when it is a number, else `fallback`
 */
function numberOr({
  fallback,
  value,
}: {
  readonly fallback: number;
  readonly value: unknown;
},): number {
  return ((typeof value) === 'number') ? value : fallback;
}

/**
 Reads one element of a list held in a parsed JSON value.

 @param index - Position in the list

 @param value - Parsed JSON value expected to be a list

 @returns Element at `index`, or `undefined` when `value` is not a list or is shorter
 */
function elementAt({
  index,
  value,
}: {
  readonly index: number;
  readonly value: unknown;
},): unknown {
  if (!Array.isArray(value,)) {
    return undefined;
  }
  /**
   Element typed as unknown; lists parsed from JSON carry no element type.
   */
  const element: unknown = value[index];
  return element;
}

/**
 Reads and parses a JSON file of the state directory.

 @param name - File name inside the state directory

 @param within - State directory

 @returns Parsed value, or `undefined` when the directory has no such file
 */
async function readJson({
  name,
  within,
}: {
  readonly name: string;
  readonly within: string;
},): Promise<unknown> {
  if (!(await readdir(within,)).includes(name,)) {
    return undefined;
  }
  /**
   Parsed file content, typed as unknown until a guard narrows it.
   */
  const parsed: unknown = JSON.parse(
    await readFile(
      join(
        within,
        name,
      ),
      'utf8',
    ),
  );
  return parsed;
}

//endregion Reading untyped JSON

//region Files

/**
 Directory holding the scenario, the state and the call log.
 */
const directory = process.env
  .MVM_FAKE_VIRSH_DIR;
if (directory === undefined) {
  throw new Error('MVM_FAKE_VIRSH_DIR is not set; the fake virsh needs its state directory',);
}

/**
 Name of the state file inside the state directory.
 */
const STATE_FILE = 'state.json';

/**
 Path of the state file inside the state directory.
 */
const statePath = join(
  directory,
  STATE_FILE,
);

/**
 Reads the scenario the test wrote, or an empty one.

 @returns Scenario for this invocation
 */
async function readScenario(): Promise<Scenario> {
  /**
   Parsed scenario file, when the test wrote one.
   */
  const parsed = await readJson({
    name: 'scenario.json',
    within: String(directory,),
  },);
  return isRecord(parsed,) ? parsed : {};
}

/**
 Reads the simulator state, seeding it from the scenario on first use.

 @param scenario - Scenario whose stale entries seed a fresh state

 @returns Current simulator state
 */
async function readState(scenario: Scenario,): Promise<State> {
  /**
   Parsed state file; absent before the first agent command.
   */
  const parsed = await readJson({
    name: STATE_FILE,
    within: String(directory,),
  },);
  if (!isRecord(parsed,)) {
    return {
      launches: 0,
      processes: processEntries(scenario.staleEntries,),
      removedDefinitions: [],
      statsReads: 0,
      statusReads: 0,
    };
  }
  return {
    launches: numberOr({
      fallback: 0,
      value: parsed.launches,
    },),
    processes: processEntries(parsed.processes,),
    removedDefinitions: nameEntries(parsed.removedDefinitions,),
    statsReads: numberOr({
      fallback: 0,
      value: parsed.statsReads,
    },),
    statusReads: numberOr({
      fallback: 0,
      value: parsed.statusReads,
    },),
  };
}

/**
 Takes the next launch position of the scenario's lists.

 @param current - state as it stands under the lock

 @returns the state with one more launch and the launch position taken
 */
function takeLaunchIndex(current: State,): readonly [
  State,
  number
] {
  return [
    {
      ...current,
      launches: current.launches + 1,
    },
    current.launches,
  ] as const;
}

/**
 Takes the next stats read position of the scenario's list.

 @param current - state as it stands under the lock

 @returns the state with one more stats read and the read position taken
 */
function takeStatsRead(current: State,): readonly [
  State,
  number
] {
  return [
    {
      ...current,
      statsReads: current.statsReads + 1,
    },
    current.statsReads,
  ] as const;
}

/**
 Reads the current state under its lock, applies one change, and writes it
 back before the lock is released.

 @param scenario - Scenario whose stale entries seed a fresh state

 @param change - applies this invocation's change to the current state and answers the state to write and what to return

 @returns what the change answered
 */
async function changeState<Result>({
  scenario,
  change,
}: {
  readonly change: (current: State,) => readonly [
    State,
    Result
  ];
  readonly scenario: Scenario;
},): Promise<Result> {
  return await changeJsonStateFile({
    change,
    path: statePath,
    read: async function readCurrent(): Promise<State> {
      return await readState(scenario,);
    },
  },);
}

/**
 Applies one change to the current state.

 @param scenario - Scenario whose stale entries seed a fresh state

 @param change - the state the change leaves
 */
async function editState({
  scenario,
  change,
}: {
  readonly change: (current: State,) => State;
  readonly scenario: Scenario;
},): Promise<void> {
  await changeState({
    change: function applyChange(current,) {
      return [
        change(current,),
        undefined,
      ] as const;
    },
    scenario,
  },);
}

//endregion Files

//region Output

/**
 Prints a guest agent reply the way `virsh qemu-agent-command` does.

 @param value - Value placed under the reply's `return` key
 */
function reply(value: unknown,): void {
  process.stdout
    .write(`${JSON.stringify({ return: value, },)}\n\n`,);
}

/**
 Fails the invocation the way virsh does: text on standard error, exit status 1.

 @param stderr - Text for standard error
 */
function fail(stderr: string,): void {
  process.stderr
    .write(`${stderr}\n`,);
  process.exitCode = 1;
}

//endregion Output

//region Guest command execution

/**
 Text that makes the emulated PowerShell treat the whole script as unparseable.
 */
const POWERSHELL_PARSE_FAILURE = '<<does-not-parse>>';

/**
 Emulates Windows PowerShell for a script made of single-quoted string literals
 separated by `; `: each literal is written on its own CRLF-terminated line.
 Any other statement fails the way an unknown command does.
 A script containing {@link POWERSHELL_PARSE_FAILURE} fails before any statement runs,
 as PowerShell does for text it cannot parse.

 @param script - Text passed after `-Command`

 @returns Emulated outcome
 */
function runPowerShell(script: string,): Outcome {
  if (script.includes(POWERSHELL_PARSE_FAILURE,)) {
    return {
      exitcode: 1,
      stderr: 'ParserError: fake powershell could not parse the command\r\n',
      stdout: '',
    };
  }
  /**
   Lines written so far; kept when a later statement fails.
   */
  const lines: string[] = [];
  for (const statement of script.split('; ',)) {
    if ((statement.length < 2) || (!statement.startsWith('\'',))
      || (!statement.endsWith('\'',))) {
      return {
        exitcode: 1,
        stderr: `fake powershell: unsupported statement: ${statement}\r\n`,
        stdout: lines.join('',),
      };
    }
    lines.push(`${
      statement
        .slice(
          1,
          -1,
        )
        .replaceAll(
          '\'\'',
          '\'',
        )
    }\r\n`,);
  }
  return {
    exitcode: 0,
    stderr: '',
    stdout: lines.join('',),
  };
}

/**
 Looks up the number of a signal by its name.

 @param name - Signal name such as `SIGKILL`

 @returns Signal number, or 0 when the name is not a signal of this platform
 */
function signalNumber(name: string,): number {
  /**
   Signal numbers of this platform, keyed by the name a command reports.
   */
  const numbers = new Map<string, number>(Object.entries(constants.signals,),);
  return numbers.get(name,) ?? 0;
}

/**
 Runs a launched command: PowerShell is emulated, anything else runs on the host.

 @param arg - Arguments of the launched program

 @param path - Program the guest was asked to run

 @returns Outcome the simulated agent will report
 */
async function runGuestProgram({
  arg,
  path,
}: {
  readonly arg: readonly string[];
  readonly path: string;
},): Promise<Outcome> {
  if (path === 'powershell.exe') {
    return runPowerShell(arg.at(-1,) ?? '',);
  }
  /**
   Real run of the program on the host, so shell semantics are the shell's own.
   */
  const child = spawn(
    path,
    [...arg,],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Exact output of both streams and the values of the child's `close` event: exit status, then signal name.
   */
  const [stdout, stderr, closed,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  /**
   Exit status of the child, or `null` when a signal ended it.
   */
  const status: unknown = closed[0];
  /**
   Name of the signal that ended the child, or `null` on a normal exit.
   */
  const signalName: unknown = closed[1];
  if ((typeof signalName) === 'string') {
    return {
      signal: signalNumber(signalName,),
      stderr,
      stdout,
    };
  }
  return {
    exitcode: numberOr({
      fallback: 1,
      value: status,
    },),
    stderr,
    stdout,
  };
}

//endregion Guest command execution

//region Guest agent commands

/**
 Handles `guest-exec`: runs the command and remembers its result under a process ID.

 @param request - Arguments of the agent command

 @param scenario - Scenario for this invocation
 */
async function guestExec({
  request,
  scenario,
}: {
  readonly request: Readonly<Record<string, unknown>>;
  readonly scenario: Scenario;
},): Promise<void> {
  /**
   Scripted launch failure, when the scenario asks for one.
   */
  const {launchFailure} = scenario;
  if ((typeof launchFailure) === 'string') {
    fail(launchFailure,);
    return;
  }
  /**
   Position of this launch in the scenario's lists, taken atomically.
   */
  const launchIndex = await changeState({
    change: takeLaunchIndex,
    scenario,
  },);
  /**
   Process ID for this launch: scripted when the scenario lists one, else counting up.
   */
  const pid = numberOr({
    fallback: 1_000 + launchIndex,
    value: elementAt({
      index: launchIndex,
      value: scenario.pids,
    },),
  },);
  /**
   Arguments of the launched program; anything that is not text is ignored.
   */
  const arg = Array.isArray(request.arg,)
    ? request.arg
      .filter(function isText(value: unknown,): value is string {
        return (typeof value) === 'string';
      },)
      .map(function asTheGuestSeesIt(command,) {
        return withTheGuestsOwnStartFile({
          command,
          folder: String(directory,),
        },);
      },)
    : [];
  /**
   Outcome the agent will report once the status is read.
   */
  const outcome = await runGuestProgram({
    arg,
    path: String(request.path,),
  },);
  /**
   Scripted status for this launch, when the scenario names one: the element of
   `execExitCodes` at this launch's index, then `execExitCode`, then undefined
   for the status the program exited with.
   */
  const listedExitCode = elementAt({
    index: launchIndex,
    value: scenario.execExitCodes,
  },);
  /**
   Exit status this launch's scenario names: its element of `execExitCodes` when
   it holds one, else `execExitCode`, else undefined for the program's own status.
   */
  const scriptedExitCode = (((typeof listedExitCode) === 'number')
    ? listedExitCode
    : (((typeof scenario.execExitCode) === 'number') ? scenario.execExitCode : undefined));
  /**
   Outcome the agent reports: the launched command's own, or the scripted
   status that stands in for one a case names.
   */
  const reported = (scriptedExitCode === undefined)
    ? outcome
    : {
      ...outcome,
      exitcode: scriptedExitCode,
    };
  await editState({
    change: function addLaunchedEntry(current,) {
      return {
        ...current,
        processes: scenario.loseLaunchedEntry === true
          ? current.processes
          : [
            ...current.processes,
            {
              ...reported,
              pid,
              runningPolls: numberOr({
                fallback: 0,
                value: scenario.runningPolls,
              },),
            },
          ],
      };
    },
    scenario,
  },);
  reply({ pid, },);
}

/**
 Handles `guest-exec-status`: oldest entry for the process ID, removed once it reports exit.

 @param pid - Process ID asked about

 @param scenario - Scenario for this invocation
 */
async function guestExecStatus({
  pid,
  scenario,
}: {
  readonly pid: number;
  readonly scenario: Scenario;
},): Promise<void> {
  /**
   What this status read came to, decided under the state lock.
   */
  const result = await changeState<GuestStatusAnswer>({
    change: function readStatus(current,): readonly [
      State,
      GuestStatusAnswer
    ] {
      /**
       State with this read counted; every branch stores a variant of it.
       */
      const counted = {
        ...current,
        statusReads: current.statusReads + 1,
      };
      /**
       Scripted failure for this read, when the scenario still has one.
       */
      const failure = elementAt({
        index: current.statusReads,
        value: scenario.statusFailures,
      },);
      if ((typeof failure) === 'string')
        return [
          counted,
          {
            kind: 'failed',
            message: failure,
          },
        ] as const;
      /**
       Position of the oldest entry with this process ID.
       */
      const index = current.processes
        .findIndex(function hasPid(entry,) {
          return entry.pid === pid;
        },);
      /**
       Oldest entry with this process ID, when one exists.
       */
      const entry = current.processes[index];
      if (entry === undefined) {
        return [
          counted,
          {
            kind: 'failed',
            message:
              `error: guest agent command failed: unable to execute QEMU agent command 'guest-exec-status': PID ${
              String(pid,)
            } does not exist`,
          },
        ] as const;
      }
      if (entry.runningPolls > 0) {
        return [
          {
            ...counted,
            processes: current.processes
              .with(
              index,
              {
                ...entry,
                runningPolls: entry.runningPolls - 1,
              },
              ),
          },
          { kind: 'running', },
        ] as const;
      }
      return [
        {
          ...counted,
          processes: current.processes
            .toSpliced(
            index,
            1,
            ),
        },
        {
          entry,
          kind: 'exited',
        },
      ] as const;
    },
    scenario,
  },);
  if (result.kind === 'failed') {
    fail(result.message,);
    return;
  }
  if (result.kind === 'running') {
    reply({ exited: false, },);
    return;
  }
  /**
   Entry whose exit is reported now.
   */
  const { entry, } = result;
  reply({
    exited: true,
    ...(entry.exitcode === undefined ? {} : { exitcode: entry.exitcode, }),
    ...(entry.signal === undefined ? {} : { signal: entry.signal, }),
    ...(entry.stdout === ''
      ? {}
      : {
        'out-data': Buffer
          .from(entry.stdout,)
          .toString('base64',),
      }),
    ...(entry.stderr === ''
      ? {}
      : {
        'err-data': Buffer
          .from(entry.stderr,)
          .toString('base64',),
      }),
  },);
}

/**
 Handles `qemu-agent-command [--timeout N] <domain> <json>`.

 @param scenario - Scenario for this invocation

 @param tokens - Arguments after the subcommand name
 */
async function agentCommand({
  scenario,
  tokens,
}: {
  readonly scenario: Scenario;
  readonly tokens: readonly string[];
},): Promise<void> {
  /**
   Positional arguments with `--timeout <seconds>` removed: domain, then the JSON command.
   */
  const positional = tokens.filter(function isPositional(
    token,
    index,
  ) {
    return (token !== '--timeout') && (tokens[index - 1] !== '--timeout');
  },);
  /**
   Guest agent command as mvm wrote it.
   */
  const message: unknown = JSON.parse(positional[1] ?? '{}',);
  if (!isRecord(message,)) {
    fail('error: fake virsh: the agent command is not a JSON object',);
    return;
  }
  /**
   Name of the guest agent command.
   */
  const execute = String(message.execute,);
  /**
   Arguments of the guest agent command; empty when it takes none.
   */
  const request = isRecord(message.arguments,) ? message.arguments : {};
  if (execute === 'guest-ping') {
    reply({},);
    return;
  }
  if (execute === 'guest-shutdown') {
    await takeShutdownRequest({
      domain: String(positional[0],),
      scenario,
    },);
    reply({},);
    return;
  }
  if (execute === 'guest-exec') {
    await guestExec({
      request,
      scenario,
    },);
    return;
  }
  if (execute === 'guest-exec-status') {
    await guestExecStatus({
      pid: Number(request.pid,),
      scenario,
    },);
    return;
  }
  if (isFileCommand(execute,)) {
    /**
     Result of the simulated file command.
     */
    const outcome = await guestFileCommand({
      directory: String(directory,),
      execute,
      request,
      scenario,
    },);
    if ('failure' in outcome) {
      fail(outcome.failure,);
    }
    else {
      reply(outcome.reply,);
    }
    return;
  }
  fail(
    `error: guest agent command failed: unable to execute QEMU agent command '${execute}': The command ${execute} has not been found`,
  );
}

//endregion Guest agent commands

//region Domain definitions

/**
 Text of libvirt's error when a domain has a virtiofs share and no virtiofsd exists, recorded on this host.
 */
const NO_VIRTIOFSD = 'error: operation failed: Unable to find a satisfying virtiofsd';

/**
 Directory holding the XML of every domain defined so far.
 */
const definedDirectory = join(
  directory,
  'defined',
);

/**
 Handles `define <xml file>`: remembers the domain's XML under its name.

 @param xmlPath - File holding the domain XML

 @returns the defined domain's name
 */
async function defineDomain(xmlPath: string,): Promise<string> {
  /**
   Domain XML as mvm wrote it.
   */
  const xml = await readFile(
    xmlPath,
    'utf8',
  );
  /**
   Domain name: the text of the first `name` element.
   */
  const name = xml.slice(
    xml.indexOf('<name>',) + '<name>'.length,
    xml.indexOf('</name>',),
  );
  await mkdir(
    definedDirectory,
    { recursive: true, },
  );
  await writeFile(
    join(
      definedDirectory,
      `${name}.xml`,
    ),
    xml,
  );
  // Keep every definition in order, so a test of a machine redefined around a
  // disk it boots again can read the XML of each definition, not only the last.
  await appendFile(
    join(
      definedDirectory,
      'definitions.jsonl',
    ),
    `${
      JSON.stringify(
        {
          name,
          xml,
        },
      )
    }\n`,
  );
  process.stdout
    .write(`Domain '${name}' defined from ${xmlPath}\n\n`,);
  return name;
}

/**
 Directory holding one file for each domain its guest shut down and nothing started
 since. One file for each domain, so two invocations never rewrite each other's.
 */
const shutDownDirectory = join(
  directory,
  'shut-down',
);

/**
 Whether a domain's guest was told to shut down and the domain was not started since.

 @param domain - Domain name as the call named it

 @returns whether the domain is off for that reason
 */
async function guestShutDown(domain: string,): Promise<boolean> {
  try {
    return (await readdir(shutDownDirectory,)).includes(domain,);
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;

    // No guest was told to shut down yet, so the directory was never made.
    return false;
  }
}

/**
 Arguments of every call made so far, this one included.

 @returns the call log, one list a call
 */
async function loggedCalls(): Promise<readonly (readonly unknown[])[]> {
  /**
   The log's text.
   */
  const log = await readFile(
    join(
      String(directory,),
      'calls.jsonl',
    ),
    'utf8',
  );
  return log.split('\n',)
    .filter(function notEmpty(line,) {
      return line !== '';
    },)
    .map(function parseCall(line,): readonly unknown[] {
      /**
       Parsed call, narrowed to a list.
       */
      const call: unknown = JSON.parse(line,);
      return Array.isArray(call,) ? call : [];
    },);
}

/**
 Handles a `guest-shutdown` request: the domain is marked to go off, unless the
 scenario loses the request or has the guest hang.

 @param domain - Domain name

 @param scenario - Scenario saying which requests reach the guest
 */
async function takeShutdownRequest({
  domain,
  scenario,
}: {
  readonly domain: string;
  readonly scenario: Scenario;
},): Promise<void> {
  /**
   Every call so far.
   */
  const calls = await loggedCalls();
  /**
   Shutdown requests so far, this one included.
   */
  const requests = calls.filter(function isShutdownRequest(call,) {
    return String(call.at(-1,),)
      .includes('"guest-shutdown"',);
  },)
    .length;
  /**
   `start` calls so far.
   */
  const starts = calls.filter(function isStart(call,) {
    return call.includes('start',);
  },)
    .length;
  if ((requests <= numberOr({
    fallback: 0,
    value: scenario.shutdownRequestsLost,
  },))
    || (starts < numberOr({
      fallback: 0,
      value: scenario.shutdownHangsUntilStart,
    },))
    || (await guestShutDown(domain,))) {
    return;
  }
  await mkdir(
    shutDownDirectory,
    { recursive: true, },
  );
  // The file holds how many calls came before the guest took the request.
  await writeFile(
    join(
      shutDownDirectory,
      domain,
    ),
    String(calls.length,),
  );
}

/**
 Whether a domain whose guest took a shutdown request is off by this state query.

 @param domain - Domain name

 @param scenario - Scenario saying how many queries a slow shutdown takes

 @returns whether the query answers that the machine is off
 */
async function guestIsOff({
  domain,
  scenario,
}: {
  readonly domain: string;
  readonly scenario: Scenario;
},): Promise<boolean> {
  if (!(await guestShutDown(domain,)))
    return false;

  /**
   Calls made before the guest took the request.
   */
  const before = Number(await readFile(
    join(
      shutDownDirectory,
      domain,
    ),
    'utf8',
  ),);
  /**
   State queries since, this one included.
   */
  const queries = (await loggedCalls())
    .slice(before,)
    .filter(function isStateQuery(call,) {
      return call.includes('domstate',);
    },)
    .length;
  return queries > numberOr({
    fallback: 0,
    value: scenario.statesBeforeOff,
  },);
}

/**
 Handles `start <domain>`: fails the way libvirt does when the domain has a share nothing can serve.

 @param domain - Domain name

 @param scenario - Scenario saying whether a virtiofsd exists
 */
async function startDomain({
  domain,
  scenario,
}: {
  readonly domain: string;
  readonly scenario: Scenario;
},): Promise<void> {
  /**
   XML the domain was defined with.
   */
  const xml = await readFile(
    join(
      definedDirectory,
      `${domain}.xml`,
    ),
    'utf8',
  );
  if (xml.includes('virtiofs',) && (scenario.virtiofsd !== true)) {
    fail(`error: Failed to start domain '${domain}'\n${NO_VIRTIOFSD}`,);
    return;
  }
  await rm(
    join(
      shutDownDirectory,
      domain,
    ),
    { force: true, },
  );
  process.stdout
    .write(`Domain '${domain}' started\n\n`,);
}

/**
 Handles `domxml-to-native qemu-argv --xml <file>`: converts without defining anything,
 and fails like a start would when the XML has a share nothing can serve.

 @param scenario - Scenario saying whether a virtiofsd exists; `probeFailure` makes the conversion fail with that text

 @param xmlPath - File holding the domain XML
 */
async function convertDomain({
  scenario,
  xmlPath,
}: {
  readonly scenario: Scenario;
  readonly xmlPath: string;
},): Promise<void> {
  /**
   Scripted failure of the conversion, when the scenario asks for one.
   */
  const { probeFailure, } = scenario;
  if ((typeof probeFailure) === 'string') {
    fail(probeFailure,);
    return;
  }
  /**
   Domain XML to convert.
   */
  const xml = await readFile(
    xmlPath,
    'utf8',
  );
  if (xml.includes('virtiofs',) && (scenario.virtiofsd !== true)) {
    fail(NO_VIRTIOFSD,);
    return;
  }
  process.stdout
    .write('qemu-system-x86_64 -name guest=converted\n\n',);
}

//endregion Domain definitions

//region Domain listing

/**
 Text virsh printed on this host with no session daemon and on-demand start disabled, recorded on 2026-10-05.
 */
const CANNOT_CONNECT = [
  'error: failed to connect to the hypervisor',
  'error: Failed to connect socket to \'/run/user/1000/libvirt/virtqemud-sock\': No such file or directory',
].join('\n',);

/**
 Text the fake fails with when a call would have let libvirt start the daemon on
 demand. The fake has no daemon to fork, and mvm must start the daemon itself, so
 a call that leans on the on-demand start fails loudly rather than passing.
 */
const WOULD_START_ON_DEMAND =
  'error: fake virsh: this call would have let virsh start libvirt\'s session daemon on demand';

/**
 What answers this invocation, as the scenario describes it.

 `'would-start-on-demand'` is a call made without `LIBVIRT_AUTOSTART=0` while no
 daemon runs: real virsh would fork one into the caller's cgroup.
 */
type DaemonAnswer = 'absent' | 'answers' | 'would-start-on-demand';

/**
 Reads whether the simulated session daemon answers this invocation.

 @param scenario - Scenario for this invocation

 @returns How the invocation must proceed
 */
async function daemonAnswer(scenario: Scenario,): Promise<DaemonAnswer> {
  if ((scenario.sessionDaemon === undefined) || (scenario.sessionDaemon === 'running'))
    return 'answers';

  if (scenario.sessionDaemon === 'never')
    return 'absent';

  /**
   Whether this call lets libvirt start the daemon itself, as it does unless mvm turns that off.
   */
  const autostart = process.env
    .LIBVIRT_AUTOSTART;

  // A caller that cannot use a systemd unit lets libvirt start the daemon, so this
  // scenario answers only when it may; with autostart off, no daemon answers.
  if (scenario.sessionDaemon === 'on-demand')
    return autostart === '0' ? 'absent' : 'answers';

  if (autostart !== '0')
    return 'would-start-on-demand';

  return (await readdir(String(directory,))).includes(SESSION_DAEMON_UNIT_MARKER,)
    ? 'answers'
    : 'absent';
}

/**
 Forgets the started unit after a command that names a domain, when the scenario
 says the daemon exits at its idle timeout.

 @param scenario - Scenario for this invocation

 @param subcommand - Subcommand this invocation ran
 */
async function forgetDaemonAfterDomainCall({
  scenario,
  subcommand,
}: {
  readonly scenario: Scenario;
  readonly subcommand: string;
},): Promise<void> {
  if ((scenario.daemonStopsAfterDomainCall !== true) || (subcommand === 'list'))
    return;

  await rm(
    join(
      String(directory,),
      SESSION_DAEMON_UNIT_MARKER,
    ),
    { force: true, },
  );
}

/**
 Whether libvirt holds a definition of this domain, which `destroy` and `undefine`
 answer for the way libvirt does.

 A scenario's `domains` stand for the definitions a round was handed, and the
 XMLs `define` wrote stand for the ones it made, so a name in neither is a domain
 this libvirt does not hold. A definition this stand-in's own `undefine` removed is
 gone too, so a `list` after it does not carry the name.
 The text is a stand-in for libvirt's own answer, not
 a capture of it: this host runs no `virsh` outside `mvm`, so no real answer for
 a missing domain could be recorded here.

 @param domain - Domain name as the call named it

 @param scenario - Scenario for this invocation

 @param state - Simulator state, which remembers the definitions `undefine` removed

 @returns whether a definition stands

 @example
 ```ts
 await domainIsDefined({ domain: 'mvm-dev', scenario: { domains: [{ name: 'mvm-dev' }] }, state });
 ```
 */
async function domainIsDefined({
  domain,
  scenario,
  state,
}: {
  readonly domain: string;
  readonly scenario: Scenario;
  readonly state: State;
},): Promise<boolean> {
  if (state
    .removedDefinitions
    .includes(domain,))
    return false;

  /**
   Names the scenario says libvirt holds.
   */
  const claimed = Array.isArray(scenario.domains,)
    ? scenario.domains
      .filter(function isRecordEntry(entry,): entry is Readonly<Record<string, unknown>> {
        return isRecord(entry,);
      },)
      .map(function named(entry,) {
        return String(entry.name,);
      },)
    : [];
  if (claimed.includes(domain,))
    return true;
  try {
    return (await readdir(definedDirectory,)).includes(`${domain}.xml`,);
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;

    // A fake whose `define` never ran has written no definition directory at all,
    // which holds no definition for the same reason an empty one does not.
    return false;
  }
}

/**
 State the stand-in reports for a domain whose scenario names none.
 */
const RUNNING_STATE = 'running';

/**
 State the stand-in reports for a domain that was stopped.
 */
const STOPPED_STATE = 'shut off';

/**
 The state the scenario's `domains` give one machine.

 @param domain - Domain name as the call named it

 @param scenario - Scenario whose `domains` carry the states

 @returns the declared state, or `running` when the scenario names none for it
 */
function declaredState({
  domain,
  scenario,
}: {
  readonly domain: string;
  readonly scenario: Scenario;
},): string {
  /**
   Entry this scenario declares for the domain, when it declares one.
   */
  const declared = Array.isArray(scenario.domains,)
    ? scenario.domains
      .filter(function isRecordEntry(entry,): entry is Readonly<Record<string, unknown>> {
        return isRecord(entry,);
      },)
      .find(function named(entry,) {
        return String(entry.name,) === domain;
      },)
    : undefined;
  if (declared === undefined)
    return RUNNING_STATE;
  return ((typeof declared.state) === 'string') ? declared.state : RUNNING_STATE;
}

/**
 Text the scenario makes a domain command fail with, when it asks for a failure.

 @param domain - domain name as the call named it

 @param scenario - scenario for this invocation

 @param subcommand - the command word

 @returns failure text when the scenario asks for a failure

 @example
 ```ts
 const failure = scriptedFailureOf({ domain: 'mvm-dev', scenario, subcommand: 'destroy' });
 ```
 */
function scriptedFailureOf({
  domain,
  scenario,
  subcommand,
}: {
  readonly domain: string;
  readonly scenario: Scenario;
  readonly subcommand: string;
},): unknown {
  if (subcommand !== 'destroy')
    return scenario.undefineFailure;
  /**
   Stop failures the scenario names per domain.
   */
  const stopFailures = isRecord(scenario.stopFailures,) ? scenario.stopFailures : undefined;
  /**
   Text this exact domain's stop fails with, when the scenario names one.
   */
  const domainStopFailure = stopFailures?.[domain];
  if ((typeof domainStopFailure) === 'string')
    return domainStopFailure;
  return scenario.stopFailure;
}

/**
 Handles `destroy <domain>` and `undefine <domain> [--remove-all-storage]`, which
 answer for a missing domain, a domain libvirt will not stop, and a domain it will
 not undefine the way libvirt does.

 A `destroy` of a domain that is not running fails as libvirt's does, because a
 force-stop of a machine that is off is not an operation libvirt performs. A
 successful `destroy` reports the domain `shut off` afterwards, and a successful
 `undefine` leaves no definition for `list` or `domstate` to find.

 The two lines this fails a shut-off domain with are a stand-in written to
 libvirt's shape, not a capture of it: this host runs no `virsh` outside `mvm`, so
 no real answer could be recorded. No code reads them; mvm reports the text.

 @param domain - Domain name as the call named it

 @param scenario - Scenario for this invocation, whose `stopFailure`,
 `stopFailures` and `undefineFailure` make the call fail and whose
 `undefineDropsDefinition` says a failed `undefine` still removed the definition

 @param state - Simulator state, which records what this call did

 @param subcommand - `destroy` or `undefine`
 */
async function runDomainCommand({
  domain,
  scenario,
  state,
  subcommand,
}: {
  readonly domain: string;
  readonly scenario: Scenario;
  readonly state: State;
  readonly subcommand: string;
},): Promise<void> {
  /**
   Whether a definition stands for this domain, which both commands require.
   */
  const defined = await domainIsDefined({
    domain,
    scenario,
    state,
  },);
  if (!defined) {
    fail(`error: failed to get domain '${domain}'`,);
    return;
  }

  /**
   Text the scenario makes this call fail with, when it asks for a failure.
   */
  const scripted = scriptedFailureOf({
    domain,
    scenario,
    subcommand,
  },);
  if ((typeof scripted) === 'string') {
    if ((subcommand === 'undefine') && (scenario.undefineDropsDefinition === true)) {
      await editState({
        change: function removeDefinition(current,) {
          return {
            ...current,
            removedDefinitions: [
              ...current.removedDefinitions,
              domain,
            ],
          };
        },
        scenario,
      },);
    }
    fail(scripted,);
    return;
  }

  if (subcommand === 'destroy') {
    if ((await guestShutDown(domain,)) || (declaredState({
      domain,
      scenario,
    },) === STOPPED_STATE)) {
      fail([
        `error: Failed to destroy domain '${domain}'`,
        'error: Requested operation is not valid: domain is not running',
      ].join('\n',),);
      return;
    }
  }
  else {
    await editState({
      change: function removeDefinition(current,) {
        return {
          ...current,
          removedDefinitions: [
            ...current.removedDefinitions,
            domain,
          ],
        };
      },
      scenario,
    },);
  }

  process.stdout
    .write(`Domain '${domain}' ${subcommand}d\n\n`,);
}

/**
 Handles `list --all` and `list --all --name` in virsh's output layout.

 @param namesOnly - Whether only names are printed, one per line

 @param scenario - Scenario whose `domains` are listed

 @param state - Simulator state, whose removed definitions are left out
 */
function listDomains({
  namesOnly,
  scenario,
  state,
}: {
  readonly namesOnly: boolean;
  readonly scenario: Scenario;
  readonly state: State;
},): void {
  /**
   Domains the scenario defines and this stand-in has not removed; entries without a name are ignored.
   */
  const domains = Array.isArray(scenario.domains,)
    ? scenario.domains
      .filter(function isRecordEntry(entry,): entry is Readonly<Record<string, unknown>> {
        return isRecord(entry,);
      },)
      .filter(function stillDefined(domain,) {
        /**
         Name of the domain this row stands for.
         */
        const named = String(domain.name,);
        /**
         Whether this stand-in's `undefine` already removed that definition.
         */
        const removed = state
          .removedDefinitions
          .includes(named,);
        return !removed;
      },)
    : [];
  /**
   Output lines: bare names, or virsh's table with its header and separator.
   */
  const lines = namesOnly
    ? domains.map(function nameOf(domain,) {
      return String(domain.name,);
    },)
    : [
      ' Id   Name       State',
      '--------------------------',
      ...domains.map(function rowOf(domain,) {
        return ` -    ${String(domain.name,)}   ${String(domain.state,)}`;
      },),
    ];
  process.stdout
    .write(`${lines.join('\n',)}\n\n`,);
}

//endregion Domain listing

//region Dispatch

/**
 Longest argument written to the call log in full.
 */
const LOGGED_ARGUMENT_CHARACTERS = 2_000;

/**
 Arguments after the `--connect <uri>` pair mvm always passes.
 */
const [subcommand, ...tokens] = process.argv
  .slice(
  process.argv
    .indexOf('--connect',)
    + 2,
  );

await pauseStandIn();
await appendFile(
  join(
    directory,
    'calls.jsonl',
  ),
  `${
    JSON.stringify(
      process.argv
        .slice(2,)
        .map(function shortenForLog(argument,) {
          // A file write carries its data in one argument; the log keeps only enough to recognize the command.
          return argument.length > LOGGED_ARGUMENT_CHARACTERS
            ? `${
              argument.slice(
                0,
                LOGGED_ARGUMENT_CHARACTERS,
              )
            }...`
            : argument;
        },),
    )
  }\n`,
);

/**
 Scenario for this invocation.
 */
const scenario = await readScenario();

/**
 Simulator state for this invocation, which remembers what earlier calls did.
 */
const state = await readState(scenario,);

/**
 What answers this invocation.
 */
const answer = await daemonAnswer(scenario,);

if (answer === 'would-start-on-demand') {
  fail(WOULD_START_ON_DEMAND,);
}
else if (answer === 'absent') {
  fail(CANNOT_CONNECT,);
}
else if (subcommand === 'list') {
  /**
   Scripted failure of the listing, when the scenario asks for one and the call is the listing mvm reads.
   */
  const {listFailure} = scenario;
  if (((typeof listFailure) === 'string') && tokens.includes('--name',)) {
    fail(listFailure,);
  }
  else {
    listDomains({
      namesOnly: tokens.includes('--name',),
      scenario,
      state,
    },);
  }
}
else if (subcommand === 'define') {
  /**
   Name the defined domain carries, so a definition this stand-in's `undefine`
   removed before stands again.
   */
  const definedName = await defineDomain(String(tokens[0],),);
  await editState({
    change: function keepDefined(current,) {
      return {
        ...current,
        removedDefinitions: current.removedDefinitions
          .filter(function stillRemoved(name,) {
            return name !== definedName;
          },),
      };
    },
    scenario,
  },);
}
else if (subcommand === 'start') {
  await startDomain({
    domain: String(tokens[0],),
    scenario,
  },);
}
else if (subcommand === 'domxml-to-native') {
  await convertDomain({
    scenario,
    xmlPath: String(tokens.at(-1,),),
  },);
}
else if ((subcommand === 'destroy') || (subcommand === 'undefine')) {
  await runDomainCommand({
    domain: String(tokens[0],),
    scenario,
    state,
    subcommand,
  },);
}
else if (subcommand === 'qemu-agent-command') {
  await agentCommand({
    scenario,
    tokens,
  },);
}
else if (subcommand === 'domstats') {
  /**
   Totals the scenario lists for the machine's disk.
   */
  const {writtenBytes} = scenario;
  /**
   Position of this stats read, taken atomically before it answers.
   */
  const readIndex = await changeState({
    change: takeStatsRead,
    scenario,
  },);
  /**
   Position of the total answering this call: the next one, or the last.
   */
  const index = Array.isArray(writtenBytes,)
    ? Math.min(
      readIndex,
      writtenBytes.length - 1,
    )
    : 0;
  // The layout `virshDomainStatsPrintRecord` prints (libvirt `tools/virsh-domain-monitor.c`).
  process.stdout
    .write(`Domain: '${String(tokens.at(-1,),)}'\n  block.count=1\n  block.0.name=vda\n  block.0.wr.bytes=${
      String(numberOr({
        fallback: 0,
        value: elementAt({
          index,
          value: writtenBytes,
        },),
      },),)
    }\n\n`,);
}
else if (subcommand === 'domstate') {
  /**
   The machine's state, or the query's scripted failure.

   The query answers only for a domain the scenario declares, as libvirt answers only
   a definition it holds, so the state a case wants is the `state` its `domains` entry
   gives the machine and never a second key beside it.
   */
  const {domstate} = scenario;
  if (isRecord(domstate,)) {
    fail(String(domstate.failure,),);
  }
  else {
    /**
     Domain the call names.
     */
    const domain = String(tokens[0],);
    if (!(await domainIsDefined({
      domain,
      scenario,
      state,
    },))) {
      fail(`error: failed to get domain '${domain}'`,);
    }
    else {
      /**
       State the scenario's `domains` give the machine; `running` when it names none.
       */
      process.stdout
        .write(`${
          (await guestIsOff({
            domain,
            scenario,
          },))
            ? STOPPED_STATE
            : declaredState({
              domain,
              scenario,
            },)
        }\n\n`,);
    }
  }
}
else {
  fail(`error: unknown command: '${String(subcommand,)}'`,);
}

await forgetDaemonAfterDomainCall({
  scenario,
  subcommand: String(subcommand,),
},);

//endregion Dispatch
