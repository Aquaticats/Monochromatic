/**
 Reading Beam's listing and waiting until a machine has left it.

 A destroy returns only once two reads an interval apart find the machine gone,
 and a create that fails or is interrupted asks the same listing whether its
 machine stands and removes it by name when it does. Both read and delete through
 this module, so the name a create made is the name a destroy ends.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  beamDestroyPollMs,
  DESTROY_TIMEOUT_MS,
  SETTLED_GONE_READS,
} from './config.ts';
import {
  type BeamMachine,
  machinesFromListAnswer,
} from './records.ts';
import {
  maskBeamText,
  runBeam,
} from './runner.ts';

/**
 The logger surface the wait and the discard report through.
 */
export type BeamLog = {
  readonly debug: (message: string,) => void;
  readonly info: (message: string,) => void;
};

//region Constants

/**
 Longest one listing may take before mvm treats it as unanswered.

 The listing measured under a second in issue 6977 on 2026-12-15; sixty seconds
 is far above a slow list and short enough that a stuck command is reported.
 */
export const LIST_TIMEOUT_MS = 60_000;

/**
 Longest one `beam vm rm` may take before mvm treats the delete as unconfirmed.

 `beam vm rm` measured 20.6 s in issue 6977; six times that measurement is 124 s,
 so this is rounded to the same two minutes the destroy's listing wait uses.
 */
export const RM_TIMEOUT_MS = 120_000;

/**
 Environment variable overriding {@link LIST_TIMEOUT_MS}, in milliseconds, for
 a test that cannot wait a real minute; invalid or non-positive values keep the
 default.
 */
export const LIST_TIMEOUT_ENV = 'MVM_BEAM_LIST_TIMEOUT_MS';

/**
 Environment variable overriding {@link RM_TIMEOUT_MS}, in milliseconds, for
 a test that cannot wait a real two minutes; invalid or non-positive values
 keep the default.
 */
export const RM_TIMEOUT_ENV = 'MVM_BEAM_RM_TIMEOUT_MS';

/**
 Reads the deadline of one listing command from {@link LIST_TIMEOUT_ENV} or
 {@link LIST_TIMEOUT_MS}.

 @returns milliseconds

 @example
 ```ts
 beamListTimeoutMs(); // 60_000 without the variable
 ```
 */
export function beamListTimeoutMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[LIST_TIMEOUT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : LIST_TIMEOUT_MS;
}

/**
 Reads the deadline of one delete command from {@link RM_TIMEOUT_ENV} or
 {@link RM_TIMEOUT_MS}.

 @returns milliseconds

 @example
 ```ts
 beamRmTimeoutMs(); // 120_000 without the variable
 ```
 */
export function beamRmTimeoutMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[RM_TIMEOUT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : RM_TIMEOUT_MS;
}

//endregion Constants

//region Reading the listing

/**
 Every mvm-owned Beam machine, read from one `beam vm list` call.

 @param deadlineMs - milliseconds the listing command may take, defaulting to
 {@link beamListTimeoutMs}

 @returns every machine whose name begins mvm's prefix

 @throws Error when the command fails, does not answer in time, or prints
 something other than the JSON list mvm reads

 @example
 ```ts
 const machines = await listBeamMachines();
 ```
 */
