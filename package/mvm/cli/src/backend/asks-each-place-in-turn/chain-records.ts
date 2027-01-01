/**
 Record writes, Google Cloud placement pinning and failed-attempt cleanup of the
 virtual provider.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type {
  ChainPlaceName,
  ProviderName,
  ProviderRecord,
} from '../provider-records.ts';
import type { RentalKind, } from '../rental-kind.ts';
import {
  providerRecordOf,
  readyProviderRecordOf,
  type RecordOwnerIdentity,
} from '../provider-record-construction.ts';
import {
  listProvider,
  listsName,
  provesAbsence,
} from './chain-listings.ts';
import {
  providerLabel,
  type AttemptCleanup,
  type VirtualContext,
} from './chain-types.ts';

//region Constants

/**
 Minutes in one hour, for the local offset.
 */
const MINUTES_PER_HOUR = 60;

/**
 Digits in the year field of an ISO 8601 timestamp.
 */
const YEAR_FIELD_DIGITS = 4;

//endregion Constants

//region Time

/**
 Formats a timestamp as ISO 8601 with the local offset.

 @param date - moment to format

 @returns timestamp text with offset

 @example
 ```ts
 isoWithOffset(new Date('2026-12-19T18:00:00Z'));
 ```
 */
export function isoWithOffset(date: Date,): string {
  /**
   Local time offset from UTC, in minutes.
   */
  const offsetMinutes = -date.getTimezoneOffset();
  /**
   Sign of the offset.
   */
  const sign = offsetMinutes >= 0 ? '+' : '-';
  /**
   Absolute offset hours.
   */
  const hours = Math.floor(Math.abs(offsetMinutes) / MINUTES_PER_HOUR,);
  /**
   Absolute offset minutes.
   */
  const minutes = Math.abs(offsetMinutes) % MINUTES_PER_HOUR;
  /**
   Padded date part.
   */
  const datePart = `${String(date.getFullYear(),)
    .padStart(
      YEAR_FIELD_DIGITS,
      '0'
    )}-${
    String(date.getMonth() + 1,)
      .padStart(
        2,
        '0'
      )
  }-${String(date.getDate(),)
    .padStart(
      2,
      '0'
    )}`;
  /**
   Padded time part.
   */
  const timePart = `${String(date.getHours(),)
    .padStart(
      2,
      '0'
    )}:${
    String(date.getMinutes(),)
      .padStart(
        2,
        '0'
      )
  }:${String(date.getSeconds(),)
    .padStart(
      2,
      '0'
    )}`;
  return `${datePart}T${timePart}${sign}${String(hours,)
    .padStart(
      2,
      '0'
    )}:${
    String(minutes,)
      .padStart(
        2,
        '0'
      )
  }`;
}

//endregion Time

//region Record writes

/**
 Builds a fresh record for one attempt.

 @param ctx - virtual context

 @param name - machine name without mvm's prefix

 @param provider - provider the attempt chooses

 @param host - SSH alias of the host computer the attempt makes the machine on, when a host backend

 @param state - record state to write

 @param zone - Compute Engine zone, when known

 @param project - Compute Engine project, when known

 @param providerName - provider's own name for the machine

 @param note - sentence written for the owner

 @param commandUser - account a `run-commit` command ran as, when one did

 @returns the record

 @example
 ```ts
 await newRecord({ ctx, name: 'dev-01', provider: 'beam', state: 'creating' });
 ```
 */
