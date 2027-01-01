/**
 Reading the `beam` command's JSON answers without carrying a provider identifier,
 address or link anywhere else.

 Only the machine's name, state, vCPUs, memory and tier are read out of a record;
 every other field Beam prints is ignored, so no identifier or address can reach
 a listing, an error message or a log through this module.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import type { BeamTier, } from './config.ts';
import {
  maskBeamText,
  type BeamAnswer,
} from './runner.ts';

//region Shapes

/**
 One machine as mvm reads it from a Beam record.

 @example
 ```ts
 const machine: BeamMachine = { fullName: 'mvm-dev', memoryGiB: 8, status: 'running', tier: 'spot', vcpus: 4 };
 ```
 */
export type BeamMachine = {
  /**
   Full machine name, with mvm's prefix.
   */
  readonly fullName: string;
  /**
   State Beam reports for the machine, lower-cased.
   */
  readonly status: string;
  /**
   Memory the machine has, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Virtual CPUs the machine has.
   */
  readonly vcpus: number;
  /**
   CPU tier the machine was made on, or absent when the record does not carry
   one of the three known names.
   */
  readonly tier?: BeamTier;
  /**
   Saved template the machine booted from, or absent when the record names none.
   */
  readonly templateName?: string;
  /**
   Metadata entries Beam shows for the machine, empty when the record carries
   none.
   */
  readonly metadata?: Readonly<Record<string, string>>;
  /**
   Why Beam says the machine is in its state, or absent when the record says
   none; masked before it reaches a sentence.
   */
  readonly reason?: string;
};

/**
 Sentinel returned when a record names no tier mvm knows.
 */
const NO_TIER: unique symbol = Symbol('returned for no known CPU tier');

/**
 Sentinel kept for no unreadable listing row failing yet.
 */
const NO_FAILURE: unique symbol = Symbol('returned before an unreadable listing row fails');

//endregion Shapes

//region Constants

/**
 Mirabytes in one gibibyte, the factor between Beam's `spec.memory` and GiB.
 */
const MEBIBYTES_PER_GIBIBYTE = 1_024;

/**
 Millicores in one virtual CPU, the factor between Beam's `spec.cpu` and vCPUs.
 */
const MILLICORES_PER_VCPU = 1_000;

//endregion Constants

//region JSON parsing

/**
 Whether `value` is a plain record.

 @param value - candidate value

 @returns whether `value` is an object and not an array

 @example
 ```ts
 isRecord({ name: 'x' }); // true
 isRecord([]); // false
 ```
 */
export function isRecord(value: unknown,): value is Record<string, unknown> {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return !Array.isArray(value,);
}

/**
 Parses the JSON the command printed, or throws the command's own error masked.

 @param answer - what one run of the command answered

 @param what - operation named in the error, such as `list`

 @returns the parsed JSON value

 @throws Error when the answer's status is nonzero or its standard output is not
 JSON, naming the operation and the command's masked words

 @example
 ```ts
 const records = parseBeamJson({ answer, what: 'vm list' });
 ```
 */
export function parseBeamJson({
  answer,
  what,
}: {
  readonly answer: BeamAnswer;
  readonly what: string;
},): unknown {
  /**
   The command's words from both streams, masked before they reach a message.
   */
  const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
  if (answer.timedOut) {
    throw new Error(
      `the beam command for ${what} did not finish before its deadline${(said === '') ? '' : `; it said: ${said}`}`,
    );
  }
  if ((answer.status !== undefined) && (answer.status !== 0)) {
    throw new Error(
      `the beam command for ${what} exited ${String(answer.status,)}${(said === '') ? '' : `: ${said}`}`,
    );
  }
  try {
    return JSON.parse(answer.stdout,);
  }
  catch (error) {
    throw new Error(
      `the beam command for ${what} printed no JSON${(said === '') ? '' : `; it said: ${said}`}`,
      { cause: error, },
    );
  }
}

/**
 Reads the tier word a record's spec carries, or {@link NO_TIER} when it names
 none of the three tiers.

 @param raw - value of the record's `spec.cpu_tier`

 @returns the tier, or {@link NO_TIER}

 @example
 ```ts
 tierOf('spot'); // 'spot'
 tierOf(undefined); // NO_TIER
 ```
 */
function tierOf(raw: unknown,): BeamTier | typeof NO_TIER {
  if (raw === 'spot')
    return 'spot';
  if (raw === 'shared')
    return 'shared';
  if (raw === 'performance')
    return 'performance';
  return NO_TIER;
}

