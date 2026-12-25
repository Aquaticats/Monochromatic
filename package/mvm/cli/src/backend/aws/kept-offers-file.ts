/**
 The answers Amazon gave that mvm keeps for a while: which part of the file
 each kind of answer stands in, how old each may be, where the file stands, and
 how one is read whole or treated as empty when damaged.

 The rules of each kept answer are told here beside its limit, and
 `kept-offers.ts` reads through them and drops an answer a refusal contradicts.

 @module
 */

import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  hasErrorCode,
  isRecord,
} from '@monochromatic-dev/type-guard-core/ts';

import {
  keptAnswerPath,
  writeKeptAnswerFile,
} from '../kept-answer-file.ts';
import { awsProfile, } from './config.ts';
import { awsDataDir, } from './kept-on-this-computer.ts';
import {
  isAwsInstanceTypes,
  type AwsInstanceType,
  type AwsSpotPrice,
} from './records.ts';
import {
  isAwsOnDemandPrices,
  type AwsOnDemandPrice,
} from './records-on-demand.ts';

//region Constants

/**
 Hours in a day.
 */
const HOURS_PER_DAY = 24;

/**
 Minutes in an hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Seconds in a minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Milliseconds in a second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Minutes between updates of Amazon's published spot prices, which its Spot
 pricing page gives (https://aws.amazon.com/ec2/spot/pricing/, read 2026-12-25).
 */
const SPOT_PRICE_REFRESH_MINUTES = 5;

/**
 Minutes a region's quota values are kept, short against a person asking for
 more and long enough that one piece of work asks nothing.
 */
const QUOTA_MAX_AGE_MINUTES = 15;

/**
 Longest the instance types are used, in milliseconds: a day, as the Google
 Cloud machine types are kept, since what a type holds changes rarely.
 */
export const KEPT_INSTANCE_TYPES_MAX_AGE_MS: number = HOURS_PER_DAY
  * MINUTES_PER_HOUR
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

/**
 Longest a region's on-demand prices are used, in milliseconds: a day, as the
 other providers' price lists are kept. Amazon's EC2 User Guide says the hourly
 price of On-Demand instances is static, and price list files change at any time
 with SNS notice (https://docs.aws.amazon.com/awsaccountbilling/latest/aboutv2/price-changes.html,
 read 2026-12-25), so a day is short against such a change.
 */
export const KEPT_ON_DEMAND_PRICES_MAX_AGE_MS: number = HOURS_PER_DAY
  * MINUTES_PER_HOUR
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

/**
 Longest a region's spot prices are used, in milliseconds: five minutes.
 Amazon's EC2 Spot pricing page says the current lowest spot prices are updated
 every five minutes (https://aws.amazon.com/ec2/spot/pricing/, read 2026-12-25),
 and the EC2 User Guide says a spot price can change at any time but in general
 does not change frequently
 (https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/using-spot-instances.html,
 read 2026-12-25). One update interval keeps "cheapest first" right to the
 precision Amazon publishes, while a second listing a minute later asks nothing.
 */
export const KEPT_SPOT_PRICES_MAX_AGE_MS: number = SPOT_PRICE_REFRESH_MINUTES
  * MINUTES_PER_HOUR
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

/**
 Longest a region's quota values are used, in milliseconds: a quarter hour.
 AWS Service Quotas says increases are not granted immediately and may take a
 couple of days (https://docs.aws.amazon.com/general/latest/gr/aws_service_limits.html,
 read 2026-12-25), while a self-service increase can apply within a minute; a
 quarter hour is short against a person asking for more and long enough that
 repeated listings in one piece of work ask nothing.
 */
export const KEPT_QUOTAS_MAX_AGE_MS: number = QUOTA_MAX_AGE_MINUTES
  * MINUTES_PER_HOUR
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

/**
 Shape of the kept file, part of its name. Raise it when a kept record gains a
 field or changes a meaning.
 */
const KEPT_OFFERS_SHAPE = 1;

/**
 Folder mode of a kept answer folder: entered by its owner alone.
 */
const OWNER_ONLY_DIRECTORY_MODE = 0o700;

/**
 Words before the profile digest in a kept file's name.
 */
const KEPT_OFFERS_STEM = 'kept-offers-';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Types

/**
 One region's kept quota values, with the moment they were read.
 */
