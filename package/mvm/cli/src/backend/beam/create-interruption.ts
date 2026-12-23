/**
 Reporting one interrupted Beam create after removing any machine it left and
 ending this process with the same signal.

 @module
 */

import { discardFailedCreate, } from './create-failure.ts';
import type { BeamLog, } from './machine-presence.ts';

//region Interruption

/**
 Removes any machine an interrupted Beam create left under its name, prints the
 interruption sentence and ends this process with the signal that arrived.

 @param fullName - full machine name the create asked for

 @param name - requested machine name without mvm's prefix

 @param rl - logger the removal reports through

 @param signal - signal that interrupted the create
 */
export async function finishInterruptedBeamCreate({
  fullName,
  name,
  rl,
  signal,
}: {
  readonly fullName: string;
  readonly name: string;
  readonly rl: BeamLog;
  readonly signal: NodeJS.Signals;
},): Promise<void> {
  rl.info(`received ${signal} while creating ${fullName}; removing any machine of that name this create left`,);
  /**
   What became of any machine of this create's name.
   */
  const removed = await discardFailedCreate({
    fullName,
    name,
    rl,
  },);
  process.stderr
    .write(`mvm: the create of ${fullName} was interrupted by ${signal}.${removed === '' ? ` ${fullName} was not left on Beam's listing.` : removed}\n`,);
  process.kill(
    process.pid,
    signal,
  );
}

//endregion Interruption
