/**
 Asking Beam once whether a machine still runs after its client ended with the
 process manager words, and answering the status and sentence a run ends with.

 The listing is the one Beam's `beam vm list` answers. A machine the listing no
 longer names, or names in a state other than running or starting, is gone for
 the command; a machine the listing still names as running or starting is still
 there, so only the connection was lost.

 @module
 */

import type { ExecResult, } from '../../exec.ts';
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
import {
  type BeamMachine,
} from './records.ts';
import { maskBeamText, } from './runner.ts';
import { VM_PREFIX, } from '../../config.ts';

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

//endregion Constants

//region Answers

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
   Sentence to print on standard error.
   */
  readonly sentence: string;
};

/**
 Turns Beam's reason on a machine record into the gone sentence's reason.

 @param machine - machine record Beam listed

 @returns the reason, or undefined when Beam gave none

 @example
 ```ts
 const reason = beamMachineGoneReason({ fullName: 'mvm-dev', memoryGiB: 8, reason: 'preempted', status: 'stopped', vcpus: 4 });
 ```
 */
function beamMachineGoneReason(machine: BeamMachine,): RunCommitMachineGoneReason | undefined {
  /**
   Reason text Beam gave, trimmed.
   */
  const reason = machine.reason?.trim() ?? '';
  if (reason === '')
    return undefined;
  return {
    kind: 'because',
    words: `Beam reported ${maskBeamText(reason,)}`,
  };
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
   Machines Beam listed, or the reason the listing could not be read.
   */
  let machines: readonly BeamMachine[];
  try {
    machines = await listBeamMachines();
  }
  catch {
    return {
      code: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
      machineGone: false,
      sentence: connectionBrokeBeamUnansweredSentence({ fullName, }),
    };
  }
  /**
   The machine this run asked about, when Beam still lists it.
   */
  const machine = machines.find(function sameName(candidate,) {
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
   Reason Beam gave for the machine's state, when it gave one.
   */
  const reason = (machine === undefined)
    ? undefined
    : beamMachineGoneReason(machine,);
  return {
    code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    machineGone: true,
    sentence: runCommitMachineGoneSentence({
      fullName,
      provider: 'beam',
      ...((reason === undefined) ? {} : { reason, }),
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

//endregion Answers
