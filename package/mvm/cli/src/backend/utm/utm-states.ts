/**
 Answering the real state of every machine the notes name: running, stopped, or
 ended. UTM's list is asked once per host, matched by the note's identifier.

 @module
 */

import type {
  HostAskMachineStates,
  HostMachineState,
  HostMachineStateAnswer,
} from '../hosts/index.ts';
import {
  utmList,
  type UtmListRow,
} from './utm-list.ts';

//region Mapping one row

/**
 Maps one UTM row's status to mvm's state word.

 @param status - what `utmctl list` printed for the row

 @returns `running`, `stopped`, or `ended` when UTM does not know the status

 @example
 ```ts
 stateOfUtmStatus('started'); // 'running'
 ```
 */
export function stateOfUtmStatus(status: string,): HostMachineState {
  if (status === 'started')
    return 'running';
  if (status === 'stopped')
    return 'stopped';
  return 'ended';
}

//endregion Mapping one row

//region Asking once per host

/**
 Asks UTM once for its list and answers the state of each noted machine.

 @param alias - SSH alias of the Mac

 @param notes - every note standing on the host

 @returns one answer per note, matched by attempt identifier

 @example
 ```ts
 const states = await askUtmMachineStates({ alias: 'm1', notes, os: 'macos' });
 ```
 */
export async function askUtmMachineStates({
  alias,
  notes,
}: Parameters<HostAskMachineStates>[0],): Promise<readonly HostMachineStateAnswer[]> {
  /**
   UTM's own listing, asked once.
   */
  const rows: readonly UtmListRow[] = await utmList({ alias, },);
  /**
   Rows keyed by identifier.
   */
  const byUuid = new Map(rows.map(function byId(row,) {
    return [
      row.uuid,
      row,
    ] as const;
  },),);
  return notes.filter(function withIdentifier(note,) {
    return note.machineId !== undefined;
  },)
    .map(function stateOf(note,): HostMachineStateAnswer {
      /**
       Row UTM lists under the note's identifier, when it lists one.
       */
      const row = byUuid.get(note.machineId ?? '',);
      if (row === undefined) {
        return {
          attempt: note.attempt,
          state: 'ended',
        };
      }
      return {
        attempt: note.attempt,
        state: stateOfUtmStatus(row.status,),
      };
    },);
};

//endregion Asking once per host