/**
 Reads one Beam record into the machine facts mvm uses, keeping no identifier or
 address.

 @param value - one record parsed from the command's JSON

 @param what - operation named in the error

 @returns the machine description

 @throws Error when the value is not a record carrying the fields mvm reads

 @example
 ```ts
 const machine = machineOfRecord({ value: { name: 'mvm-dev', spec: { cpu: 4000, memory: 8192 }, status: 'running' }, what: 'vm list' });
 ```
 */
export function machineOfRecord({
  value,
  what,
}: {
  readonly value: unknown;
  readonly what: string;
},): BeamMachine {
  if (!isRecord(value,)) {
    throw new Error(`the beam command for ${what} answered a record that is not an object`,);
  }
  /**
   Machine name and state as Beam printed them.
   */
  const {
    name,
    status,
  } = value;
  /**
   The spec block, absent on a record mvm cannot read sizes from.
   */
  const spec = isRecord(value.spec,) ? value.spec : {};
  if ((typeof name) !== 'string') {
    throw new Error(`the beam command for ${what} answered a record with no name`,);
  }
  /**
   CPU in millicores, memory in MiB and tier word, as Beam's spec states them.
   */
  const {
    cpu,
    memory,
    cpu_tier: tierWord,
  } = spec;
  /**
   Tier the record names, when it names one of the three.
   */
  const tier = tierOf(tierWord,);
  /**
   Saved template the machine record names, empty when none is named.
   */
  const templateName = ((typeof value.template) === 'string')
    ? value.template
    : (((typeof spec.template) === 'string') ? spec.template : '');
  /**
   Metadata entries the record carries, from an object, key=value strings or
   objects with key and value.
   */
  const metadata = metadataOf(value.metadata,);
  /**
   Why Beam says the machine is in its state: `stop_reason` is `preempted` for a
   spot machine Beam took back, `crash_reason` and `error` hold a sentence.
   */
  const reason = [
    value.stop_reason,
    value.crash_reason,
    value.error,
  ]
    .find(function nonEmptyText(candidate,): candidate is string {
      return ((typeof candidate) === 'string') && (candidate.trim() !== '');
    },);
  /**
   Metadata keys the record carries, empty when it carries none.
   */
  const metadataKeys = Object.keys(metadata,);
  return {
    fullName: name,
    memoryGiB: ((typeof memory) === 'number') ? (memory / MEBIBYTES_PER_GIBIBYTE) : 0,
    ...((metadataKeys.length === 0) ? {} : { metadata, }),
    ...((reason === undefined) ? {} : { reason, }),
    status: ((typeof status) === 'string') ? status.toLowerCase() : '',
    ...((tier === NO_TIER) ? {} : { tier, }),
    ...((templateName === '') ? {} : { templateName, }),
    vcpus: ((typeof cpu) === 'number') ? (cpu / MILLICORES_PER_VCPU) : 0,
  };
}

/**
 Turns one readable Beam machine into the display row mvm lists and carries on
 an incomplete listing.

 @param machine - machine read from Beam's listing

 @returns the unprefixed display row, keeping size only when the record carries
 it

 @example
 ```ts
 beamVmInfoOf({ fullName: 'mvm-dev', memoryGiB: 4, status: 'running', vcpus: 2 });
 ```
 */
export function beamVmInfoOf(machine: BeamMachine,): VmInfo {
  return {
    name: machine.fullName
      .startsWith(VM_PREFIX,)
      ? machine.fullName
        .slice(VM_PREFIX.length,)
      : machine.fullName,
    state: machine.status,
    ...((machine.memoryGiB > 0) ? { memoryGiB: machine.memoryGiB, } : {}),
    ...((machine.vcpus > 0) ? { vcpus: machine.vcpus, } : {}),
  };
}

/**
 Reads the machine records a `beam vm list` answer carries, keeping only names
 carrying mvm's prefix.

 A known foreign name is dropped before its secondary fields are read, so one
 foreign row cannot hide mvm's machines. A row whose name is unreadable, or an
 owned row mvm cannot read, leaves the listing incomplete: the readable owned
 rows are carried on an {@link IncompleteListingError} for display, while a
 listing with no readable owned row keeps the existing failure.

 @param answer - what the `beam vm list --json` run answered

 @returns every readable mvm-owned machine, in the order Beam listed them

 @throws Error when the answer is not a JSON array or no readable owned row
 exists beside unreadable rows

 @throws IncompleteListingError when some rows cannot be read and readable owned
 rows remain, carrying only those readable rows and a summary free of names,
 identifiers and provider text

 @example
 ```ts
 const machines = machinesFromListAnswer({ answer });
 ```
 */
