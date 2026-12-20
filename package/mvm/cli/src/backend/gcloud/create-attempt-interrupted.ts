/**
 Reporting an interrupted Google Cloud create after removing what it may have
 left, and ending the process the way the signal asks.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  discardFailedCreateSentence,
  discardFailedGcloudCreate,
} from './create-cleanup.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';

/**
 Removes a machine an interrupted create may have left, writes the line a person
 reads, and re-raises the signal.

 @param fullName - full machine name with mvm's prefix

 @param name - requested machine name without mvm's prefix

 @param project - project the commands run in

 @param rl - logger

 @param signal - signal that interrupted the create

 @param zones - ordered selected zones

 @example
 ```ts
 await reportInterruptedGcloudCreate({ fullName: 'mvm-dev', name: 'dev', project, rl, signal: 'SIGINT', zones });
 ```
 */
export async function reportInterruptedGcloudCreate({
  fullName,
  name,
  project,
  rl,
  signal,
  zones,
}: {
  readonly fullName: string;
  readonly name: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly signal: NodeJS.Signals;
  readonly zones: readonly string[];
},): Promise<void> {
  try {
    rl.info(`received ${signal} while creating ${fullName}; removing any machine of that name this create left`,);
    /**
     What became of the machine of this create's name.
     */
    const outcome = await discardFailedGcloudCreate({
      fullName,
      project,
      rl,
      zones,
    },);
    /**
     What discarding left came to, in words.
     */
    const removed = discardFailedCreateSentence({
      fullName,
      name,
      outcome,
    },);
    process.stderr
      .write(`mvm: the create of ${fullName} on Google Cloud was interrupted by ${signal}.${removed === '' ? ` ${fullName} was not left on Google Cloud's listing.` : removed}\n`,);
  }
  catch (error: unknown) {
    if (!(Error.isError(error,)))
      throw error;
    process.stderr
      .write(`mvm: cleanup after ${signal} failed: ${caughtValueText(error,)}\n`,);
  }
  process.kill(
    process.pid,
    signal,
  );
}
