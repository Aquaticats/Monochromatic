/**
 The guest commands one Beam dev-tools template bake runs over its temporary
 machine: the repository's recipe, then the script that clears what belongs to
 one machine.

 @module
 */

import type { DevToolsRecipe, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import { machineTracesRemovalScript, } from '@monochromatic-dev/mvm-machine-traces/ts/machine-traces-removal.ts';
import { execResultOf, } from './beam-exec-answer.ts';
import { beamFailureText, } from './failure.ts';
import type { BeamLog, } from './machine-presence.ts';
import { runBeam, } from './runner.ts';

//region Failure

/**
 Throws when one abort signal has fired, naming the step the bake stopped at.

 @param signal - signal to inspect, or absent

 @param step - step the bake was at

 @throws Error when the signal has fired

 @example
 ```ts
 throwIfBeamBakeAborted({ signal, step: 'running the recipe' });
 ```
 */
export function throwIfBeamBakeAborted({
  signal,
  step,
}: {
  readonly signal?: AbortSignal;
  readonly step: string;
},): void {
  if (signal?.aborted === true) {
    throw new Error(`the Beam dev-tools template bake was interrupted while ${step}`,);
  }
}

//endregion Failure

//region Guest steps

/**
 Runs one shell script as root inside the temporary bake machine through
 `beam vm exec` and refuses a nonzero guest status.

 @param fullName - full name of the bake machine

 @param rl - logger the step reports through

 @param script - shell script the guest runs

 @param signal - abort signal that stops the command

 @param step - step named in errors

 @throws Error when the guest command fails, the exec answer is unreadable, or
 the bake is interrupted
 */
async function runBakeGuestScript({
  fullName,
  rl,
  script,
  signal,
  step,
}: {
  readonly fullName: string;
  readonly rl: BeamLog;
  readonly script: string;
  readonly signal?: AbortSignal;
  readonly step: string;
},): Promise<void> {
  throwIfBeamBakeAborted({
    ...((signal === undefined) ? {} : { signal }),
    step,
  },);
  /**
   What `beam vm exec` answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'exec',
      '--cwd',
      '/root',
      fullName,
      '--',
      'sh',
      '-c',
      script,
    ],
    deadlineMs: 3_600_000,
    ...((signal === undefined) ? {} : { signal }),
  },);
  throwIfBeamBakeAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: `${step} after the guest command ended`,
  },);
  try {
    /**
     Guest command result parsed from the JSON answer.
     */
    const result = execResultOf({
      answer,
      command: step,
    },);
    if (result.exitCode !== 0) {
      throw new Error(`${step} failed on ${fullName} with exit status ${String(result.exitCode,)}`,);
    }
  }
  catch (error: unknown) {
    if (Error.isError(error,)
      && (error.message
        .startsWith(`${step} failed`,)
        || error.message
          .includes('larger than Beam passes on',)))
      throw error;
    throw new Error(
      `${step} failed on ${fullName}: ${beamFailureText(answer,)}`,
      { cause: error, },
    );
  }
  rl.info(`${step} finished on ${fullName}`,);
}

/**
 Runs the repository's dev-tools recipe over the temporary bake machine.

 @param fullName - full name of the bake machine

 @param recipe - recipe script to run

 @param rl - logger the step reports through

 @param signal - abort signal that stops the command

 @example
 ```ts
 await runRecipeOnBeamBakeMachine({ fullName: 'mvm-bake-x', recipe, rl });
 ```
 */
export async function runRecipeOnBeamBakeMachine({
  fullName,
  recipe,
  rl,
  signal,
}: {
  readonly fullName: string;
  readonly rl: BeamLog;
  readonly recipe: DevToolsRecipe;
  readonly signal?: AbortSignal;
},): Promise<void> {
  rl.info(`running the dev-tools recipe over ${fullName}`,);
  await runBakeGuestScript({
    fullName,
    rl,
    script: recipe.script,
    ...((signal === undefined) ? {} : { signal }),
    step: 'running the dev-tools recipe',
  },);
}

/**
 Clears one bake machine's own traces before its root is saved as a template:
 machine identity, SSH host keys, cloud-init state and logs, shell history,
 authorized keys and pending writes to disk.

 @param fullName - full name of the bake machine

 @param rl - logger the step reports through

 @param signal - abort signal that stops the command

 @example
 ```ts
 await clearBeamBakeMachine({ fullName: 'mvm-bake-x', rl });
 ```
 */
export async function clearBeamBakeMachine({
  fullName,
  rl,
  signal,
}: {
  readonly fullName: string;
  readonly rl: BeamLog;
  readonly signal?: AbortSignal;
},): Promise<void> {
  rl.info(`clearing machine-specific traces on ${fullName}`,);
  await runBakeGuestScript({
    fullName,
    rl,
    script: machineTracesRemovalScript(),
    ...((signal === undefined) ? {} : { signal }),
    step: 'clearing machine-specific traces',
  },);
}

//endregion Guest steps
