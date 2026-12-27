/**
 Which Windows base disk a Hyper-V host offers: the newest whole one that has
 not run out, with a base carrying this checkout's dev-tools recipe preferred
 over a plain one, renewed once it is older than 30 days, refused once its
 180-day evaluation clock has run out, cleared after a maker died, and made
 while holding the host so two callers never make one at once. A create never
 waits for a dev-tools bake when any whole base stands: it uses a standing base
 at once and starts a bake beside it in the background, saying so in one line.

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
  HYPERV_WINDOWS_BASE_FILE_PREFIX,
  windowsBaseNeedsRenewal,
  windowsBaseRanOut,
} from './windows-base-facts.ts';
import {
  baseFolderOf,
  type FoundBase,
  type HyperVBaseRecord,
} from './base-image-facts.ts';
import {
  inspectCandidate,
  isWholeBase,
  listBaseCandidates,
} from './base-image-host.ts';
import { removeOldBases, } from './base-image-making.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import { clearWindowsBaseLeftovers, } from './windows-base-clearing.ts';
import { makeWindowsBase, } from './windows-base-making.ts';
import {
  windowsBaseBakeNote,
  windowsBaseDevToolsDigestOf,
} from './windows-base-dev-tools-recipe.ts';
import {
  startHyperVWindowsBaseBake,
} from './windows-base-dev-tools-start.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest wait of one immediate look at the host's hold before the caller tells
 that it waits.
 */
const HOLD_LOOK_WAIT_MS = 1;

/**
 Sentinel a base selection answers when no whole base stands.
 */
const NO_FOUND_BASE: unique symbol = Symbol('no whole Hyper-V Windows base stands',);

//endregion Constants

//region Helpers

/**
 Whole Windows bases sorted newest record first.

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
      const leftAt = Date.parse(left.record?.madeAt ?? '',);
      /**
       Moment the right base was made.
       */
      const rightAt = Date.parse(right.record?.madeAt ?? '',);
      return rightAt - leftAt;
    },);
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
 */
