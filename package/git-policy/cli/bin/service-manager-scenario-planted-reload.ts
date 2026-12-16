/**
 The one manager-wide reload the reload proof plants itself, and the reading of what it did.

 It is the fixture's own proof that this machine's manager can end a desktop at all: without it, the release's
 `0 time(s)` would be the reading of a manager whose reload never cost anything, and the proof would pass on a machine
 where no reload can end a session.
 */
import {
  setTimeout as pause,
} from 'node:timers/promises';

import {
  type DesktopState,
  describe,
  desktop,
  isAlive,
  reloadDuration,
  reloads,
} from './service-manager-desktop.ts';
import {
  inside,
  type Machine,
} from './service-manager-machine.ts';

/**
 How many times the fixture reads the desktop stand-in after its own planted reload before it says the stand-in did not end.
 A manager that ended the stand-in did so inside the reload, so the first read already answers it; the wait covers the
 moment between the manager's record of the reload and the stand-in's own stop being written down.
 */
const plantedEndReads = 50;

/**
 How long each of those reads waits, in milliseconds.
 */
const plantedEndReadPauseMilliseconds = 200;

/**
 What the fixture's own manager-wide reload came to.
 */
export type PlantedReload = {
  /**
   How many reload records the manager wrote for the planted request, which is one when its event loop read every unit.
   */
  readonly recorded: number;
  /**
   Whether the desktop stand-in and the target bound to it ended after it.
   */
  readonly endedTheDesktop: boolean;
  /**
   The desktop stand-in's state right after it, as `describe` writes it.
   */
  readonly state: string;
};

/**
 What:
  Reads the desktop stand-in after the planted reload, until it has ended or the reads are spent.

 Why:
  A manager that ended the stand-in did so inside its reload, but the two records that say so, the manager's reload line and
  the unit's own stop, are not written in one instant; a read taken once could see the stand-in still active on a machine
  where it ends a moment later.

 @param machine - the machine to read

 @param attempt - how many reads have been made

 @returns the stand-in's state at the first read that found it gone, or after the last read

 @example
 ```ts
 await desktopAfterTheReload({ machine, attempt: 0 });
 ```
 */
async function desktopAfterTheReload({
  machine,
  attempt,
}: {
  readonly machine: Machine;
  readonly attempt: number;
}): Promise<DesktopState> {
  /**
   The stand-in's state now.
   */
  const read = await desktop({ machine, });
  if ((!isAlive(read,)) || (attempt >= plantedEndReads)) return read;
  await pause(plantedEndReadPauseMilliseconds,);
  return desktopAfterTheReload({
    machine,
    attempt: attempt + 1,
  });
}

/**
 What:
  Asks the manager for the one manager-wide reload the fixture plants, and reads what it did.

 Why:
  The steps after it say the release under test asks for no such read of every unit, and that proves nothing unless this
  machine's manager is shown ending the unrelated desktop on one. The request is the fixture's own: no release runs it, and
  the report's line says so, so a reader cannot take it for something a commit did.

 @param machine - the machine whose manager is asked

 @param steps - the arm's step lines, which this reading adds one line to

 @param countedFrom - how many reloads the manager had run before this request

 @returns whether the manager recorded the reload, and whether the desktop stand-in ended after it

 @example
 ```ts
 const planted = await plantedReload({ machine, steps, countedFrom: 1 });
 ```
 */
export async function plantedReload({
  machine,
  steps,
  countedFrom,
}: {
  readonly machine: Machine;
  readonly steps: string[];
  readonly countedFrom: number;
}): Promise<PlantedReload> {
  await inside({
    machine,
    script: 'systemctl --user daemon-reload',
  });
  /**
   Every reload record the manager's log holds, of which the planted request is the one after the count this call was given.
   */
  const records = await reloads({ machine, });
  /**
   How many reload records the planted request added to the manager's log.
   */
  const recorded = records.length - countedFrom;
  /**
   The planted reload as the manager recorded it, so the report says how long a re-read this machine's manager took.
   */
  const plantedRecord = records[countedFrom] ?? 'the manager recorded no reload for it';
  /**
   The stand-in's state, read until it ends or the reads are spent.
   */
  const read = await desktopAfterTheReload({
    machine,
    attempt: 0,
  });
  steps
    .push(`the fixture's own planted reload: the manager recorded ${String(recorded)} re-read of every unit it holds (${reloadDuration({ line: plantedRecord, })}), and the desktop stand-in after it read ${describe({ state: read, })}; the fixture planted this reload and no release asked for it`);
  return {
    recorded,
    endedTheDesktop: !isAlive(read,),
    state: describe({ state: read, }),
  };
}