export async function listBeamMachines({
  deadlineMs = beamListTimeoutMs(),
}: {
  readonly deadlineMs?: number;
} = {},): Promise<readonly BeamMachine[]> {
  /**
   What the listing command answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'list',
    ],
    deadlineMs,
  },);
  return machinesFromListAnswer({ answer, },);
}

//endregion Reading the listing

//region Waiting for a machine to leave

/**
 The sentence a destroy throws when it could not confirm its machine gone.

 @param name - VM name without the mvm- prefix

 @param reason - what the last read or command said, masked

 @returns the sentence naming the machine and both commands a person acts with

 @example
 ```ts
 destroyNotConfirmedMessage({ name: 'dev-01', reason: 'the listing still showed it as running' });
 ```
 */
export function destroyNotConfirmedMessage({
  name,
  reason,
}: {
  readonly name: string;
  readonly reason: string;
},): string {
  return `the destroy of ${VM_PREFIX}${name} did not confirm it gone: ${reason}. It may still stand and bill; check with \`mvm --backend beam list\` and end it with \`mvm --backend beam destroy ${name}\`.`;
}

/**
 What one read of Beam's listing answered: the machines it holds, or why the
 listing could not be read.
 */
type ListingRead =
  | {
    readonly kind: 'machines';
    readonly machines: readonly BeamMachine[]
  }
    | {
      readonly kind: 'failed';
      readonly detail: string
    };

/**
 Reads Beam's listing once, turning a failure into an answer rather than a throw.

 @returns the machines Beam lists, or what kept the listing from being read
 */
async function readListing(): Promise<ListingRead> {
  try {
    return {
      kind: 'machines',
      machines: await listBeamMachines(),
    };
  }
  catch (error: unknown) {
    return {
      detail: caughtValueText(error,),
      kind: 'failed',
    };
  }
}

/**
 Waits until two reads an interval apart find the machine absent from Beam's
 listing.

 @param name - VM name without the mvm- prefix

 @param rl - logger the wait reports through

 @param timeoutMs - how long to keep reading

 @param pollMs - delay between reads

 @throws Error from {@link destroyNotConfirmedMessage} when the bound passes
 before two reads in a row find it gone

 @example
 ```ts
 await waitUntilBeamGone({ name: 'dev-01', rl });
 ```
 */
export async function waitUntilBeamGone({
  name,
  rl,
  timeoutMs = DESTROY_TIMEOUT_MS,
  pollMs = beamDestroyPollMs(),
}: {
  readonly name: string;
  readonly rl: BeamLog;
  readonly timeoutMs?: number;
  readonly pollMs?: number;
},): Promise<void> {
  /**
   Full name Beam lists the machine under.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  /**
   State of the wait: reads in a row that found it absent, the last status that
   found it, and the last failure that could not read the listing.
   */
  const state: {
    goneReads: number;
    lastStatus: string;
    lastFailure: string;
  } = {
    goneReads: 0,
    lastFailure: '',
    lastStatus: '',
  };
  while (Date.now() < deadline) {
    /**
     What this read found, or why the listing could not be read.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded listing read per poll interval
    const read = await readListing();
    if (read.kind === 'failed') {
      state.lastFailure = read.detail;
      state.lastStatus = '';
      state.goneReads = 0;
    }
    else {
      /**
       The machine this listing names, when it still holds it.
       */
      const found = read.machines
        .find(function sameName(machine,) {
          return machine.fullName === fullName;
        },);
      if (found !== undefined) {
        state.lastStatus = found.status;
        state.lastFailure = '';
        state.goneReads = 0;
        rl.debug(`Beam still lists ${fullName} as ${found.status}`,);
      }
      else {
        state.goneReads += 1;
        state.lastFailure = '';
        if (state.goneReads >= SETTLED_GONE_READS)
          return;
      }
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between reads
    await wait(pollMs,);
  }
  /**
   What the bound ended on, in words.
   */
  const reason = (state.lastFailure !== '')
    ? `the listing could not be read (${state.lastFailure})`
    : (state.lastStatus !== '')
      ? `the listing still showed it as ${state.lastStatus} after ${String(timeoutMs,)}ms`
      : `the listing gave no confirming answer within ${String(timeoutMs,)}ms`;
  throw new Error(destroyNotConfirmedMessage({
    name,
    reason,
  },),);
}

//endregion Waiting for a machine to leave

//region Removing what a failed create left

/**
 What removing a machine by name came to.

 @example
 ```ts
 const removal: BeamDiscard = { failure: '', removed: true };
 ```
 */
export type BeamDiscard = {
  /**
   Whether the machine stood and was removed; false with empty failure means no
   listing held it.
   */
  readonly removed: boolean;
  /**
   Why the removal could not be confirmed, or empty text when it was.
   */
  readonly failure: string;
};

/**
 Removes a machine by the name a create asked for, if Beam's listing holds it,
 and waits until the listing lets it go.

 @param fullName - full machine name the create asked for, with mvm's prefix

 @param rl - logger the removal reports through

 @returns whether it removed a machine, and why it could not when it failed

 @example
 ```ts
 const removal = await discardBeamMachine({ fullName: 'mvm-dev', rl });
 ```
 */
export async function discardBeamMachine({
  fullName,
  rl,
}: {
  readonly fullName: string;
  readonly rl: BeamLog;
},): Promise<BeamDiscard> {
  /**
   The machine's name without mvm's prefix, which the waiting destroy sentence
   and the command it names use.
   */
  const name = fullName.slice(VM_PREFIX.length,);
  /**
   Machines Beam's listing holds now, or the failure that kept them from being
   read.
   */
  const listing = await readListing();
  if (listing.kind === 'failed') {
    return {
      failure: `the listing could not be read (${listing.detail})`,
      removed: false,
    };
  }
  /**
   Whether the listing holds the name this create asked for.
   */
  const present = listing.machines
    .some(function sameName(machine,) {
      return machine.fullName === fullName;
    },);
  if (!present) {
    return {
      failure: '',
      removed: false,
    };
  }
  rl.info(`removing ${fullName}, which the failed create left`,);
  /**
   What `beam vm rm` answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'rm',
      fullName,
    ],
    deadlineMs: beamRmTimeoutMs(),
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    /**
     The command's own words, masked.
     */
    const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
    return {
      failure: `beam vm rm did not finish${(said === '') ? '' : `: ${said}`}`,
      removed: false,
    };
  }
  try {
    await waitUntilBeamGone({
      name,
      rl,
    },);
  }
  catch (error: unknown) {
    return {
      failure: caughtValueText(error,),
      removed: false,
    };
  }
  return {
    failure: '',
    removed: true,
  };
}

//endregion Removing what a failed create left
