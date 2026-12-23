/**
 Reporting one interrupted Beam create after removing any machine it left and
 ending this process with the same signal.

 @module
 */

import { discardFailedCreate, } from './create-failure.ts';
import type { BeamLog, } from './machine-presence.ts';
import type { BeamMachine, } from './records.ts';
import type { BeamTier, } from './config.ts';

//region Shapes

/**
 What one Beam create has done so far.

 @example
 ```ts
 const state: BeamCreateRunState = { refusals: [], };
 ```
 */
export type BeamCreateRunState = {
  /**
   Refusals each tried tier answered.
   */
  readonly refusals: string[];
  /**
   Machine a readable create answer named.
   */
  made?: BeamMachine;
  /**
   Tier the machine was made on.
   */
  madeTier?: BeamTier;
  /**
   Signal that interrupted this create.
   */
  interrupted?: NodeJS.Signals;
};

//endregion Shapes

//region Interruption

/**
 Removes any machine an interrupted Beam create left under its name, prints the
 interruption sentence and ends this process with the signal that arrived.

 @param fullName - full machine name the create asked for

 @param name - requested machine name without mvm's prefix

 @param rl - logger the removal reports through

 @param signal - signal that interrupted the create

 @example
 ```ts
 await finishInterruptedBeamCreate({ fullName: 'mvm-dev', name: 'dev', rl, signal: 'SIGINT' });
 ```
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
