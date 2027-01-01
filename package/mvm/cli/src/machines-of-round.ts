/**
 The machines of one round, cut out of a listing a backend made.

 A round names every machine it rents with a prefix of its own, two letters and a
 hyphen, and `mvm` writes the name after its own `mvm-` prefix. So one listing holds
 every round's machines side by side, and a listing printed whole names machines
 that belong to rounds other than the one reading it, which the rule forbids in any
 committed file (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
 "A destroyed machine's label may stay in evidence").

 The answer keeps the count of the machines it leaves out, which says how many
 rounds shared the listing without naming one of them: a round that prints its own
 listing can say how many others stood beside it, and still publish the line.

 @module
 */

import { VM_PREFIX, } from './config.ts';
import type { VmInfo, } from './list.ts';

/**
 One round's machines, and the count of the machines the listing held of other
 rounds.
 */
export type MachinesOfRound = {
  /**
   The machines whose name begins this round's prefix, in the order the listing
   held them.
   */
  readonly shown: readonly VmInfo[];
  /**
   How many machines of other rounds the listing held, counted and never named.
   */
  readonly leftOut: number;
};

/**
 Cuts a backend's listing down to the machines of one round.
 
 @param machines - the listing's machines, in the order the backend printed them

 @param prefix - the prefix this round gives its own machines, with or without mvm- in front
 
 @returns this round's machines, and the count left out
 
 @throws Error when the prefix is empty, which would show every round's machines

 @example
 ```ts
 machinesOfRound({ machines: listing, prefix: 'yd-' });
 // { shown: [{ name: 'yd-01', state: 'running' }], leftOut: 1 }
 ```
 */
export function machinesOfRound({
  machines,
  prefix,
}: {
  readonly machines: readonly VmInfo[];
  readonly prefix: string;
},): MachinesOfRound {
  /**
   The prefix without the tool's own prefix, so both yd- and mvm-yd- name the same round.
   */
  const barePrefix = prefix.startsWith(VM_PREFIX,)
    ? prefix.slice(VM_PREFIX.length,)
    : prefix;
  if (barePrefix.length === 0) {
    throw new Error(
      'the prefix is empty, and an empty prefix shows every round\'s machines: name the two letters and the hyphen your machines begin with, as yd-',
    );
  }
  /**
   The machines this round's prefix answers for, in the listing's own order.
   */
  const shown = machines.filter(function beginsWithThePrefix(machine,) {
    /**
     The name the round gave the machine, without the tool's own prefix.
     */
    const { name, } = machine;
    /**
     The machine name with any tool prefix removed, so a prefixed listing row matches too.
     */
    const bareName = name.startsWith(VM_PREFIX,)
      ? name.slice(VM_PREFIX.length,)
      : name;
    return bareName.startsWith(barePrefix,);
  },);
  return {
    leftOut: machines.length - shown.length,
    shown,
  };
}