export type KeptQuotas = {
  readonly readAt: string;
  readonly spot: number;
  readonly onDemand: number;
};

/**
 One region's kept spot prices.
 */
export type KeptSpotPrices = {
  readonly readAt: string;
  readonly prices: readonly AwsSpotPrice[];
  /**
   Types asked of the history, including those it named no price for, so a
   kept answer still covers them.
   */
  readonly asked?: readonly string[];
};

/**
 One region's kept on-demand prices.
 */
export type KeptOnDemandPrices = {
  readonly readAt: string;
  readonly prices: readonly AwsOnDemandPrice[];
};

/**
 Everything kept for one profile, as the file holds it.
 */
export type KeptAwsOffers = {
  readonly instanceTypes?: {
    readonly readAt: string;
    readonly types: readonly AwsInstanceType[];
  };
  readonly quotas?: Readonly<Record<string, KeptQuotas>>;
  readonly spotPrices?: Readonly<Record<string, KeptSpotPrices>>;
  readonly onDemandPrices?: Readonly<Record<string, KeptOnDemandPrices>>;
};

//endregion Types

//region Folder and path

/**
 The folder the kept answers stand in: this backend's data folder.

 @returns the folder

 @example
 ```ts
 keptOffersDir(); // '<data dir>/aws'
 ```
 */
export function keptOffersDir(): string {
  return awsDataDir();
}

/**
 The file one profile's answers stand in, named by the profile's digest only
 so no profile name, account number, ARN or sign-in address reaches the name or
 the content.

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @returns the path

 @example
 ```ts
 keptOffersPath({ profile: 'mvm' });
 ```
 */
export function keptOffersPath({
  dir = keptOffersDir(),
  profile = awsProfile(),
}: {
  readonly dir?: string;
  readonly profile?: string;
} = {},): string {
  return keptAnswerPath({
    dir,
    key: profile,
    shape: KEPT_OFFERS_SHAPE,
    stem: KEPT_OFFERS_STEM,
  },);
}

//endregion Folder and path

//region Reading and writing

/**
 Whether a parsed value is one kept quota record.

 @param value - parsed JSON value

 @returns whether it holds both values and a time
 */
function isKeptQuotas(value: unknown,): value is KeptQuotas {
  return isRecord(value,)
    && ((typeof value.readAt) === 'string')
    && ((typeof value.spot) === 'number')
    && (Number.isFinite(value.spot,))
    && ((typeof value.onDemand) === 'number')
    && (Number.isFinite(value.onDemand,));
}

/**
 Whether a parsed value is one spot price record.

 @param value - parsed JSON value

 @returns whether every field is there
 */
function isSpotPrice(value: unknown,): value is AwsSpotPrice {
  return isRecord(value,)
    && ((typeof value.instanceType) === 'string')
    && ((typeof value.zone) === 'string')
    && ((typeof value.usdPerHour) === 'number')
    && (value.usdPerHour > 0)
    && ((typeof value.since) === 'string');
}

/**
 Whether a parsed value is a list of instance type names.

 @param value - parsed JSON value

 @returns whether every entry is text
 */
function isAskedTypes(value: unknown,): value is readonly string[] {
  return Array.isArray(value,)
    && value.every(function isText(type: unknown,): type is string {
      return (typeof type) === 'string';
    },);
}

/**
 Whether a parsed value is one region's kept spot prices.

 @param value - parsed JSON value

 @returns whether the time and entire prices are there
 */
function isKeptSpotPrices(value: unknown,): value is KeptSpotPrices {
  return isRecord(value,)
    && ((typeof value.readAt) === 'string')
    && Array.isArray(value.prices,)
    && value.prices
      .every(isSpotPrice,)
    && ((value.asked === undefined) || isAskedTypes(value.asked,));
}

/**
 Whether a parsed value is one region's kept on-demand prices.

 @param value - parsed JSON value

 @returns whether the time and entire prices are there
 */
function isKeptOnDemandPrices(value: unknown,): value is KeptOnDemandPrices {
  return isRecord(value,)
    && ((typeof value.readAt) === 'string')
    && isAwsOnDemandPrices(value.prices,);
}

/**
 Whether a parsed value is the kept instance types.

 @param value - parsed JSON value

 @returns whether the time and entire types are there
 */
function isKeptInstanceTypes(value: unknown,): value is {
  readonly readAt: string;
  readonly types: readonly AwsInstanceType[];
} {
  return isRecord(value,)
    && ((typeof value.readAt) === 'string')
    && isAwsInstanceTypes(value.types,);
}

