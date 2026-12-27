/**
 What one `sizes` asks Amazon of the account and its instance types: the enabled
 regions, what the account may use in each, and which instance types there are.
 The spot and on-demand prices are read in `reads-kept-prices.ts`.

 The enabled regions are asked at every listing, since that also says whether a
 sign-in still stands. The instance types and the quotas are kept in one file per
 profile under this backend's data folder, each as long as it stays true enough:
 see `kept-offers-file.ts` for the limit of each kind and the source beside it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  isKeptAnswerFromBefore,
  isKeptAnswerFresh,
} from '../kept-answer-file.ts';
import { AWS_ACCOUNT_REGION, } from './config.ts';
import {
  AwsCallError,
  AwsSignInError,
} from './failure.ts';
import {
  KEPT_INSTANCE_TYPES_MAX_AGE_MS,
  KEPT_QUOTAS_MAX_AGE_MS,
  keptOffersPath,
  readKeptOffers,
} from './kept-offers-file.ts';
import {
  rememberAwsInstanceTypes,
  rememberAwsLimits,
} from './kept-offers.ts';
import {
  defaultQuotaValueOf,
  instanceTypesOf,
  quotaValuesOf,
  regionNamesOf,
  type AwsInstanceType,
} from './records.ts';
import { readAws, } from './read-aws.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Code of the quota "Running On-Demand Standard (A, C, D, H, I, M, R, T, Z)
 instances", as the link of its row in
 https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ec2-on-demand-instances.html
 gives it, read on 2026-12-25.
 */
export const ON_DEMAND_STANDARD_QUOTA_CODE = 'L-1216C47A';

/**
 Code of the quota "All Standard (A, C, D, H, I, M, R, T, Z) Spot Instance
 Requests", as the link of its row in
 https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/using-spot-limits.html
 gives it, read on 2026-12-25.
 */
export const SPOT_STANDARD_QUOTA_CODE = 'L-34B43A08';

//endregion Constants

//region Helpers

//endregion Helpers

/**
 The regions enabled for the account.

 @returns their names, sorted

 @example
 ```ts
 const regions = await readRegions();
 ```
 */
export async function readRegions(): Promise<readonly string[]> {
  return regionNamesOf(await readAws({
    args: [
      'ec2',
      'describe-regions',
    ],
    region: AWS_ACCOUNT_REGION,
  },),);
}

/**
 How many vCPUs of the Standard types Amazon lets the account run in one region,
 rented either way.
 */
export type AwsLimits = {
  readonly spot: number;
  readonly onDemand: number;
};

/**
 One limit by its quota code: the applied value, or Amazon's default where the
 account's list does not carry it. Only this quota is asked for: the whole list
 of `ec2` is over a thousand quotas, a page of a hundred at a time.

 @param code - quota code

 @param region - region asked

 @returns vCPUs
 */
async function limitOf({
  code,
  region,
}: {
  readonly code: string;
  readonly region: string;
},): Promise<number> {
  /**
   The applied value the account's list carries, when it does.
   */
  const applied = quotaValuesOf(await readAws({
    args: [
      'service-quotas',
      'list-service-quotas',
      '--service-code',
      'ec2',
      '--quota-code',
      code,
    ],
    region,
  },),);
  return applied.get(code,) ?? defaultQuotaValueOf(await readAws({
    args: [
      'service-quotas',
      'get-aws-default-service-quota',
      '--service-code',
      'ec2',
      '--quota-code',
      code,
    ],
    region,
  },),);
}

/**
 Reads one region's limits, from the kept answer while it is young enough and
 from Amazon otherwise. A quota the account's list does not carry has its
 applied value unavailable, so Amazon's default for it is asked.

 @param region - region asked

 @param now - moment of the read

 @returns the two limits

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when Amazon refuses and no copy is kept

 @example
 ```ts
 const limits = await readLimits({ region: 'us-east-1' });
 ```
 */
export async function readLimits({
  region,
  now = new Date(),
}: {
  readonly region: string;
  readonly now?: Date;
},): Promise<AwsLimits> {
  /**
   This profile's kept answers.
   */
  const kept = await readKeptOffers(keptOffersPath(),);
  /**
   The kept limits of this region, when one is kept.
   */
  const held = kept.quotas?.[region];
  if ((held !== undefined)
    && isKeptAnswerFresh({
      maxAgeMs: KEPT_QUOTAS_MAX_AGE_MS,
      now,
      readAt: held.readAt,
    },)) {
    return {
      onDemand: held.onDemand,
      spot: held.spot,
    };
  }
  try {
    /**
     The two limits.
     */
    const [
      spot,
      onDemand,
    ] = await Promise.all([
      limitOf({
        code: SPOT_STANDARD_QUOTA_CODE,
        region,
      },),
      limitOf({
        code: ON_DEMAND_STANDARD_QUOTA_CODE,
        region,
      },),
    ],);
    /**
     The limits Amazon answered.
     */
    const limits = {
      onDemand,
      spot,
    };
    await rememberAwsLimits({
      limits,
      now,
      region,
    },);
    return limits;
  }
  catch (error: unknown) {
    if (error instanceof AwsSignInError)
      throw error;
    if ((held !== undefined)
      && isKeptAnswerFromBefore({
        now,
        readAt: held.readAt,
      },)) {
      l.debug(`the kept AWS limits of ${region} stand in for a read that failed: ${caughtValueText(error,)}`,);
      return {
        onDemand: held.onDemand,
        spot: held.spot,
      };
    }
    throw error;
  }
}

/**
 Every instance type of every region, asked of one region that is near, and kept
 for a day: what a type holds does not change from region to region, and which
 region offers it shows in that region's prices. A copy a day old stays in use
 when it cannot be read anew.

 @param now - moment of the read

 @returns the types

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when the types cannot be read and no copy is kept

 @example
 ```ts
 const types = await readInstanceTypes(new Date());
 ```
 */
export async function readInstanceTypes(now: Date,): Promise<readonly AwsInstanceType[]> {
  /**
   This profile's kept answers.
   */
  const kept = await readKeptOffers(keptOffersPath(),);
  /**
   The kept copy, when one is kept.
   */
  const held = kept.instanceTypes;
  if ((held !== undefined)
    && isKeptAnswerFresh({
      maxAgeMs: KEPT_INSTANCE_TYPES_MAX_AGE_MS,
      now,
      readAt: held.readAt,
    },))
    return held.types;
  try {
    /**
     The types Amazon answered.
     */
    const types = instanceTypesOf(await readAws({
      args: [
        'ec2',
        'describe-instance-types',
        '--include-unsupported-in-region',
      ],
      region: AWS_ACCOUNT_REGION,
    },),);
    await rememberAwsInstanceTypes({
      now,
      types,
    },);
    return types;
  }
  catch (error: unknown) {
    if (error instanceof AwsSignInError)
      throw error;
    if ((held !== undefined)
      && isKeptAnswerFromBefore({
        now,
        readAt: held.readAt,
      },))
      return held.types;
    throw error;
  }
}

export {
  readOnDemandPrices,
  readSpotPrices,
  type AwsSpotPriceRead,
} from './reads-kept-prices.ts';
