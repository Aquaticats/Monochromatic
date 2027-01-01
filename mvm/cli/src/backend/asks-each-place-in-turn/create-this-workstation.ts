/**
 This workstation's part of a create through the chain: the local step of the
 needed kind, before every other place or after them all, and what is said about
 a machine made here.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { MachineKind, } from '../machine-kind.ts';
import { localDateString, } from '../price-lists/price-list-types.ts';
import type { CreatedMachine, } from '../types.ts';
import type { VirtualContext, } from './chain-types.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';
import {
  runLocalContainerStep,
  type LocalContainerStepOutcome,
} from './create-container-local-step.ts';
import {
  runLocalStep,
  type LocalStepOutcome,
} from './create-local-step.ts';
import { localPriceLine, } from './create-offer-lines.ts';
import type { ImageExclusions, } from './image-exclusions.ts';

//region Steps

/**
 What this workstation can be asked to do for one create.
 */
export type StepsOnThisWorkstation = {
  /**
   Tries here first, passing a machine over that is too full.
   */
  readonly beforeEveryOtherPlace: () => Promise<LocalContainerStepOutcome | LocalStepOutcome>;
  /**
   Tries here however full the machine is, once no other place took the job.
   */
  readonly afterEveryOtherPlace: () => Promise<LocalContainerStepOutcome | LocalStepOutcome>;
  /**
   Adds the lines that go with a machine made here.
   */
  readonly madeHere: (made: CreatedMachine,) => CreatedMachine;
};

/**
 Builds this workstation's steps for one create.

 @param args - create request with its validated needs

 @param ctx - virtual context

 @param exclusions - places that cannot make the request's image

 @param kind - kind of machine the job runs on

 @param localOnly - why the request is local only, or empty text

 @param name - machine name without mvm's prefix

 @param notAboutRoom - refusals of other places that are not about room, which the person is told of

 @param refusals - sentences naming each provider's refusal, appended to

 @param rl - logger

 @returns the steps

 @example
 ```ts
 const workstation = stepsOnThisWorkstation({ args, ctx, exclusions, kind, localOnly: '', name, notAboutRoom, refusals, rl });
 ```
 */
export function stepsOnThisWorkstation({
  args,
  ctx,
  exclusions,
  kind,
  localOnly,
  name,
  notAboutRoom,
  refusals,
  rl,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
  readonly exclusions: ImageExclusions;
  readonly kind: MachineKind;
  readonly localOnly: string;
  readonly name: string;
  readonly notAboutRoom: readonly string[];
  readonly refusals: string[];
  readonly rl: { readonly info: (message: string,) => void; };
},): StepsOnThisWorkstation {
  /**
   Runs the local step of the needed kind.

   @param whateverTheLoad - whether no other place took the job

   @returns what the step answered
   */
  async function tryHere(whateverTheLoad: boolean,): Promise<LocalContainerStepOutcome | LocalStepOutcome> {
    /**
     What both kinds of step are given.
     */
    const step = {
      args,
      ctx,
      exclusions,
      name,
      refusals,
      rl,
      whateverTheLoad,
    };
    return (kind === 'container')
      ? await runLocalContainerStep(step,)
      : await runLocalStep({
        ...step,
        localOnly,
      },);
  }
  return {
    afterEveryOtherPlace: async function afterEveryOtherPlace(): Promise<LocalContainerStepOutcome | LocalStepOutcome> {
      try {
        return await tryHere(true,);
      }
      catch (error: unknown) {
        throw new Error(
          `creating ${name} failed: every other place refused: ${refusals.join('; ',)}; then this workstation: ${caughtValueText(error,)}`,
          { cause: error, },
        );
      }
    },
    beforeEveryOtherPlace: async function beforeEveryOtherPlace(): Promise<LocalContainerStepOutcome | LocalStepOutcome> {
      return await tryHere(false,);
    },
    madeHere: function madeHere(made: CreatedMachine,): CreatedMachine {
      /**
       The line naming this workstation's zero hourly charge.
       */
      const line = localPriceLine({
        kind,
        pricedOn: localDateString(ctx.now(),),
      },);
      rl.info(line,);
      /**
       The line telling the person what to look at, when a cloud refused for a
       reason that is not room.
       */
      const told = (notAboutRoom.length === 0)
        ? []
        : [`mvm: a cloud refused for a reason that is not room: ${notAboutRoom.join('; ',)}`,];
      for (const sentence of told)
        rl.info(sentence,);
      return {
        ...made,
        notes: [
          ...(made.notes
            ?? []),
          line,
          ...told,
        ],
      };
    },
  };
}

//endregion Steps
