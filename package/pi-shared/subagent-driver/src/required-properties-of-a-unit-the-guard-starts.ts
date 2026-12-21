/**
 The properties a `systemd-run --user` scope or unit must set before this run's guard lets it start, how one assignment is read out of
 a call's words, and the unit name a call starts with its type suffix.

 `systemd-run --user` starts a control group of its own, which inherits none of the caps of the run's unit: a scope that carries no
 `TasksMax`, `MemoryMax` or `CPUQuota` can grow past every cap the run has, and one that carries no `RuntimeMaxSec` keeps its whole
 control group alive after the process that first held it ends. The guard refuses such a call; the caller sizes every value to its
 own command.

 @module
 */

import { isDeepStrictEqual, } from 'node:util';
import {
  DAEMON_NAME,
  startArguments,
} from '@monochromatic-dev/mvm-cli/ts/libvirt-session-policy/index.ts';
import {
  type AProgramTheGuardStandsInFor,
  callAsWritten,
  THE_REFUSAL_COMES_FROM_THE_GUARD,
} from './names-of-the-stand-ins.ts';

//region Constants

/**
 One property every `systemd-run --user` scope or unit must set, and the option word that adds it.
 */
export type RequiredUnitProperty = {
  /**
   The property's name as systemd writes it.
   */
  readonly name: 'TasksMax' | 'MemoryMax' | 'CPUQuota' | 'RuntimeMaxSec';

  /**
   The option word a caller adds to set it, with a placeholder in place of a value: the guard chooses no number, so the caller sizes
   the value to the command.
   */
  readonly howToAdd: string;
};

/**
 The properties every `systemd-run --user` scope or unit must set, in the order a refusal names them.

 `RuntimeMaxSec` belongs here because `systemd.scope(5)` and `systemd.service(5)` of systemd 262 both document it: a scope that sets
 it is terminated and put into a failure state when it has run longer than the value, and a service is stopped the same way.
 */
export const REQUIRED_PROPERTIES_OF_A_UNIT: readonly RequiredUnitProperty[] = [
  {
    name: 'TasksMax',
    howToAdd: '--property=TasksMax=<the task limit this command needs>',
  },
  {
    name: 'MemoryMax',
    howToAdd: '--property=MemoryMax=<the memory limit this command needs>',
  },
  {
    name: 'CPUQuota',
    howToAdd: '--property=CPUQuota=<the processor share this command needs>%',
  },
  {
    name: 'RuntimeMaxSec',
    howToAdd: '--property=RuntimeMaxSec=<the seconds this whole unit may run>',
  },
];

//endregion Constants

//region Reading assignments

/**
 Notes one `--property=` assignment in the properties a call sets, with a later assignment of the same property replacing an earlier
 one as systemd itself does.

 A property assignment is `NAME=VALUE`: the name is everything before the first equals sign, trimmed, and the value everything after
 it, trimmed. An assignment with no equals sign sets an empty value, which is no cap.

 @param properties - the properties read so far, which this updates

 @param assignment - the text of one `--property=` or `-p` value

 @example
 ```ts
 const properties = new Map<string, string>();
 notePropertyAssignment({ properties, assignment: 'TasksMax=16', });
 ```
 */
export function notePropertyAssignment({
  properties,
  assignment,
}: {
  readonly properties: Map<string, string>;
  readonly assignment: string;
},): void {
  /**
   Where the property's name ends and its value begins.
   */
  const equals = assignment.indexOf('=',);
  /**
   The property's name, trimmed, which is the whole assignment when it names no value.
   */
  const name = ((equals === (-1)) ? assignment : assignment.slice(
    0,
    equals,
  )).trim();
  if (name === '') {
    return;
  }
  properties.set(
    name,
    ((equals === (-1)) ? '' : assignment.slice(equals + 1,)).trim(),
  );
}

/**
 Says whether a property value sets no limit at all, so a property carrying it is not set for the guard's purpose: an empty value,
 or systemd's own `infinity`, which every one of the required properties reads as no cap or no deadline.

 @param value - the value read for one property

 @returns whether the value sets no limit

 @example
 ```ts
 const missing = setsNoLimit({ value: '', }); // true
 ```
 */
function setsNoLimit({ value }: { readonly value: string },): boolean {
  return (value === '') || (value.toLowerCase() === 'infinity');
}

/**
 Reads the required properties a call does not set, in the order the guard names them.

 @param properties - every property the call's words set before its command word

 @returns the properties the call is missing

 @example
 ```ts
 const missing = missingRequiredPropertiesIn({ properties: new Map([['TasksMax', '16',],]), });
 ```
 */
