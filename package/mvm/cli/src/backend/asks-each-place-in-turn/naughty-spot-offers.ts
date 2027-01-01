/**
 Reading the spot-machine log once for one call and moving the spot offers of
 providers whose newest spot machine was taken away behind the other spot offers.

 Only spot machine offers move; an on-demand offer, a container offer and a host
 keep their place. A provider with no other spot offer behind it stays where it
 was, so when every spot provider is naughty the order is unchanged.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { DATA_DIR, } from '../../config.ts';
import {
  SPOT_MACHINE_LOG_DIR_ENV,
  SPOT_MACHINE_LOG_FILE_NAME,
  SPOT_MACHINE_LOG_OLDER_FILE_NAME,
  SPOT_PROVIDER_NAUGHTY_WINDOW_MS,
  type SpotMachineEndLine,
  type SpotProviderVerdict,
} from '../run-report/spot-machine-log.ts';
import {
  providerLabel,
} from './chain-types.ts';
import type { CloudOffer, } from './cloud-offer.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Reading the log once

/**
 Whether a value is a whole ISO moment.

 @param value - value under test

 @returns whether it is parseable moment text
 */
function isMoment(value: unknown,): value is string {
  return ((typeof value) === 'string') && Number.isFinite(Date.parse(value,),);
}

/**
 Whether a parsed JSON value is one written spot-machine end line.

 @param value - parsed JSON value

 @returns whether it is a known line
 */
function isSpotMachineEndLine(value: unknown,): value is SpotMachineEndLine {
  if (!isRecord(value,))
    return false;
  if ((!('provider' in value))
    || (!('readyAt' in value))
    || (!('endedAt' in value))
    || (!('end' in value)))
    return false;
  if (((typeof value.provider) !== 'string') || (value.provider === ''))
    return false;
  if ((!isMoment(value.readyAt,)) || (!isMoment(value.endedAt,)))
    return false;
  if (value.end === 'kept')
    return true;
  if (value.end === 'taken-away')
    return ((typeof value.reason) === 'string') && (value.reason !== '');
  return false;
}

/**
 Reads one log file, answering empty text when it cannot be read.

 @param path - log file path

 @returns its text, or empty text
 */
async function readLogText(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    tagged({
      l,
      tag: readLogText.name,
    },)
      .debug(`could not read the spot-machine log ${path}: ${caughtValueText(error,)}`,);
    return '';
  }
}

/**
 Reads every valid end line of one log file, skipping torn and unknown lines.

 @param path - log file path

 @returns valid end lines in file order
 */
async function readEndsFrom(path: string,): Promise<readonly SpotMachineEndLine[]> {
  /**
   Whole log file text.
   */
  const text = await readLogText(path,);
  /**
   Valid lines read so far.
   */
  const ends: SpotMachineEndLine[] = [];
  for (const line of text.split('\n',)) {
    if (line === '')
      continue;
    try {
      /**
       Parsed JSON value of this line.
       */
      const value: unknown = JSON.parse(line,);
      if (isSpotMachineEndLine(value,))
        ends.push(value,);
      else {
        tagged({
          l,
          tag: readEndsFrom.name,
        },)
          .debug(`skipped an unknown spot-machine log line in ${path}`,);
      }
    }
    catch (error: unknown) {
      tagged({
        l,
        tag: readEndsFrom.name,
      },)
        .debug(`skipped a torn line in ${path}: ${caughtValueText(error,)}`,);
    }
  }
  return ends;
}

/**
 Answers every provider's verdict from one reading of both log files, and returns
 an empty map when the log cannot be read.

 @param at - moment to judge from

 @param dir - folder the log lives in, defaulting to the environment override or mvm's data folder

 @returns each provider the log names and its verdict

 @example
 ```ts
 const verdicts = await readSpotProviderVerdictsAt({ at: new Date() });
 ```
 */
export async function readSpotProviderVerdictsAt({
  at,
  dir = spotMachineLogDir(),
}: {
  readonly at: Date;
  readonly dir?: string;
},): Promise<ReadonlyMap<string, SpotProviderVerdict>> {
  /**
   Both log files' valid lines, read once.
   */
  const [
    current,
    older,
  ] = await Promise.all([
    readEndsFrom(join(
      dir,
      SPOT_MACHINE_LOG_FILE_NAME,
    ),),
    readEndsFrom(join(
      dir,
      SPOT_MACHINE_LOG_OLDER_FILE_NAME,
    ),),
  ],);
  /**
   Newest end of each provider across both files.
   */
  const newest = new Map<string, SpotMachineEndLine>();
  for (const end of [
    ...older,
    ...current,
  ]) {
    /**
     Newest end already known for this provider, when one is.
     */
    const known = newest.get(end.provider,);
    if ((known === undefined) || (Date.parse(end.endedAt,) >= Date.parse(known.endedAt,)))
      newest.set(
        end.provider,
        end,
      );
  }
  /**
   Verdicts of every provider the log names.
   */
  const verdicts = new Map<string, SpotProviderVerdict>();
  for (const [
    provider,
    lastEnd,
  ] of newest) {
    /**
     Milliseconds since the newest end, negative for a future moment.
     */
    const ageMs = at.getTime() - Date.parse(lastEnd.endedAt,);
    verdicts.set(
      provider,
      {
        lastEnd,
        naughty: (lastEnd.end === 'taken-away')
          && (ageMs >= 0)
          && (ageMs < SPOT_PROVIDER_NAUGHTY_WINDOW_MS),
      },
    );
  }
  return verdicts;
}

