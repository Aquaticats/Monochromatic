/**
 The one read-only base disk Linux machines under Hyper-V on a host stand on:
 an Ubuntu 26.04 amd64 cloud image, checked against Canonical's checksum,
 converted here to a dynamic VHDX, uploaded once, and never started itself.

 One caller makes it while others wait and are told in one line; a maker that
 dies leaves a making record and an incomplete base the next caller names and
 clears; a base older than {@link HYPERV_BASE_MAX_AGE_DAYS} is renewed, and the
 old one goes only once no child disk in mvm's folder names it through
 `Get-VHD`'s `ParentPath`.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  hostOsFor,
  type HostEntry,
} from '../hosts/config.ts';
import { hostRootFolder, } from '../hosts/host-files.ts';
import {
  acquireHostHold,
  releaseHostHold,
} from '../hosts/host-hold.ts';
import {
  baseFolderOf,
  HYPERV_BASE_FILE_PREFIX,
  type FoundBase,
} from './base-image-facts.ts';
import {
  hyperVBaseBakeNote,
  hyperVBaseDigestOf,
} from './base-image-dev-tools-recipe.ts';
import {
  startHyperVDevToolsBaseBake,
} from './base-image-bake-on-host-start.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import {
  isStaleBase,
  isStalePlainBase,
  isWholeBase,
  listBaseCandidates,
} from './base-image-host.ts';
import { cloudImageUrl, } from './base-image-conversion.ts';
import {
  clearHalfMade,
  makeBase,
  removeOldBases,
} from './base-image-making.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest wait of one immediate look at the host's hold before the caller tells
 that it waits.
 */
const HOLD_LOOK_WAIT_MS = 1;

/**
 Sentinel a base selection answers when no whole base stands.
 */
const NO_FOUND_BASE: unique symbol = Symbol('no whole Hyper-V base stands',);

//endregion Constants

//region One caller makes a base

/**
 Whole bases sorted newest record first.

 @param bases - bases found on the host

 @returns whole bases, newest first
 */
function newestWholeFirst(bases: readonly FoundBase[],): readonly FoundBase[] {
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
      const leftAt = Date.parse(
        left.record
          ?.madeAt
          ?? '',
      );
      /**
       Moment the right base was made.
       */
      const rightAt = Date.parse(
        right.record
          ?.madeAt
          ?? '',
      );
      return rightAt - leftAt;
    },);
}

/**
 Tries to take the host's hold with one immediate look, answering whether it
 was free.

 @param alias - SSH alias of the host

 @returns whether the hold was taken at once
 */
