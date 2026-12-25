/**
 Building the refusal message a Google Cloud create throws when the project's
 quota leaves no room: the provider's masked words, the quota read at run time,
 the running machine counts under the caller's prefix and under `mvm-`, and what
 became of any machine the refusal left.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  callerPrefixOf,
  discardFailedCreateSentence,
  type GcloudDiscardOutcome,
} from './create-cleanup.ts';
import {
  gcloudFailureText,
  isGraphicsCardQuotaRefusal,
  quotedQuotaMetricIn,
} from './failure.ts';
import { listGcloudMachines, } from './machine-presence.ts';
import {
  readGcloudQuotaLine,
  quotaRefOf,
} from './quota-read.ts';
import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';

//region Refusal message

/**
 Reads the running machine counts and quota line, and builds the refusal
 message a create throws when Google Cloud's quota leaves no room.

 @param answer - what the refused create answered

 @param fullName - full machine name with mvm's prefix

 @param name - requested machine name without mvm's prefix

 @param outcome - what discarding any machine the refusal left came to

 @param project - the project the commands run in

 @param quotaWaitSeconds - caller's wait deadline, or omitted for none

 @param waited - whether the message reports a wait's zero or deadline

 @param zones - ordered selected zones for the counts

 @returns the refusal message

 @example
 ```ts
 const message = await buildQuotaRefusalMessage({ ... });
 ```
 */
export async function buildQuotaRefusalMessage({
  answer,
  fullName,
  name,
  outcome,
  project,
  quotaWaitSeconds,
  waited,
  zones,
}: {
  readonly answer: GcloudAnswer;
  readonly fullName: string;
  readonly name: string;
  readonly outcome: GcloudDiscardOutcome;
  readonly project: GcloudProject;
  readonly quotaWaitSeconds?: number;
  readonly waited: 'deadline' | 'none' | 'zero';
  readonly zones: readonly string[];
},): Promise<string> {
  /**
   Google Cloud's own refusal words, masked.
   */
  const reason = gcloudFailureText({
    answer,
    project: project.id,
  },);
  /**
   Prefix of the caller's own machine names.
   */
  const prefix = callerPrefixOf(name,);
  /**
   Whether Google Cloud refused because a graphics card is already in use.
   */
  const graphicsCardRefusal = isGraphicsCardQuotaRefusal(answer,);
  /**
   Running machines read from the listing, and why it could not be read.
   */
  const listing: {
    callerCount: number;
    failure: string;
    holder?: string;
    totalCount: number;
  } = {
    callerCount: 0,
    failure: '',
    totalCount: 0,
  };
  try {
    /**
     Machines the selected zones list now.
     */
    const machines = await listGcloudMachines({
      project,
      zones,
    },);
    /**
     Running machines, which are the ones holding quota.
     */
    const running = machines.filter(function isRunning(machine,) {
      return machine.status === 'running';
    },);
    listing.totalCount = running.length;
    listing.callerCount = running.filter(function underPrefix(machine,) {
      return machine.fullName
        .slice(VM_PREFIX.length,)
        .startsWith(prefix,);
    },)
      .length;
    if (graphicsCardRefusal) {
      /**
       Region the refusal named, or empty text when it named none.
       */
      const region = (function regionNamedIn(text: string,): string {
        /**
         Lower-cased words, so the marker matches however the answer capitalizes it.
         */
        const lower = text.toLowerCase();
        /**
         Marker a quota refusal puts before its region.
         */
        const marker = 'in region ';
        /**
         Where the marker stands, or -1 when absent.
         */
        const at = lower.indexOf(marker,);
        if (at === (-1))
          return '';
        /**
         Cursor after the marker and its spaces.
         */
        let cursor = at + marker.length;
        while ((cursor < lower.length) && (lower.charAt(cursor,) === ' '))
          cursor += 1;
        /**
         Cursor at the end of the location token.
         */
        let end = cursor;
        while (end < lower.length) {
          /**
           Character at the end cursor.
           */
          const c = lower.charAt(end,);
          /**
           Whether this character belongs to a region name.
           */
          const locationChar = ((c >= 'a') && (c <= 'z')) || ((c >= '0') && (c <= '9'))
            || (c === '-');
          if (!locationChar)
            break;
          end += 1;
        }
        return lower.slice(cursor, end,);
      })(`${answer.stderr}${answer.stdout}`,);
      /**
       Running mvm-owned machine holding a card there, when one does.
       */
      const holder = running.find(function holdsCard(machine,) {
        return (machine.acceleratorTypes.length > 0)
          && ((region === '') || (machine.region === region));
      },);
      if (holder !== undefined)
        listing.holder = holder.fullName;
    }
  }
  catch (error: unknown) {
    listing.failure = `; the machines could not be counted: ${caughtValueText(error,)}`;
  }
  /**
   Quota line read from the provider at run time, or the graphics card's holder
   sentence.
   */
  const quotaLine = graphicsCardRefusal
    ? (function graphicsCardLine(): string {
      /**
       Metric the refusal quoted, such as `NVIDIA_T4_GPUS`.
       */
      const metric = quotedQuotaMetricIn(`${answer.stderr}${answer.stdout}`,);
      if (listing.holder !== undefined) {
        return `Google Cloud's graphics card quota${(metric === '') ? '' : ` (${metric})`} is in use by ${listing.holder}, which holds the card`;
      }
      return `Google Cloud's graphics card quota${(metric === '') ? '' : ` (${metric})`} is in use, and no running machine of mvm's in Google Cloud is listed as holding a card`;
    })()
    : await readGcloudQuotaLine({
      project,
      quotaName: quotaRefOf(`${answer.stderr}${answer.stdout}`,),
    },);
  /**
   How the wait ended, in words, when the message reports one.
   */
  const waitedClause = (waited === 'zero')
    ? ' The wait was zero seconds, so the refusal was returned at once.'
    : (waited === 'deadline')
      ? ` It waited ${String(quotaWaitSeconds,)} seconds for room before the deadline passed.`
      : '';
  return `creating ${name} failed: Google Cloud's project quota refused the request (${reason}${listing.failure}). ${String(listing.callerCount,)} running ${
    (listing.callerCount === 1) ? 'machine stands' : 'machines stand'
  } under the caller's prefix "${prefix}" and ${String(listing.totalCount,)} under the mvm- prefix in Google Cloud; ${quotaLine}; ending one lets the call work again (list with \`mvm --backend gcloud list\`, end one with \`mvm --backend gcloud destroy <name>\`).${waitedClause}${
    discardFailedCreateSentence({
      fullName,
      name,
      outcome,
    },)
  }`;
}

//endregion Refusal message
