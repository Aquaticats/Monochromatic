/**
 Listing and judging the Windows bases in one Hyper-V host's base folder.

 @module
 */

import {
  isWholeBase,
  listBaseCandidates,
} from './base-image-host.ts';
import {
  HYPERV_WINDOWS_BASE_FILE_PREFIX,
  windowsBaseNeedsRenewal,
  windowsBaseRanOut,
} from './windows-base-facts.ts';
import type {
  FoundBase,
  HyperVBaseRecord,
} from './base-image-facts.ts';
import type { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';

//region Constants

/**
 Sentinel a plain-base search answers when no whole plain base stands.
 */
export const NO_PLAIN_BASE: unique symbol = Symbol('no whole plain Hyper-V Windows base stands',);

/**
 Sentinel a base selection answers when no whole base stands.
 */
export const NO_FOUND_BASE: unique symbol = Symbol('no whole Hyper-V Windows base stands',);

//endregion Constants

//region Listing

/**
 Whole Windows bases sorted newest record first.

 @param bases - bases found on the host

 @returns whole bases, newest first

 @example
 ```ts
 newestWholeFirst([]); // []
 ```
 */
export function newestWholeFirst(bases: readonly FoundBase[],): readonly FoundBase[] {
  return bases
    .filter(function wholeOnly(candidate,) {
      return isWholeBase(candidate,);
    },)
    .toSorted(function newestFirst(
      left,
      right,
    ) {
      /**
       Moment the left base was made.
       */
      const leftAt = Date.parse(left.record
        ?.madeAt
        ?? '',);
      /**
       Moment the right base was made.
       */
      const rightAt = Date.parse(right.record
        ?.madeAt
        ?? '',);
      return rightAt - leftAt;
    },);
}

/**
 The newest whole plain base carrying no recipe digest, or the sentinel.

 @param candidates - whole bases, newest first

 @returns newest plain base, or {@link NO_PLAIN_BASE}

 @example
 ```ts
 newestPlainOf([]); // NO_PLAIN_BASE
 ```
 */
export function newestPlainOf(candidates: readonly FoundBase[],): FoundBase | typeof NO_PLAIN_BASE {
  /**
   Newest whole base carrying no recipe digest.
   */
  const plain = candidates
    .find(function plainOnly(candidate,) {
      return candidate.record
        ?.digest
        === undefined;
    },);
  return plain ?? NO_PLAIN_BASE;
}

/**
 Lists the Windows base candidates in the base folder, ignoring Linux bases.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @returns Windows base candidates

 @example
 ```ts
 const bases = await listWindowsBaseCandidates({ alias: 'win-host', folder: 'C:\\ProgramData\\mvm\\base' });
 ```
 */
export async function listWindowsBaseCandidates({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<readonly FoundBase[]> {
  return await listBaseCandidates({
    alias,
    filePrefix: HYPERV_WINDOWS_BASE_FILE_PREFIX,
    folder,
  },);
}

/**
 The base file name at the end of a path, under either separator.

 @param path - path to take the last part of

 @returns last path part

 @example
 ```ts
 fileNameOf('C:\\b\\windows.vhdx'); // 'windows.vhdx'
 ```
 */
export function fileNameOf(path: string,): string {
  return path.slice(
    Math.max(
      path.lastIndexOf('/',),
      path.lastIndexOf('\\',),
    ) + 1,
  );
}

/**
 Picks the base a call uses: a base carrying this checkout's dev-tools recipe
 when one stands, else the newest whole base.

 @param candidates - whole bases, newest first

 @param expected - digest this checkout bakes, or the sentinel

 @returns the base to use, when any stands

 @example
 ```ts
 baseForUse({ candidates: [], expected: NO_LOCK_ROOT }); // NO_FOUND_BASE
 ```
 */
export function baseForUse({
  candidates,
  expected,
}: {
  readonly candidates: readonly FoundBase[];
  readonly expected: string | typeof NO_LOCK_ROOT;
},): FoundBase | typeof NO_FOUND_BASE {
  if ((typeof expected) === 'string') {
    /**
     Bases carrying this recipe's dev tools.
     */
    const tools = candidates.filter(function sameRecipe(candidate,) {
      return candidate.record
        ?.digest
        === expected;
    },);
    /**
     Newest base carrying this recipe's dev tools.
     */
    const newestTool = tools.at(0,);
    if (newestTool !== undefined)
      return newestTool;
  }
  return candidates.at(0,) ?? NO_FOUND_BASE;
}

//endregion Listing

//region Judging

/**
 Reads a base record's made moment in milliseconds.

 @param record - base's record

 @returns milliseconds since the epoch
 */
function madeAtMilliseconds(record: HyperVBaseRecord,): number {
  return Date.parse(record.madeAt,);
}

/**
 Whether a whole base is younger than the renewal age.

 @param now - moment judged at

 @param record - base's record

 @returns whether the base is fresh

 @example
 ```ts
 baseFresh({ now: Date.now(), record });
 ```
 */
export function baseFresh({
  now,
  record,
}: {
  readonly now: number;
  readonly record: HyperVBaseRecord;
},): boolean {
  return !windowsBaseNeedsRenewal({
    madeAt: madeAtMilliseconds(record,),
    now,
  },);
}

/**
 Refuses a whole base whose 180-day evaluation clock has run out.

 @param alias - SSH alias, for the refusal sentence

 @param now - moment judged at

 @param record - base's record

 @throws Error when the base has run out

 @example
 ```ts
 refuseRanOutBase({ alias: 'x13-win', now: Date.now(), record });
 ```
 */
export function refuseRanOutBase({
  alias,
  now,
  record,
}: {
  readonly alias: string;
  readonly now: number;
  readonly record: HyperVBaseRecord;
},): void {
  /**
   Refusal sentence, empty when the base is still good.
   */
  const ranOut = windowsBaseRanOut({
    madeAt: madeAtMilliseconds(record,),
    now,
  },);
  if (ranOut !== '')
    throw new Error(`${ranOut} (host ${alias})`,);
}

//endregion Judging
