/**
 One fleet request of a create turn: an Amazon refusal becomes an answer, a
 sign-in failure ends the create, and any other failure is looked for as a
 machine that may still stand.

 @module
 */

import {
  AwsCallError,
  AwsSignInError,
  AwsUncertainError,
} from './failure.ts';
import { createFleetOfOne, } from './fleet-request.ts';
import type { AwsFleetOutcome, } from './machine-answers.ts';
import {
  amazonCodeOf,
  AwsCreateFailureError,
} from './refusal-kinds.ts';
import {
  endStrays,
  mayStand,
} from './create-ending-what-was-made.ts';
import type { AwsMarket, } from './sizes-candidates.ts';

/**
 The part of a create's progress one fleet request may change.
 */
type TurnProgress = {
  mayStand: boolean;
};

/**
 Asks Amazon for one fleet of one turn, turning a refusal into its answer and
 looking for a lost machine when nothing says whether Amazon made it.

 @param endsAt - when the machine ends

 @param instanceTypes - instance types of this turn, in price order

 @param market - `spot` or `on-demand`

 @param name - machine name

 @param progress - what the create carries; its `mayStand` is set here

 @param region - region asked

 @param requestWord - word of this create

 @param templateId - launch template of the region

 @returns what the request answered

 @example
 ```ts
 const answer = await askAmazonForFleetTurn({ endsAt: '2026-12-26T00:00:00Z', instanceTypes: ['m7i.large'], market: 'spot', name: 'dev', progress: { mayStand: false }, region: 'us-east-1', requestWord: 'abc', templateId: 'lt-1' });
 ```
 */
export async function askAmazonForFleetTurn({
  endsAt,
  instanceTypes,
  market,
  name,
  progress,
  region,
  requestWord,
  templateId,
}: {
  readonly endsAt: string;
  readonly instanceTypes: readonly string[];
  readonly market: AwsMarket;
  readonly name: string;
  readonly progress: TurnProgress;
  readonly region: string;
  readonly requestWord: string;
  readonly templateId: string;
},): Promise<AwsFleetOutcome> {
  try {
    return await createFleetOfOne({
      instanceTypes,
      market,
      region,
      templateId,
    },);
  }
  catch (error: unknown) {
    if ((error instanceof AwsCallError) && (!(error instanceof AwsUncertainError))) {
      /**
       Amazon's code, when it refused.
       */
      const code = amazonCodeOf(error.message,);
      if (code !== '') {
        return {
          instanceId: '',
          instanceType: '',
          refusals: [{
            code,
            message: error.message,
          },],
        };
      }
    }
    if (error instanceof AwsSignInError) {
      progress.mayStand = false;
      throw error;
    }
    // Nothing says whether Amazon made the machine, so it is looked for.
    progress.mayStand = !(await endStrays({
      name,
      region,
      requestWord,
    },));
    if (progress.mayStand) {
      throw new AwsCreateFailureError({
        cause: error,
        kind: 'outage',
        message: mayStand({
          endsAt,
          name,
          why: error,
        },),
      },);
    }
    throw error;
  }
}