export async function newRecord({
  commandUser,
  ctx,
  host,
  identity: givenIdentity,
  name,
  note,
  owner,
  project,
  provider,
  providerName,
  rental,
  state,
  zone,
}: {
  readonly commandUser?: string;
  readonly ctx: VirtualContext;
  readonly name: string;
  readonly provider: ChainPlaceName;
  readonly host?: string;
  readonly state: ProviderRecord['state'];
  readonly zone?: string;
  readonly project?: string;
  readonly providerName?: string;
  readonly rental?: RentalKind;
  readonly note?: string;
  readonly owner?: ProviderRecord['owner'];
  readonly identity?: RecordOwnerIdentity;
},): Promise<ProviderRecord> {
  /**
   The process this record names as owner, this one unless a caller named another.
   */
  const identity = givenIdentity ?? await ctx.records
    .identity();
  return providerRecordOf({
    attempt: ctx.newAttemptId(),
    ...(commandUser === undefined ? {} : { commandUser, }),
    createdAt: isoWithOffset(ctx.now(),),
    ...(host === undefined ? {} : { host, }),
    identity,
    name,
    ...(note === undefined ? {} : { note, }),
    ...(owner === undefined ? {} : { owner, }),
    ...(project === undefined ? {} : { project, }),
    provider,
    ...(providerName === undefined ? {} : { providerName, }),
    ...(rental === undefined ? {} : { rental, }),
    state,
    ...(zone === undefined ? {} : { zone, }),
  },);
}

/**
 Writes a ready record from a creating one, keeping its attempt and creation
 time.

 @param ctx - virtual context

 @param creating - record written before the provider call

 @param zone - Compute Engine zone learned from the create answer

 @param project - Compute Engine project learned from the create answer

 @param providerName - provider's name learned from the create answer

 @param note - sentence written for the owner

 @returns the ready record

 @example
 ```ts
 await markReady({ ctx, creating, providerName: 'mvm-dev' });
 ```
 */
export async function markReady({
  ctx,
  creating,
  note,
  project,
  providerName,
  rental,
  zone,
}: {
  readonly ctx: VirtualContext;
  readonly creating: ProviderRecord;
  readonly zone?: string;
  readonly project?: string;
  readonly providerName?: string;
  readonly rental?: RentalKind;
  readonly note?: string;
},): Promise<ProviderRecord> {
  /**
   The ready record.
   */
  const ready = readyProviderRecordOf({
    creating,
    ...(note === undefined ? {} : { note, }),
    ...(project === undefined ? {} : { project, }),
    ...(providerName === undefined ? {} : { providerName, }),
    ...(rental === undefined ? {} : { rental, }),
    ...(zone === undefined ? {} : { zone, }),
  },);
  await ctx.records
    .writeReplacing(ready,);
  return ready;
}

//endregion Record writes

//region Provider environment

/**
 Runs one operation with a Google Cloud record's project and zone pinned, so a
 follow-up reaches the machine the record names even when the environment moved.

 @param record - record of the machine

 @param operation - operation to run

 @returns the operation's answer

 @example
 ```ts
 await withGcloudPlacement({ operation: async () => backend.exec(args), record });
 ```
 */
export async function withGcloudPlacement<Answer>({
  operation,
  record,
}: {
  readonly operation: () => Promise<Answer>;
  readonly record: ProviderRecord;
},): Promise<Answer> {
  if (record.provider !== 'gcloud')
    return await operation();
  /**
   Names the variables this call changes.
   */
  const names = [
    'MVM_GCLOUD_PROJECT',
    'MVM_GCLOUD_ZONES',
  ] as const;
  /**
   Values held before this call.
   */
  const prior = new Map<string, string>();
  /**
   Names that were present before this call.
   */
  const present = new Set<string>();
  for (const name of names) {
    /**
     Prior value of this variable.
     */
    const value = process.env[name];
    if ((typeof value) === 'string') {
      present.add(name,);
      prior.set(
        name,
        value,
      );
    }
  }
  /**
   Guard restoring the variables at scope exit.
   */
  using _restore = {
    [Symbol.dispose](): void {
      for (const name of names) {
        if (!present.has(name,)) {
          Reflect.deleteProperty(
            process.env,
            name,
          );
        }
        else {
          process.env[name] = prior.get(name,) ?? '';
        }
      }
    },
  };
  if ((record.project ?? '') !== '')
    process.env
      .MVM_GCLOUD_PROJECT = record.project;
  if ((record.zone ?? '') !== '')
    process.env
      .MVM_GCLOUD_ZONES = record.zone;
  return await operation();
}

