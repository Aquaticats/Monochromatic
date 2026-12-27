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

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  devToolsLockRoot,
} from '../../dev-tools-image.ts';
import {
  hostOsFor,
  type HostEntry,
} from '../hosts/config.ts';
import { hostRootFolder, } from '../hosts/host-files.ts';
import {
  baseFolderOf,
  type FoundBase,
} from './base-image-facts.ts';
import {
  inspectCandidate,
  isWholeBase,
} from './base-image-host.ts';
import { removeOldBases, } from './base-image-making.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import { clearWindowsBaseLeftovers, } from './windows-base-clearing.ts';
import { makeWindowsBase, } from './windows-base-making.ts';
import {
  windowsBaseBakeNote,
  windowsBaseDevToolsDigestOf,
  windowsBaseNoLockNote,
} from './windows-base-dev-tools-recipe.ts';
import {
  startHyperVWindowsBaseBake,
} from './windows-base-dev-tools-start.ts';
import {
  baseForUse,
  baseFresh,
  fileNameOf,
  listWindowsBaseCandidates,
  newestPlainOf,
  newestWholeFirst,
  NO_FOUND_BASE,
  NO_PLAIN_BASE,
  refuseRanOutBase,
} from './windows-base-listing.ts';
import { whileHoldingHost, } from './windows-base-host-hold.ts';
import {
  clearWindowsBaseBakeFailure,
  NO_WINDOWS_BASE_BAKE_FAILURE,
  readWindowsBaseBakeFailure,
  windowsBaseBakeFailedLine,
} from './windows-base-bake-failure.ts';

export { listWindowsBaseCandidates, } from './windows-base-listing.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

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
   Folder holding this checkout's lock file, or the absent sentinel.
   */
  const lockRoot = await devToolsLockRoot();
  /**
   Whole Windows bases standing before this call, newest first.
   */
  const whole = newestWholeFirst(await listWindowsBaseCandidates({
    alias,
    folder,
  },),);

  /**
   The dev-tools digest this checkout would bake over one plain base, or the
   sentinel when no lock file stands.

   @param candidates - whole bases, newest first

   @param lockRoot - folder holding this checkout's lock, or its sentinel

   @returns digest, or {@link NO_LOCK_ROOT}
   */
  async function expectedDigestOf({
    candidates,
    lockRoot: rootFolder,
  }: {
    readonly candidates: readonly FoundBase[];
    readonly lockRoot: string | typeof NO_LOCK_ROOT;
  },): Promise<string | typeof NO_LOCK_ROOT> {
    if ((typeof rootFolder) === 'symbol')
      return NO_LOCK_ROOT;
    /**
     Newest whole plain base.
     */
    const plain = newestPlainOf(candidates,);
    if ((typeof plain) === 'symbol')
      return NO_LOCK_ROOT;
    if (plain.record === undefined)
      return NO_LOCK_ROOT;
    return await windowsBaseDevToolsDigestOf({
      plain: {
        fileName: plain.fileName,
        size: plain.record
          .size,
      },
      root: rootFolder,
    },);
  }

  /**
   Starts the background dev-tools bake when no fresh base of this checkout's
   recipe stands and says so in one line.

   @param candidates - whole bases standing, newest first

   @param current - the base this call answers with

   @param expected - digest this checkout bakes, or the sentinel

   @param folder - base folder on the host

   @param lockRoot - folder holding this checkout's lock, or its sentinel
   */
  async function startBakeWhenNeeded({
    candidates,
    current,
    expected,
    folder: hostFolder,
    lockRoot: rootFolder,
  }: {
    readonly candidates: readonly FoundBase[];
    readonly current: FoundBase;
    readonly expected: string | typeof NO_LOCK_ROOT;
    readonly folder: string;
    readonly lockRoot: string | typeof NO_LOCK_ROOT;
  },): Promise<void> {
    if ((typeof rootFolder) === 'symbol') {
      onLine(windowsBaseNoLockNote({
        current: current.fileName,
        root: process.cwd(),
      },),);
      return;
    }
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
     Failure recorded by the last bake of this host, when one stands.
     */
    const failure = await readWindowsBaseBakeFailure({
      alias,
      folder: hostFolder,
      onLine,
    },);
    if (failure !== NO_WINDOWS_BASE_BAKE_FAILURE)
      onLine(windowsBaseBakeFailedLine({
        alias,
        reason: failure.reason,
      },),);
    /**
     Whether the background unit started.
     */
    const started = await startHyperVWindowsBaseBake({
      alias,
      rl: tagged({
        tag: windowsBaseOf.name,
        l,
      },),
      root: rootFolder,
    },);
    if (started) {
      await clearWindowsBaseBakeFailure({
        alias,
        folder: hostFolder,
        onLine,
      },);
    }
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
    const expected = await expectedDigestOf({
      candidates: whole,
      lockRoot,
    },);
    /**
     Base this call may use.
     */
    const chosen = baseForUse({
      candidates: whole,
      expected,
    },);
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
        await startBakeWhenNeeded({
          candidates: whole,
          current: chosen,
          expected,
          folder,
          lockRoot,
        },);
        /**
         Whether the chosen base carries this checkout's recipe digest.
         */
        const sameRecipe = ((typeof expected) === 'string')
          && (chosen.record
            ?.digest
            === expected);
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
        await startBakeWhenNeeded({
          candidates: whole,
          current: chosen,
          expected,
          folder,
          lockRoot,
        },);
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
      const expected = await expectedDigestOf({
        candidates: remaining,
        lockRoot,
      },);
      /**
       Base this call may use after clearing.
       */
      const fresh = baseForUse({
        candidates: remaining,
        expected,
      },);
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
          await startBakeWhenNeeded({
            candidates: remaining,
            current: fresh,
            expected,
            folder,
            lockRoot,
          },);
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
      await startBakeWhenNeeded({
        candidates: standing,
        current: plain,
        expected: await expectedDigestOf({
          candidates: standing,
          lockRoot,
        },),
        folder,
        lockRoot,
      },);
      return madePath;
    },
  },);
}

//endregion Answering the base path
