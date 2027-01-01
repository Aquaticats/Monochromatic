/**
 Asking Beam once whether a machine still runs after its client ended with the
 process manager words, and answering the status and sentence a run ends with.

 The listing is the one Beam's `beam vm list` answers. A machine the listing no
 longer names, or names in a state other than running or starting, is gone for
 the command; a machine the listing still names as running or starting is still
 there, so only the connection was lost.

 @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import type { ExecResult, } from '../../exec.ts';
import { VM_PREFIX, } from '../../config.ts';
import {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  type RunCommitMachineGoneReason,
  runCommitMachineGoneSentence,
} from '../run-commit/machine-gone.ts';
import {
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  connectionBrokeBeamUnansweredSentence,
  connectionBrokeWhileRunningSentence,
} from '../run-commit/connection-gave-up.ts';
import {
  listBeamMachines,
} from './machine-presence.ts';
import type { BeamMachine, } from './records.ts';
import { maskBeamText, } from './runner.ts';

//region Constants

/**
 Machine states in which a command can still run; any other named state or an
 absent machine is gone for the run.

 Beam's lifecycle documentation lists `starting`, `running`, `stopping`,
 `stopped`, `paused` and `error`, and the client's table also names `queued`
 and `deleted`. Only `running` and `starting` keep the command alive; a spot
 preemption stops a VM (`spot interruption behavior`), so stopped counts gone.
 */
const STILL_RUNS_STATUSES: ReadonlySet<string> = new Set([
  'running',
  'starting',
]);

/**
 The `stop_reason` of a spot machine Beam took back, as its listing with ended
 machines holds it for the machines of 2026-12-28.
 */
const BEAM_PREEMPTED_REASON = 'preempted';

/**
 Sentinel saying Beam gave no reason for the machine's end.
 */
const NO_GONE_REASON: unique symbol = Symbol('NO_GONE_REASON: Beam gave no reason for the machine end',);

//endregion Constants

//region Shapes

/**
 What asking Beam about a machine after the client's gone words came to.
 */
export type BeamMachineAfterClientGone = {
  /**
   Exit status the run ends with.
   */
  readonly code: number;
  /**
   Whether Beam's listing showed the machine gone.
   */
  readonly machineGone: boolean;
  /**
   Why the provider said the machine is gone, when it said.
   */
  readonly reason?: RunCommitMachineGoneReason;
  /**
   Sentence to print on standard error.
   */
  readonly sentence: string;
};

/**
 One read of Beam's listing: the machines it holds, or why it failed.
 */
type ClientGoneListing =
  | {
    readonly detail: string;
    readonly kind: 'failed';
  }
    | {
      readonly kind: 'listed';
      readonly machines: readonly BeamMachine[];
    };

//endregion Shapes

//region Reading

/**
 Turns Beam's reason on a machine record into the gone sentence's reason.

 @param machine - machine record Beam listed

 @returns the reason, or {@link NO_GONE_REASON} when Beam gave none

 @example
 ```ts
 const reason = beamMachineGoneReason({ fullName: 'mvm-dev', memoryGiB: 8, reason: 'preempted', status: 'stopped', vcpus: 4 });
 ```
 */
function beamMachineGoneReason(machine: BeamMachine,): RunCommitMachineGoneReason | typeof NO_GONE_REASON {
  /**
   Reason text Beam gave.
   */
  const reasonText = machine.reason ?? '';
  /**
   Reason text Beam gave, trimmed.
   */
  const reason = reasonText.trim();
  if (reason === '')
    return NO_GONE_REASON;
  if (reason === BEAM_PREEMPTED_REASON)
    return { kind: 'spot-taken-back', };
  return {
    kind: 'because',
    words: `Beam reported ${maskBeamText(reason,)}`,
  };
}

/**
 Reads Beam's machine listing, turning a failure into an answer rather than a
 throw.

 @returns the machines Beam lists, or why the listing failed
 */
async function readMachinesForClientGone(): Promise<ClientGoneListing> {
  try {
    return {
      kind: 'listed',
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
 Asks Beam once whether the machine still runs and answers the status and
 sentence for the run.

 @param fullName - full machine name Beam knows the machine by

 @returns the status, whether the machine is gone, and the sentence to print

 @example
 ```ts
 const resolution = await resolveBeamMachineAfterClientGone({ fullName: 'mvm-dev' });
 ```
 */
export async function resolveBeamMachineAfterClientGone({
  fullName,
}: {
  readonly fullName: string;
},): Promise<BeamMachineAfterClientGone> {
  /**
   What reading Beam's listing answered.
   */
  const listing = await readMachinesForClientGone();
  if (listing.kind === 'failed') {
    return {
      code: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
      machineGone: false,
      sentence: connectionBrokeBeamUnansweredSentence({ fullName, }),
    };
  }
  /**
   The machine this run asked about, when Beam still lists it.
   */
  const machine = listing.machines
    .find(function sameName(candidate,) {
      return candidate.fullName === fullName;
    },);
  if ((machine !== undefined) && STILL_RUNS_STATUSES.has(machine.status,)) {
    return {
      code: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
      machineGone: false,
      sentence: connectionBrokeWhileRunningSentence({ fullName, }),
    };
  }
  /**
   Reason Beam gave for the machine's state, or the absent sentinel.
   */
  const reason = (machine === undefined)
    ? NO_GONE_REASON
    : beamMachineGoneReason(machine,);
  if ((typeof reason) === 'symbol') {
    return {
      code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
      machineGone: true,
      reason: { kind: 'unknown', },
      sentence: runCommitMachineGoneSentence({
        fullName,
        provider: 'beam',
      },),
    };
  }
  return {
    code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    machineGone: true,
    reason,
    sentence: runCommitMachineGoneSentence({
      fullName,
      provider: 'beam',
      reason,
    },),
  };
}

/**
 Builds the exec result a command answers when the client ended with the gone
 words, after asking Beam once about the machine.

 @param name - machine name without mvm's prefix

 @returns captured result carrying the status and the sentence on standard error

 @example
 ```ts
 const result = await beamClientGoneResult({ name: 'dev-01' });
 ```
 */
export async function beamClientGoneResult({
  name,
}: {
  readonly name: string;
},): Promise<ExecResult> {
  /**
   What asking Beam about the machine came to.
   */
  const resolution = await resolveBeamMachineAfterClientGone({
    fullName: `${VM_PREFIX}${name}`,
  },);
  return {
    exitCode: resolution.code,
    stderr: `${resolution.sentence}\n`,
    stdout: '',
  };
}

//endregion Reading
