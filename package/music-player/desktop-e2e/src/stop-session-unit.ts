/**
 Stops one transient session unit of the end-to-end runner and reports a refusal to the run's log.
 
 @example
 ```ts
 import { stopSessionUnit, } from './stop-session-unit.ts';
 
 await stopSessionUnit('music-player-e2e-4242-wide',);
 ```
 
 @packageDocumentation
 */

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from './command.ts';

/**
 Stops one session unit with `systemctl --user stop`, naming the unit in a warning when the manager refuses.
 
 @param unit - unit name without the `.service` suffix
 
 @example
 ```ts
 await stopSessionUnit('music-player-e2e-4242-wide',);
 ```
 */
export async function stopSessionUnit(unit: string,): Promise<void> {
  /**
   Tagged logger naming the unit stop.
   */
  const rl = tagged({
    tag: stopSessionUnit.name,
    l: logger,
  },);
  /**
   Result of stopping the unit.
   */
  const stopped = await runCommand({
    command: 'systemctl',
    args: [
      '--user',
      'stop',
      `${unit}.service`,
    ],
  },);
  if (stopped.status !== 0)
    rl.warn(`systemctl could not stop ${unit}.service: ${stopped.stderr}`,);
}