/**
 Whether a parsed value is a record of kept quota records.

 @param value - parsed JSON value

 @returns whether every entry is a quota record

 @example
 ```ts
 isKeptQuotasRecord({}); // true
 ```
 */
function isKeptQuotasRecord(value: unknown,): value is Readonly<Record<string, KeptQuotas>> {
  return isRecord(value,)
    && Object.values(value,)
      .every(isKeptQuotas,);
}

/**
 Whether a parsed value is a record of kept spot price records.

 @param value - parsed JSON value

 @returns whether every entry is a spot price record

 @example
 ```ts
 isKeptSpotPricesRecord({}); // true
 ```
 */
function isKeptSpotPricesRecord(value: unknown,): value is Readonly<Record<string, KeptSpotPrices>> {
  return isRecord(value,)
    && Object.values(value,)
      .every(isKeptSpotPrices,);
}

/**
 Whether a parsed value is a record of kept on-demand price records.

 @param value - parsed JSON value

 @returns whether every entry is an on-demand price record

 @example
 ```ts
 isKeptOnDemandPricesRecord({}); // true
 ```
 */
function isKeptOnDemandPricesRecord(
  value: unknown,
): value is Readonly<Record<string, KeptOnDemandPrices>> {
  return isRecord(value,)
    && Object.values(value,)
      .every(isKeptOnDemandPrices,);
}

/**
 Whether every known section a file carries has its whole shape; unknown extra
 fields are allowed so two builds of mvm can share one file.

 @param file - parsed file

 @returns whether every known section is whole
 */
function isKeptOffersSections(file: Readonly<Record<string, unknown>>,): boolean {
  return ((file.instanceTypes === undefined) || isKeptInstanceTypes(file.instanceTypes,))
    && ((file.quotas === undefined) || isKeptQuotasRecord(file.quotas,))
    && ((file.spotPrices === undefined) || isKeptSpotPricesRecord(file.spotPrices,))
    && ((file.onDemandPrices === undefined) || isKeptOnDemandPricesRecord(file.onDemandPrices,));
}

/**
 Reads one profile's kept answers. A file that is absent, damaged or of another
 shape is read as holding nothing, and every answer is asked anew.

 @param path - file of one profile

 @returns the kept answers, or none when the file cannot be read whole

 @example
 ```ts
 const kept = await readKeptOffers(keptOffersPath());
 ```
 */
export async function readKeptOffers(path: string,): Promise<KeptAwsOffers> {
  try {
    /**
     Parsed content of the file.
     */
    const file: unknown = JSON.parse(await readFile(
      path,
      'utf8',
    ),);
    if (!isRecord(file,))
      return {};
    if (!isKeptOffersSections(file,))
      return {};
    return {
      ...(isKeptInstanceTypes(file.instanceTypes,)
        ? { instanceTypes: { readAt: file.instanceTypes.readAt, types: file.instanceTypes.types, }, }
        : {}),
      ...(isKeptQuotasRecord(file.quotas,) ? { quotas: file.quotas, } : {}),
      ...(isKeptSpotPricesRecord(file.spotPrices,) ? { spotPrices: file.spotPrices, } : {}),
      ...(isKeptOnDemandPricesRecord(file.onDemandPrices,)
        ? { onDemandPrices: file.onDemandPrices, }
        : {}),
    };
  }
  catch (error: unknown) {
    if (!hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      l.debug(`the kept AWS offers could not be read and are asked anew: ${caughtValueText(error,)}`,);
    return {};
  }
}

/**
 Writes one profile's kept answers whole, readable by its owner alone.

 @param path - file of one profile

 @param offers - answers to keep

 @throws the write's failure

 @example
 ```ts
 await writeKeptOffers({ offers, path: keptOffersPath() });
 ```
 */
export async function writeKeptOffers({
  path,
  offers,
}: {
  readonly path: string;
  readonly offers: Readonly<KeptAwsOffers>;
},): Promise<void> {
  await mkdir(
    dirname(path,),
    {
      mode: OWNER_ONLY_DIRECTORY_MODE,
      recursive: true,
    },
  );
  await writeKeptAnswerFile({
    content: JSON.stringify(offers,),
    destPath: path,
  },);
}

//endregion Reading and writing