export function machinesFromListAnswer({
  answer,
}: {
  readonly answer: BeamAnswer;
},): readonly BeamMachine[] {
  /**
   Parsed JSON value of the listing.
   */
  const parsed = parseBeamJson({
    answer,
    what: 'vm list',
  },);
  if (!Array.isArray(parsed,)) {
    throw new Error('the beam command for vm list answered JSON that is not a list',);
  }
  /**
   Readable owned machines collected so far.
   */
  const verified: BeamMachine[] = [];
  /**
   Listing walk state: unreadable row count and the first existing failure kept
   for a listing with no readable owned row.
   */
  const state: {
    unreadable: number;
    firstFailure: Error | typeof NO_FAILURE;
  } = {
    firstFailure: NO_FAILURE,
    unreadable: 0,
  };
  for (const value of parsed) {
    if (!isRecord(value,)) {
      state.unreadable += 1;
      if (state.firstFailure === NO_FAILURE) {
        state.firstFailure = new Error('the beam command for vm list answered a record that is not an object',);
      }
      continue;
    }
    /**
     Name as Beam printed it, when it is text.
     */
    const { name, } = value;
    if ((typeof name) !== 'string') {
      state.unreadable += 1;
      if (state.firstFailure === NO_FAILURE)
        state.firstFailure = new Error('the beam command for vm list answered a record with no name',);
      continue;
    }
    if (!name.startsWith(VM_PREFIX,))
      continue;
    try {
      /**
       Machine record read from the owned row.
       */
      const machine = machineOfRecord({
        value,
        what: 'vm list',
      },);
      verified.push(machine,);
    }
    catch (error: unknown) {
      state.unreadable += 1;
      if (state.firstFailure === NO_FAILURE)
        state.firstFailure = new Error(caughtValueText(error,),);
    }
  }
  if (state.unreadable === 0)
    return verified;
  if (verified.length === 0) {
    if (state.firstFailure !== NO_FAILURE)
      throw state.firstFailure;
    throw new Error('the beam command for vm list answered no readable record',);
  }
  throw new IncompleteListingError({
    machines: verified.map(function toDisplayRow(machine,) {
      return beamVmInfoOf(machine,);
    },),
    unavailable: (state.unreadable === 1) ? 'one Beam machine row' : 'some Beam machine rows',
  },);
}

/**
 Reads the one machine record a `beam vm new` answer carries and checks that it
 is the machine the create asked for.

 @param answer - what the `beam vm new --json` run answered

 @param fullName - full name the create asked for

 @returns the machine description

 @throws Error when the answer is not a record of that name

 @example
 ```ts
 const machine = machineFromCreateAnswer({ answer, fullName: 'mvm-dev' });
 ```
 */
export function machineFromCreateAnswer({
  answer,
  fullName,
}: {
  readonly answer: BeamAnswer;
  readonly fullName: string;
},): BeamMachine {
  /**
   Parsed JSON value of the create's answer.
   */
  const parsed = parseBeamJson({
    answer,
    what: 'vm new',
  },);
  /**
   The machine description read from the record.
   */
  const machine = machineOfRecord({
    value: parsed,
    what: 'vm new',
  },);
  if (machine.fullName !== fullName) {
    throw new Error(
      `the beam command for vm new answered for ${machine.fullName} instead of ${fullName}`,
    );
  }
  return machine;
}

/**
 Turns a Beam metadata field into string entries.

 @param value - metadata field of a Beam record

 @returns the metadata entries
 */
function metadataOf(value: unknown,): Readonly<Record<string, string>> {
  /**
   Collected entries.
   */
  const entries: Record<string, string> = {};
  if (isRecord(value,)) {
    for (const [key, entry] of Object.entries(value,)) {
      if ((typeof entry) === 'string')
        entries[key] = entry;
    }
    return entries;
  }
  if (!Array.isArray(value,))
    return entries;
  for (const entry of value) {
    if ((typeof entry) === 'string') {
      /**
       Separator between key and value.
       */
      const at = entry.indexOf('=',);
      if (at > 0)
        entries[entry.slice(
          0,
          at,
        )] = entry.slice(
          at + 1,
        );
    }
    else if (isRecord(entry,)) {
      /**
       Key entry.
       */
      const key = ((typeof entry.key) === 'string') ? entry.key : entry.Key;
      /**
       Value entry.
       */
      const text = ((typeof entry.value) === 'string') ? entry.value : entry.Value;
      if (((typeof key) === 'string') && ((typeof text) === 'string'))
        entries[key] = text;
    }
  }
  return entries;
}

//endregion JSON parsing
