/**
 What a Beam create removes when it fails or is interrupted, and the sentence
 that names the commands a person uses when that removal itself fails.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  beamTtlSeconds,
  type BeamTier,
} from './config.ts';
import {
  accountQuotaRefusalMessage,
  BeamCreateFailureError,
  beamFailureText,
  classifyBeamAnswer,
} from './failure.ts';
import {
  discardBeamMachine,
  listBeamMachines,
  type BeamLog,
} from './machine-presence.ts';
import {
  machineFromCreateAnswer,
  type BeamMachine,
} from './records.ts';
import type { BeamAllocation, } from './size.ts';
import type { BeamAnswer, } from './runner.ts';

//region Removal

/**
 Removes any machine a failed or interrupted create left under its name and
 answers the sentence that says what became of it.

 @param fullName - full machine name the create asked for, with mvm's prefix

 @param name - requested machine name without mvm's prefix, for the destroy command

 @param rl - logger the removal reports through

 @returns a sentence beginning with a space, or empty text when Beam's listing
 held no machine under this name

 @example
 ```ts
 const said = await discardFailedCreate({ fullName: 'mvm-dev', name: 'dev', rl });
 ```
 */
export async function discardFailedCreate({
  fullName,
  name,
  rl,
}: {
  readonly fullName: string;
  readonly name: string;
  readonly rl: BeamLog;
},): Promise<string> {
  /**
   What removing the machine came to.
   */
  const removal = await discardBeamMachine({
    fullName,
    rl,
  },);
  if (removal.failure === '') {
    return removal.removed
      ? ` ${fullName} was removed, so nothing is left billed.`
      : '';
  }
  return ` Removing ${fullName} also failed: ${removal.failure}. The machine may still stand and bill; run \`mvm --backend beam list\` to see the machines this backend holds, and \`mvm --backend beam destroy ${name}\` to end it.`;
}

//endregion Removal

//region Name already taken

/**
 The sentence a create prints when its refusal says the name already exists:
 the machine under that name belongs to another caller and is left alone.

 @param name - name without mvm's prefix, for the destroy command

 @returns one sentence naming both commands a person acts with

 @example
 ```ts
 createMayStandSentence({ name: 'dev-01' });
 ```
 */
export function createMayStandSentence({ name, }: { readonly name: string; },): string {
  return `This create removed no machine because it cannot know whether a machine of that name is its own: run \`mvm --backend beam list\` to see the machines this backend holds, and \`mvm --backend beam destroy ${name}\` to end it if it is yours.`;
}

/**
 The caller's machine-name prefix: the leading part up to and including its
 first hyphen, or the whole name when it holds none.

 @param name - requested machine name without mvm's prefix

 @returns the prefix its sibling machines share

 @example
 ```ts
 callerPrefixOf('yd-03'); // 'yd-'
 callerPrefixOf('dev'); // 'dev'
 ```
 */
export function callerPrefixOf(name: string,): string {
  /**
   Position of the first hyphen in the name.
   */
  const at = name.indexOf('-',);
  return (at === (-1)) ? name : name.slice(
    0,
    at + 1,
  );
}

//endregion Name already taken

//region Account quota refusal

/**
 Reads Beam's listing once, answering the machines or why the listing could not
 be read.

 @returns the machines Beam lists and the failure text, empty when it answered

 @example
 ```ts
 const listing = await readListingMachines();
 ```
 */
async function readListingMachines(): Promise<{
  readonly machines: readonly BeamMachine[];
  readonly listingFailure: string;
}> {
  try {
    return {
      listingFailure: '',
      machines: await listBeamMachines(),
    };
  }
  catch (error: unknown) {
    return {
      listingFailure: `the machines could not be counted: ${caughtValueText(error,)}`,
      machines: [],
    };
  }
}

/**
 Removes what a Beamed account-quota refusal left, reads Beam's listing to count
 the running machines, and builds the message that names the counts.

 @param answer - what the refused create answered

 @param fullName - full machine name the create asked for

 @param name - requested machine name without mvm's prefix

 @param rl - logger the removal reports through

 @returns the message naming the account's processors, both counts and what
 became of any machine the create left

 @example
 ```ts
 const message = await accountQuotaRefusalText({ answer, fullName: 'mvm-yd-03', name: 'yd-03', rl });
 ```
 */
export async function accountQuotaRefusalText({
  answer,
  fullName,
  name,
  rl,
}: {
  readonly answer: BeamAnswer;
  readonly fullName: string;
  readonly name: string;
  readonly rl: BeamLog;
},): Promise<string> {
  /**
   Beam's masked refusal words.
   */
  const reason = beamFailureText(answer,);
  /**
   The caller's own machine-name prefix.
   */
  const prefix = callerPrefixOf(name,);
  /**
   What became of any machine this refusal left.
   */
  const removed = await discardFailedCreate({
    fullName,
    name,
    rl,
  },);
  /**
   Machines Beam's listing holds now and why it could not be read.
   */
  const listing = await readListingMachines();
  /**
   Machines Beam's listing holds now.
   */
  const { machines, } = listing;
  /**
   Why the listing could not be read, empty when it could.
   */
  const { listingFailure, } = listing;
  /**
   Running machines in the account, which are the ones holding processors.
   */
  const running = machines.filter(function isRunning(machine,) {
    return machine.status === 'running';
  },);
  /**
   Running machines whose name begins the caller's prefix.
   */
  const underCallerPrefix = running.filter(function underPrefix(machine,) {
    return machine.fullName
      .slice(VM_PREFIX.length,)
      .startsWith(prefix,);
  },);
  return `${accountQuotaRefusalMessage({
    count: underCallerPrefix.length,
    name,
    prefix,
    reason: (listingFailure === '') ? reason : `${reason}; ${listingFailure}`,
    total: running.length,
  },)}${removed}`;
}