//endregion Provider environment

//region Discarding a failed attempt

/**
 Cleans up what one failed provider create may have left and answers whether the
 record may be removed.

 @param provider - provider that refused

 @param name - machine name without mvm's prefix

 @param ctx - virtual context

 @param nameTaken - whether the refusal said another caller holds the name

 @param placedBy - arguments the attempt was made with, whose location is the zone or region it asked for, when it
 named one

 @returns whether the machine is confirmed gone and whether the record went

 @example
 ```ts
 const outcome = await discardFailedAttempt({ ctx, name: 'dev-01', nameTaken: false, provider: 'beam' });
 ```
 */
export async function discardFailedAttempt({
  ctx,
  name,
  nameTaken,
  placedBy,
  provider,
}: {
  readonly ctx: VirtualContext;
  readonly name: string;
  readonly nameTaken: boolean;
  readonly placedBy?: { readonly location?: string; };
  readonly provider: ProviderName;
},): Promise<AttemptCleanup> {
  if (nameTaken) {
    await ctx.records
      .remove(name,);
    return {
      failure: '',
      gone: true,
      removed: false,
    };
  }
  /**
   Backend of the provider that failed.
   */
  const backend = ctx.providers[provider];
  /**
   The listing after the failure.
   */
  const listing = await listProvider({
    backend,
    provider,
  },);
  /**
   Whether the failed create left a machine of this name that a row shows.
   */
  const left = listsName({
    listing,
    name,
  },);
  if ((!left) && (!provesAbsence({
    listing,
    ...(placedBy?.location === undefined ? {} : { place: placedBy.location, }),
  },))) {
    return {
      failure: `could not read ${providerLabel(provider,)} listing to confirm the failed create left nothing: ${listing.failure}`,
      gone: false,
      removed: false,
    };
  }
  if (!left) {
    await ctx.records
      .remove(name,);
    return {
      failure: '',
      gone: true,
      removed: false,
    };
  }
  try {
    await backend.destroy({ word: name, },);
  }
  catch (error: unknown) {
    return {
      failure: `removing the machine ${providerLabel(provider,)} may have left failed: ${caughtValueText(error,)}`,
      gone: false,
      removed: false,
    };
  }
  /**
   The listing after the cleanup destroy.
   */
  const after = await listProvider({
    backend,
    provider,
  },);
  if (listsName({
    listing: after,
    name,
  },)) {
    return {
      failure: `${providerLabel(provider,)} still lists ${VM_PREFIX}${name} after its destroy`,
      gone: false,
      removed: false,
    };
  }
  if (!provesAbsence({
    listing: after,
    ...(placedBy?.location === undefined ? {} : { place: placedBy.location, }),
  },)) {
    return {
      failure: `could not confirm ${providerLabel(provider,)} let the machine go: ${after.failure}`,
      gone: false,
      removed: false,
    };
  }
  await ctx.records
    .remove(name,);
  return {
    failure: '',
    gone: true,
    removed: true,
  };
}

/**
 The sentence naming a machine a failed attempt may have left behind.

 @param provider - provider that may still hold it

 @param name - machine name without mvm's prefix

 @param failure - why cleanup could not confirm it gone

 @returns the sentence a person acts on

 @example
 ```ts
 attemptMayStandSentence({ failure: 'listing failed', name: 'dev-01', provider: 'beam' });
 ```
 */
export function attemptMayStandSentence({
  failure,
  name,
  provider,
}: {
  readonly failure: string;
  readonly name: string;
  readonly provider: ProviderName;
},): string {
  return `The record was left in place because ${providerLabel(provider,)} may still hold ${VM_PREFIX}${name}: ${failure}. Run \`mvm --backend auto destroy ${name}\` to sweep every provider, or \`mvm --backend ${provider} destroy ${name}\` for that provider alone.`;
}

//endregion Discarding a failed attempt
