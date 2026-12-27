// Reading the archive build's answer and ending the machines still remembered by the add suite.

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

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
  addSuiteTestNamesFromListJson,
} from './reading-the-add-suite-test-names-from-a-list.ts';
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
    if (Error.isError(error,))
      return {
        ok: false,
        errorText: error.message,
        ...((standing === undefined) ? {} : { mayStillStandMachine: standing, }),
      };
    return {
      ok: false,
      errorText: String(error,),
      ...((standing === undefined) ? {} : { mayStillStandMachine: standing, }),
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
 destroyRemainingMachinesOnce({ machines, logDir: '/logs' });
 ```
 */
export function destroyRemainingMachinesOnce({
  machines,
  logDir,
}: {
  readonly machines: SuiteMachines;
  readonly logDir: string;
},): readonly StandingMachine[] {
  /**
   Machines that still stand after the second ending.
   */
  const stillStanding: StandingMachine[] = [];
  for (const [index, machine] of machines.all()
    .entries()) {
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
        log: `step10-destroy-once-more-${String(index + 1,)}.log`,
      },);
      machines.remove(machine.name,);
    }
    catch (error: unknown) {
      console.error(`zfs add suite: ending '${machine.name}' once more failed: ${String(error,)}`,);
      stillStanding.push({
        name: machine.name,
        backendKind: machine.backendKind,
      },);
    }
  }
  return stillStanding;
}

/**
 The archive outcome and the test names it listed, or the fallback names when the archive failed.

 @param archivePromise - the shared archive build

 @param buildDirectory - folder the archive list JSON was written into

 @param fallbackNames - names to report when the archive build failed

 @returns the archive outcome and every test name to run

 @example
 ```ts
 await archiveAndNamesOf({ archivePromise, buildDirectory, fallbackNames: [] });
 ```
 */
export async function archiveAndNamesOf({
  archivePromise,
  buildDirectory,
  fallbackNames,
}: {
  readonly archivePromise: Promise<ArchiveOutcome>;
  readonly buildDirectory: string;
  readonly fallbackNames: readonly string[];
}): Promise<{
  readonly outcome: ArchiveOutcome;
  readonly names: readonly string[];
}> {
  /**
   What the archive build answered.
   */
  const outcome = await archivePromise;
  if (!outcome.ok)
    return {
      outcome,
      names: fallbackNames,
    };
  /**
   The rented machine's own test list.
   */
  const listJson = await readFile(
    join(
      buildDirectory,
      'add-tests-list.json',
    ),
    'utf8',
  );
  return {
    outcome,
    names: addSuiteTestNamesFromListJson(listJson,),
  };
}

/**
 Read just the test names out of the archive and names pair.

 @param archiveAndNames - the shared archive outcome and names

 @returns every listed test name

 @example
 ```ts
 await namesOf(Promise.resolve({ outcome, names: [] }));
 ```
 */
export async function namesOf(archiveAndNames: Promise<{
  readonly outcome: ArchiveOutcome;
  readonly names: readonly string[];
}>): Promise<readonly string[]> {
  /**
   The awaited archive outcome and names.
   */
  const answer = await archiveAndNames;
  return answer.names;
}

//endregion Archive and names
