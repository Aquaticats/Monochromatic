/**
 Lists every provider the spot-machine log names, with its verdict and end
 counts, built from the same reader the verdict uses.

 @module
 */

import { join, } from 'node:path';

import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';

import {
  NO_END,
  SPOT_MACHINE_LOG_FILE_NAME,
  SPOT_MACHINE_LOG_OLDER_FILE_NAME,
  SPOT_PROVIDER_NAUGHTY_WINDOW_MS,
  newestEndOf,
  readEndsFrom,
  spotMachineLogDir,
  type SpotMachineEndLine,
} from './spot-machine-log.ts';

/**
 One provider's verdict and the ends the log holds for it.
 */
export type SpotProviderSummary = {
  readonly provider: string;
  /**
   Whether the newest end was a taken-away one inside the naughty window.
   */
  readonly naughty: boolean;
  readonly keptLastDay: number;
  readonly takenAwayLastDay: number;
  readonly keptTotal: number;
  readonly takenAwayTotal: number;
  /**
   Moment of its newest taken-away line, absent when no line took a machine away.
   */
  readonly lastTakenAwayAt?: string;
};

/**
 Lists every provider the log names, with its verdict and end counts.

 A provider is naughty when its newest end is a taken-away one inside the window.
 Counts over the last day cover ends not older than a day.

 @param at - moment to judge from, defaulting to now

 @param dir - folder the log lives in, defaulting to mvm's data folder

 @returns one summary per provider, sorted by provider name

 @example
 ```ts
 const summaries = await spotProviderSummaries({});
 ```
 */
export async function spotProviderSummaries({
  at = new Date(),
  dir = spotMachineLogDir(),
}: {
  readonly at?: Date;
  readonly dir?: string;
},): Promise<readonly SpotProviderSummary[]> {
  /**
   Lines of both log files.
   */
  const ends = [
    ...await readEndsFrom(join(
      dir,
      SPOT_MACHINE_LOG_OLDER_FILE_NAME,
    ),),
    ...await readEndsFrom(join(
      dir,
      SPOT_MACHINE_LOG_FILE_NAME,
    ),),
  ];
  /**
   Lines grouped by the provider each names.
   */
  const byProvider = new Map<string, SpotMachineEndLine[]>();
  for (const end of ends) {
    byProvider.set(
      end.provider,
      [
        ...(byProvider.get(end.provider,) ?? []),
        end,
      ],
    );
  }
  /**
   Moment every verdict is judged at.
   */
  const now = at.getTime();
  return [...byProvider.keys()]
    .toSorted()
    .map(function summarize(provider,): SpotProviderSummary {
      /**
       Ends this provider's lines hold.
       */
      const providerEnds = byProvider.get(provider,) ?? [];
      /**
       Whether an end lies in the last day.

       @param end - end line under test

       @returns whether it ended inside the last day
       */
      function inLastDay(end: SpotMachineEndLine,): boolean {
        /**
         Age of this end, negative for a future moment.
         */
        const ageMs = now - Date.parse(end.endedAt,);
        return (ageMs >= 0) && (ageMs < MS_PER_DAY);
      }
      /**
       Kept ends this provider holds.
       */
      const keptEnds = providerEnds.filter(function isKept(end,) {
        return end.end === 'kept';
      },);
      /**
       Taken-away ends this provider holds.
       */
      const takenAwayEnds = providerEnds.filter(function isTakenAway(end,) {
        return end.end === 'taken-away';
      },);
      /**
       Newest taken-away end, or {@link NO_END}.
       */
      const newestTakenAway = newestEndOf({
        ends: takenAwayEnds,
        provider,
      },);
      /**
       Newest end of this provider the verdict rests on.
       */
      const newest = newestEndOf({
        ends: providerEnds,
        provider,
      },);
      if (newest === NO_END)
        throw new Error(`no end of provider ${provider} was found in its own lines`,);
      /**
       Milliseconds since the newest end, negative for a future moment.
       */
      const ageMs = now - Date.parse(newest.endedAt,);
      return {
        provider,
        naughty: (newest.end === 'taken-away')
          && (ageMs >= 0)
          && (ageMs < SPOT_PROVIDER_NAUGHTY_WINDOW_MS),
        keptLastDay: keptEnds
          .filter(inLastDay,)
          .length,
        takenAwayLastDay: takenAwayEnds
          .filter(inLastDay,)
          .length,
        keptTotal: keptEnds.length,
        takenAwayTotal: takenAwayEnds.length,
        ...(newestTakenAway === NO_END ? {} : { lastTakenAwayAt: newestTakenAway.endedAt, }),
      };
    },);
}