//endregion Account quota refusal

//region Create answer

/**
 Reads the machine a successful create answer named, removing any machine an
 unreadable answer left and refusing an error-state machine.

 @param answer - what the successful create answered

 @param beforeFailure - called before removal so a signal during cleanup is not handled twice

 @param fullName - full machine name the create asked for

 @param name - requested machine name without mvm's prefix

 @param rl - logger the removal reports through

 @returns the machine the answer named

 @throws Error when the answer cannot be read or reports a machine in state `error`

 @example
 ```ts
 const machine = await acceptedMachineFromCreateAnswer({ answer, beforeFailure, fullName: 'mvm-dev', name: 'dev', rl });
 ```
 */
export async function acceptedMachineFromCreateAnswer({
  answer,
  beforeFailure,
  fullName,
  name,
  rl,
}: {
  readonly answer: BeamAnswer;
  readonly beforeFailure: () => void;
  readonly fullName: string;
  readonly name: string;
  readonly rl: BeamLog;
},): Promise<BeamMachine> {
  /**
   The machine the answer named, or the value reading it raised.
   */
  const parsed = (function parseCreatedMachine(): {
    readonly machine: BeamMachine;
  } | {
    readonly error: unknown;
  } {
    try {
      return {
        machine: machineFromCreateAnswer({
          answer,
          fullName,
        },),
      };
    }
    catch (error: unknown) {
      return { error, };
    }
  })();
  if ('error' in parsed) {
    /**
     What the answer said, masked.
     */
    const reason = beamFailureText(answer,);
    beforeFailure();
    /**
     What became of any machine this unreadable answer left.
     */
    const removed = await discardFailedCreate({
      fullName,
      name,
      rl,
    },);
    throw new BeamCreateFailureError({
      answer,
      cause: parsed.error,
      kind: 'outage',
      message: `creating ${name} failed after Beam answered with an answer this code could not read: ${
        caughtValueText(parsed.error,)
      } (${reason}).${removed}`,
    },);
  }
  /**
   The machine the create answer named.
   */
  const { machine, } = parsed;
  if (machine.status === 'error') {
    beforeFailure();
    /**
     What became of the error-state machine Beam answered with.
     */
    const removed = await discardFailedCreate({
      fullName,
      name,
      rl,
    },);
    throw new BeamCreateFailureError({
      answer,
      kind: classifyBeamAnswer(answer,),
      message: `creating ${name} failed: Beam answered with a machine in state error.${removed}`,
    },);
  }
  return machine;
}

//endregion Create answer

//region Create arguments

/**
 Mebibytes in one gibibyte, the factor between the memory asked for in GiB and
 Beam's `--memory` in MiB.
 */
const MEBIBYTES_PER_GIBIBYTE = 1_024;

/**
 The `beam vm new` words one tier asks for: the size, the tier, the idle pause
 and resume, the optional template and image, and the full machine name.

 @param allocation - vCPUs and GiB the machine is made at

 @param beamImage - image word to pass, or omitted for Beam's default

 @param fullName - full machine name Beam knows the machine by

 @param metadata - repeatable metadata key=value entries Beam shows in its listing

 @param template - saved VM root to boot from, or omitted for Beam's base image

 @param tier - CPU tier to ask for

 @returns the words after `beam vm new`

 @example
 ```ts
 beamNewArgs({ allocation: { memoryGiB: 8, vcpus: 4 }, fullName: 'mvm-dev', tier: 'spot' });
 ```
 */
export function beamNewArgs({
  allocation,
  beamImage,
  fullName,
  metadata = [],
  template,
  tier,
}: {
  readonly allocation: BeamAllocation;
  readonly beamImage?: string;
  readonly fullName: string;
  readonly metadata?: readonly string[];
  readonly template?: string;
  readonly tier: BeamTier;
},): readonly string[] {
  return [
    'vm',
    'new',
    '--cpu',
    String(allocation.vcpus,),
    '--memory',
    String(allocation.memoryGiB * MEBIBYTES_PER_GIBIBYTE,),
    '--cpu-tier',
    tier,
    '--no-desktop',
    '--no-ssh',
    '--ttl',
    String(beamTtlSeconds(),),
    '--idle-action',
    'pause',
    '--auto-resume',
    ...(((template === undefined) || (template === '')) ? [] : [
      '--template',
      template,
    ]),
    ...((beamImage === undefined) ? [] : [
      '--image',
      beamImage,
    ]),
    ...metadata.flatMap(function pairOf(entry,) {
      return [
        '--metadata',
        entry,
      ];
    },),
    fullName,
  ];
}

//endregion Create arguments