function fileNameOf(path: string,): string {
  return path.slice(
    Math.max(
      path.lastIndexOf('/',),
      path.lastIndexOf('\\',),
    ) + 1,
  );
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
 */
function baseFresh({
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

 @param now - moment judged at

 @param record - base's record

 @param alias - SSH alias, for the refusal sentence

 @throws Error when the base has run out
 */
function refuseRanOutBase({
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

//endregion Helpers

//region Answering the base path

/**
 Answers the path of the read-only Windows Hyper-V base disk on a host that is
 there and whole, making it when none stands, clearing what a maker that died
 left, waiting in one line while another maker holds the host, renewing it
 once it is older than 30 days, refusing one whose evaluation clock ran out,
 and preferring a base carrying this checkout's dev-tools recipe. When no
 fresh dev-tools base stands it uses a standing base at once and starts a bake
 beside this call in the background, saying so in one line.

 @param host - host entry whose alias reaches the Windows computer

 @param onLine - sink for one-line progress and waiting messages

 @returns path of the Windows base disk on the host

 @throws Error when the base has run out, the host refuses the download or install, or the host cannot be held or read

 @example
 ```ts
 const path = await windowsBaseOf({ host: entry, onLine: function say(line) { console.log(line); } });
 ```
 */
export async function windowsBaseOf({
  host,
  onLine,
}: {
  readonly host: HostEntry;
  readonly onLine: (line: string,) => void;
},): Promise<string> {
  /**
   SSH alias of the host.
   */
  const { alias, } = host;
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
   Whole Windows bases standing before this call, newest first.
   */
  const whole = newestWholeFirst(await listWindowsBaseCandidates({
    alias,
    folder,
  },),);

  /**
   The plain base a dev-tools recipe digest is computed over: the newest whole
   plain base, when one stands.

   @param candidates - whole bases, newest first

   @returns newest plain base, when one stands
   */
  function newestPlainOf(candidates: readonly FoundBase[],): FoundBase | undefined {
    return candidates
      .filter(function plainOnly(candidate,) {
        return candidate.record
          ?.digest
          === undefined;
      },)
      .at(0,);
  }

  /**
   The dev-tools digest this checkout would bake over one plain base, or the
   sentinel when no lock file stands.

   @param candidates - whole bases, newest first

   @returns digest, or {@link NO_LOCK_ROOT}
   */
  async function expectedDigestOf(candidates: readonly FoundBase[],): Promise<string | typeof NO_LOCK_ROOT> {
    /**
     Newest whole plain base.
     */
    const plain = newestPlainOf(candidates,);
    if ((plain?.record) === undefined)
      return NO_LOCK_ROOT;
    return await windowsBaseDevToolsDigestOf({
      plain: {
        fileName: plain.fileName,
        size: plain.record.size,
      },
    },);
  }

  /**
   Picks the base a call uses: a base carrying this checkout's dev-tools recipe
   when one stands, else the newest whole base.

   @param candidates - whole bases, newest first

   @param expected - digest this checkout bakes, or the sentinel

   @returns the base to use, when any stands
   */
  function baseForUse(
    candidates: readonly FoundBase[],
    expected: string | typeof NO_LOCK_ROOT,
  ): FoundBase | typeof NO_FOUND_BASE {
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

  /**
   Starts the background dev-tools bake when no fresh base of this checkout's
   recipe stands and says so in one line.

   @param candidates - whole bases standing, newest first

   @param current - the base this call answers with

   @param expected - digest this checkout bakes, or the sentinel
   */
  async function startBakeWhenNeeded(
    candidates: readonly FoundBase[],
    current: FoundBase,
    expected: string | typeof NO_LOCK_ROOT,
  ): Promise<void> {
    if ((typeof expected) === 'symbol')
      return;
    /**
     Newest whole base carrying this recipe's digest.
     */
    const tool = candidates.find(function sameRecipe(candidate,) {
      return candidate.record
        ?.digest
        === expected;
    },);
    /**
     Whether that tool base is young enough to use.
     */
    const toolFresh = (tool?.record !== undefined)
      && baseFresh({
        now,
        record: tool.record,
      },);
    if (toolFresh)
      return;
    /**
     Whether the background unit started.
     */
    const started = await startHyperVWindowsBaseBake({
      alias,
      rl: tagged({
        tag: windowsBaseOf.name,
        l,
      },),
    },);
    onLine(windowsBaseBakeNote({
      alias,
      current: current.fileName,
      digest: expected,
      started,
    },),);
  }

  if (whole.length > 0) {
    /**
     Digest this checkout bakes over the newest plain base.
     */
    const expected = await expectedDigestOf(whole,);
    /**
     Base this call may use.
     */
    const chosen = baseForUse(
      whole,
      expected,
    );
    if (chosen !== NO_FOUND_BASE) {
      if (chosen.record !== undefined)
        refuseRanOutBase({
          alias,
          now,
          record: chosen.record,
        },);
      if ((chosen.record === undefined) || baseFresh({
        now,
        record: chosen.record,
      },)) {
        await startBakeWhenNeeded(
          whole,
          chosen,
          expected,
        );
        /**
         Whether the chosen base carries this checkout's recipe digest.
         */
        const sameRecipe = ((typeof expected) === 'string')
          && (chosen.record?.digest === expected);
        if (sameRecipe && (whole.length > 1)) {
          await removeOldBases({
            alias,
            fresh: chosen.fileName,
            freshIsPlain: false,
            ...(((typeof expected) === 'symbol') ? {} : { keepingDigest: expected, }),
            older: whole,
            onLine,
            root,
          },);
        }
        return chosen.path;
      }
      if ((typeof expected) === 'string') {
        await startBakeWhenNeeded(
          whole,
          chosen,
          expected,
        );
        return chosen.path;
      }
    }
  }
  return await whileHoldingHost({
    alias,
    onLine,
    work: async function underHold(): Promise<string> {
      /**
       Whole Windows bases still standing once the hold is held, after any
       half-made state is cleared.
       */
      const remaining = newestWholeFirst(await clearWindowsBaseLeftovers({
        alias,
        folder,
        onLine,
      },),);
      /**
       Digest this checkout bakes over the newest remaining plain base.
       */
      const expected = await expectedDigestOf(remaining,);
      /**
       Base this call may use after clearing.
       */
      const fresh = baseForUse(
        remaining,
        expected,
      );
      if (fresh !== NO_FOUND_BASE) {
        if (fresh.record !== undefined)
          refuseRanOutBase({
            alias,
            now,
            record: fresh.record,
          },);
        if ((fresh.record === undefined) || baseFresh({
          now,
          record: fresh.record,
        },)) {
          await startBakeWhenNeeded(
            remaining,
            fresh,
            expected,
          );
          return fresh.path;
        }
      }
      /**
       Path of the base this call made.
       */
      const madePath = await makeWindowsBase({
        alias,
        folder,
        now,
        onLine,
      },);
      /**
       File name of the base this call made.
       */
      const madeName = fileNameOf(madePath,);
      await removeOldBases({
        alias,
        fresh: madeName,
        freshIsPlain: true,
        ...(((typeof expected) === 'string') ? { keepingDigest: expected, } : {}),
        older: remaining,
        onLine,
        root,
      },);
      /**
       The plain base just made, with its record read back for the bake note.
       */
      const plain = await inspectCandidate({
        alias,
        fileName: madeName,
        folder,
      },);
      /**
       Every whole base standing now, the plain one included.
       */
      const standing = [
        plain,
        ...remaining,
      ];
      await startBakeWhenNeeded(
        standing,
        plain,
        await expectedDigestOf(standing,),
      );
      return madePath;
    },
  },);
}

//endregion Answering the base path
