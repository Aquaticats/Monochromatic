// Ending every machine of the add suite before the suite goes, on SIGTERM, SIGINT or SIGHUP.
//
// What:  remembers which machines the suite asked providers for, ends the child programs still making or using them,
//        destroys every remembered machine by its name on the backend it was asked for, and ends the process by the
//        same signal. A later signal says the ending is still going.
// Why signals: a stopped suite used to leave its machines standing until their three-hour limit; nine stood idle on
//        2026-12-26. A SIGKILL cannot be heard, so every `mvm create` also carries `--end-with-process <suite pid>`,
//        and the next `mvm` command of a rented backend or `auto` ends a machine whose asking process is gone.
// Why synchronous destroys: the handler runs while the process is going, and `mvm destroy` answers only once it has
//        seen the machine gone, so each is awaited before the process ends.

import type {
  ChildProcess,
} from 'node:child_process';

import {
  host,
} from './host-commands.ts';
import type {
  GuestBackendKind,
} from './guest-backend.ts';

//region Constants

/**
 Signals that ask the suite to end.
 */
const ENDING_SIGNALS: readonly NodeJS.Signals[] = [
  'SIGINT',
  'SIGTERM',
  'SIGHUP',
];

/**
 Environment variable through which the suite hands its process number to its child steps, so every create names the
 suite as the process its machine ends with.
 */
export const SUITE_OWNER_PID_ENV = 'ZFS_SUITE_OWNER_PID';

//endregion Constants

//region Signals and tracked children

/**
 Child programs this process started that are still running, so a signal ends them too.
 */
const runningChildren: Set<ChildProcess> = new Set();

/**
 The process number a `mvm create` should name as the process its machine ends with: the suite's own when it handed
 one to this child step, otherwise this process.

 @returns the process number

 @example
 ```ts
 suiteOwnerPid(); // 12345
 ```
 */
export function suiteOwnerPid(): number {
  /**
   The number the suite handed down, or Not a Number when none is readable.
   */
  const handed = Number((process.env[SUITE_OWNER_PID_ENV] ?? '').trim(),);
  return (Number.isInteger(handed,) && (handed > 0)) ? handed : process.pid;
}

/**
 Remembers a child program so a signal ends it before the suite goes.

 @param child - the child program just started

 @example
 ```ts
 const child = spawn('mvm', args);
 trackChildProgram(child);
 ```
 */
export function trackChildProgram(child: ChildProcess,): void {
  runningChildren.add(child,);
  child.once(
    'close',
    function ended() {
      runningChildren.delete(child,);
    },
  );
}

/**
 Ends every tracked child program with SIGKILL.
 */
function killTrackedChildren(): void {
  for (const child of runningChildren) {
    try {
      child.kill('SIGKILL',);
    }
    catch (error: unknown) {
      // The child may have ended between the signal and the kill; the destroy still runs.
      if (!(Error.isError(error,)))
        throw error;
    }
  }
  runningChildren.clear();
}

//endregion Signals and tracked children

//region The machines a suite remembers

/**
 One machine the suite asked a provider for, by the backend word it was asked on.
 */
export type SuiteMachine = {
  readonly name: string;
  readonly backendKind: GuestBackendKind;
};

/**
 What the suite remembers about the machines it has in flight.
 */
export type SuiteMachines = {
  readonly add: (machine: SuiteMachine,) => void;
  readonly remove: (name: string,) => void;
  readonly all: () => readonly SuiteMachine[];
};

/**
 Creates the list of machines a suite remembers.

 @returns the list, with adding, removing and reading all

 @example
 ```ts
 const machines = suiteMachines();
 machines.add({ name: 'suite-part-1', backendKind: 'gcloud' });
 ```
 */
export function suiteMachines(): SuiteMachines {
  /**
   The machines in the order they were asked for.
   */
  const machines: SuiteMachine[] = [];
  return {
    add(machine: SuiteMachine,): void {
      if (!machines.some(function sameName(each: SuiteMachine,): boolean {
        return each.name === machine.name;
      },))
        machines.push(machine,);
    },
    remove(name: string,): void {
      /**
       Position of the named machine, or -1 when it is not there.
       */
      const at = machines.findIndex(function sameName(each: SuiteMachine,): boolean {
        return each.name === name;
      },);
      if (at !== (-1))
        machines.splice(
          at,
          1,
        );
    },
    all(): readonly SuiteMachine[] {
      return [...machines,];
    },
  };
}

//endregion The machines a suite remembers

//region Ending them on a signal

/**
 Ends one remembered machine by its name on the backend it was asked for.

 @param machine - the machine to end

 @param logDir - the suite's log folder

 @param logNumber - number of this stop's log, so each log has its own name
 */
function endOneMachine({
  machine,
  logDir,
  logNumber,
}: {
  readonly machine: SuiteMachine;
  readonly logDir: string;
  readonly logNumber: number;
},): void {
  try {
    host({
      options: { logDir, },
      command: 'mvm',
      args: [
        '--backend',
        machine.backendKind,
        'destroy',
        machine.name,
      ],
      log: `stop-destroy-${String(logNumber,)}.log`,
    },);
  }
  catch (error: unknown) {
    console.error(`zfs add suite: stopping could not destroy '${machine.name}' on '${machine.backendKind}': ${String(error,)}`,);
  }
}

/**
 Installs the signal handlers that end every remembered machine before the process ends.

 @param machines - the machines this suite remembers

 @param logDir - the suite's log folder

 @returns the listening, which disposal ends

 @example
 ```ts
 using stopping = keepTheSuiteEndingItsMachines({ machines, logDir });
 ```
 */
export function keepTheSuiteEndingItsMachines({
  machines,
  logDir,
}: {
  readonly machines: SuiteMachines;
  readonly logDir: string;
},): Disposable {
  /**
   Whether a signal already started the ending.
   */
  const stopping = { started: false, };
  /**
   Ends every remembered machine because `signal` arrived, then ends this process by that signal.

   @param signal - the signal that arrived
   */
  function stopNow(signal: NodeJS.Signals,): void {
    if (stopping.started) {
      console.error(`zfs add suite: ${signal}: still ending the suite's machines`,);
      return;
    }
    stopping.started = true;
    console.error(`zfs add suite: ${signal}: ending every machine of this suite before it goes`,);
    killTrackedChildren();
    /**
     The machines this suite still remembers.
     */
    const ending = machines.all();
    ending.forEach(function endIt(machine: SuiteMachine, index: number,): void {
      endOneMachine({
        machine,
        logDir,
        logNumber: index + 1,
      },);
    },);
    for (const each of ENDING_SIGNALS)
      process.removeAllListeners(each,);
    process.kill(
      process.pid,
      signal,
    );
  }
  /**
   Listens for one ending signal, remembering which signal it was.

   @param signal - signal to listen for

   @returns the listener installed for that signal
   */
  function onSignal(signal: NodeJS.Signals,): void {
    stopNow(signal,);
  }
  for (const signal of ENDING_SIGNALS) {
    process.on(
      signal,
      function listener() {
        onSignal(signal,);
      },
    );
  }
  return {
    [Symbol.dispose](): void {
      for (const signal of ENDING_SIGNALS) {
        process.removeAllListeners(signal,);
      }
    },
  };
}

//endregion Ending them on a signal