/**
 Folder the spot-machine log lives in: the environment override when set, else
 mvm's data folder.

 @returns absolute folder path
 */
function spotMachineLogDir(): string {
  /**
   Value of the override variable, when it names a folder.
   */
  const override = process.env[SPOT_MACHINE_LOG_DIR_ENV];
  return ((override === undefined) || (override === ''))
    ? DATA_DIR
    : override;
}

//endregion Reading the log once

//region Moving naughty spot offers behind

/**
 Moves the spot offers of naughty providers behind the other spot offers in the
 slots those spot offers held, and builds the one line saying which providers
 moved, why and since when.

 @param offers - offers in the order they are asked

 @param verdicts - each provider's verdict read from the log once

 @returns the ordered offers and the line to print, or empty text when unchanged

 @example
 ```ts
 const { offers, notice } = moveNaughtySpotOffersBehind({ offers, verdicts });
 ```
 */
export function moveNaughtySpotOffersBehind({
  offers,
  verdicts,
}: {
  readonly offers: readonly CloudOffer[];
  readonly verdicts: ReadonlyMap<string, SpotProviderVerdict>;
},): {
  readonly notice: string;
  readonly offers: readonly CloudOffer[];
} {
  /**
   Indices of the spot offers.
   */
  const spotSlots: number[] = [];
  /**
   Spot offers of providers not naughty now.
   */
  const goodSpot: CloudOffer[] = [];
  /**
   Spot offers of naughty providers.
   */
  const naughtySpot: CloudOffer[] = [];
  for (const [
    index,
    offer,
  ] of offers.entries()) {
    if (!offer.spot)
      continue;
    spotSlots.push(index,);
    /**
     Verdict of the spot offer's provider.
     */
    const verdict = verdicts.get(offer.provider,);
    if (verdict?.naughty === true)
      naughtySpot.push(offer,);
    else
      goodSpot.push(offer,);
  }
  if ((naughtySpot.length === 0) || (goodSpot.length === 0))
    return {
      notice: '',
      offers,
    };
  /**
   Spot offers in their new order: every good one, then every naughty one.
   */
  const orderedSpot = [
    ...goodSpot,
    ...naughtySpot,
  ];
  /**
   Replacement of each old spot offer by its new position's offer.
   */
  const replacement = new Map<CloudOffer, CloudOffer>();
  for (const [
    place,
    slot,
  ] of spotSlots.entries()) {
    /**
     Offer that stood at this slot.
     */
    const old = offers[slot];
    /**
     Offer that now takes it.
     */
    const next = orderedSpot[place];
    if ((old !== undefined) && (next !== undefined))
      replacement.set(
        old,
        next,
      );
  }
  /**
   Offers with spot slots refilled, every other offer at its own index.
   */
  const reordered = offers.map(function replaceSpot(offer,) {
    return replacement.get(offer,)
      ?? offer;
  },);
  if (reordered.every(function sameAt(
    offer,
    index,
  ) {
    return offer === offers[index];
  },))
    return {
      notice: '',
      offers,
    };
  /**
   Index of the last good spot offer, before which a naughty offer moved behind it.
   */
  const lastGoodSlot = spotSlots
    .toReversed()
    .find(function isGoodSpotOffer(slot,) {
      /**
       Offer at that slot.
       */
      const offer = offers[slot];
      if (offer === undefined)
        return false;
      /**
       Verdict of that spot offer's provider.
       */
      const verdict = verdicts.get(offer.provider,);
      return verdict?.naughty !== true;
    },);
  /**
   Moved providers in the order their spot offers stood.
   */
  const moved = new Map<CloudOffer['provider'], {
    readonly endedAt: string;
    readonly reason: string;
  }>();
  if (lastGoodSlot !== undefined) {
    for (const slot of spotSlots) {
      if (slot >= lastGoodSlot)
        continue;
      /**
       Offer at that slot.
       */
      const offer = offers[slot];
      if (offer === undefined)
        continue;
      /**
       Verdict of the offer's provider.
       */
      const verdict = verdicts.get(offer.provider,);
      if ((verdict?.naughty === true) && (verdict.lastEnd !== undefined)) {
        /**
         Newest end of this naughty provider, the verdict rests on.
         */
        const { lastEnd, } = verdict;
        if (lastEnd.end === 'taken-away')
          moved.set(
            offer.provider,
            {
              endedAt: lastEnd.endedAt,
              reason: lastEnd.reason,
            },
          );
      }
    }
  }
  /**
   One clause naming each moved provider, why it moved and since when.
   */
  const clauses: string[] = [];
  for (const [
    provider,
    lastEnd,
  ] of moved) {
    clauses.push(`${providerLabel(provider,)} since its newest spot machine was taken away at ${lastEnd.endedAt} (${lastEnd.reason})`,);
  }
  return {
    notice: (clauses.length === 0)
      ? ''
      : `mvm: spot offers moved behind the other spot offers: ${clauses.join('; ',)}`,
    offers: reordered,
  };
}

//endregion Moving naughty spot offers behind
