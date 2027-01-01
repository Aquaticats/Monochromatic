/**
 Which machines an OVHcloud destroy ends, read from the one word it was given.

 A destroy takes one word, and that word can name a machine in two ways:
 OVHcloud's listing carries a name a person chose, and an identifier OVHcloud
 chose. `mvm --backend ovh destroy dev` reads the word as a name, which ends every
 machine the listing holds under it, because OVHcloud does not make a name unique
 and two machines of one name have no other command that reaches them
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "Rented machines that share a name (`mvm`, OVHcloud)").
 `mvm --backend ovh destroy --by id <identifier>` reads it as an identifier,
 which ends the one machine OVHcloud numbers that way, and
 `mvm --backend ovh destroy --by name <name>` reads it as a name.

 The readings are one namespace here, not two, because a name this tool accepts
 can be written exactly like an identifier: names take letters, digits and
 hyphens, and an identifier takes the same. So a word that matches both is
 refused, and the refusal prints the two commands that settle it. The identifier
 reading looks only among the machines the backend's own scope returns, the
 project's instances whose name carries mvm's prefix, so an identifier of any
 other instance is refused rather than deleted.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import type { DestroyReading, } from '../types.ts';
import {
  mvmInstances,
  mvmNamedIn,
} from './instances.ts';
import type { OvhInstance, } from './types.ts';

//region Shapes

/**
 What a destroy's one word turned out to name.

 @example
 ```ts
 const target: OvhDestroyTarget = { by: 'name', instances: [instance], name: 'dev' };
 ```
 */
export type OvhDestroyTarget = {
  /**
   Which reading of the word the destroy takes, which is the reading the caller
   asked for or the one reading the word fits.
   */
  readonly by: DestroyReading;
  /**
   The machines the destroy ends, in the listing's order: every machine of the name
   for the `name` reading, the one machine of the identifier for the `id` reading,
   and none when no machine holds the name.
   */
  readonly instances: readonly OvhInstance[];
  /**
   The machine's name without mvm's prefix, which is the name this host's folder
   for the machine carries.
   */
  readonly name: string;
};

//endregion Shapes

//region What a refusal says

/**
 Says why an identifier ended nothing: no machine the backend owns carries it.

 The scope is named rather than the project, because that is the boundary every
 read of this backend applies: the credentials already name one project, and the
 prefix is what says which of its instances are mvm's.

 @param word - the identifier as the caller typed it

 @returns the sentence the refusal throws

 @example
 ```ts
 noMachineWithIdentifierMessage({ word: 'instance-web' });
 ```
 */
export function noMachineWithIdentifierMessage({ word, }: { readonly word: string; },): string {
  return `no mvm-managed OVHcloud instance has the identifier ${word}: the project's listing holds no instance of that identifier whose name begins ${VM_PREFIX}, and an instance mvm does not own is never deleted. List the project's machines with mvm --backend ovh list.`;
}

/**
 Says why a word that names a machine two ways ended nothing, and prints the
 command for each reading.

 @param word - the word as the caller typed it

 @returns the sentence the refusal throws

 @example
 ```ts
 bothReadingsMessage({ word: 'dev' });
 ```
 */
export function bothReadingsMessage({ word, }: { readonly word: string; },): string {
  return `${word} is both a machine's name and another machine's identifier, so this destroy would end a machine the caller did not mean. Say which reading: mvm --backend ovh destroy --by name ${word} ends every machine the project's listing holds under that name, and mvm --backend ovh destroy --by id ${word} ends the one machine with that identifier.`;
}

//endregion What a refusal says

//region Resolving the word

/**
 Reads the one word a destroy was given as the machines it ends.

 The identifier reading is taken first and only where the caller asked for it, so
 a word the caller named as a name is never matched against identifiers, and a
 word the caller named as an identifier is never matched against names.

 @param by - the reading the caller asked for, absent when it named none

 @param instances - every instance of the project, as one listing read it

 @param word - the word as the caller typed it

 @returns the reading taken, the machines it ends and the unprefixed name

 @throws Error from {@link noMachineWithIdentifierMessage} when the caller named
 the identifier reading and no machine the backend owns carries that identifier

 @throws Error from {@link bothReadingsMessage} when the caller named no reading
 and the word is both a machine's name and another machine's identifier

 @example
 ```ts
 ovhDestroyTarget({ instances, word: 'dev' }); // { by: 'name', instances: [...], name: 'dev' }
 ```
 */
export function ovhDestroyTarget({
  by,
  instances,
  word,
}: {
  readonly by?: DestroyReading;
  readonly instances: readonly OvhInstance[];
  readonly word: string;
},): OvhDestroyTarget {
  if (by === 'run-name')
    refuseRunNameReading({ kind: 'ovh', },);
  /**
   The machines the project lists under that name, in the listing's order.
   */
  const named = mvmNamedIn({
    instances,
    name: word,
  },);
  /**
   The machine the backend owns whose identifier that is, if any.
   */
  const identified = by === 'name'
    ? undefined
    : mvmInstances({ instances, },)
      .find(function sameIdentifier(instance,) {
        return instance.id === word;
      },);
  if (by === 'id') {
    if (identified === undefined) {
      throw new Error(noMachineWithIdentifierMessage({ word, },),);
    }
    return {
      by: 'id',
      instances: [identified,],
      name: identified.name
        .slice(VM_PREFIX.length,),
    };
  }
  if ((by === undefined)
    && (named.length > 0)
    && (identified !== undefined)) {
    throw new Error(bothReadingsMessage({ word, },),);
  }
  if (identified !== undefined) {
    return {
      by: 'id',
      instances: [identified,],
      name: identified.name
        .slice(VM_PREFIX.length,),
    };
  }
  return {
    by: 'name',
    instances: named,
    name: word,
  };
}

//endregion Resolving the word