export function missingRequiredPropertiesIn({
  properties,
}: {
  readonly properties: ReadonlyMap<string, string>;
},): readonly RequiredUnitProperty[] {
  return REQUIRED_PROPERTIES_OF_A_UNIT.filter(function isMissing({ name, },) {
    /**
     The value the call set for this property, when it set one at all.
     */
    const value = properties.get(name,);
    return (value === undefined) || setsNoLimit({ value, },);
  },);
}

/**
 Writes a unit name with the suffix of the unit type a `systemd-run` call starts, so a manifest of units names the unit the
 manager actually holds.

 @param unit - the unit name as a caller wrote it, or as the guard generated it

 @param runsAsScope - whether the call carries `--scope`, which starts a `.scope` rather than a `.service`

 @returns the unit name with its `.scope` or `.service` suffix

 @example
 ```ts
 const name = unitNameWithItsType({ unit: 'probe', runsAsScope: true, }); // probe.scope
 ```
 */
export function unitNameWithItsType({
  unit,
  runsAsScope,
}: {
  readonly unit: string;
  readonly runsAsScope: boolean;
},): string {
  if (unit.endsWith('.scope',) || unit.endsWith('.service',)) {
    return unit;
  }
  return `${unit}${runsAsScope ? '.scope' : '.service'}`;
}

/**
 Says what the run is answered with when a `systemd-run --user` call would start a scope or unit without the properties that hold its
 whole control group to caps and a deadline.

 Each missing property stands on its own line, with the option word that adds it and no value of the guard's own: the caller sizes
 every property to its command.

 @param program - the tool the words were given to

 @param words - the words after the program's own name

 @param missing - the required properties the call does not set

 @returns the refusal

 @example
 ```ts
 const refusal = refusedForAUnitWithoutProperties({ program: 'systemd-run', words: ['--user', '--scope', '--', 'true'], missing: REQUIRED_PROPERTIES_OF_A_UNIT });
 ```
 */
export function refusedForAUnitWithoutProperties({
  program,
  words,
  missing,
}: {
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
  readonly missing: readonly RequiredUnitProperty[];
},): string {
  return [
    `\`${callAsWritten({
      program,
      words,
    },)}\` is refused, and nothing was sent: a \`systemd-run --user\` scope or unit must set \`TasksMax\`, \`MemoryMax\`, \`CPUQuota\` and \`RuntimeMaxSec\` so its whole control group is held to caps and a deadline.`,
    ...missing.map(function lineOfMissingProperty({
      name,
      howToAdd,
    },) {
      return `\`${name}\` is missing: add \`${howToAdd}\`.`;
    },),
    'The guard chooses no value and writes no number: size each property to the command.',
    THE_REFUSAL_COMES_FROM_THE_GUARD,
  ].join('\n',);
}

/**
 Checks a user unit's limits after the guard has checked its command and manager.
 One shared service can outlive the requesting run and serve guests of other clients.
 Only mvm's exact argument list with the independently calculated ceiling qualifies.

 @param words - full launch arguments before the guard adds its slice

 @param properties - settings the command passes to the manager

 @param sessionMemoryMax - ceiling mvm derives from this host's physical memory

 @returns acceptance or a refusal naming the missing limits

 @example
 ```ts
 const why = checkUnitLimits({ words: ['--user', 'true'], properties: new Map(), sessionMemoryMax: '47364M' });
 ```
 */
export function checkUnitLimits({
  words,
  properties,
  sessionMemoryMax,
}: {
  readonly words: readonly string[];
  readonly properties: ReadonlyMap<string, string>;
  readonly sessionMemoryMax?: string;
},): { readonly accepted: true } | { readonly refused: string } {
  if (sessionMemoryMax !== undefined) {
    /**
     Rebuild the request from mvm's own settings without trusting any user-supplied arguments.
     */
    const standard = startArguments({
      daemon: [DAEMON_NAME,],
      memoryMax: sessionMemoryMax,
    },);
    if (isDeepStrictEqual(
      words,
      standard,
    ))
      return { accepted: true, };
  }
  /**
   An ordinary unit must carry all the settings for its job.
   */
  const missing = missingRequiredPropertiesIn({ properties, },);
  if (missing.length === 0)
    return { accepted: true, };
  return {
    refused: refusedForAUnitWithoutProperties({
      program: 'systemd-run',
      words,
      missing,
    },),
  };
}

//endregion Reading assignments
