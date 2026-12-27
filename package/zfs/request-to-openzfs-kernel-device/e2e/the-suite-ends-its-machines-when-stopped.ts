// Ending every machine of the add suite before the suite goes, on SIGINT, SIGTERM or SIGHUP.
//
// What:  remembers the names of the suite's machines with the backend each was asked on, ends the child programs
//        still running, destroys every remembered machine by its name, and ends this process by the same signal.
// Why only names: `mvm create` carries `--end-with-process <suite pid>`, so the next rung on a rented backend or `auto`
//        ends a machine whose suite is gone, also after a SIGKILL; the signal handler only saves that wait.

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

//region The suite's process number and running children

/**
 The words that let a machine end with the suite: `--end-with-process` and the process number the suite handed down.

 A create nobody handed a number gets no words. That is the recipe's single `create` step, which the wrapper's release
 gate runs for a machine it goes on using: the step's own process is gone as soon as the machine stands, so naming it
 let the next `mvm` command delete the machine under the gate (2026-12-27, four times within a minute of the create).

 @returns the words, or none

 @example
 ```ts
 endWithTheSuiteWords(); // ['--end-with-process', '12345']
 ```
 */
export function endWithTheSuiteWords(): readonly string[] {
  /**
   The number the suite handed down, or Not a Number when none is readable.
   */
  const handed = Number((process.env[SUITE_OWNER_PID_ENV] ?? '').trim(),);
  return (Number.isInteger(handed,) && (handed > 0))
    ? [
      '--end-with-process',
      String(handed,),
    ]
    : [];
}

/**
 Child programs this process started that are still running, so a signal ends them too.
 */
const runningChildren = new Set<ChildProcess>();

/**
 Remembers a child program so a signal ends it before the suite goes.

 @param child - the child program just started

 @example
 ```ts
 trackChildProgram(spawn('mvm', args));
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
 Ends every tracked child program with SIGKILL, for a signal or an archive that cannot come any more.

 @example
 ```ts
 killTrackedChildren();
 ```
 */
export function killTrackedChildren(): void {
  for (const child of runningChildren) {
    try {
      child.kill('SIGKILL',);
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)))
        throw error;
    }
  }
  runningChildren.clear();
}

/**
 Actions a suite runs synchronously on its way out, such as moving fetched files out of its checkout.
 */
const exitActions = new Set<() => void>();

/**
 Registers an action that runs on the suite's way out or when a signal stops it.

 @param action - synchronous cleanup to run

 @returns a disposable that unregisters the action

 @example
 ```ts
 using cleanup = registerSuiteExitAction(() => moveFetchedFiles());
 ```
 */
export function registerSuiteExitAction(action: () => void,): Disposable {
  exitActions.add(action,);
  return {
    [Symbol.dispose](): void {
      exitActions.delete(action,);
    },
  };
}

/**
 Runs every registered exit action, keeping going when one throws.

 @example
 ```ts
 runSuiteExitActions();
 ```
 */
export function runSuiteExitActions(): void {
  for (const action of exitActions) {
    try {
      action();
    }
    catch (error: unknown) {
      console.error(`zfs add suite: an exit action failed: ${String(error,)}`,);
    }
  }
}

//endregion The suite's process number and running children

//region Remembered names and the signal handler

/**
 One machine the suite asked a provider for, by the name it gave and the backend word it asked on.
 */
export type SuiteMachine = {
  readonly name: string;
  readonly backendKind: GuestBackendKind;
};

/**
 The suite's machine names and the handlers that end them on a signal.
 */
export type SuiteMachines = {
  readonly add: (machine: SuiteMachine,) => void;
  readonly remove: (name: string,) => void;
  readonly all: () => readonly SuiteMachine[];
};

/**
 Creates the list of the suite's machine names.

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

/**
 Destroys one remembered machine by its name on the backend it was asked on.

 @param machine - the machine to end

 @param logDir - the suite's log folder

 @param logNumber - number of this stop's log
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
 Installs the signal handlers that end every remembered machine before this process ends.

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
   Ends the remembered machines and this process because `signal` arrived.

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
    runSuiteExitActions();
    machines.all()
      .forEach(function endIt(
        machine: SuiteMachine,
        index: number,
      ): void {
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
   Listens for one ending signal and hands its name to the handler.

   @param signal - signal to listen for

   @returns the listener installed for that signal
   */
  function listenerFor(signal: NodeJS.Signals,): () => void {
    return function onIt(): void {
      stopNow(signal,);
    };
  }
  /**
   Every listener installed, so disposal removes exactly those.
   */
  const installed: readonly {
    readonly signal: NodeJS.Signals;
    readonly listener: () => void
  }[] = ENDING_SIGNALS.map(function one(signal: NodeJS.Signals,) {
    /**
     The listener for this signal.
     */
    const listener = listenerFor(signal,);
    process.on(
      signal,
      listener,
    );
    return {
      signal,
      listener,
    };
  },);
  return {
    [Symbol.dispose](): void {
      for (const each of installed)
        process.removeListener(
          each.signal,
          each.listener,
        );
    },
  };
}

//endregion Remembered names and the signal handler