async function holdAtOnce({ alias, }: { readonly alias: string; },): Promise<boolean> {
  try {
    await acquireHostHold({
      alias,
      os: 'windows',
      waitMs: HOLD_LOOK_WAIT_MS,
    },);
    return true;
  }
  catch (error: unknown) {
    tagged({
      tag: holdAtOnce.name,
      l,
    },)
      .debug(`the host hold was not free at once: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Holds the host for one maker's whole work, releasing it when the work ends,
 and tells in one line when the caller has to wait.

 @param alias - SSH alias of the host

 @param onLine - one-line progress sink

 @param work - work that runs under the hold

 @returns what the work answered
 */
async function whileHoldingHost<T>({
  alias,
  onLine,
  work,
}: {
  readonly alias: string;
  readonly onLine: (line: string,) => void;
  readonly work: () => Promise<T>;
},): Promise<T> {
  if (!await holdAtOnce({ alias, },)) {
    onLine(`waiting for the Hyper-V base on host ${alias}: another maker holds the host`,);
    await acquireHostHold({
      alias,
      os: 'windows',
    },);
  }
  /**
   Releases the hold when this scope ends.
   */
  await using released = {
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseHostHold({
        alias,
        os: 'windows',
      },);
    },
  };
  return await work();
}

/**
 Answers the path of the read-only Hyper-V base disk on a host that is there and
 whole, making it when none stands, clearing what a maker that died left,
 waiting in one line while another maker holds the host, and renewing it once
 it is older than {@link HYPERV_BASE_MAX_AGE_DAYS}.

 @param host - host entry whose alias reaches the Windows computer

 @param onLine - sink for one-line progress and waiting messages

 @returns path of the base disk on the host

 @throws Error when the host refuses the copy, the checksum differs, or the host cannot be held or read

 @example
 ```ts
 const path = await hyperVBaseOf({ host: entry, onLine: function say(line) { console.log(line); } });
 ```
 */
export async function hyperVBaseOf({
  host,
  onLine,
}: {
  readonly host: HostEntry;
  readonly onLine: (line: string,) => void;
},): Promise<string> {
  /**
   SSH alias of the host.
   */
  const {alias} = host;
  /**
   Host operating system, Windows for the hyper-v backend.
   */
  const os = hostOsFor('hyper-v',);
  /**
   Root folder mvm keeps its own files in on the host.
   */
  const root = hostRootFolder(os,);
  /**
   Folder holding the bases and their records.
   */
  const folder = baseFolderOf(root,);
  /**
   Moment this call judges age at.
   */
  const now = Date.now();
  /**
   Whole bases standing before this call, newest first.
   */
  const whole = newestWholeFirst(await listBaseCandidates({
    alias,
    filePrefix: HYPERV_BASE_FILE_PREFIX,
    folder,
  },),);
  /**
   Recipe digest this checkout's lock names, absent without a lock.
   */
  const digest = await hyperVBaseDigestOf();
  /**
   Picks the base a call uses: a base with this recipe's tools when one stands,
   else the newest whole base.

   @param candidates - whole bases, newest first

   @returns the base to use, when any stands
   */
  function baseForUse(candidates: readonly FoundBase[],): FoundBase | typeof NO_FOUND_BASE {
    if (digest !== NO_LOCK_ROOT) {
      /**
       Bases carrying this recipe's dev tools.
       */
      const tools = candidates.filter(function sameRecipe(candidate,) {
        return candidate.record
          ?.digest
          === digest;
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
  /**
   Newest base this call may use.
   */
  const newest = baseForUse(whole,);
  /**
   Starts the background dev-tools base bake when one is needed and says so.

   @param current - the base this call answers with
   */
  async function startBakeWhenNeeded(current: FoundBase,): Promise<void> {
    if (digest === NO_LOCK_ROOT)
      return;
    /**
     Record of the base this call would use, when one stands.
     */
    const { record, } = current;
    if (record !== undefined) {
      /**
       Recipe digest the record names.
       */
      const { digest: recordDigest, } = record;
      /**
       Whether the base was made from this checkout's recipe.
       */
      const sameRecipe = recordDigest === digest;
      /**
       Whether the base is young enough to use.
       */
      const freshBase = (record.digest === undefined)
        ? !isStalePlainBase({
          now,
          record,
        },)
        : !isStaleBase({
          now,
          record,
        },);
      if (sameRecipe && freshBase)
        return;
    }
    /**
     Whether the background unit started.
     */
    const started = await startHyperVDevToolsBaseBake({
      alias,
      rl: tagged({
        tag: hyperVBaseOf.name,
        l,
      },),
    },);
    onLine(hyperVBaseBakeNote({
      alias,
      current: current.fileName,
      digest,
      started,
    },),);
  }
  if ((newest !== NO_FOUND_BASE) && (newest.record !== undefined)) {
    /**
     Record of the newest usable base.
     */
    const {record} = newest;
    /**
     Whether the newest usable base is young enough to answer at once.
     */
    const newestFresh = (record.digest === undefined)
      ? !isStalePlainBase({
        now,
        record,
      },)
      : !isStaleBase({
        now,
        record,
      },);
    if (newestFresh) {
      await startBakeWhenNeeded(newest,);
      /**
       Recipe digest the newest base names.
       */
      const { digest: newestDigest, } = record;
      /**
       Whether the newest base carries this checkout's recipe digest.
       */
      const sameRecipe = (digest !== NO_LOCK_ROOT)
        && (newestDigest === digest);
      /**
       Whether more than one whole base stands.
       */
      const severalBases = whole.length > 1;
      if (sameRecipe && severalBases) {
        await removeOldBases({
          alias,
          fresh: newest.fileName,
          freshIsPlain: false,
          ...(((typeof digest) === 'symbol') ? {} : { keepingDigest: digest, }),
          older: whole,
          onLine,
          root,
        },);
      }
      return newest.path;
    }
    if (digest !== NO_LOCK_ROOT) {
      await startBakeWhenNeeded(newest,);
      return newest.path;
    }
  }
  return await whileHoldingHost({
    alias,
    onLine,
    work: async function underHold(): Promise<string> {
      /**
       Whole bases still standing once the hold is held, after any half-made
       state is cleared.
       */
      const remaining = await clearHalfMade({
        alias,
        filePrefix: HYPERV_BASE_FILE_PREFIX,
        folder,
        onLine,
      },);
      /**
       Newest whole base after clearing.
       */
      const fresh = baseForUse(newestWholeFirst(remaining,),);
      if ((fresh !== NO_FOUND_BASE) && (fresh.record !== undefined)) {
        /**
         Record of the remaining base.
         */
        const freshRecord = fresh.record;
        /**
         Whether the remaining base is young enough to use.
         */
        const freshEnough = (freshRecord.digest === undefined)
          ? !isStalePlainBase({
            now,
            record: freshRecord,
          },)
          : !isStaleBase({
            now,
            record: freshRecord,
          },);
        if (freshEnough) {
          await startBakeWhenNeeded(fresh,);
          return fresh.path;
        }
      }
      /**
       Address of the cloud image to make from.
       */
      const cloudImage = cloudImageUrl();
      /**
       Path of the base this call made.
       */
      const madePath = await makeBase({
        alias,
        cloudImage,
        folder,
        now,
        onLine,
      },);
      /**
       File name of the base this call made.
       */
      const madeName = madePath.slice(
        Math.max(
          madePath.lastIndexOf('/',),
          madePath.lastIndexOf('\\',),
        ) + 1,
      );
      await removeOldBases({
        alias,
        fresh: madeName,
        freshIsPlain: true,
        ...(((typeof digest) === 'symbol') ? {} : { keepingDigest: digest, }),
        older: remaining,
        onLine,
        root,
      },);
      /**
       The plain base just made, named for the dev-tools bake beside it.
       */
      const plain: FoundBase = {
        fileName: madeName,
        path: madePath,
        recordPath: `${madePath}.json`,
      };
      await startBakeWhenNeeded(plain,);
      return madePath;
    },
  },);
}

//endregion One caller makes a base
