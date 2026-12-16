/**
 Reading why a `beam` command failed, in the masked words mvm may repeat, and
 telling a capacity refusal from any other.

 `beam` prints a failed VM command as one error line, so a capacity refusal is
 recognised by the words Beam's own client uses for it. The fragments are taken
 from the installed `beam-client` 0.2.245 (`beta9/channel.py`, `code="CAPACITY"`,
 and `beta9/abstractions/base/capacity.py`, `NoCapacityError`, `no_spare_capacity`)
 plus the plain words a gateway uses for the same state; a stand-in's words in a
 test are the stand-in's own and rest on no claim about the real provider.

 @module
 */

import {
  maskBeamText,
  type BeamAnswer,
} from './runner.ts';

//region Failure words

/**
 What the command printed, masked and cut to one readable message.

 @param answer - what one run of the command answered

 @returns the masked words, or a sentence naming the status when it printed none

 @example
 ```ts
 const said = beamFailureText({ status: 1, stderr: 'Error: ...', stdout: '', timedOut: false });
 ```
 */
export function beamFailureText(answer: BeamAnswer,): string {
  /**
   Both streams masked so no provider address, identifier or link travels in the
   message.
   */
  const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
  if (said !== '')
    return said;
  if (answer.timedOut)
    return 'the command was stopped at its deadline and wrote nothing';
  if (answer.status === undefined)
    return 'the command ended by a signal and wrote nothing';
  return `the command exited ${String(answer.status,)} and wrote nothing`;
}

/**
 Whether a failed `beam vm new` refused the tier for capacity rather than for a
 wrong request, a missing credential or an existing name.

 @param answer - what the failed create answered

 @returns whether the tier was refused for capacity

 @example
 ```ts
 isCapacityRefusal({ status: 1, stderr: 'Error: no capacity for the spot tier', stdout: '', timedOut: false }); // true
 ```
 */
export function isCapacityRefusal(answer: BeamAnswer,): boolean {
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  /**
   Fragments Beam's capacity refusals carry.
   */
  const words = [
    'no capacity',
    'out of capacity',
    'capacity exhausted',
    'no spare capacity',
    'no_spare_capacity',
    'insufficient capacity',
    'resource exhausted',
    'resource_exhausted',
    'no spot',
    'spot unavailable',
    'spot tier is unavailable',
    'status": "capacity',
    'code="capacity"',
  ];
  for (const word of words) {
    if (text.includes(word,))
      return true;
  }
  if (text.includes('spot',)) {
    /**
     Words that make a failure mentioning spot a capacity refusal.
     */
    const capacityWords = [
      'capacity',
      'unavailable',
      'exhausted',
      'no spare',
      'sold out',
      'out of stock',
    ];
    for (const word of capacityWords) {
      if (text.includes(word,))
        return true;
    }
  }
  return false;
}

/**
 The message a create throws when a size was named outright, which Beam has no
 way to honour.

 @param serverType - the name the caller gave

 @param overrideFlag - the option the calling command parsed, when it has one

 @returns the refusal

 @example
 ```ts
 namedSizeRefusal({ overrideFlag: '--server-type', serverType: 'b3-8' });
 ```
 */
export function namedSizeRefusal({
  overrideFlag,
  serverType,
}: {
  readonly overrideFlag?: string;
  readonly serverType: string;
},): string {
  /**
   How the caller named the size, as the message spells it.
   */
  const namedBy = overrideFlag ?? 'the size option';
  return `Beam has no server types to name: a Beam machine is made at the virtual CPUs and memory asked for by --vcpus and --memory, so drop ${namedBy} "${serverType}" and give those floors instead`;
}

//endregion Failure words

/**
 The message a create or listing throws when a caller names a location, which
 Beam does not let mvm choose.

 @param location - the location the caller gave

 @returns the refusal

 @example
 ```ts
 locationRefusal({ location: 'bhs5' });
 ```
 */
export function locationRefusal({ location, }: { readonly location: string; },): string {
  return `Beam has no locations for mvm to choose from: every machine is made where Beam's own scheduling places it, so drop --location "${location}"`;
}
