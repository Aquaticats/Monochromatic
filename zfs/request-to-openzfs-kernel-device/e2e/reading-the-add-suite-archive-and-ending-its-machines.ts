// Reading the archive build's answer and ending the machines still remembered by the add suite.

import {
  buildAddTestsOnRentedMachine,
} from './building-the-add-tests-on-a-rented-machine.ts';
import {
  host,
} from './host-commands.ts';
import type {
  ArchiveOutcome,
} from './one-add-suite-guest-share.ts';
import {
  AddTestsBuildError,
} from './reading-the-add-tests-archive-command-result.ts';
import type {
  StandingMachine,
} from './the-add-suite-standing-machines.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import type {
  SuiteMachine,
  SuiteMachines,
} from './the-suite-ends-its-machines-when-stopped.ts';

//region Archive and names

/**
 Build the archive and turn either answer into an outcome value.

 @param options - the run's options

 @param buildDirectory - folder the archive files are written into

 @returns success, or the failure that stopped the archive build

 @example
 ```ts
 await archiveOutcomeOf({ options, buildDirectory: '/work/add-tests-build' });
 ```
 */
export async function archiveOutcomeOf({
  options,
  buildDirectory,
}: {
  readonly options: Options;
  readonly buildDirectory: string;
}): Promise<ArchiveOutcome> {
  try {
    /**
     What the archive build answered about its machine.
     */
    const answer = await buildAddTestsOnRentedMachine({
      options,
      buildDirectory,
    },);
    return {
      ok: true,
      errorText: '',
      ...((answer.mayStillStandMachine === undefined) ? {} : { mayStillStandMachine: answer.mayStillStandMachine, }),
    };
  }
  catch (error: unknown) {
    /**
     The machine a failed archive build's cleanup could not confirm gone.
     */
    const standing = (error instanceof AddTestsBuildError)
      ? error.mayStillStandMachine
      : undefined;
    /**
     Whether mvm refused because no machine could be rented, so another machine can run the suite.
     */
    const noMachine = (error instanceof AddTestsBuildError) && (error.noMachine === true);
    if (Error.isError(error,))
      return {
        ok: false,
        errorText: error.message,
        ...((standing === undefined) ? {} : { mayStillStandMachine: standing, }),
        ...(noMachine ? { noMachine: true, } : {}),
      };
    return {
      ok: false,
      errorText: String(error,),
      ...((standing === undefined) ? {} : { mayStillStandMachine: standing, }),
      ...(noMachine ? { noMachine: true, } : {}),
    };
  }
}

/**
 Destroy every machine still remembered once more, and answer the machines that still stand after it.

 @param machines - the suite's remembered machines

 @param logDir - the suite's log folder

 @returns the machines whose second ending did not confirm them gone

 @example
 ```ts
 await destroyRemainingMachinesOnce({ machines, logDir: '/logs' });
 ```
 */
export async function destroyRemainingMachinesOnce({
  machines,
  logDir,
}: {
  readonly machines: SuiteMachines;
  readonly logDir: string;
},): Promise<readonly StandingMachine[]> {
  /**
   Every machine this suite still remembers.
   */
  const all = machines.all();
  /**
   Whether each machine's second ending confirmed it gone.
   */
  const ended = await Promise.all(all.map(async function endOne(
    machine: SuiteMachine,
    index: number,
  ): Promise<boolean> {
    try {
      await host({
        options: { logDir, },
        command: 'mvm',
        args: [
          '--backend',
          machine.backendKind,
          'destroy',
          machine.name,
        ],
        log: `step10-destroy-once-more-${String(index + 1,)}.log`,
      },);
      return true;
    }
    catch (error: unknown) {
      console.error(`zfs add suite: ending '${machine.name}' once more failed: ${String(error,)}`,);
      return false;
    }
  },),);
  /**
   Machines that still stand after the second ending.
   */
  const stillStanding: StandingMachine[] = [];
  for (const [index, machine] of all.entries()) {
    if (ended[index] === true) {
      machines.remove(machine.name,);
      continue;
    }
    stillStanding.push({
      name: machine.name,
      backendKind: machine.backendKind,
    },);
  }
  return stillStanding;
}

//endregion Archive and names
